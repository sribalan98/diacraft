//! A door in a wall slides along it, whichever command moves it, and a move of many costs no recalculation for each.

use diacraft_doc::{FormulaSlot, Owner};
use diacraft_engine::Session;
use serde_json::json;

use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::{blank_session, run};

/// Whether the door's place is worked out of its wall: `PinX` and `PinY` hold formulas.
fn is_held(s: &Session, door: u32) -> bool {
    let d = doc(s);
    let shape = d.shape(&d.find_shape(Owner::Page(1), door).unwrap()).unwrap();
    ["PinX", "PinY"].iter().all(|cell| shape.sheet.cell(cell).is_some_and(|c| c.formula != FormulaSlot::Absent))
}

#[test]
fn a_door_moved_along_its_wall_by_any_command_stays_held_by_the_wall() {
    let mut lost = Vec::new();
    for command in ["shape.move", "shape.align", "shape.place"] {
        let mut s = blank_session();
        drop_shape(&mut s, "walls-doors-windows.wall", 5.0, 4.0);
        let door = drop_shape(&mut s, "walls-doors-windows.door", 5.0, 4.0);
        let mark = drop_shape(&mut s, "rectangle", 5.2, 7.0);
        assert!(is_held(&s, door), "a door dropped on a wall sits in it");
        let params = match command {
            "shape.move" => json!({"ids": [door], "dx": 0.2, "dy": 0.0, "page": 1}),
            "shape.align" => json!({"ids": [mark, door], "how": "center", "page": 1}),
            _ => json!({"ids": [door], "x": 5.2, "y": 4.0, "page": 1}),
        };
        run(&mut s, command, params);
        if !is_held(&s, door) {
            lost.push(command);
        }
    }
    assert_eq!(lost, Vec::<&str>::new(), "the commands after which the door is no longer held by its wall");
}

/// The recalculations a move of `pairs` walls, each with a door, makes.
fn commits_of_a_move(pairs: u32) -> u64 {
    let mut s = blank_session();
    let mut ids = Vec::new();
    for at in 0..pairs {
        let (x, y) = (1.5 + 2.0 * f64::from(at % 4), 1.0 + f64::from(at / 4));
        ids.push(drop_shape(&mut s, "walls-doors-windows.wall", x, y));
        ids.push(drop_shape(&mut s, "walls-doors-windows.door", x, y));
    }
    diacraft_calc::work::reset();
    run(&mut s, "shape.move", json!({"ids": ids, "dx": 0.1, "dy": 0.0, "page": 1}));
    diacraft_calc::work::commits()
}

#[test]
fn a_move_of_many_walls_and_doors_makes_no_recalculation_for_each_door() {
    let (few, many) = (commits_of_a_move(2), commits_of_a_move(16));
    assert!(many <= few + 4, "a move of 2 walls and doors made {few} recalculations, and one of 16 made {many}");
}

/// The dimension of a wall taken together with the wall is still the wall's afterwards: a length typed into it is the wall's.
#[test]
fn a_dimension_moved_copied_or_ungrouped_with_its_wall_still_gives_the_wall_its_length() {
    let edits = [("shape.move", json!({"dx": 1.0, "dy": 1.0})), ("shape.duplicate", json!({})), ("shape.group", json!({}))];
    let mut lost = Vec::new();
    for (command, mut params) in edits {
        let mut s = blank_session();
        let mut wall = drop_shape(&mut s, "walls-doors-windows.wall", 5.0, 4.0);
        run(&mut s, "shape.run_action", json!({"id": wall, "row": "AddaDimension", "page": 1}));
        let mut dimension = doc(&s).page(1).unwrap().shapes.iter().map(|shape| shape.id).filter(|id| *id != wall).min().unwrap();
        params["ids"] = json!([wall, dimension]);
        params["page"] = json!(1);
        let answer = run(&mut s, command, params);
        if command == "shape.duplicate" {
            [wall, dimension] = serde_json::from_value(answer["ids"].clone()).unwrap();
        } else if command == "shape.group" {
            run(&mut s, "shape.ungroup", json!({"ids": [answer["id"]], "page": 1}));
        }
        run(&mut s, "shape.set_text", json!({"id": dimension, "text": "5 in", "page": 1}));
        let length = run(&mut s, "shape.placement", json!({"ids": [wall], "page": 1}))["shapes"][0]["length"].as_f64().unwrap();
        if (length - 5.0).abs() > 1e-6 {
            lost.push((command, length));
        }
    }
    assert_eq!(lost, Vec::<(&str, f64)>::new(), "the commands after which 5 in typed into the dimension is not the wall's length");
}

/// A wall and its door taken together, as the walls of a room are: the door is still the wall's after the edit, and the door of a copy is the copied wall's.
#[test]
fn a_door_turned_mirrored_copied_or_ungrouped_with_its_wall_stays_held_by_it() {
    let edits = [
        ("shape.rotate", json!({"by": 30})),
        ("shape.flip", json!({"axis": "horizontal"})),
        ("shape.duplicate", json!({})),
        ("shape.group", json!({})),
    ];
    let mut lost = Vec::new();
    for (command, mut params) in edits {
        let mut s = blank_session();
        let wall = drop_shape(&mut s, "walls-doors-windows.wall", 5.0, 4.0);
        let mut door = drop_shape(&mut s, "walls-doors-windows.door", 5.2, 4.0);
        params["ids"] = json!([wall, door]);
        params["page"] = json!(1);
        let answer = run(&mut s, command, params);
        if command == "shape.duplicate" {
            door = serde_json::from_value(answer["ids"][1].clone()).unwrap();
        } else if command == "shape.group" {
            run(&mut s, "shape.ungroup", json!({"ids": [answer["id"]], "page": 1}));
        }
        if !is_held(&s, door) {
            lost.push(command);
        }
    }
    assert_eq!(lost, Vec::<&str>::new(), "the commands (a group is taken apart again) after which the door is no longer held by its wall");
}

/// Where the pin of the shape `id` is.
fn pin(s: &Session, id: u32) -> (f64, f64) {
    (num(doc(s), id, "PinX"), num(doc(s), id, "PinY"))
}

/// Moves `wall` alone and says whether `door` went just as far.
fn goes_with(s: &mut Session, wall: u32, door: u32) -> bool {
    let was = pin(s, door);
    run(s, "shape.move", json!({"ids": [wall], "dx": 0.5, "dy": 0.25, "page": 1}));
    let now = pin(s, door);
    (now.0 - was.0 - 0.5).abs() < 1e-6 && (now.1 - was.1 - 0.25).abs() < 1e-6
}

#[test]
fn a_wall_moved_after_an_edit_of_it_and_its_door_takes_the_door_with_it_and_each_edit_is_taken_back() {
    let edits = [
        ("shape.rotate", json!({"by": 30})),
        ("shape.flip", json!({"axis": "horizontal"})),
        ("shape.flip", json!({"axis": "vertical"})),
        ("shape.duplicate", json!({})),
        // A copy laid nearly on top of the original: its door is the copied wall's.
        ("shape.move_by", json!({"dx": 0.02, "dy": 0.0, "duplicate": true})),
        ("edit.paste", json!({})),
        ("shape.group", json!({})),
        ("shape.resize", json!({"x": 1.0, "y": 2.0, "width": 8.0, "height": 3.0})),
    ];
    let mut lost = Vec::new();
    for (command, mut params) in edits {
        let mut s = blank_session();
        let mut wall = drop_shape(&mut s, "walls-doors-windows.wall", 5.0, 4.0);
        let mut door = drop_shape(&mut s, "walls-doors-windows.door", 5.2, 4.0);
        let start = doc(&s).clone();
        params["ids"] = json!([wall, door]);
        params["page"] = json!(1);
        if command == "edit.paste" {
            run(&mut s, "edit.copy", json!({"ids": [wall, door], "page": 1}));
            params = json!({"page": 1});
        }
        let answer = run(&mut s, command, params);
        // The edit, and the move after it.
        let mut steps = 2;
        if command == "shape.group" {
            run(&mut s, "shape.ungroup", json!({"ids": [answer["id"]], "page": 1}));
            steps = 3;
        } else if let Ok(copies) = serde_json::from_value::<[u32; 2]>(answer["ids"].clone())
            && command != "shape.rotate"
            && command != "shape.flip"
            && command != "shape.resize"
        {
            [wall, door] = copies;
        }
        if !is_held(&s, door) || !goes_with(&mut s, wall, door) {
            lost.push(command);
            continue;
        }
        for _ in 0..steps {
            run(&mut s, "edit.undo", json!({}));
        }
        assert_eq!(*doc(&s), start, "{command} is taken back whole");
    }
    assert_eq!(lost, Vec::<&str>::new(), "the commands after which the door does not go with its wall");
}

#[test]
fn a_switch_mirrored_with_its_wall_is_on_the_mirrored_side_of_it() {
    let mut wrong = Vec::new();
    for (axis, x_sign, y_sign) in [("horizontal", -1.0, 1.0), ("vertical", 1.0, -1.0)] {
        let mut s = blank_session();
        let wall = drop_shape(&mut s, "walls-doors-windows.wall", 5.0, 4.0);
        let switch = drop_shape(&mut s, "electrical-telecom.switches", 5.4, 4.05);
        assert!(is_held(&s, switch), "a switch dropped by a wall sits against it");
        let from_wall = |s: &Session| (pin(s, switch).0 - pin(s, wall).0, pin(s, switch).1 - pin(s, wall).1);
        let was = from_wall(&s);
        run(&mut s, "shape.flip", json!({"ids": [wall, switch], "axis": axis, "page": 1}));
        let now = from_wall(&s);
        if (now.0 - x_sign * was.0).abs() > 1e-6 || (now.1 - y_sign * was.1).abs() > 1e-6 || !is_held(&s, switch) || !goes_with(&mut s, wall, switch)
        {
            wrong.push((axis, was, now));
        }
    }
    assert_eq!(wrong, Vec::new(), "the flips that did not mirror the switch with its wall (where it was from the wall's pin, and where it is)");
}

#[test]
fn a_dimension_turned_mirrored_resized_or_pasted_with_its_wall_still_gives_the_wall_its_length() {
    let edits = [
        ("shape.rotate", json!({"by": 30})),
        ("shape.flip", json!({"axis": "vertical"})),
        ("shape.resize", json!({"x": 1.0, "y": 2.0, "width": 8.0, "height": 3.0})),
        ("edit.paste", json!({})),
    ];
    let mut lost = Vec::new();
    for (command, mut params) in edits {
        let mut s = blank_session();
        let mut wall = drop_shape(&mut s, "walls-doors-windows.wall", 5.0, 4.0);
        run(&mut s, "shape.run_action", json!({"id": wall, "row": "AddaDimension", "page": 1}));
        let mut dimension = doc(&s).page(1).unwrap().shapes.iter().map(|shape| shape.id).filter(|id| *id != wall).min().unwrap();
        params["ids"] = json!([wall, dimension]);
        params["page"] = json!(1);
        if command == "edit.paste" {
            run(&mut s, "edit.copy", json!({"ids": [wall, dimension], "page": 1}));
            params = json!({"page": 1});
        }
        let answer = run(&mut s, command, params);
        if command == "edit.paste" {
            [wall, dimension] = serde_json::from_value(answer["ids"].clone()).unwrap();
        }
        run(&mut s, "shape.set_text", json!({"id": dimension, "text": "5 in", "page": 1}));
        let length = run(&mut s, "shape.placement", json!({"ids": [wall], "page": 1}))["shapes"][0]["length"].as_f64().unwrap();
        if (length - 5.0).abs() > 1e-6 {
            lost.push((command, length));
        }
    }
    assert_eq!(lost, Vec::<(&str, f64)>::new(), "the commands after which 5 in typed into the dimension is not the wall's length");
}

#[test]
fn a_door_given_a_new_pin_by_a_cell_sits_in_the_wall_under_it_or_lets_go() {
    let mut s = blank_session();
    let wall = drop_shape(&mut s, "walls-doors-windows.wall", 5.0, 4.0);
    let door = drop_shape(&mut s, "walls-doors-windows.door", 5.0, 4.0);
    run(&mut s, "sheet.set_cell", json!({"id": door, "cell": "PinX", "formula": "5.3 in", "page": 1}));
    assert!(is_held(&s, door), "a door given a pin on its wall is put in it again");
    assert!(goes_with(&mut s, wall, door));
    run(&mut s, "sheet.set_cell", json!({"id": door, "cell": "PinY", "formula": "7 in", "page": 1}));
    assert!(!is_held(&s, door), "a door given a pin where no wall is lets go");
    assert!(!goes_with(&mut s, wall, door));
}

/// A group that takes dropped shapes and lies over a wall takes no door: the door has no `IsDropSource`, so it sits in the wall.
#[test]
fn a_door_dropped_on_a_wall_under_a_group_that_takes_drops_sits_in_the_wall() {
    let mut s = blank_session();
    drop_shape(&mut s, "walls-doors-windows.wall", 5.0, 4.0);
    let parts = [drop_shape(&mut s, "rectangle", 4.0, 4.0), drop_shape(&mut s, "rectangle", 6.0, 4.0)];
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": parts, "page": 1})));
    run(&mut s, "shape.set_behavior", json!({"ids": [group], "takes_drops": true, "page": 1}));
    let params = json!({"master": "walls-doors-windows.door", "page": 1, "x": 5.0, "y": 4.0, "into_group": group});
    let answer = run(&mut s, "shape.drop", params);
    assert!(is_held(&s, id_of(&answer)), "{answer}");
}
