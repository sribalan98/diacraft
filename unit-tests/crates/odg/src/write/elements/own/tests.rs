use super::save_same::text_rows_same;
use super::*;
use crate::write::{paragraphs, styling};

pub(super) fn sheet(cells: &[(&str, f64)]) -> Sheet {
    let mut s = Sheet::default();
    for (name, v) in cells {
        s.cells.insert(diacraft_doc::CellName::new(name), diacraft_doc::Cell::constant(diacraft_doc::Value::from_number(*v).unwrap()));
    }
    s
}

/// A sheet whose `User` section holds `n` modifier rows `ODFMod0` to `ODFMod{n-1}`, each valued its number, and the value of `changed` is 7.5.
pub(super) fn modifiers(n: usize, changed: Option<usize>) -> Sheet {
    let mut section = diacraft_doc::Section::new("User", None);
    for i in 0..n {
        let mut row = diacraft_doc::Row { name: Some(std::sync::Arc::from(format!("ODFMod{i}"))), ..diacraft_doc::Row::default() };
        let v = if changed == Some(i) { 7.5 } else { i as f64 };
        row.cells.insert(diacraft_doc::CellName::new("Value"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_number(v).unwrap()));
        section.rows.push(std::sync::Arc::new(row));
    }
    let mut s = Sheet::default();
    s.sections.push(std::sync::Arc::new(section));
    s
}

#[test]
fn the_modifiers_of_a_sheet_are_indexed_once_and_each_is_one_look_and_a_step() {
    // A search of the `User` rows for each modifier by a name made for it was quadratic in the rows and charged
    // nothing. Chained sizes: the steps follow the rows (4 times for 4 times the rows), and 20,000 modifiers take well under a second where the
    // search took tens of seconds.
    let mut counts = Vec::new();
    for n in [1_000usize, 4_000, 16_000] {
        let (old, new) = (modifiers(n, None), modifiers(n, Some(n - 1)));
        let mut steps = 0u64;
        assert_eq!(modifier_changes(&old, &new, &mut steps), [(n - 1, 7.5)], "{n}");
        assert!(steps >= 2 * n as u64, "each row of each sheet is a step: {steps}");
        counts.push(steps);
    }
    assert!(counts[1] <= counts[0] * 4 + 8 && counts[2] <= counts[1] * 4 + 8, "{counts:?}");
    let (old, new) = (modifiers(20_000, None), std::sync::Arc::new(modifiers(20_000, Some(19_999))));
    let change = sheet_change(&old, &new, false, &mut 0);
    assert!(matches!(change, SheetChange::Edit { geo: Some(_), .. }), "{change:?}");
    // A modifier that is the same, one the other sheet lacks, and a row that is no modifier are no change.
    let (a, b) = (modifiers(3, None), modifiers(5, None));
    assert!(modifier_changes(&a, &b, &mut 0).is_empty() && modifier_changes(&b, &a, &mut 0).is_empty());
}

/// What a sheet keeps beside its cells, each by itself, is a change the writer does not write, and is refused in words and
/// not left out of the file as the same (the links, the attributes and the elements the model keeps without a cell).
#[test]
fn a_change_of_what_a_sheet_keeps_beside_its_cells_is_refused_in_words() {
    let base = sheet(&[("A", 1.0)]);
    let with = |f: &dyn Fn(&mut Sheet)| {
        let mut s = base.clone();
        f(&mut s);
        std::sync::Arc::new(s)
    };
    let refused = |new: std::sync::Arc<Sheet>, words: &str| match sheet_change(&base, &new, false, &mut 0) {
        SheetChange::Refuse(w) => assert!(w.contains(words), "{w}"),
        other => panic!("expected a refusal of {words}: {other:?}"),
    };
    refused(with(&|s| s.links.line = Some(3)), "style links");
    refused(with(&|s| s.raw.push("k", "v")), "attribute or an element");
    refused(with(&|s| s.passthrough.push(0, diacraft_doc::RawNode::Text(std::sync::Arc::from("x")))), "attribute or an element");
    assert!(matches!(sheet_change(&base, &std::sync::Arc::new(base.clone()), false, &mut 0), SheetChange::Same));
}

/// The `User` rows: only the value of a modifier (`ODFMod<n>`, a handle's drag) may change; any other difference, each by itself, is refused: a
/// row's name or type, a row deleted, another cell of a modifier, the formula of its value, a cell of any other row, and what the section keeps.
#[test]
fn a_change_of_a_user_row_is_carried_whole_unless_it_is_the_value_of_a_modifier() {
    use diacraft_doc::{Cell, CellName, Row, Section};
    let row = |name: &str, cells: &[(&str, Option<&str>, f64)]| {
        let mut r = Row { name: Some(std::sync::Arc::from(name)), ..Row::default() };
        for (cell, formula, v) in cells {
            r.cells.insert(CellName::new(cell), Cell::read(*formula, Some(&v.to_string()), None, None, &mut 1_000));
        }
        r
    };
    let sheet_of = |rows: Vec<Row>, section: &dyn Fn(&mut Section)| {
        let mut sec = Section::new("User", None);
        for r in rows {
            sec.rows.push(std::sync::Arc::new(r));
        }
        section(&mut sec);
        let mut s = Sheet::default();
        s.sections.push(std::sync::Arc::new(sec));
        std::sync::Arc::new(s)
    };
    let formula = Some("Controls.Row_1.X/Width*21600");
    let rows = |f: &dyn Fn(&mut Vec<Row>)| {
        let mut rows = vec![row("ODFMod0", &[("Value", formula, 5400.0)]), row("Other", &[("Value", None, 2.0)])];
        f(&mut rows);
        rows
    };
    let none: &dyn Fn(&mut Section) = &|_| {};
    let base = sheet_of(rows(&|_| {}), none);
    let outcome = |new: std::sync::Arc<Sheet>| sheet_change(&base, &new, false, &mut 0);
    // Any difference but the value of a modifier is carried by DiaCraft's extension: the `User` section, whole.
    let refused = |new: std::sync::Arc<Sheet>, what: &str| match outcome(new) {
        SheetChange::Edit { delta: Some(d), .. } => {
            assert!(d.sections.iter().any(|s| s.name.as_str() == "User"), "{what}: {d:?}");
        }
        other => panic!("{what}: expected the section to be carried: {other:?}"),
    };
    refused(sheet_of(rows(&|r| r[0].name = Some(std::sync::Arc::from("ODFMod1"))), none), "a modifier's name");
    refused(sheet_of(rows(&|r| r[1].row_type = Some(std::sync::Arc::from("T"))), none), "a row's type");
    refused(sheet_of(rows(&|r| r[1].del = true), none), "a row deleted");
    refused(sheet_of(rows(&|r| r[0].del = true), none), "a modifier deleted");
    refused(sheet_of(rows(&|r| r[1] = row("Other", &[("Value", None, 3.0)])), none), "the value of a row that is no modifier");
    refused(sheet_of(rows(&|r| r[0] = row("ODFMod0", &[("Value", formula, 5400.0), ("Extra", None, 1.0)])), none), "another cell of a modifier");
    refused(
        sheet_of(rows(&|r| r[0] = row("ODFMod0", &[("Value", Some("Controls.Row_1.X/Width*100"), 5400.0)])), none),
        "the formula of a modifier's value",
    );
    refused(sheet_of(rows(&|r| r.push(row("More", &[]))), none), "a row added");
    refused(sheet_of(rows(&|_| {}), &|s| s.raw.push("k", "v")), "the section's attributes");
    refused(sheet_of(rows(&|_| {}), &|s| s.passthrough.push(0, diacraft_doc::RawNode::Text(std::sync::Arc::from("x")))), "the section's elements");
    refused(
        sheet_of(rows(&|_| {}), &|s| drop(s.cells.insert(CellName::new("Flag"), Cell::constant(diacraft_doc::Value::from_text("1"))))),
        "the section's cells",
    );
    refused(sheet_of(rows(&|_| {}), &|s| s.del = true), "the section deleted");
    refused(sheet_of(rows(&|_| {}), &|s| s.ix = Some(1)), "the section's index");
    // The value of a modifier is the change a handle's drag makes, and it is written as that.
    match outcome(sheet_of(rows(&|r| r[0] = row("ODFMod0", &[("Value", formula, 2700.0)])), none)) {
        SheetChange::Edit { geo: Some(g), style: None, delta } => {
            assert_eq!(g.modifiers, [(0, 2700.0)]);
            assert!(delta.is_none(), "a modifier's value alone carries nothing: {delta:?}");
        }
        other => panic!("expected the edit of a modifier: {other:?}"),
    }
}

#[test]
fn the_table_owns_what_the_writer_writes_and_refuses_the_rest() {
    assert_eq!(owns("svg:x"), Some(Family::Transform));
    assert_eq!(owns("draw:transform"), Some(Family::Transform));
    assert_eq!(owns("draw:z-index"), Some(Family::Order));
    assert_eq!(owns("svg:d"), Some(Family::Route));
    assert_eq!(owns("draw:enhanced-path"), Some(Family::Outline), "an outline is written");
    assert_eq!(owns("draw:glue-points"), Some(Family::Outline), "glue points of a custom shape's geometry are written");
    assert_eq!(owns("draw:glue-point-leaving-directions"), Some(Family::Outline));
    assert_eq!(owns("draw:glue-point"), None, "an element is no attribute");
    assert_eq!(owns("draw:fill"), Some(Family::Restyle), "a restyle is written");
    assert_eq!(owns("fo:padding-top"), Some(Family::Restyle));
    assert_eq!(owns("draw:engine"), None, "DiaCraft never writes it");
    // A paragraph's and a run's attributes are written into a copy of the style the file has, each by its cell; what no cell maps is not owned.
    for owned in [
        "fo:text-align",
        "fo:line-height",
        "style:line-spacing",
        "fo:font-size",
        "style:text-underline-style",
        "style:text-underline-color",
        "style:font-name",
        // A run's language is written into the triplet of its script type: the three triplets' attributes are owned, each by the `LangID` cell.
        "fo:language",
        "fo:country",
        "fo:script",
        "style:rfc-language-tag",
        "style:language-asian",
        "style:country-asian",
        "style:language-complex",
        "style:rfc-language-tag-complex",
    ] {
        assert_eq!(owns(owned), Some(Family::TextStyle), "{owned}");
    }
    for kept in ["fo:hyphenate", "style:leader-style", "style:tab-stop-distance", "fo:orphans"] {
        assert_eq!(owns(kept), None, "{kept} is kept as the file has it");
    }
    // A fill picture's attributes go with the picture, and a connector's skew goes with its route.
    assert_eq!(owns("draw:fill-image-ref-point-y"), Some(Family::Restyle));
    // The text attributes are no shape's restyle: a family of their own.
    assert_ne!(owns("fo:font-size"), Some(Family::Restyle));
    assert_ne!(owns("fo:text-align"), Some(Family::Restyle));
    assert_eq!(owns("style:repeat"), Some(Family::Restyle));
    assert_eq!(owns("draw:line-skew"), Some(Family::Route));
    assert!(refusal(Family::Text).contains("text"));
    assert!(refusal(Family::Geometry).contains("geometry"));
}

#[test]
fn a_frames_map_follows_xform() {
    // A 4 by 2 frame pinned at its centre (2, 1) of the parent, turned a quarter turn: its centre stays, and its x axis runs up.
    let s = sheet(&[
        ("PinX", 2.0),
        ("PinY", 1.0),
        ("LocPinX", 2.0),
        ("LocPinY", 1.0),
        ("Width", 4.0),
        ("Height", 2.0),
        ("Angle", std::f64::consts::FRAC_PI_2),
    ]);
    let m = local_to_parent(&s).unwrap();
    let (x, y) = m.apply(4.0, 1.0);
    assert!((x - 2.0).abs() < 1e-12 && (y - 3.0).abs() < 1e-12, "the right-middle of the frame is above the pin: {x} {y}");
    let pose = pose_2d(&s, &Affine::IDENTITY).unwrap();
    assert!(same_point(pose.centre, (2.0, 1.0)));
    assert!((turn_of(&pose).unwrap() - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
    // A flip is no turn.
    let flipped = sheet(&[("PinX", 0.0), ("PinY", 0.0), ("LocPinX", 0.0), ("LocPinY", 0.0), ("Width", 1.0), ("Height", 1.0), ("FlipY", 1.0)]);
    assert_eq!(turn_of(&pose_2d(&flipped, &Affine::IDENTITY).unwrap()), None);
    // A value that is no number counts for 0, and a cell with no value is no pose.
    let mut text = s.clone();
    text.cells.insert(diacraft_doc::CellName::new("PinX"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("text")));
    let (x, y) = local_to_parent(&text).unwrap().apply(4.0, 1.0);
    assert!(x.abs() < 1e-12 && (y - 3.0).abs() < 1e-12, "{x} {y}");
    let mut bad = s.clone();
    bad.cells.insert(diacraft_doc::CellName::new("PinX"), diacraft_doc::Cell::default());
    assert!(local_to_parent(&bad).is_none());
}

/// The place of the pin edited as a constant is an edit the frame cannot write, and a place with a formula, or another cell, is not.
#[test]
fn a_pin_place_that_is_a_constant_and_another_number_is_an_edit_and_is_carried() {
    use diacraft_doc::{Cell, CellName, Value};
    let base = sheet(&[("PinX", 2.0), ("PinY", 1.0), ("LocPinX", 1.0), ("LocPinY", 0.5), ("Width", 2.0), ("Height", 1.0)]);
    let with = |name: &str, v: f64| {
        let mut s = base.clone();
        s.cells.insert(CellName::new(name), Cell::constant(Value::from_number(v).unwrap()));
        s
    };
    let mut steps = 0u64;
    for (name, v) in [("LocPinX", 0.75), ("LocPinY", 0.25)] {
        let moved = with(name, v);
        assert!(pin_place_edited(&base, &moved, name), "{name}");
        assert!(!sheets_same(&base, &moved, false, &mut steps), "{name}: the place is no pose value the frame writes");
        // Carried, with the pin compensating or not.
        let delta = match sheet_change(&base, &std::sync::Arc::new(moved), false, &mut steps) {
            SheetChange::Edit { delta: Some(delta), .. } => delta,
            other => panic!("{name}: {other:?}"),
        };
        assert_eq!(delta.cells.keys().map(|n| n.as_str().to_owned()).collect::<Vec<_>>(), [name]);
        assert!(!pin_place_edited(&base, &base, name));
    }
    // The same place to the tolerance of a length is no edit, and the other pose cells' values are the frame's.
    assert!(!pin_place_edited(&base, &with("LocPinX", 1.0 + 1e-12), "LocPinX"));
    assert!(sheets_same(&base, &with("LocPinX", 1.0 + 1e-12), false, &mut steps));
    for name in ["PinX", "PinY", "Width", "Height"] {
        assert!(sheets_same(&base, &with(name, 9.0), false, &mut steps), "{name}");
    }
    // A place with a formula that has another value is a calculation (a resize), in either sheet; a place the other sheet lacks is not an edit of a value.
    let formula = |v: f64| {
        let mut s = base.clone();
        s.cells.insert(CellName::new("LocPinX"), Cell::with_formula("Width*0.5", Value::from_number(v)));
        s
    };
    assert!(!pin_place_edited(&formula(1.0), &formula(2.0), "LocPinX"));
    assert!(!pin_place_edited(&formula(1.0), &with("LocPinX", 7.0), "LocPinX"));
    assert!(!pin_place_edited(&with("LocPinX", 7.0), &formula(1.0), "LocPinX"));
    let mut lacking = base.clone();
    lacking.cells.remove("LocPinX");
    assert!(!pin_place_edited(&base, &lacking, "LocPinX") && !pin_place_edited(&lacking, &base, "LocPinX"));
    // A cell that holds text holds no number to differ by.
    let mut text = base.clone();
    text.cells.insert(CellName::new("LocPinX"), Cell::constant(Value::from_text("left")));
    assert!(!pin_place_edited(&base, &text, "LocPinX"));
}

#[test]
fn a_pose_change_is_nothing_a_translation_or_a_reshape() {
    let base = sheet(&[("PinX", 2.0), ("PinY", 1.0), ("LocPinX", 1.0), ("LocPinY", 0.5), ("Width", 2.0), ("Height", 1.0)]);
    let pose = |s: &Sheet| pose_2d(s, &Affine::IDENTITY).unwrap();
    assert!(matches!(frame(&pose(&base), &pose(&base)), Frame::Same));
    let moved = sheet(&[("PinX", 3.0), ("PinY", 0.5), ("LocPinX", 1.0), ("LocPinY", 0.5), ("Width", 2.0), ("Height", 1.0)]);
    match frame(&pose(&base), &pose(&moved)) {
        Frame::Translate { dx, dy } => assert!((dx - 1.0).abs() < 1e-12 && (dy + 0.5).abs() < 1e-12),
        other => panic!("{other:?}"),
    }
    let wider = sheet(&[("PinX", 2.0), ("PinY", 1.0), ("LocPinX", 1.5), ("LocPinY", 0.5), ("Width", 3.0), ("Height", 1.0)]);
    assert!(matches!(frame(&pose(&base), &pose(&wider)), Frame::Reshape(_)));
    // A group's own map is part of a member's pose: moving the group moves the member.
    let group = Affine { e: 5.0, f: -1.0, ..Affine::IDENTITY };
    assert!(
        matches!(frame(&pose_2d(&base, &Affine::IDENTITY).unwrap(), &pose_2d(&base, &group).unwrap()), Frame::Translate { dx, dy } if (dx - 5.0).abs() < 1e-12 && (dy + 1.0).abs() < 1e-12)
    );
}

#[test]
fn a_cell_a_calculation_recomputed_is_not_an_edit_and_a_constant_changed_is() {
    use diacraft_doc::{Cell, Value};
    let with_formula = |v: f64| Cell::with_formula("Width*0.5", Value::from_number(v));
    assert!(cell_same(&with_formula(1.0), &with_formula(2.0)), "the cached value of a formula follows what it reads");
    assert!(!cell_same(&with_formula(1.0), &Cell::with_formula("Width*0.25", Value::from_number(1.0))), "a formula changed is an edit");
    assert!(cell_same(&Cell::constant(Value::from_text("1.50")), &Cell::constant(Value::from_text("1.5"))), "the same number");
    assert!(!cell_same(&Cell::constant(Value::from_text("1")), &Cell::constant(Value::from_text("2"))));
    assert!(cell_same(&Cell::constant(Value::from_text("#FF0000")), &Cell::constant(Value::from_text("#FF0000"))));
    assert!(!cell_same(&Cell::constant(Value::from_text("#FF0000")), &Cell::constant(Value::from_text("#00FF00"))));
}

#[test]
fn a_cell_with_an_attribute_or_a_child_the_other_lacks_is_not_the_same_and_two_empty_cells_are() {
    use diacraft_doc::{Cell, CellExtra, Value};
    use std::sync::Arc;
    let plain = || Cell::constant(Value::from_text("1"));
    assert!(cell_same(&plain(), &plain()));
    let mut raw = plain();
    raw.raw.push("N", "v");
    assert!(!cell_same(&plain(), &raw), "an attribute the model keeps");
    assert!(!cell_same(&raw, &plain()));
    let mut extra = plain();
    extra.extra = Some(Arc::new(CellExtra { text: Some(Arc::from("t")), ..CellExtra::default() }));
    assert!(!cell_same(&plain(), &extra), "text inside the cell");
    let mut formula = plain();
    formula.formula = Cell::with_formula("Width*0.5", Some(Value::from_text("1"))).formula;
    assert!(!cell_same(&plain(), &formula), "a formula");
    // Neither has a value, nor a formula: the same. One has a value: not.
    assert!(cell_same(&Cell::new(), &Cell::new()));
    assert!(!cell_same(&Cell::new(), &plain()));
    assert!(!cell_same(&plain(), &Cell::new()));
}

/// A sheet with these sections, each given as a name, an `IX` and the number its one cell `X` holds.
fn with_sections(sections: &[(&str, Option<u32>, f64)]) -> Sheet {
    use diacraft_doc::{Cell, CellName, Section, Value};
    let mut s = Sheet::default();
    for (name, ix, x) in sections {
        let mut section = Section::new(name, *ix);
        section.cells.insert(CellName::new("X"), Cell::constant(Value::from_number(*x).unwrap()));
        s.sections.push(std::sync::Arc::new(section));
    }
    s
}

#[test]
fn a_connectors_route_is_the_geometry_section_numbered_0_and_nothing_else_is_let_go() {
    let mut steps = 0;
    let was = with_sections(&[("Geometry", Some(0), 1.0), ("Geometry", Some(1), 5.0), ("Control", Some(0), 7.0)]);
    // The route changed: the same where it is the route's to change, not otherwise.
    let route_moved = with_sections(&[("Geometry", Some(0), 2.0), ("Geometry", Some(1), 5.0), ("Control", Some(0), 7.0)]);
    assert!(sheets_same(&was, &route_moved, true, &mut steps));
    assert!(!sheets_same(&was, &route_moved, false, &mut steps));
    assert!(!route_same(&was, &route_moved, &mut steps));
    assert!(route_same(&was, &was.clone(), &mut steps));
    // Another section changed: never the same, as a route or not.
    for other in [
        with_sections(&[("Geometry", Some(0), 1.0), ("Geometry", Some(1), 6.0), ("Control", Some(0), 7.0)]),
        with_sections(&[("Geometry", Some(0), 1.0), ("Geometry", Some(1), 5.0), ("Control", Some(0), 8.0)]),
    ] {
        assert!(!sheets_same(&was, &other, true, &mut steps));
        assert!(!sheets_same(&was, &other, false, &mut steps));
        assert!(route_same(&was, &other, &mut steps), "the route itself is the same");
    }
    // A route section the model has and the file lacks, or the file has and the model lacks.
    let none = with_sections(&[("Geometry", Some(1), 5.0), ("Control", Some(0), 7.0)]);
    assert!(sheets_same(&was, &none, true, &mut steps), "a route is the route's to add or take out");
    assert!(!sheets_same(&was, &none, false, &mut steps));
    assert!(!route_same(&was, &none, &mut steps) && !route_same(&none, &was, &mut steps));
    assert!(route_same(&none, &none.clone(), &mut steps), "neither has one");
    // The route is found by its name and its number together: a section numbered 0 of another name, or a `Geometry` of another number, that
    // comes first is not it.
    let decoys =
        |route: f64, controls: f64| with_sections(&[("Control", Some(0), controls), ("Geometry", Some(1), 5.0), ("Geometry", Some(0), route)]);
    assert!(!route_same(&decoys(1.0, 7.0), &decoys(2.0, 7.0), &mut steps), "the route differs");
    assert!(route_same(&decoys(1.0, 7.0), &decoys(1.0, 8.0), &mut steps), "the route is the same and a section that is not it differs");
    // A sheet's links, attributes and children kept in place are compared.
    let mut raw = was.clone();
    raw.raw.push("k", "v");
    assert!(!sheets_same(&was, &raw, true, &mut steps));
    let mut cell = was.clone();
    cell.cells.insert(diacraft_doc::CellName::new("Fill"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("1")));
    assert!(!sheets_same(&was, &cell, true, &mut steps));
    let mut posed = was.clone();
    posed.cells.insert(diacraft_doc::CellName::new("PinX"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("1")));
    assert!(sheets_same(&was, &posed, true, &mut steps), "the pose cells are compared apart");
}

#[test]
fn two_segments_are_the_same_when_each_end_is() {
    let a = [(1.0, 2.0), (3.0, 4.0)];
    assert!(same_ends(&a, &a));
    assert!(!same_ends(&a, &[(1.0, 2.0), (3.0, 4.5)]), "the second end moved");
    assert!(!same_ends(&a, &[(1.5, 2.0), (3.0, 4.0)]), "the first end moved");
    assert!(same_ends(&a, &[(1.0 + 1e-14, 2.0), (3.0, 4.0 - 1e-14)]), "within the tolerance");
}

#[test]
fn a_turn_is_read_off_the_linear_part_of_a_pose_and_what_is_more_than_a_turn_has_none() {
    let pose = |lin: [f64; 4]| Pose { centre: (0.0, 0.0), lin, size: (1.0, 1.0) };
    let angle = |lin: [f64; 4]| turn_of(&pose(lin));
    assert_eq!(angle([1.0, 0.0, 0.0, 1.0]), Some(0.0));
    // A turn of a half turn is pi and not 0, whatever the sign of the cosine is (the zero the sine rounds to is told from the turn).
    assert_eq!(angle([-1.0, 0.0, 0.0, -1.0]), Some(std::f64::consts::PI));
    assert_eq!(angle([0.0, 1.0, -1.0, 0.0]), Some(std::f64::consts::FRAC_PI_2));
    assert_eq!(angle([0.0, -1.0, 1.0, 0.0]), Some(-std::f64::consts::FRAC_PI_2));
    // No turn is no turn, with a positive zero, from a sine of either zero.
    let no_turn = angle([1.0, -0.0, 0.0, 1.0]);
    assert!(no_turn.is_some_and(|a| a == 0.0 && a.is_sign_positive()), "{no_turn:?}");
    // A flip, a scale and a shear are more than a turn.
    assert_eq!(angle([-1.0, 0.0, 0.0, 1.0]), None, "a flip");
    assert_eq!(angle([1.0, 0.0, 0.0, -1.0]), None, "a flip");
    assert_eq!(angle([2.0, 0.0, 0.0, 2.0]), None, "a scale");
    assert_eq!(angle([1.0, 0.0, 0.5, 1.0]), None, "a shear");
    assert_eq!(angle([1.0, 0.5, 0.0, 1.0]), None, "a shear the other way");
}

#[test]
fn a_change_of_a_shape_is_told_by_what_changed_and_what_the_writer_does_not_say_is_carried() {
    let base = with_sections(&[("Geometry", Some(0), 1.0), ("User", None, 1.0)]);
    let change = |new: Sheet| sheet_change(&base, &std::sync::Arc::new(new), false, &mut 0);
    // What no attribute of the file says is carried by the extension: the names of the sections and cells it holds.
    let carried = |c: SheetChange| match c {
        SheetChange::Edit { delta: Some(d), .. } => {
            let mut names: Vec<String> = d.sections.iter().map(|s| s.name.as_str().to_owned()).collect();
            names.extend(d.cells.keys().map(|n| n.as_str().to_owned()));
            names
        }
        other => panic!("expected a change that is carried: {other:?}"),
    };
    assert!(matches!(change(base.clone()), SheetChange::Same));
    // An outline: a geometry section added, taken out, or a cell of one changed.
    let geometry = |c: SheetChange| matches!(c, SheetChange::Edit { geo: Some(g), style: None, .. } if g.outline);
    assert!(geometry(change(with_sections(&[("Geometry", Some(0), 1.0), ("Geometry", Some(1), 1.0), ("User", None, 1.0)]))));
    assert!(geometry(change(with_sections(&[("User", None, 1.0)]))));
    assert!(geometry(change(with_sections(&[("Geometry", Some(0), 2.0), ("User", None, 1.0)]))));
    // A user row that is no modifier, or a section the writer does not write.
    assert_eq!(carried(change(with_sections(&[("Geometry", Some(0), 1.0), ("User", None, 2.0)]))), ["User"]);
    assert_eq!(carried(change(with_sections(&[("Geometry", Some(0), 1.0), ("User", None, 1.0), ("Connection", None, 1.0)]))), ["Connection"]);
    // A handle's place that no modifier follows.
    assert_eq!(carried(change(with_sections(&[("Geometry", Some(0), 1.0), ("User", None, 1.0), ("Control", None, 1.0)]))), ["Control"]);
    // A cell: one the table says is geometry, one it does not know, and a style cell.
    let with = |name: &str, v: &str| {
        let mut s = base.clone();
        s.cells.insert(diacraft_doc::CellName::new(name), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(v)));
        s
    };
    assert_eq!(carried(change(with("Rounding", "0.2"))), ["Rounding"]);
    assert_eq!(carried(change(with("Comment", "x"))), ["Comment"]);
    assert!(matches!(change(with("FillForegnd", "#336699")), SheetChange::Edit { style: Some(_), geo: None, .. }));
}

/// A sheet of a custom shape as the reader and the VSDX reader build it: the handles' section (`Control`, which a formula spells `Controls.`; the name is a
/// parameter so that the formula's word can be tried) of one row whose `X` holds `x`, and the `User` row `ODFMod0` that the handle drives, holding `modifier`. The
/// formulas are the reader's own (the handle's `X` is a share of the frame); a drag changes the cached values and not them.
fn handle_sheet(section: &str, x: f64, modifier: f64) -> Sheet {
    use diacraft_doc::{Cell, CellName, Row, Section};
    let cell = |formula: Option<&str>, v: f64| Cell::read(formula, Some(&v.to_string()), None, None, &mut 1_000);
    let mut handle = Row { name: Some(std::sync::Arc::from("Row_1")), ..Row::default() };
    handle.cells.insert(CellName::new("X"), cell(Some("Width*0.25"), x));
    handle.cells.insert(CellName::new("XDyn"), cell(Some("Controls.Row_1.X"), x));
    let mut control = Section::new(section, None);
    control.rows.push(std::sync::Arc::new(handle));
    let mut driven = Row { name: Some(std::sync::Arc::from("ODFMod0")), ..Row::default() };
    driven.cells.insert(CellName::new("Value"), cell(Some("Controls.Row_1.X/Width*21600"), modifier));
    let mut user = Section::new(crate::sections::USER, None);
    user.rows.push(std::sync::Arc::new(driven));
    let mut s = Sheet::default();
    s.sections.push(std::sync::Arc::new(control));
    s.sections.push(std::sync::Arc::new(user));
    s
}

/// The handle of `sheet` written as the constant `x`, as a write of a value to the cell leaves it (the formula is gone).
fn constant_x(sheet: &mut Sheet, x: f64) {
    use diacraft_doc::{Cell, CellName, Value};
    let section = std::sync::Arc::make_mut(&mut sheet.sections[0]);
    for row in section.rows.iter_mut() {
        std::sync::Arc::make_mut(row).cells.insert(CellName::new("X"), Cell::constant(Value::from_number(x).unwrap()));
    }
}

/// The names the writer matches by are the model's (`Control`, which a formula writes `Controls`), so that a handle a drag moved is a modifier's change and the
/// handles' section is not carried whole beside it (SECNAME). A section of the formula's spelling is not the handles': it is any other section, and is carried.
#[test]
fn the_handles_section_is_the_models_control_and_a_drag_of_a_handle_is_a_change_of_its_modifier() {
    assert!(SPECIAL_SECTIONS.iter().all(|name| diacraft_doc::SECTION_NAMES.contains(name)), "{SPECIAL_SECTIONS:?}");
    assert!(SPECIAL_SECTIONS.contains(&crate::sections::CONTROL) && SPECIAL_SECTIONS.contains(&crate::sections::USER));
    let control = crate::sections::CONTROL;
    let was = handle_sheet(control, 1.0, 5400.0);
    match sheet_change(&was, &std::sync::Arc::new(handle_sheet(control, 0.5, 2700.0)), false, &mut 0) {
        SheetChange::Edit { style: None, geo: Some(g), delta: None } => {
            assert_eq!(g.modifiers, [(0, 2700.0)], "the modifier the handle drives");
            assert!(!g.outline);
        }
        other => panic!("a handle dragged, with its modifier following: {other:?}"),
    }
    // A recalculation that moves the handle under its formula (the frame changed) and no modifier is no change of the section: nothing is carried.
    assert!(matches!(sheet_change(&was, &std::sync::Arc::new(handle_sheet(control, 0.5, 5400.0)), false, &mut 0), SheetChange::Same));
    // A handle written as a constant and no modifier following is the handles' section, carried whole.
    let mut alone = handle_sheet(control, 0.5, 5400.0);
    constant_x(&mut alone, 0.5);
    match sheet_change(&was, &std::sync::Arc::new(alone), false, &mut 0) {
        SheetChange::Edit { delta: Some(d), geo: None, .. } => {
            let carried: Vec<&str> = d.sections.iter().map(|s| s.name.as_str()).collect();
            assert_eq!(carried, [control], "{d:?}");
        }
        other => panic!("a handle moved, no modifier following: {other:?}"),
    }
    // Handles that did not change are not carried because something else did (the baseline's sections are found by the same name as the model's).
    let mut commented = handle_sheet(control, 1.0, 5400.0);
    commented.cells.insert(diacraft_doc::CellName::new("Comment"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("x")));
    match sheet_change(&was, &std::sync::Arc::new(commented), false, &mut 0) {
        SheetChange::Edit { delta: Some(d), .. } => assert!(d.sections.is_empty() && d.cells.contains_key("Comment"), "{d:?}"),
        other => panic!("a cell changed beside handles that did not: {other:?}"),
    }
    // The handles under the word a formula uses make another section: it is not the handles', and no modifier excuses its change.
    let (was, mut dragged) = (handle_sheet("Controls", 1.0, 5400.0), handle_sheet("Controls", 0.5, 2700.0));
    constant_x(&mut dragged, 0.5);
    match sheet_change(&was, &std::sync::Arc::new(dragged), false, &mut 0) {
        SheetChange::Edit { delta: Some(d), .. } => assert!(d.sections.iter().any(|s| s.name.as_str() == "Controls"), "{d:?}"),
        other => panic!("a section named by the formula's word is carried whole: {other:?}"),
    }
}

/// A section of the user cells that is added or taken out has no modifier to follow, and is carried.
#[test]
fn a_user_section_that_is_added_or_taken_out_is_carried() {
    let none = with_sections(&[("Geometry", Some(0), 1.0)]);
    let with_user = with_sections(&[("Geometry", Some(0), 1.0), ("User", None, 1.0)]);
    let change = |old: &Sheet, new: &Sheet| sheet_change(old, &std::sync::Arc::new(new.clone()), false, &mut 0);
    match change(&none, &with_user) {
        SheetChange::Edit { delta: Some(d), .. } => assert!(d.sections.iter().any(|s| s.name.as_str() == "User"), "{d:?}"),
        other => panic!("a user section added: {other:?}"),
    }
    match change(&with_user, &none) {
        SheetChange::Edit { delta: Some(d), .. } => assert_eq!(d.removed_sections, [diacraft_doc::SectionKey::new("User", None)], "{d:?}"),
        other => panic!("a user section taken out: {other:?}"),
    }
}

/// A pose cell's value is the frame's and is written natively; what the cell holds beside it (a formula, an error, attributes, content), a pose cell that is
/// new and one that is gone are carried, each by itself. (A sheet that differs in the pose cells alone is no edit of the sheet to a save: the frame's change
/// is told apart by the pose, so the sheets here differ in a user cell too.)
#[test]
fn a_pose_cell_is_carried_for_what_it_holds_beside_its_value_and_for_being_added_or_taken_out() {
    use diacraft_doc::{Cell, CellExtra, CellName};
    let plain = || Cell::read(None, Some("1"), None, None, &mut 1_000);
    let sheet_with = |cell: Option<Cell>, comment: bool| {
        let mut s = Sheet::default();
        if let Some(c) = cell {
            s.cells.insert(CellName::new("PinX"), c);
        }
        if comment {
            s.cells.insert(CellName::new("Comment"), Cell::read(None, Some("c"), None, None, &mut 1_000));
        }
        s
    };
    let change =
        |old: Option<Cell>, new: Option<Cell>| sheet_change(&sheet_with(old, false), &std::sync::Arc::new(sheet_with(new, true)), false, &mut 0);
    let delta_of = |what: &str, c: SheetChange| match c {
        SheetChange::Edit { delta: Some(d), .. } => d,
        other => panic!("{what}: expected a delta: {other:?}"),
    };
    let carried = |what: &str, c: SheetChange| {
        let d = delta_of(what, c);
        assert!(d.cells.contains_key("PinX") && d.cells.contains_key("Comment") && d.removed_cells.is_empty(), "{what}: {d:?}");
    };
    carried("a formula", change(Some(plain()), Some(Cell::read(Some("Width*2"), Some("1"), None, None, &mut 1_000))));
    carried("an error", change(Some(plain()), Some(Cell::read(None, Some("1"), None, Some("#REF!"), &mut 1_000))));
    let mut raw = plain();
    raw.raw.push("k", "v");
    carried("an attribute", change(Some(plain()), Some(raw)));
    let mut extra = plain();
    extra.extra = Some(std::sync::Arc::new(CellExtra { text: Some(std::sync::Arc::from("t")), ..CellExtra::default() }));
    carried("content", change(Some(plain()), Some(extra)));
    carried("a cell that is new", change(None, Some(plain())));
    let d = delta_of("a cell that is gone", change(Some(plain()), None));
    assert!(d.cells.contains_key("Comment") && !d.cells.contains_key("PinX") && d.removed_cells == ["PinX"], "{d:?}");
    // The value alone is the frame's: the cell is not carried, and the user cell beside it is.
    let d = delta_of("a value", change(Some(plain()), Some(Cell::read(None, Some("2"), None, None, &mut 1_000))));
    assert!(d.cells.contains_key("Comment") && !d.cells.contains_key("PinX") && d.removed_cells.is_empty(), "{d:?}");
}

/// A style cell the attributes cannot say is carried by the extension, and the cells that go with it are carried too only when they are a group (the four
/// margins, the four of an arrow): a margin that changes beside a dashed line is written, and a line end that cannot be written takes its size with it.
#[test]
fn a_style_cell_that_cannot_be_written_takes_with_it_only_the_cells_of_its_group() {
    use diacraft_doc::{Cell, CellName};
    let inches = |v: &str| Cell::read(None, Some(v), Some("IN"), None, &mut 1_000);
    let plain = |v: &str| Cell::read(None, Some(v), None, None, &mut 1_000);
    let change = |cells: Vec<(&str, Cell)>| {
        let mut s = Sheet::default();
        for (n, c) in cells {
            s.cells.insert(CellName::new(n), c);
        }
        sheet_change(&Sheet::default(), &std::sync::Arc::new(s), false, &mut 0)
    };
    // A line pattern the table has no row for (a custom one, 254) cannot be written as an attribute: it is carried, and the margin beside it is written, whole.
    match change(vec![("LinePattern", plain("254")), ("TopMargin", inches("0.1"))]) {
        SheetChange::Edit { style: Some(edit), delta: Some(d), .. } => {
            assert!(d.cells.contains_key("LinePattern") && !d.cells.contains_key("TopMargin"), "{d:?}");
            assert!(edit.changes.iter().any(|(c, _)| *c == "TopMargin") && !edit.margins.is_empty(), "{edit:?}");
        }
        other => panic!("a custom pattern beside a margin: {other:?}"),
    }
    // A pattern of the table is a dash of DiaCraft's own, written beside the margin, and nothing of it is carried.
    match change(vec![("LinePattern", plain("2")), ("TopMargin", inches("0.1"))]) {
        SheetChange::Edit { style: Some(edit), delta: None, .. } => {
            assert!(edit.changes.iter().any(|(c, _)| *c == "LinePattern") && edit.changes.iter().any(|(c, _)| *c == "TopMargin"), "{edit:?}");
        }
        other => panic!("a dash beside a margin: {other:?}"),
    }
}

/// The file carries the sections of one key together: a change of one of two takes both with it, in the order of the model, one that is taken away leaves the other to be carried, and a
/// change beside them carries none.
#[test]
fn a_change_of_one_of_two_sections_of_one_key_carries_both_and_a_change_beside_them_carries_none() {
    let old = with_sections(&[("Geometry", Some(0), 1.0), ("Property", None, 1.0)]);
    let change = |old: &Sheet, new: &Sheet| sheet_change(old, &std::sync::Arc::new(new.clone()), false, &mut 0);
    let twice = with_sections(&[("Geometry", Some(0), 1.0), ("Property", None, 2.0), ("Property", None, 3.0)]);
    let carried = |old: &Sheet, new: &Sheet| match change(old, new) {
        SheetChange::Edit { delta: Some(d), .. } => (d.sections, d.removed_sections),
        other => panic!("two sections of one key, carried: {other:?}"),
    };
    let second = with_sections(&[("Geometry", Some(0), 1.0), ("Property", None, 2.0), ("Property", None, 4.0)]);
    for (was, now) in [(&old, &twice), (&twice, &second)] {
        let (sections, gone) = carried(was, now);
        assert!(gone.is_empty(), "{gone:?}");
        assert_eq!(sections, now.sections[1..], "both, in the order of the model");
    }
    let (sections, gone) = carried(&twice, &with_sections(&[("Geometry", Some(0), 1.0), ("Property", None, 2.0)]));
    assert_eq!((sections.len(), gone.len()), (1, 0), "the one that is left");
    let (sections, gone) = carried(&twice, &with_sections(&[("Geometry", Some(0), 1.0)]));
    assert_eq!((sections.len(), gone.len()), (0, 1), "none is left");
    // The same two on both sides and a user cell beside them: nothing is carried of the sections, and the change is not refused.
    let both = with_sections(&[("Geometry", Some(0), 1.0), ("Property", None, 2.0), ("Property", None, 3.0)]);
    let mut with_cell = both.clone();
    with_cell.cells.insert(diacraft_doc::CellName::new("Comment"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("x")));
    match change(&both, &with_cell) {
        SheetChange::Edit { delta: Some(d), .. } => assert!(d.sections.is_empty() && d.cells.contains_key("Comment"), "{d:?}"),
        other => panic!("two sections that are not carried: {other:?}"),
    }
}

/// A shape whose `User` section holds the standard row of the title `title` (the file's own `svg:title`), the `raw` attributes `raw` and, if given, a kept comment.
fn titled(title: &str, raw: &[(&str, &str)], comment: Option<&str>) -> Shape {
    let mut section = diacraft_doc::Section::new("User", None);
    section.rows.push(std::sync::Arc::new(diacraft_doc::alt_text::standard_row(diacraft_doc::alt_text::TITLE_ROW, title)));
    section.raw = diacraft_doc::RawAttrs::from_pairs(raw.iter().copied());
    if let Some(text) = comment {
        section.passthrough.push(0, diacraft_doc::RawNode::Comment(text.into()));
    }
    let mut shape = Shape::new(1);
    std::sync::Arc::make_mut(&mut shape.sheet).sections.push(std::sync::Arc::new(section));
    shape
}

/// A `User` section that holds a standard title row and nothing else is the file's own markup and carries nothing, but one that also holds attributes
/// or kept elements carries those: a change of them is a change (the section without its standard rows still holds them, `without_standard_rows`),
/// and a save writes it.
#[test]
fn a_user_section_with_a_standard_title_row_still_carries_a_change_of_its_attributes_or_kept_elements() {
    let change = |old: &Shape, new: &Shape| {
        shape_change(old, new, false, &paragraphs::runs::fixtures::no_palette, &mut 0, &mut crate::write::paragraphs::runs::fixtures::all_the_room())
    };
    let carried = |old: &Shape, new: &Shape, what: &str| match change(old, new) {
        ShapeChange::Edit { delta: Some(d), alt: None, .. } => assert!(d.sections.iter().any(|s| s.name.as_str() == "User"), "{what}: {d:?}"),
        other => panic!("{what}: the section is carried whole: {other:?}"),
    };
    let plain = titled("Pump", &[], None);
    carried(&plain, &titled("Pump", &[("Extra", "1")], None), "an attribute added");
    carried(&titled("Pump", &[("Extra", "1")], None), &titled("Pump", &[("Extra", "2")], None), "an attribute changed");
    carried(&titled("Pump", &[("Extra", "1")], None), &plain, "an attribute taken off");
    carried(&plain, &titled("Pump", &[], Some("c")), "a kept element added");
    carried(&titled("Pump", &[], Some("c")), &titled("Pump", &[], Some("d")), "a kept element changed");
    carried(&titled("Pump", &[], Some("c")), &plain, "a kept element taken off");
    // Nothing changed, with them there or not, is no change; and the title alone changing is the element's edit, with nothing carried.
    for shape in [plain.clone(), titled("Pump", &[("Extra", "1")], Some("c"))] {
        assert!(matches!(change(&shape, &shape.clone()), ShapeChange::Same), "{shape:?}");
    }
    match change(&plain, &titled("Valve", &[], None)) {
        ShapeChange::Edit { delta: None, alt: Some(edit), .. } => assert_eq!(edit.title.as_deref(), Some("Valve")),
        other => panic!("a new title alone is an element to write: {other:?}"),
    }
}

/// The names of a shape and its links to a master are the extension's, and each alone makes the change one that has fields.
#[test]
fn each_of_the_names_and_links_of_a_shape_alone_is_a_change_of_its_fields() {
    let base = Shape::new(1);
    let change = |new: Shape| shape_change(&base, &new, false, &|_| None, &mut 0, &mut 1_000_000);
    assert!(matches!(change(base.clone()), ShapeChange::Same));
    let edits: Vec<(&str, Shape)> = vec![
        ("name", Shape { name: Some(std::sync::Arc::from("n")), ..base.clone() }),
        ("name_u", Shape { name_u: Some(std::sync::Arc::from("u")), ..base.clone() }),
        ("master", Shape { master: Some(4), ..base.clone() }),
        ("master_shape", Shape { master_shape: Some(5), ..base.clone() }),
    ];
    for (what, new) in edits {
        match change(new) {
            ShapeChange::Edit { delta: Some(d), style: None, text: None, geo: None, alt: None } => assert!(d.fields, "{what}: {d:?}"),
            other => panic!("{what}: expected a change of the fields: {other:?}"),
        }
    }
}

/// A sheet of the cells `name` and its value, each a number or the text.
fn cells(list: &[(&str, &str)]) -> Sheet {
    let mut s = Sheet::default();
    for (name, v) in list {
        s.cells.insert(diacraft_doc::CellName::new(name), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(v)));
    }
    s
}

fn colour_edit(names: &[(&'static str, &str)]) -> styling::stylemap::StyleEdit {
    let value = |v: &str| styling::stylemap::CellVal { text: v.to_owned(), number: v.parse().ok(), unit: None };
    styling::stylemap::StyleEdit {
        changes: names.iter().map(|(n, v)| (*n, Some(value(v)))).collect(),
        margins: Vec::new(),
        fill_kind: None,
        shadow_visible: None,
        fx: None,
        fx_off: None,
        line: Vec::new(),
        diamonds: Vec::new(),
        parent: None,
    }
}

/// What `decide_fill` decides for the edit `edit` of a shape whose own sheet is `sheet` and whose styles give the cells `inherited`.
fn decided(edit: &[(&'static str, &str)], sheet: Sheet, inherited: &[(&str, f64)]) -> Option<&'static str> {
    let mut e = colour_edit(edit);
    decide_fill(&mut e, &sheet, |name| inherited.iter().find(|(n, _)| *n == name).map(|(_, v)| *v));
    e.fill_kind
}

#[test]
fn the_fill_a_colour_asks_for_is_solid_when_the_models_fill_pattern_is_1_and_nothing_else() {
    let colour = [("FillForegnd", "#123456")];
    let decide = decided;
    // The pattern of the shape's own sheet decides, and what its styles give is not asked for.
    assert_eq!(decide(&colour, cells(&[("FillPattern", "1")]), &[("FillPattern", 0.0)]), Some("solid"));
    let mut e = colour_edit(&colour);
    decide_fill(&mut e, &cells(&[("FillPattern", "1"), ("FillGradientEnabled", "0")]), |name| panic!("{name} is asked of the styles"));
    assert_eq!(e.fill_kind, Some("solid"));
    // A pattern of 0 is a fill the file already states (`none`; the reader reads a bitmap and a hatch that is not solid as 0 too): nothing is written, so that
    // the colour set on a bitmap does not take its image away.
    assert_eq!(decide(&colour, cells(&[("FillPattern", "0")]), &[("FillPattern", 1.0)]), None);
    assert_eq!(decide(&colour, cells(&[]), &[("FillPattern", 0.0)]), None);
    // With none of its own, the styles give it.
    assert_eq!(decide(&colour, cells(&[]), &[("FillPattern", 1.0)]), Some("solid"));
    assert_eq!(decide(&colour, cells(&[]), &[]), None, "a pattern no style gives is not guessed");
    assert_eq!(decide(&colour, cells(&[("FillPattern", "5")]), &[]), None, "a pattern that is neither 0 nor 1 is the pattern's to write");
    // A gradient turned off is a fill that is solid; a gradient still on is not a colour's fill.
    let off = [("FillGradientEnabled", "0")];
    assert_eq!(decide(&off, cells(&[("FillPattern", "1"), ("FillGradientEnabled", "0")]), &[]), Some("solid"));
    assert_eq!(decide(&colour, cells(&[("FillPattern", "1"), ("FillGradientEnabled", "1")]), &[]), None);
    // The gradient is looked for where the pattern is: in the styles when the shape's own sheet holds none, and the shape's own cell wins over the styles'.
    assert_eq!(decide(&colour, cells(&[("FillPattern", "1")]), &[("FillGradientEnabled", 1.0)]), None, "a gradient the styles give is still on");
    assert_eq!(decide(&colour, cells(&[]), &[("FillPattern", 1.0), ("FillGradientEnabled", 1.0)]), None);
    assert_eq!(decide(&colour, cells(&[("FillPattern", "1"), ("FillGradientEnabled", "0")]), &[("FillGradientEnabled", 1.0)]), Some("solid"));
    assert_eq!(decide(&colour, cells(&[("FillPattern", "1")]), &[("FillGradientEnabled", 0.0)]), Some("solid"));
    // An edit that states the pattern leaves it to the pattern's own cell, and an edit that is neither is no fill's.
    assert_eq!(decide(&[("FillPattern", "1"), ("FillForegnd", "#123456")], cells(&[("FillPattern", "1")]), &[]), None);
    assert_eq!(decide(&[("LineWeight", "0.1")], cells(&[("FillPattern", "1")]), &[]), None);
    // Only the gradient cell turned to 0 is a gradient turned off: another cell that is 0, or the gradient cell turned to something else, is not.
    assert_eq!(decide(&[("LineWeight", "0")], cells(&[("FillPattern", "1")]), &[]), None);
    assert_eq!(decide(&[("FillGradientEnabled", "1")], cells(&[("FillPattern", "1")]), &[]), None);
    assert_eq!(decide(&[("FillGradientEnabled", "0"), ("LineWeight", "0.1")], cells(&[("FillPattern", "1")]), &[]), Some("solid"));
    assert_eq!(decide(&[("FillGradientEnabled", "0"), ("LineWeight", "0.1")], cells(&[("FillPattern", "0")]), &[]), None);
    // A colour taken away (the cell gone) asks for nothing.
    let mut gone = colour_edit(&[]);
    gone.changes.push(("FillForegnd", None));
    decide_fill(&mut gone, &cells(&[("FillPattern", "1")]), |_| None);
    assert_eq!(gone.fill_kind, None);
}

#[test]
fn the_flips_of_a_sheet_are_the_factors_on_its_axes_and_undone_they_leave_the_turn() {
    assert_eq!(flips_of(&cells(&[])), Some((1.0, 1.0)));
    assert_eq!(flips_of(&cells(&[("FlipX", "1")])), Some((-1.0, 1.0)));
    assert_eq!(flips_of(&cells(&[("FlipY", "1"), ("FlipX", "0")])), Some((1.0, -1.0)));
    assert_eq!(flips_of(&cells(&[("FlipX", "x")])), Some((1.0, 1.0)), "a flip that is no number is none");
    let mut bad = Sheet::default();
    bad.cells.insert(diacraft_doc::CellName::new("FlipX"), diacraft_doc::Cell::default());
    assert_eq!(flips_of(&bad), None, "a flip with no value");
    // A shape turned 30 degrees and flipped any way has a linear part that is not 30 degrees as soon as it is flipped both ways (it is 210); with its
    // flips undone it is 30 in each of the four.
    let angle = 30f64.to_radians().to_string();
    for (fx, fy) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut sheet =
            cells(&[("PinX", "2"), ("PinY", "1"), ("LocPinX", "1"), ("LocPinY", "0.5"), ("Width", "2"), ("Height", "1"), ("Angle", &angle)]);
        for (name, on) in [("FlipX", fx), ("FlipY", fy)] {
            if on {
                sheet.cells.insert(diacraft_doc::CellName::new(name), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("1")));
            }
        }
        let pose = pose_2d(&sheet, &Affine::IDENTITY).unwrap();
        let turn = turn_of(&unflipped(&pose, flips_of(&sheet).unwrap())).unwrap();
        assert!((turn.to_degrees() - 30.0).abs() < 1e-9, "{fx} {fy}: {}", turn.to_degrees());
        if fx && fy {
            let whole = turn_of(&pose).unwrap().to_degrees();
            assert!((whole - 30.0).abs() > 1.0, "flipped both ways the linear part is a turn of half a turn more: {whole}");
        }
    }
}

#[test]
fn a_text_set_on_a_frame_with_no_picture_is_refused_in_words_and_on_a_text_frame_it_is_not() {
    use crate::write::elements::picture_words::WORDS_OBJECT_FRAME;
    use diacraft_doc::Text;
    use diacraft_doc::TextPart;
    let text = |s: &str| Some(std::sync::Arc::new(Text { parts: vec![TextPart::Chars(std::sync::Arc::from(s))], ..Default::default() }));
    let old = Shape { kind: ShapeType::Foreign, ..Shape::new(1) };
    let new = Shape { kind: ShapeType::Foreign, text: text("Ab"), ..Shape::new(1) };
    match shape_change(&old, &new, false, &paragraphs::runs::fixtures::no_palette, &mut 0, &mut paragraphs::runs::fixtures::all_the_room()) {
        ShapeChange::Refuse(words) => assert_eq!(words, WORDS_OBJECT_FRAME),
        other => panic!("{other:?}"),
    }
    // The same on a shape that is not a picture is an edit of the text.
    let old = Shape::new(1);
    let new = Shape { text: text("Ab"), ..Shape::new(1) };
    match shape_change(&old, &new, false, &paragraphs::runs::fixtures::no_palette, &mut 0, &mut paragraphs::runs::fixtures::all_the_room()) {
        ShapeChange::Refuse(words) => assert_ne!(words, WORDS_OBJECT_FRAME, "{words}"),
        ShapeChange::Edit { .. } => {}
        other => panic!("{other:?}"),
    }
    // The refusal is for a frame on either side of the change: a shape that was one and is not, and one that was not and is.
    for (was, now) in [(ShapeType::Foreign, ShapeType::Shape), (ShapeType::Shape, ShapeType::Foreign)] {
        let old = Shape { kind: was.clone(), ..Shape::new(1) };
        let new = Shape { kind: now.clone(), text: text("Ab"), ..Shape::new(1) };
        assert!(
            matches!(shape_change(&old, &new, false, &crate::write::paragraphs::runs::fixtures::no_palette, &mut 0, &mut crate::write::paragraphs::runs::fixtures::all_the_room()), ShapeChange::Refuse(words) if words == WORDS_OBJECT_FRAME),
            "{was:?} to {now:?}"
        );
    }
    // A picture frame whose text the model has not changed is no change at all.
    let frame = Shape { kind: ShapeType::Foreign, text: text("Ab"), ..Shape::new(1) };
    assert!(matches!(
        shape_change(
            &frame,
            &frame.clone(),
            false,
            &crate::write::paragraphs::runs::fixtures::no_palette,
            &mut 0,
            &mut crate::write::paragraphs::runs::fixtures::all_the_room()
        ),
        ShapeChange::Same
    ));
}

/// A sheet whose `Character` section holds a row of `Style` `style`, built anew for each call (so that no two share a section), and a `User` row of `user`.
fn with_rows(style: Option<f64>, user: f64) -> Sheet {
    let mut s = Sheet::default();
    if let Some(style) = style {
        let mut section = diacraft_doc::Section::new("Character", None);
        let mut row = diacraft_doc::Row { ix: Some(0), ..diacraft_doc::Row::default() };
        row.cells.insert(diacraft_doc::CellName::new("Style"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_number(style).unwrap()));
        section.rows.push(std::sync::Arc::new(row));
        s.sections.push(std::sync::Arc::new(section));
    }
    let mut other = diacraft_doc::Section::new("User", None);
    let mut row = diacraft_doc::Row { name: Some(std::sync::Arc::from("Mine")), ..diacraft_doc::Row::default() };
    row.cells.insert(diacraft_doc::CellName::new("Value"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_number(user).unwrap()));
    other.rows.push(std::sync::Arc::new(row));
    s.sections.push(std::sync::Arc::new(other));
    s
}

#[test]
fn the_rows_of_a_text_are_the_same_by_what_they_hold_and_not_by_the_section_that_holds_them() {
    let mut steps = 0u64;
    // Two sections built apart that hold the same row are the same: a model that was rebuilt is no edit.
    assert!(text_rows_same(&with_rows(Some(1.0), 0.0), &with_rows(Some(1.0), 0.0), &mut steps));
    assert!(steps > 0, "the rows were compared, and charged");
    // A row that holds another value, or a sheet with a section the other has none of, are not.
    assert!(!text_rows_same(&with_rows(Some(1.0), 0.0), &with_rows(Some(3.0), 0.0), &mut steps));
    assert!(!text_rows_same(&with_rows(Some(1.0), 0.0), &with_rows(None, 0.0), &mut steps));
    assert!(!text_rows_same(&with_rows(None, 0.0), &with_rows(Some(1.0), 0.0), &mut steps));
    // The rows of other sections are no part of what the text uses.
    assert!(text_rows_same(&with_rows(Some(1.0), 0.0), &with_rows(Some(1.0), 9.0), &mut steps));
    // The same sections (one pointer) are the same, and cost nothing to tell.
    let one = with_rows(Some(1.0), 0.0);
    let mut free = 0u64;
    assert!(text_rows_same(&one, &one.clone(), &mut free));
    assert_eq!(free, 0, "the shared section is not walked");
}

fn foreign() -> diacraft_doc::ForeignData {
    diacraft_doc::ForeignData {
        attrs: diacraft_doc::RawAttrs::from_pairs([("ForeignType", "Bitmap")]),
        rel_id: Some(std::sync::Arc::from("rId1")),
        text: Some(std::sync::Arc::from("text")),
        picture: Some(std::sync::Arc::new(diacraft_doc::Media {
            part: std::sync::Arc::from("Pictures/a.png"),
            content_type: std::sync::Arc::from("image/png"),
            bytes: std::sync::Arc::from(&b"\x89PNG data"[..]),
        })),
        ..diacraft_doc::ForeignData::default()
    }
}

#[test]
fn foreign_data_is_the_same_by_each_of_its_parts_and_a_picture_by_its_bytes() {
    let one = foreign();
    assert!(foreign_same(None, None) && foreign_same(Some(&one), Some(&one.clone())));
    assert!(!foreign_same(Some(&one), None) && !foreign_same(None, Some(&one)));
    // Each part alone makes the data another's.
    let mut other = one.clone();
    other.attrs = diacraft_doc::RawAttrs::from_pairs([("ForeignType", "Object")]);
    assert!(!foreign_same(Some(&one), Some(&other)), "the attributes");
    let mut other = one.clone();
    other.rel_id = Some(std::sync::Arc::from("rId2"));
    assert!(!foreign_same(Some(&one), Some(&other)), "the relationship");
    let mut other = one.clone();
    other.text = None;
    assert!(!foreign_same(Some(&one), Some(&other)), "the text");
    let mut other = one.clone();
    other.picture = None;
    assert!(!foreign_same(Some(&one), Some(&other)) && !foreign_same(Some(&other), Some(&one)), "a picture and none");
    let mut other = one.clone();
    let media = other.picture.as_ref().map(|m| diacraft_doc::Media { bytes: std::sync::Arc::from(&b"\x89PNG other"[..]), ..(**m).clone() });
    other.picture = media.map(std::sync::Arc::new);
    assert!(!foreign_same(Some(&one), Some(&other)), "the bytes of the picture");
    // The place it was read from and the type it was declared under are not what the picture is.
    let mut alike = one.clone();
    let media = alike.picture.as_ref().map(|m| diacraft_doc::Media {
        part: std::sync::Arc::from("a picture"),
        content_type: std::sync::Arc::from("image/x-own"),
        ..(**m).clone()
    });
    alike.picture = media.map(std::sync::Arc::new);
    assert!(foreign_same(Some(&one), Some(&alike)), "the same bytes under another name and type");
}
