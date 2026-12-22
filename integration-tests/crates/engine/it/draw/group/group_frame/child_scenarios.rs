use diacraft_engine::History;
use diacraft_engine::Session;
use serde_json::json;

use super::{PAGE, chains_drawing, change_group, give_a_connection_point, id_named, made, open_big_group};
use crate::run;
use crate::support::odg_build::Dir;

/// A group of 5,000 rectangles, one member moved past the group's left edge again and again, each move rewriting every member. The
/// history holds what its budget says and no more, and the undo past it is refused in words.
pub(super) fn history_or_unbounded(scenario: &str, moves: usize) -> String {
    let (_dir, mut s) = open_big_group(5_000);
    let doc = s.document().unwrap();
    let (m0, m1) = (id_named(doc, "m0"), id_named(doc, "m1"));
    if scenario == "unbounded" {
        // The old behaviour, for a person to see: a count of 1,000 steps and no byte budget. It aborts at about 137 moves.
        s.set_history_limits(1_000, u64::MAX);
    }
    for k in 0..moves {
        let id = if k % 2 == 0 { m0 } else { m1 };
        run(&mut s, "shape.move", json!({ "ids": [id], "dx": -0.5 - k as f64, "dy": 0.0, "page": PAGE }));
    }
    let history = s.history().unwrap();
    let (held, steps, cut) = (history.undo_bytes(), history.undo_len(), history.undo_was_cut());
    if scenario == "history" {
        assert!(held <= 2 * History::DEFAULT_BYTES, "the history holds {held} bytes past its budget of {}", History::DEFAULT_BYTES);
        assert!(steps < moves && cut, "{steps} steps of {moves} moves, cut: {cut}");
        // Back through the steps that are left, and then the words.
        let mut undone = 0;
        loop {
            match s.execute("edit.undo", &json!({})) {
                Ok(_) => undone += 1,
                Err(e) => {
                    assert!(e.to_string().contains("the older steps were let go"), "{e}");
                    break;
                }
            }
        }
        assert_eq!(undone, steps);
    }
    format!("moves={moves} steps_kept={steps} bytes_held={held}")
}

/// The scan's first finding: a group with 100,000 rows of its own geometry and a member moved out. The group is left before a row is read, and said.
pub(super) fn own_rows() -> String {
    let (_dir, mut s) = open_big_group(1_000);
    let (m0, group) = (id_named(s.document().unwrap(), "m0"), id_named(s.document().unwrap(), "G"));
    change_group(&mut s, group, |shape| {
        let mut section = diacraft_doc::Section::new("Geometry", Some(0));
        for k in 0..100_000_u32 {
            let mut cells = diacraft_doc::Cells::new();
            for name in ["X", "Y"] {
                cells.insert(diacraft_doc::CellName::new(name), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("1")));
            }
            section.rows.push(std::sync::Arc::new(diacraft_doc::Row {
                ix: Some(k),
                row_type: Some(std::sync::Arc::from("LineTo")),
                cells,
                ..diacraft_doc::Row::default()
            }));
        }
        std::sync::Arc::make_mut(&mut shape.sheet).sections.push(std::sync::Arc::new(section));
    });
    let answer = run(&mut s, "shape.move", json!({ "ids": [m0], "dx": -1.0, "dy": 0.0, "page": PAGE }));
    let why = answer["groups_left"][0]["why"].as_str().unwrap_or_else(|| panic!("no group left in {answer}")).to_owned();
    // The group a `.odg` is read into has four rows of its own, besides the 100,000.
    assert!(why.contains("it has 100004 rows of its own"), "{why}");
    format!("left=1 why={why}")
}

/// The scan's second finding: a page of thousands of groups, three deep, a member of each moved in one command: some are refitted, the rest are said.
pub(super) fn many_groups() -> String {
    let dir = Dir::new();
    let path = dir.write("a.odg", &chains_drawing(3_000));
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    let ids: Vec<u32> = (0..3_000).map(|k| id_named(s.document().unwrap(), &format!("a{k}"))).collect();
    let t = std::time::Instant::now();
    let answer = run(&mut s, "shape.move", json!({ "ids": ids, "dx": -0.05, "dy": 0.0, "page": PAGE }));
    let took = t.elapsed().as_millis();
    let listed = answer["groups_left"].as_array().map_or(0, Vec::len);
    let unlisted = answer["groups_left_unlisted"].as_u64().unwrap_or(0) as usize;
    // Each group of a file has rows of its own: the 20,000 rows of the edit's allowance are those of 1,666 chains of three groups and two of the next, and the
    // 834 chains from there to the 2,500 that the 10,000 members of the allowance read (2, 1 and 1 for a chain) are left at their inner group (the groups round it
    // see it as it was, and are not asked for), and the 500 chains after them are left at each of their three groups: 834 + 1,500.
    assert_eq!(listed + unlisted, 834 + 500 * 3, "{answer}");
    format!("left={} move_ms={took}", listed + unlisted)
}

/// The scan's third finding: 5,000 connectors glued to one group whose frame a member's move changes: the most are routed again, the others are said.
pub(super) fn connectors() -> String {
    let (_dir, mut s) = open_big_group(2);
    let (m0, group, far) = (id_named(s.document().unwrap(), "m0"), id_named(s.document().unwrap(), "G"), id_named(s.document().unwrap(), "far"));
    give_a_connection_point(&mut s, group);
    let wire = made(&run(&mut s, "connector.add", json!({ "from": { "id": far, "point": 1 }, "to": { "id": group, "point": 0 }, "page": PAGE })));
    s.edit("many connectors", |doc| {
        let page = doc.pages.get_mut(0).map(std::sync::Arc::make_mut).expect("a first page");
        let original = page.shapes.iter().find(|x| x.id == wire).cloned().expect("the connector");
        let rows: Vec<diacraft_doc::Connect> = page.connects.iter().filter(|c| c.from_sheet == wire).cloned().collect();
        let mut connects: Vec<diacraft_doc::Connect> = page.connects.iter().cloned().collect();
        let first = page.shapes.iter().map(|x| x.id).max().unwrap_or(0) + 1;
        for k in 0..4_999 {
            page.shapes.push(std::sync::Arc::new(diacraft_doc::Shape { id: first + k, ..(*original).clone() }));
            connects.extend(rows.iter().map(|c| diacraft_doc::Connect { from_sheet: first + k, ..c.clone() }));
        }
        page.connects = diacraft_doc::Connects::from_vec(connects);
        Ok(())
    })
    .unwrap();
    let t = std::time::Instant::now();
    let answer = run(&mut s, "shape.move", json!({ "ids": [m0], "dx": -1.0, "dy": 0.0, "page": PAGE }));
    let took = t.elapsed().as_millis();
    let listed = answer["groups_left"].as_array().map_or(0, Vec::len);
    let unlisted = answer["groups_left_unlisted"].as_u64().unwrap_or(0) as usize;
    assert!(answer["groups_left"].as_array().is_some_and(|l| l.iter().all(|e| e["kind"] == "connector")), "{answer}");
    // At the most 500 are routed again (a try each) and every other one is said; or the budget did not cover the routing and all are said.
    let said = listed + unlisted;
    assert!((5_000 - 500..=5_000).contains(&said), "{said} connectors said: {answer}");
    format!("not_routed={said} move_ms={took}")
}
