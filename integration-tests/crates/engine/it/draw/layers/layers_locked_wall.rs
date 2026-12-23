//! A wall on a locked layer takes and loses a door, and draws its opening, like any other wall.

use diacraft_doc::{CellAddr, FormulaSlot, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::id_of;
use crate::{blank_session, check_session, run};

/// The wall's `Geometry` sections as the resolver gives them: for each section its `IX`, its flags and its rows with their cell values.
type Outline = Vec<(Option<u32>, Vec<(String, Option<String>)>, Vec<(String, Vec<(String, String)>)>)>;

/// A blank page with the wall `walls-shell-structure.wall` at (4, 4) on the layer `Frozen`, locked when `lock` is true. → the session and the wall.
fn wall_on_layer(lock: bool) -> (Session, u32) {
    let mut s = blank_session();
    let wall = id_of(&call(&mut s, "shape.drop", json!({"master": "walls-shell-structure.wall", "page": 1, "x": 4.0, "y": 4.0})));
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [wall], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": lock}));
    (s, wall)
}

/// Runs a command that must answer `Ok` and checks the session after it. → the answer.
fn call(s: &mut Session, command: &str, params: Json) -> Json {
    let answer = s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"));
    check_session(s).unwrap_or_else(|e| panic!("{command} {params}: {e}"));
    answer
}

/// The wall's outline: its effective `Geometry` sections, with their flags and rows.
fn outline(s: &Session, wall: u32) -> Outline {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), wall).unwrap_or_else(|| panic!("no shape {wall}"));
    let sheet = SheetRef::Shape(at);
    let res = Resolver::new(doc);
    let keys = res.effective_sections(&sheet, "Geometry").unwrap_or_default();
    keys.into_iter()
        .map(|key| {
            let flags = ["NoShow", "NoFill", "NoLine", "NoSnap", "NoQuickDrag"]
                .into_iter()
                .map(|name| {
                    let value = res
                        .resolve(&sheet, &CellAddr::in_section("Geometry", key.ix, name))
                        .and_then(|found| found.value.cell.and_then(|cell| cell.value.as_ref()).and_then(|value| value.number()));
                    (name.to_owned(), value.map(|n| format!("{n}")))
                })
                .collect();
            let rows = res
                .effective_rows(&sheet, &key)
                .unwrap_or_default()
                .into_iter()
                .map(|row| {
                    let cells = row
                        .cells
                        .into_iter()
                        .map(|(name, found)| {
                            let text = found.value.cell.and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned()).unwrap_or_default();
                            (name.to_string(), text)
                        })
                        .collect();
                    (row.row_type.map(|kind| kind.to_string()).unwrap_or_default(), cells)
                })
                .collect();
            (key.ix, flags, rows)
        })
        .collect()
}

/// Whether the door is held by the wall: its place cells are formulas naming the wall.
fn held_by(s: &Session, door: u32, wall: u32) -> bool {
    let doc = s.document().unwrap();
    let Some(at) = doc.find_shape(Owner::Page(1), door) else { return false };
    let Some(shape) = doc.shape(&at) else { return false };
    let names_wall = |cell: &str| matches!(shape.sheet.cell(cell).map(|cell| &cell.formula), Some(FormulaSlot::Local(found)) if found.source.contains(&format!("Sheet.{wall}!")));
    ["PinX", "PinY", "Angle", "Height"].into_iter().all(names_wall)
}

/// Whether the page holds no `Connect` record for the door.
fn no_records_of(s: &Session, door: u32) -> bool {
    let page = s.document().unwrap().page(1).unwrap();
    page.connects.iter().all(|connect| connect.from_sheet != door && connect.to_sheet != door)
}

/// A door dropped on a wall on a locked layer is held by the wall and gives it an opening, as on a wall not locked.
#[test]
fn a_door_dropped_on_a_wall_on_a_locked_layer_is_held_by_it_and_opens_it() {
    let mut outlines = Vec::new();
    for lock in [true, false] {
        let (mut s, wall) = wall_on_layer(lock);
        let before = outline(&s, wall);
        let door = id_of(&call(&mut s, "shape.drop", json!({"master": "walls-shell-structure.door", "page": 1, "x": 4.0, "y": 4.0})));
        assert!(held_by(&s, door, wall), "the door is held by the wall");
        let after = outline(&s, wall);
        assert_ne!(after, before, "the wall draws its opening");
        outlines.push(after);
    }
    assert_eq!(outlines[0], outlines[1], "the outline with the wall's layer locked is the control's");
}

/// A door dropped beside a wall on a locked layer and moved onto it is held by the wall and gives it an opening, as on a wall not locked.
#[test]
fn a_door_moved_onto_a_wall_on_a_locked_layer_is_held_by_it_and_opens_it() {
    let mut outlines = Vec::new();
    for lock in [true, false] {
        let (mut s, wall) = wall_on_layer(lock);
        let before = outline(&s, wall);
        let door = id_of(&call(&mut s, "shape.drop", json!({"master": "walls-shell-structure.door", "page": 1, "x": 4.0, "y": 7.0})));
        assert!(!held_by(&s, door, wall), "the door beside the wall is not held by it");
        assert_eq!(outline(&s, wall), before, "the wall is as it was before the door came");
        call(&mut s, "shape.move", json!({"ids": [door], "dx": 0.0, "dy": -3.0}));
        assert!(held_by(&s, door, wall), "the door moved onto the wall is held by it");
        let after = outline(&s, wall);
        assert_ne!(after, before, "the wall draws its opening");
        outlines.push(after);
    }
    assert_eq!(outlines[0], outlines[1], "the outline with the wall's layer locked is the control's");
}

/// A door dropped on a wall on a locked layer and moved away lets go, and the wall closes again, as on a wall not locked.
#[test]
fn a_door_moved_off_a_wall_on_a_locked_layer_lets_go_and_the_wall_closes() {
    let mut outlines = Vec::new();
    for lock in [true, false] {
        let (mut s, wall) = wall_on_layer(lock);
        let before = outline(&s, wall);
        let door = id_of(&call(&mut s, "shape.drop", json!({"master": "walls-shell-structure.door", "page": 1, "x": 4.0, "y": 4.0})));
        assert!(held_by(&s, door, wall), "the door dropped on the wall is held by it");
        assert_ne!(outline(&s, wall), before, "the wall draws its opening");
        call(&mut s, "shape.move", json!({"ids": [door], "dx": 0.0, "dy": 3.0}));
        assert!(!held_by(&s, door, wall), "the door moved off the wall lets go");
        assert!(no_records_of(&s, door), "the door keeps no record to the wall");
        let after = outline(&s, wall);
        assert_eq!(after, before, "the wall closes again");
        outlines.push(after);
    }
    assert_eq!(outlines[0], outlines[1], "the outline with the wall's layer locked is the control's");
}

/// A door dropped on a wall on a locked layer and deleted lets go, and the wall closes again, as on a wall not locked.
#[test]
fn a_door_deleted_from_a_wall_on_a_locked_layer_lets_go_and_the_wall_closes() {
    let mut outlines = Vec::new();
    for lock in [true, false] {
        let (mut s, wall) = wall_on_layer(lock);
        let before = outline(&s, wall);
        let door = id_of(&call(&mut s, "shape.drop", json!({"master": "walls-shell-structure.door", "page": 1, "x": 4.0, "y": 4.0})));
        assert!(held_by(&s, door, wall), "the door dropped on the wall is held by it");
        assert_ne!(outline(&s, wall), before, "the wall draws its opening");
        call(&mut s, "shape.delete", json!({"ids": [door]}));
        assert!(s.document().unwrap().find_shape(Owner::Page(1), door).is_none(), "the door is gone");
        assert!(no_records_of(&s, door), "the door keeps no record to the wall");
        let after = outline(&s, wall);
        assert_eq!(after, before, "the wall closes again");
        outlines.push(after);
    }
    assert_eq!(outlines[0], outlines[1], "the outline with the wall's layer locked is the control's");
}
