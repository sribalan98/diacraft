//! The pictures of a copy: the PNG, SVG, PDF and EMF a window offers other programs beside the shapes.
//! The rules are `docs/commands/clipboard.md`'s.
//!
//! A copy keeps a view of its drawing that holds only what it copied (a group's member carried out of its groups, as a paste carries it), with what
//! the drawing holds for them; a picture asked for later is of that view. A picture of shapes is the box of what they draw and a pixel of margin, at
//! 96 pixels to the inch, and the four formats of one copy share the box.
//!
//! A picture past its bounds (pixels, inches, the EMF writer's caps, the distance from the page's corner, its bytes: [`ClipboardPicture::raster`]),
//! or one the renderer cannot finish, is refused, never given in part; one write of the clipboard takes at most [`PICTURE_TIME`].

mod area;
mod clipboard_picture;
mod extent;
mod picture_error;
mod taken;

pub use clipboard_picture::ClipboardPicture;
pub use picture_error::PictureError;

pub(super) use taken::Taken;

use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use diacraft_color::Rgba;
use diacraft_doc::{Document, Owner, ShapeRef};
use diacraft_fonts::FontDb;
use diacraft_render::export::{export_limits, unpremultiply};
use diacraft_render::{Limits, Parallel, Renderer, SkipKind, Skipped, View, default_threads, page_paper_size};

// std's `Instant` panics in the browser, where the web build makes these pictures for its clipboard; elsewhere it is std's.
use web_time::Instant;

use super::carry_out;
use crate::draw::Problem;
use crate::draw::arrange::Rect;
use crate::draw::lift::{Affine as LiftBy, Lift};
use crate::draw::read::units_per_inch;
use area::Area;

/// The pixels to the inch of every picture of a copy.
pub const PICTURE_PPI: f64 = 96.0;
/// The most pixels along a side of a bitmap of a copy (the renderer's own limit).
pub const MAX_PICTURE_SIDE: u32 = 16_384;
/// The most pixels of a bitmap of a copy: 64,000,000 bytes of RGBA, so that a Windows bitmap of it fits the 64 MiB a format of the clipboard may hold.
pub const MAX_PICTURE_PIXELS: u64 = 16_000_000;
/// The longest the pictures of one write of the clipboard take to make, all of them together: below the three seconds a window waits for a copy before it
/// says that a cut cannot go with it.
pub(crate) const PICTURE_TIME: Duration = Duration::from_secs(2);
/// The farthest from the page's lower-left corner that a picture of shapes reaches, in inches.
const MAX_REACH_INCHES: f64 = 40_000.0;

/// The most writes of one copy whose times are kept ([`until`]): while so many have not reached their deadlines, another is refused.
const MAX_BURSTS: usize = 8;

/// What a picture is given to be made in: the time it should be done by, and the most bytes it may be.
#[derive(Clone, Copy, Debug)]
pub struct PictureBudget {
    pub deadline: Instant,
    pub max_bytes: usize,
}

/// A bitmap in straight (not premultiplied) RGBA8, row by row from the top.
#[derive(Clone, Debug)]
pub struct Raster {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// What a picture is of.
#[derive(Debug)]
enum Scope {
    /// A whole page, with the backgrounds behind it.
    Page,
    /// The shapes copied, alone: the members carried out of their groups (their place among the view's shapes, and the map), the ends a cut or paste of them
    /// keeps glued, and the box that holds them, in drawing units.
    Shapes { lifts: Vec<(u32, LiftBy)>, glued: HashSet<(u32, bool)>, bounds: Rect },
}

/// What has been made of a copy's pictures, kept for the formats that share it.
#[derive(Default)]
struct Made {
    /// The view with the members carried out of their groups.
    view: Option<Arc<Document>>,
    area: Option<Area>,
    raster: Option<Arc<Raster>>,
    png: Option<Arc<[u8]>>,
    /// For each write whose pictures are being made, its deadline and when its pictures have to be done ([`until`]): the clones of a copy share this,
    /// and a format of one write does not give another its time again.
    bursts: Vec<(Instant, Instant)>,
    /// The faces the pictures are drawn in, found before the first of them is timed.
    fonts: Option<Arc<FontDb>>,
}

struct Shared {
    taken: Arc<Taken>,
    made: Mutex<Made>,
}

impl Shared {
    /// What has been made, with the faces found: the machine's, as the window and `file.export` draw in them, which the scan may still be finding.
    fn made(&self) -> MutexGuard<'_, Made> {
        // A panic while a picture was made leaves what was made before it, which stands.
        let mut made = self.made.lock().unwrap_or_else(PoisonError::into_inner);
        made.fonts.get_or_insert_with(crate::measure::renderer_fonts);
        made
    }

    fn renderer(made: &mut Made, paper: Option<Rgba>, until: Instant) -> (Renderer, Limits) {
        let fonts = Arc::clone(made.fonts.get_or_insert_with(crate::measure::renderer_fonts));
        renderer(fonts, paper, until)
    }

    /// The view with the members of groups carried out of them.
    fn view(&self, made: &mut Made) -> Result<Arc<Document>, PictureError> {
        if let Some(view) = &made.view {
            return Ok(Arc::clone(view));
        }
        let mut view = self.taken.view.clone();
        if let Scope::Shapes { lifts, glued, .. } = &self.taken.scope
            && !lifts.is_empty()
        {
            let page = self.taken.page;
            let items: Vec<Lift> = lifts
                .iter()
                .map(|(place, by)| {
                    let at = ShapeRef { owner: Owner::Page(page), path: vec![*place] };
                    Lift { id: view.shape(&at).map_or(0, |s| s.id), at, by: *by }
                })
                .collect();
            carry_out(&mut view, page, &items, &vec![true; items.len()], glued).map_err(|why: Problem| PictureError::Failed(why.message))?;
        }
        let view = Arc::new(view);
        made.view = Some(Arc::clone(&view));
        Ok(view)
    }

    /// The part of the paper the pictures cover.
    fn area(&self, made: &mut Made, until: Instant) -> Result<Area, PictureError> {
        if let Some(area) = made.area {
            return Ok(area);
        }
        let view = self.view(made)?;
        let page = self.taken.page;
        let area = match &self.taken.scope {
            Scope::Page => {
                let (width, height) = page_paper_size(&view, page).ok_or_else(|| PictureError::Failed("the page has no size".to_owned()))?;
                Area { left: 0.0, bottom: 0.0, right: width, top: height }
            }
            Scope::Shapes { bounds, .. } => {
                reach(bounds, units_per_inch(&view, page))?;
                let (mut renderer, _) = Self::renderer(made, None, until);
                let mut ink = extent::Extent::new();
                complete(&renderer.draw_onto(&view, page, &mut ink))?;
                let [x0, y0, x1, y1] = ink.whole_pixels().ok_or(PictureError::Nothing)?;
                let area = Area { left: x0 / PICTURE_PPI, bottom: -y1 / PICTURE_PPI, right: x1 / PICTURE_PPI, top: -y0 / PICTURE_PPI };
                if [area.left, area.bottom, area.right, area.top].iter().any(|c| c.abs() > MAX_REACH_INCHES) {
                    return Err(PictureError::TooLarge("the shapes draw far past the page".to_owned()));
                }
                area
            }
        };
        made.area = Some(area);
        Ok(area)
    }

    fn paper(&self) -> Option<Rgba> {
        matches!(self.taken.scope, Scope::Page).then_some(Rgba::WHITE)
    }

    /// The name of the page, for a picture of the whole of it.
    fn title(&self, view: &Document) -> Option<String> {
        view.page(self.taken.page).map(|p| p.name.to_string())
    }

    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the pixels are at least 1 and within MAX_PICTURE_SIDE (16,384) after within_bitmap"
    )]
    fn raster(&self, made: &mut Made, budget: &PictureBudget) -> Result<Arc<Raster>, PictureError> {
        if let Some(raster) = &made.raster {
            return Ok(Arc::clone(raster));
        }
        self.estimate()?;
        let until = until(made, budget)?;
        let area = self.area(made, until)?;
        let (width, height) = area.pixels();
        within_bitmap(width, height)?;
        let view = self.view(made)?;
        let layout = area.layout(PICTURE_PPI);
        let view_px = View { to_px: layout.to_px, width: width as u32, height: height as u32 };
        let (mut renderer, _) = Self::renderer(made, self.paper(), until);
        // The picture of a whole page is the PNG `file.export` writes of it: thin outlines at the drawing's own coordinates, not snapped to pixels.
        if matches!(self.taken.scope, Scope::Page) {
            renderer.set_snap_strokes(false);
        }
        let rendered = renderer.render(&view, self.taken.page, &view_px);
        complete(&rendered.skipped)?;
        let rgba = unpremultiply(&rendered.rgba_premul);
        let raster = Arc::new(Raster { width: rendered.width, height: rendered.height, rgba });
        made.raster = Some(Arc::clone(&raster));
        Ok(raster)
    }

    /// Whether a bitmap can be made at all, as the copy's own boxes say, before anything is drawn.
    fn estimate(&self) -> Result<(), PictureError> {
        match &self.taken.scope {
            Scope::Page => {
                let (width, height) =
                    page_paper_size(&self.taken.view, self.taken.page).ok_or_else(|| PictureError::Failed("the page has no size".to_owned()))?;
                within_bitmap((width * PICTURE_PPI).ceil(), (height * PICTURE_PPI).ceil())
            }
            Scope::Shapes { bounds, .. } => {
                let k = units_per_inch(&self.taken.view, self.taken.page);
                reach(bounds, k)?;
                within_bitmap(((bounds.x1 - bounds.x0) / k * PICTURE_PPI).floor(), ((bounds.y1 - bounds.y0) / k * PICTURE_PPI).floor())
            }
        }
    }
}

/// A bitmap of `width` by `height` pixels is within the bounds of one, or why not.
#[expect(clippy::cast_precision_loss, reason = "MAX_PICTURE_PIXELS (16,000,000) is far below 2^53, exact in f64")]
fn within_bitmap(width: f64, height: f64) -> Result<(), PictureError> {
    let side = f64::from(MAX_PICTURE_SIDE);
    if !(width.is_finite() && height.is_finite()) || width > side || height > side || width * height > MAX_PICTURE_PIXELS as f64 {
        return Err(PictureError::TooLarge(format!(
            "a bitmap of {width:.0} by {height:.0} pixels is past {MAX_PICTURE_SIDE} on a side or {MAX_PICTURE_PIXELS} pixels"
        )));
    }
    Ok(())
}

/// Why a drawing that left something out is no picture: a part of one is never given.
fn complete(skipped: &[Skipped]) -> Result<(), PictureError> {
    for skip in skipped {
        let what = format!("{} ({})", skip.count, skip.first);
        match skip.kind {
            SkipKind::FrameBudget | SkipKind::TextBudget | SkipKind::Cancelled => {
                return Err(PictureError::TooSlow(format!("not all of it was drawn in time: {what}")));
            }
            SkipKind::ShapeLimit
            | SkipKind::RowLimit
            | SkipKind::WorkLimit
            | SkipKind::TextCharBudget
            | SkipKind::OutOfRange
            | SkipKind::ViewRefused => {
                return Err(PictureError::TooLarge(format!("the drawing is past what is drawn: {what}")));
            }
            SkipKind::Recovered | SkipKind::ShapeFailed | SkipKind::NoSuchPage => {
                return Err(PictureError::Failed(format!("drawing it failed: {what}")));
            }
            _ => {}
        }
    }
    Ok(())
}

/// When the pictures being made for `budget` have to be done: [`PICTURE_TIME`] after the first of its deadline, or the deadline.
fn until(made: &mut Made, budget: &PictureBudget) -> Result<Instant, PictureError> {
    until_at(made, budget, Instant::now())
}

/// [`until`] at the time `now`.
fn until_at(made: &mut Made, budget: &PictureBudget, now: Instant) -> Result<Instant, PictureError> {
    let late = || PictureError::TooSlow("no time was left to draw it".to_owned());
    let held = made.bursts.iter().find(|(deadline, _)| *deadline == budget.deadline).map(|(_, until)| *until);
    let until = match held {
        Some(until) => until,
        None => {
            // A write whose deadline has passed is refused here, before it can take a place.
            if budget.deadline <= now {
                return Err(late());
            }
            // A kept write past its deadline is refused with or without what is kept of it: its place is free. No other place is given up, since a write
            // that was forgotten would be given its time again.
            made.bursts.retain(|(deadline, _)| *deadline > now);
            if made.bursts.len() >= MAX_BURSTS {
                return Err(PictureError::Failed(format!("{MAX_BURSTS} other writes of the copy have not reached their deadlines")));
            }
            let until = now.checked_add(PICTURE_TIME).map_or(budget.deadline, |end| end.min(budget.deadline));
            made.bursts.push((budget.deadline, until));
            until
        }
    };
    if now >= until { Err(late()) } else { Ok(until) }
}

/// A renderer that draws in `fonts` on `paper` and stops at `until`.
fn renderer(fonts: Arc<FontDb>, paper: Option<Rgba>, until: Instant) -> (Renderer, Limits) {
    let mut renderer = Renderer::with_shared_fonts(fonts);
    let left = until.saturating_duration_since(Instant::now());
    let limits = Limits { frame_time: Some(left), text_time: Some(left), label_time: Some(left), ..export_limits() };
    renderer.set_limits(limits);
    renderer.set_paper(paper);
    renderer.set_parallel(Parallel::with_threads(default_threads()));
    (renderer, limits)
}

/// The box `bounds`, in drawing units of which `k` make an inch, is within what a picture reaches.
fn reach(bounds: &Rect, k: f64) -> Result<(), PictureError> {
    let far = [bounds.x0, bounds.y0, bounds.x1, bounds.y1].iter().any(|c| !(c / k).is_finite() || (c / k).abs() > MAX_REACH_INCHES);
    if far { Err(PictureError::TooLarge(format!("the shapes lie more than {MAX_REACH_INCHES:.0} inches from the page's corner"))) } else { Ok(()) }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/copy/clipboard/picture/tests.rs"]
mod tests;
