//! The finisher of the generic cloud family: the tile, the glyph and the name of a service or status master, and the frame, heading and badge of a
//! container.
//!
//! The tile fills the box in relative rows (`RelMoveTo`, `RelLineTo`, `RelCubBezTo`), so a resize of any proportion carries it with no formula. The
//! glyph's square, the icon's whole view box, sits in its middle at [`GLYPH`] of its side, and a dot is a line a thousandth of the tile long, which
//! the round ends draw as a dot. The name's block hangs from the middle of the bottom edge, its pin the Reposition Text handle
//! (`Controls.TextPosition`), and its lengths follow the drop scale. A container is one shape: the frame, a heading band with its divider and, but on
//! the two plain containers, a badge whose curves are short lines.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Row, RowKey, Section, Shape, Sheet, Text, TextPart, Value};

use super::{Glyph, LINE_IN, hue_of, stencil_of};
use crate::iconset::{IconDef, IconSeg};
use crate::stencil::group_master::{Factor, drop_factor};
use crate::stencil::meta::Units;
use crate::stencil::{MAX_ROWS, MasterSpec, number_text};

/// The share of the tile the glyph's square takes, and the margin round it.
pub(super) const GLYPH: f64 = 0.72;
const MARGIN: f64 = (1.0 - GLYPH) / 2.0;
/// The radius of the tile's corners, a share of its side.
const CORNER: f64 = 0.2;
/// How far along its tangent a cubic curve's control point lies for a quarter circle, a share of the radius.
const KAPPA: f64 = 0.552_284_749_830_793_4;
/// Half the length of the line a dot is drawn as, a share of the glyph's square.
const POINT: f64 = 5e-4;
/// The name's block of a service master: its width in inches on the master's paper, and its size in points.
const LABEL_WIDTH_IN: f64 = 1.0;
const LABEL_PT: f64 = 8.0;
/// The container's heading band, the margin round its badge and the badge's side, in inches on the master's paper.
const BAND_IN: f64 = 0.32;
const PAD_IN: f64 = 0.04;
const BADGE_IN: f64 = BAND_IN - 2.0 * PAD_IN;
/// The left of the plain containers' heading text, in inches, the size of the heading in points and the containers' line in points.
const PLAIN_TEXT_IN: f64 = 0.06;
const HEADING_PT: f64 = 10.0;
const FRAME_PT: f64 = 1.0;
/// The share of white the band's tint mixes into the hue.
const TINT: f64 = 0.82;
/// The pieces a curve of the badge is drawn in.
const CURVE_STEPS: usize = 6;
/// Two points this close, as shares of the square, are one.
const SAME: f64 = 1e-9;

/// What a master looks like.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Form {
    /// A tile filled with the hue, the glyph in white.
    Tile,
    /// The tile's outline and the glyph in the hue (an outline status glyph).
    Outline,
    /// A container: `tinted` its band, `badge` the glyph at its left.
    Container { tinted: bool, badge: bool },
}

/// One run of a glyph: where it starts and its segments, in shares of the glyph's square (x right, y up).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Run {
    pub start: (f64, f64),
    pub segs: Vec<IconSeg>,
}

/// The form of a master of the family.
pub(super) fn form_of(spec: &MasterSpec) -> Form {
    match stencil_of(spec) {
        "cloud-groups" => {
            let plain = spec.points.is_empty();
            Form::Container { tinted: !spec.name.ends_with(" 2"), badge: !plain }
        }
        "cloud-status" if spec.id.ends_with("-outline") => Form::Outline,
        _ => Form::Tile,
    }
}

/// The lines the name of a master takes below its picture.
pub(super) fn lines_of(name: &str) -> u8 {
    match name.chars().count() {
        0..=18 => 1,
        19..=33 => 2,
        _ => 3,
    }
}

/// A number cell.
fn plain(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

/// A formula with no value: the build settles it.
fn formula(text: &str) -> Cell {
    Cell::with_formula(text, None)
}

/// A length in points, held in inches.
fn points(pt: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(pt / 72.0))).with_unit("PT")
}

/// `RGB(r,g,b)`.
fn rgb((r, g, b): (u8, u8, u8)) -> String {
    format!("RGB({r},{g},{b})")
}

/// Writes a cell of the master being built. The names are the builder's own, so the model refuses none.
fn set(sheet: &mut Sheet, addr: &CellAddr, cell: Cell) {
    let written = sheet.set_cell(addr, cell);
    debug_assert!(written.is_ok(), "{written:?}");
}

fn direct(sheet: &mut Sheet, name: &str, cell: Cell) {
    set(sheet, &CellAddr::direct(name), cell);
}

/// A row of a `Geometry` section: its index, type and cells.
fn row(ix: usize, kind: &str, cells: Vec<(&'static str, Cell)>) -> Arc<Row> {
    // A section holds at most `MAX_ROWS` rows.
    let ix = u32::try_from(ix).unwrap_or(u32::MAX);
    let cells = cells.into_iter().map(|(name, cell)| (CellName::new(name), cell)).collect();
    Arc::new(Row { ix: Some(ix), row_type: Some(Arc::from(kind)), cells, ..Row::default() })
}

/// A row of numbers.
fn numbers(ix: usize, kind: &str, cells: &[(&'static str, f64)]) -> Arc<Row> {
    row(ix, kind, cells.iter().map(|&(name, n)| (name, plain(n))).collect())
}

/// A `Geometry` section of `rows`, filled or not and lined or not.
fn section(ix: usize, rows: Vec<Arc<Row>>, fill: bool, line: bool) -> Section {
    let flags = [("NoFill", !fill), ("NoLine", !line), ("NoShow", false), ("NoSnap", false), ("NoQuickDrag", false)];
    let ix = u32::try_from(ix).unwrap_or(u32::MAX);
    Section {
        cells: flags.into_iter().map(|(name, on)| (CellName::new(name), plain(if on { 1.0 } else { 0.0 }))).collect(),
        rows: rows.into(),
        ..Section::new("Geometry", Some(ix))
    }
}

/// The tile: its rows, in shares of the box, ending with a line on its start.
pub(super) fn tile_rows() -> Vec<Arc<Row>> {
    let (r, k) = (CORNER, CORNER * (1.0 - KAPPA));
    let line = |ix, x, y| numbers(ix, "RelLineTo", &[("X", x), ("Y", y)]);
    let curve = |ix, (a, b), (c, d), (x, y)| numbers(ix, "RelCubBezTo", &[("X", x), ("Y", y), ("A", a), ("B", b), ("C", c), ("D", d)]);
    vec![
        numbers(1, "RelMoveTo", &[("X", r), ("Y", 0.0)]),
        line(2, 1.0 - r, 0.0),
        curve(3, (1.0 - k, 0.0), (1.0, k), (1.0, r)),
        line(4, 1.0, 1.0 - r),
        curve(5, (1.0, 1.0 - k), (1.0 - k, 1.0), (1.0 - r, 1.0)),
        line(6, r, 1.0),
        curve(7, (k, 1.0), (0.0, 1.0 - k), (0.0, 1.0 - r)),
        line(8, 0.0, r),
        curve(9, (0.0, k), (k, 0.0), (r, 0.0)),
        line(10, r, 0.0),
    ]
}

/// The last point of a run.
fn end_of(run: &Run) -> (f64, f64) {
    match run.segs.last() {
        Some(IconSeg::Line(x, y) | IconSeg::Quad(_, _, x, y) | IconSeg::Cubic(_, _, _, _, x, y)) => (*x, *y),
        None => run.start,
    }
}

/// The box of a run's points and control points, which holds the run.
fn hull(run: &Run) -> (f64, f64, f64, f64) {
    let mut b = (run.start.0, run.start.1, run.start.0, run.start.1);
    let mut take = |(x, y): (f64, f64)| b = (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y));
    for seg in &run.segs {
        match *seg {
            IconSeg::Line(x, y) => take((x, y)),
            IconSeg::Quad(a, c, x, y) => {
                take((a, c));
                take((x, y));
            }
            IconSeg::Cubic(a, c, d, e, x, y) => {
                take((a, c));
                take((d, e));
                take((x, y));
            }
        }
    }
    b
}

/// The runs of a published icon, each dot drawn as a short line across its middle.
pub(super) fn runs(icon: &IconDef) -> Vec<Run> {
    let stroke = icon.stroke / icon.width.max(f64::MIN_POSITIVE);
    icon.paths
        .iter()
        .map(|path| {
            let run = Run { start: path.start, segs: path.segs.to_vec() };
            let (x0, y0, x1, y1) = hull(&run);
            let end = end_of(&run);
            let closed = (end.0 - run.start.0).abs() <= SAME && (end.1 - run.start.1).abs() <= SAME;
            if closed && x1 - x0 <= stroke + SAME && y1 - y0 <= stroke + SAME {
                let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
                Run { start: (cx - POINT, cy), segs: vec![IconSeg::Line(cx + POINT, cy)] }
            } else {
                run
            }
        })
        .collect()
}

/// A point of the glyph's square as a share of the tile.
fn on_tile((x, y): (f64, f64)) -> (f64, f64) {
    (MARGIN + GLYPH * x, MARGIN + GLYPH * y)
}

/// The rows of a glyph set on the tile, from row `first` on, as many as `room` allows (a glyph is data of a pinned set, so this is a guard, not a limit it meets).
pub(super) fn glyph_rows(runs: &[Run], first: usize, room: usize) -> Vec<Arc<Row>> {
    let mut out: Vec<Arc<Row>> = Vec::new();
    for run in runs {
        let mut rows = Vec::with_capacity(run.segs.len() + 1);
        let at = first + out.len();
        let (sx, sy) = on_tile(run.start);
        rows.push(numbers(at, "RelMoveTo", &[("X", sx), ("Y", sy)]));
        let mut pen = run.start;
        for seg in &run.segs {
            let ix = at + rows.len();
            let made = match *seg {
                IconSeg::Line(x, y) => {
                    pen = (x, y);
                    let (x, y) = on_tile((x, y));
                    numbers(ix, "RelLineTo", &[("X", x), ("Y", y)])
                }
                IconSeg::Quad(a, b, x, y) => {
                    // The cubic curve that is the quadratic one: its controls two thirds of the way to the quadratic's (the window's tile reads cubic curves).
                    let third = |from: f64, to: f64| from + (to - from) * 2.0 / 3.0;
                    let (c1, c2) = (on_tile((third(pen.0, a), third(pen.1, b))), on_tile((third(x, a), third(y, b))));
                    pen = (x, y);
                    let (x, y) = on_tile((x, y));
                    numbers(ix, "RelCubBezTo", &[("X", x), ("Y", y), ("A", c1.0), ("B", c1.1), ("C", c2.0), ("D", c2.1)])
                }
                IconSeg::Cubic(a, b, c, d, x, y) => {
                    let (c1, c2) = (on_tile((a, b)), on_tile((c, d)));
                    pen = (x, y);
                    let (x, y) = on_tile((x, y));
                    numbers(ix, "RelCubBezTo", &[("X", x), ("Y", y), ("A", c1.0), ("B", c1.1), ("C", c2.0), ("D", c2.1)])
                }
            };
            rows.push(made);
        }
        if out.len() + rows.len() > room {
            break;
        }
        out.extend(rows);
    }
    out
}

/// Replaces the shape's `Geometry` with `sections`, in order.
fn replace_geometry(sheet: &mut Sheet, sections: Vec<Section>) {
    sheet.remove_sections(|s| s.name.as_str() == "Geometry");
    for (at, made) in sections.into_iter().enumerate() {
        sheet.insert_section(at, Arc::new(made));
    }
}

/// The text of the master: its name.
fn name_text(spec: &MasterSpec) -> Text {
    Text { parts: vec![TextPart::Chars(Arc::from(spec.name))], ..Text::default() }
}

/// Draws a master of the family: a service or status master's tile, glyph and name, or a container's frame, heading and badge.
pub(super) fn finish(spec: &MasterSpec, glyph: &Glyph, units: Units, shape: &mut Shape) {
    crate::stencil::work::geometry();
    let (width, height) = spec.size_in(units);
    match form_of(spec) {
        Form::Container { tinted, badge } => container(spec, glyph, tinted, badge, shape),
        form => icon(spec, glyph, form, width.min(height), shape),
    }
}

/// A service or status master.
fn icon(spec: &MasterSpec, glyph: &Glyph, form: Form, side: f64, shape: &mut Shape) {
    let hue = rgb(hue_of(spec));
    let filled = form == Form::Tile;
    let tile = tile_rows();
    let room = MAX_ROWS.saturating_sub(tile.len());
    let drawn = glyph_rows(&runs(glyph.icon), 1, room);
    let stroke = glyph.icon.stroke / glyph.icon.width.max(f64::MIN_POSITIVE) * GLYPH * side;
    let factor = drop_factor(Factor::Shape);
    let lines = f64::from(lines_of(spec.name));
    let sheet = Arc::make_mut(&mut shape.sheet);
    replace_geometry(sheet, vec![section(0, tile, filled, !filled), section(1, drawn, false, true)]);
    direct(sheet, "FillForegnd", formula(&hue));
    direct(sheet, "FillPattern", plain(if filled { 1.0 } else { 0.0 }));
    direct(sheet, "LineColor", formula(if filled { "RGB(255,255,255)" } else { &hue }));
    direct(sheet, "LinePattern", plain(1.0));
    direct(sheet, "LineWeight", Cell::constant(Value::from_text(&number_text(stroke))).with_unit("IN"));
    direct(sheet, "LineCap", plain(0.0));
    // The Reposition Text handle: its place is the block's pin, at the middle of the bottom edge on drop.
    let handle = |cell: &str| CellAddr::in_row("Control", None, RowKey::name("TextPosition"), cell);
    set(sheet, &handle("X"), formula("Width*0.5").with_unit("IN"));
    set(sheet, &handle("Y"), formula("Height*0").with_unit("IN"));
    set(sheet, &handle("XDyn"), formula("Controls.TextPosition").with_unit("IN"));
    set(sheet, &handle("YDyn"), formula("Controls.TextPosition.Y").with_unit("IN"));
    set(sheet, &handle("XCon"), plain(0.0));
    set(sheet, &handle("YCon"), plain(0.0));
    set(sheet, &handle("CanGlue"), plain(0.0).with_unit("BOOL"));
    set(sheet, &handle("Prompt"), Cell::constant(Value::from_text("Reposition Text")).with_unit("STR"));
    let block = [
        ("TxtPinX", "Controls.TextPosition".to_owned()),
        ("TxtPinY", "Controls.TextPosition.Y".to_owned()),
        ("TxtWidth", format!("{}*{factor}", number_text(LABEL_WIDTH_IN))),
        ("TxtHeight", format!("{}*{factor}", number_text(LINE_IN * lines))),
        ("TxtLocPinX", "TxtWidth*0.5".to_owned()),
        ("TxtLocPinY", "TxtHeight".to_owned()),
    ];
    for (name, text) in block {
        direct(sheet, name, formula(&text).with_unit("IN"));
    }
    for margin in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
        direct(sheet, margin, points(0.0));
    }
    direct(sheet, "VerticalAlign", plain(0.0));
    set(sheet, &CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign"), plain(1.0));
    set(sheet, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size"), points(LABEL_PT));
    shape.text = Some(Arc::new(name_text(spec)));
}

/// A fixed length of the container, in inches on the master's paper, times the drop scale's factor.
fn fixed(inches: f64) -> String {
    format!("{}*{}", number_text(inches), drop_factor(Factor::Shape))
}

/// A row of the container at a fixed distance `x` from the left and `y` below the top, in inches.
fn from_top(ix: usize, kind: &str, (x, y): (f64, f64)) -> Arc<Row> {
    row(ix, kind, vec![("X", formula(&fixed(x)).with_unit("IN")), ("Y", formula(&format!("Height-{}", fixed(y))).with_unit("IN"))])
}

/// The points of a cubic curve from `p0`, in [`CURVE_STEPS`] pieces: the badge draws its curves as short lines.
#[expect(clippy::cast_precision_loss, reason = "CURVE_STEPS is 6, exact in f64")]
fn flattened(p0: (f64, f64), c1: (f64, f64), c2: (f64, f64), p3: (f64, f64)) -> Vec<(f64, f64)> {
    (1..=CURVE_STEPS)
        .map(|i| {
            let t = i as f64 / CURVE_STEPS as f64;
            let u = 1.0 - t;
            let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
            (a * p0.0 + b * c1.0 + c * c2.0 + d * p3.0, a * p0.1 + b * c1.1 + c * c2.1 + d * p3.1)
        })
        .collect()
}

/// The polylines of the badge: its rounded square and the glyph, in shares of the badge (x right, y up).
pub(super) fn badge_lines(icon: &IconDef) -> Vec<Vec<(f64, f64)>> {
    let (r, k) = (CORNER, CORNER * (1.0 - KAPPA));
    let mut square = vec![(r, 0.0), (1.0 - r, 0.0)];
    square.extend(flattened((1.0 - r, 0.0), (1.0 - k, 0.0), (1.0, k), (1.0, r)));
    square.push((1.0, 1.0 - r));
    square.extend(flattened((1.0, 1.0 - r), (1.0, 1.0 - k), (1.0 - k, 1.0), (1.0 - r, 1.0)));
    square.push((r, 1.0));
    square.extend(flattened((r, 1.0), (k, 1.0), (0.0, 1.0 - k), (0.0, 1.0 - r)));
    square.push((0.0, r));
    square.extend(flattened((0.0, r), (0.0, k), (k, 0.0), (r, 0.0)));
    let mut out = vec![square];
    for run in runs(icon) {
        let mut line = vec![on_tile(run.start)];
        let mut pen = run.start;
        for seg in &run.segs {
            match *seg {
                IconSeg::Line(x, y) => line.push(on_tile((x, y))),
                IconSeg::Quad(a, b, x, y) => {
                    let third = |from: f64, to: f64| from + (to - from) * 2.0 / 3.0;
                    let c1 = (third(pen.0, a), third(pen.1, b));
                    let c2 = (third(x, a), third(y, b));
                    line.extend(flattened(pen, c1, c2, (x, y)).into_iter().map(on_tile));
                }
                IconSeg::Cubic(a, b, c, d, x, y) => line.extend(flattened(pen, (a, b), (c, d), (x, y)).into_iter().map(on_tile)),
            }
            pen = end_of_seg(*seg);
        }
        out.push(line);
    }
    out
}

/// Where a segment ends.
fn end_of_seg(seg: IconSeg) -> (f64, f64) {
    match seg {
        IconSeg::Line(x, y) | IconSeg::Quad(_, _, x, y) | IconSeg::Cubic(_, _, _, _, x, y) => (x, y),
    }
}

/// A container.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the tint channel is rounded and clamped to 0 to 255 before the cast")]
fn container(spec: &MasterSpec, glyph: &Glyph, tinted: bool, badge: bool, shape: &mut Shape) {
    let hue = hue_of(spec);
    let mix = |c: u8| (f64::from(c) + (255.0 - f64::from(c)) * TINT).round().clamp(0.0, 255.0) as u8;
    let tint = (mix(hue.0), mix(hue.1), mix(hue.2));
    let frame = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)];
    let frame_rows: Vec<Arc<Row>> =
        frame.iter().enumerate().map(|(i, &(x, y))| numbers(i + 1, if i == 0 { "RelMoveTo" } else { "RelLineTo" }, &[("X", x), ("Y", y)])).collect();
    let band_top = formula(&format!("Height-{}", fixed(BAND_IN))).with_unit("IN");
    let corner = |ix: usize, kind: &str, x: &str, y: Cell| row(ix, kind, vec![("X", formula(x).with_unit("IN")), ("Y", y)]);
    let band_rows = vec![
        corner(1, "MoveTo", "Width*0", band_top.clone()),
        corner(2, "LineTo", "Width", band_top.clone()),
        corner(3, "LineTo", "Width", formula("Height").with_unit("IN")),
        corner(4, "LineTo", "Width*0", formula("Height").with_unit("IN")),
        corner(5, "LineTo", "Width*0", band_top.clone()),
    ];
    let divider = vec![corner(1, "MoveTo", "Width*0", band_top.clone()), corner(2, "LineTo", "Width", band_top)];
    let mut sections = vec![section(0, frame_rows, false, true)];
    if tinted {
        sections.push(section(sections.len(), band_rows, true, false));
    }
    sections.push(section(sections.len(), divider, false, true));
    if badge {
        let place = |(u, v): (f64, f64)| (PAD_IN + u * BADGE_IN, PAD_IN + (1.0 - v) * BADGE_IN);
        let mut rows: Vec<Arc<Row>> = Vec::new();
        for line in badge_lines(glyph.icon) {
            if rows.len() + line.len() > MAX_ROWS / 2 {
                break;
            }
            for (i, &p) in line.iter().enumerate() {
                let ix = rows.len() + 1;
                rows.push(from_top(ix, if i == 0 { "MoveTo" } else { "LineTo" }, place(p)));
            }
        }
        sections.push(section(sections.len(), rows, false, true));
    }
    let left = if badge { BAND_IN } else { PLAIN_TEXT_IN };
    let sheet = Arc::make_mut(&mut shape.sheet);
    replace_geometry(sheet, sections);
    direct(sheet, "FillForegnd", formula(&rgb(tint)));
    direct(sheet, "FillPattern", plain(if tinted { 1.0 } else { 0.0 }));
    direct(sheet, "LineColor", formula(&rgb(hue)));
    direct(sheet, "LinePattern", plain(1.0));
    direct(sheet, "LineWeight", points(FRAME_PT));
    direct(sheet, "LineCap", plain(0.0));
    let block = [
        ("TxtPinX", fixed(left)),
        ("TxtPinY", "Height".to_owned()),
        ("TxtWidth", format!("MAX(Width-{},0)", fixed(left + PAD_IN))),
        ("TxtHeight", fixed(BAND_IN)),
        ("TxtLocPinX", "TxtWidth*0".to_owned()),
        ("TxtLocPinY", "TxtHeight".to_owned()),
    ];
    for (name, text) in block {
        direct(sheet, name, formula(&text).with_unit("IN"));
    }
    direct(sheet, "LeftMargin", points(2.0));
    for margin in ["RightMargin", "TopMargin", "BottomMargin"] {
        direct(sheet, margin, points(0.0));
    }
    direct(sheet, "VerticalAlign", plain(1.0));
    set(sheet, &CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign"), plain(0.0));
    set(sheet, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size"), points(HEADING_PT));
    set(sheet, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Style"), plain(1.0));
    shape.text = Some(Arc::new(name_text(spec)));
}
