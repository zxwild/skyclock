use super::*;
use clock_core::GameConfig;

#[test]
fn expanded_discs_fit_outside_the_rim_and_clear_the_hud_and_one_another() {
    for (w, h) in [
        (800., 600.),
        (1024., 768.),
        (1200., 720.),
        (1280., 720.),
        (1440., 810.),
        (1920., 1080.),
        (3440., 1440.),
    ] {
        let scale = compute_responsive_ui_scale(w, h);
        for percent in (20..=50).step_by(5) {
            let scene = vec2(w * (1. - percent as f32 * 0.01), h) / scale;
            let center = scene * 0.5;
            let hud_end = vec2(22. + 0.46 * w / scale, 100.);
            for zoom in [0.5, 0.95, 1., 1.1, 1.2] {
                let radius = center.min_element() * 0.82 * zoom;
                for second in 0..60 {
                    // Include midnight, neighbouring hands, all four edges and the 12/1 wrap.
                    let time = GameTime::new(second % 24, second, second).unwrap();
                    let layout = Geometry {
                        scene,
                        radius,
                        hud_end,
                        angles: HandAngles::from_game_time(time),
                        visible: [true; 3],
                    }
                    .place();
                    assert!(layout.diameter >= 48.);
                    let r = layout.diameter * OPEN_SCALE / 2.;
                    for (i, p) in layout.centers.iter().enumerate() {
                        assert!((scene - *p).min_element() >= r && p.min_element() >= r);
                        assert!(p.distance(center) >= radius + r);
                        assert!(p.x >= hud_end.x + r || p.y >= hud_end.y + r);
                        assert!(layout.centers[..i].iter().all(|q| p.distance(*q) >= 2. * r));
                    }
                }
            }
        }
    }
}

#[test]
fn isolated_hands_stay_on_their_rays_and_coincident_hands_get_units() {
    let mut g = Geometry {
        scene: Vec2::splat(720.),
        radius: 270.,
        hud_end: Vec2::ZERO,
        angles: HandAngles::from_game_time(GameTime::new(9, 15, 30).unwrap()),
        visible: [true; 3],
    };
    let layout = g.place();
    assert_eq!(layout.show_units, [false; 3]);
    for (i, a) in [
        g.angles.hour_cw_rad,
        g.angles.minute_cw_rad,
        g.angles.second_cw_rad,
    ]
    .into_iter()
    .enumerate()
    {
        let (x, y) = HandAngles::cw_to_unit_vec2(a);
        let direction = (layout.centers[i] - g.scene * 0.5).normalize();
        assert!(direction.distance(vec2(x, -y)) < 0.0001);
    }
    g.angles = HandAngles::from_game_time(GameTime::new(0, 0, 0).unwrap());
    let layout = g.place();
    assert_eq!(layout.show_units, [true; 3]);
    let [h, m, s] = layout.centers;
    assert!(h.x < m.x && m.x < s.x);
    g.visible = [true, false, false];
    assert_eq!(g.place().centers[0].x, 360.);
}

#[test]
fn illumination_tracks_scene_and_game_time() {
    let cfg = GameConfig::default();
    let noon = GameClockState::from_time(GameTime::new(12, 0, 0).unwrap(), &cfg);
    let midnight = GameClockState::from_time(GameTime::new(0, 0, 0).unwrap(), &cfg);
    let theme = ClockTheme::default();
    let glass = glass_for(0, &theme, &noon);
    assert_ne!(glass.sheen, glass_for(0, &theme, &midnight).sheen);
    let ocean = ClockTheme {
        bezel_color: Color::srgb(0., 0.4, 0.95),
        ..theme
    };
    assert_ne!(glass.rim, glass_for(0, &ocean, &noon).rim);
}
