//! The finisher of Icons for Kubernetes: the group, its two members and the rows each holds.
//!
//! **The fit.** The set draws every icon on one box; a master's box may be wider (cronjob, k-proxy, kubelet). The icon is scaled by one factor to fit the
//! box and set in its middle; each point is then a share of the box, written in relative rows (`RelMoveTo`, `RelLineTo`, `RelCubBezTo`, a quadratic
//! curve as the same cubic one), so a resize carries every point with no formula.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, Section, Shape, ShapeList, ShapeType, Sheet, Text, TextPart, Value};

use super::Icon;
use crate::iconset::{FilledIcon, IconForm, IconLabel, IconPath, IconSeg, LabelAnchor};
use crate::stencil::{MASTER_SHAPE_ID, flagged_section, length, number_text, plain, put, row};

/// The most sections of one form of a member: as many as the Shapes window draws of a shape.
pub(super) const SECTIONS_PER_FORM: usize = 8;
/// The text a person types: 9 pt, its block's pin at 0.5 of the width and -0.109 of the height, 0.218 of the height tall, and 1.412 of the width
/// wide (1.286 for the wider masters).
const CAPTION_PT: f64 = 9.0;
const CAPTION_PIN_Y: f64 = -0.109;
const CAPTION_HEIGHT: f64 = 0.218;
const CAPTION_WIDTH: f64 = 1.412;
const CAPTION_WIDTH_WIDE: f64 = 1.286;
/// The line of the group, in points.
const LINE_PT: f64 = 0.75;
/// How far above its base a line of a label has its middle, and how far its letters reach above and below the base, as shares of its size.
const ASCENT: f64 = 0.8;
const DESCENT: f64 = 0.25;
/// The two members: their names in the master.
pub(super) const BODY: &str = "Body";
pub(super) const DRAWING: &str = "Drawing";
/// The formula that says the icon is unlabelled, as a member reads the group's row.
const UNLABELLED: &str = "Sheet.5!User.Unlabelled";

/// How the icon sits in a master's box: the inches one share of the icon's box is across and up, and where its lower left corner is.
#[derive(Clone, Copy, Debug)]
pub(super) struct Fit {
    across: f64,
    up: f64,
    offset: (f64, f64),
    size: (f64, f64),
}

/// The text cells of a member: its block (pin, size and local pin as formulas of its box), its margins, its alignment and its words' size, colour and
/// style.
struct Words {
    pin: (String, String),
    size: (String, String),
    local_x: &'static str,
    align: f64,
    /// The distance from one line's base to the next as a multiple of the words' size (`SpLine` below 0), or none for DiaCraft's own.
    spacing: Option<f64>,
    points: f64,
    colour: Cell,
    bold: bool,
}

impl Fit {
    /// The fit of `art` in a box of `width` by `height` inches; `None` for a box or an icon with no area.
    pub(super) fn of(art: &FilledIcon, (width, height): (f64, f64)) -> Option<Fit> {
        if !(width > 0.0 && height > 0.0 && art.width > 0.0 && art.height > 0.0) {
            return None;
        }
        let k = (width / art.width).min(height / art.height);
        let (across, up) = (art.width * k, art.height * k);
        Some(Fit { across, up, offset: ((width - across) / 2.0, (height - up) / 2.0), size: (width, height) })
    }

    /// A point of the icon's box as a share of the master's box.
    pub(super) fn place(&self, (x, y): (f64, f64)) -> (f64, f64) {
        ((self.offset.0 + x * self.across) / self.size.0, (self.offset.1 + y * self.up) / self.size.1)
    }

    /// A height that is `share` of the icon's box, in inches.
    fn inches_up(&self, share: f64) -> f64 {
        share * self.up
    }
}

/// A row of a `Geometry` section of `kind` with its number cells.
fn geometry_row(ix: usize, kind: &str, cells: &[(&str, f64)]) -> Arc<diacraft_doc::Row> {
    // A section holds at most the rows of a master.
    let ix = u32::try_from(ix).unwrap_or(u32::MAX);
    row(ix, Some(kind), cells.iter().map(|&(name, value)| (name, plain(value))).collect())
}

/// The last point of a path.
fn end_of(path: &IconPath) -> (f64, f64) {
    match path.segs.last() {
        Some(IconSeg::Line(x, y) | IconSeg::Quad(_, _, x, y) | IconSeg::Cubic(_, _, _, _, x, y)) => (*x, *y),
        None => path.start,
    }
}

/// The segments of one closed path, from its start, as `(kind, cells)` rows in shares of the box; a curve that ends it is followed by a line on its start
/// (the catalogue's rule for a filled path). `from` is where the pen is, for a quadratic curve's controls.
fn path_rows(path: &IconPath, fit: &Fit, out: &mut Vec<(&'static str, Vec<(&'static str, f64)>)>) {
    let mut pen = fit.place(path.start);
    for seg in path.segs {
        match *seg {
            IconSeg::Line(x, y) => {
                let (x, y) = fit.place((x, y));
                out.push(("RelLineTo", vec![("X", x), ("Y", y)]));
                pen = (x, y);
            }
            IconSeg::Quad(a, b, x, y) => {
                let ((a, b), (x, y)) = (fit.place((a, b)), fit.place((x, y)));
                let third = |from: f64, to: f64| from + (to - from) * 2.0 / 3.0;
                out.push((
                    "RelCubBezTo",
                    vec![("X", x), ("Y", y), ("A", third(pen.0, a)), ("B", third(pen.1, b)), ("C", third(x, a)), ("D", third(y, b))],
                ));
                pen = (x, y);
            }
            IconSeg::Cubic(a, b, c, d, x, y) => {
                let ((a, b), (c, d), (x, y)) = (fit.place((a, b)), fit.place((c, d)), fit.place((x, y)));
                out.push(("RelCubBezTo", vec![("X", x), ("Y", y), ("A", a), ("B", b), ("C", c), ("D", d)]));
                pen = (x, y);
            }
        }
    }
    let start = fit.place(path.start);
    if !matches!(path.segs.last(), Some(IconSeg::Line(..))) || end_of(path) != path.start {
        out.push(("RelLineTo", vec![("X", start.0), ("Y", start.1)]));
    }
}

/// The rows of one section that fills `paths`: one run from the first path's start. Each path after the first is reached by a line from the start of
/// the one before it, and the lines are gone back along at the end, so that each is drawn twice the opposite ways and covers nothing.
fn section_rows(paths: &[&IconPath], fit: &Fit) -> Vec<(&'static str, Vec<(&'static str, f64)>)> {
    let mut out = Vec::new();
    let Some(first) = paths.first() else { return out };
    let start = fit.place(first.start);
    out.push(("RelMoveTo", vec![("X", start.0), ("Y", start.1)]));
    let mut starts = vec![start];
    for (n, path) in paths.iter().enumerate() {
        if n > 0 {
            let to = fit.place(path.start);
            out.push(("RelLineTo", vec![("X", to.0), ("Y", to.1)]));
            starts.push(to);
        }
        path_rows(path, fit, &mut out);
    }
    for back in starts.iter().rev().skip(1) {
        out.push(("RelLineTo", vec![("X", back.0), ("Y", back.1)]));
    }
    out
}

/// The area of a path's box, in shares of the icon's box: the measure of which outlines keep a section of their own.
fn box_area(path: &IconPath) -> f64 {
    let points = std::iter::once(path.start).chain(path.segs.iter().map(|s| match *s {
        IconSeg::Line(x, y) | IconSeg::Quad(_, _, x, y) | IconSeg::Cubic(_, _, _, _, x, y) => (x, y),
    }));
    let (lo, hi) =
        points.fold(((f64::MAX, f64::MAX), (f64::MIN, f64::MIN)), |(lo, hi), (x, y)| ((lo.0.min(x), lo.1.min(y)), (hi.0.max(x), hi.1.max(y))));
    (hi.0 - lo.0).max(0.0) * (hi.1 - lo.1).max(0.0)
}

/// The groups of outlines a form's area is drawn in: one each for at most [`SECTIONS_PER_FORM`]; else the largest
/// `SECTIONS_PER_FORM - 1` alone, in their order, and the rest together.
pub(super) fn grouped(paths: &[IconPath]) -> Vec<Vec<&IconPath>> {
    if paths.len() <= SECTIONS_PER_FORM {
        return paths.iter().map(|p| vec![p]).collect();
    }
    let mut by_size: Vec<usize> = (0..paths.len()).collect();
    by_size.sort_by(|a, b| box_area(&paths[*b]).total_cmp(&box_area(&paths[*a])).then(a.cmp(b)));
    let alone: Vec<usize> = by_size.into_iter().take(SECTIONS_PER_FORM - 1).collect();
    let mut groups: Vec<Vec<&IconPath>> = paths.iter().enumerate().filter(|(n, _)| alone.contains(n)).map(|(_, p)| vec![p]).collect();
    groups.push(paths.iter().enumerate().filter(|(n, _)| !alone.contains(n)).map(|(_, p)| p).collect());
    groups
}

/// The `Geometry` sections of one area, filled, numbered from `first`, shown where `hidden` (a formula, or none for always) is false.
fn area_sections(paths: &[IconPath], fit: &Fit, first: usize, hidden: Option<&str>) -> Vec<Section> {
    grouped(paths)
        .iter()
        .enumerate()
        .map(|(n, group)| {
            let ix = u32::try_from(first + n).unwrap_or(u32::MAX);
            let mut section = flagged_section(ix, true);
            put(&mut section.cells, "NoLine", plain(1.0));
            if let Some(formula) = hidden {
                put(&mut section.cells, "NoShow", Cell::with_formula(formula, None).with_unit("BOOL"));
            }
            for (k, (kind, cells)) in section_rows(group, fit).iter().enumerate() {
                section.append_row(geometry_row(k + 1, kind, cells));
            }
            section
        })
        .collect()
}

/// A colour `0xRRGGBB` as the formula a cell holds.
fn colour(rgb: u32) -> Cell {
    let [_, r, g, b] = rgb.to_be_bytes();
    Cell::with_formula(&format!("RGB({r},{g},{b})"), None)
}

/// A line weight of `pt` points, shown in points, with every digit of its inches: nine places would hold 0.75 pt as 0.750000024 pt.
fn points(pt: f64) -> Cell {
    Value::from_number(pt / 72.0).map_or_else(|| length(0.0), |v| Cell::constant(v).with_unit("PT"))
}

/// A length formula with no value yet: the build works it out.
fn length_of(text: &str) -> Cell {
    Cell::with_formula(text, None).with_unit("IN")
}

/// The area of the layer `layer` of a form, or none.
fn layer_paths(form: &IconForm, layer: usize) -> &'static [IconPath] {
    form.layers.get(layer).map_or(&[], |l| l.paths)
}

/// Whether two areas are the same outlines.
fn same_area(a: &[IconPath], b: &[IconPath]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(p, q)| p.start == q.start && p.segs == q.segs)
}

/// The `Geometry` sections of the member that draws the layer `layer` of `art`: the labelled form's, shown while the icon is labelled, and the
/// unlabelled form's, shown while it is not; one set, always shown, where the two forms are the same area or the set has one form.
pub(super) fn member_sections(art: &FilledIcon, layer: usize, fit: &Fit) -> Vec<Section> {
    let labelled = layer_paths(&art.labelled, layer);
    match art.unlabelled.as_ref().map(|form| layer_paths(form, layer)) {
        Some(unlabelled) if !same_area(labelled, unlabelled) => {
            let mut out = area_sections(labelled, fit, 0, Some(UNLABELLED));
            let more = area_sections(unlabelled, fit, out.len(), Some(&format!("NOT({UNLABELLED})")));
            out.extend(more);
            out
        }
        _ => area_sections(labelled, fit, 0, None),
    }
}

fn write_words(sheet: &mut Sheet, words: &Words) {
    let cells = &mut sheet.cells;
    put(cells, "TxtPinX", length_of(&words.pin.0));
    put(cells, "TxtPinY", length_of(&words.pin.1));
    put(cells, "TxtWidth", length_of(&words.size.0));
    put(cells, "TxtHeight", length_of(&words.size.1));
    put(cells, "TxtLocPinX", length_of(words.local_x));
    put(cells, "TxtLocPinY", length_of("TxtHeight*0.5"));
    put(cells, "TxtAngle", plain(0.0));
    put(cells, "VerticalAlign", plain(1.0));
    for name in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
        put(cells, name, length(0.0));
    }
    let mut character = Section::new("Character", None);
    let style = if words.bold { 1.0 } else { 0.0 };
    character.append_row(row(0, None, vec![("Size", length(words.points / 72.0)), ("Color", words.colour.clone()), ("Style", plain(style))]));
    sheet.insert_section(usize::MAX, Arc::new(character));
    let mut paragraph = Section::new("Paragraph", None);
    let mut cells = vec![("HorzAlign", plain(words.align))];
    if let Some(multiple) = words.spacing {
        cells.push(("SpLine", plain(-multiple)));
    }
    paragraph.append_row(row(0, None, cells));
    sheet.insert_section(usize::MAX, Arc::new(paragraph));
}

/// A share as the factor of a formula.
fn share(of: &str, f: f64) -> String {
    format!("{of}*{}", number_text(f))
}

/// The block of a form's labels: where the lines stand, from the top line's letters to the bottom line's, as wide as the box; its words
/// are the lines, top first, as far apart as the set sets them (control-plane's two lines are 0.82 of their size apart, where DiaCraft's own spacing
/// of 1.2 would push the second out of the picture). `None` for a form with no label.
#[expect(clippy::cast_precision_loss, reason = "a label holds at most four lines, so the count is at most three, exact in f64")]
fn label_words(labels: &[IconLabel], fit: &Fit) -> Option<(Words, String)> {
    let mut lines: Vec<&IconLabel> = labels.iter().collect();
    lines.sort_by(|a, b| b.at.1.total_cmp(&a.at.1));
    let (top, bottom) = (lines.first()?, lines.last()?);
    let size = lines.iter().map(|l| l.size).fold(0.0, f64::max);
    let x = fit.place(top.at).0;
    let (_, top_y) = fit.place((top.at.0, top.at.1 + size * ASCENT));
    let (_, bottom_y) = fit.place((bottom.at.0, bottom.at.1 - size * DESCENT));
    // Lines a label holds: at most four (the importer's budget).
    let lines_apart = (lines.len() > 1 && size > 0.0).then(|| (top.at.1 - bottom.at.1) / (size * (lines.len() - 1) as f64));
    let (local_x, align) = match top.anchor {
        LabelAnchor::Start => ("0", 0.0),
        LabelAnchor::Middle => ("TxtWidth*0.5", 1.0),
        LabelAnchor::End => ("TxtWidth", 2.0),
    };
    let words = Words {
        pin: (share("Width", x), share("Height", (top_y + bottom_y) / 2.0)),
        size: ("Width".to_owned(), share("Height", (top_y - bottom_y).max(0.0))),
        local_x,
        align,
        spacing: lines_apart,
        points: fit.inches_up(size) * 72.0,
        colour: colour(top.colour),
        bold: top.bold,
    };
    let text = lines.iter().map(|l| l.text).collect::<Vec<_>>().join("\n");
    Some((words, text))
}

/// One member: the whole box of the group, painted with `fill` and no line, and its `sections`.
fn member(id: u32, name: &str, fill: u32, sections: Vec<Section>) -> Shape {
    let mut sheet = Sheet { links: diacraft_doc::Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    let cells = &mut sheet.cells;
    for (cell, text) in [("PinX", "Sheet.5!Width*0.5"), ("PinY", "Sheet.5!Height*0.5"), ("Width", "Sheet.5!Width"), ("Height", "Sheet.5!Height")] {
        put(cells, cell, length_of(&format!("GUARD({text})")));
    }
    put(cells, "LocPinX", length_of("Width*0.5"));
    put(cells, "LocPinY", length_of("Height*0.5"));
    for flat in ["Angle", "FlipX", "FlipY", "ResizeMode"] {
        put(cells, flat, plain(0.0));
    }
    put(cells, "FillForegnd", colour(fill));
    put(cells, "FillPattern", plain(1.0));
    put(cells, "LinePattern", plain(0.0));
    // A theme with rounded corners would round the picture's corners on their own.
    put(cells, "Rounding", length(0.0));
    for section in sections {
        sheet.insert_section(usize::MAX, Arc::new(section));
    }
    let name: Arc<str> = Arc::from(name);
    Shape { id, name: Some(Arc::clone(&name)), name_u: Some(name), kind: ShapeType::Shape, sheet: Arc::new(sheet), ..Shape::new(id) }
}

/// Body: the bottom paint, and the label's words, hidden while the icon is unlabelled.
fn body(art: &FilledIcon, fit: &Fit) -> Shape {
    let fill = art.labelled.layers.first().map_or(0, |l| l.colour);
    let mut shape = member(MASTER_SHAPE_ID + 1, BODY, fill, member_sections(art, 0, fit));
    let Some((words, text)) = label_words(art.labelled.labels, fit) else { return shape };
    let sheet = Arc::make_mut(&mut shape.sheet);
    write_words(sheet, &words);
    put(&mut sheet.cells, "HideText", Cell::with_formula(UNLABELLED, None).with_unit("BOOL"));
    Shape { text: Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(text))], ..Text::default() })), ..shape }
}

/// Drawing: the paint on top, and the words a person types under the picture.
fn drawing(icon: &Icon, art: &FilledIcon, fit: &Fit) -> Shape {
    let fill = art.labelled.layers.get(1).map_or(0xFF_FF_FF, |l| l.colour);
    let mut shape = member(MASTER_SHAPE_ID + 2, DRAWING, fill, member_sections(art, 1, fit));
    let width = if icon.wide { CAPTION_WIDTH_WIDE } else { CAPTION_WIDTH };
    let words = Words {
        pin: (share("Width", 0.5), share("Height", CAPTION_PIN_Y)),
        size: (share("Width", width), share("Height", CAPTION_HEIGHT)),
        local_x: "TxtWidth*0.5",
        align: 1.0,
        spacing: None,
        points: CAPTION_PT,
        colour: plain(0.0),
        bold: false,
    };
    write_words(Arc::make_mut(&mut shape.sheet), &words);
    shape
}

/// The group's own box: a section with no line and no fill, which a connector glued to the whole shape reaches.
fn frame_section() -> Section {
    let mut section = flagged_section(0, false);
    put(&mut section.cells, "NoLine", plain(1.0));
    let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)];
    for (n, (x, y)) in corners.into_iter().enumerate() {
        let kind = if n == 0 { "RelMoveTo" } else { "RelLineTo" };
        section.append_row(geometry_row(n + 1, kind, &[("X", x), ("Y", y)]));
    }
    section
}

/// Writes the group of `icon`, drawing `art`, on the master's `shape` of `size` inches. A box with no area leaves the shape as the catalogue built it.
pub(super) fn finish(icon: &Icon, art: &FilledIcon, size: (f64, f64), shape: &mut Shape) {
    let Some(fit) = Fit::of(art, size) else { return };
    crate::stencil::work::geometry();
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.remove_sections(|s| s.name.as_str() == "Geometry");
    sheet.insert_section(0, Arc::new(frame_section()));
    let cells = &mut sheet.cells;
    for (name, value) in [
        ("IsTextEditTarget", 0.0),
        ("LockAspect", 1.0),
        ("LockGroup", 1.0),
        ("LockFormat", 1.0),
        ("LinePattern", 1.0),
        ("FillPattern", 1.0),
        ("ObjType", 0.0),
        ("GlueType", 0.0),
        ("ShapeRouteStyle", 0.0),
        ("ConFixedCode", 0.0),
        ("ConLineJumpCode", 0.0),
        ("QuickStyleType", 0.0),
        ("QuickStyleVariation", 2.0),
    ] {
        put(cells, name, plain(value));
    }
    put(cells, "LineWeight", points(LINE_PT));
    put(cells, "LineColor", plain(0.0));
    put(cells, "FillForegnd", plain(1.0));
    put(cells, "FillBkgnd", plain(0.0));
    put(cells, "Rounding", length(0.0));
    // The item is checked while the icon is labelled: a formula, which the item's effect leaves as it is.
    let checked = CellAddr::in_row("Actions", None, RowKey::name("Labelled"), "Checked");
    let written = sheet.set_cell(&checked, Cell::with_formula("NOT(User.Unlabelled)", None).with_unit("BOOL"));
    debug_assert!(written.is_ok(), "{written:?}");
    let members = vec![Arc::new(body(art, &fit)), Arc::new(drawing(icon, art, &fit))];
    // The members are the shape's whole list, made new with it; the group's own text stays empty, as typing goes to Drawing.
    *shape = Shape { kind: ShapeType::Group, children: ShapeList::from_vec(members), text: None, ..shape.clone() };
}
