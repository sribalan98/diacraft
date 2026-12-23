//! The shape of a node: a box with its four connection points, where it is and what it is called.

use std::sync::Arc;

use diacraft_doc::{Links, Row, Section, Shape, Sheet};

use super::cells::put;
use super::loop_sides;
use crate::draw::{Beside, EndGlue, ImportedEnd};
use crate::stencil::{length, length_formula, plain, row, share};

/// The four connection points every node has, as shares of its box with the way out of it: the middles of the top, the left, the bottom and the right side. Their rows are 0 to 3.
pub(crate) const SIDES: [(P, P); 4] = [((0.5, 1.0), (0.0, 1.0)), ((0.0, 0.5), (-1.0, 0.0)), ((0.5, 0.0), (0.0, -1.0)), ((1.0, 0.5), (1.0, 0.0))];

/// Where a node is and how large, in inches on the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Place {
    pub(crate) centre: P,
    pub(crate) size: P,
}

type P = (f64, f64);

/// What an end is glued to: the shape, and the connection point of it.
pub(crate) type Spot = (u32, Option<u32>);

/// The connectors between the same two ends, by those ends.
pub(crate) type Bundles = std::collections::BTreeMap<[Spot; 2], Vec<Beside>>;

impl Place {
    /// The point of the page at `share` of the box.
    pub(crate) fn at(&self, share: P) -> P {
        (self.centre.0 + (share.0 - 0.5) * self.size.0, self.centre.1 + (share.1 - 0.5) * self.size.1)
    }

    /// The middle of the side that looks toward `other`.
    pub(crate) fn side_toward(&self, other: P) -> P {
        let (dx, dy) = (other.0 - self.centre.0, other.1 - self.centre.1);
        let half = |d: f64| if d < 0.0 { 0.0 } else { 1.0 };
        self.at(if dx.abs() >= dy.abs() { (half(dx), 0.5) } else { (0.5, half(dy)) })
    }
}

/// Where the two ends of an edge between `begin` and `end` are before it is routed: on the sides that look at each other, or on two sides of the one node a loop is at (`is_loop`).
pub(crate) fn facing(begin: &Place, end: &Place, is_loop: bool) -> (P, P) {
    if is_loop {
        let from = loop_sides::begin(begin, None).at;
        (from, loop_sides::end(begin, Some(from)).at)
    } else {
        (begin.side_toward(end.centre), end.side_toward(begin.centre))
    }
}

/// The centres of boxes of `sizes` in a grid that is read as a page is, with the space `gaps` between them: where a graph stands before it is laid out.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "a graph holds at most MAX_NODES nodes, exact in f64, and its grid's column count is clamped to at least one and fits usize"
)]
pub(crate) fn grid(sizes: &[P], gaps: P) -> Vec<P> {
    let largest = sizes.iter().fold((0.0_f64, 0.0_f64), |most, size| (most.0.max(size.0), most.1.max(size.1)));
    let pitch = (largest.0 + gaps.0, largest.1 + gaps.1);
    let columns = (sizes.len() as f64).sqrt().ceil().max(1.0) as usize;
    let rows = sizes.len().div_ceil(columns);
    let centre = |at: usize| {
        let (column, down) = (at % columns, at / columns);
        ((column as f64 + 0.5) * pitch.0, (rows.saturating_sub(down) as f64 - 0.5) * pitch.1)
    };
    (0..sizes.len()).map(centre).collect()
}

/// The sheet of a node of `size`: its box, with nothing of its look. Connectors are glued to it and routes go round it.
pub(crate) fn sheet(size: P) -> Sheet {
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    set_size(&mut sheet, size);
    put(&mut sheet, "ObjType", plain(1.0));
    sheet
}

/// Gives `sheet` a box of `size` with its pin in the middle.
pub(crate) fn set_size(sheet: &mut Sheet, (width, height): P) {
    put(sheet, "Width", length(width));
    put(sheet, "Height", length(height));
    put(sheet, "LocPinX", length_formula("Width*0.5", width * 0.5));
    put(sheet, "LocPinY", length_formula("Height*0.5", height * 0.5));
}

/// Puts the middle of `shape`, which [`sheet`] made, at `centre`.
pub(crate) fn pin(shape: &mut Shape, centre: P) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    put(sheet, "PinX", length(centre.0));
    put(sheet, "PinY", length(centre.1));
}

/// A row of the `Connection` section: a point at shares `at` of a box of `size`, with the way `out` of it.
pub(crate) fn point_row(ix: u32, at: P, out: P, size: P) -> Arc<Row> {
    let cells = vec![
        ("X", share("Width", at.0, size.0)),
        ("Y", share("Height", at.1, size.1)),
        ("DirX", plain(out.0)),
        ("DirY", plain(out.1)),
        ("Type", plain(0.0)),
    ];
    row(ix, None, cells)
}

/// The `Connection` section of a node of `size`.
pub(crate) fn sides(size: P) -> Section {
    let mut points = Section::new("Connection", None);
    for (ix, (at, out)) in (0_u32..).zip(SIDES) {
        points.rows.push(point_row(ix, at, out, size));
    }
    points
}

/// The name a node's shape takes: the node's, when the drawing can hold it as it is and gives it to no shape by itself.
pub(crate) fn shape_name(name: &str) -> Option<Arc<str>> {
    const MOST: usize = diacraft_doc::MAX_NAME_CHARS;
    let numbered = ["Sheet.", "Connector."].iter().filter_map(|start| name.strip_prefix(start)).any(|rest| rest.bytes().all(|b| b.is_ascii_digit()));
    // What is escaped when it is shown holds a character that could deceive in a list of names.
    let plain = diacraft_doc::check_text(name).is_ok() && crate::shown(name, MOST) == name;
    (plain && !numbered).then(|| Arc::from(name))
}

fn spot(end: ImportedEnd) -> Spot {
    match end.glue {
        EndGlue::Whole { shape } => (shape, None),
        EndGlue::Point { shape, index } => (shape, Some(index)),
    }
}

/// The two ends of a connector in an order of their own, so that connectors between the same two, whichever way they go, are told by them.
pub(crate) fn between(ends: [ImportedEnd; 2]) -> [Spot; 2] {
    let mut spots = ends.map(spot);
    spots.sort_unstable();
    spots
}
