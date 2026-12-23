//! The page's routing settings: what the Layout and Routing tab of Page Setup reads and writes (
//! `docs/commands/connectors.md` "The page's routing settings").
//!
//! [`page_routing`] reads each cell through inheritance and says whether the page holds it. [`set_page_routing`] writes only the cells that read
//! differently, each once in one write, lengths in drawing units. Another routing style asks a route of the connectors that follow the page, reroute
//! freely and are not on a locked layer; no other setting routes anything. The docs page has the controls, cells and words.

mod appearance;
mod overlap;
mod routing_change;

pub use appearance::Appearance;
pub use overlap::Overlap;
pub use routing_change::{Pair, RoutingChange};

use diacraft_doc::{CellAddr, CellEdit, Document, SheetRef, Source, Value};
use std::collections::HashSet;

use crate::draw::jump_settings::{LineJumpSettings, line_jump_settings};
use crate::draw::layers::Locks;
use crate::draw::read::{Reader, units_per_inch};
use crate::draw::reroute::{Reroute, is_wire};
use crate::draw::route_scene::clamp_spacing;
use crate::draw::scan;
use crate::draw::settle::settle_forced;
use crate::draw::style::{RouteStyle, route_style_of};
use crate::draw::{MAX_COORD, Problem, require_page, write_cells};
use crate::stencil::number_text;

/// The root's US values of the spacing cells, in drawing units, for a page that reads none (1/8, 1/4 and 3/8 inch).
const DEFAULT_LINE_TO_LINE: f64 = 0.125;
const DEFAULT_LINE_TO_NODE: f64 = 0.125;
const DEFAULT_BETWEEN_SHAPES: f64 = 0.375;
const DEFAULT_SHAPE_SIZE: f64 = 0.25;

/// Numbers closer than this are the same.
const SAME: f64 = 1.0e-9;

/// Which connectors running over each other are pushed apart: `LineAdjustFrom`, the tab's Separate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Separate {
    /// 0: those with no shape in common.
    Unrelated,
    /// 1: all.
    All,
    /// 2: none.
    NoLines,
    /// 3: what the routing style says.
    ByStyle,
}

/// Which of a page's settings the page holds itself (a cell of its own sheet) and which it reads from the root or finds nowhere (the default).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pub style: bool,
    pub separate: bool,
    pub overlap: bool,
    pub appearance: bool,
    pub line_jumps: bool,
    pub plow: bool,
    pub split: bool,
    pub between_shapes: bool,
    pub shape_size: bool,
    pub connector_to_connector: bool,
    pub connector_to_shape: bool,
}

/// What a page says of its routing: the Layout and Routing tab's values. Lengths are the page's own units (**drawing units**), a pair being along x and along y.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageRouting {
    pub style: RouteStyle,
    pub separate: Separate,
    pub overlap: Overlap,
    pub appearance: Appearance,
    pub line_jumps: LineJumpSettings,
    /// `PlowCode`: shapes move aside for one that lands or moves close by (not acted on yet).
    pub plow: bool,
    /// `PageShapeSplit`: a connector may be split by a shape dropped or moved onto it (`connector_split.rs`).
    pub split: bool,
    /// `AvenueSizeX` and `AvenueSizeY`: the tab's Space between shapes.
    pub between_shapes: (f64, f64),
    /// `BlockSizeX` and `BlockSizeY`: Average shape size.
    pub shape_size: (f64, f64),
    /// `LineToLineX` and `LineToLineY`: Connector to connector.
    pub connector_to_connector: (f64, f64),
    /// `LineToNodeX` and `LineToNodeY`: Connector to shape.
    pub connector_to_shape: (f64, f64),
    pub held: Held,
}

/// What [`set_page_routing_routed`] did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoutingDone {
    /// Whether a cell was written.
    pub changed: bool,
    /// How many connectors were asked to route again: they are routed within the edit's limit, and the answer of the command says the ones left.
    pub routed: usize,
}

impl Separate {
    const fn code(self) -> u8 {
        match self {
            Separate::Unrelated => 0,
            Separate::All => 1,
            Separate::NoLines => 2,
            Separate::ByStyle => 3,
        }
    }

    pub(crate) const fn word(self) -> &'static str {
        match self {
            Separate::Unrelated => "unrelated",
            Separate::All => "all",
            Separate::NoLines => "none",
            Separate::ByStyle => "by_style",
        }
    }

    /// What a cell says: a number outside 0 to 3 reads as the root's 0.
    fn of(code: f64) -> Separate {
        match whole(code) {
            Some(1) => Separate::All,
            Some(2) => Separate::NoLines,
            Some(3) => Separate::ByStyle,
            _ => Separate::Unrelated,
        }
    }
}

/// The whole number a cell says, from 0 to 255: `None` for one that is no number, is between two or is outside.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the number is rounded and checked whole from 0 to 255")]
fn whole(code: f64) -> Option<u8> {
    let nearest = code.round();
    (code.is_finite() && (code - nearest).abs() < 0.5 && (0.0..=255.0).contains(&nearest)).then_some(nearest as u8)
}

/// Whether the page's own sheet holds the cell (and not the root style or the default).
fn holds(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> bool {
    reader
        .resolver()
        .resolve(sheet, &CellAddr::direct(name))
        .is_some_and(|found| matches!(found.formula.source, Source::Local) || matches!(found.value.source, Source::Local))
}

/// A length of the page's routing cells, in drawing units: the cell's where there is one (a number above 0, or 0 where `zero` allows it), else the root's `default`.
fn length_of_cell(reader: &Reader<'_>, sheet: &SheetRef, name: &str, default: f64, zero: bool) -> f64 {
    let v = reader.number(sheet, name);
    let usable = v.is_finite() && (v > 0.0 || (zero && v == 0.0 && reader.is_set(sheet, &CellAddr::direct(name))));
    if usable { v } else { default }
}

/// `AvenueSizeX` and `AvenueSizeY` of page `page`, the space between shapes, as a route reads them: as [`page_routing`] reads them, and one over one inch of
/// paper is one inch of paper. Two cells and the page's scale, for the one connector that asks: not the whole of the page's routing.
pub(crate) fn avenue_for_routes(reader: &Reader<'_>, page: u32) -> (f64, f64) {
    let sheet = SheetRef::Page(page);
    let per_inch = units_per_inch(reader.doc(), page);
    let one = |name: &str| clamp_spacing(length_of_cell(reader, &sheet, name, DEFAULT_BETWEEN_SHAPES, false), per_inch);
    (one("AvenueSizeX"), one("AvenueSizeY"))
}

/// What page `page` says of its routing. A page that is not there says the defaults.
pub fn page_routing(doc: &Document, page: u32) -> PageRouting {
    let reader = Reader::new(doc);
    let sheet = SheetRef::Page(page);
    let value = |name: &str| reader.number(&sheet, name);
    let any = |names: &[&str]| names.iter().any(|name| holds(&reader, &sheet, name));
    let length = |name: &str, default: f64, zero: bool| length_of_cell(&reader, &sheet, name, default, zero);
    let pair = |(x, y): (&str, &str), default: f64, zero: bool| (length(x, default, zero), length(y, default, zero));
    PageRouting {
        style: route_style_of(value("RouteStyle")),
        separate: Separate::of(value("LineAdjustFrom")),
        overlap: Overlap::of(value("LineAdjustTo")),
        appearance: Appearance::of(value("LineRouteExt")),
        line_jumps: line_jump_settings(doc, page),
        plow: value("PlowCode") != 0.0,
        split: value("PageShapeSplit") != 0.0,
        between_shapes: pair(("AvenueSizeX", "AvenueSizeY"), DEFAULT_BETWEEN_SHAPES, false),
        shape_size: pair(("BlockSizeX", "BlockSizeY"), DEFAULT_SHAPE_SIZE, false),
        connector_to_connector: pair(("LineToLineX", "LineToLineY"), DEFAULT_LINE_TO_LINE, true),
        connector_to_shape: pair(("LineToNodeX", "LineToNodeY"), DEFAULT_LINE_TO_NODE, true),
        held: Held {
            style: any(&["RouteStyle"]),
            separate: any(&["LineAdjustFrom"]),
            overlap: any(&["LineAdjustTo"]),
            appearance: any(&["LineRouteExt"]),
            line_jumps: any(&["LineJumpCode", "LineJumpStyle", "LineJumpFactorX", "LineJumpFactorY", "PageLineJumpDirX", "PageLineJumpDirY"]),
            plow: any(&["PlowCode"]),
            split: any(&["PageShapeSplit"]),
            between_shapes: any(&["AvenueSizeX", "AvenueSizeY"]),
            shape_size: any(&["BlockSizeX", "BlockSizeY"]),
            connector_to_connector: any(&["LineToLineX", "LineToLineY"]),
            connector_to_shape: any(&["LineToNodeX", "LineToNodeY"]),
        },
    }
}

/// A page cell's edit for a number.
fn number_edit(n: f64) -> CellEdit {
    CellEdit::Value(Value::from_text(&number_text(n)))
}

/// A length to write: a number above 0 and within the farthest a coordinate may be.
fn length_ok(name: &str, v: f64) -> Result<f64, Problem> {
    if v.is_finite() && v > 0.0 && v <= MAX_COORD {
        Ok(v)
    } else {
        Err(Problem::bad(format!("`{name}` must be a number more than 0 and within {MAX_COORD} drawing units")))
    }
}

/// [`set_page_routing_routed`], → whether a cell was written.
pub fn set_page_routing(doc: &mut Document, page: u32, change: &RoutingChange) -> Result<bool, Problem> {
    set_page_routing_routed(doc, page, change).map(|done| done.changed)
}

/// Writes the settings `change` sets as the page's own cells, **in one write**, and, when the page's routing style is another, asks the connectors that follow
/// the page to route again. A length that is not above 0 and within [`MAX_COORD`] is refused in words, and nothing is written.
pub fn set_page_routing_routed(doc: &mut Document, page: u32, change: &RoutingChange) -> Result<RoutingDone, Problem> {
    require_page(doc, page)?;
    let before = doc.clone();
    let sheet = SheetRef::Page(page);
    let mut writes: Vec<(SheetRef, CellAddr, CellEdit)> = Vec::new();
    let restyled = {
        let reader = Reader::new(doc);
        let old = route_style_of(reader.number(&sheet, "RouteStyle"));
        let mut put = |name: &'static str, wanted: f64| {
            if (reader.number(&sheet, name) - wanted).abs() > SAME {
                writes.push((sheet.clone(), CellAddr::direct(name), number_edit(wanted)));
            }
        };
        if let Some(style) = change.style {
            put("RouteStyle", f64::from(style.code()));
        }
        if let Some(separate) = change.separate {
            put("LineAdjustFrom", f64::from(separate.code()));
        }
        if let Some(overlap) = change.overlap {
            put("LineAdjustTo", f64::from(overlap.code()));
        }
        if let Some(appearance) = change.appearance {
            put("LineRouteExt", f64::from(appearance.code()));
        }
        if let Some(on) = change.plow {
            put("PlowCode", f64::from(u8::from(on)));
        }
        if let Some(on) = change.split {
            put("PageShapeSplit", f64::from(u8::from(on)));
        }
        let pairs = [
            (("AvenueSizeX", "AvenueSizeY"), change.between_shapes),
            (("BlockSizeX", "BlockSizeY"), change.shape_size),
            (("LineToLineX", "LineToLineY"), change.connector_to_connector),
            (("LineToNodeX", "LineToNodeY"), change.connector_to_shape),
        ];
        for ((x, y), pair) in pairs {
            for (name, v) in [(x, pair.x), (y, pair.y)] {
                if let Some(v) = v {
                    put(name, length_ok(name, v)?);
                }
            }
        }
        change.style.is_some_and(|style| style != old)
    };
    if writes.is_empty() {
        return Ok(RoutingDone { changed: false, routed: 0 });
    }
    write_cells(doc, writes)?;
    let mut routed = 0;
    if restyled {
        let ids = followers(doc, page)?;
        if !ids.is_empty() {
            // The connectors are the command's subject, so they are routed whatever else holds (a hand edit and a fixed code are not among them: they were left out above).
            settle_forced(doc, &before, page, &[], &ids, &ids)?;
            routed = ids.len();
        }
    }
    Ok(RoutingDone { changed: true, routed })
}

/// The connectors of the page a new page style asks to route again, by `ID`: one a command could route (made by DiaCraft, or glued at an end), whose own
/// `ShapeRouteStyle` is 0, set to reroute freely and not on a locked layer. One walk of the page.
fn followers(doc: &Document, page: u32) -> Result<Vec<u32>, Problem> {
    let Some(p) = doc.page(page) else { return Ok(Vec::new()) };
    let glued: HashSet<u32> =
        p.connects.iter().filter(|c| matches!(c.from_cell.as_deref(), Some("BeginX" | "BeginY" | "EndX" | "EndY"))).map(|c| c.from_sheet).collect();
    let found = scan::scan_every(doc, page)?;
    let reader = Reader::new(doc);
    let mut locks = Locks::default();
    let mut ids: Vec<u32> = Vec::new();
    for (id, at) in &found {
        let Some(shape) = doc.shape(at) else { continue };
        // A connector is glued at an end or made by DiaCraft (a `User` row): the cheap test before any cell is looked up.
        if !glued.contains(id) && !shape.sheet.sections.iter().any(|s| s.name.as_str() == "User") {
            continue;
        }
        let sheet = SheetRef::Shape(at.clone());
        if !reader.is_one_d(&sheet) || !(glued.contains(id) || reader.is_routed(&sheet)) || !is_wire(&reader, page, at) {
            continue;
        }
        if reader.number(&sheet, "ShapeRouteStyle") != 0.0 || Reroute::from_code(reader.number(&sheet, "ConFixedCode")) != Reroute::Freely {
            continue;
        }
        if locks.of(reader.worked(), page, shape, || sheet.clone())?.is_some() {
            continue;
        }
        ids.push(*id);
    }
    ids.sort_unstable();
    Ok(ids)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/route/routing/tests.rs"]
mod tests;
