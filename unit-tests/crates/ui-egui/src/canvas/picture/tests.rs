use std::sync::Mutex;

use egui::pos2;

use super::*;
use crate::render_worker::Drawer;

/// A drawer whose nth picture leaves out what `script[n]` says, and one past its end nothing. It keeps the limits of each.
struct Scripted {
    script: Vec<LeftOut>,
    asked: Arc<Mutex<Vec<Limits>>>,
}

/// A page nobody touches: a frame is drawn only when one was asked for, at the time it was asked for.
struct Still {
    pictures: Pictures,
    session: Session,
    ctx: Context,
    now: Duration,
    /// The waits asked for since the last frame.
    wakes: Arc<Mutex<Vec<Duration>>>,
    asked: Arc<Mutex<Vec<Limits>>>,
}

/// What a picture leaves out, by kind.
type LeftOut = Vec<(SkipKind, usize)>;

impl Still {
    /// A page whose first picture, the one of a view that has just appeared, is whole, and whose pictures at rest leave out what `script` says.
    fn new(script: &[&[(SkipKind, usize)]]) -> Still {
        let mut session = diacraft_testkit::fixtures::landscape_session();
        session.execute("shape.drop", &serde_json::json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 4.0})).unwrap();
        let (asked, wakes) = (Arc::new(Mutex::new(Vec::new())), Arc::new(Mutex::new(Vec::new())));
        let script = std::iter::once(Vec::new()).chain(script.iter().map(|left_out| left_out.to_vec())).collect();
        let drawer = Scripted { script, asked: Arc::clone(&asked) };
        let (ctx, seen) = (Context::default(), Arc::clone(&wakes));
        ctx.set_repaint_observer(move |info| seen.lock().unwrap().push(info.delay));
        Still { pictures: Pictures::inline(Box::new(move || Box::new(drawer))), session, ctx, now: Duration::ZERO, wakes, asked }
    }

    /// Draws frames until nothing asks for one. Gives when each picture was asked for, in milliseconds, and the seconds its frame was given.
    fn at_rest(&mut self) -> Vec<(u128, f64)> {
        let mut seen = Vec::new();
        for _ in 0..200 {
            self.pictures.update(&self.ctx, &self.session, &want(), self.now);
            for limits in self.asked.lock().unwrap().iter().skip(seen.len()) {
                seen.push((self.now.as_millis(), limits.frame_time.unwrap().as_secs_f64()));
            }
            let Some(wait) = self.wakes.lock().unwrap().drain(..).min() else { return seen };
            self.now += wait;
        }
        panic!("the page never came to rest: {seen:?}");
    }

    /// How many shapes and texts the window says are left out.
    fn said(&self) -> usize {
        self.pictures.skipped(1).iter().map(|s| s.count).sum()
    }
}

impl Drawer for Scripted {
    fn draw(&mut self, job: &Job) -> Rendered {
        let mut asked = self.asked.lock().unwrap();
        let skipped = self.script.get(asked.len()).into_iter().flatten();
        let skipped = skipped.map(|(kind, count)| Skipped { kind: *kind, count: *count, first: String::new() }).collect();
        asked.push(job.limits);
        let (width, height) = (job.view.width, job.view.height);
        Rendered { rgba_premul: vec![255; width as usize * height as usize * 4], width, height, skipped }
    }
}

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

/// A machine that was slow for two pictures in a row is asked again after a second, though the second picture gained nothing: the page does not stay cut for as long as
/// nobody touches it. The whole picture is the last one, and nothing asks for a frame after it.
#[test]
fn a_page_cut_by_two_slow_pictures_is_whole_once_the_machine_is_quick_again() {
    for kind in [SkipKind::FrameBudget, SkipKind::TextBudget] {
        let mut page = Still::new(&[&[(kind, 1)], &[(kind, 1)]]);
        assert_eq!(page.at_rest(), [(0, 0.12), (150, 1.5), (150, 3.0), (1_150, 6.0)], "{kind:?}");
        assert_eq!(page.said(), 0, "{kind:?}: the page is whole");
    }
}

/// A page that is too heavy for every picture is asked for after one, four and fifteen seconds more, with no more time than the last asking at once, and then never again.
#[test]
fn a_page_that_stays_too_heavy_comes_to_rest_and_says_what_is_left_out() {
    let heavy: &[(SkipKind, usize)] = &[(SkipKind::FrameBudget, 3), (SkipKind::TextBudget, 2)];
    let mut page = Still::new(&[heavy; 20]);
    assert_eq!(page.at_rest(), [(0, 0.12), (150, 1.5), (150, 3.0), (1_150, 6.0), (5_150, 6.0), (20_150, 6.0)]);
    assert_eq!(page.said(), 5);
    // The askings at once that gain something come before the waits, and take none of them away.
    let mut page = Still::new(&[&[(SkipKind::FrameBudget, 9)], &[(SkipKind::FrameBudget, 6)], &[(SkipKind::FrameBudget, 3)], heavy, heavy, heavy]);
    assert_eq!(page.at_rest(), [(0, 0.12), (150, 1.5), (150, 3.0), (150, 6.0), (1_150, 6.0), (5_150, 6.0), (20_150, 6.0)]);
}

/// Text past the characters a frame lays out is not missing for want of time: no wait helps it, so it is asked for again at once or not at all. Nor does a whole page wait.
#[test]
fn only_what_is_missing_for_want_of_time_is_asked_for_after_a_wait() {
    let long: &[(SkipKind, usize)] = &[(SkipKind::TextCharBudget, 4)];
    let mut page = Still::new(&[long; 20]);
    assert_eq!(page.at_rest(), [(0, 0.12), (150, 1.5), (150, 3.0)]);
    assert_eq!(page.said(), 4);
    let mut page = Still::new(&[]);
    assert_eq!(page.at_rest(), [(0, 0.12), (150, 1.5)]);
}

/// A page at rest loses nothing it has: a picture that a slower machine cut shorter than the one on the screen is not shown, and the window says what the shown one lacks.
#[test]
fn a_picture_asked_for_again_that_shows_less_does_not_take_the_place_of_the_one_on_the_screen() {
    let cut = |count| [(SkipKind::FrameBudget, count)];
    let mut page = Still::new(&[&cut(2), &cut(7), &cut(8), &cut(9), &cut(9)]);
    let asked = page.at_rest();
    assert_eq!((page.said(), page.pictures.image(1).unwrap().left_out), (2, 2));
    assert_eq!(asked.len(), 6, "and it is asked for as often as any other: {asked:?}");
    // One that shows more does.
    let mut page = Still::new(&[&cut(2), &cut(7), &cut(1), &cut(1), &cut(1)]);
    page.at_rest();
    assert_eq!((page.said(), page.pictures.image(1).unwrap().left_out), (1, 1));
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
