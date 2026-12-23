use super::*;

#[test]
fn the_time_is_counted_by_what_the_pointer_did_at_the_frame_before() {
    let secs = Duration::from_secs;
    let mut splash = Splash::start();
    splash.tick(secs(10), false);
    assert_eq!(splash.left(), SHOWN_FOR, "the first frame starts the time, whenever the clock was");
    splash.tick(secs(11), true);
    assert_eq!(splash.left(), secs(3), "a second with the pointer away");
    // The pointer rests on the panel for a minute, and leaves: the minute is held, and the time runs on from the frame it left at.
    splash.tick(secs(71), true);
    assert_eq!(splash.left(), secs(3), "a minute over the panel counts for nothing");
    splash.tick(secs(72), false);
    assert_eq!(splash.left(), secs(3), "the frame the pointer left at: the second before it was held");
    splash.tick(secs(74), false);
    assert_eq!(splash.left(), secs(1));
    assert!(!splash.ended());
    splash.tick(secs(100), false);
    assert!(splash.ended() && splash.left().is_zero(), "the time is up and does not go below nothing");
}

#[test]
fn a_clock_that_stands_still_or_runs_back_counts_nothing() {
    let secs = Duration::from_secs;
    let mut splash = Splash::start();
    splash.tick(secs(5), false);
    splash.tick(secs(5), false);
    splash.tick(secs(2), false);
    assert_eq!(splash.left(), SHOWN_FOR);
}

#[test]
fn about_has_no_timer_and_never_ends() {
    let mut about = Splash::about();
    assert!(!about.timed());
    about.tick(Duration::ZERO, false);
    about.tick(Duration::from_secs(1_000_000), false);
    assert!(!about.ended());
    assert_eq!(about.kind(), SplashKind::About);
    assert_eq!((SplashKind::Start.name(), SplashKind::About.name()), ("start", "about"));
}

fn screen(w: f32, h: f32) -> Rect {
    Rect::from_min_size(Pos2::ZERO, vec2(w, h))
}

/// In a window with room for it the panel is 836 × 470 points at 1, 1.5, 2 and 3 pixels to the point, never larger in a larger
/// window; at one pixel to the point it is the copy's own pixels, and above one it is more pixels than the copy, so it is drawn from the cover.
#[test]
fn the_panel_is_836_by_470_points_at_every_density_and_drawn_from_the_cover_above_one_pixel_to_the_point() {
    assert_eq!(ART_SIZE, vec2(836.0, 470.0));
    for (ppp, cover) in [(1.0, false), (1.5, true), (2.0, true), (3.0, true)] {
        for window in [screen(1280.0, 800.0), screen(3000.0, 2000.0), screen(836.0 + 2.0 * MARGIN, 470.0 + 2.0 * MARGIN)] {
            let size = panel_size(window);
            assert_eq!(size, ART_SIZE, "{window:?} at {ppp}");
            assert_eq!(drawn_from_cover(size.x, ppp), cover, "{window:?} at {ppp}");
        }
    }
    assert!(drawn_from_cover(ART_SIZE.x, 1.0 + f32::EPSILON), "the least density above one");
    assert!(!drawn_from_cover(ART_SIZE.x, 1.0 - f32::EPSILON / 2.0));
}

/// A small window shrinks the panel to fit with its margin, keeping the picture's shape, the same at one and at two pixels to the point; the panel shrunk is drawn from the copy at one,
/// and from the cover at two, where it is still more pixels than the copy (448 × 252 points in a window of 480 × 320, 896 pixels wide). Just above one it is the copy, which it does not blow up.
#[test]
fn in_a_small_window_the_panel_shrinks_to_fit_at_one_and_at_two_pixels_to_the_point() {
    for (w, h) in [(480.0, 320.0), (640.0, 400.0), (800.0, 300.0), (867.0, 1000.0), (1000.0, 501.0)] {
        let small = panel_size(screen(w, h));
        assert!(small.x <= w - 2.0 * MARGIN && small.y <= h - 2.0 * MARGIN, "{w} × {h}: {small:?}");
        assert!(small.x < ART_SIZE.x && small.y < ART_SIZE.y, "{w} × {h}: smaller than the picture, never larger: {small:?}");
        assert!((small.x - (w - 2.0 * MARGIN)).abs() < 1e-3 || (small.y - (h - 2.0 * MARGIN)).abs() < 1e-3, "{w} × {h}: as large as fits: {small:?}");
        assert!((small.x / small.y - ART_SIZE.x / ART_SIZE.y).abs() < 1e-4, "{w} × {h}: the picture keeps its shape");
    }
    let small = panel_size(screen(480.0, 320.0));
    assert!((small - vec2(448.0, 448.0 * ART_SIZE.y / ART_SIZE.x)).abs().max_elem() < 1e-3, "{small:?}");
    assert!(!drawn_from_cover(small.x, 1.0) && drawn_from_cover(small.x, 2.0));
    assert!(!drawn_from_cover(small.x, 1.25), "{} pixels wide, fewer than the copy's 836", small.x * 1.25);
}

/// A window of no size, of a negative one, or of one that is no number or infinite, is not a panel of no size, nor of NaN, nor larger than the picture; and a width or a density that is
/// no number, nothing or negative is drawn from the copy.
#[test]
fn a_window_that_is_no_number_is_a_panel_of_some_size_and_drawn_from_the_copy() {
    let (nan, inf) = (f32::NAN, f32::INFINITY);
    for window in [
        screen(0.0, 0.0),
        screen(-100.0, 100.0),
        screen(nan, nan),
        screen(nan, 800.0),
        screen(inf, inf),
        screen(f32::MAX, 1.0),
        screen(-inf, inf),
        Rect::NOTHING,
        Rect::EVERYTHING,
        Rect::NAN,
    ] {
        let size = panel_size(window);
        assert!(size.x.is_finite() && size.y.is_finite() && size.x > 0.0 && size.y > 0.0, "{window:?}: {size:?}");
        assert!(size.x <= ART_SIZE.x && size.y <= ART_SIZE.y, "{window:?}: {size:?}");
    }
    assert_eq!(panel_size(screen(inf, inf)), ART_SIZE);
    for (width, ppp) in
        [(nan, 2.0), (ART_SIZE.x, nan), (inf, 0.0), (0.0, inf), (-ART_SIZE.x, -2.0), (ART_SIZE.x, -2.0), (ART_SIZE.x, 0.0), (nan, nan)]
    {
        assert!(!drawn_from_cover(width, ppp), "{width} at {ppp}");
    }
    assert!(drawn_from_cover(inf, 2.0) && drawn_from_cover(ART_SIZE.x, inf), "an infinity is more pixels");
}

/// The notice's size: the start when its height fits, smaller in steps of a twentieth when it does not, never below the least, and the least when nothing fits or the
/// height is no number.
#[test]
fn the_notices_size_is_the_largest_step_that_fits_and_never_leaves_its_bounds() {
    let tall = |size: f32| size * 10.0;
    assert_eq!(fit_size(11.0, 7.0, 110.0, tall), 11.0, "it fits at the start");
    assert_eq!(fit_size(11.0, 7.0, 109.0, tall), 11.0 * 0.95, "one step down");
    let fitted = fit_size(11.0, 7.0, 90.0, tall);
    assert!(fitted <= 9.0 && fitted > 9.0 * 0.95, "{fitted}: the first of 11, 10.45, 9.93, 9.43, 8.96 whose height is at most 90 is 8.96");
    assert_eq!(fit_size(11.0, 7.0, 50.0, tall), 7.0, "nothing fits above the least");
    assert_eq!(fit_size(11.0, 7.0, -1.0, tall), 7.0, "a room of no height");
    assert_eq!(fit_size(11.0, 7.0, 100.0, |_| f32::NAN), 7.0, "a height that is no number fits nothing");
    assert_eq!(fit_size(5.0, 7.0, 0.0, tall), 5.0, "a start below the least is the start");
    assert_eq!(fit_size(11.0, 11.0, 0.0, tall), 11.0);
    // Never more calls than the steps, even for a height that always fails.
    let mut calls = 0;
    fit_size(11.0, 0.0, -1.0, |_| {
        calls += 1;
        1.0
    });
    assert_eq!(calls, FIT_STEPS);
}

#[test]
fn the_zone_is_inside_the_picture_and_has_room() {
    const {
        assert!(TEXT_ZONE[0] >= 0.0 && TEXT_ZONE[1] >= 0.0 && TEXT_ZONE[2] <= ART_SIZE.x && TEXT_ZONE[3] <= ART_SIZE.y);
        assert!(TEXT_ZONE[2] - TEXT_ZONE[0] >= 200.0 && TEXT_ZONE[3] - TEXT_ZONE[1] >= 108.0);
        // The zone ends as far above the picture's bottom edge as it starts from its left edge.
        assert!(ART_SIZE.y - TEXT_ZONE[3] == TEXT_ZONE[0]);
        assert!(LEGAL_ZONE[0] == TEXT_ZONE[0] && LEGAL_ZONE[3] < TEXT_ZONE[1]);
    }
}

/// The block's gaps scale with the picture: 14 of its pixels. With the desktop's fonts (a version row of 19 pixels, the others of 15) the block is 108 of the picture's
/// pixels, which the zone's 110 hold.
#[test]
fn the_blocks_gaps_scale_with_the_picture_and_the_block_fits_the_zone_with_the_desktops_fonts() {
    assert_eq!(block_gaps(1.0), 14.0);
    assert_eq!(block_gaps(0.5), 7.0);
    assert!(19.0 + 5.0 * 15.0 + block_gaps(1.0) <= TEXT_ZONE[3] - TEXT_ZONE[1]);
}

/// A picture that cannot be decoded is no splash: the panel is dropped, the person is told once in the status bar, and nothing is drawn or kept that would try again every
/// frame. (The bundled picture decodes, so the failure is put in by hand.)
#[test]
fn a_splash_picture_that_cannot_be_decoded_is_no_splash_and_says_so() {
    let ctx = Context::default();
    let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None).with_start_splash();
    app.artwork.break_splash_for_test("bundled artwork has unexpected dimensions or bit depth");
    for _ in 0..3 {
        ctx.run_pass(egui::RawInput::default(), |ctx| app.splash(ctx, Tokens::light())).drop_without_applying_deltas();
    }
    assert_eq!(app.splash_kind(), None, "no panel is kept");
    let notice = app.notice().expect("the person is told");
    assert!(notice.contains("artwork could not load") && notice.contains("unexpected dimensions"), "{notice}");
    // About over a broken picture is the same: told, and nothing shown.
    app.show_about();
    ctx.run_pass(egui::RawInput::default(), |ctx| app.splash(ctx, Tokens::light())).drop_without_applying_deltas();
    assert_eq!(app.splash_kind(), None);
}
