use std::f64::consts::TAU;
use std::fs;
use std::path::PathBuf;

use clock_core::{
    AdaptiveConfig, AdaptiveThresholds, ContinuousGameTime, CoreError, DayPeriod, DayPeriodConfig,
    DifficultyProgress, DifficultyStage, DifficultyTransition, DiurnalConfig, FrameLayout,
    GameConfig, GameLoopPhase, GameTime, HandAngles, HourLabels, HourSector, JsonFileStorage,
    LayoutConfig, LocalizationManager, MinuteLabels, PlayerAnswer, ProfileManager, ProfileUpdate,
    SceneDescriptor, SceneId, SceneMetadata, SceneRegistry, SpinTrajectory, StoragePaths,
    TickMarks, TimeFormat, TimeOfDayPhase, VisualHints, default_difficulty_stages, evaluate_answer,
    tick_angle_cw_rad,
};
use rand::SeedableRng;
use rand::rngs::StdRng;
use tempfile::TempDir;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

fn assert_approx(actual: f64, expected: f64, eps: f64) {
    assert!(
        (actual - expected).abs() <= eps,
        "expected {expected} ± {eps}, got {actual}"
    );
}

// ---------------------------------------------------------------------------
// 1. Time model, Day/Night periods, and diurnal/celestial synchronization
// ---------------------------------------------------------------------------

#[test]
fn game_time_validation_and_wrap() {
    assert!(GameTime::new(0, 0, 0).is_ok());
    assert!(GameTime::new(23, 59, 59).is_ok());
    assert!(matches!(
        GameTime::new(24, 0, 0),
        Err(CoreError::InvalidTime { .. })
    ));
    assert!(matches!(
        GameTime::new(12, 60, 0),
        Err(CoreError::InvalidTime { .. })
    ));
    assert!(matches!(
        GameTime::new(12, 0, 60),
        Err(CoreError::InvalidTime { .. })
    ));

    // Wrapping past 86,400 seconds.
    assert_eq!(
        GameTime::from_total_seconds(86_400 + 3_661),
        GameTime::new(1, 1, 1).unwrap()
    );
}

#[test]
fn default_day_period_boundaries_match_specification() {
    let periods = DayPeriodConfig::default();
    assert_eq!(periods.night_start_hour, 0);
    assert_eq!(periods.day_start_hour, 12);

    // 00:00 inclusive .. 12:00 exclusive => Night (12 o'clock Night = midnight).
    let midnight = GameTime::new(0, 0, 0).unwrap();
    let t12 = midnight.to_12h(&periods);
    assert_eq!(t12.hour, 12);
    assert_eq!(t12.period, DayPeriod::Night);
    assert_eq!(
        GameTime::from_12h(12, 0, 0, DayPeriod::Night, &periods).unwrap(),
        midnight
    );

    let late_morning = GameTime::new(11, 59, 59).unwrap();
    assert_eq!(late_morning.day_period(&periods), DayPeriod::Night);
    assert_eq!(late_morning.to_12h(&periods).hour, 11);

    // 12:00 inclusive .. 00:00 exclusive => Day (12 o'clock Day = noon).
    let noon = GameTime::new(12, 0, 0).unwrap();
    let noon_12 = noon.to_12h(&periods);
    assert_eq!(noon_12.hour, 12);
    assert_eq!(noon_12.period, DayPeriod::Day);
    assert_eq!(
        GameTime::from_12h(12, 0, 0, DayPeriod::Day, &periods).unwrap(),
        noon
    );

    let almost_midnight = GameTime::new(23, 59, 59).unwrap();
    assert_eq!(almost_midnight.day_period(&periods), DayPeriod::Day);
    assert_eq!(almost_midnight.to_12h(&periods).hour, 11);
}

#[test]
fn day_period_12h_conversion_is_bijection_for_every_valid_boundary_offset() {
    for night_start in 0..24_u8 {
        let periods = DayPeriodConfig {
            night_start_hour: night_start,
            day_start_hour: (night_start + 12) % 24,
        };
        periods.validate().expect("12-hour offset must be valid");

        for h24 in 0..24_u8 {
            let t = GameTime::new(h24, 35, 10).unwrap();
            let t12 = t.to_12h(&periods);
            assert!((1..=12).contains(&t12.hour));
            let roundtrip =
                GameTime::from_12h(t12.hour, t12.minute, t12.second, t12.period, &periods).unwrap();
            assert_eq!(
                roundtrip, t,
                "failed round-trip for night_start={night_start}, h24={h24}"
            );
        }
    }
}

#[test]
fn diurnal_cycle_and_celestial_positions_are_exact_and_continuous() {
    let diurnal = DiurnalConfig::default();

    // Midnight (00:00): Moon at zenith, Sun at nadir, Night phase.
    let mid = GameTime::new(0, 0, 0)
        .unwrap()
        .to_continuous()
        .diurnal_state(&diurnal);
    assert_eq!(mid.phase, TimeOfDayPhase::Night);
    assert_approx(f64::from(mid.sun.elevation), -1.0, 1e-5);
    assert_approx(f64::from(mid.moon.elevation), 1.0, 1e-5);
    assert!(!mid.sun.is_above_horizon);
    assert!(mid.moon.is_above_horizon);
    assert_approx(f64::from(mid.daylight_factor), 0.0, 1e-5);

    // Sunrise (06:00): Sun rising on east (-1, 0), Moon setting on west (+1, 0), Morning phase.
    let sunrise = GameTime::new(6, 0, 0)
        .unwrap()
        .to_continuous()
        .diurnal_state(&diurnal);
    assert_eq!(sunrise.phase, TimeOfDayPhase::Morning);
    assert_approx(f64::from(sunrise.sun.azimuth_x), -1.0, 1e-5);
    assert_approx(f64::from(sunrise.sun.elevation), 0.0, 1e-5);
    assert_approx(f64::from(sunrise.moon.azimuth_x), 1.0, 1e-5);

    // Noon (12:00): Sun at zenith (0, +1), Moon at nadir (0, -1), Day phase.
    let noon = GameTime::new(12, 0, 0)
        .unwrap()
        .to_continuous()
        .diurnal_state(&diurnal);
    assert_eq!(noon.phase, TimeOfDayPhase::Day);
    assert_approx(f64::from(noon.sun.azimuth_x), 0.0, 1e-5);
    assert_approx(f64::from(noon.sun.elevation), 1.0, 1e-5);
    assert_approx(f64::from(noon.moon.elevation), -1.0, 1e-5);
    assert_approx(f64::from(noon.daylight_factor), 1.0, 1e-5);

    // Sunset (18:00): Sun setting on west (+1, 0), Evening phase.
    let sunset = GameTime::new(18, 0, 0)
        .unwrap()
        .to_continuous()
        .diurnal_state(&diurnal);
    assert_eq!(sunset.phase, TimeOfDayPhase::Evening);
    assert_approx(f64::from(sunset.sun.azimuth_x), 1.0, 1e-5);
    assert_approx(f64::from(sunset.sun.elevation), 0.0, 1e-5);

    // Sample every 10 minutes: weights must always sum to 1.0 and sun vectors must be unique.
    let mut sun_positions: Vec<(f32, f32)> = Vec::new();
    for mins in (0..1440).step_by(10) {
        let t = ContinuousGameTime::new(f64::from(mins * 60));
        let state = t.diurnal_state(&diurnal);
        let sum =
            state.weights.morning + state.weights.day + state.weights.evening + state.weights.night;
        assert_approx(f64::from(sum), 1.0, 1e-4);
        for &(px, py) in &sun_positions {
            let dist =
                ((state.sun.azimuth_x - px).powi(2) + (state.sun.elevation - py).powi(2)).sqrt();
            assert!(dist > 1e-3, "duplicate celestial position at minute {mins}");
        }
        sun_positions.push((state.sun.azimuth_x, state.sun.elevation));
    }
}

// ---------------------------------------------------------------------------
// 2. Clock hand mathematics, hour sector hints, and spin trajectory
// ---------------------------------------------------------------------------

#[test]
fn clock_hand_angles_are_mathematically_coupled() {
    // 00:00:00 -> all hands straight up at 12.
    let a0 = HandAngles::from_game_time(GameTime::new(0, 0, 0).unwrap());
    assert_approx(a0.hour_degrees(), 0.0, 1e-9);
    assert_approx(a0.minute_degrees(), 0.0, 1e-9);
    assert_approx(a0.second_degrees(), 0.0, 1e-9);

    // 03:00:00 -> hour at 90°, minute at 0°, second at 0°.
    let a3 = HandAngles::from_game_time(GameTime::new(3, 0, 0).unwrap());
    assert_approx(a3.hour_degrees(), 90.0, 1e-9);
    assert_approx(a3.minute_degrees(), 0.0, 1e-9);

    // 06:30:00 -> hour at 195° (halfway between 6 and 7), minute at 180°.
    let a630 = HandAngles::from_game_time(GameTime::new(6, 30, 0).unwrap());
    assert_approx(a630.hour_degrees(), 195.0, 1e-9);
    assert_approx(a630.minute_degrees(), 180.0, 1e-9);

    // Boundary case 11:55:00 -> hour at 357.5°, minute at 330°.
    let a1155 = HandAngles::from_game_time(GameTime::new(11, 55, 0).unwrap());
    assert_approx(a1155.hour_degrees(), 357.5, 1e-9);
    assert_approx(a1155.minute_degrees(), 330.0, 1e-9);

    // Coupled seconds: 01:02:30 -> sec = 180°, min = 15° (2.5 * 6°), hour = 31.25° (30 + 2.5 * 0.5).
    let a10230 = HandAngles::from_game_time(GameTime::new(1, 2, 30).unwrap());
    assert_approx(a10230.second_degrees(), 180.0, 1e-9);
    assert_approx(a10230.minute_degrees(), 15.0, 1e-9);
    assert_approx(a10230.hour_degrees(), 31.25, 1e-9);

    // Exact gear ratios for arbitrary continuous time spanning multiple days.
    let cont = ContinuousGameTime::new(193_456.75);
    let ac = HandAngles::from_continuous(cont);
    assert_approx(
        ac.minute_unwrapped_cw_rad / ac.hour_unwrapped_cw_rad,
        12.0,
        1e-9,
    );
    assert_approx(
        ac.second_unwrapped_cw_rad / ac.minute_unwrapped_cw_rad,
        60.0,
        1e-9,
    );

    // Unit direction checks: 12 -> (0,1), 3 -> (1,0), 6 -> (0,-1), 9 -> (-1,0).
    let (x12, y12) = HandAngles::cw_to_unit_vec2(tick_angle_cw_rad(0, 12));
    assert_approx(f64::from(x12), 0.0, 1e-6);
    assert_approx(f64::from(y12), 1.0, 1e-6);
    let (x3, y3) = HandAngles::cw_to_unit_vec2(tick_angle_cw_rad(3, 12));
    assert_approx(f64::from(x3), 1.0, 1e-6);
    assert_approx(f64::from(y3), 0.0, 1e-6);
}

#[test]
fn hour_sector_highlights_boundary_times_like_11_55() {
    let t1155 = GameTime::new(11, 55, 0).unwrap();
    let sector = HourSector::from_game_time(t1155);
    assert_eq!(sector.hour_12, 11);
    assert!(sector.is_boundary_case);
    assert_approx(sector.start_cw_rad.to_degrees(), 330.0, 1e-9);
    assert_approx(sector.end_cw_rad.to_degrees(), 360.0, 1e-9);
    assert_approx(sector.progress_in_hour, 55.0 / 60.0, 1e-9);

    let t1110 = GameTime::new(11, 10, 0).unwrap();
    assert!(!HourSector::from_game_time(t1110).is_boundary_case);

    // Continuous consistency.
    let sector_cont = HourSector::from_continuous(t1155.to_continuous());
    assert_eq!(sector_cont.hour_12, 11);
    assert!(sector_cont.is_boundary_case);
}

#[test]
fn spin_trajectory_is_monotonic_and_lands_on_exact_target() {
    let start = GameTime::new(8, 15, 0).unwrap().to_continuous();
    let target = GameTime::new(21, 45, 30).unwrap();
    let traj = SpinTrajectory::plan(start, target, 1, 2.8);

    assert!(traj.end_time().total_seconds() >= start.total_seconds() + 86_400.0);

    let mut prev_sec = start.total_seconds();
    let mut peak_speed = 0.0_f32;
    for step in 0..=100 {
        let elapsed = traj.duration_seconds() * (step as f32 / 100.0);
        let sample = traj.sample(elapsed);
        assert!(sample.time.total_seconds() >= prev_sec - 1e-9);
        prev_sec = sample.time.total_seconds();
        peak_speed = peak_speed.max(sample.speed_intensity);
    }

    assert!(
        peak_speed > 0.98,
        "expected peak speed near 1.0, got {peak_speed}"
    );

    let start_sample = traj.sample(0.0);
    assert_approx(f64::from(start_sample.speed_intensity), 0.0, 1e-5);
    assert!(!start_sample.finished);

    let end_sample = traj.sample(traj.duration_seconds());
    assert!(end_sample.finished);
    assert_approx(f64::from(end_sample.speed_intensity), 0.0, 1e-5);
    assert_eq!(end_sample.time.to_game_time_rounded(), target);

    // Verify hands at end match exact target angles.
    let expected_angles = HandAngles::from_game_time(target);
    assert_approx(
        end_sample.angles.hour_cw_rad,
        expected_angles.hour_cw_rad,
        1e-9,
    );
    assert_approx(
        end_sample.angles.minute_cw_rad,
        expected_angles.minute_cw_rad,
        1e-9,
    );
    assert_approx(
        end_sample.angles.second_cw_rad,
        expected_angles.second_cw_rad,
        1e-9,
    );
    assert!(end_sample.angles.hour_unwrapped_cw_rad > TAU * 2.0);
}

// ---------------------------------------------------------------------------
// 3. Layout / configurable symmetric viewport crop and 4:3 minimum aspect ratio
// ---------------------------------------------------------------------------

#[test]
fn layout_computes_symmetric_split_and_safe_clock_diameter() {
    let cfg = LayoutConfig::default();

    for (w, h) in [
        (800.0_f32, 600.0_f32), // 4:3
        (1280.0, 800.0),        // 16:10
        (1920.0, 1080.0),       // 16:9
        (2560.0, 1080.0),       // 21:9
    ] {
        for percent in (20..=50).step_by(5) {
            let cfg = LayoutConfig {
                answer_panel_width_percent: percent,
                ..cfg
            };
            let ratio = f32::from(percent) / 100.;
            let closed = FrameLayout::compute(w, h, 0.0, &cfg);
            let open = FrameLayout::compute(w, h, 1.0, &cfg);

            assert!(open.meets_min_aspect_ratio);
            assert_approx(f64::from(closed.scene_viewport.width), f64::from(w), 1e-3);
            assert_approx(f64::from(closed.answer_panel.width), 0.0, 1e-3);

            assert_approx(
                f64::from(open.scene_viewport.width),
                f64::from(w * (1. - ratio)),
                1e-2,
            );
            assert_approx(
                f64::from(open.answer_panel.width),
                f64::from(w * ratio),
                1e-2,
            );
            assert_approx(
                f64::from(open.symmetric_horizontal_crop_each_side),
                f64::from(ratio / 2.),
                1e-4,
            );

            // Clock diameter stays constant across panel reveal and fits inside the final viewport.
            assert_approx(
                f64::from(closed.max_clock_diameter),
                f64::from(open.max_clock_diameter),
                1e-4,
            );
            assert!(open.max_clock_diameter < open.scene_viewport.width);
            assert!(open.max_clock_diameter < open.scene_viewport.height);
        }
    }
    // Narrower than 4:3 is detected and clamped.
    let narrow = FrameLayout::compute(600.0, 800.0, 1.0, &cfg);
    assert!(!narrow.meets_min_aspect_ratio);
    let (cw, ch) = FrameLayout::clamp_window_to_min_aspect(600.0, 800.0, &cfg);
    assert!(cw / ch + 1e-4 >= cfg.min_aspect_ratio);
}

// ---------------------------------------------------------------------------
// 4. Answer checking (12-hour Day/Night & 24-hour)
// ---------------------------------------------------------------------------

#[test]
fn answer_checking_12h_day_and_night_boundaries() {
    let stages = default_difficulty_stages();
    let stage_12h = &stages[5]; // 12h, 5-min precision, no seconds
    let periods = DayPeriodConfig::default();

    // Midnight: 00:00 -> 12:00 Night is correct; 12:00 Day is wrong (period mismatch only).
    let midnight = GameTime::new(0, 0, 0).unwrap();
    let ok = evaluate_answer(
        midnight,
        PlayerAnswer::TwelveHour {
            hour: 12,
            minute: 0,
            second: None,
            period: DayPeriod::Night,
        },
        stage_12h,
        &periods,
    )
    .unwrap();
    assert!(ok.is_correct);
    assert!(ok.period_correct && ok.dial_hour_correct && ok.minute_correct);

    let swapped = evaluate_answer(
        midnight,
        PlayerAnswer::TwelveHour {
            hour: 12,
            minute: 0,
            second: None,
            period: DayPeriod::Day,
        },
        stage_12h,
        &periods,
    )
    .unwrap();
    assert!(!swapped.is_correct);
    assert!(swapped.dial_hour_correct);
    assert!(!swapped.period_correct);

    // Noon: 12:00 -> 12:00 Day.
    let noon = GameTime::new(12, 0, 0).unwrap();
    let noon_eval = evaluate_answer(
        noon,
        PlayerAnswer::TwelveHour {
            hour: 12,
            minute: 0,
            second: None,
            period: DayPeriod::Day,
        },
        stage_12h,
        &periods,
    )
    .unwrap();
    assert!(noon_eval.is_correct);

    // Afternoon 15:45 -> 3:45 Day.
    let afternoon = GameTime::new(15, 45, 0).unwrap();
    let af_eval = evaluate_answer(
        afternoon,
        PlayerAnswer::TwelveHour {
            hour: 3,
            minute: 45,
            second: None,
            period: DayPeriod::Day,
        },
        stage_12h,
        &periods,
    )
    .unwrap();
    assert!(af_eval.is_correct);

    // Custom centralized Day/Night boundaries (Day 06..18, Night 18..06).
    let custom_periods = DayPeriodConfig {
        night_start_hour: 18,
        day_start_hour: 6,
    };
    let morning7 = GameTime::new(7, 15, 0).unwrap();
    assert!(
        evaluate_answer(
            morning7,
            PlayerAnswer::TwelveHour {
                hour: 7,
                minute: 15,
                second: None,
                period: DayPeriod::Day,
            },
            stage_12h,
            &custom_periods,
        )
        .unwrap()
        .is_correct
    );
    let evening19 = GameTime::new(19, 15, 0).unwrap();
    assert!(
        evaluate_answer(
            evening19,
            PlayerAnswer::TwelveHour {
                hour: 7,
                minute: 15,
                second: None,
                period: DayPeriod::Night,
            },
            stage_12h,
            &custom_periods,
        )
        .unwrap()
        .is_correct
    );
}

#[test]
fn answer_checking_24h_with_and_without_seconds() {
    let stages = default_difficulty_stages();
    let stage_24h_no_sec = &stages[10]; // 24h, no seconds
    let stage_24h_sec = &stages[18]; // 24h, 1-second precision
    let periods = DayPeriodConfig::default();

    // Without seconds: seconds field ignored.
    let eval_no_sec = evaluate_answer(
        GameTime::new(19, 35, 42).unwrap(),
        PlayerAnswer::TwentyFourHour {
            hour: 19,
            minute: 35,
            second: None,
        },
        stage_24h_no_sec,
        &periods,
    )
    .unwrap();
    assert!(eval_no_sec.is_correct);

    // With seconds: exact second required.
    let target = GameTime::new(23, 59, 47).unwrap();
    let ok = evaluate_answer(
        target,
        PlayerAnswer::TwentyFourHour {
            hour: 23,
            minute: 59,
            second: Some(47),
        },
        stage_24h_sec,
        &periods,
    )
    .unwrap();
    assert!(ok.is_correct);

    let wrong_sec = evaluate_answer(
        target,
        PlayerAnswer::TwentyFourHour {
            hour: 23,
            minute: 59,
            second: Some(46),
        },
        stage_24h_sec,
        &periods,
    )
    .unwrap();
    assert!(!wrong_sec.is_correct);
    assert!(wrong_sec.hour_24_correct && wrong_sec.minute_correct && !wrong_sec.second_correct);

    // Mismatched format returns an error.
    let mismatch = evaluate_answer(
        target,
        PlayerAnswer::TwelveHour {
            hour: 11,
            minute: 59,
            second: Some(47),
            period: DayPeriod::Day,
        },
        stage_24h_sec,
        &periods,
    );
    assert!(mismatch.is_err());
}

// ---------------------------------------------------------------------------
// 5. Centralized TOML configuration loading & validation
// ---------------------------------------------------------------------------

#[test]
fn default_config_matches_disk_toml_and_roundtrips() {
    let disk_path = workspace_root().join("config/default_config.toml");
    let loaded = GameConfig::load_from_file(&disk_path).expect("default_config.toml must load");
    let programmatic = GameConfig::default();
    assert_eq!(loaded, programmatic);

    // Round-trip save & load in a temporary directory.
    let tmp = TempDir::new().unwrap();
    let out_path = tmp.path().join("nested/custom.toml");
    loaded.save_to_file(&out_path).unwrap();
    let reloaded = GameConfig::load_from_file(&out_path).unwrap();
    assert_eq!(reloaded, loaded);
}

#[test]
fn invalid_configurations_are_rejected() {
    // Non-12-hour period span.
    let mut cfg = GameConfig::default();
    cfg.day_periods.night_start_hour = 0;
    cfg.day_periods.day_start_hour = 10;
    assert!(cfg.validate().is_err());

    // 12-tick dial cannot demand 1-minute precision.
    let bad_12_tick = DifficultyStage {
        id: "bad_12_tick".to_string(),
        hour_labels: HourLabels::None,
        minute_labels: MinuteLabels::None,
        tick_marks: TickMarks::Twelve,
        visual_hints: VisualHints::NONE,
        show_second_hand: false,
        minute_precision: 1,
        second_precision: 60,
        hour_roller_step: 1,
        minute_roller_step: 1,
        second_roller_step: 60,
        time_format: TimeFormat::TwentyFourHour,
    };
    assert!(bad_12_tick.validate().is_err());

    // Roller step must divide minute precision so every task is reachable.
    let bad_step = DifficultyStage {
        id: "bad_step".to_string(),
        hour_labels: HourLabels::All,
        minute_labels: MinuteLabels::EveryFive,
        tick_marks: TickMarks::Sixty,
        visual_hints: VisualHints::ALL,
        show_second_hand: false,
        minute_precision: 15,
        second_precision: 60,
        hour_roller_step: 1,
        minute_roller_step: 10,
        second_roller_step: 60,
        time_format: TimeFormat::TwelveHour,
    };
    assert!(bad_step.validate().is_err());
}

// ---------------------------------------------------------------------------
// 6. Adaptive difficulty matrix, task generation, and transition algorithm
// ---------------------------------------------------------------------------

#[test]
fn default_difficulty_matrix_progression_and_task_reachability() {
    let adaptive = AdaptiveConfig::default();
    adaptive.validate().expect("default matrix must be valid");
    assert_eq!(adaptive.stages.len(), 20);

    // Stage 0: easiest — fully labeled, whole hours, all hints, 12h.
    let first = &adaptive.stages[0];
    assert_eq!(first.hour_labels, HourLabels::All);
    assert_eq!(first.minute_labels, MinuteLabels::EveryFive);
    assert_eq!(first.tick_marks, TickMarks::Sixty);
    assert_eq!(first.visual_hints, VisualHints::ALL);
    assert!(!first.show_second_hand);
    assert_eq!(first.minute_precision, 60);
    assert_eq!(first.time_format, TimeFormat::TwelveHour);

    // Final stage: hardest — blank face, 12 ticks, hour+minute+second hands, 5-unit precision.
    let last = adaptive.stages.last().unwrap();
    assert_eq!(last.hour_labels, HourLabels::None);
    assert_eq!(last.minute_labels, MinuteLabels::None);
    assert_eq!(last.tick_marks, TickMarks::Twelve);
    assert_eq!(last.visual_hints, VisualHints::NONE);
    assert!(last.show_second_hand);
    assert_eq!(last.minute_precision, 5);
    assert_eq!(last.second_precision, 5);

    // Every generated task at every stage must be dialable and accepted by evaluate_answer.
    let periods = DayPeriodConfig::default();
    let mut rng = StdRng::seed_from_u64(42);
    for stage in &adaptive.stages {
        let valid_hours = stage.valid_hour_roller_values();
        let valid_mins = stage.valid_minute_roller_values();
        let valid_secs = stage.valid_second_roller_values();

        let mut prev = None;
        for _ in 0..40 {
            let task = stage.generate_task_time(&mut rng, prev);
            assert_ne!(Some(task.task_phase()), prev.map(GameTime::task_phase));
            assert!(stage.is_valid_task_time(task));
            assert!(valid_mins.contains(&task.minute()));
            if stage.show_second_hand {
                assert!(valid_secs.contains(&task.second()));
            } else {
                assert_eq!(task.second(), 0);
            }

            let answer = match stage.time_format {
                TimeFormat::TwelveHour => {
                    let t12 = task.to_12h(&periods);
                    assert!(valid_hours.contains(&t12.hour));
                    PlayerAnswer::TwelveHour {
                        hour: t12.hour,
                        minute: t12.minute,
                        second: stage.show_second_hand.then_some(t12.second),
                        period: t12.period,
                    }
                }
                TimeFormat::TwentyFourHour => {
                    assert!(valid_hours.contains(&task.hour()));
                    PlayerAnswer::TwentyFourHour {
                        hour: task.hour(),
                        minute: task.minute(),
                        second: stage.show_second_hand.then_some(task.second()),
                    }
                }
            };

            let eval = evaluate_answer(task, answer, stage, &periods).unwrap();
            assert!(eval.is_correct);
            prev = Some(task);
        }
    }
}

#[test]
fn adaptive_difficulty_promotions_demotions_and_rolling_window() {
    let adaptive = AdaptiveConfig::default();
    let mut progress = DifficultyProgress::default();

    // Cannot demote below stage 0.
    assert_eq!(
        progress.record_outcome(false, &adaptive),
        DifficultyTransition::Unchanged { stage: 0 }
    );
    assert_eq!(
        progress.record_outcome(false, &adaptive),
        DifficultyTransition::Unchanged { stage: 0 }
    );

    // 3 consecutive correct answers promote 0 -> 1.
    assert_eq!(
        progress.record_outcome(true, &adaptive),
        DifficultyTransition::Unchanged { stage: 0 }
    );
    assert_eq!(
        progress.record_outcome(true, &adaptive),
        DifficultyTransition::Unchanged { stage: 0 }
    );
    assert_eq!(
        progress.record_outcome(true, &adaptive),
        DifficultyTransition::Promoted { from: 0, to: 1 }
    );
    assert_eq!(progress.current_stage, 1);
    assert_eq!(progress.consecutive_correct, 0);

    // 2 consecutive wrong answers demote 1 -> 0.
    assert_eq!(
        progress.record_outcome(false, &adaptive),
        DifficultyTransition::Unchanged { stage: 1 }
    );
    assert_eq!(
        progress.record_outcome(false, &adaptive),
        DifficultyTransition::Demoted { from: 1, to: 0 }
    );
    assert_eq!(progress.current_stage, 0);

    // Rolling window promotion without hitting streak threshold.
    let custom_adaptive = AdaptiveConfig {
        thresholds: AdaptiveThresholds {
            promote_streak: 4,
            demote_streak: 3,
            rolling_window_size: 5,
            promote_window_accuracy: 0.80,
            demote_window_accuracy: 0.40,
        },
        stages: default_difficulty_stages(),
    };
    let mut win_prog = DifficultyProgress::default();
    // Pattern: T, T, F, T, T => 4/5 = 0.80 accuracy, max streak 2 (< 4) -> promotes!
    assert_eq!(
        win_prog.record_outcome(true, &custom_adaptive),
        DifficultyTransition::Unchanged { stage: 0 }
    );
    assert_eq!(
        win_prog.record_outcome(true, &custom_adaptive),
        DifficultyTransition::Unchanged { stage: 0 }
    );
    assert_eq!(
        win_prog.record_outcome(false, &custom_adaptive),
        DifficultyTransition::Unchanged { stage: 0 }
    );
    assert_eq!(
        win_prog.record_outcome(true, &custom_adaptive),
        DifficultyTransition::Unchanged { stage: 0 }
    );
    assert_eq!(
        win_prog.record_outcome(true, &custom_adaptive),
        DifficultyTransition::Promoted { from: 0, to: 1 }
    );

    // Rolling window demotion without hitting wrong-streak threshold (3).
    // Pattern: F, T, F, T, F => 2/5 = 0.40 accuracy -> demotes 1 -> 0!
    for res in [false, true, false, true] {
        assert_eq!(
            win_prog.record_outcome(res, &custom_adaptive),
            DifficultyTransition::Unchanged { stage: 1 }
        );
    }
    assert_eq!(
        win_prog.record_outcome(false, &custom_adaptive),
        DifficultyTransition::Demoted { from: 1, to: 0 }
    );

    // Cannot promote past the highest stage.
    let top_idx = adaptive.stages.len() - 1;
    let mut top = DifficultyProgress {
        current_stage: top_idx,
        ..Default::default()
    };
    for _ in 0..5 {
        assert_eq!(
            top.record_outcome(true, &adaptive),
            DifficultyTransition::Unchanged { stage: top_idx }
        );
    }
}

// ---------------------------------------------------------------------------
// 7. Profiles & persistent OS storage
// ---------------------------------------------------------------------------

#[test]
fn profile_lifecycle_autosave_and_reload() {
    let tmp = TempDir::new().unwrap();
    let paths = StoragePaths::from_root(tmp.path());
    let adaptive = AdaptiveConfig::default();

    let alice_id;
    let bob_id;
    {
        let storage = JsonFileStorage::new(paths.clone());
        let mut mgr = ProfileManager::load_or_init(storage, "en").unwrap();
        assert!(mgr.active_profile().is_none());

        // Name validation.
        assert!(mgr.create_profile("   ", "fox").is_err());
        assert!(mgr.create_profile(&"A".repeat(41), "fox").is_err());

        alice_id = mgr.create_profile("  Alice  ", "owl").unwrap().id;
        assert_eq!(mgr.active_profile().unwrap().name, "Alice");
        assert_eq!(mgr.active_profile().unwrap().avatar_id, "owl");

        bob_id = mgr.create_profile("Борис", "lion").unwrap().id;
        assert_eq!(mgr.active_profile_id(), Some(bob_id));

        // Edit Bob and record 3 correct answers -> promotes to stage 1.
        mgr.edit_profile(
            bob_id,
            ProfileUpdate {
                name: Some("Боря".to_string()),
                avatar_id: Some("panda".to_string()),
                preferred_language: Some(Some("ru".to_string())),
                preferred_scene: Some(Some("castle".to_string())),
            },
        )
        .unwrap();
        assert_eq!(mgr.effective_language(), "ru");

        mgr.record_attempt(true, &adaptive).unwrap();
        mgr.record_attempt(true, &adaptive).unwrap();
        let tr = mgr.record_attempt(true, &adaptive).unwrap();
        assert_eq!(tr, DifficultyTransition::Promoted { from: 0, to: 1 });
        mgr.record_attempt(false, &adaptive).unwrap();

        let bob = mgr.active_profile().unwrap();
        assert_eq!(bob.stats.total_correct, 3);
        assert_eq!(bob.stats.total_wrong, 1);
        assert_eq!(bob.stats.best_streak, 3);
        assert_eq!(bob.stats.current_streak, 0);
        assert_eq!(bob.stats.highest_stage_reached, 1);
    }

    // Fresh reload auto-loads the last active profile (Боря) with all progress intact.
    {
        let storage = JsonFileStorage::new(paths.clone());
        let mut mgr = ProfileManager::load_or_init(storage, "en").unwrap();
        assert_eq!(mgr.profiles().len(), 2);
        let active = mgr.active_profile().expect("last active profile restored");
        assert_eq!(active.id, bob_id);
        assert_eq!(active.name, "Боря");
        assert_eq!(active.avatar_id, "panda");
        assert_eq!(active.difficulty.current_stage, 1);
        assert_eq!(active.stats.total_correct, 3);
        assert_eq!(active.stats.total_wrong, 1);
        assert_eq!(mgr.effective_language(), "ru");

        // Deleting active profile selects remaining profile (Alice).
        mgr.delete_profile(bob_id).unwrap();
        assert_eq!(mgr.active_profile_id(), Some(alice_id));
        assert_eq!(mgr.effective_language(), "en");
    }

    // Standard OS storage paths must resolve cleanly on Linux/Windows/macOS.
    let sys_paths = StoragePaths::from_system_defaults().unwrap();
    assert!(sys_paths.profiles_file().ends_with("profiles.json"));
}

// ---------------------------------------------------------------------------
// 8. Localization (Fluent .ftl, Russian declensions, dynamic language drop-in)
// ---------------------------------------------------------------------------

#[test]
fn english_is_the_default_for_configs_and_saves_without_a_language() {
    let source = fs::read_to_string(workspace_root().join("config/default_config.toml")).unwrap();
    let config = GameConfig::from_toml_str(&source).unwrap();
    assert_eq!(config.default_language, "en");
    assert_eq!(GameConfig::default().default_language, "en");

    let mut table = toml::from_str::<toml::Table>(&source).unwrap();
    table.remove("default_language").unwrap();
    let config = GameConfig::from_toml_str(&toml::to_string(&table).unwrap()).unwrap();
    assert_eq!(config.default_language, "en");

    let tmp = TempDir::new().unwrap();
    let paths = StoragePaths::from_root(tmp.path());
    let storage = JsonFileStorage::new(paths.clone());
    let mut mgr = ProfileManager::load_or_init(storage.clone(), &config.default_language).unwrap();
    let id = mgr.create_profile("Taylor", "fox").unwrap().id;
    assert_eq!(mgr.effective_language(), "en");

    let path = paths.profiles_file();
    let mut old: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    old.as_object_mut()
        .unwrap()
        .remove("global_language")
        .unwrap();
    fs::write(&path, serde_json::to_vec(&old).unwrap()).unwrap();
    let mut restored = ProfileManager::load_or_init(storage.clone(), "en").unwrap();
    assert_eq!(restored.active_profile_id(), Some(id));
    assert_eq!(restored.effective_language(), "en");
    restored.set_global_language("fr").unwrap();
    assert_eq!(
        ProfileManager::load_or_init(storage, "en")
            .unwrap()
            .effective_language(),
        "fr"
    );
}

#[test]
fn localization_loads_all_world_languages_and_plural_declensions() {
    let locales_dir = workspace_root().join("locales");
    let mut i18n = LocalizationManager::load_from_dir(&locales_dir, "en").unwrap();

    // English is active by default and all 7 bundled world languages are discovered.
    assert_eq!(i18n.active_locale(), "en");
    let codes: Vec<&str> = i18n
        .available_locales()
        .iter()
        .map(|l| l.code.as_str())
        .collect();
    for expected in ["de", "en", "es", "fr", "ja", "ru", "zh-CN"] {
        assert!(codes.contains(&expected), "missing locale {expected}");
    }

    assert_eq!(i18n.tr("question-what-time"), "What time is it?");
    assert_eq!(i18n.period_label(DayPeriod::Day), "Day & Evening");
    assert_eq!(i18n.period_label(DayPeriod::Night), "Night & Morning");
    assert_eq!(i18n.format_hours(1), "1 hour");
    assert_eq!(i18n.format_hours(5), "5 hours");
    assert_eq!(i18n.format_correct_answers(1), "1 correct answer");
    assert_eq!(i18n.format_correct_answers(4), "4 correct answers");

    // Switch to Russian via regional subtag fallback ("ru-RU" -> "ru").
    i18n.set_locale("ru-RU").unwrap();
    assert_eq!(i18n.active_locale(), "ru");
    assert_eq!(i18n.tr("question-what-time"), "Который час?");
    assert_eq!(i18n.tr("button-answer"), "Ответить");
    assert_eq!(i18n.period_label(DayPeriod::Day), "День и вечер");
    assert_eq!(i18n.period_label(DayPeriod::Night), "Ночь и утро");

    // Russian plural declensions (one / few / many).
    assert_eq!(i18n.format_hours(1), "1 час");
    assert_eq!(i18n.format_hours(2), "2 часа");
    assert_eq!(i18n.format_hours(5), "5 часов");
    assert_eq!(i18n.format_hours(21), "21 час");
    assert_eq!(i18n.format_minutes(1), "1 минута");
    assert_eq!(i18n.format_minutes(3), "3 минуты");
    assert_eq!(i18n.format_minutes(15), "15 минут");
    assert_eq!(i18n.format_seconds(1), "1 секунда");
    assert_eq!(i18n.format_seconds(4), "4 секунды");
    assert_eq!(i18n.format_seconds(30), "30 секунд");
    assert_eq!(i18n.format_correct_answers(1), "1 правильный ответ");
    assert_eq!(i18n.format_correct_answers(2), "2 правильных ответа");
    assert_eq!(i18n.format_correct_answers(5), "5 правильных ответов");
    assert_eq!(i18n.format_wrong_answers(1), "1 ошибка");
    assert_eq!(i18n.format_wrong_answers(3), "3 ошибки");
    assert_eq!(i18n.format_wrong_answers(7), "7 ошибок");

    // Verify 12h formatting uses Day/Night (never AM/PM).
    let periods = DayPeriodConfig::default();
    let midnight_ru = i18n.format_time_display(
        GameTime::new(0, 0, 0).unwrap(),
        TimeFormat::TwelveHour,
        false,
        &periods,
    );
    assert_eq!(midnight_ru, "12:00 (Ночь и утро)");
    assert!(!midnight_ru.contains("AM") && !midnight_ru.contains("PM"));

    // Verify no bundled locale uses "AM" or "PM" for period labels.
    for loc in i18n.available_locales().to_vec() {
        i18n.set_locale(&loc.code).unwrap();
        let day = i18n.period_label(DayPeriod::Day);
        let night = i18n.period_label(DayPeriod::Night);
        assert!(
            !day.contains("AM") && !day.contains("PM"),
            "AM/PM found in {}",
            loc.code
        );
        assert!(
            !night.contains("AM") && !night.contains("PM"),
            "AM/PM found in {}",
            loc.code
        );
    }
}

#[test]
fn dropping_a_new_ftl_file_adds_language_with_english_fallback() {
    let tmp = TempDir::new().unwrap();
    fs::write(
        tmp.path().join("en.ftl"),
        "language-name = English\nquestion-what-time = What time is it?\nbutton-answer = Answer\n",
    )
    .unwrap();
    fs::write(
        tmp.path().join("it.ftl"),
        "language-name = Italiano\nquestion-what-time = Che ore sono?\n",
    )
    .unwrap();

    let mut i18n =
        LocalizationManager::load_from_dir(tmp.path(), clock_core::DEFAULT_LANGUAGE).unwrap();
    i18n.set_locale_or_default("it");
    assert_eq!(i18n.tr("question-what-time"), "Che ore sono?");
    // Missing key falls back cleanly to default locale (English).
    assert_eq!(i18n.tr("button-answer"), "Answer");
    // A removed locale must not leave the previous player's UI in Italian.
    i18n.set_locale_or_default("missing");
    assert_eq!(i18n.active_locale(), "en");
    assert_eq!(i18n.tr("question-what-time"), "What time is it?");
}

// ---------------------------------------------------------------------------
// 9. Extensible SceneRegistry & 9-step GameLoopPhase state machine
// ---------------------------------------------------------------------------

struct MockScene(&'static str);

impl SceneDescriptor for MockScene {
    fn metadata(&self) -> SceneMetadata {
        SceneMetadata {
            id: SceneId::new(self.0),
            title_i18n_key: format!("scene-{}-title", self.0),
            description_i18n_key: format!("scene-{}-desc", self.0),
            music_profile_id: self.0.to_string(),
            accent_rgb: [0.9, 0.7, 0.3],
        }
    }
}

#[test]
fn scene_registry_supports_plugin_style_registration_and_loop_transitions() {
    let mut reg = SceneRegistry::new();
    reg.register(&MockScene("desert")).unwrap();
    reg.register(&MockScene("castle")).unwrap();
    reg.register(&MockScene("jungle")).unwrap();

    assert_eq!(reg.len(), 3);
    assert!(reg.register(&MockScene("desert")).is_err());

    let ids: Vec<&str> = reg.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(ids, vec!["desert", "castle", "jungle"]);

    // Verify full 9-step game loop progression.
    let mut phase = GameLoopPhase::CurtainClosing;
    phase = phase.next_phase(None);
    assert_eq!(phase, GameLoopPhase::CurtainOpening);
    phase = phase.next_phase(None);
    assert_eq!(phase, GameLoopPhase::Spinning);
    phase = phase.next_phase(None);
    assert_eq!(phase, GameLoopPhase::PostStopPause);
    phase = phase.next_phase(None);
    assert_eq!(phase, GameLoopPhase::PanelSlidingIn);
    phase = phase.next_phase(None);
    assert_eq!(phase, GameLoopPhase::AwaitingAnswer);

    assert_eq!(phase.next_phase(Some(true)), GameLoopPhase::Celebrating);
    assert_eq!(
        phase.next_phase(Some(false)),
        GameLoopPhase::ShowingCorrection
    );
    assert_eq!(
        GameLoopPhase::Celebrating.next_phase(None),
        GameLoopPhase::PanelSlidingOut
    );
    assert_eq!(
        GameLoopPhase::ShowingCorrection.next_phase(None),
        GameLoopPhase::PanelSlidingOut
    );
    assert_eq!(
        GameLoopPhase::PanelSlidingOut.next_phase(None),
        GameLoopPhase::CurtainClosing
    );
}

#[test]
fn edge_cases_same_target_spin_stage_clamping_and_stale_active_profile() {
    // 1. SpinTrajectory when start == target and extra_full_days == 0 still spins a full 24h day.
    let t = GameTime::new(9, 0, 0).unwrap();
    let traj = SpinTrajectory::plan(t.to_continuous(), t, 0, 2.0);
    assert_approx(
        traj.end_time().total_seconds() - traj.start_time().total_seconds(),
        86_400.0,
        1e-6,
    );
    assert_eq!(traj.sample(2.0).time.to_game_time_rounded(), t);

    // 2. Config shrinking clamps stored difficulty stage safely without panicking.
    let mut short_adaptive = AdaptiveConfig::default();
    short_adaptive.stages.truncate(3); // stages 0..=2
    let mut prog = DifficultyProgress {
        current_stage: 15,
        ..Default::default()
    };
    let tr = prog.record_outcome(true, &short_adaptive);
    assert_eq!(prog.current_stage, 2);
    assert_eq!(tr, DifficultyTransition::Unchanged { stage: 2 });

    // 3. Corrupted/stale active_profile_id in saved JSON recovers cleanly to most recent profile.
    let tmp = TempDir::new().unwrap();
    let paths = StoragePaths::from_root(tmp.path());
    let storage = JsonFileStorage::new(paths.clone());
    let mut mgr = ProfileManager::load_or_init(storage, "en").unwrap();
    let p_id = mgr.create_profile("Masha", "cat").unwrap().id;
    drop(mgr);

    // Overwrite active_profile_id on disk with a random non-existent UUID.
    let raw = fs::read_to_string(paths.profiles_file()).unwrap();
    let mut json: serde_json::Value = serde_json::from_str(&raw).unwrap();
    json["active_profile_id"] = serde_json::Value::String(uuid::Uuid::new_v4().to_string());
    fs::write(
        paths.profiles_file(),
        serde_json::to_string_pretty(&json).unwrap(),
    )
    .unwrap();

    let reloaded = ProfileManager::load_or_init(JsonFileStorage::new(paths), "en").unwrap();
    assert_eq!(reloaded.active_profile_id(), Some(p_id));
}

#[test]
fn all_bundled_locales_have_complete_key_parity() {
    let locales_dir = workspace_root().join("locales");
    let catalog =
        LocalizationManager::load_from_dir(&locales_dir, clock_core::DEFAULT_LANGUAGE).unwrap();

    let required_keys = [
        "language-name",
        "app-title",
        "question-what-time",
        "button-answer",
        "button-play",
        "button-save",
        "button-cancel",
        "button-delete",
        "button-edit",
        "button-back",
        "period-day",
        "period-night",
        "phase-morning",
        "phase-day",
        "phase-evening",
        "phase-night",
        "roller-hours",
        "roller-minutes",
        "roller-seconds",
        "roller-hours-short",
        "roller-minutes-short",
        "roller-seconds-short",
        "settings-panel-width-title",
        "settings-panel-width-desc",
        "settings-spin-title",
        "settings-spin-desc",
        "correction-title",
        "button-next",
        "feedback-correct",
        "profile-title",
        "profile-create",
        "profile-edit",
        "profile-name-label",
        "profile-name-suggestions",
        "profile-avatar-label",
        "profile-language-label",
        "profile-stats-title",
        "settings-title",
        "settings-tab-general",
        "settings-tab-interface",
        "settings-tab-graphics",
        "settings-fps-title",
        "settings-fps-desc",
        "settings-hints-title",
        "settings-hints-desc",
        "settings-steppers-title",
        "settings-steppers-desc",
        "settings-clock-scale-title",
        "settings-clock-scale-desc",
        "scene-select-title",
        "scene-desert-title",
        "scene-desert-desc",
        "scene-castle-title",
        "scene-castle-desc",
        "scene-maya_jungle-title",
        "scene-maya_jungle-desc",
        "scene-aquarium-title",
        "scene-aquarium-desc",
        "scene-beach-title",
        "scene-beach-desc",
        "scene-mountains-title",
        "scene-mountains-desc",
        "scene-north_pole-title",
        "scene-north_pole-desc",
        "scene-railway-title",
        "scene-railway-desc",
        "scene-sky_harbor-title",
        "scene-sky_harbor-desc",
        "scene-japanese_garden-title",
        "scene-japanese_garden-desc",
        "scene-fairy_forest-title",
        "scene-fairy_forest-desc",
        "scene-cozy_farm-title",
        "scene-cozy_farm-desc",
        "scene-spaceport-title",
        "scene-spaceport-desc",
    ];

    for loc in catalog.available_locales() {
        // Test each file in isolation so English fallback cannot mask missing translations.
        let source = fs::read_to_string(locales_dir.join(format!("{}.ftl", loc.code))).unwrap();
        let i18n = LocalizationManager::from_entries(&[(&loc.code, &source)], &loc.code).unwrap();
        let suggestions = i18n.tr("profile-name-suggestions");
        assert_eq!(suggestions.split(',').count(), 6, "{}", loc.code);
        assert!(suggestions.split(',').all(|name| !name.trim().is_empty()));
        for &key in &required_keys {
            let val = i18n.tr(key);
            assert_ne!(
                val, key,
                "locale '{}' is missing translation for key '{key}'",
                loc.code
            );
            assert!(
                !val.trim().is_empty(),
                "locale '{}' has empty translation for '{key}'",
                loc.code
            );
        }
        // Parameterized / plural keys must format cleanly without raw key leakage.
        for sample in [
            i18n.tr_param("feedback-level-up", "stage", "2"),
            i18n.tr_param("feedback-level-down", "stage", "1"),
            i18n.format_hours(1),
            i18n.format_hours(5),
            i18n.format_minutes(2),
            i18n.format_seconds(10),
            i18n.format_correct_answers(3),
            i18n.format_wrong_answers(2),
            i18n.format_streak(4),
        ] {
            assert!(!sample.is_empty());
            assert!(
                !sample.contains("{ $"),
                "unresolved placeholder in '{}': {sample}",
                loc.code
            );
        }
    }
}

#[test]
fn panel_percent_snaps_external_values_but_rejects_invalid_config() {
    for (raw, expected) in [
        (0, 20),
        (22, 20),
        (23, 25),
        (33, 35),
        (50, 50),
        (999, 50),
        (u16::MAX, 50),
    ] {
        assert_eq!(clock_core::snap_answer_panel_width_percent(raw), expected);
        let layout = LayoutConfig {
            answer_panel_width_percent: raw,
            ..Default::default()
        };
        assert_eq!(
            layout.answer_panel_width_ratio(),
            f32::from(expected) / 100.
        );
        assert_eq!(layout.validate().is_ok(), raw == expected);
    }
    let config = GameConfig::default().to_toml_string().unwrap();
    for (ratio, expected) in [("0.4", 40), ("0.33", 35), ("0.2", 20)] {
        let old = config.replace(
            "answer_panel_width_percent = 40",
            &format!("answer_panel_width_ratio = {ratio}"),
        );
        let migrated = GameConfig::from_toml_str(&old).unwrap();
        assert_eq!(migrated.layout.answer_panel_width_percent, expected);
        assert!(
            !migrated
                .to_toml_string()
                .unwrap()
                .contains("answer_panel_width_ratio")
        );
    }
}

#[test]
fn old_saves_and_unknown_resolution_presets_keep_the_original_density() {
    use clock_core::{RenderResolution, SaveData};

    let mut json = serde_json::to_value(SaveData::new("en")).unwrap();
    json.as_object_mut()
        .unwrap()
        .remove("render_resolution")
        .unwrap();
    for saved in [None, Some("future-preset")] {
        if let Some(value) = saved {
            json["render_resolution"] = serde_json::json!(value);
        }
        let data: SaveData = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(data.render_resolution, RenderResolution::Maximum);
        assert_eq!(data.schema_version, 1);
    }
}

#[test]
fn panel_width_is_global_persistent_and_compatible_with_v1() {
    let mut old = serde_json::to_value(clock_core::SaveData::new("en")).unwrap();
    old.as_object_mut()
        .unwrap()
        .remove("answer_panel_width_percent")
        .unwrap();
    let restored: clock_core::SaveData = serde_json::from_value(old).unwrap();
    assert_eq!(restored.answer_panel_width_percent, 40);
    assert_eq!(restored.schema_version, 1);
    let tmp = TempDir::new().unwrap();
    let load = || {
        ProfileManager::load_or_init(
            JsonFileStorage::new(StoragePaths::from_root(tmp.path())),
            "en",
        )
        .unwrap()
    };
    let mut manager = load();
    assert_eq!(manager.set_answer_panel_width_percent(33).unwrap(), 35);
    manager.create_profile("Alex", "fox").unwrap();
    assert_eq!(load().answer_panel_width_percent(), 35);
}

#[test]
fn dial_hints_match_each_printed_scale_and_the_answer_format() {
    let mut stage = default_difficulty_stages()[0].clone();
    stage.show_second_hand = true;
    stage.time_format = TimeFormat::TwentyFourHour;
    for hours in [
        HourLabels::All,
        HourLabels::Cardinals,
        HourLabels::TopOnly,
        HourLabels::None,
    ] {
        stage.hour_labels = hours;
        for rim in [
            MinuteLabels::EveryFive,
            MinuteLabels::Quarters,
            MinuteLabels::None,
        ] {
            stage.minute_labels = rim;
            for minute in 0..60 {
                let hour = minute % 24;
                let second = 59 - minute;
                let time = GameTime::new(hour, minute, second).unwrap();
                let values = stage.missing_dial_labels(time);
                assert_eq!(
                    values[0].is_none(),
                    hours.visible_hours().contains(&time.hour_12())
                );
                assert_eq!(values[1].is_none(), rim.visible_minutes().contains(&minute));
                assert_eq!(values[2].is_none(), rim.visible_minutes().contains(&second));
            }
        }
    }
    let midnight = GameTime::new(0, 0, 0).unwrap();
    let last = GameTime::new(23, 59, 58).unwrap();
    assert_eq!(stage.missing_dial_labels(midnight), [Some(0); 3]);
    assert_eq!(
        stage.missing_dial_labels(last),
        [Some(23), Some(59), Some(58)]
    );
    stage.show_second_hand = false;
    stage.time_format = TimeFormat::TwelveHour;
    assert_eq!(
        stage.missing_dial_labels(midnight),
        [Some(12), Some(0), None]
    );
    assert_eq!(stage.missing_dial_labels(last), [Some(11), Some(59), None]);
    stage.hour_labels = HourLabels::TopOnly;
    stage.minute_labels = MinuteLabels::Quarters;
    assert_eq!(stage.missing_dial_labels(midnight), [None; 3]);
}

#[test]
fn hints_are_opt_in_and_old_saves_follow_the_config() {
    let source = fs::read_to_string(workspace_root().join("config/default_config.toml")).unwrap();
    assert!(!GameConfig::default().hints_enabled);
    assert!(!GameConfig::from_toml_str(&source).unwrap().hints_enabled);
    assert!(
        !GameConfig::from_toml_str(&source.replace("hints_enabled = false", ""))
            .unwrap()
            .hints_enabled
    );
    let cfg =
        GameConfig::from_toml_str(&source.replace("hints_enabled = false", "hints_enabled = true"))
            .unwrap();
    assert!(cfg.hints_enabled);
    let tmp = TempDir::new().unwrap();
    let paths = StoragePaths::from_root(tmp.path());
    paths.ensure_dirs().unwrap();
    fs::write(
        paths.profiles_file(),
        r#"{"schema_version":1,"active_profile_id":null,"global_language":"de","profiles":[]}"#,
    )
    .unwrap();
    let storage = JsonFileStorage::new(paths);
    let mut mgr = ProfileManager::load_or_init(storage.clone(), "en").unwrap();
    assert_eq!(mgr.hints_enabled(), None);
    assert!(mgr.hints_enabled().unwrap_or(cfg.hints_enabled));
    mgr.set_hints_enabled(false).unwrap();
    let saved = ProfileManager::load_or_init(storage, "en").unwrap();
    assert_eq!(saved.hints_enabled(), Some(false));
    assert_eq!(saved.effective_language(), "de");
}

#[test]
fn in_memory_and_boxed_profile_storage_round_trip() {
    let storage = clock_core::InMemoryStorage::new();
    let mut mgr = ProfileManager::load_or_init(storage, "en")
        .unwrap()
        .into_boxed();
    let id = mgr.create_profile("Luna", "owl").unwrap().id;
    mgr.set_global_language("ru").unwrap();
    mgr.set_answer_panel_width_percent(35).unwrap();
    assert_eq!(mgr.active_profile_id(), Some(id));
    assert_eq!(mgr.effective_language(), "ru");
    assert_eq!(mgr.answer_panel_width_percent(), 35);
}

#[test]
fn roller_steppers_default_on_and_persist_in_saves() {
    let source = fs::read_to_string(workspace_root().join("config/default_config.toml")).unwrap();
    assert!(GameConfig::default().roller_steppers_enabled);
    assert!(
        GameConfig::from_toml_str(&source)
            .unwrap()
            .roller_steppers_enabled
    );
    assert!(
        GameConfig::from_toml_str(&source.replace("roller_steppers_enabled = true", ""))
            .unwrap()
            .roller_steppers_enabled
    );
    let disabled_cfg = GameConfig::from_toml_str(&source.replace(
        "roller_steppers_enabled = true",
        "roller_steppers_enabled = false",
    ))
    .unwrap();
    assert!(!disabled_cfg.roller_steppers_enabled);

    let tmp = TempDir::new().unwrap();
    let paths = StoragePaths::from_root(tmp.path());
    let storage = JsonFileStorage::new(paths);
    let mut mgr = ProfileManager::load_or_init(storage.clone(), "en").unwrap();
    assert_eq!(mgr.roller_steppers_enabled(), None);
    mgr.set_roller_steppers_enabled(false).unwrap();
    let reloaded = ProfileManager::load_or_init(storage, "en").unwrap();
    assert_eq!(reloaded.roller_steppers_enabled(), Some(false));
}

#[test]
fn fps_counter_defaults_off_and_persists_in_saves() {
    let source = fs::read_to_string(workspace_root().join("config/default_config.toml")).unwrap();
    assert!(!GameConfig::default().fps_counter_enabled);
    assert!(
        !GameConfig::from_toml_str(&source)
            .unwrap()
            .fps_counter_enabled
    );
    assert!(
        !GameConfig::from_toml_str(&source.replace("fps_counter_enabled = false", ""))
            .unwrap()
            .fps_counter_enabled
    );
    let enabled_cfg = GameConfig::from_toml_str(
        &source.replace("fps_counter_enabled = false", "fps_counter_enabled = true"),
    )
    .unwrap();
    assert!(enabled_cfg.fps_counter_enabled);

    let tmp = TempDir::new().unwrap();
    let paths = StoragePaths::from_root(tmp.path());
    let storage = JsonFileStorage::new(paths);
    let mut mgr = ProfileManager::load_or_init(storage.clone(), "en").unwrap();
    assert_eq!(mgr.fps_counter_enabled(), None);
    mgr.set_fps_counter_enabled(true).unwrap();
    let reloaded = ProfileManager::load_or_init(storage, "en").unwrap();
    assert_eq!(reloaded.fps_counter_enabled(), Some(true));
}

#[test]
fn profile_stage_can_be_adjusted_with_clamping_and_persists() {
    let tmp = TempDir::new().unwrap();
    let storage = JsonFileStorage::new(StoragePaths::from_root(tmp.path()));
    let mut mgr = ProfileManager::load_or_init(storage.clone(), "en").unwrap();
    let id = mgr.create_profile("Leo", "lion").unwrap().id;
    let total_stages = 20;

    // Clamped at minimum stage 0.
    assert_eq!(
        mgr.adjust_profile_stage(id, -1, total_stages).unwrap(),
        (0, false)
    );
    // Increment twice -> stage 2.
    assert_eq!(
        mgr.adjust_profile_stage(id, 1, total_stages).unwrap(),
        (1, true)
    );
    assert_eq!(
        mgr.adjust_profile_stage(id, 1, total_stages).unwrap(),
        (2, true)
    );
    // Decrement once -> stage 1.
    assert_eq!(
        mgr.adjust_profile_stage(id, -1, total_stages).unwrap(),
        (1, true)
    );
    // Jump to max and clamp.
    assert_eq!(
        mgr.adjust_profile_stage(id, 50, total_stages).unwrap(),
        (19, true)
    );
    assert_eq!(
        mgr.adjust_profile_stage(id, 1, total_stages).unwrap(),
        (19, false)
    );

    let reloaded = ProfileManager::load_or_init(storage, "en").unwrap();
    let profile = reloaded.profiles().iter().find(|p| p.id == id).unwrap();
    assert_eq!(profile.difficulty.current_stage, 19);
    assert_eq!(profile.stats.highest_stage_reached, 19);
}

#[test]
fn profile_stage_lock_pauses_adaptation_but_preserves_scores_and_other_profiles() {
    let temp = TempDir::new().unwrap();
    let load = || {
        ProfileManager::load_or_init(
            JsonFileStorage::new(StoragePaths::from_root(temp.path())),
            "en",
        )
        .unwrap()
    };
    let cfg = GameConfig::default().adaptive;
    let mut pm = load();
    let a = pm.create_profile("Sam", "fox").unwrap().id;
    let b = pm.create_profile("Mia", "lion").unwrap().id;
    pm.select_profile(a).unwrap();
    pm.adjust_profile_stage(a, 3, cfg.stages.len()).unwrap();
    let mut legacy = serde_json::to_value(pm.active_profile().unwrap()).unwrap();
    legacy.as_object_mut().unwrap().remove("stage_locked");
    assert!(
        !serde_json::from_value::<clock_core::Profile>(legacy)
            .unwrap()
            .stage_locked
    );
    pm.set_stage_locked(a, true).unwrap();
    let mut pm = load();
    assert!(pm.active_profile().unwrap().stage_locked);
    for delta in [-1, 1] {
        assert_eq!(
            pm.adjust_profile_stage(a, delta, cfg.stages.len()).unwrap(),
            (3, false)
        );
        for _ in 0..20 {
            assert_eq!(
                pm.record_attempt(delta > 0, &cfg).unwrap(),
                DifficultyTransition::Unchanged { stage: 3 }
            );
        }
    }
    let profile = pm.active_profile().unwrap();
    assert_eq!(
        (profile.stats.total_correct, profile.stats.total_wrong),
        (20, 20)
    );
    assert!(profile.difficulty.recent_results.is_empty());
    pm.select_profile(b).unwrap();
    assert!(!pm.active_profile().unwrap().stage_locked);
    assert_eq!(
        pm.adjust_profile_stage(b, 1, cfg.stages.len()).unwrap(),
        (1, true)
    );
    pm.select_profile(a).unwrap();
    pm.set_stage_locked(a, false).unwrap();
    let mut pm = load();
    assert!(!pm.active_profile().unwrap().stage_locked);
    for _ in 0..cfg.thresholds.promote_streak {
        pm.record_attempt(true, &cfg).unwrap();
    }
    assert_eq!(pm.active_profile().unwrap().difficulty.current_stage, 4);
}

#[test]
fn task_periods_change_at_six_hour_boundaries_even_on_sparse_stages() {
    use TimeOfDayPhase::*;
    for (hour, phase, preceding) in [
        (0, Night, Evening),
        (6, Morning, Night),
        (12, Day, Morning),
        (18, Evening, Day),
    ] {
        assert_eq!(GameTime::new(hour, 0, 0).unwrap().task_phase(), phase);
        assert_eq!(
            GameTime::new((hour + 23) % 24, 59, 59)
                .unwrap()
                .task_phase(),
            preceding
        );
    }
    let mut stage = default_difficulty_stages().pop().unwrap();
    stage.time_format = TimeFormat::TwentyFourHour;
    let mut rng = StdRng::seed_from_u64(9);
    for step in [1, 2, 3, 4, 6, 8, 12] {
        stage.hour_roller_step = step;
        stage.validate().unwrap();
        for h in 0..24 {
            let prev = GameTime::new(h, 59, 59).unwrap();
            let next = stage.generate_task_time(&mut rng, Some(prev));
            assert!(stage.is_valid_task_time(next));
            assert_ne!(next.task_phase(), prev.task_phase());
        }
    }
    stage.hour_roller_step = 24;
    assert!(stage.validate().is_err());
}

#[test]
fn spin_saves_time_for_observing_the_last_six_hours() {
    let duration = GameConfig::default().game_loop.spin_duration_seconds;
    assert_eq!(duration, 6.);
    for hour in [0, 23] {
        let trajectory = SpinTrajectory::plan(
            GameTime::new(0, 0, 0).unwrap().to_continuous(),
            GameTime::new(hour, 0, 0).unwrap(),
            1,
            duration,
        );
        let remaining = |seconds| {
            trajectory.end_time().total_seconds() - trajectory.sample(seconds).time.total_seconds()
        };
        assert!(remaining(duration - 3.3) > 21600.);
        assert!(remaining(duration - 2.6) < 21600.);
        assert!(remaining(duration - 0.5) < 45.);
        let mut previous = 1.;
        for step in 25..=100 {
            let speed = trajectory
                .sample(duration * step as f32 / 100.)
                .speed_intensity;
            assert!(speed <= previous);
            previous = speed;
        }
        assert_eq!(previous, 0.);
    }
}
