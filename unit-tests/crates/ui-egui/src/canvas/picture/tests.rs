use egui::pos2;

use super::*;

fn want() -> Want {
    Want {
        page: 1,
        page_rect: Rect::from_min_size(pos2(100.0, 80.0), vec2(1056.0, 816.0)),
        scale: 96.0,
        area: Rect::from_min_size(pos2(40.0, 60.0), vec2(800.0, 600.0)),
        ppp: 1.0,
        max_side: MAX_SIDE_PX,
    }
}

#[test]
fn the_image_is_the_area_and_a_margin_on_whole_pixels() {
    let p = plan(&want()).unwrap();
    // 800 and 600 points, a quarter more on each side.
    assert_eq!((p.width, p.height), (1200, 900));
    assert!(p.covers.holds(&p.needed, 0.0), "the image covers what is needed: {p:?}");
    // The page's top left corner is at (100, 80) on the screen and the image starts at (-160, -90).
    assert_eq!(p.to_px[4], 100.0 + 160.0);
    assert_eq!(p.to_px[5], (80.0 + 816.0) + 90.0);
    // Paper y runs up and pixel y runs down.
    assert!(p.to_px[0] > 0.0 && p.to_px[3] < 0.0);
}

#[test]
fn the_density_of_the_screen_makes_more_pixels_not_more_inches() {
    let one = plan(&want()).unwrap();
    let two = plan(&Want { ppp: 2.0, ..want() }).unwrap();
    assert_eq!((two.width, two.height), (one.width * 2, one.height * 2));
    assert!((two.covers.x1 - one.covers.x1).abs() < 1e-9 && (two.covers.y0 - one.covers.y0).abs() < 1e-9);
}

/// At the top of the zoom range a Letter page is far larger than any texture (11 inches at 999% are 10,550 points, 13,187 device pixels at 125%
/// display scaling and 21,100 at 200%), and the picture is still the drawing area and its margin, its pixels to the inch the zoom's.
#[test]
fn at_800_and_999_percent_the_image_is_the_area_whatever_the_page() {
    for zoom in [8.0, 9.99] {
        for ppp in [1.0_f32, 1.25, 2.0] {
            let scale = 96.0 * zoom;
            let page_rect = Rect::from_min_size(pos2(-4000.0, -3000.0), vec2((11.0 * scale) as f32, (8.5 * scale) as f32));
            let p = plan(&Want { page_rect, scale, ppp, ..want() }).unwrap();
            let ((w, h), side) = ((p.width as f32, p.height as f32), MAX_SIDE_PX);
            assert!(w <= (1200.0 * ppp).ceil() + 1.0 && h <= (900.0 * ppp).ceil() + 1.0, "{w} by {h} at {zoom} and {ppp}");
            assert!(w <= side && h <= side && w * h <= MAX_PIXELS + 2.0 * (w + h), "{w} by {h} at {zoom} and {ppp}");
            assert!(p.covers.holds(&p.needed, 1e-9), "{p:?}");
            assert!((p.to_px[0] - scale * f64::from(ppp)).abs() < 1e-9, "the zoom's pixels to an inch at {zoom} and {ppp}");
            // What it covers is a few inches of the page, not the page.
            assert!(p.covers.x1 - p.covers.x0 < 2.0 && p.covers.y1 - p.covers.y0 < 1.5, "{:?} at {zoom} and {ppp}", p.covers);
        }
    }
}

#[test]
fn a_small_pan_stays_inside_the_image_and_a_large_one_does_not() {
    let p = plan(&want()).unwrap();
    let panned = |dx: f32| {
        let w = Want { page_rect: want().page_rect.translate(vec2(dx, 0.0)), ..want() };
        plan(&w).unwrap().needed
    };
    assert!(p.covers.holds(&panned(-150.0), 0.0), "a pan of 150 points is within the margin of 200");
    assert!(!p.covers.holds(&panned(-260.0), 0.0), "a pan of 260 points is not");
}

#[test]
fn an_image_too_large_for_a_texture_gives_up_its_margin_and_then_its_edge() {
    // 6000 points at 1.5: 9000 pixels with no margin is past 8192, so the area is cut about its middle.
    let w = Want { area: Rect::from_min_size(pos2(0.0, 0.0), vec2(6000.0, 1000.0)), ppp: 1.5, ..want() };
    let p = plan(&w).unwrap();
    assert!(p.width as f32 <= MAX_SIDE_PX + 1.0 && p.height as f32 <= MAX_SIDE_PX);
    let w = Want { area: Rect::from_min_size(pos2(0.0, 0.0), vec2(5000.0, 3000.0)), ppp: 1.0, ..want() };
    let p = plan(&w).unwrap();
    assert_eq!((p.width, p.height), (5000, 3000), "past the pixel budget the margin goes");
}

/// A graphics back end whose textures are at most 2,048 pixels on a side (egui's default, a WebGL context, an old adapter) gets no image past it:
/// the margin goes, then the edge of what is shown, and an area that cannot be cut to fit gets none.
#[test]
fn no_image_is_planned_past_the_back_ends_texture_limit() {
    for max_side in [2048.0_f32, 1024.0, 512.0] {
        for (width, height, ppp) in [(2200.0, 800.0, 1.0), (1000.0, 1000.0, 1.5), (3000.0, 3000.0, 1.0), (800.0, 600.0, 2.0), (1700.0, 700.0, 1.0)] {
            let w = Want { area: Rect::from_min_size(pos2(0.0, 0.0), vec2(width, height)), ppp, max_side, ..want() };
            if let Some(p) = plan(&w) {
                assert!(
                    p.width as f32 <= max_side && p.height as f32 <= max_side,
                    "{max_side}: {width}x{height} at {ppp} gave {}x{}",
                    p.width,
                    p.height
                );
                assert!(p.covers.holds(&p.needed, 1e-9), "and it covers what it was cut to: {p:?}");
            }
        }
    }
    // A 1,700 point wide area at 1: past 2,048 with its margin, within it without: the margin goes and the area is covered whole.
    let w = Want { area: Rect::from_min_size(pos2(0.0, 0.0), vec2(1700.0, 700.0)), max_side: 2048.0, ..want() };
    let p = plan(&w).unwrap();
    assert_eq!((p.width, p.height), (1700, 700));
    // A limit that is no number, or under what two pixels of margin leave, plans nothing and never panics.
    assert!(plan(&Want { max_side: 1.0, ..want() }).is_none());
    assert!(plan(&Want { max_side: 0.0, ..want() }).is_none());
    assert!(plan(&Want { max_side: f32::NAN, ..want() }).is_some(), "an unknown limit leaves the fixed cap");
}

#[test]
fn hostile_numbers_make_no_plan() {
    assert!(plan(&Want { scale: f64::NAN, ..want() }).is_none());
    assert!(plan(&Want { scale: 0.0, ..want() }).is_none());
    assert!(plan(&Want { ppp: 0.0, ..want() }).is_none());
    assert!(plan(&Want { page_rect: Rect::from_min_size(pos2(f32::NAN, 0.0), vec2(1.0, 1.0)), ..want() }).is_none());
    assert!(plan(&Want { area: Rect::from_min_size(pos2(0.0, 0.0), vec2(0.5, 0.5)), ..want() }).is_none());
}

#[test]
fn a_picture_asked_for_again_has_twice_the_time_for_each_asking_and_the_web_thread_has_neither() {
    let at_rest = limits_for(false, false, 0);
    assert_eq!((at_rest.frame_time, at_rest.text_time), (Limits::default().frame_time, Limits::default().text_time));
    let (first, second) = (limits_for(false, false, 1), limits_for(false, false, 2));
    assert_eq!(first.frame_time, Some(Duration::from_millis(3_000)));
    assert_eq!(second.frame_time, Some(Duration::from_millis(6_000)));
    assert_eq!(second.text_time, Some(Duration::from_millis(1_600)));
    // A view in motion is rough whatever the asking, and the window's own thread is held to its short frame and given no more.
    assert_eq!(limits_for(true, false, 2).frame_time, Some(MOVING_FRAME_TIME));
    assert_eq!(limits_for(false, true, 2).frame_time, Some(INLINE_FRAME_TIME));
    assert_eq!(limits_for(false, true, 0).frame_time, Some(INLINE_FRAME_TIME));
}

/// A view that is not shown gives up its worker and keeps its last image: the image is painted again when the view is shown, a request starts a worker again, and the image
/// can be let go of.
#[test]
fn a_resting_view_gives_up_its_worker_and_keeps_its_image() {
    use crate::render_worker::bundled_drawer;
    let mut session = diacraft_testkit::fixtures::landscape_session();
    session.execute("shape.drop", &serde_json::json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 4.0})).unwrap();
    let ctx = Context::default();
    let mut pictures = Pictures::inline(bundled_drawer());
    assert!(!pictures.has_worker() && pictures.image_pixels() == 0);
    pictures.update(&ctx, &session, &want(), Duration::ZERO);
    assert!(pictures.has_worker(), "the first picture started a worker");
    let kept = pictures.image_pixels();
    assert!(kept > 0 && pictures.image(1).is_some(), "and the inline drawer answered at once");
    pictures.rest();
    assert!(!pictures.has_worker(), "a view that is not shown holds no worker");
    assert!(pictures.image(1).is_some() && pictures.image_pixels() == kept, "and keeps the last image");
    // Shown again at another place: the image kept does not serve, so a worker starts again; the old image stays until the new one is there.
    let moved = Want { page_rect: want().page_rect.translate(vec2(900.0, 0.0)), ..want() };
    pictures.update(&ctx, &session, &moved, Duration::ZERO);
    assert!(pictures.has_worker(), "a request starts a worker again");
    pictures.rest();
    pictures.drop_image();
    assert!(pictures.image(1).is_none() && pictures.image_pixels() == 0);
}

/// The report said the web's inline limit applied, but the web is built in thread mode and falls back to an inline worker, so the
/// mode never said inline. The worker is what says.
#[test]
fn the_inline_limit_follows_the_worker_that_was_got_not_the_mode_that_was_asked_for() {
    use crate::render_worker::{RenderWorker, bundled_drawer};
    let inline = RenderWorker::inline(bundled_drawer());
    let threaded = RenderWorker::spawn(Context::default(), bundled_drawer()).unwrap();
    assert!(inline.is_inline() && !threaded.is_inline());
    // Off the web an inline worker is a test's and keeps the defaults; on it, an inline worker is held to the short frame.
    assert_eq!(inline_limits_apply(inline.is_inline()), cfg!(target_arch = "wasm32"));
    assert!(!inline_limits_apply(threaded.is_inline()));
    // A Pictures started in thread mode whose thread could not be had has an inline worker, and says so.
    let mut pictures = Pictures::new();
    pictures.worker = Some(RenderWorker::inline(bundled_drawer()));
    assert_eq!(pictures.drawn_on_the_ui_thread(), cfg!(target_arch = "wasm32"));
}
