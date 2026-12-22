//! The look of DiaCraft's own masters (blocks, graphs, network, software, wireframes). Each test drops one master through the public commands, sets what a person would set
//! (a control handle, a size, a Shape Data row, a right-click row) and reads the cells and the `Geometry` the drawing is painted from. Every length is in inches, in the shape's frame.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, Shape, ShapeRef, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::shown_text_view;
use serde_json::json;

use crate::run;

const EPS: f64 = 1.0e-6;
const MM: f64 = 1.0 / 25.4;

const PLAYERS: [&str; 4] = [
    "wireframe-web-media.audio-player",
    "wireframe-web-media.video-player",
    "wireframe-mobile-media.audio-player",
    "wireframe-mobile-media.video-player",
];

/// A row of a `Geometry` section, in the dropped shape's frame (`c` and `d` are the arc's angle and ratio).
#[derive(Clone, Debug)]
pub(crate) struct Row {
    pub(crate) kind: String,
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) a: f64,
    pub(crate) b: f64,
    pub(crate) d: f64,
}

#[derive(Clone, Debug)]
pub(crate) struct Section {
    pub(crate) hidden: bool,
    pub(crate) no_fill: bool,
    pub(crate) no_line: bool,
    pub(crate) rows: Vec<Row>,
}

/// The shape or one of its members: where its frame starts, how large it is, its text and its sections.
#[derive(Clone, Debug)]
pub(crate) struct Part {
    pub(crate) at: ShapeRef,
    pub(crate) origin: (f64, f64),
    pub(crate) width: f64,
    pub(crate) height: f64,
    pub(crate) text: String,
    pub(crate) sections: Vec<Section>,
}

impl Section {
    pub(crate) fn points(&self) -> Vec<(f64, f64)> {
        self.rows.iter().map(|r| (r.x, r.y)).collect()
    }

    pub(crate) fn has_arc(&self) -> bool {
        self.rows.iter().any(|r| r.kind == "EllipticalArcTo")
    }

    /// The least and the most of the section's places, the arcs' through points included.
    pub(crate) fn bounds(&self) -> (f64, f64, f64, f64) {
        let mut b = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for r in &self.rows {
            let through = (r.kind == "EllipticalArcTo").then_some((r.a, r.b));
            for (x, y) in [Some((r.x, r.y)), through].into_iter().flatten() {
                b = (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y));
            }
        }
        b
    }
}

pub(crate) fn session() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "metric" }));
    s
}

pub(crate) fn doc(s: &Session) -> &Document {
    s.document().unwrap()
}

pub(crate) fn drop_master(s: &mut Session, master: &str) -> u32 {
    let answer = run(s, "shape.drop", json!({ "master": master, "page": 1, "x": 4.0, "y": 5.0 }));
    u32::try_from(answer["id"].as_u64().unwrap_or_else(|| panic!("{master}: {answer}"))).unwrap()
}

pub(crate) fn set(s: &mut Session, id: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({ "id": id, "cell": cell, "formula": formula }));
}

/// A size given as a person would give it, with the aspect lock off first where the master has one.
pub(crate) fn resize(s: &mut Session, id: u32, width: f64, height: f64) {
    set(s, id, "LockAspect", "0");
    run(s, "shape.size", json!({ "ids": [id], "width": width, "height": height }));
}

pub(crate) fn at(s: &Session, id: u32) -> ShapeRef {
    doc(s).find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"))
}

/// A cell's number; a truth value reads as 1 or 0.
pub(crate) fn read(s: &Session, sheet: &SheetRef, addr: &CellAddr) -> Option<f64> {
    let res = Resolver::new(doc(s));
    let value = res.resolve(sheet, addr)?.value.cell?.value.clone()?;
    match value.text().to_ascii_uppercase().as_str() {
        "TRUE" => Some(1.0),
        "FALSE" => Some(0.0),
        _ => value.number(),
    }
}

pub(crate) fn cell(s: &Session, sheet: &SheetRef, name: &str) -> f64 {
    read(s, sheet, &CellAddr::direct(name)).unwrap_or_else(|| panic!("no number in {name}"))
}

/// A cell of the dropped shape: a direct cell, or the `Value` of a `User` row (`User.Name`).
pub(crate) fn group_cell(s: &Session, id: u32, name: &str) -> f64 {
    let sheet = SheetRef::Shape(at(s, id));
    match name.strip_prefix("User.") {
        Some(row) => read(s, &sheet, &CellAddr::in_row("User", None, RowKey::name(row), "Value")).unwrap_or_else(|| panic!("no number in {name}")),
        None => cell(s, &sheet, name),
    }
}

pub(crate) fn sections(s: &Session, sheet: &SheetRef, origin: (f64, f64)) -> Vec<Section> {
    let res = Resolver::new(doc(s));
    let keys = res.effective_sections(sheet, "Geometry").unwrap_or_default();
    keys.iter()
        .map(|key| {
            let flag = |name: &str| read(s, sheet, &CellAddr::in_section("Geometry", key.ix, name)).unwrap_or(0.0) != 0.0;
            let rows = res
                .effective_rows(sheet, key)
                .unwrap_or_default()
                .iter()
                .map(|row| {
                    let n = |name: &str| read(s, sheet, &CellAddr::in_row("Geometry", key.ix, row.key.clone(), name)).unwrap_or(0.0);
                    let kind = row.row_type.as_deref().unwrap_or("").to_owned();
                    let through = if kind == "EllipticalArcTo" { origin } else { (0.0, 0.0) };
                    Row { x: n("X") + origin.0, y: n("Y") + origin.1, a: n("A") + through.0, b: n("B") + through.1, d: n("D"), kind }
                })
                .collect();
            Section { hidden: flag("NoShow"), no_fill: flag("NoFill"), no_line: flag("NoLine"), rows }
        })
        .collect()
}

/// The shape `id` and its members, in drawing order.
pub(crate) fn parts(s: &Session, id: u32) -> Vec<Part> {
    let top = at(s, id);
    let mut refs = vec![(top.clone(), (0.0, 0.0))];
    let shape: &Shape = doc(s).shape(&top).unwrap();
    for n in 0..shape.children.len() {
        let child = top.child(u32::try_from(n).unwrap());
        let sheet = SheetRef::Shape(child.clone());
        let origin = (cell(s, &sheet, "PinX") - cell(s, &sheet, "LocPinX"), cell(s, &sheet, "PinY") - cell(s, &sheet, "LocPinY"));
        refs.push((child, origin));
    }
    refs.into_iter()
        .map(|(r, origin)| {
            let sheet = SheetRef::Shape(r.clone());
            let shape: &Shape = doc(s).shape(&r).unwrap();
            Part {
                origin,
                width: cell(s, &sheet, "Width"),
                height: cell(s, &sheet, "Height"),
                text: shown_text_view(doc(s), 1, shape.id).map(|v| v.chars).unwrap_or_default(),
                sections: sections(s, &sheet, origin),
                at: r,
            }
        })
        .collect()
}

pub(crate) fn all_sections(s: &Session, id: u32) -> Vec<Section> {
    parts(s, id).into_iter().flat_map(|p| p.sections).collect()
}

/// Each run of each section, from a `MoveTo` to the next, as a section of its own.
pub(crate) fn runs(sections: &[Section]) -> Vec<Section> {
    sections
        .iter()
        .flat_map(|g| {
            let starts: Vec<usize> = g.rows.iter().enumerate().filter(|(_, r)| r.kind == "MoveTo").map(|(n, _)| n).collect();
            starts
                .iter()
                .enumerate()
                .map(|(i, from)| Section { rows: g.rows[*from..starts.get(i + 1).copied().unwrap_or(g.rows.len())].to_vec(), ..g.clone() })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Whether the even-odd rule paints `p`: the filled sections that show, as one path.
fn painted(s: &Session, id: u32, p: (f64, f64)) -> bool {
    let mut inside = false;
    for section in all_sections(s, id).iter().filter(|g| !g.hidden && !g.no_fill) {
        let points = section.points();
        for w in points.windows(2) {
            let (a, b) = (w[0], w[1]);
            if (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (p.1 - a.1) / (b.1 - a.1) * (b.0 - a.0) {
                inside = !inside;
            }
        }
    }
    inside
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < EPS
}

// ---- Quad Arrow Box (block 12) -------------------------------------------------------------

/// Whether the segments `a`-`b` and `c`-`d` cross each other in their insides.
fn cross(a: (f64, f64), b: (f64, f64), c: (f64, f64), d: (f64, f64)) -> bool {
    let side = |o: (f64, f64), p: (f64, f64), q: (f64, f64)| (p.0 - o.0) * (q.1 - o.1) - (p.1 - o.1) * (q.0 - o.0);
    side(a, b, c) * side(a, b, d) < -1.0e-12 && side(c, d, a) * side(c, d, b) < -1.0e-12
}

fn crossings(s: &Session, id: u32) -> usize {
    let outline = all_sections(s, id);
    let points = outline[0].points();
    let edges: Vec<_> = points.windows(2).map(|w| (w[0], w[1])).collect();
    let mut found = 0;
    for (i, first) in edges.iter().enumerate() {
        for second in &edges[i + 1..] {
            found += usize::from(cross(first.0, first.1, second.0, second.1));
        }
    }
    found
}

#[test]
fn the_heads_of_the_quad_arrow_box_never_cross() {
    let mut s = session();
    let id = drop_master(&mut s, "blocks.quad-arrow-box");
    assert_eq!(crossings(&s, id), 0);
    // On drop the head's half width is where the handle puts it (M8), not clamped.
    let (width, hx) = (
        group_cell(&s, id, "Width"),
        read(&s, &SheetRef::Shape(at(&s, id)), &CellAddr::in_row("Control", None, RowKey::name("Row_1"), "X")).unwrap(),
    );
    assert!(close(group_cell(&s, id, "User.Head"), width * 0.5 - hx), "on drop");
    // A head pulled wide and long on a square box.
    set(&mut s, id, "Controls.Row_1.X", "Width*0.05");
    set(&mut s, id, "Controls.Row_1.Y", "Height*0.75");
    assert_eq!(crossings(&s, id), 0, "wide and long heads on a square box");
    // A tall box: the head length must also fit the width, on which the side heads lie.
    let mut s = session();
    let id = drop_master(&mut s, "blocks.quad-arrow-box");
    resize(&mut s, id, 1.0, 5.0);
    set(&mut s, id, "Controls.Row_1.Y", "Height*0.55");
    assert_eq!(crossings(&s, id), 0, "long heads on a tall box");
}

// ---- Raised elbows (blocks 16 to 19) -------------------------------------------------

/// The shown page-side of the line a right-click row hides.
fn opened_side(master: &str, label: &str) -> &'static str {
    let mut s = session();
    let id = drop_master(&mut s, master);
    let before = all_sections(&s, id);
    let items = run(&mut s, "shape.actions", json!({ "id": id }));
    let row = items["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["label"].as_str() == Some(label))
        .unwrap_or_else(|| panic!("{master}: no row {label}: {items}"))["row"]
        .clone();
    run(&mut s, "shape.run_action", json!({ "id": id, "row": row }));
    let after = all_sections(&s, id);
    let hidden: Vec<&Section> = before.iter().zip(&after).filter(|(b, a)| !b.hidden && a.hidden).map(|(_, a)| a).collect();
    assert_eq!(hidden.len(), 1, "{master} {label}: one end opens");
    let sheet = SheetRef::Shape(at(&s, id));
    let (pin, loc, angle) = (
        (cell(&s, &sheet, "PinX"), cell(&s, &sheet, "PinY")),
        (cell(&s, &sheet, "LocPinX"), cell(&s, &sheet, "LocPinY")),
        read(&s, &sheet, &CellAddr::direct("Angle")).unwrap_or(0.0),
    );
    let (half_w, half_h) = (cell(&s, &sheet, "Width") / 2.0, cell(&s, &sheet, "Height") / 2.0);
    let page: Vec<(f64, f64)> = hidden[0]
        .points()
        .iter()
        .map(|&(x, y)| {
            let (dx, dy) = (x - loc.0, y - loc.1);
            (pin.0 + dx * angle.cos() - dy * angle.sin(), pin.1 + dx * angle.sin() + dy * angle.cos())
        })
        .collect();
    let on = |at: f64, f: fn(&(f64, f64)) -> f64| page.iter().all(|p| (f(p) - at).abs() < 1.0e-4);
    let x: fn(&(f64, f64)) -> f64 = |p| p.0;
    let y: fn(&(f64, f64)) -> f64 = |p| p.1;
    if on(pin.1 - half_h, y) {
        "Bottom"
    } else if on(pin.1 + half_h, y) {
        "Top"
    } else if on(pin.0 - half_w, x) {
        "Left"
    } else if on(pin.0 + half_w, x) {
        "Right"
    } else {
        panic!("{master} {label}: the end is on no side of the box: {page:?}")
    }
}

#[test]
fn the_second_raised_elbow_opens_the_end_each_row_names() {
    for label in ["Open Left End", "Open Bottom End"] {
        let side = opened_side("blocks-raised.elbow-2", label);
        assert!(label.contains(side), "{label} opened the {side} end");
    }
}

#[test]
fn the_third_and_fourth_raised_elbows_open_the_end_each_row_names() {
    let mut wrong = Vec::new();
    for (master, rows) in
        [("blocks-raised.elbow-3", ["Open Top End", "Open Right End"]), ("blocks-raised.elbow-4", ["Open Top End", "Open Left End"])]
    {
        for label in rows {
            let side = opened_side(master, label);
            if !label.contains(side) {
                wrong.push(format!("{master}: {label} opened the {side} end"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn the_first_raised_elbow_opens_the_end_each_row_names() {
    for label in ["Open Bottom End", "Open Right End"] {
        let side = opened_side("blocks-raised.elbow-1", label);
        assert!(label.contains(side), "{label} opened the {side} end");
    }
}

/// Whether `p` is inside the polygon of a section.
fn inside(section: &Section, p: (f64, f64)) -> bool {
    let points = section.points();
    let mut odd = false;
    for w in points.windows(2) {
        let (a, b) = (w[0], w[1]);
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (p.1 - a.1) / (b.1 - a.1) * (b.0 - a.0) {
            odd = !odd;
        }
    }
    odd
}

/// Elbows 2 to 4 stand their words on an arm. Elbow 1 is left out: its observed text pin (M6) falls in the cut-out of our own figure of it (M18).
#[test]
fn the_words_of_the_raised_elbows_stand_on_an_arm() {
    let mut off = Vec::new();
    for master in ["blocks-raised.elbow-2", "blocks-raised.elbow-3", "blocks-raised.elbow-4"] {
        let mut s = session();
        let id = drop_master(&mut s, master);
        let face = all_sections(&s, id).into_iter().find(|g| !g.no_fill && g.rows.len() == 7).expect("the face is a six-cornered fill");
        let pin = (group_cell(&s, id, "TxtPinX"), group_cell(&s, id, "TxtPinY"));
        if !inside(&face, pin) {
            off.push(format!("{master}: the pin {pin:?} is off the face {:?}", face.points()));
        }
    }
    assert!(off.is_empty(), "{off:?}");
}

// ---- Raised shadows and perspective faces -------------------------------------

/// The way an edge of an anticlockwise outline faces.
fn normal(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    (b.1 - a.1, a.0 - b.0)
}

#[test]
fn a_raised_shadow_shows_on_the_drawn_edges_that_face_away_from_the_light() {
    let mut wrong = Vec::new();
    for master in [
        "blocks-raised.left-arrow",
        "blocks-raised.right-arrow",
        "blocks-raised.left-right-arrow",
        "blocks-raised.up-arrow",
        "blocks-raised.elbow-1",
        "blocks-raised.elbow-4",
    ] {
        for size in [None, Some((4.0, 1.0)), Some((1.0, 3.0))] {
            let mut s = session();
            let id = drop_master(&mut s, master);
            if let Some((w, h)) = size {
                resize(&mut s, id, w, h);
            }
            let quads: Vec<Section> = all_sections(&s, id).into_iter().filter(|g| !g.no_fill && g.no_line && g.rows.len() == 5).collect();
            assert!(!quads.is_empty(), "{master}");
            for quad in quads {
                let p = quad.points();
                let (a, b) = (p[0], p[1]);
                let shadow = (p[2].0 - b.0, p[2].1 - b.1);
                let n = normal(a, b);
                let dot = n.0 * shadow.0 + n.1 * shadow.1;
                if dot.abs() > 1.0e-9 && quad.hidden != (dot < 0.0) {
                    wrong.push(format!("{master} {size:?}: edge {a:?}-{b:?} dot {dot}, hidden {}", quad.hidden));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn a_face_in_perspective_shows_while_its_drawn_edge_faces_the_vanishing_point() {
    let mut wrong = Vec::new();
    let handles = [None, Some(("6.2 in", "2.25 in")), Some(("-1 in", "-0.5 in")), Some(("Width*1.2", "Height*0.9"))];
    for master in ["blocks-perspective.arrow-right", "blocks-perspective.arrow-left", "blocks-perspective.left-right-arrow"] {
        for size in [None, Some((4.0, 1.0)), Some((1.5, 3.0))] {
            for handle in handles {
                let mut s = session();
                let id = drop_master(&mut s, master);
                if let Some((w, h)) = size {
                    resize(&mut s, id, w, h);
                }
                if let Some((x, y)) = handle {
                    set(&mut s, id, "Controls.Row_1.X", x);
                    set(&mut s, id, "Controls.Row_1.Y", y);
                }
                let vanish = (group_cell(&s, id, "User.VanishX"), group_cell(&s, id, "User.VanishY"));
                let faces: Vec<Section> = all_sections(&s, id).into_iter().filter(|g| !g.no_fill && g.rows.len() == 5).collect();
                assert!(!faces.is_empty(), "{master}");
                for face in faces {
                    let p = face.points();
                    let (a, b) = (p[0], p[1]);
                    let n = normal(a, b);
                    let dot = n.0 * (vanish.0 - (a.0 + b.0) / 2.0) + n.1 * (vanish.1 - (a.1 + b.1) / 2.0);
                    if dot.abs() > 1.0e-9 && face.hidden != (dot < 0.0) {
                        wrong.push(format!("{master} {size:?} {handle:?}: edge {a:?}-{b:?} dot {dot}, hidden {}", face.hidden));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong, the first:\n{}", wrong.len(), wrong.iter().take(12).cloned().collect::<Vec<_>>().join("\n"));
}

// ---- Pie slice and arc ------------------------------------------------------

#[test]
fn the_arc_of_a_wide_pie_ends_on_the_rays_to_its_handles() {
    for master in ["graph-math.pie-slice", "graph-math.pie-arc"] {
        let mut s = session();
        let id = drop_master(&mut s, master);
        let check = |s: &mut Session, id: u32, when: &str| {
            let handles = run(s, "shape.controls", json!({ "id": id }));
            let centre = (group_cell(s, id, "Width") / 2.0, group_cell(s, id, "Height") / 2.0);
            let arc = all_sections(s, id).into_iter().find(|g| !g.hidden && g.has_arc()).expect("an arc shows");
            let n = arc.rows.iter().position(|r| r.kind == "EllipticalArcTo").unwrap();
            let ends = [(arc.rows[n - 1].x, arc.rows[n - 1].y), (arc.rows[n].x, arc.rows[n].y)];
            for (end, at) in ends.iter().zip([1, 2]) {
                let handle = &handles["handles"][at];
                let h = (handle["local_x"].as_f64().unwrap() - centre.0, handle["local_y"].as_f64().unwrap() - centre.1);
                let e = (end.0 - centre.0, end.1 - centre.1);
                let sine = (h.0 * e.1 - h.1 * e.0) / (h.0.hypot(h.1) * e.0.hypot(e.1));
                assert!(sine.abs() < 1.0e-4 && h.0 * e.0 + h.1 * e.1 > 0.0, "{master} {when}: end {at} {e:?} is not on the ray to {h:?}");
            }
        };
        check(&mut s, id, "on drop");
        resize(&mut s, id, 3.0, 1.2);
        check(&mut s, id, "made wide");
        run(&mut s, "shape.move_control", json!({ "id": id, "row": 2, "dx": -0.9, "dy": 0.2 }));
        check(&mut s, id, "end handle dragged");
    }
}

// ---- Network masters ---------------------------------------------------------------------------------------------------------

#[test]
fn the_side_panels_of_the_cabinet_do_not_overlap_its_base_and_top() {
    let mut s = session();
    let id = drop_master(&mut s, "rack-equipment.cabinet");
    let (width, height) = (group_cell(&s, id, "Width"), group_cell(&s, id, "Height"));
    let (panel, base, top) = (group_cell(&s, id, "User.PanelThickness"), group_cell(&s, id, "User.BaseHeight"), group_cell(&s, id, "User.TopHeight"));
    for corner in
        [(panel / 2.0, base / 2.0), (width - panel / 2.0, base / 2.0), (panel / 2.0, height - top / 2.0), (width - panel / 2.0, height - top / 2.0)]
    {
        assert!(painted(&s, id, corner), "the corner {corner:?} is not painted");
    }
    // No two filled parts overlap: where they did, even-odd would cut a hole.
    let boxes: Vec<_> = all_sections(&s, id).iter().filter(|g| !g.no_fill && !g.hidden).map(Section::bounds).collect();
    for (i, a) in boxes.iter().enumerate() {
        for b in &boxes[i + 1..] {
            let shared = ((a.2.min(b.2) - a.0.max(b.0)).max(0.0)) * ((a.3.min(b.3) - a.1.max(b.1)).max(0.0));
            assert!(shared < 1.0e-9, "{a:?} and {b:?} share {shared}");
        }
    }
}

#[test]
fn the_badge_plate_of_a_server_tower_is_painted_over_the_tower() {
    // The frame of the picture, as shares of the box: the whole picture's frame of a 2-D file, and the front of the 3-D block.
    for (master, (x0, x1)) in [("servers.web-server", (0.04, 0.96)), ("servers-3d.web-server", (0.0672, 0.7728))] {
        let mut s = session();
        let id = drop_master(&mut s, master);
        let (width, height) = (group_cell(&s, id, "Width"), group_cell(&s, id, "Height"));
        let place = |u: f64, v: f64| ((x0 + u * (x1 - x0)) * width, (x0 + v * (x1 - x0)) * height);
        // In both the tower and the plate, in the plate alone, in the tower alone.
        for (u, v) in [(0.6, 0.3), (0.82, 0.3), (0.3, 0.5)] {
            assert!(painted(&s, id, place(u, v)), "{master}: ({u}, {v}) is not painted");
        }
        // The plate keeps its edge inside the tower.
        let (left, from, to) = (place(0.46, 0.06).0, place(0.46, 0.06).1, place(0.46, 0.50).1);
        let edge = all_sections(&s, id).iter().filter(|g| !g.no_line && !g.hidden).any(|g| {
            g.points()
                .windows(2)
                .any(|w| close(w[0].0, left) && close(w[1].0, left) && close(w[0].1.min(w[1].1), from) && close(w[0].1.max(w[1].1), to))
        });
        assert!(edge, "{master}: the plate's left edge is not drawn");
    }
}

#[test]
fn a_rack_server_front_keeps_the_proportions_of_its_glyph() {
    for master in ["rack-servers.web-server", "rack-servers-3d.web-server"] {
        let mut s = session();
        let id = drop_master(&mut s, master);
        // The two filled rectangles are the rack's face and the badge's plate; the face is the wider.
        let face = all_sections(&s, id)
            .iter()
            .filter(|g| !g.no_fill && g.rows.len() == 5 && g.rows.windows(2).all(|w| close(w[0].x, w[1].x) || close(w[0].y, w[1].y)))
            .map(Section::bounds)
            .max_by(|a, b| (a.2 - a.0).total_cmp(&(b.2 - b.0)))
            .expect("a face");
        let ratio = (face.2 - face.0) / (face.3 - face.1);
        assert!((ratio - 1.2 / 0.35).abs() < 0.01, "{master}: the face is {ratio} wide for 1 high");
    }
}

#[test]
fn the_arcs_of_the_modem_lie_on_their_ellipses_after_a_resize() {
    for master in ["network.modem", "network-3d.modem"] {
        for (w, h) in [(3.0, 0.8), (1.2, 2.4)] {
            let mut s = session();
            let id = drop_master(&mut s, master);
            resize(&mut s, id, w, h);
            let mut arcs = 0;
            for section in all_sections(&s, id) {
                for pair in section.rows.windows(2) {
                    let (from, row) = (&pair[0], &pair[1]);
                    if row.kind != "EllipticalArcTo" || !close(from.y, row.y) || !close(row.a, (from.x + row.x) / 2.0) {
                        continue;
                    }
                    let (rx, ry) = ((from.x - row.x).abs() / 2.0, (row.b - from.y).abs());
                    arcs += 1;
                    assert!((row.d - rx / ry).abs() < 1.0e-3 * (rx / ry), "{master} {w} x {h}: ratio {} for {rx} by {ry}", row.d);
                }
            }
            assert!(arcs >= 10, "{master}: only {arcs} half arcs");
        }
    }
}

#[test]
fn an_arm_of_the_ring_network_starts_on_the_ring_it_draws() {
    for master in ["network.ring-network", "network-3d.ring-network"] {
        let mut s = session();
        let id = drop_master(&mut s, master);
        // An arm is a run of its own: one move and one line. (The strokes of one kind share a section.) On drop every arm lies folded.
        let arms = |s: &Session| -> Vec<((f64, f64), (f64, f64))> {
            runs(&all_sections(s, id))
                .iter()
                .filter(|r| r.rows.len() == 2 && r.rows[1].kind == "LineTo")
                .map(|r| ((r.rows[0].x, r.rows[0].y), (r.rows[1].x, r.rows[1].y)))
                .filter(|(a, b)| (a.0 - b.0).hypot(a.1 - b.1) > EPS)
                .collect()
        };
        assert_eq!(arms(&s).len(), 0, "{master}: folded on drop");
        run(&mut s, "shape.move_control", json!({ "id": id, "row": 0, "dx": 0.9, "dy": 0.9 }));
        let drawn = arms(&s);
        assert_eq!(drawn.len(), 1, "{master}");
        let ring = runs(&all_sections(&s, id)).into_iter().find(Section::has_arc).expect("the ring");
        let (x0, y0, x1, y1) = ring.bounds();
        let (cx, cy, rx, ry) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0, (x1 - x0) / 2.0, (y1 - y0) / 2.0);
        let (from, to) = drawn[0];
        let on = ((from.0 - cx) / rx).powi(2) + ((from.1 - cy) / ry).powi(2);
        assert!((on - 1.0).abs() < 1.0e-4, "{master}: the arm starts at {from:?}, not on the ring of {rx} by {ry} about ({cx}, {cy})");
        let angle = |p: (f64, f64)| ((p.1 - cy) / ry).atan2((p.0 - cx) / rx);
        assert!((angle(from) - angle(to)).abs() < 1.0e-4, "{master}: the arm leaves the ring towards its handle");
    }
}

// ---- The software pictograms --------------------------------------------------------------------------------------------------

/// The depth of the top ellipse of a cylinder as a share of the height of its box: from the figure's body (a straight side, an arc, a side and an arc).
fn cylinder_depth(master: &str) -> f64 {
    let mut s = session();
    let id = drop_master(&mut s, master);
    let body = all_sections(&s, id)
        .into_iter()
        .find(|g| {
            let kinds: Vec<&str> = g.rows.iter().map(|r| r.kind.as_str()).collect();
            kinds == ["MoveTo", "LineTo", "EllipticalArcTo", "LineTo", "EllipticalArcTo", "LineTo"]
        })
        .unwrap_or_else(|| panic!("{master}: no cylinder"));
    let (top, y0, y1) = (body.rows[0].y, body.rows[2].b, body.rows[4].b);
    2.0 * (y1 - top) / (y1 - y0)
}

#[test]
fn the_cylinder_of_the_database_pictogram_is_as_deep_as_a_share_of_its_own_box() {
    let depth = cylinder_depth("web-site-map.database");
    assert!((depth - 0.24).abs() < 1.0e-4, "{depth}");
    // A cylinder over the whole box has depth 0.3.
    let whole = cylinder_depth("enterprise-application.datastore");
    assert!((whole - 0.3).abs() < 1.0e-4, "{whole}");
}

// ---- Wireframes ---------------------------------------------------------------------------------------------------------------

#[test]
fn the_hidden_tabs_of_the_double_tab_bar_draw_nothing_outside_the_bar() {
    for count in [None, Some("1"), Some("3"), Some("10")] {
        let mut s = session();
        let id = drop_master(&mut s, "wireframe-web-navigation.double-tab-navigation-bar");
        if let Some(n) = count {
            set(&mut s, id, "Prop.ButtonCount", &format!("\"{n}\""));
        }
        let width = group_cell(&s, id, "Width");
        for section in all_sections(&s, id).iter().filter(|g| !g.hidden) {
            let (x0, _, x1, _) = section.bounds();
            assert!(x0 > -EPS && x1 < width + EPS, "count {count:?}: {x0} to {x1} outside 0 to {width}");
        }
    }
}

#[test]
fn a_player_draws_its_knob_at_the_end_of_the_progress_fill() {
    for master in PLAYERS {
        let mut s = session();
        let id = drop_master(&mut s, master);
        for wide in [None, Some(6.0)] {
            if let Some(w) = wide {
                let height = group_cell(&s, id, "Height");
                resize(&mut s, id, w, height);
            }
            let members = parts(&s, id);
            // The track and the fill are the parts 0.8 mm high.
            let mut bars: Vec<&Part> = members.iter().filter(|p| close(p.height, 0.8 * MM)).collect();
            assert_eq!(bars.len(), 2, "{master}: the track and the fill");
            bars.sort_by(|a, b| a.sections[0].bounds().2.total_cmp(&b.sections[0].bounds().2));
            let (fill, track) = (bars[0].sections[0].bounds(), bars[1].sections[0].bounds());
            assert!(close(fill.0, track.0), "{master}: the fill starts with the track");
            assert!((fill.2 - fill.0 - (track.2 - track.0) * 0.35).abs() < 1.0e-5, "{master}: 35% of the track");
            // The knob: a disc larger than the track is high, on the track's end of the fill.
            let knob = members
                .iter()
                .find(|p| {
                    p.width > 0.8 * MM
                        && p.width < 4.0 * MM
                        && close(p.width, p.height)
                        && p.sections.iter().any(|g| g.rows.iter().any(|r| r.kind == "Ellipse"))
                })
                .unwrap_or_else(|| panic!("{master}: no knob"));
            let centre = (knob.origin.0 + knob.width / 2.0, knob.origin.1 + knob.height / 2.0);
            assert!(
                (centre.0 - fill.2).abs() < 1.0e-5 && (centre.1 - (track.1 + track.3) / 2.0).abs() < 1.0e-5,
                "{master}: knob {centre:?}, fill ends {}",
                fill.2
            );
        }
    }
}

#[test]
fn the_label_inside_a_form_entry_stands_before_its_value_and_over_the_field() {
    for master in ["wireframe-web-text-and-annotations.form-entry", "wireframe-mobile-text-and-annotations.form-entry"] {
        let mut s = session();
        let id = drop_master(&mut s, master);
        for (style, inside) in [("2", true), ("1", false), ("0", false)] {
            set(&mut s, id, "User.Style", style);
            let members = parts(&s, id);
            let value = members.iter().position(|p| p.text == "Value").unwrap();
            let label = members.iter().position(|p| !p.text.is_empty() && p.text != "Value").unwrap();
            let sheet = SheetRef::Shape(members[value].at.clone());
            let margin = cell(&s, &sheet, "LeftMargin");
            // The words' part is the group's last, so it is painted after the label: inside it, its paper must not hide the label.
            let filled = read(&s, &sheet, &CellAddr::direct("FillPattern")).unwrap_or(1.0) != 0.0;
            if inside {
                let words_from = members[value].origin.0 + margin;
                let label_to = members[label].origin.0 + members[label].width;
                assert!(words_from > label_to - EPS, "{master}: the value starts at {words_from}, the label ends at {label_to}");
                assert!(value < label || !filled, "{master}: the field's paper lies over the label");
            } else {
                assert!(close(margin, 5.0 / 72.0), "{master} style {style}: the inset is as before, {margin}");
                assert!(filled, "{master} style {style}: the field keeps its paper");
            }
        }
    }
}
