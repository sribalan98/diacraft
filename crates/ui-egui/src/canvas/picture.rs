//! The picture of the page on view: what is asked of the render worker, what is kept, and what is shown meanwhile.
//!
//! The drawing area asks for the part of the page it shows and a margin round it ([`MARGIN`]), as one image at the screen's pixel
//! density, kept with the part of the page it covers in inches: while a new picture is drawn the last one stays on the screen, moved and
//! scaled to where the page is now, and a pan or a zoom that stays inside the image asks for nothing. While the view moves the worker
//! draws within a short frame time (`MOVING_FRAME_TIME`); once the view has been still for [`REST_AFTER`] the picture is drawn again
//! within the full limits. An image is kept with its page, its revision and its document (the generation, which changes whenever a file
//! or a new drawing replaces the old one), and is shown only for the page and the document it is of. A picture at rest that left shapes
//! or labels out for want of time is asked for again, at once (`MAX_REASKS`) and then after longer and longer waits (`LATE_REASKS`). The
//! grid and the rulers are not in the image: neither is page content.

mod coverage;
mod page_image;
mod pending;
mod source;
mod want;

pub use coverage::Coverage;
pub use page_image::PageImage;
pub use want::{MAX_SIDE_PX, Want};

use pending::Pending;
use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Duration;

use diacraft_engine::Session;
use diacraft_engine::doc::Document;
use diacraft_render::{Limits, Rendered, SkipKind, Skipped, View};
use egui::{Context, Rect, TextureOptions, vec2};
use kurbo::Affine;

use crate::canvas::render_worker::{Done, Job, MakeDrawer, RenderWorker, bundled_drawer};
pub(crate) use source::PictureSource;

/// How far past the drawing area the image reaches on each side, as a share of the area: a small pan stays inside it.
pub const MARGIN: f32 = 0.25;

/// The most pixels of an image with its margin; past it the margin is dropped. 24 million is 96 MB of pixels.
pub const MAX_PIXELS: f32 = 24.0e6;

/// How long the view must stand still before the picture is drawn again within the full limits.
pub const REST_AFTER: Duration = Duration::from_millis(150);

/// The frame time and the text time of a picture drawn while the view moves. A project rule: a short frame draws what it can, and the
/// picture at rest completes it.
pub(crate) const MOVING_FRAME_TIME: Duration = Duration::from_millis(120);
pub(crate) const MOVING_TEXT_TIME: Duration = Duration::from_millis(40);

/// How many times a picture at rest that ran out of time is asked for again at once. Each asks for twice the time of the one before
/// ([`limits_for`]), so the three pictures together take at most seven times the renderer's defaults (about 10 s of a worker thread that
/// a newer request stops at once). The text laid out the first time is kept by the renderer, so the next picture reaches further; a
/// picture is asked again only once the view is still, and at once only while the one before it left fewer out than the one before that.
pub(crate) const MAX_REASKS: u8 = 2;

/// How long after the last picture one that still lacks something for want of time is asked for once more while the view stands still, each
/// with the time of the last of [`MAX_REASKS`]: a machine that was slow for a moment (short of memory, or its disk busy) is quick again by
/// then. A page too heavy for all of them comes to rest after the last, and the status bar says what is left out.
pub(crate) const LATE_REASKS: [Duration; 3] = [Duration::from_secs(1), Duration::from_secs(4), Duration::from_secs(15)];

/// The frame time of a picture drawn on the window's own thread, where a slow frame is a frozen window (the web).
const INLINE_FRAME_TIME: Duration = Duration::from_millis(200);

/// How long the window waits after a drawing that failed before it asks again, so a failure that repeats is not a busy loop.
const FAILURE_BACKOFF: Duration = Duration::from_secs(1);

/// The most requests whose answers are still awaited. An answer for a request no longer in the list is dropped.
const MAX_PENDING: usize = 8;

/// What the page says when the drawing of it failed and no picture came: the renderer met a bug and the frame is lost.
pub(crate) const LOST_FRAME: &str = "This page could not be drawn. DiaCraft met an internal problem while drawing it. \
    Your drawing is not changed. Please report this bug.";

/// The image to ask for and the part of the page it covers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub width: u32,
    pub height: u32,
    /// The transform of [`View::to_px`], as `Affine` coefficients.
    pub to_px: [f64; 6],
    /// What the image covers.
    pub covers: Coverage,
    /// The part of the page the drawing area shows: what the image must cover.
    pub needed: Coverage,
}

/// The pictures of the pages: the worker, the picture on the screen and the requests in flight.
pub struct Pictures {
    /// Where the worker's drawer comes from, and whether it runs on a thread: a thread started when the first page with something on it is shown, or the window's own.
    source: Arc<PictureSource>,
    worker: Option<RenderWorker>,
    generation: u64,
    serial: u64,
    /// The document as the worker was last given it, with the revision and the generation it is of.
    doc: Option<(u64, u64, Arc<Document>)>,
    image: Option<PageImage>,
    pending: VecDeque<Pending>,
    /// Where the page was on the last frame: scale, then the top left of the page.
    last_view: Option<(f64, f32, f32)>,
    /// When the view last moved and when a drawing last failed, by the window's clock ([`crate::clock::Clock`]) and not the machine's.
    moved_at: Option<Duration>,
    failed_at: Option<Duration>,
    /// The window's clock at the frame being drawn: what a picture that fails is dated by.
    now: Duration,
    /// What the last picture of full quality left out, with the page and revision it is of.
    skipped: Option<(u32, u64, u64, Vec<Skipped>)>,
    /// Why the last picture of a page has nothing on it though the page has shapes: the drawing failed (a panic the worker or the renderer
    /// caught), with the page and the generation it is of. The page shows it in words.
    lost: Option<(u32, u64, String)>,
    /// Frames lost whole to a caught panic, and shapes lost to one, since the window began: what `ui.inspect` says.
    pub frames_lost: u64,
    pub shapes_lost: u64,
    /// Caught panics the window has not yet added to its own count ([`Pictures::take_panics`]).
    unreported: u64,
    /// Jobs sent, and pictures received, since the window began.
    pub requested: u64,
    pub received: u64,
    /// How long the last picture took to draw.
    pub last_took: Duration,
}

/// What a request is: a picture while the view moves (`rough`), or one at rest, and which asking of the picture at rest it is.
#[derive(Clone, Copy)]
struct Ask {
    rough: bool,
    attempt: u8,
    /// Whether it makes the pictures still being drawn pointless: no picture on its way serves the view it is for.
    supersedes: bool,
}

impl Pictures {
    /// Pictures drawn on a worker thread over the machine's fonts.
    pub fn new() -> Pictures {
        Pictures::from_source(Arc::new(PictureSource::system()))
    }

    /// Pictures drawn by `make`'s drawer on a worker thread.
    pub fn threaded(make: MakeDrawer) -> Pictures {
        Pictures::from_source(Arc::new(PictureSource::given(make, false)))
    }

    /// Pictures drawn by `make`'s drawer on the calling thread, at once.
    pub fn inline(make: MakeDrawer) -> Pictures {
        Pictures::from_source(Arc::new(PictureSource::given(make, true)))
    }

    /// Pictures drawn by the drawers `source` makes.
    pub(crate) fn from_source(source: Arc<PictureSource>) -> Pictures {
        Pictures {
            source,
            worker: None,
            generation: 1,
            serial: 0,
            doc: None,
            image: None,
            pending: VecDeque::new(),
            last_view: None,
            moved_at: None,
            failed_at: None,
            now: Duration::ZERO,
            skipped: None,
            lost: None,
            frames_lost: 0,
            shapes_lost: 0,
            unreported: 0,
            requested: 0,
            received: 0,
            last_took: Duration::ZERO,
        }
    }

    /// A different document replaced the old one: nothing drawn for the old one is shown or accepted again.
    pub fn reset(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.doc = None;
        self.image = None;
        self.pending.clear();
        self.skipped = None;
        self.lost = None;
        self.failed_at = None;
        // The view of the new document is a new view: its first picture is drawn at once, within the short limits.
        self.last_view = None;
        self.moved_at = None;
        // The old document's laid-out text and decoded pictures (and the parts of its file they hold on to) must not outlive it, and a job
        // still drawing it is stopped.
        if let Some(worker) = &mut self.worker {
            worker.clear_caches();
        }
    }

    /// Which document the pictures are of: it changes whenever a file or a new drawing replaces the old one ([`Pictures::reset`]).
    pub(crate) fn generation(&self) -> u64 {
        self.generation
    }

    /// The picture that is shown for `page`, if there is one.
    pub fn image(&self, page: u32) -> Option<&PageImage> {
        self.image.as_ref().filter(|i| i.page == page && i.generation == self.generation)
    }

    /// What the last full picture of `page` left out or drew by a stand-in.
    pub fn skipped(&self, page: u32) -> &[Skipped] {
        match &self.skipped {
            Some((p, generation, _, list)) if *p == page && *generation == self.generation => list,
            _ => &[],
        }
    }

    /// Why the picture of `page` is missing or empty, in words for the page, if the drawing of it failed.
    pub fn lost(&self, page: u32) -> Option<&str> {
        match &self.lost {
            Some((p, generation, words)) if *p == page && *generation == self.generation => Some(words),
            _ => None,
        }
    }

    /// The caught panics (a frame lost whole, a shape lost) since the last call: the window adds them to the panics it reports, so that a
    /// check of `ui.inspect` sees a page that failed to draw.
    pub(crate) fn take_panics(&mut self) -> u64 {
        std::mem::take(&mut self.unreported)
    }

    /// Whether a request is in flight.
    pub fn busy(&self) -> bool {
        !self.pending.is_empty()
    }

    /// Takes the answers that have arrived, and asks for a picture if `want` needs one. → the message of a drawing that failed.
    pub fn update(&mut self, ctx: &Context, session: &Session, want: &Want, now: Duration) -> Option<String> {
        let Some(doc) = session.document() else {
            self.now = now;
            return self.receive(ctx);
        };
        self.update_doc(ctx, doc, session.revision(), want, now)
    }

    /// [`Pictures::update`] for a document that is not the session's: the copy a theme preview draws (`theme_preview.rs`). `revision` says which version of it this is: a picture of
    /// another revision is drawn again, and one that arrives late for an older revision does not replace a newer one.
    pub(crate) fn update_doc(&mut self, ctx: &Context, doc: &Document, revision: u64, want: &Want, now: Duration) -> Option<String> {
        self.now = now;
        let mut failure = self.receive(ctx);
        if !has_content(doc, want.page) {
            // A page with nothing on it needs no picture, and no thread.
            self.image = self.image.take().filter(|i| i.page != want.page);
            self.lost = self.lost.take().filter(|(page, ..)| *page != want.page);
            self.pending.retain(|p| p.page != want.page);
            return failure;
        }
        let view = (want.scale, want.page_rect.min.x, want.page_rect.min.y);
        let moved =
            self.last_view.is_none_or(|(s, x, y)| (s - view.0).abs() > 1e-6 * s.max(1.0) || (x - view.1).abs() > 0.01 || (y - view.2).abs() > 0.01);
        if moved {
            self.moved_at = Some(now);
        }
        self.last_view = Some(view);
        let moving = self.moved_at.is_some_and(|t| now.saturating_sub(t) < REST_AFTER);
        if moving {
            // Wake up once the view has stood still, to draw the picture again in full.
            ctx.request_repaint_after(REST_AFTER);
        }
        if self.failed_at.is_some_and(|t| now.saturating_sub(t) < FAILURE_BACKOFF) {
            ctx.request_repaint_after(FAILURE_BACKOFF);
            return failure;
        }
        let Some(plan) = plan(want) else { return failure };
        let generation = self.generation;
        let ppi = plan.to_px[0];
        let wanted = (want.page, generation, revision, ppi);
        let from_image = self.image.as_ref().filter(|i| serves(i.page, i.generation, i.revision, i.px_per_inch, &i.covers, wanted, &plan.needed));
        let from_pending = self.pending.iter().rev().find(|p| p.serves(want.page, generation, revision, ppi, &plan.needed));
        // A picture of full quality that ran out of time asks again when it is time for it and the view is still, a bounded number of times
        // (never on the web's own thread, where each asking would freeze the window). Until then it counts as whole.
        let again = match from_image.filter(|_| !self.drawn_on_the_ui_thread()).and_then(|i| i.again) {
            Some((_, due)) if due > now => {
                ctx.request_repaint_after(due.saturating_sub(now));
                None
            }
            asking => asking.map(|(attempt, _)| attempt),
        };
        let image_full = from_image.is_some_and(|i| !i.rough) && again.is_none();
        let full = image_full || from_pending.is_some_and(|p| !p.rough);
        let rough_only = !full && (from_image.is_some() || from_pending.is_some());
        let submit = !full && (!rough_only || !moving);
        if submit {
            let rough = moving;
            let attempt = if rough { 0 } else { again.unwrap_or(0) };
            // A picture of the same view that is already on its way (a rough one, with the full one now asked for) is not stopped.
            let supersedes = from_pending.is_none();
            if let Some(error) = self.request(ctx, doc, (want.page, revision), &plan, Ask { rough, attempt, supersedes }) {
                failure = failure.or(Some(error));
            }
            // A drawer on this thread has answered already.
            failure = failure.or(self.receive(ctx));
        }
        failure
    }

    /// Whether a picture is drawn on the window's own thread where that freezes the window: the web, whose worker is inline.
    fn drawn_on_the_ui_thread(&self) -> bool {
        inline_limits_apply(self.worker.as_ref().is_some_and(RenderWorker::is_inline))
    }

    /// Sends the request for `plan`, the `attempt`th asking for it.
    fn request(&mut self, ctx: &Context, doc: &Document, (page, revision): (u32, u64), plan: &Plan, ask: Ask) -> Option<String> {
        let Ask { rough, attempt, supersedes } = ask;
        let shared = match &self.doc {
            Some((generation, rev, shared)) if *generation == self.generation && *rev == revision => Arc::clone(shared),
            _ => {
                let shared = Arc::new(doc.clone());
                self.doc = Some((self.generation, revision, Arc::clone(&shared)));
                shared
            }
        };
        if self.worker.is_none() {
            self.worker = self.start(ctx);
        }
        let worker = self.worker.as_mut()?;
        // The worker says where a picture is drawn: a thread that could not be had (the web) leaves a worker that draws inline, whatever mode
        // was asked for (the report said the inline limit applied there; it never did).
        let limits = limits_for(rough, inline_limits_apply(worker.is_inline()), attempt);
        self.serial += 1;
        let serial = self.serial;
        let view = View { to_px: Affine::new(plan.to_px), width: plan.width, height: plan.height };
        self.pending.push_back(Pending {
            serial,
            page,
            revision,
            generation: self.generation,
            px_per_inch: plan.to_px[0],
            covers: plan.covers,
            rough,
            attempt,
        });
        while self.pending.len() > MAX_PENDING {
            self.pending.pop_front();
        }
        self.requested += 1;
        worker.submit(Job { serial, doc: shared, page, view, limits, supersedes, cancel: None, sheet: None });
        None
    }

    fn start(&mut self, ctx: &Context) -> Option<RenderWorker> {
        let make = self.source.make();
        if self.source.is_inline() {
            Some(RenderWorker::inline(make))
        } else {
            RenderWorker::spawn(ctx.clone(), make).or_else(|| Some(RenderWorker::inline(bundled_drawer())))
        }
    }

    /// The view that owns these pictures is not shown: the worker, with its thread and what the renderer keeps, is given up, and the requests in flight with it. The last image stays,
    /// so the view paints it again at once when it is shown, until the next picture is ready. A worker is started again by the next request.
    pub(crate) fn rest(&mut self) {
        if let Some(mut worker) = self.worker.take() {
            // A picture still being drawn is stopped, and the thread ends when its channel is let go.
            worker.clear_caches();
        }
        self.pending.clear();
        self.doc = None;
    }

    /// Whether a render worker is held.
    pub(crate) fn has_worker(&self) -> bool {
        self.worker.is_some()
    }

    /// How many pixels the image kept holds.
    pub(crate) fn image_pixels(&self) -> u64 {
        self.image.as_ref().map_or(0, |i| (i.size[0] as u64).saturating_mul(i.size[1] as u64))
    }

    /// Lets go of the image kept, for a view that is not shown and whose images together hold more pixels than the budget allows.
    pub(crate) fn drop_image(&mut self) {
        self.image = None;
    }

    /// Takes in the answers that have arrived. → the message of the first failure among them.
    fn receive(&mut self, ctx: &Context) -> Option<String> {
        let done = self.worker.as_mut().map(RenderWorker::poll).unwrap_or_default();
        let mut failure = None;
        for answer in done {
            if let Some(msg) = self.accept(ctx, answer) {
                failure = failure.or(Some(msg));
            }
        }
        failure
    }

    fn accept(&mut self, ctx: &Context, done: Done) -> Option<String> {
        // Serial 0 is the worker's own: it could not start with the machine's fonts.
        if done.serial == 0 {
            let failure = done.result.err();
            if failure.is_some() {
                // The machine's fonts could not be read, which a panic in the font scan caused: caught, and counted as one.
                self.frames_lost += 1;
                self.unreported += 1;
            }
            return failure;
        }
        let at = self.pending.iter().position(|p| p.serial == done.serial)?;
        let pending = self.pending.remove(at)?;
        // Requests older than the answer that came are not going to matter.
        self.pending.retain(|p| p.serial > done.serial);
        if pending.generation != self.generation {
            return None;
        }
        self.last_took = done.took;
        let rendered = match done.result {
            Ok(rendered) => rendered,
            Err(msg) => {
                // The worker caught a panic in drawing and no picture came: the page says so, in words, over what it showed.
                self.failed_at = Some(self.now);
                self.frames_lost += 1;
                self.unreported += 1;
                self.lost = Some((pending.page, pending.generation, LOST_FRAME.to_owned()));
                return Some(msg);
            }
        };
        // A frame that a newer request stopped has no picture, and says nothing about the page.
        if rendered.count(SkipKind::Cancelled) > 0 {
            return None;
        }
        self.received += 1;
        // The worker made the image and counted its lit pixels; the window's thread has only to upload it.
        let lit = done.lit;
        self.account(&rendered, pending.page, pending.generation, lit);
        // Text past the characters a frame lays out counts too: the next picture reaches further, but a wait does not help it.
        let for_time = rendered.count(SkipKind::FrameBudget).saturating_add(rendered.count(SkipKind::TextBudget));
        let left_out = for_time.saturating_add(rendered.count(SkipKind::TextCharBudget));
        let shown = self.image.as_mut().filter(|i| i.page == pending.page && i.generation == pending.generation);
        let before = shown.as_ref().filter(|i| pending.attempt > 0 && i.revision == pending.revision).map(|i| i.left_out);
        let next = next_asking(pending.attempt, before.is_none_or(|n| left_out < n), for_time > 0);
        let again = next.filter(|_| !pending.rough && left_out > 0).map(|(attempt, wait)| (attempt, self.now.saturating_add(wait)));
        if let Some(shown) = shown.filter(|_| before.is_some_and(|n| left_out > n)) {
            // The machine was slower than for the picture on the screen: that one shows more of the page, and stays.
            shown.again = again;
            ctx.request_repaint();
            return None;
        }
        if !pending.rough {
            self.skipped = Some((pending.page, pending.generation, pending.revision, rendered.skipped.clone()));
        }
        let image = done.image?;
        let size = image.size;
        // A newer picture of the same page is not replaced by an older one that arrives late.
        let previous = self.image.as_ref().filter(|i| i.page == pending.page && i.generation == pending.generation);
        if previous.is_some_and(|i| i.revision > pending.revision) {
            return None;
        }
        let texture = ctx.load_texture(format!("page-{}", pending.serial), image, TextureOptions::LINEAR);
        self.image = Some(PageImage {
            texture,
            page: pending.page,
            revision: pending.revision,
            generation: pending.generation,
            px_per_inch: pending.px_per_inch,
            covers: pending.covers,
            rough: pending.rough,
            size,
            lit,
            left_out,
            again,
        });
        ctx.request_repaint();
        None
    }
}

impl Pictures {
    /// Counts what a picture says it lost to a caught panic, and keeps the words for the page when it lost all it had: the renderer's own
    /// net lost the frame ([`SkipKind::Recovered`]), or shapes failed and nothing at all is on the picture.
    fn account(&mut self, rendered: &Rendered, page: u32, generation: u64, lit: usize) {
        let (recovered, shapes) = (rendered.count(SkipKind::Recovered), rendered.count(SkipKind::ShapeFailed));
        let shapes_u64 = u64::try_from(shapes).unwrap_or(u64::MAX);
        if recovered > 0 {
            self.frames_lost = self.frames_lost.saturating_add(1);
        }
        self.shapes_lost = self.shapes_lost.saturating_add(shapes_u64);
        self.unreported = self.unreported.saturating_add(u64::from(recovered > 0)).saturating_add(shapes_u64);
        if recovered > 0 {
            self.lost = Some((page, generation, LOST_FRAME.to_owned()));
        } else if shapes > 0 && lit == 0 {
            let which = if shapes == 1 { "the shape on it" } else { "any of its shapes" };
            let words = format!(
                "This page could not be drawn: DiaCraft could not draw {which}, because of an internal problem. \
                 Your drawing is not changed. Please report this bug."
            );
            self.lost = Some((page, generation, words));
        } else if self.lost.as_ref().is_some_and(|(p, g, _)| *p == page && *g == generation) {
            // A picture that drew is the answer to an earlier failure of the same page.
            self.lost = None;
        }
    }
}

impl Default for Pictures {
    fn default() -> Pictures {
        Pictures::new()
    }
}

fn finite_rect(r: Rect) -> bool {
    r.min.x.is_finite() && r.min.y.is_finite() && r.max.x.is_finite() && r.max.y.is_finite()
}

/// The image that serves `want`: the drawing area and a margin, as pixels at the screen's density. `None` when there is nothing to
/// draw into (no area, no scale, no pixel density).
pub fn plan(want: &Want) -> Option<Plan> {
    let (scale, ppp) = (want.scale, f64::from(want.ppp));
    if !(scale.is_finite() && scale > 0.0 && ppp.is_finite() && ppp > 0.0) || !finite_rect(want.page_rect) || !finite_rect(want.area) {
        return None;
    }
    // Two pixels short of the limit: the image starts on a whole pixel and ends on one.
    let limit = want.side_limit();
    let max_pts = (limit - 2.0) / want.ppp;
    // What must be covered: the drawing area, cut to what an image can hold, about its middle.
    let centre = want.area.center();
    let (w, h) = (want.area.width().min(max_pts), want.area.height().min(max_pts));
    if w < 1.0 || h < 1.0 {
        return None;
    }
    let needed = Rect::from_center_size(centre, vec2(w, h));
    // With the margin, unless that is too large an image.
    let wide = needed.expand2(vec2(w * MARGIN, h * MARGIN));
    let big = wide.width() > max_pts || wide.height() > max_pts || wide.width() * wide.height() * want.ppp * want.ppp > MAX_PIXELS;
    let region = if big { needed } else { wide };
    // The image starts on a device pixel, so it lies on the screen's pixels at rest.
    let left = (f64::from(region.min.x) * ppp).floor() / ppp;
    let top = (f64::from(region.min.y) * ppp).floor() / ppp;
    let width = ((f64::from(region.max.x) - left) * ppp).ceil().max(1.0);
    let height = ((f64::from(region.max.y) - top) * ppp).ceil().max(1.0);
    if width > f64::from(limit) || height > f64::from(limit) {
        return None;
    }
    let (px, py) = (f64::from(want.page_rect.min.x), f64::from(want.page_rect.max.y));
    // Inches of the page at a screen point.
    let inch_x = |sx: f64| (sx - px) / scale;
    let inch_y = |sy: f64| (py - sy) / scale;
    let covers = Coverage { x0: inch_x(left), y0: inch_y(top + height / ppp), x1: inch_x(left + width / ppp), y1: inch_y(top) };
    let needed_in = Coverage {
        x0: inch_x(f64::from(needed.min.x)),
        y0: inch_y(f64::from(needed.max.y)),
        x1: inch_x(f64::from(needed.max.x)),
        y1: inch_y(f64::from(needed.min.y)),
    };
    // x' = sx x + tx, y' = -sy y + ty: paper inches (y up) to device pixels (y down) from the image's top left.
    let to_px = [scale * ppp, 0.0, 0.0, -scale * ppp, (px - left) * ppp, (py - top) * ppp];
    Some(Plan { width: width as u32, height: height as u32, to_px, covers, needed: needed_in })
}

/// Whether a picture of `page`, `generation` and `revision` at `px_per_inch`, covering `covers`, serves what is wanted.
fn serves(page: u32, generation: u64, revision: u64, ppi: f64, covers: &Coverage, wanted: (u32, u64, u64, f64), needed: &Coverage) -> bool {
    let (w_page, w_generation, w_revision, w_ppi) = wanted;
    page == w_page && generation == w_generation && revision == w_revision && (ppi - w_ppi).abs() <= 1e-3 * w_ppi && covers.holds(needed, 0.5 / w_ppi)
}

/// Whether a picture drawn by a worker that `is_inline` is drawn on the window's own thread where that freezes the window: only on the web,
/// where the worker is inline because no thread could be had. (On other systems an inline worker is a test's, and draws within the
/// defaults, so that a slow machine does not change what a test sees.)
fn inline_limits_apply(is_inline: bool) -> bool {
    is_inline && cfg!(target_arch = "wasm32")
}

/// The asking after the `attempt`th of a picture at rest that left something out, and how long to wait for it: at once while there is
/// `progress` (it left fewer out than the one before it), then after the waits of [`LATE_REASKS`] if some of it is missing `for_time`.
fn next_asking(attempt: u8, progress: bool, for_time: bool) -> Option<(u8, Duration)> {
    if progress && attempt < MAX_REASKS {
        return Some((attempt.saturating_add(1), Duration::ZERO));
    }
    let last = attempt.max(MAX_REASKS);
    let wait = LATE_REASKS.get(usize::from(last.saturating_sub(MAX_REASKS))).filter(|_| for_time)?;
    Some((last.saturating_add(1), *wait))
}

/// The limits a picture is drawn within. The picture at rest has the renderer's defaults; one asked for again (`attempt` above 0) has twice
/// the time for each asking before it, up to [`MAX_REASKS`] of them, for the frame and for its text; one drawn on the window's own thread
/// has [`INLINE_FRAME_TIME`] and is not given more.
fn limits_for(rough: bool, on_the_ui_thread: bool, attempt: u8) -> Limits {
    let mut limits = Limits::default();
    if rough {
        limits.frame_time = Some(MOVING_FRAME_TIME);
        limits.text_time = Some(MOVING_TEXT_TIME);
    } else if on_the_ui_thread {
        limits.frame_time = Some(INLINE_FRAME_TIME);
    } else if attempt > 0 {
        let times = 1u32.checked_shl(u32::from(attempt.min(MAX_REASKS))).unwrap_or(u32::MAX);
        limits.frame_time = limits.frame_time.map(|t| t.saturating_mul(times));
        limits.text_time = limits.text_time.map(|t| t.saturating_mul(times));
    }
    limits
}

/// Whether page `id` or a background page behind it has a shape.
pub fn has_content(doc: &Document, id: u32) -> bool {
    doc.page(id).is_some_and(|p| !p.shapes.is_empty()) || doc.background_chain(id).iter().any(|p| !p.shapes.is_empty())
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/canvas/picture/tests.rs"]
mod tests;
