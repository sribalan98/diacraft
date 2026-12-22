//! A connector that ends are placed on: what is measured of it, and the rows it was given.

use std::sync::Arc;

use diacraft_doc::{Cell, Row, Section, round9};

use super::Axes;
use crate::error::DrawioError;
use crate::model::connectors::ends::{End, Glue, Which};
use crate::model::connectors::labels::Way;
use crate::model::connectors::perimeter::Xf;
use crate::model::connectors::points::{self, Base, Grid};
use crate::model::passes::kit::Forms;
use crate::read::geom::{Pt, Rect, clamp_px};
use crate::report::{Reading, Unit};
use crate::style::{Key, Style};

/// The `X` and `Y` of a row at the middle of its own connector's path: an end that floats on it. A writer of draw.io files knows a floating end by exactly these.
pub const MIDDLE_X: &str = "PNTX(POINTALONGPATH(Geometry1.Path,0.5))";
/// The `Y` of the row of [`MIDDLE_X`].
pub const MIDDLE_Y: &str = "PNTY(POINTALONGPATH(Geometry1.Path,0.5))";

/// The most rows a connector is given for the ends on it.
pub(in crate::model) const MOST_ROWS: usize = 4_096;

/// What one added row holds, in the connector's own frame, in inches.
#[derive(Clone, Copy, Debug)]
enum Place {
    /// A share `a` of the way along the line from the begin to the end, and `d` to its left: an end fixed at a place.
    Along { a: f64, d: f64 },
    /// The middle of the connector's path: an end that floats.
    Middle,
}

/// A row added to a connector: what it is, and where it is in the connector's frame.
#[derive(Clone, Copy, Debug)]
struct Added {
    place: Place,
    local: (f64, f64),
}

/// A connector that ends are placed on: what is measured of it, and the rows it was given.
pub(in crate::model) struct Target {
    id: u32,
    /// The box of its points on the page, px.
    bounds: Rect,
    /// Half way along the path through its points.
    middle: Pt,
    /// Its own frame, and how a place of the page is brought into it.
    axes: Axes,
    grid: Grid,
    rows: Vec<Added>,
    /// The row of a floating end, once one is added: the middle of the path, which no fixed end takes.
    middle_row: Option<u32>,
}

impl Target {
    /// The connector `id` whose points on the page are `points` (its begin, its waypoints and its end), with the frame `axes`.
    pub(in crate::model) fn new(reading: &mut Reading<'_>, id: u32, points: &[Pt], axes: Axes) -> Result<Target, DrawioError> {
        reading.charge(Unit::ModelItems, 3u64.saturating_mul(u64::try_from(points.len()).unwrap_or(u64::MAX)))?;
        let first = points.first().copied().unwrap_or_default();
        let (mut low, mut high) = (first, first);
        for p in points {
            low = Pt { x: low.x.min(p.x), y: low.y.min(p.y) };
            high = Pt { x: high.x.max(p.x), y: high.y.max(p.y) };
        }
        let bounds = Rect { x: low.x, y: low.y, width: high.x - low.x, height: high.y - low.y };
        let middle = Way::new(points).place(0.0, 0.0, Pt::default(), false);
        let xf = Xf { centre: bounds.centre(), w: 0.0, h: 0.0, rotation: 0.0, flip: (false, false) };
        Ok(Target { id, bounds, middle, axes, grid: Grid::new(&Base::None, &xf), rows: Vec::new(), middle_row: None })
    }

    /// The end `which` of a connector of `style` on this one: fixed at its `exitX` and `exitY` (or `entryX` and `entryY`) shares of the box of the points, else floating at the middle.
    /// Glued by point glue to a row of this connector, an old one of its own kind within half a px of the place or a new one. `None` for a connector that has all the rows it takes.
    pub(in crate::model) fn place(&mut self, reading: &mut Reading<'_>, style: &Style, which: Which) -> Result<Option<End>, DrawioError> {
        reading.charge(Unit::ModelItems, 8)?;
        let (keys, offsets) = match which {
            Which::Source => ((Key::ExitX, Key::ExitY), (Key::ExitDx, Key::ExitDy)),
            Which::Target => ((Key::EntryX, Key::EntryY), (Key::EntryDx, Key::EntryDy)),
        };
        let (at, place) = match (style.num(keys.0), style.num(keys.1)) {
            (Some(x), Some(y)) => {
                let (dx, dy) = (style.num(offsets.0).unwrap_or(0.0), style.num(offsets.1).unwrap_or(0.0));
                let at = Pt { x: clamp_px(self.bounds.x + x * self.bounds.width + dx), y: clamp_px(self.bounds.y + y * self.bounds.height + dy) };
                let local = self.axes.local(at);
                let width = self.axes.line.width();
                let a = if width > 0.0 { local.0 / width } else { 0.0 };
                (at, Place::Along { a: round9(a), d: round9(local.1) })
            }
            _ => (self.middle, Place::Middle),
        };
        let end = |at, ix| Some(End { at, glue: Glue::Point(self.id, ix), axis: None, placed: true });
        match place {
            Place::Middle => {
                if let Some(ix) = self.middle_row {
                    return Ok(end(self.middle, ix));
                }
            }
            Place::Along { .. } => {
                if let Some((ix, row_at)) = self.grid.find(at, reading)? {
                    return Ok(end(row_at, ix));
                }
            }
        }
        if self.rows.len() >= MOST_ROWS {
            return Ok(None);
        }
        let ix = u32::try_from(self.rows.len()).unwrap_or(u32::MAX);
        match place {
            Place::Middle => self.middle_row = Some(ix),
            Place::Along { .. } => {
                // The grid numbers its rows from its own count, so count the rows kept out of it first.
                self.grid.base = self.rows.len().saturating_sub(self.grid.added.len());
                self.grid.add(Pt::default(), at);
            }
        }
        let local = self.axes.local(at);
        self.rows.push(Added { place, local });
        Ok(end(at, ix))
    }

    /// The rows as the connector's `Connection` section: `None` when no end was placed.
    pub(super) fn section(&self, forms: &mut Forms<'_>) -> Result<Option<Section>, DrawioError> {
        if self.rows.is_empty() {
            return Ok(None);
        }
        let width = self.axes.line.width();
        let mut section = Section::new("Connection", None);
        let mut rows: Vec<Arc<Row>> = Vec::with_capacity(self.rows.len());
        for (ix, row) in self.rows.iter().enumerate() {
            let (x, y) = match row.place {
                Place::Along { a, d } => {
                    let x = if width > 0.0 { points::shifted(forms, "Width", a, width, 0.0)? } else { Cell::inches(round9(row.local.0)) };
                    (x, points::shifted(forms, "Height", 0.5, 0.0, d)?)
                }
                Place::Middle => (forms.length(MIDDLE_X, row.local.0)?, forms.length(MIDDLE_Y, row.local.1)?),
            };
            let ix = u32::try_from(ix).unwrap_or(u32::MAX);
            rows.push(Row::indexed(
                ix,
                None,
                vec![("X", x), ("Y", y), ("DirX", Cell::number(0.0)), ("DirY", Cell::number(0.0)), ("Type", Cell::number(0.0))],
            ));
        }
        section.rows = rows.into();
        Ok(Some(section))
    }
}
