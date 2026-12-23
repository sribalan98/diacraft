use diacraft_doc::Owner;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;

/// CodeRabbit s6-18 #17: the side that faces a way is the side whose outward normal points that way, not the side whose middle lies furthest that way. A long box
/// turned by 30 degrees has the middle of an end further up the page than the middle of its top, and still faces up with its top.
#[test]
#[expect(clippy::cast_possible_truncation, reason = "the four sides are numbered from 0 to 3, below u32")]
fn the_side_that_faces_a_way_is_chosen_by_its_normal_and_not_by_where_its_middle_lies() {
    let turned = ShapeBuilder::new(1)
        .cell("PinX", "10")
        .cell("PinY", "10")
        .cell("Width", "20")
        .cell("Height", "2")
        .cell("LocPinX", "10")
        .cell("LocPinY", "1")
        .cell("Angle", "0.5235987755982988");
    let doc = DocBuilder::new().page(1, PageBuilder::new().shape(turned)).build();
    let reader = Reader::new(&doc);
    let at = doc.find_shape(Owner::Page(1), 1).unwrap();
    let [c0, c1, c2, c3] = reader.corners(&at);
    let middle = |p: P, q: P| ((p.0 + q.0) * 0.5, (p.1 + q.1) * 0.5);
    // The middles of the bottom, right, top and left sides, in that order, numbered as the points.
    let sides = [middle(c0, c1), middle(c1, c2), middle(c2, c3), middle(c3, c0)];
    let anchors: Vec<Anchor> = sides
        .iter()
        .enumerate()
        .map(|(i, at)| Anchor { glue: Some(EndGlue::Point { shape: 1, index: i as u32 }), at: *at, side: None, taken: false, new_row: None })
        .collect();
    for (way, side) in [(Dir::Up, 2), (Dir::Down, 0), (Dir::Right, 1), (Dir::Left, 3)] {
        let chosen = at_middle(&reader, &at, &anchors, way).unwrap();
        assert_eq!(chosen.glue, Some(EndGlue::Point { shape: 1, index: side }), "{way:?}: {sides:?}");
    }
}

/// A new drawing with the commands `steps` run on it.
fn session_with(steps: &[(&str, serde_json::Value)]) -> crate::Session {
    let mut s = crate::Session::new();
    for (command, params) in std::iter::once(&("file.new", serde_json::json!({}))).chain(steps) {
        s.execute(command, params).unwrap_or_else(|e| panic!("{command} {params}: {e}"));
    }
    s
}

/// Two boxes joined from point 0 of the first to point 1 of the second, the row of the first point deleted.
fn joined_boxes_with_the_begin_point_deleted() -> crate::Session {
    use serde_json::json;
    session_with(&[
        ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1, 1], [2, 2]]})),
        ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[6, 6], [7, 7]]})),
        ("connector.add", json!({"from": {"id": 1, "point": 0}, "to": {"id": 2, "point": 1}})),
        ("sheet.delete_row", json!({"id": 1, "section": "Connection", "row": "1"})),
    ])
}

/// An end whose connection point is deleted is glued to nothing: it stands where it is and holds back no edit of the shape at the other end.
#[test]
fn a_shape_moves_when_the_point_at_the_other_end_of_its_connector_is_deleted() {
    use serde_json::json;
    for (command, params) in [
        ("shape.move", json!({"ids": [2], "dx": 1, "dy": 0.5})),
        ("shape.rotate", json!({"ids": [2], "by": 30})),
        ("page.relayout", json!({})),
        ("connector.reset", json!({"ids": [3]})),
        ("page.set_routing", json!({"style": "straight"})),
    ] {
        let mut s = joined_boxes_with_the_begin_point_deleted();
        let answer = s.execute(command, &params);
        assert!(answer.is_ok(), "{command} is refused: {answer:?}");
    }
}

/// The end of a connector whose point goes is written as the plain numbers where it stands, by the delete of the row, of the section and of the
/// row a master gives, and undo gives the glue back.
#[test]
fn an_end_whose_point_is_deleted_stays_where_it_stood_as_plain_numbers() {
    use serde_json::json;
    let boxes = [
        ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1, 1], [2, 2]]})),
        ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[6, 6], [7, 7]]})),
    ];
    let instance = [
        ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1, 1], [2, 2]]})),
        ("master.from_shapes", json!({"page": 1, "shapes": [1], "name": "Box"})),
        ("shape.delete", json!({"ids": [1]})),
        ("shape.drop", json!({"page": 1, "stencil": "document", "master": "Box", "x": 1.5, "y": 1.5})),
        ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[6, 6], [7, 7]]})),
    ];
    let takes: [(&str, serde_json::Value); 2] = [
        ("sheet.delete_row", json!({"id": 0, "section": "Connection", "row": "1"})),
        ("sheet.delete_section", json!({"id": 0, "section": "Connection"})),
    ];
    for (shapes, ids) in [(&boxes[..], [1, 2]), (&instance[..], [2, 3])] {
        for (command, params) in &takes {
            let mut s = session_with(shapes);
            s.execute("connector.add", &json!({"from": {"id": ids[0], "point": 0}, "to": {"id": ids[1], "point": 1}})).unwrap();
            let connector = ids[1] + 1;
            let line = |s: &crate::Session| {
                let doc = s.document().unwrap();
                let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(1), connector).unwrap());
                let reader = Reader::new(doc);
                let formula = reader
                    .resolver()
                    .resolve(&sheet, &CellAddr::direct("BeginX"))
                    .and_then(|f| f.formula.cell.and_then(|c| c.formula.text()).map(str::to_owned));
                (formula, reader.number(&sheet, "BeginX"), reader.number(&sheet, "BeginY"), doc.page(1).unwrap().connects.len())
            };
            let glued = line(&s);
            assert!(glued.0.as_deref().is_some_and(|f| f.starts_with("PAR(PNT(")), "{command}: {glued:?}");
            let mut params = params.clone();
            params["id"] = json!(ids[0]);
            s.execute(command, &params).unwrap();
            let let_go = line(&s);
            assert_eq!(let_go.0, None, "{command}: {let_go:?}");
            assert!((let_go.1 - glued.1).abs() < 1.0e-9 && (let_go.2 - glued.2).abs() < 1.0e-9, "{command}: {let_go:?} is not {glued:?}");
            assert_eq!(let_go.3, glued.3 - 1, "{command}");
            s.execute("shape.move", &json!({"ids": [ids[1]], "dx": 1, "dy": 0.5})).unwrap();
            s.execute("edit.undo", &json!({})).unwrap();
            s.execute("edit.undo", &json!({})).unwrap();
            assert_eq!(line(&s), glued, "{command}: undo gives the glue back");
        }
    }
}

/// A drawing saved while an end held a formula of a point that was gone, with no `Connect` row, moves again: the end counts at its saved value.
#[test]
fn an_end_saved_with_an_error_and_no_glue_row_is_taken_at_its_saved_value() {
    use serde_json::json;
    let s = session_with(&[
        ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1, 1], [2, 2]]})),
        ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[6, 6], [7, 7]]})),
        ("connector.add", json!({"from": {"id": 1, "point": 0}, "to": {"id": 2, "point": 1}})),
    ]);
    let mut doc = s.document().unwrap().clone();
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(1), 3).unwrap());
    let saved = {
        let reader = Reader::new(&doc);
        (reader.number(&sheet, "BeginX"), reader.number(&sheet, "BeginY"))
    };
    for (name, value) in [("BeginX", saved.0), ("BeginY", saved.1)] {
        let mut cell = Cell::with_formula("PAR(PNT(REF(),REF()))", Some(Value::from_text(&number_text(value))));
        cell.error = Some(Arc::from("#REF!"));
        crate::draw::sheet_rows::sheet_mut(&mut doc, &sheet).unwrap().set_cell(&CellAddr::direct(name), cell).unwrap();
    }
    let page = crate::draw::page_mut(&mut doc, 1).unwrap();
    let kept = page.connects.iter().filter(|c| c.from_cell.as_deref() != Some("BeginX")).cloned().collect();
    page.connects = Connects::from_vec(kept);
    for (command, params) in [
        ("shape.move", json!({"ids": [2], "dx": 1, "dy": 0.5})),
        ("shape.rotate", json!({"ids": [2], "by": 30})),
        ("page.relayout", json!({})),
        ("connector.reset", json!({"ids": [3]})),
        ("connector.style", json!({"ids": [3], "style": "straight"})),
        ("connector.reconnect", json!({"id": 3, "end": "end", "target": {"x": 5, "y": 2}})),
    ] {
        let mut s = crate::Session::with_test_document(doc.clone()).unwrap();
        let answer = s.execute(command, &params);
        assert!(answer.is_ok(), "{command} is refused: {answer:?}");
        let after = s.document().unwrap();
        let reader = Reader::new(after);
        let sheet = SheetRef::Shape(after.find_shape(Owner::Page(1), 3).unwrap());
        assert!(
            (reader.number(&sheet, "BeginX") - saved.0).abs() < 1.0e-6 && (reader.number(&sheet, "BeginY") - saved.1).abs() < 1.0e-6,
            "{command}"
        );
    }
}

/// An end named on a shape that would make a loop is refused in words that say so, a point already on the shape or not.
#[test]
fn an_end_glued_by_its_shape_into_a_loop_is_refused_in_words_that_name_the_loop() {
    use serde_json::json;
    let mut s = session_with(&[
        ("connector.add", json!({"from": {"x": 1, "y": 2}, "to": {"x": 7, "y": 8}})),
        // An end glued to a connector gives it a point, so that a later end can name the connector alone: 2 hangs on 1, and 3 on 2.
        ("connector.add", json!({"from": {"x": 7, "y": 2}, "to": {"id": 1, "x": 4, "y": 5}})),
        ("connector.add", json!({"from": {"x": 9, "y": 2}, "to": {"id": 2, "x": 5.5, "y": 3.5}})),
    ]);
    for (params, words) in [
        (json!({"id": 1, "end": "end", "target": {"id": 1}}), "not glued to its own line"),
        (json!({"id": 1, "end": "end", "target": {"id": 2}}), "would make a loop"),
    ] {
        let refused = s.execute("connector.reconnect", &params).unwrap_err().to_string();
        assert!(refused.contains(words), "{params}: {refused}");
    }
}

/// After each command that changes the path of a connector, every end glued to a point of it lies on its line.
#[test]
fn every_end_glued_to_a_connector_lies_on_it_after_each_command_that_changes_its_path() {
    use serde_json::json;
    let drawn = [
        ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1, 1], [2, 2]]})),
        ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[7, 7], [8, 8]]})),
        ("connector.add", json!({"from": {"id": 1}, "to": {"id": 2}})),
        ("connector.add", json!({"from": {"x": 1, "y": 8}, "to": {"id": 3, "x": 4, "y": 4.5}})),
        ("connector.add", json!({"from": {"id": 3, "x": 5, "y": 5}, "to": {"x": 8, "y": 1}})),
    ];
    // A leg moved by hand is not here: its rows are.
    for (command, params) in [
        ("shape.move", json!({"ids": [2], "dx": 1, "dy": -0.5})),
        ("shape.move", json!({"ids": [1], "dx": -0.5, "dy": 1})),
        ("shape.move", json!({"ids": [3], "dx": 0.5, "dy": 0.5})),
        ("connector.reroute", json!({"ids": [3], "mode": "freely"})),
        ("connector.reverse_ends", json!({"ids": [3]})),
        ("connector.style", json!({"ids": [3], "style": "straight"})),
        ("connector.style", json!({"ids": [3], "style": "curved"})),
        ("connector.reset", json!({"ids": [3]})),
        ("page.relayout", json!({})),
        ("page.set_routing", json!({"style": "straight"})),
    ] {
        let mut s = session_with(&drawn);
        s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"));
        let doc = s.document().unwrap();
        let reader = Reader::new(doc);
        // The drawn path, and not the corners of a route: a curved connector has none to give.
        let path = crate::draw::connector_glue::DrawnPath::of(&reader, &reader.find(1, 3).unwrap(), 1.0).unwrap();
        let glued: Vec<(u32, bool)> = doc
            .page(1)
            .unwrap()
            .connects
            .iter()
            .filter(|c| c.to_sheet == 3)
            .map(|c| (c.from_sheet, c.from_cell.as_deref().is_some_and(|name| name.starts_with("Begin"))))
            .collect();
        assert_eq!(glued.len(), 2, "{command} {params}: {glued:?}");
        for (id, begin) in glued {
            let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap());
            let (x, y) = if begin { ("BeginX", "BeginY") } else { ("EndX", "EndY") };
            let end = (reader.number(&sheet, x), reader.number(&sheet, y));
            let (on, _) = path.nearest(end).unwrap();
            assert!((on.0 - end.0).hypot(on.1 - end.1) < 1.0e-2, "{command} {params}: the end of {id} at {end:?} is off the line {path:?}");
        }
    }
}
