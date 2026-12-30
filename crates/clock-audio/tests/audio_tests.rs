use std::time::Duration;

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use bevy::window::{PrimaryWindow, WindowResolution};
use clock_audio::backend::AudioOutputBackend;
use clock_audio::dsp::soft_limit;
use clock_audio::engine::{AudioCommand, AudioSynthEngine};
use clock_audio::music::{LoopVoiceRole, MusicProfileRegistry, default_storybook_profile};
use clock_audio::voice::{AudioBus, NoteTrigger, Timbre, VoicePool};
use clock_audio::{AppClockAudioExt, ClockAudioPlugin, ProceduralAudioResource};
use clock_core::{AudioConfig, AudioCue, GameConfig, GameLoopPhase, LocalizationManager, SceneId};
use clock_engine::ClockEnginePlugin;
use clock_engine::game_loop::GameLoopState;
use clock_engine::resources::AudioCueMessage;

const TEST_SR: f32 = 44_100.0;

fn rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum_sq: f32 = samples.iter().map(|s| s * s).sum();
    (sum_sq / samples.len() as f32).sqrt()
}

fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0_f32, |acc, &s| acc.max(s.abs()))
}

#[test]
fn all_procedural_timbres_render_finite_bounded_audio() {
    let all_timbres = [
        Timbre::Alphorn,
        Timbre::Cowbell,
        Timbre::MountainGuitar,
        Timbre::Marimba,
        Timbre::Ocarina,
        Timbre::SlitDrum,
        Timbre::Shaker,
        Timbre::Waterfall,
        Timbre::MusicBoxBell,
        Timbre::OudPluck,
        Timbre::DesertFlute,
        Timbre::Qanun,
        Timbre::RiqJingle,
        Timbre::LutePluck,
        Timbre::CastleBrass,
        Timbre::WarmPad,
        Timbre::SoftBass,
        Timbre::WoodTick,
        Timbre::FrameDrum,
        Timbre::NoiseBrush,
        Timbre::Celesta,
        Timbre::HarpPluck,
        Timbre::Accordion,
        Timbre::Koto,
        Timbre::Shakuhachi,
        Timbre::Banjo,
        Timbre::Fiddle,
        Timbre::NylonGuitar,
        Timbre::SynthLead,
        Timbre::SteamWhistle,
        Timbre::Gong,
        Timbre::Vibraphone,
        Timbre::FeltPiano,
        Timbre::ChamberStrings,
        Timbre::CrystalChime,
    ];

    for timbre in all_timbres {
        let mut pool = VoicePool::new();
        pool.trigger(NoteTrigger {
            timbre,
            freq_hz: 440.0,
            pitch_end_hz: Some(220.0),
            velocity: 0.7,
            duration_sec: 0.25,
            pan: 0.1,
            reverb_send: 0.2,
            bus: AudioBus::Sfx,
            custom_adsr: None,
        });
        assert_eq!(pool.active_voice_count(), 1);

        let mut samples = Vec::with_capacity(8_820);
        for _ in 0..8_820 {
            let (_, _, sl, sr, _, _) = pool.render_buses(1.0 / TEST_SR, TEST_SR, 1.0, 1.0);
            assert!(sl.is_finite() && sr.is_finite(), "NaN/Inf in {timbre:?}");
            samples.push(sl);
            samples.push(sr);
        }

        let r = rms(&samples);
        assert!(r > 0.005, "timbre {timbre:?} produced near-silent RMS {r}");
    }
}

#[test]
fn all_audio_cues_produce_audible_soft_limited_stereo_output() {
    let cues = [
        AudioCue::ClockTick,
        AudioCue::SpinTick,
        AudioCue::RollerStep,
        AudioCue::PeriodToggle,
        AudioCue::ButtonClick,
        AudioCue::CurtainWhoosh,
        AudioCue::VictoryMarch,
        AudioCue::SadMelody,
        AudioCue::StagePromoted,
    ];

    for cue in cues {
        let mut engine = AudioSynthEngine::new(TEST_SR, AudioConfig::default());
        engine.apply_command(AudioCommand::SetMusicEnabled(false));
        engine.apply_command(AudioCommand::PlayCue {
            cue,
            spin_intensity: 0.75,
            is_day_period: true,
        });

        // Render 0.45s of stereo audio (interleaved).
        let mut buf = vec![0.0_f32; (TEST_SR as usize * 45 / 100) * 2];
        engine.render_interleaved_f32(&mut buf, 2);

        for &s in &buf {
            assert!(s.is_finite(), "non-finite sample in cue {cue:?}");
        }
        assert!(
            peak(&buf) <= 1.0,
            "cue {cue:?} exceeded limiter ceiling: {}",
            peak(&buf)
        );
        assert!(
            rms(&buf) > 0.002,
            "cue {cue:?} produced silent output (RMS={})",
            rms(&buf)
        );
    }
}

#[test]
fn scene_music_profiles_produce_distinct_arrangements_and_duck_during_jingles() {
    let reg = MusicProfileRegistry::default();
    let all_profiles = [
        "default",
        "desert",
        "castle",
        "maya_jungle",
        "aquarium",
        "beach",
        "mountains",
        "north_pole",
        "railway",
        "sky_harbor",
        "japanese_garden",
        "fairy_forest",
        "cozy_farm",
        "spaceport",
    ];
    for expected_id in all_profiles {
        assert!(
            reg.contains(expected_id),
            "missing music profile {expected_id}"
        );
    }

    let render_profile = |id: &str| -> Vec<f32> {
        let mut engine = AudioSynthEngine::new(TEST_SR, AudioConfig::default());
        engine.apply_command(AudioCommand::SetSceneProfile(id.to_string()));
        engine.apply_command(AudioCommand::SetDaylightFactor(1.0));
        let mut buf = vec![0.0_f32; (TEST_SR as usize) * 2]; // 1 second stereo
        engine.render_interleaved_f32(&mut buf, 2);
        buf
    };

    let mut rendered = Vec::new();
    for id in all_profiles {
        let buf = render_profile(id);
        assert!(
            rms(&buf) > 0.006,
            "{id} music profile too quiet: {}",
            rms(&buf)
        );
        assert!(peak(&buf) <= 1.0, "{id} music profile clipped");
        rendered.push((id, buf));
    }

    // Ensure distinct scenes sound genuinely distinct from each other.
    let buf_desert = &rendered.iter().find(|(id, _)| *id == "desert").unwrap().1;
    let buf_castle = &rendered.iter().find(|(id, _)| *id == "castle").unwrap().1;
    let buf_railway = &rendered.iter().find(|(id, _)| *id == "railway").unwrap().1;
    let buf_jp = &rendered
        .iter()
        .find(|(id, _)| *id == "japanese_garden")
        .unwrap()
        .1;

    let diff_dc: f32 = buf_desert
        .iter()
        .zip(buf_castle.iter())
        .map(|(a, b)| (a - b).abs())
        .sum::<f32>()
        / buf_desert.len() as f32;
    assert!(diff_dc > 0.01, "desert and castle music must be distinct");

    let diff_rj: f32 = buf_railway
        .iter()
        .zip(buf_jp.iter())
        .map(|(a, b)| (a - b).abs())
        .sum::<f32>()
        / buf_railway.len() as f32;
    assert!(
        diff_rj > 0.01,
        "railway and japanese_garden music must be distinct"
    );

    // Verify dynamic registration of a brand-new scene profile ("jungle") without modifying clock-audio.
    let mut engine = AudioSynthEngine::new(TEST_SR, AudioConfig::default());
    let mut jungle = default_storybook_profile();
    jungle.id = "jungle".to_string();
    jungle.bpm = 118.0;
    engine.apply_command(AudioCommand::RegisterProfile(Box::new(jungle)));
    engine.apply_command(AudioCommand::SetSceneProfile("jungle".to_string()));
    assert!(engine.registry().contains("jungle"));
    assert_eq!(engine.active_profile_id(), "jungle");

    // Trigger StagePromoted + VictoryMarch together: both harmonize & background music ducks smoothly!
    engine.apply_command(AudioCommand::PlayCue {
        cue: AudioCue::StagePromoted,
        spin_intensity: 0.0,
        is_day_period: true,
    });
    engine.apply_command(AudioCommand::PlayCue {
        cue: AudioCue::VictoryMarch,
        spin_intensity: 0.0,
        is_day_period: true,
    });
    assert!(engine.is_jingle_playing());

    // Advance 0.35s -> background music must be ducked below 0.35.
    let mut duck_buf = vec![0.0_f32; (TEST_SR as usize * 35 / 100) * 2];
    engine.render_interleaved_f32(&mut duck_buf, 2);
    assert!(
        engine.music_duck_gain() < 0.35,
        "expected ducked music gain, got {}",
        engine.music_duck_gain()
    );
    assert!(peak(&duck_buf) <= 1.0);

    // Advance 2.6s -> victory march finishes and music ducking recovers smoothly toward 1.0.
    let mut recover_buf = vec![0.0_f32; (TEST_SR as usize * 26 / 10) * 2];
    engine.render_interleaved_f32(&mut recover_buf, 2);
    assert!(!engine.is_jingle_playing());
    assert!(
        engine.music_duck_gain() > 0.85,
        "expected recovered music gain, got {}",
        engine.music_duck_gain()
    );
}

fn headless_audio_app(cfg: GameConfig, stage_index: usize) -> App {
    let i18n = LocalizationManager::from_entries(
        &[("en", "language-name = English\napp-title = Sunny Clock\n")],
        "en",
    )
    .unwrap();

    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .init_resource::<Assets<ColorMaterial>>();

    app.world_mut().spawn((
        Window {
            resolution: WindowResolution::new(1280, 720),
            ..default()
        },
        PrimaryWindow,
    ));

    app.add_plugins((
        ClockEnginePlugin::new(cfg, i18n)
            .with_initial_scene(SceneId::new("base_sky"))
            .with_initial_stage(stage_index)
            .with_seed(7),
        ClockAudioPlugin { headless: true },
    ));
    app
}

#[test]
fn second_hand_keeps_the_stop_cue_but_never_ticks_while_awaiting_an_answer() {
    let cfg = GameConfig::default();
    let first_seconds = cfg
        .adaptive
        .stages
        .iter()
        .position(|stage| stage.show_second_hand)
        .expect("the progression should introduce seconds");
    let mut app = headless_audio_app(cfg, first_seconds);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        250,
    )));
    app.update();
    let (backend, rx) = AudioOutputBackend::headless_silent();
    app.insert_resource(ProceduralAudioResource::from_backend(backend));

    // Follow a real spin, then wait through several one-second intervals.
    let mut tick_phases = Vec::new();
    for _ in 0..80 {
        app.update();
        for command in rx.try_iter() {
            if let AudioCommand::PlayCue {
                cue: AudioCue::ClockTick,
                ..
            } = command
            {
                tick_phases.push(app.world().resource::<GameLoopState>().phase);
            }
        }
        let state = app.world().resource::<GameLoopState>();
        if state.phase == GameLoopPhase::AwaitingAnswer && state.phase_elapsed >= 3.0 {
            break;
        }
    }
    let state = app.world().resource::<GameLoopState>();
    assert_eq!(state.phase, GameLoopPhase::AwaitingAnswer);
    assert!(state.phase_elapsed >= 3.0);
    assert_eq!(tick_phases, [GameLoopPhase::PostStopPause]);
}

#[test]
fn bevy_audio_plugin_forwards_cues_and_custom_scene_profiles_in_post_update() {
    let mut app = headless_audio_app(GameConfig::default(), 0);
    let (silent_backend, rx) = AudioOutputBackend::headless_silent();
    let mut custom_profile = default_storybook_profile();
    custom_profile.id = "beach".to_string();
    app.register_music_profile(custom_profile);

    // Replace headless backend with our inspectable receiver channel right after Startup.
    app.update();
    app.insert_resource(ProceduralAudioResource::from_backend(silent_backend));

    app.world_mut()
        .write_message(AudioCueMessage(AudioCue::RollerStep));
    app.world_mut()
        .write_message(AudioCueMessage(AudioCue::VictoryMarch));
    app.update();

    let received: Vec<AudioCommand> = rx.try_iter().collect();
    let has_roller = received.iter().any(|c| {
        matches!(
            c,
            AudioCommand::PlayCue {
                cue: AudioCue::RollerStep,
                ..
            }
        )
    });
    let has_victory = received.iter().any(|c| {
        matches!(
            c,
            AudioCommand::PlayCue {
                cue: AudioCue::VictoryMarch,
                ..
            }
        )
    });
    let has_scene_sync = received
        .iter()
        .any(|c| matches!(c, AudioCommand::SetSceneProfile(id) if id == "default"));

    assert!(
        has_roller,
        "RollerStep cue should be forwarded to audio backend"
    );
    assert!(
        has_victory,
        "VictoryMarch cue should be forwarded to audio backend"
    );
    assert!(
        has_scene_sync,
        "Active scene music profile should be synced"
    );
}

#[test]
fn desert_rich_eastern_loop_spans_10_to_20_seconds_and_loops_seamlessly() {
    let reg = MusicProfileRegistry::default();
    let desert = reg.get("desert");
    let rich = desert
        .rich_loop
        .as_ref()
        .expect("desert profile must define a multi-instrument rich_loop");

    assert!(
        (10.0..=20.0).contains(&rich.duration_sec),
        "desert loop duration should be 10..20s, got {}s",
        rich.duration_sec
    );
    assert!(
        rich.notes.len() >= 180,
        "desert loop should have rich multi-layer instrumentation, got {} notes",
        rich.notes.len()
    );
    // Notes must be strictly non-decreasing in start_sec for O(1) audio-thread cursor lookup.
    for pair in rich.notes.windows(2) {
        assert!(
            pair[0].note.start_sec <= pair[1].note.start_sec,
            "rich_loop notes must be sorted by start_sec"
        );
    }

    for expected_timbre in [
        Timbre::DesertFlute,
        Timbre::OudPluck,
        Timbre::Qanun,
        Timbre::WarmPad,
        Timbre::SoftBass,
        Timbre::FrameDrum,
        Timbre::RiqJingle,
    ] {
        assert!(
            rich.notes.iter().any(|n| n.note.timbre == expected_timbre),
            "desert rich loop missing expected eastern timbre {expected_timbre:?}"
        );
    }

    // Render 20 full seconds across the 17.78s loop wraparound to verify seamless looping & stability.
    let sr = 22_050.0_f32;
    let mut engine = AudioSynthEngine::new(sr, AudioConfig::default());
    engine.apply_command(AudioCommand::SetSceneProfile("desert".to_string()));
    engine.apply_command(AudioCommand::SetDaylightFactor(1.0));

    let total_frames = (sr as usize) * 20;
    let mut buf = vec![0.0_f32; total_frames * 2];
    engine.render_interleaved_f32(&mut buf, 2);

    assert!(
        buf.iter().all(|s| s.is_finite()),
        "desert loop produced non-finite sample"
    );
    assert!(peak(&buf) <= 1.0, "desert loop clipped past limiter");

    // Check first second, mid B-section (10..11s), and post-wrap second (18..19s) are all rich & audible.
    let slice_rms = |sec_start: usize, sec_end: usize| -> f32 {
        let a = sec_start * (sr as usize) * 2;
        let b = sec_end * (sr as usize) * 2;
        rms(&buf[a..b])
    };
    assert!(slice_rms(0, 1) > 0.015, "bar 1 too quiet");
    assert!(slice_rms(10, 11) > 0.015, "section B too quiet");
    assert!(
        slice_rms(18, 19) > 0.015,
        "post-wrap loop restart too quiet"
    );

    // Also verify serene nighttime orchestration stays audible and clean.
    engine.apply_command(AudioCommand::SetDaylightFactor(0.0));
    let mut night_buf = vec![0.0_f32; (sr as usize * 2) * 2];
    engine.render_interleaved_f32(&mut night_buf, 2);
    assert!(night_buf.iter().all(|s| s.is_finite()));
    assert!(peak(&night_buf) <= 1.0);
    assert!(rms(&night_buf) > 0.012, "nighttime desert loop too quiet");
}

#[test]
fn fairy_forest_rich_loop_spans_10_to_20_seconds_and_loops_seamlessly() {
    let reg = MusicProfileRegistry::default();
    let forest = reg.get("fairy_forest");
    let rich = forest
        .rich_loop
        .as_ref()
        .expect("fairy_forest profile must define a multi-instrument rich_loop");

    assert!(
        (10.0..=20.0).contains(&rich.duration_sec),
        "fairy_forest loop duration should be 10..20s, got {}s",
        rich.duration_sec
    );
    assert!(
        rich.notes.len() >= 140,
        "fairy_forest loop should have rich multi-layer orchestration, got {} notes",
        rich.notes.len()
    );
    for pair in rich.notes.windows(2) {
        assert!(
            pair[0].note.start_sec <= pair[1].note.start_sec,
            "rich_loop notes must be sorted ascending by start_sec"
        );
    }

    for expected_timbre in [
        Timbre::HarpPluck,
        Timbre::Celesta,
        Timbre::DesertFlute,
        Timbre::WarmPad,
        Timbre::SoftBass,
        Timbre::MusicBoxBell,
    ] {
        assert!(
            rich.notes.iter().any(|n| n.note.timbre == expected_timbre),
            "fairy_forest rich loop missing expected fairytale timbre {expected_timbre:?}"
        );
    }

    // Render 18 full seconds across the 16.0s loop boundary to verify seamless wraparound.
    let sr = 22_050.0_f32;
    let mut engine = AudioSynthEngine::new(sr, AudioConfig::default());
    engine.apply_command(AudioCommand::SetSceneProfile("fairy_forest".to_string()));
    engine.apply_command(AudioCommand::SetDaylightFactor(1.0));

    let total_frames = (sr as usize) * 18;
    let mut buf = vec![0.0_f32; total_frames * 2];
    engine.render_interleaved_f32(&mut buf, 2);

    assert!(
        buf.iter().all(|s| s.is_finite()),
        "fairy_forest loop produced non-finite sample"
    );
    assert!(peak(&buf) <= 1.0, "fairy_forest loop clipped past limiter");

    let slice_rms = |sec_start: usize, sec_end: usize| -> f32 {
        let a = sec_start * (sr as usize) * 2;
        let b = sec_end * (sr as usize) * 2;
        rms(&buf[a..b])
    };
    assert!(slice_rms(0, 1) > 0.012, "fairy_forest bar 1 too quiet");
    assert!(
        slice_rms(9, 10) > 0.012,
        "fairy_forest B-section flute too quiet"
    );
    assert!(
        slice_rms(16, 17) > 0.012,
        "fairy_forest post-wrap restart too quiet"
    );

    // Verify nighttime lullaby mix stays smooth, finite, and audible.
    engine.apply_command(AudioCommand::SetDaylightFactor(0.0));
    let mut night_buf = vec![0.0_f32; (sr as usize * 2) * 2];
    engine.render_interleaved_f32(&mut night_buf, 2);
    assert!(night_buf.iter().all(|s| s.is_finite()));
    assert!(peak(&night_buf) <= 1.0);
    assert!(
        rms(&night_buf) > 0.010,
        "nighttime fairy_forest loop too quiet"
    );
}

#[test]
fn aquarium_rich_loop_spans_10_to_20_seconds_and_loops_seamlessly() {
    let reg = MusicProfileRegistry::default();
    let aquarium = reg.get("aquarium");
    let rich = aquarium
        .rich_loop
        .as_ref()
        .expect("aquarium profile must define a multi-instrument rich_loop");

    assert!(
        (10.0..=20.0).contains(&rich.duration_sec),
        "aquarium loop duration should be 10..20s, got {}s",
        rich.duration_sec
    );
    assert!(
        rich.notes.len() >= 140,
        "aquarium loop should have rich multi-layer orchestration, got {} notes",
        rich.notes.len()
    );
    for pair in rich.notes.windows(2) {
        assert!(
            pair[0].note.start_sec <= pair[1].note.start_sec,
            "rich_loop notes must be sorted ascending by start_sec"
        );
    }

    for expected_timbre in [
        Timbre::Vibraphone,
        Timbre::HarpPluck,
        Timbre::Celesta,
        Timbre::DesertFlute,
        Timbre::WarmPad,
        Timbre::SoftBass,
        Timbre::MusicBoxBell,
    ] {
        assert!(
            rich.notes.iter().any(|n| n.note.timbre == expected_timbre),
            "aquarium rich loop missing expected underwater timbre {expected_timbre:?}"
        );
    }

    // Render 18 full seconds across the 16.0s loop boundary to verify seamless wraparound.
    let sr = 22_050.0_f32;
    let mut engine = AudioSynthEngine::new(sr, AudioConfig::default());
    engine.apply_command(AudioCommand::SetSceneProfile("aquarium".to_string()));
    engine.apply_command(AudioCommand::SetDaylightFactor(1.0));

    let total_frames = (sr as usize) * 18;
    let mut buf = vec![0.0_f32; total_frames * 2];
    engine.render_interleaved_f32(&mut buf, 2);

    assert!(
        buf.iter().all(|s| s.is_finite()),
        "aquarium loop produced non-finite sample"
    );
    assert!(peak(&buf) <= 1.0, "aquarium loop clipped past limiter");

    let slice_rms = |sec_start: usize, sec_end: usize| -> f32 {
        let a = sec_start * (sr as usize) * 2;
        let b = sec_end * (sr as usize) * 2;
        rms(&buf[a..b])
    };
    assert!(slice_rms(0, 1) > 0.012, "aquarium bar 1 too quiet");
    assert!(
        slice_rms(9, 10) > 0.012,
        "aquarium B-section melody too quiet"
    );
    assert!(
        slice_rms(16, 17) > 0.012,
        "aquarium post-wrap restart too quiet"
    );

    // Verify serene nighttime ocean mix stays smooth, finite, and audible.
    engine.apply_command(AudioCommand::SetDaylightFactor(0.0));
    let mut night_buf = vec![0.0_f32; (sr as usize * 2) * 2];
    engine.render_interleaved_f32(&mut night_buf, 2);
    assert!(night_buf.iter().all(|s| s.is_finite()));
    assert!(peak(&night_buf) <= 1.0);
    assert!(rms(&night_buf) > 0.010, "nighttime aquarium loop too quiet");
}

#[test]
fn wind_timbres_have_pure_tone_without_hiss_and_limiter_is_smooth() {
    use std::f32::consts::TAU;

    // 1. Every wind / brass / reed timbre must produce clean harmonic output without broadband
    //    white-noise hiss across both mid (440 Hz) and high (880 Hz) registers.
    let wind_timbres = [
        Timbre::Fiddle,
        Timbre::Shakuhachi,
        Timbre::DesertFlute,
        Timbre::Ocarina,
        Timbre::WarmPad,
        Timbre::SteamWhistle,
        Timbre::CastleBrass,
        Timbre::Accordion,
        Timbre::ChamberStrings,
        Timbre::FeltPiano,
        Timbre::CrystalChime,
    ];
    // Non-harmonic high-frequency probe bins (Hz) well above the flute/whistle/brass harmonics
    // at 440 Hz and 880 Hz (and outside SteamWhistle's 1.26x / 1.498x ratios).
    let hiss_probes_hz = [
        3_710.0_f32,
        4_670.0,
        5_410.0,
        6_190.0,
        7_130.0,
        8_290.0,
        9_470.0,
        10_830.0,
    ];

    for timbre in wind_timbres {
        for &freq_hz in &[440.0_f32, 880.0_f32] {
            let mut pool = VoicePool::new();
            pool.trigger(NoteTrigger {
                timbre,
                freq_hz,
                pitch_end_hz: None,
                velocity: 0.75,
                duration_sec: 0.50,
                pan: 0.0,
                reverb_send: 0.0,
                bus: AudioBus::Music,
                custom_adsr: None,
            });

            // Skip initial 150 ms attack transient and analyze 200 ms of sustained tone.
            let skip_frames = (TEST_SR * 0.15) as usize;
            let win_frames = (TEST_SR * 0.20) as usize;
            for _ in 0..skip_frames {
                let _ = pool.render_buses(1.0 / TEST_SR, TEST_SR, 1.0, 1.0);
            }
            let mut mono = Vec::with_capacity(win_frames);
            for _ in 0..win_frames {
                let (ml, mr, _, _, _, _) = pool.render_buses(1.0 / TEST_SR, TEST_SR, 1.0, 1.0);
                mono.push((ml + mr) * 0.5);
            }

            let sig_rms = rms(&mono);
            assert!(
                sig_rms > 0.05,
                "{timbre:?} at {freq_hz} Hz sustain too quiet (RMS={sig_rms})"
            );

            // Compute Hann-windowed DFT magnitude at each non-harmonic high-frequency probe bin.
            let n = mono.len() as f32;
            let mut max_hiss_ratio = 0.0_f32;
            for &probe_hz in &hiss_probes_hz {
                let mut re = 0.0_f32;
                let mut im = 0.0_f32;
                let w_step = TAU * probe_hz / TEST_SR;
                for (i, &x) in mono.iter().enumerate() {
                    let hann = 0.5 - 0.5 * (TAU * i as f32 / n).cos();
                    let w = x * hann;
                    let ang = w_step * i as f32;
                    re += w * ang.cos();
                    im -= w * ang.sin();
                }
                let bin_amp = (re * re + im * im).sqrt() * (4.0 / n);
                let ratio = bin_amp / sig_rms;
                max_hiss_ratio = max_hiss_ratio.max(ratio);
            }

            assert!(
                max_hiss_ratio < 0.002,
                "{timbre:?} at {freq_hz} Hz has audible high-frequency hiss (ratio={max_hiss_ratio})"
            );
        }
    }

    // 2. Soft limiter must be strictly monotonic, continuous (no jump at 0.85), and bounded in [-1, 1].
    let mut prev = soft_limit(-3.0);
    for step in -2999..=3000 {
        let x = step as f32 * 0.001;
        let y = soft_limit(x);
        assert!(
            y.is_finite() && y.abs() <= 1.0,
            "soft_limit({x}) = {y} out of bounds"
        );
        assert!(y >= prev - 1e-6, "soft_limit must be monotonic at x={x}");
        assert!(
            (y - prev).abs() <= 0.0015,
            "soft_limit discontinuity detected near x={x}: {prev} -> {y}"
        );
        prev = y;
    }
}

#[test]
fn castle_rich_loop_spans_10_to_20_seconds_and_loops_seamlessly() {
    let reg = MusicProfileRegistry::default();
    let castle = reg.get("castle");
    let rich = castle
        .rich_loop
        .as_ref()
        .expect("castle profile must define a multi-instrument rich_loop");

    assert!(
        (10.0..=20.0).contains(&rich.duration_sec),
        "castle loop duration should be 10..20s, got {}s",
        rich.duration_sec
    );
    assert!(
        rich.notes.len() >= 140,
        "castle loop should have rich multi-layer orchestration, got {} notes",
        rich.notes.len()
    );
    for pair in rich.notes.windows(2) {
        assert!(
            pair[0].note.start_sec <= pair[1].note.start_sec,
            "rich_loop notes must be sorted ascending by start_sec"
        );
    }

    for expected_timbre in [
        Timbre::CastleBrass,
        Timbre::DesertFlute,
        Timbre::LutePluck,
        Timbre::HarpPluck,
        Timbre::Celesta,
        Timbre::WarmPad,
        Timbre::SoftBass,
        Timbre::FrameDrum,
        Timbre::MusicBoxBell,
    ] {
        assert!(
            rich.notes.iter().any(|n| n.note.timbre == expected_timbre),
            "castle rich loop missing expected royal timbre {expected_timbre:?}"
        );
    }

    // Render 18 full seconds across the 16.0s loop boundary to verify seamless wraparound.
    let sr = 22_050.0_f32;
    let mut engine = AudioSynthEngine::new(sr, AudioConfig::default());
    engine.apply_command(AudioCommand::SetSceneProfile("castle".to_string()));
    engine.apply_command(AudioCommand::SetDaylightFactor(1.0));

    let total_frames = (sr as usize) * 18;
    let mut buf = vec![0.0_f32; total_frames * 2];
    engine.render_interleaved_f32(&mut buf, 2);

    assert!(
        buf.iter().all(|s| s.is_finite()),
        "castle loop produced non-finite sample"
    );
    assert!(peak(&buf) <= 1.0, "castle loop clipped past limiter");

    let slice_rms = |sec_start: usize, sec_end: usize| -> f32 {
        let a = sec_start * (sr as usize) * 2;
        let b = sec_end * (sr as usize) * 2;
        rms(&buf[a..b])
    };
    assert!(slice_rms(0, 1) > 0.012, "castle bar 1 too quiet");
    assert!(slice_rms(9, 10) > 0.012, "castle B-section flute too quiet");
    assert!(
        slice_rms(16, 17) > 0.012,
        "castle post-wrap restart too quiet"
    );

    // Verify warm nighttime castle hall mix stays smooth, finite, and audible.
    engine.apply_command(AudioCommand::SetDaylightFactor(0.0));
    let mut night_buf = vec![0.0_f32; (sr as usize * 2) * 2];
    engine.render_interleaved_f32(&mut night_buf, 2);
    assert!(night_buf.iter().all(|s| s.is_finite()));
    assert!(peak(&night_buf) <= 1.0);
    assert!(rms(&night_buf) > 0.010, "nighttime castle loop too quiet");
}

#[test]
fn sky_harbor_rich_waltz_spans_15_to_30_seconds_and_loops_seamlessly() {
    let reg = MusicProfileRegistry::default();
    let sky = reg.get("sky_harbor");
    let rich = sky
        .rich_loop
        .as_ref()
        .expect("sky_harbor profile must define a rich orchestral waltz loop");

    assert!(
        (15.0..=30.0).contains(&rich.duration_sec),
        "sky_harbor loop duration should be 15..30s, got {}s",
        rich.duration_sec
    );
    assert!(
        rich.notes.len() >= 280,
        "sky_harbor loop should have rich multi-section orchestration, got {} notes",
        rich.notes.len()
    );
    for pair in rich.notes.windows(2) {
        assert!(
            pair[0].note.start_sec <= pair[1].note.start_sec,
            "rich_loop notes must be sorted ascending by start_sec"
        );
    }

    for expected_role in [
        LoopVoiceRole::Melody,
        LoopVoiceRole::Ostinato,
        LoopVoiceRole::Sparkle,
        LoopVoiceRole::Pad,
        LoopVoiceRole::Bass,
        LoopVoiceRole::Percussion,
    ] {
        assert!(
            rich.notes.iter().any(|n| n.role == expected_role),
            "sky_harbor rich loop missing voice role {expected_role:?}"
        );
    }

    for expected_timbre in [
        Timbre::Accordion,
        Timbre::DesertFlute,
        Timbre::ChamberStrings,
        Timbre::FeltPiano,
        Timbre::HarpPluck,
        Timbre::Vibraphone,
        Timbre::Celesta,
        Timbre::MusicBoxBell,
        Timbre::WarmPad,
        Timbre::SoftBass,
        Timbre::FrameDrum,
    ] {
        assert!(
            rich.notes.iter().any(|n| n.note.timbre == expected_timbre),
            "sky_harbor rich loop missing orchestral timbre {expected_timbre:?}"
        );
    }

    // Render 26 full seconds across the 24.0s loop wraparound to verify all 4 chapters & seamless restart.
    let sr = 22_050.0_f32;
    let mut engine = AudioSynthEngine::new(sr, AudioConfig::default());
    engine.apply_command(AudioCommand::SetSceneProfile("sky_harbor".to_string()));
    engine.apply_command(AudioCommand::SetDaylightFactor(1.0));

    let total_frames = (sr as usize) * 26;
    let mut buf = vec![0.0_f32; total_frames * 2];
    engine.render_interleaved_f32(&mut buf, 2);

    assert!(
        buf.iter().all(|s| s.is_finite()),
        "sky_harbor loop produced non-finite sample"
    );
    assert!(peak(&buf) <= 1.0, "sky_harbor loop clipped past limiter");

    let slice_rms = |sec_start: usize, sec_end: usize| -> f32 {
        let a = sec_start * (sr as usize) * 2;
        let b = sec_end * (sr as usize) * 2;
        rms(&buf[a..b])
    };
    let rms_a = slice_rms(0, 6);
    let rms_ap = slice_rms(6, 12);
    let rms_b = slice_rms(12, 18);
    let rms_c = slice_rms(18, 24);
    let rms_wrap = slice_rms(24, 26);

    assert!(rms_a > 0.014, "section A too quiet: {rms_a}");
    assert!(rms_ap > 0.016, "section A' too quiet: {rms_ap}");
    assert!(rms_b > 0.020, "section B climax too quiet: {rms_b}");
    assert!(rms_c > 0.014, "section C homecoming too quiet: {rms_c}");
    assert!(rms_wrap > 0.014, "post-wrap restart too quiet: {rms_wrap}");
    // Section B climax should bloom audibly fuller than intimate Section A opening.
    assert!(
        rms_b > rms_a * 1.12,
        "expected dynamic bloom from Section A ({rms_a:.4}) to Section B climax ({rms_b:.4})"
    );

    // Verify stereo width (L and R differ meaningfully across the orchestral panorama).
    let stereo_diff: f32 = buf
        .as_chunks::<2>()
        .0
        .iter()
        .map(|lr| (lr[0] - lr[1]).abs())
        .sum::<f32>()
        / (buf.len() / 2) as f32;
    assert!(
        stereo_diff > 0.004,
        "sky_harbor orchestral mix should have natural stereo width, got {stereo_diff}"
    );

    // Verify dreamy nighttime starlit mix stays smooth, finite, and audible.
    engine.apply_command(AudioCommand::SetDaylightFactor(0.0));
    let mut night_buf = vec![0.0_f32; (sr as usize * 3) * 2];
    engine.render_interleaved_f32(&mut night_buf, 2);
    assert!(night_buf.iter().all(|s| s.is_finite()));
    assert!(peak(&night_buf) <= 1.0);
    assert!(
        rms(&night_buf) > 0.010,
        "nighttime sky_harbor waltz too quiet"
    );

    // Verify bespoke Sky Harbor victory & sad jingles render cleanly.
    for cue in [AudioCue::VictoryMarch, AudioCue::SadMelody] {
        let mut jingle_engine = AudioSynthEngine::new(sr, AudioConfig::default());
        jingle_engine.apply_command(AudioCommand::SetSceneProfile("sky_harbor".to_string()));
        jingle_engine.apply_command(AudioCommand::SetMusicEnabled(false));
        jingle_engine.apply_command(AudioCommand::PlayCue {
            cue,
            spin_intensity: 0.0,
            is_day_period: true,
        });
        let mut jbuf = vec![0.0_f32; (sr as usize * 2) * 2];
        jingle_engine.render_interleaved_f32(&mut jbuf, 2);
        assert!(jbuf.iter().all(|s| s.is_finite()));
        assert!(peak(&jbuf) <= 1.0);
        assert!(rms(&jbuf) > 0.010, "sky_harbor {cue:?} too quiet");
    }
}

#[test]
fn north_pole_rich_winter_suite_spans_15_to_30_seconds_and_loops_seamlessly() {
    let reg = MusicProfileRegistry::default();
    let polar = reg.get("north_pole");
    let rich = polar
        .rich_loop
        .as_ref()
        .expect("north_pole profile must define a rich winter suite loop");

    assert!(
        (15.0..=30.0).contains(&rich.duration_sec),
        "north_pole loop duration should be 15..30s, got {}s",
        rich.duration_sec
    );
    assert!(
        rich.notes.len() >= 280,
        "north_pole loop should have rich 4-chapter orchestration, got {} notes",
        rich.notes.len()
    );
    for pair in rich.notes.windows(2) {
        assert!(
            pair[0].note.start_sec <= pair[1].note.start_sec,
            "rich_loop notes must be sorted ascending by start_sec"
        );
    }

    for expected_role in [
        LoopVoiceRole::Melody,
        LoopVoiceRole::Ostinato,
        LoopVoiceRole::Sparkle,
        LoopVoiceRole::Pad,
        LoopVoiceRole::Bass,
        LoopVoiceRole::Percussion,
    ] {
        assert!(
            rich.notes.iter().any(|n| n.role == expected_role),
            "north_pole rich loop missing voice role {expected_role:?}"
        );
    }

    for expected_timbre in [
        Timbre::Celesta,
        Timbre::CrystalChime,
        Timbre::MusicBoxBell,
        Timbre::DesertFlute,
        Timbre::ChamberStrings,
        Timbre::FeltPiano,
        Timbre::HarpPluck,
        Timbre::Vibraphone,
        Timbre::WarmPad,
        Timbre::SoftBass,
        Timbre::FrameDrum,
    ] {
        assert!(
            rich.notes.iter().any(|n| n.note.timbre == expected_timbre),
            "north_pole rich loop missing winter timbre {expected_timbre:?}"
        );
    }

    // Render 26 full seconds across the 24.0s wrap boundary to verify seamless looping & dynamics.
    let sr = 22_050.0_f32;
    let mut engine = AudioSynthEngine::new(sr, AudioConfig::default());
    engine.apply_command(AudioCommand::SetSceneProfile("north_pole".to_string()));
    engine.apply_command(AudioCommand::SetDaylightFactor(1.0));

    let total_frames = (sr as usize) * 26;
    let mut buf = vec![0.0_f32; total_frames * 2];
    engine.render_interleaved_f32(&mut buf, 2);

    assert!(
        buf.iter().all(|s| s.is_finite()),
        "north_pole loop produced non-finite sample"
    );
    assert!(peak(&buf) <= 1.0, "north_pole loop clipped past limiter");

    let slice_rms = |sec_start: usize, sec_end: usize| -> f32 {
        let a = sec_start * (sr as usize) * 2;
        let b = sec_end * (sr as usize) * 2;
        rms(&buf[a..b])
    };
    let rms_a = slice_rms(0, 6);
    let rms_ap = slice_rms(6, 12);
    let rms_b = slice_rms(12, 18);
    let rms_c = slice_rms(18, 24);
    let rms_wrap = slice_rms(24, 26);

    assert!(rms_a > 0.012, "chapter A too quiet: {rms_a}");
    assert!(rms_ap > 0.015, "chapter A' too quiet: {rms_ap}");
    assert!(rms_b > 0.019, "chapter B Aurora climax too quiet: {rms_b}");
    assert!(rms_c > 0.013, "chapter C polar night too quiet: {rms_c}");
    assert!(rms_wrap > 0.012, "post-wrap restart too quiet: {rms_wrap}");
    assert!(
        rms_b > rms_a * 1.12,
        "expected dynamic bloom from Chapter A ({rms_a:.4}) to Aurora Climax ({rms_b:.4})"
    );

    let stereo_diff: f32 = buf
        .as_chunks::<2>()
        .0
        .iter()
        .map(|lr| (lr[0] - lr[1]).abs())
        .sum::<f32>()
        / (buf.len() / 2) as f32;
    assert!(
        stereo_diff > 0.004,
        "north_pole orchestral mix should have natural stereo width, got {stereo_diff}"
    );

    // Verify starlit nighttime mix stays smooth, finite, and audible.
    engine.apply_command(AudioCommand::SetDaylightFactor(0.0));
    let mut night_buf = vec![0.0_f32; (sr as usize * 3) * 2];
    engine.render_interleaved_f32(&mut night_buf, 2);
    assert!(night_buf.iter().all(|s| s.is_finite()));
    assert!(peak(&night_buf) <= 1.0);
    assert!(
        rms(&night_buf) > 0.010,
        "nighttime north_pole suite too quiet"
    );

    // Verify bespoke North Pole victory & sad melodies render cleanly.
    for cue in [AudioCue::VictoryMarch, AudioCue::SadMelody] {
        let mut jingle_engine = AudioSynthEngine::new(sr, AudioConfig::default());
        jingle_engine.apply_command(AudioCommand::SetSceneProfile("north_pole".to_string()));
        jingle_engine.apply_command(AudioCommand::SetMusicEnabled(false));
        jingle_engine.apply_command(AudioCommand::PlayCue {
            cue,
            spin_intensity: 0.0,
            is_day_period: true,
        });
        let mut jbuf = vec![0.0_f32; (sr as usize * 2) * 2];
        jingle_engine.render_interleaved_f32(&mut jbuf, 2);
        assert!(jbuf.iter().all(|s| s.is_finite()));
        assert!(peak(&jbuf) <= 1.0);
        assert!(rms(&jbuf) > 0.010, "north_pole {cue:?} too quiet");
    }
}

#[test]
fn maya_music_wraps_in_both_light_conditions_with_voice_headroom() {
    let registry = MusicProfileRegistry::default();
    let profile = registry.get("maya_jungle");
    let score = profile.rich_loop.as_ref().expect("Jade Temple arrangement");
    assert!((18.0..=20.0).contains(&score.duration_sec));
    assert!(
        score
            .notes
            .windows(2)
            .all(|p| p[0].note.start_sec <= p[1].note.start_sec)
    );
    assert!(
        score
            .notes
            .iter()
            .all(|n| (0.0..score.duration_sec).contains(&n.note.start_sec))
    );
    for instrument in [
        Timbre::Marimba,
        Timbre::Ocarina,
        Timbre::SlitDrum,
        Timbre::Waterfall,
        Timbre::Shaker,
        Timbre::FrameDrum,
        Timbre::WarmPad,
        Timbre::SoftBass,
    ] {
        assert!(score.notes.iter().any(|n| n.note.timbre == instrument));
    }
    for role in [LoopVoiceRole::DayAmbience, LoopVoiceRole::NightAmbience] {
        assert!(score.notes.iter().any(|n| n.role == role));
    }

    check_loop_and_jingles("maya_jungle", score.duration_sec, &[(0., 0.), (1., 0.)]);
}

#[test]
fn alpine_waltz_wraps_with_headroom_in_all_four_arrangements() {
    let registry = MusicProfileRegistry::default();
    let profile = registry.get("mountains");
    let score = profile.rich_loop.as_ref().expect("Echoes of the Valley");
    assert_eq!(score.duration_sec, 8. * 3. * 60. / profile.bpm);
    assert!(
        score
            .notes
            .iter()
            .all(|n| (0.0..score.duration_sec).contains(&n.note.start_sec))
    );
    for timbre in [
        Timbre::Alphorn,
        Timbre::MountainGuitar,
        Timbre::Cowbell,
        Timbre::DesertFlute,
        Timbre::Accordion,
        Timbre::ChamberStrings,
        Timbre::Waterfall,
    ] {
        assert!(score.notes.iter().any(|n| n.note.timbre == timbre));
    }
    check_loop_and_jingles(
        "mountains",
        score.duration_sec,
        &[(0., 0.), (1., 0.), (0.5, 1.), (0.5, -1.)],
    );
}

#[test]
fn beach_riviera_rich_loop_spans_24s_with_all_roles_and_zero_hf_noise() {
    check_full_arrangement("beach");
}

#[test]
fn railway_mail_express_uses_a_paired_whistle_only_on_success() {
    let profile = clock_audio::music::railway_scene_profile();
    assert_eq!(
        profile
            .victory_march
            .iter()
            .filter(|n| matches!(n.timbre, Timbre::SteamWhistle))
            .count(),
        2
    );
    assert!(
        profile
            .sad_melody
            .iter()
            .all(|n| matches!(n.timbre, Timbre::FeltPiano))
    );
    assert!(
        profile
            .rich_loop
            .unwrap()
            .notes
            .iter()
            .all(|n| !matches!(n.note.timbre, Timbre::SteamWhistle | Timbre::WoodTick))
    );
    check_full_arrangement("railway");
}

#[test]
fn transfer_orbit_has_distinct_launch_and_hold_signals() {
    let profile = clock_audio::music::spaceport_scene_profile();
    let lead = |notes: &[clock_audio::music::ScheduledNote]| {
        notes
            .iter()
            .filter(|n| matches!(n.timbre, Timbre::Vibraphone | Timbre::SynthLead))
            .map(|n| n.midi)
            .collect::<Vec<_>>()
    };
    let up = lead(&profile.victory_march);
    let down = lead(&profile.sad_melody);
    assert!(up.len() >= 3 && up.windows(2).all(|w| w[0] < w[1]));
    assert!(down.len() >= 3 && down.windows(2).all(|w| w[0] > w[1]));
    check_full_arrangement("spaceport");
}

#[test]
fn garden_theme_returns_on_both_instruments_and_resolves_to_the_tonic() {
    let profile = clock_audio::music::japanese_garden_scene_profile();
    let notes = &profile.rich_loop.as_ref().unwrap().notes;
    let line: Vec<_> = notes
        .iter()
        .filter(|n| n.role == LoopVoiceRole::Melody)
        .map(|n| n.note)
        .collect();
    assert_eq!(profile.scale, [0, 2, 5, 7, 9]);
    for n in notes.iter().filter(|n| n.role != LoopVoiceRole::Percussion) {
        let degree = (n.note.midi as i32 - profile.root_midi).rem_euclid(12);
        assert!(profile.scale.contains(&degree), "{n:?}");
    }

    // A single singable line, including the held A across the bar line.
    assert!(
        line.windows(2)
            .all(|pair| { pair[0].start_sec + pair[0].duration_sec <= pair[1].start_sec })
    );
    let call = |start: f32, voice| {
        line.iter()
            .filter(|n| (start..start + 3.).contains(&n.start_sec))
            .map(|n| {
                assert_eq!(n.timbre, voice);
                (n.start_sec - start, n.midi, n.duration_sec)
            })
            .collect::<Vec<_>>()
    };
    let opening = call(0., Timbre::Shakuhachi);
    assert_eq!(opening.len(), 7);
    assert!(opening[2].0 + opening[2].2 > 1.5);
    assert_eq!(opening, call(6., Timbre::Koto));
    assert_eq!(opening, call(18., Timbre::Shakuhachi));
    let tonic = profile.root_midi as f32;
    let peaks: Vec<_> = line.iter().filter(|n| n.midi == tonic + 12.).collect();
    assert_eq!(peaks.len(), 1);
    assert!((12.0..18.0).contains(&peaks[0].start_sec));
    assert_eq!(line.last().unwrap().midi, tonic);
    assert!(
        profile
            .victory_march
            .windows(3)
            .any(|run| { run.iter().zip(&opening).all(|(n, motif)| n.midi == motif.1) })
    );
}

#[test]
fn pond_score_follows_the_koi_jump_and_has_a_quiet_correction() {
    let profile = clock_audio::music::japanese_garden_scene_profile();
    let win = &profile.victory_march;
    assert!(
        win.iter()
            .any(|n| n.timbre == Timbre::Shakuhachi && (n.start_sec - 0.83).abs() < 0.08)
    );
    assert!(
        win.iter()
            .any(|n| n.timbre == Timbre::Celesta && (n.start_sec - 1.38).abs() < 0.02)
    );
    let miss = &profile.sad_melody;
    assert_eq!(
        miss.iter().map(|n| n.timbre).collect::<Vec<_>>(),
        [Timbre::Koto, Timbre::Koto, Timbre::Gong]
    );
    assert!(miss[0].midi > miss[1].midi);
    check_full_arrangement("japanese_garden");
}

#[test]
fn farm_guitar_refrain_returns_and_the_banjo_leaves_room_for_it() {
    let profile = clock_audio::music::cozy_farm_scene_profile();
    let notes = &profile.rich_loop.as_ref().unwrap().notes;
    let melody: Vec<_> = notes
        .iter()
        .filter(|n| n.role == LoopVoiceRole::Melody)
        .map(|n| n.note)
        .collect();
    assert_eq!(profile.lead_timbre, Timbre::NylonGuitar);
    assert!(melody.iter().all(|n| n.timbre == Timbre::NylonGuitar));
    assert!(
        melody
            .windows(2)
            .all(|w| w[0].start_sec + w[0].duration_sec <= w[1].start_sec)
    );
    let refrain = |at: f32| {
        melody
            .iter()
            .filter(|n| (at..at + 1.5).contains(&n.start_sec))
            .map(|n| (n.midi, n.duration_sec))
            .collect::<Vec<_>>()
    };
    let opening = refrain(0.);
    assert_eq!(opening.len(), 4);
    assert_eq!(opening, refrain(6.));
    assert_eq!(opening, refrain(18.));
    assert_eq!(melody.last().unwrap().midi, profile.root_midi as f32);

    let answers = |role, timbre| {
        notes
            .iter()
            .filter(|n| n.role == role && n.note.timbre == timbre)
            .map(|n| (n.note.start_sec, n.note.midi))
            .collect::<Vec<_>>()
    };
    let day = answers(LoopVoiceRole::DayAmbience, Timbre::Banjo);
    assert!(!day.is_empty());
    assert_eq!(
        day,
        answers(LoopVoiceRole::NightAmbience, Timbre::NylonGuitar)
    );
    let quietest_lead = melody
        .iter()
        .map(|n| n.velocity)
        .fold(f32::INFINITY, f32::min);
    assert!(
        notes
            .iter()
            .filter(|n| n.note.timbre == Timbre::Banjo)
            .all(|n| n.role == LoopVoiceRole::DayAmbience && n.note.velocity < quietest_lead)
    );
    let win: Vec<_> = profile
        .victory_march
        .iter()
        .filter(|n| n.timbre == Timbre::NylonGuitar)
        .take(3)
        .map(|n| n.midi)
        .collect();
    assert_eq!(win, [opening[0].0, opening[1].0, opening[2].0]);
    assert!(profile.sad_melody.windows(2).all(|w| w[0].midi > w[1].midi));
    check_full_arrangement("cozy_farm");
}

#[test]
fn farm_daylight_keeps_a_soft_attack_at_normal_volume() {
    const SR: usize = 48_000;
    let mut engine = AudioSynthEngine::new(SR as f32, AudioConfig::default());
    engine.apply_command(AudioCommand::SetSceneProfile("cozy_farm".into()));
    engine.apply_command(AudioCommand::SetDaylightFactor(1.));
    let mut phrase = vec![0.; 6 * SR];
    engine.render_interleaved_f32(&mut phrase, 1);
    // A second difference emphasizes sharp transients and upper harmonics.
    // Normalize by signal level so turning the music down cannot pass the check.
    let edges: Vec<_> = phrase.windows(3).map(|w| w[0] - 2. * w[1] + w[2]).collect();
    let level = rms(&phrase);
    assert!(level > 0.01);
    let ratio = rms(&edges) / level;
    assert!(ratio < 0.012, "bright attack ratio {ratio}");
}

fn check_full_arrangement(id: &str) {
    let registry = MusicProfileRegistry::default();
    let profile = registry.get(id);
    let score = profile.rich_loop.as_ref().expect("rich loop");
    assert!(
        (score.duration_sec - 24.0).abs() < 0.01,
        "expected 24s loop, got {}s",
        score.duration_sec
    );
    assert!(
        score.notes.len() >= 280,
        "expected >= 280 notes, got {}",
        score.notes.len()
    );
    assert!(
        score
            .notes
            .iter()
            .all(|n| (0.0..score.duration_sec).contains(&n.note.start_sec))
    );
    for role in [
        LoopVoiceRole::Bass,
        LoopVoiceRole::Pad,
        LoopVoiceRole::Ostinato,
        LoopVoiceRole::Melody,
        LoopVoiceRole::Sparkle,
        LoopVoiceRole::Percussion,
        LoopVoiceRole::Morning,
        LoopVoiceRole::DayAmbience,
        LoopVoiceRole::Evening,
        LoopVoiceRole::NightAmbience,
    ] {
        assert!(
            score.notes.iter().any(|n| n.role == role),
            "{id} loop missing role {role:?}"
        );
    }
    // Zero white-noise timbres in the arrangement.
    for n in &score.notes {
        assert!(
            !matches!(
                n.note.timbre,
                Timbre::NoiseBrush | Timbre::Shaker | Timbre::Waterfall
            ),
            "unexpected noise timbre {:?} in {id} loop",
            n.note.timbre
        );
    }
    // Verify no semitone clashes among simultaneous harmonic notes (Pad + Ostinato + Bass).
    let harmonic: Vec<&clock_audio::music::RichLoopNote> = score
        .notes
        .iter()
        .filter(|n| {
            matches!(
                n.role,
                LoopVoiceRole::Bass | LoopVoiceRole::Pad | LoopVoiceRole::Ostinato
            )
        })
        .collect();
    for (i, a) in harmonic.iter().enumerate() {
        let a_end = a.note.start_sec + a.note.duration_sec;
        let a_pc = (a.note.midi.round() as i32).rem_euclid(12);
        for b in harmonic.iter().skip(i + 1) {
            let b_end = b.note.start_sec + b.note.duration_sec;
            if a.note.start_sec < b_end - 0.05 && b.note.start_sec < a_end - 0.05 {
                let b_pc = (b.note.midi.round() as i32).rem_euclid(12);
                let interval = (a_pc - b_pc).rem_euclid(12);
                assert!(
                    interval != 1 && interval != 11,
                    "semitone clash between MIDI {} and {} at t={:.2}s",
                    a.note.midi,
                    b.note.midi,
                    a.note.start_sec
                );
            }
        }
    }

    // Verify seamless looping, headroom, voice budget, and unique victory/correction jingles
    // across night, day, dawn, and dusk.
    check_loop_and_jingles(
        id,
        score.duration_sec,
        &[(0., 0.), (1., 0.), (0.5, 1.), (0.5, -1.)],
    );
}

#[test]
fn dawn_and_dusk_sound_different_at_the_same_daylight() {
    let render = |twilight| {
        let mut engine = AudioSynthEngine::new(22050., AudioConfig::default());
        engine.apply_command(AudioCommand::SetSceneProfile("mountains".into()));
        engine.apply_command(AudioCommand::SetDaylightFactor(0.5));
        engine.apply_command(AudioCommand::SetTwilight(twilight));
        let mut samples = vec![0.; 2 * 22050 * 4];
        engine.render_interleaved_f32(&mut samples, 2);
        samples
    };
    let base = render(0.);
    let dawn = render(1.);
    let dusk = render(-1.);
    for (a, b) in [(&dawn, &dusk), (&dawn, &base), (&dusk, &base)] {
        let diff = a.iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum::<f32>();
        assert!((diff / a.len() as f32).sqrt() > 0.0005);
    }
}

fn check_loop_and_jingles(id: &str, duration: f32, moods: &[(f32, f32)]) {
    const SR: usize = 22050;
    for &(light, twilight) in moods {
        let mut engine = AudioSynthEngine::new(SR as f32, AudioConfig::default());
        engine.apply_command(AudioCommand::SetSceneProfile(id.into()));
        engine.apply_command(AudioCommand::SetDaylightFactor(light));
        engine.apply_command(AudioCommand::SetTwilight(twilight));
        let mut block = [0.0; 512];
        let mut high_water = 0;
        let wrap = (duration * SR as f32 / (0.9 + 0.1 * light)) as usize;
        let mut seam = Vec::new();
        for frame in (0..wrap + SR).step_by(block.len() / 2) {
            engine.render_interleaved_f32(&mut block, 2);
            high_water = high_water.max(engine.active_voice_count());
            assert!(block.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
            if frame.abs_diff(wrap) < SR / 5 {
                seam.extend_from_slice(&block);
            }
        }
        // Each 50 ms window around the loop boundary must carry sound.
        let (windows, _) = seam.as_chunks::<{ SR / 10 }>();
        assert!(windows.iter().all(|s| rms(s) > 0.004));
        // At dawn and dusk both day and night layers play alongside the twilight part.
        let budget = if twilight == 0. { 20 } else { 24 };
        assert!(
            high_water <= budget,
            "{id} used {high_water} voices at light={light}, twilight={twilight}"
        );
        for cue in [AudioCue::VictoryMarch, AudioCue::SadMelody] {
            engine.apply_command(AudioCommand::PlayCue {
                cue,
                spin_intensity: 0.0,
                is_day_period: light > 0.5,
            });
            assert!(engine.is_jingle_playing());
            for _ in 0..200 {
                engine.render_interleaved_f32(&mut block, 2);
                assert!(engine.active_voice_count() < clock_audio::voice::MAX_POLYPHONY / 2);
                assert!(block.iter().all(|v| v.is_finite()));
            }
            assert!(!engine.is_jingle_playing());
        }
    }
}
