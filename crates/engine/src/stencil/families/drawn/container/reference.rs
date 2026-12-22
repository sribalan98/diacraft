//! What the fourteen gallery styles take from the reference gallery (for a metric drawing and
//! for a US one, as the units of the page have it): each style is nearest to one reference style (S-R6, M19), and an empty container of it takes the reference's size
//! on drop (M5), its twelve connection points (M7), its margin round the members (M12), its text size and margins (M6), its width and height lock (M9: a metric drawing only) and the layer
//! `Container` (M14). The style's own frame, heading place and name are DiaCraft's and do not change.
//!
//! Our rule, where the spec leaves a choice. The reference's container is a group of a frame and a heading member; DiaCraft's stays one shape whose heading is its
//! own text, so the heading's strip is DiaCraft's and the heading is held to the left or centred as the style's name says. A change of style leaves the size, the
//! points, the margin and the text's size as they were.

use std::sync::Arc;

use diacraft_doc::{Cell, Section, Shape, Value};

use crate::stencil::{Units, length, length_formula, number_text, plain, put, row};

/// The layer a drop of a gallery style puts its container on (M14).
pub(crate) const LAYER: &str = "Container";

/// The size an empty container of a gallery style is made at in a metric drawing, in inches: 75 by 50 mm, to the nine places a drawing's cells hold, with an even last place so that a half of
/// it is held exactly too.
const METRIC_SIZE: (f64, f64) = (2.952_755_906, 1.968_503_938);

const TOP_FIRST: [(f64, f64); 12] = [
    (0.25, 1.0),
    (0.5, 1.0),
    (0.75, 1.0),
    (1.0, 0.75),
    (1.0, 0.5),
    (1.0, 0.25),
    (0.75, 0.0),
    (0.5, 0.0),
    (0.25, 0.0),
    (0.0, 0.25),
    (0.0, 0.5),
    (0.0, 0.75),
];

const LEFT_FIRST: [(f64, f64); 12] = [
    (0.0, 0.25),
    (0.0, 0.5),
    (0.0, 0.75),
    (1.0, 0.25),
    (1.0, 0.5),
    (1.0, 0.75),
    (0.25, 0.0),
    (0.5, 0.0),
    (0.75, 0.0),
    (0.25, 1.0),
    (0.5, 1.0),
    (0.75, 1.0),
];

/// The fourteen styles, by their nearest reference style.
const REFERENCES: [Reference; 14] = [
    style("frame", "Plain", (3.0, 0.125), 12.0, true),
    style("frame-centre", "Notch", (6.0, 0.25), 10.0, false),
    style("strip", "Classic", (3.0, 0.125), 12.0, true),
    style("strip-centre", "Full sail", (6.0, 0.25), 10.0, false),
    style("tint", "Waves", (6.0, 0.25), 10.0, false),
    style("tint-strip", "Alternating", (3.0, 0.125), 12.0, true),
    style("tint-strip-centre", "Snapshot", (6.0, 0.25), 10.0, false),
    style("dashed", "Wire", (4.0, 0.15), 10.0, false),
    style("dashed-strip", "Translucent", (3.0, 0.125), 12.0, true),
    style("brackets", "Corners", (3.0, 0.125), 10.0, false),
    style("brackets-centre", "Picture Frame", (9.0, 0.375), 10.0, false),
    style("heavy", "Belt", (3.0, 0.125), 12.0, true),
    style("heavy-tint", "Banner", (3.0, 0.125), 12.0, true),
    style("underline", "Intersection", (3.0, 0.125), 12.0, true),
];

/// The order of the twelve points: the spec's `1 (0.25, 1)` first, round clockwise, or its `1 (0, 0.25)` first, side by side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Order {
    TopFirst,
    LeftFirst,
}

/// What a gallery style takes from its reference style.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Reference {
    /// DiaCraft's style id.
    pub style: &'static str,
    /// The reference's universal name, the key a drawing's container of that style is recognised by; never shown.
    name: &'static str,
    /// The margin round the members, in millimetres of paper in a metric drawing and in inches in a US one.
    margin_mm: f64,
    margin_us: f64,
    /// The text's size in points.
    text_pt: f64,
    /// The text's left and right margins, and its top and bottom margins, in points.
    sides_pt: f64,
    ends_pt: f64,
    order: Order,
}

impl Reference {
    /// The margin round the members in a drawing of `units`, in inches of paper.
    pub(crate) fn margin_inches(&self, units: Units) -> f64 {
        match units {
            Units::Metric => self.margin_mm / 25.4,
            Units::Us => self.margin_us,
        }
    }

    /// Puts what the reference says of a new container on `shape`, which is `width` by `height` drawing units, in a drawing of `units`: its twelve points, its lock and its text's size and
    /// margins.
    pub(crate) fn dress(&self, shape: &mut Shape, (width, height): (f64, f64), units: Units) {
        let sheet = Arc::make_mut(&mut shape.sheet);
        if units == Units::Metric {
            put(&mut sheet.cells, "LockCalcWH", plain(1.0));
        }
        let points = |pt: f64| Cell::constant(Value::from_text(&number_text(pt / 72.0))).with_unit("PT");
        for (name, pt) in [("LeftMargin", self.sides_pt), ("RightMargin", self.sides_pt), ("TopMargin", self.ends_pt), ("BottomMargin", self.ends_pt)]
        {
            put(&mut sheet.cells, name, points(pt));
        }
        let places = match self.order {
            Order::TopFirst => TOP_FIRST,
            Order::LeftFirst => LEFT_FIRST,
        };
        let mut connection = Section::new("Connection", None);
        for (ix, (x, y)) in places.iter().enumerate() {
            let axis = |of: &str, f: f64, size: f64| {
                if f == 0.0 {
                    length(0.0)
                } else if f == 1.0 {
                    length_formula(of, size)
                } else {
                    length_formula(&format!("{of}*{}", number_text(f)), f * size)
                }
            };
            connection.rows.push(row(
                u32::try_from(ix).unwrap_or(u32::MAX),
                None,
                vec![
                    ("X", axis("Width", *x, width)),
                    ("Y", axis("Height", *y, height)),
                    ("DirX", plain(0.0)),
                    ("DirY", plain(0.0)),
                    ("Type", plain(0.0)),
                ],
            ));
        }
        sheet.sections.retain(|s| s.name.as_str() != "Connection");
        sheet.sections.push(Arc::new(connection));
        if let Some(slot) = sheet.sections.iter_mut().find(|s| s.name.as_str() == "Character") {
            let section = Arc::make_mut(slot);
            if let Some(first) = section.rows.iter_mut().find(|r| r.ix == Some(0)) {
                let row = Arc::make_mut(first);
                put(&mut row.cells, "Size", points(self.text_pt));
            }
        }
    }
}

/// The size an empty container of a gallery style is made at in a drawing of `units`, in inches: 75 by 50 mm, or 3 by 2 in.
pub(crate) const fn size(units: Units) -> (f64, f64) {
    match units {
        Units::Metric => METRIC_SIZE,
        Units::Us => (3.0, 2.0),
    }
}

const fn style(style: &'static str, name: &'static str, (margin_mm, margin_us): (f64, f64), text_pt: f64, order_top: bool) -> Reference {
    let (sides_pt, ends_pt) = if text_pt > 11.0 { (6.0, 4.0) } else { (4.0, 4.0) };
    Reference { style, name, margin_mm, margin_us, text_pt, sides_pt, ends_pt, order: if order_top { Order::TopFirst } else { Order::LeftFirst } }
}

/// The reference of the gallery style `id`; `None` for a design or the phase style.
pub(crate) fn of(id: &str) -> Option<&'static Reference> {
    REFERENCES.iter().find(|r| r.style == id)
}

/// The style nearest to the reference style of a master of this universal name, if it is one. A drawing that holds two masters of a name numbers the second (`Plain.14`).
pub(crate) fn nearest_style(master: &str) -> Option<&'static str> {
    let name = unnumbered(master);
    REFERENCES.iter().find(|r| r.name.eq_ignore_ascii_case(name)).map(|r| r.style)
}

/// `name` without the `.<digits>` a drawing numbers a second master of a name with.
fn unnumbered(name: &str) -> &str {
    let name = name.trim();
    match name.rsplit_once('.') {
        Some((head, tail)) if !head.is_empty() && !tail.is_empty() && tail.bytes().all(|b| b.is_ascii_digit()) => head,
        _ => name,
    }
}
