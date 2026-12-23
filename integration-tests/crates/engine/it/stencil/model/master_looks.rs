//! The look of DiaCraft's own masters. Each test drops one master through the public commands, sets what a person would set (a control handle, a Shape Data row, an end of a
//! line) and reads the cells and the `Geometry` the drawing is painted from. The lengths and shares below are those of each master's own picture, in its own frame, in inches.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, Shape, ShapeRef, SheetRef};
use diacraft_engine::Session;
use serde_json::json;

use crate::{blank_session, run};

const EPS: f64 = 1.0e-6;
const MM: f64 = 1.0 / 25.4;

/// One `Geometry` section of a shape as it is painted: its rows `(type, X, Y, A, B)` in the shape's own frame, in inches.
#[derive(Clone, Debug)]
struct Section {
    hidden: bool,
    rows: Vec<(String, f64, f64, f64, f64)>,
}

/// A row of a `Geometry` section: its type and its `X`, `Y`, `A` and `B`.
type Step = (String, f64, f64, f64, f64);

impl Section {
    fn kinds(&self) -> Vec<&str> {
        self.rows.iter().map(|r| r.0.as_str()).collect()
    }

    /// The straight pieces of the section, from each row to the one before it.
    fn segments(&self) -> Vec<((f64, f64), (f64, f64))> {
        self.rows.windows(2).filter(|w| w[1].0 == "LineTo").map(|w| ((w[0].1, w[0].2), (w[1].1, w[1].2))).collect()
    }

    fn length(&self) -> f64 {
        self.segments().iter().map(|(a, b)| (b.0 - a.0).hypot(b.1 - a.1)).sum()
    }
}

fn doc(s: &Session) -> &Document {
    s.document().unwrap()
}

fn drop_master(s: &mut Session, master: &str) -> u32 {
    let answer = run(s, "shape.drop", json!({ "master": master, "page": 1, "x": 4.0, "y": 5.0 }));
    u32::try_from(answer["id"].as_u64().unwrap_or_else(|| panic!("{answer}"))).unwrap()
}

fn set(s: &mut Session, id: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({ "id": id, "cell": cell, "formula": formula }));
}

fn at(s: &Session, id: u32) -> ShapeRef {
    doc(s).find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"))
}

/// A cell's number; a truth value reads as 1 or 0.
fn read(s: &Session, sheet: &SheetRef, addr: &CellAddr) -> Option<f64> {
    let res = Resolver::new(doc(s));
    let value = res.resolve(sheet, addr)?.value.cell?.value.clone()?;
    match value.text().to_ascii_uppercase().as_str() {
        "TRUE" => Some(1.0),
        "FALSE" => Some(0.0),
        _ => value.number(),
    }
}

fn cell(s: &Session, sheet: &SheetRef, name: &str) -> f64 {
    read(s, sheet, &CellAddr::direct(name)).unwrap_or_else(|| panic!("no number in {name}"))
}

/// The shape `id` and every shape inside it.
fn parts(s: &Session, id: u32) -> Vec<(SheetRef, &Shape)> {
    let d = doc(s);
    let mut stack = vec![at(s, id)];
    let mut out = Vec::new();
    while let Some(at) = stack.pop() {
        let shape: &Shape = d.shape(&at).unwrap();
        for n in (0..shape.children.len()).rev() {
            stack.push(at.child(u32::try_from(n).unwrap()));
        }
        out.push((SheetRef::Shape(at), shape));
    }
    out
}

/// The runs of a section: from each `MoveTo` to the next.
fn runs(rows: &[Step]) -> Vec<&[Step]> {
    let starts: Vec<usize> = rows.iter().enumerate().filter(|(_, r)| r.0 == "MoveTo").map(|(n, _)| n).collect();
    starts.iter().enumerate().map(|(i, from)| &rows[*from..starts.get(i + 1).copied().unwrap_or(rows.len())]).collect()
}

fn geometry(s: &Session, sheet: &SheetRef) -> Vec<Section> {
    let res = Resolver::new(doc(s));
    let keys = res.effective_sections(sheet, "Geometry").unwrap_or_default();
    keys.iter()
        .map(|key| {
            let hidden = read(s, sheet, &CellAddr::in_section("Geometry", key.ix, "NoShow")).unwrap_or(0.0) != 0.0;
            let rows = res
                .effective_rows(sheet, key)
                .unwrap_or_default()
                .iter()
                .map(|row| {
                    let n = |name: &str| read(s, sheet, &CellAddr::in_row("Geometry", key.ix, row.key.clone(), name)).unwrap_or(0.0);
                    (row.row_type.as_deref().unwrap_or("").to_owned(), n("X"), n("Y"), n("A"), n("B"))
                })
                .collect();
            Section { hidden, rows }
        })
        .collect()
}

fn shown(s: &Session, sheet: &SheetRef) -> Vec<Section> {
    geometry(s, sheet).into_iter().filter(|g| !g.hidden).collect()
}

/// The `(X, Y)` of each `Connection` row, in order.
fn points(s: &Session, sheet: &SheetRef) -> Vec<(f64, f64)> {
    let res = Resolver::new(doc(s));
    let keys = res.effective_sections(sheet, "Connection").unwrap_or_default();
    let mut out = Vec::new();
    for key in &keys {
        for row in res.effective_rows(sheet, key).unwrap_or_default() {
            let n = |name: &str| read(s, sheet, &CellAddr::in_row("Connection", key.ix, row.key.clone(), name)).unwrap_or(f64::NAN);
            out.push((n("X"), n("Y")));
        }
    }
    out
}

// ---- Side to side 2 (block 14) -------------------------------------------------------------

/// The text pin of the shape, in its frame.
fn text_pin(s: &Session, sheet: &SheetRef) -> (f64, f64) {
    (cell(s, sheet, "TxtPinX"), cell(s, sheet, "TxtPinY"))
}

#[test]
fn side_to_side_2_labels_follow_the_leg_the_bend_moves() {
    let mut s = blank_session();
    let id = drop_master(&mut s, "connectors.side-to-side-2");
    let sheet = SheetRef::Shape(at(&s, id));
    let (width, height) = (cell(&s, &sheet, "Width"), cell(&s, &sheet, "Height"));
    // M6, observed: on drop the label is at the middle of the box.
    let first = text_pin(&s, &sheet);
    assert!((first.0 - width * 0.5).abs() < EPS && (first.1 - height * 0.5).abs() < EPS, "{first:?} in {width} x {height}");
    // The bend moved down: the arriving leg moves twice as far.
    run(&mut s, "shape.move_control", json!({ "id": id, "row": "Bend", "dx": 0.0, "dy": -0.4 }));
    let sheet = SheetRef::Shape(at(&s, id));
    let leg = shown(&s, &sheet).iter().flat_map(|g| g.rows.clone()).map(|r| r.2).fold(f64::INFINITY, f64::min);
    assert!((leg - (height - 0.8)).abs() < EPS, "the arriving leg is at {leg}, height {height}");
    let second = text_pin(&s, &sheet);
    assert!(
        (second.0 - width * 0.5).abs() < EPS && (second.1 - leg * 0.5).abs() < EPS,
        "label 2 is between the level legs: {second:?} against {leg}"
    );
    // Label 1 is at the middle of the upright leg, which runs from the begin's level to the arriving leg.
    set(&mut s, id, "User.TextPos", "1");
    let sheet = SheetRef::Shape(at(&s, id));
    let upright = text_pin(&s, &sheet);
    let offset = read(&s, &sheet, &CellAddr::in_row("Control", None, RowKey::Name("Offset".into()), "X")).unwrap();
    assert!((upright.0 - offset).abs() < EPS && (upright.1 - leg * 0.5).abs() < EPS, "label 1: {upright:?}, leg {leg}, offset {offset}");
}

// ---- Drift Knot (block 10) --------------------------------------------------------------

#[test]
fn drift_knot_keeps_its_upper_join_on_the_frame_edge_while_the_corner_is_sized() {
    let mut s = blank_session();
    let id = drop_master(&mut s, "embellishments.drift-knot");
    let sheet = SheetRef::Shape(at(&s, id));
    let height = cell(&s, &sheet, "Height");
    let on_top = |s: &Session, sheet: &SheetRef, height: f64| {
        shown(s, sheet).iter().flat_map(|g| g.segments()).filter(|(a, b)| (a.0 - b.0).abs() < EPS && (a.1.max(b.1) - height).abs() < EPS).count()
    };
    let on_left = |s: &Session, sheet: &SheetRef| {
        shown(s, sheet).iter().flat_map(|g| g.segments()).filter(|(a, b)| (a.1 - b.1).abs() < EPS && a.0.min(b.0).abs() < EPS).count()
    };
    assert_eq!((on_top(&s, &sheet, height), on_left(&s, &sheet)), (1, 1), "on drop each join reaches its edge");
    let inner = shown(&s, &sheet).iter().flat_map(|g| g.segments()).find(|(a, b)| (a.0 - b.0).abs() < EPS && (a.1.max(b.1) - height).abs() < EPS);
    let inner = inner.map(|(a, b)| a.1.min(b.1)).unwrap();
    set(&mut s, id, "Controls.Corner", "Width*0.25");
    let sheet = SheetRef::Shape(at(&s, id));
    assert_eq!((on_top(&s, &sheet, height), on_left(&s, &sheet)), (1, 1), "half the corner: each join still reaches its edge");
    // The end on the motif follows the motif, which is half as large and is sized from the top left, so the join is half as long.
    let moved = shown(&s, &sheet).iter().flat_map(|g| g.segments()).find(|(a, b)| (a.0 - b.0).abs() < EPS && (a.1.max(b.1) - height).abs() < EPS);
    let moved = moved.map(|(a, b)| a.1.min(b.1)).unwrap();
    assert!((height - moved - (height - inner) * 0.5).abs() < EPS, "the motif end of the join: {moved} against {inner}");
}

// ---- Automatic dimension (block 35) -----------------------------------------------------------

/// The two halves of the dimension line (the first two sections) and the text block's pin and height.
fn dimension(s: &Session, id: u32) -> (Vec<Section>, f64, f64, f64, f64) {
    let sheet = SheetRef::Shape(at(s, id));
    let mut all = geometry(s, &sheet);
    all.truncate(2);
    (all, cell(s, &sheet, "Width"), cell(s, &sheet, "Height"), cell(s, &sheet, "TxtPinY"), cell(s, &sheet, "TxtHeight"))
}

#[test]
fn a_dimension_shorter_than_its_label_still_draws_its_line_and_lifts_the_label_off_it() {
    let mut s = blank_session();
    let id = drop_master(&mut s, "callouts.automatic-dimension");
    // 20 mm on drop: the line is broken round the label, which stands on it (M6, observed).
    let (halves, width, height, pin_y, _) = dimension(&s, id);
    let drawn: f64 = halves.iter().map(Section::length).sum();
    assert!(drawn > 0.2 && drawn < width - 5.0 * MM, "a gap for the label: {drawn} of {width}");
    assert!((pin_y - height).abs() < EPS, "the label is on the line: {pin_y} at {height}");
    // 8 mm: shorter than the label (9.07 mm) and its padding (1 mm a side).
    set(&mut s, id, "EndX", "BeginX+8 mm");
    let (halves, width, height, pin_y, text_height) = dimension(&s, id);
    assert!((width - 8.0 * MM).abs() < 1.0e-4, "{width}");
    for half in &halves {
        assert!(half.length() > width * 0.49, "each half is drawn: {half:?}");
    }
    let drawn: f64 = halves.iter().map(Section::length).sum();
    assert!((drawn - width).abs() < EPS, "one whole line: {drawn} of {width}");
    assert!(pin_y - text_height * 0.5 > height, "the label stands above the line: pin {pin_y}, text {text_height}, line {height}");
}

// ---- Deployment chart --------------------------------------------------------

/// The level rules each department column shows: their heights in the column's own frame, as shares of its height. A column is the member 0.14 of the chart wide and 0.8 high
/// (an instance's members carry no names).
fn column_rules(s: &Session, id: u32) -> Vec<Vec<f64>> {
    let chart = SheetRef::Shape(at(s, id));
    let (chart_width, chart_height) = (cell(s, &chart, "Width"), cell(s, &chart, "Height"));
    parts(s, id)
        .into_iter()
        .skip(1)
        .filter(|(sheet, _)| {
            (cell(s, sheet, "Width") - chart_width * 0.14).abs() < 1.0e-6 && (cell(s, sheet, "Height") - chart_height * 0.8).abs() < 1.0e-6
        })
        .map(|(sheet, _)| {
            let (width, height) = (cell(s, &sheet, "Width"), cell(s, &sheet, "Height"));
            let mut rules: Vec<f64> = shown(s, &sheet)
                .iter()
                .flat_map(|g| runs(&g.rows).into_iter().map(<[Step]>::to_vec).collect::<Vec<_>>())
                .filter(|run| run.len() == 2 && (run[0].2 - run[1].2).abs() < EPS && (run[1].1 - run[0].1 - width).abs() < EPS)
                .map(|run| run[0].2 / height)
                .collect();
            rules.sort_by(f64::total_cmp);
            rules
        })
        .collect()
}

#[test]
fn the_deployment_chart_rules_its_body_under_each_phase() {
    let mut s = blank_session();
    let id = drop_master(&mut s, "charting.deployment-chart");
    let rules = column_rules(&s, id);
    assert_eq!(rules.len(), 6, "six department columns");
    // Five phases of a sixth of the body each (0.16 of 0.8 of the box): four rules, the fifth being the column's foot.
    for column in &rules {
        assert_eq!(column.len(), 4, "{rules:?}");
        for (have, want) in column.iter().zip([0.2, 0.4, 0.6, 0.8]) {
            assert!((have - want).abs() < 1.0e-9, "{column:?}");
        }
    }
    set(&mut s, id, "Prop.Phase", "\"3\"");
    for column in column_rules(&s, id) {
        assert_eq!(column.len(), 3, "a rule under each of three phases");
        assert!((column[0] - 0.4).abs() < 1.0e-9 && (column[2] - 0.8).abs() < 1.0e-9, "{column:?}");
    }
    // A column that is not there has no rules either.
    set(&mut s, id, "Prop.Dept", "\"2\"");
    let counts: Vec<usize> = column_rules(&s, id).iter().map(Vec::len).collect();
    assert_eq!(counts, [3, 3, 0, 0, 0, 0]);
}

// ---- Circle through three points (block 7) -----------------------------------------

#[test]
fn three_handles_in_a_line_draw_no_circle_and_keep_the_line_through_them() {
    let mut s = blank_session();
    let id = drop_master(&mut s, "drawing-tools.circle-3-point");
    let sheet = SheetRef::Shape(at(&s, id));
    let circles = |s: &Session, sheet: &SheetRef| shown(s, sheet).iter().filter(|g| g.kinds().contains(&"Ellipse")).count();
    assert_eq!(circles(&s, &sheet), 1, "the circle through the three handles");
    // The handles are at (0, 0.5), (0.5, 0) and (0.5, 1) of the box: the first taken to the middle puts all three on one upright line.
    let (width, height) = (cell(&s, &sheet, "Width"), cell(&s, &sheet, "Height"));
    set(&mut s, id, "Controls.Row_1", "Width*0.5");
    let sheet = SheetRef::Shape(at(&s, id));
    assert_eq!(circles(&s, &sheet), 0, "no circle passes through three points in a line");
    let drawn: Vec<_> = shown(&s, &sheet).iter().flat_map(|g| g.segments()).collect();
    assert!(!drawn.is_empty(), "the shape is still drawn");
    for (a, b) in &drawn {
        assert!((a.0 - width * 0.5).abs() < EPS && (b.0 - width * 0.5).abs() < EPS, "along the handles' line: {drawn:?}");
    }
    let lowest = drawn.iter().map(|(a, b)| a.1.min(b.1)).fold(f64::INFINITY, f64::min);
    let highest = drawn.iter().map(|(a, b)| a.1.max(b.1)).fold(f64::NEG_INFINITY, f64::max);
    assert!(lowest.abs() < EPS && (highest - height).abs() < EPS, "from the first point to the last: {lowest} to {highest} in {height}");
}

// ---- Opposite tangent (block 17) ----------------------------------------------------

#[test]
fn overlapping_circles_have_no_opposite_tangent() {
    let mut s = blank_session();
    let id = drop_master(&mut s, "drawing-tools.opposite-tangent");
    let sheet = SheetRef::Shape(at(&s, id));
    let count = |s: &Session, sheet: &SheetRef| {
        let all = shown(s, sheet);
        (all.iter().filter(|g| g.kinds().contains(&"Ellipse")).count(), all.iter().filter(|g| !g.segments().is_empty()).count())
    };
    assert_eq!(count(&s, &sheet), (2, 1), "two circles and the tangent");
    // The radii together reach past the other centre: the circles cross.
    set(&mut s, id, "Controls.Row_1.Y", "Width*0.9");
    let sheet = SheetRef::Shape(at(&s, id));
    assert_eq!(count(&s, &sheet), (2, 0), "both circles, no tangent");
}

// ---- Projection symbol (block 4) -----------------------------------------------------------

/// The circles and the cone of the projection symbol, in shares of the shape's width: each run of two half arcs is a circle, the run of five rows the cone.
fn projection(s: &Session, id: u32) -> (Vec<f64>, Vec<(f64, f64)>) {
    let mut centres = Vec::new();
    let mut cone = Vec::new();
    for (sheet, _) in parts(s, id) {
        let width = cell(s, &sheet, "Width");
        let height = cell(s, &sheet, "Height");
        for g in shown(s, &sheet) {
            for run in runs(&g.rows) {
                if run.len() == 3 && run[1].0 == "EllipticalArcTo" && run[2].0 == "EllipticalArcTo" {
                    centres.push((run[0].1 + run[1].1) * 0.5 / width);
                } else if run.len() == 5 {
                    // The cone seen from the side: each corner as (share of the width, share of the height).
                    cone = run.iter().take(4).map(|r| (r.1 / width, r.2 / height)).collect();
                }
            }
        }
    }
    (centres, cone)
}

/// The width in shares of the box of the cone's left and right ends.
fn cone_ends(cone: &[(f64, f64)]) -> (f64, f64, f64, f64) {
    let left = cone.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
    let right = cone.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max);
    let span = |x: f64| {
        let ys: Vec<f64> = cone.iter().filter(|p| (p.0 - x).abs() < EPS).map(|p| p.1).collect();
        ys.iter().copied().fold(f64::NEG_INFINITY, f64::max) - ys.iter().copied().fold(f64::INFINITY, f64::min)
    };
    (left, right, span(left), span(right))
}

#[test]
fn the_projection_symbol_puts_its_end_view_on_the_side_of_its_angle() {
    let mut s = blank_session();
    let id = drop_master(&mut s, "title-blocks.projection-symbol");
    // First angle: the cone on the left with its small end outward, its end view on the right.
    let (centres, cone) = projection(&s, id);
    assert_eq!(centres.len(), 2, "two concentric circles: {centres:?}");
    assert!(centres.iter().all(|x| *x > 0.55), "first angle: the circles stand right of the cone: {centres:?}");
    let (left, right, small, large) = cone_ends(&cone);
    assert!(right < 0.5 && left < right && small < large, "{cone:?}");
    run(&mut s, "shape.run_action", json!({ "id": id, "row": "N3rdAngleProjection" }));
    // Third angle: the end view on the left, the cone on the right, its small end towards the circles.
    let (centres, cone) = projection(&s, id);
    assert_eq!(centres.len(), 2, "{centres:?}");
    assert!(centres.iter().all(|x| *x < 0.45), "third angle: the circles stand left of the cone: {centres:?}");
    let (left, _, small, large) = cone_ends(&cone);
    assert!(left > 0.5 && small < large, "{cone:?}");
}

// ---- Logic gate 1 -------------------------------------------------

/// The x, as a share of the width, of the circle through `(x0, top)`, `(x0 + sag, middle)` and `(x0, bottom)` at the height `y`, all as shares; `ratio` is the height of the box over its width.
fn rear(x0: f64, sag: f64, half: f64, y: f64, ratio: f64) -> f64 {
    let a = half * ratio;
    let radius = (a * a + sag * sag) / (2.0 * sag);
    let v = (y - 0.5) * ratio;
    x0 + (radius * radius - v * v).sqrt() - (radius - sag)
}

/// The input leads shown: each level line that starts on the left edge, as `(height share, far end as a share of the width)`.
fn input_leads(s: &Session, id: u32) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    for (sheet, _) in parts(s, id) {
        let (width, height) = (cell(s, &sheet, "Width"), cell(s, &sheet, "Height"));
        for (a, b) in shown(s, &sheet).iter().flat_map(|g| g.segments()) {
            if a.0.abs() < EPS && (a.1 - b.1).abs() < EPS && b.0 < width * 0.5 {
                out.push((a.1 / height, b.0 / width));
            }
        }
    }
    out
}

#[test]
fn the_input_leads_of_logic_gate_1_reach_the_edge_of_the_gate_it_draws() {
    let mut s = blank_session();
    let id = drop_master(&mut s, "ee-analog-digital-logic.logic-gate-1");
    let sheet = SheetRef::Shape(at(&s, id));
    let ratio = cell(&s, &sheet, "Height") / cell(&s, &sheet, "Width");
    // The rear edge: straight at 0.25 of the width for AND; the arc from (0.25, 0.88) to (0.25, 0.12) that bulges 0.09 for OR; XOR's second arc is 0.05 before it.
    for (kind, edge) in [("AND", None), ("OR", Some(0.25)), ("NOR", Some(0.25)), ("XOR", Some(0.2)), ("XNOR", Some(0.2))] {
        set(&mut s, id, "Prop.Type", &format!("\"{kind}\""));
        let leads = input_leads(&s, id);
        assert_eq!(leads.len(), 2, "{kind}: two inputs: {leads:?}");
        for (y, x) in leads {
            let want = edge.map_or(0.25, |x0| rear(x0, 0.09, 0.38, y, ratio));
            assert!((x - want).abs() < 1.0e-6, "{kind}: the lead at {y} ends at {x}, the edge is at {want}");
        }
    }
}

// ---- Multicell battery with taps ------------------------------------------

#[test]
fn the_taps_of_the_multicell_battery_start_on_its_line() {
    let mut s = blank_session();
    let id = drop_master(&mut s, "ee-fundamental-items.multicell-battery-with-taps");
    let mut level = Vec::new();
    let mut taps = Vec::new();
    for (sheet, _) in parts(&s, id) {
        let height = cell(&s, &sheet, "Height");
        for (a, b) in shown(&s, &sheet).iter().flat_map(|g| g.segments()) {
            let on_line = |p: (f64, f64)| (p.1 - height * 0.5).abs() < EPS;
            if (a.1 - b.1).abs() < EPS && on_line(a) {
                level.push((a.0.min(b.0), a.0.max(b.0)));
            } else if (a.0 - b.0).abs() < EPS && on_line(a) && b.1 < height * 0.5 {
                taps.push(a.0);
            }
        }
    }
    assert_eq!(taps.len(), 2, "two taps: {taps:?}");
    for x in taps {
        assert!(level.iter().any(|(from, to)| *from + EPS < x && x < *to - EPS), "the tap at {x} starts in a gap of {level:?}");
    }
}

// ---- Parked outputs ---------------------------------

#[test]
fn the_connection_points_of_unused_outputs_stand_on_the_first_one() {
    for master in ["function-generator", "converter"] {
        let mut s = blank_session();
        let id = drop_master(&mut s, &format!("ee-analog-digital-logic.{master}"));
        let sheet = SheetRef::Shape(at(&s, id));
        let height = cell(&s, &sheet, "Height");
        // One output on drop stands at the middle, as the other five parked points do (M7).
        let parked = points(&s, &sheet);
        assert!(parked.len() >= 6, "{master} on drop: {} connection points, fewer than the six outputs: {parked:?}", parked.len());
        for (_, y) in parked.into_iter().take(6) {
            assert!((y / height - 0.5).abs() < EPS, "{master} on drop: {y} of {height}");
        }
        set(&mut s, id, "Prop.Output", "\"2\"");
        let sheet = SheetRef::Shape(at(&s, id));
        let parked = points(&s, &sheet);
        assert!(parked.len() >= 6, "{master}: {} connection points, fewer than the six outputs: {parked:?}", parked.len());
        let out: Vec<f64> = parked.into_iter().take(6).map(|(_, y)| y / height).collect();
        assert!((out[0] - 0.7).abs() < EPS && (out[1] - 0.2).abs() < EPS, "{master}: the two outputs in use: {out:?}");
        for y in &out[2..] {
            assert!((y - out[0]).abs() < EPS, "{master}: an unused output stands on the first: {out:?}");
        }
    }
}
