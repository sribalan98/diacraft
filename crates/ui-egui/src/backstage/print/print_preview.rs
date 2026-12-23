//! The picture of a sheet in the Print view: what is asked of the render worker, and what is shown meanwhile.
//!
//! The preview shows a sheet of the print as the printer would be given it: the same plan (`diacraft_render::print`) and the same walk as
//! the PDF, drawn as pixels (`Renderer::render_sheet`), in the colours chosen, so that black and white draws it in greys and asks for it
//! again at once ([`Key`] holds what a picture is of). The window asks for the sheet it shows at a resolution that serves its size on the
//! screen, and a worker of the page pictures' own kind (`render_worker.rs`) draws it: a frame never waits for a sheet. The last sheet
//! drawn stays on the screen, scaled to where the sheet is now, until the next arrives, and one of another sheet is never shown in its
//! place. A header or footer that tells the time makes a new picture each second the clock moves: the one before stays meanwhile, and one
//! being drawn is let finish, so that a sheet slower than its clock is shown all the same. Where a thread cannot be had the bundled
//! faces' drawer runs inline, and a test gives the preview an inline worker of its own.

use std::sync::Arc;

use diacraft_engine::doc::Document;
use diacraft_render::print::{PrintColor, Sheet};
use diacraft_render::{Limits, SkipKind, View};
use egui::{Context, TextureHandle, TextureOptions};
use kurbo::Affine;

use crate::canvas::render_worker::{Done, Job, MakeDrawer, RenderWorker, bundled_drawer, system_drawer};

/// The resolutions a sheet is drawn at, in pixels to the inch. A sheet is drawn at the least of them that serves its size on the screen, so that a
/// small change of the window's size or of the zoom asks for nothing.
const RESOLUTIONS: [f64; 9] = [24.0, 36.0, 48.0, 72.0, 96.0, 144.0, 192.0, 288.0, 384.0];

/// The longest side of a sheet's picture, in pixels, whatever the screen asks: a sheet of 44 inches at 384 would be 17,000.
pub(crate) const MAX_SIDE_PX: f64 = 4096.0;

/// What the preview says when a sheet could not be drawn.
pub(crate) const LOST_SHEET: &str =
    "This sheet could not be drawn. DiaCraft met an internal problem while drawing it. Your drawing is not changed. Please report this bug.";

/// What a picture is of: the document, the revision, what is printed (a count that moves when the scope does, `PrintState::scope_serial`), the
/// sheet of the print, the resolution and the colours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Key {
    generation: u64,
    revision: u64,
    scope: u64,
    /// The moment a header or footer with a date or time field tells (a count that moves when what the fields show does, `PrintState::clock_serial`).
    clock: u64,
    pub sheet: usize,
    /// Pixels to the inch, a whole number from [`RESOLUTIONS`].
    ppi: u32,
    color: PrintColor,
}

/// A sheet's picture on the screen.
pub(crate) struct Shown {
    pub texture: TextureHandle,
    pub key: Key,
}

/// The preview's worker and what it has drawn.
pub(crate) struct Preview {
    /// The drawer the worker is made with, until the worker starts.
    make: Option<MakeDrawer>,
    worker: Option<RenderWorker>,
    serial: u64,
    /// The document as the worker was last given it, with the generation and revision it is of.
    doc: Option<(u64, u64, Arc<Document>)>,
    /// The request on its way: its serial, and what it is of.
    pending: Option<(u64, Key)>,
    shown: Option<Shown>,
    /// Why the last sheet has no picture, and what it was of: drawing it failed.
    lost: Option<(String, Key)>,
    /// How many sheets have been asked for, and how many have arrived.
    pub requested: u64,
    pub received: u64,
}

impl Preview {
    /// Sheets drawn on a thread of their own, over the machine's faces and the bundled ones.
    pub(crate) fn threaded() -> Preview {
        Preview::with_drawer(system_drawer())
    }

    /// Sheets drawn on a thread of their own by `make`'s drawer: over the database the application shares (`DiacraftApp::with_fonts`).
    pub(crate) fn threaded_with(make: MakeDrawer) -> Preview {
        Preview::with_drawer(make)
    }

    fn with_drawer(make: MakeDrawer) -> Preview {
        Preview { make: Some(make), worker: None, serial: 0, doc: None, pending: None, shown: None, lost: None, requested: 0, received: 0 }
    }

    /// Whether a sheet is being drawn.
    pub(crate) fn busy(&self) -> bool {
        self.pending.is_some()
    }

    /// Why the sheet has no picture, in words, if drawing it failed.
    pub(crate) fn lost(&self) -> Option<&str> {
        self.lost.as_ref().map(|(words, _)| words.as_str())
    }

    /// The picture last drawn, if it is of `sheet` of this document and of what is printed now (`scope`): whatever its revision, its resolution and the moment
    /// its fields tell.
    pub(crate) fn shown_for(&self, generation: u64, scope: u64, sheet: usize) -> Option<&Shown> {
        self.shown.as_ref().filter(|s| s.key.generation == generation && s.key.scope == scope && s.key.sheet == sheet)
    }

    /// Forgets what was drawn: another document is open.
    pub(crate) fn reset(&mut self) {
        self.doc = None;
        self.pending = None;
        self.shown = None;
        self.lost = None;
        if let Some(worker) = &mut self.worker {
            worker.clear_caches();
        }
    }

    /// Asks for `sheet` (the `number`th of the print of `scope`, its fields told at `clock`) at `px_per_inch` in `color` if it is not the picture shown or
    /// already on its way.
    pub(crate) fn want(
        &mut self,
        ctx: &Context,
        doc: &Document,
        (generation, revision, scope, clock): (u64, u64, u64, u64),
        number: usize,
        sheet: &Sheet,
        (px_per_inch, color): (f64, PrintColor),
    ) {
        let key = Key { generation, revision, scope, clock, sheet: number, ppi: px_per_inch.round().max(1.0) as u32, color };
        // A sheet that could not be drawn is not asked for again while nothing but the moment its fields tell has changed: asking again would ask every frame, and
        // lose it every frame. The words are of that sheet, so another takes them away.
        if let Some((_, lost)) = &self.lost {
            if (Key { clock, ..*lost }) == key {
                return;
            }
            self.lost = None;
        }
        if self.shown.as_ref().is_some_and(|s| s.key == key) {
            return;
        }
        // One on its way that tells an earlier moment and differs in nothing else is let finish: the frame that takes it in asks for this moment's.
        if self.pending.is_some_and(|(_, k)| Key { clock, ..k } == key) {
            return;
        }
        if self.worker.is_none() {
            self.worker = self.start(ctx);
        }
        let shared = match &self.doc {
            Some((g, r, shared)) if *g == generation && *r == revision => Arc::clone(shared),
            _ => {
                let shared = Arc::new(doc.clone());
                self.doc = Some((generation, revision, Arc::clone(&shared)));
                shared
            }
        };
        let Some(worker) = self.worker.as_mut() else { return };
        self.serial += 1;
        let serial = self.serial;
        let (width, height) = ((sheet.width * px_per_inch).ceil().max(1.0), (sheet.height * px_per_inch).ceil().max(1.0));
        let view = View { to_px: Affine::IDENTITY, width: width as u32, height: height as u32 };
        self.pending = Some((serial, key));
        self.requested += 1;
        worker.submit(Job {
            serial,
            doc: shared,
            page: sheet.page,
            view,
            limits: Limits::default(),
            supersedes: true,
            cancel: None,
            sheet: Some(Box::new((sheet.clone(), px_per_inch, color))),
        });
    }

    fn start(&mut self, ctx: &Context) -> Option<RenderWorker> {
        let make = self.make.take()?;
        RenderWorker::spawn(ctx.clone(), make).or_else(|| Some(RenderWorker::inline(bundled_drawer())))
    }

    /// Takes in the pictures that have arrived.
    pub(crate) fn poll(&mut self, ctx: &Context) {
        let done = self.worker.as_mut().map(RenderWorker::poll).unwrap_or_default();
        for answer in done {
            self.accept(ctx, answer);
        }
    }

    fn accept(&mut self, ctx: &Context, done: Done) {
        // Serial 0 is the worker's own: it could not start with the machine's faces. It draws on with the bundled ones.
        if done.serial == 0 {
            return;
        }
        let Some((serial, key)) = self.pending else { return };
        if done.serial != serial {
            return;
        }
        self.pending = None;
        let rendered = match done.result {
            Ok(rendered) => rendered,
            Err(_) => {
                self.lost = Some((LOST_SHEET.to_owned(), key));
                return;
            }
        };
        // A sheet that a newer request stopped has no picture, and says nothing.
        if rendered.count(SkipKind::Cancelled) > 0 {
            return;
        }
        if rendered.count(SkipKind::Recovered) > 0 {
            self.lost = Some((LOST_SHEET.to_owned(), key));
            return;
        }
        self.received += 1;
        let Some(image) = done.image else { return };
        self.lost = None;
        let texture = ctx.load_texture(format!("print-sheet-{serial}"), image, TextureOptions::LINEAR);
        self.shown = Some(Shown { texture, key });
        ctx.request_repaint();
    }
}

/// The resolution to draw a sheet at, in pixels to the inch: it shows `inches_wide` across `points` screen points of `pixels_per_point` pixels each,
/// and the least resolution of [`RESOLUTIONS`] that serves that is chosen, held to [`MAX_SIDE_PX`] on the sheet's longer side (and to `max_side`, what
/// the graphics back end takes of a texture).
pub(crate) fn resolution(points: f64, pixels_per_point: f64, sheet: (f64, f64), max_side: f64) -> f64 {
    let longer = sheet.0.max(sheet.1).max(1.0e-6);
    let across = sheet.0.max(1.0e-6);
    let wanted = if points.is_finite() && pixels_per_point.is_finite() && points > 0.0 && pixels_per_point > 0.0 {
        points * pixels_per_point / across
    } else {
        RESOLUTIONS[0]
    };
    let cap = (MAX_SIDE_PX.min(if max_side.is_finite() && max_side > 16.0 { max_side } else { MAX_SIDE_PX }) / longer).max(RESOLUTIONS[0]);
    let chosen = RESOLUTIONS.iter().copied().find(|r| *r >= wanted).unwrap_or(RESOLUTIONS[RESOLUTIONS.len() - 1]);
    // The least resolution is the floor even for a sheet too large for it: a smaller picture is not asked for.
    chosen.min(RESOLUTIONS.iter().copied().filter(|r| *r <= cap).fold(RESOLUTIONS[0], f64::max))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/backstage/print/print_preview/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/backstage/print/print_preview/seams.rs"]
mod seams;
