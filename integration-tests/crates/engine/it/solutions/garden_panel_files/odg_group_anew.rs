//! A group of an opened `.odg` that the writer writes anew (every member was made again: a chart's family, Change Shape on a position) is named by the rule a new
//! group has, so that DiaCraft's document file can find its data by it. The helpers that compare the drawing the session holds with the file read again are the parent's.

use super::*;
use crate::support::odg_build::{Drawing, part_of};

/// Both acts that make every member of a position again.
const ACTS: [(&str, Edit); 2] = [("a chart's family changed", change_family), ("Change Shape on a position", change_shape)];

/// The group shapes at the top level of the first page, by `ID`, in the page's order.
fn groups_of(s: &Session) -> Vec<u32> {
    let doc = s.document().unwrap();
    doc.pages.get(0).unwrap().shapes.iter().filter(|x| !x.children.is_empty()).map(|x| x.id).collect()
}

fn change_family(s: &mut Session) {
    run(s, "orgchart.change_family", json!({ "family": "shaded", "layout": false }));
}

fn change_family_again(s: &mut Session) {
    run(s, "orgchart.change_family", json!({ "family": "round", "layout": false }));
}

/// Change Shape on the first position of the page, the executive: to a manager.
fn change_shape(s: &mut Session) {
    let page = page_id(s, 0);
    let id = groups_of(s)[0];
    run(s, "shape.change", json!({ "ids": [id], "master": "manager", "page": page }));
}

/// A drawing of `make`, saved as `.odg` in `dir`.
fn saved_as_odg(dir: &Dir, make: Edit) -> (Session, String) {
    let mut s = pinned();
    run(&mut s, "file.new", json!({}));
    make(&mut s);
    let path = dir.path("chart.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    (s, path)
}

/// The `draw:name` of every `draw:g` of the file, in its order: an empty word for a group with none.
fn group_names(path: &str) -> Vec<String> {
    let content = part_of(&std::fs::read(path).unwrap(), "content.xml");
    content
        .match_indices("<draw:g")
        .filter(|(at, found)| matches!(content[at + found.len()..].chars().next(), Some(' ' | '>')))
        .map(|(at, _)| {
            let tag = content[at..].split('>').next().unwrap();
            tag.split(" draw:name=\"").nth(1).map_or_else(String::new, |v| v.split('"').next().unwrap().to_owned())
        })
        .collect()
}

/// Every group of the file has a name, and no two groups the same one.
fn assert_named_and_unique(names: &[String], what: &str) {
    assert!(!names.is_empty(), "{what}: the file holds no group");
    let mut sorted = names.to_vec();
    sorted.sort();
    sorted.dedup();
    assert!(sorted.len() == names.len() && !names.iter().any(String::is_empty), "{what}: each group has a name of its own: {names:?}");
}

/// `file.save` of `s` into its file, which must say it saved, then the file read again against what `s` holds, a second save, and a save with no edit of a copy of the file read again: each
/// of the two must write the very same bytes as the first. (The file read again is a copy, so that `s` still stands on the file it wrote.)
fn save_and_hold(faults: &mut Vec<String>, s: &mut Session, path: &str, what: &str) {
    if let Err(e) = s.execute("file.save", &json!({})) {
        faults.push(format!("{what}: {e}"));
        return;
    }
    let first = std::fs::read(path).unwrap();
    run(s, "file.save", json!({}));
    assert_eq!(std::fs::read(path).unwrap(), first, "{what}: a second save writes what the first wrote");
    let copy = format!("{path}.copy.odg");
    std::fs::write(&copy, &first).unwrap();
    let mut read = opened(&copy);
    compare(faults, s.document().unwrap(), read.document().unwrap(), what);
    run(&mut read, "file.save", json!({}));
    assert_eq!(std::fs::read(&copy).unwrap(), first, "{what}: a save of the file read again, with no edit, writes what it read");
    assert_named_and_unique(&group_names(path), what);
}

/// **After a reopen**, each act saves, and the file read again holds every cell and the picture the session holds.
#[test]
fn each_act_after_an_odg_reopen_saves_the_drawing_the_session_holds() {
    let mut faults = Vec::new();
    for (what, act) in ACTS {
        let dir = Dir::new();
        let (_, path) = saved_as_odg(&dir, two_positions);
        let mut again = opened(&path);
        act(&mut again);
        save_and_hold(&mut faults, &mut again, &path, what);
    }
    assert_no_faults(&faults);
}

/// **In the session that made the file by Save As**, each act saves the same way.
#[test]
fn each_act_in_the_session_that_saved_as_odg_saves_too() {
    let mut faults = Vec::new();
    for (what, act) in ACTS {
        let dir = Dir::new();
        let (mut s, path) = saved_as_odg(&dir, two_positions);
        act(&mut s);
        save_and_hold(&mut faults, &mut s, &path, what);
    }
    assert_no_faults(&faults);
}

/// The names of a file's groups that are positions' own, not `Group_<ID>`.
fn own_names(names: &[String]) -> Vec<String> {
    names.iter().filter(|n| !n.starts_with("Group_")).cloned().collect()
}

/// Moves the first position of the page.
fn moved(s: &mut Session) {
    let first = groups_of(s)[0];
    move_by(s, 0, first, (0.25, 0.0));
}

/// **The names stay from save to save**: a save that follows an act, with no further act, writes the same names, in the same session and after a reopen. A further act makes the groups
/// inside a position again, which are new shapes with new `ID`s and so new `Group_<ID>`s, and the positions keep the names they have.
#[test]
fn a_group_written_anew_keeps_the_name_it_was_first_given() {
    let mut faults = Vec::new();
    let dir = Dir::new();
    let (_, path) = saved_as_odg(&dir, two_positions);
    let mut again = opened(&path);
    change_family(&mut again);
    save_and_hold(&mut faults, &mut again, &path, "the first change");
    let names = group_names(&path);
    moved(&mut again);
    save_and_hold(&mut faults, &mut again, &path, "a move in the same session");
    assert_eq!(group_names(&path), names, "a move in the same session");
    let mut third = opened(&path);
    moved(&mut third);
    save_and_hold(&mut faults, &mut third, &path, "a move after another reopen");
    assert_eq!(group_names(&path), names, "a move after another reopen");
    change_family_again(&mut third);
    save_and_hold(&mut faults, &mut third, &path, "a second change of family");
    assert_eq!(own_names(&group_names(&path)), own_names(&names), "the positions keep their names");
    assert_eq!(group_names(&path).len(), names.len(), "as many groups as before");
    assert_no_faults(&faults);
}

/// Names the first position of the page `Chief`.
fn named_position(s: &mut Session) {
    two_positions(s);
    let id = groups_of(s)[0];
    let page = page_id(s, 0);
    s.edit("Test a name", |doc: &mut Document| {
        let at = doc.find_shape(Owner::Page(page), id).unwrap();
        let shape = std::sync::Arc::make_mut(std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.get_mut(at.path[0] as usize).unwrap());
        shape.name = Some("Chief".into());
        shape.name_u = Some("Chief".into());
        Ok(())
    })
    .unwrap();
}

/// **A group with a name of its own keeps it** when it is written anew.
#[test]
fn a_group_with_a_name_of_its_own_keeps_it_when_it_is_written_anew() {
    let mut faults = Vec::new();
    for (what, act) in ACTS {
        let dir = Dir::new();
        let (_, path) = saved_as_odg(&dir, named_position);
        assert!(group_names(&path).contains(&"Chief".to_owned()), "{what}: the name is saved");
        let mut again = opened(&path);
        act(&mut again);
        save_and_hold(&mut faults, &mut again, &path, what);
        assert!(group_names(&path).contains(&"Chief".to_owned()), "{what}: {:?}", group_names(&path));
    }
    assert_no_faults(&faults);
}

/// Two positions joined by a connector, the first held by a container, and a rectangle whose width is half of the first position's.
fn linked_to_a_position(s: &mut Session) {
    two_positions(s);
    let page = page_id(s, 0);
    let ids = groups_of(s);
    run(s, "connector.add", json!({ "from": { "id": ids[0] }, "to": { "id": ids[1] } }));
    run(s, "container.add", json!({ "ids": [ids[0]], "heading": "Team" }));
    let rect = id_in(&run(s, "shape.drop", json!({ "master": "rectangle", "page": page, "x": 7.0, "y": 2.0 })));
    run(s, "sheet.set_cell", json!({ "id": rect, "page": page, "cell": "Width", "formula": format!("Sheet.{}!Width*0.5", ids[0]) }));
}

/// The `ID` of the shape whose `Width` formula names another shape: the rectangle.
fn follower(s: &Session) -> u32 {
    let doc = s.document().unwrap();
    doc.pages
        .get(0)
        .unwrap()
        .shapes
        .iter()
        .find(|x| x.sheet.cell("Width").and_then(|c| c.formula.text()).is_some_and(|f| f.contains("Sheet.")))
        .unwrap_or_else(|| panic!("no formula that names a shape"))
        .id
}

/// The `ID`s of the containers that hold the shape `id`.
fn holders(s: &mut Session, id: u32) -> Vec<Value> {
    let page = page_id(s, 0);
    run(s, "container.info", json!({ "ids": [id], "page": page }))["held_by"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|h| h["containers"].as_array().cloned().unwrap_or_default())
        .collect()
}

/// **What names a position by its `ID` keeps working** after it is written anew and the file is read again: the glued connector follows the position, the container holds it, and the
/// formula that names it follows its width.
#[test]
fn glue_a_container_and_a_formula_that_name_a_position_written_anew_keep_working() {
    for (what, act) in ACTS {
        let mut faults = Vec::new();
        let dir = Dir::new();
        let (_, path) = saved_as_odg(&dir, linked_to_a_position);
        let mut again = opened(&path);
        act(&mut again);
        save_and_hold(&mut faults, &mut again, &path, what);
        assert_no_faults(&faults);
        let mut read = opened(&path);
        // The glue and the formula are the file's: the connector's ends and the rectangle's formula name the position by what the file read again calls it.
        let (top, rect) = (groups_of(&read)[0], follower(&read));
        assert_eq!(glued(&read, 0), 2, "{what}: both ends of the connector are glued");
        assert!(!holders(&mut read, top).is_empty(), "{what}: the container holds the position");
        let formula = direct_formula(&read, rect, "Width");
        assert!(formula.contains(&format!("Sheet.{top}!Width")), "{what}: {formula}");
        // They work as in the session that has not reopened: the position moved takes the connector's end along, and widened, the rectangle follows it.
        for s in [&mut again, &mut read] {
            let top = groups_of(s)[0];
            move_by(s, 0, top, (1.0, -0.5));
        }
        let mut faults = Vec::new();
        compare(&mut faults, again.document().unwrap(), read.document().unwrap(), &format!("{what}, then moved"));
        assert_no_faults(&faults);
        // Widened, the members of a position read from an `.odg` keep their sizes (the file holds them as values, as after any Save As), so only what names the position is held.
        for s in [&mut again, &mut read] {
            let page = page_id(s, 0);
            let (top, rect) = (groups_of(s)[0], follower(s));
            run(s, "sheet.set_cell", json!({ "id": top, "page": page, "cell": "Width", "formula": "3 in" }));
            assert!((number_of(s, 0, rect, "Width") - 1.5).abs() < 1e-6, "{what}: the rectangle follows: {}", number_of(s, 0, rect, "Width"));
        }
        assert_eq!(ends(&read, 0), ends(&again, 0), "{what}: the connector's ends follow the width");
    }
}

fn direct_formula(s: &Session, id: u32, cell: &str) -> String {
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    doc.shape(&at).unwrap().sheet.cell(cell).and_then(|c| c.formula.text()).unwrap_or_default().to_owned()
}

/// A drawing of another program's: a group with no name, which only its two members fill.
fn of_another_program() -> Vec<u8> {
    Drawing::new()
        .page(concat!(
            r#"<draw:g><draw:rect draw:style-name="gr1" svg:x="3cm" svg:y="3cm" svg:width="4cm" svg:height="2cm"/>"#,
            r#"<draw:rect draw:style-name="gr2" svg:x="3cm" svg:y="5cm" svg:width="4cm" svg:height="1cm"/></draw:g>"#
        ))
        .bytes()
}

/// Gives the first group of the first page new members, every one with an `ID` no shape of the file has, and a cell of the group's own: what a command that makes a group's members
/// again does to a group that holds data. (No command changes a group of another program's that way: Change Shape refuses a group of shapes of one's own.)
fn make_again(s: &mut Session) {
    let page = page_id(s, 0);
    let id = groups_of(s)[0];
    s.edit("Test members made again", |doc: &mut Document| {
        let at = doc.find_shape(Owner::Page(page), id).unwrap();
        let shape = std::sync::Arc::make_mut(std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.get_mut(at.path[0] as usize).unwrap());
        let made: Vec<std::sync::Arc<Shape>> = shape
            .children
            .iter()
            .enumerate()
            .map(|(k, member)| {
                let mut copy = (**member).clone();
                copy.id = 900 + u32::try_from(k).unwrap();
                std::sync::Arc::new(copy)
            })
            .collect();
        shape.edit_members(|list| *list = diacraft_doc::ShapeList::from_vec(made));
        std::sync::Arc::make_mut(&mut shape.sheet)
            .cells
            .insert(CellName::new("Cost"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("1")));
        Ok(())
    })
    .unwrap();
}

/// **A nameless group of another program's file** that is only moved stays as the file had it, and one whose members are all made again and that holds data of its own is named after its `ID`.
#[test]
fn a_nameless_group_of_another_programs_file_is_named_only_when_it_is_written_anew() {
    let dir = Dir::new();
    let path = dir.write("other.odg", &of_another_program());
    let mut s = opened(&path);
    let first = groups_of(&s)[0];
    move_by(&mut s, 0, first, (0.5, 0.0));
    run(&mut s, "file.save", json!({}));
    assert_eq!(group_names(&path), [""], "a moved group with nothing of its own is given no name");
    let mut s = opened(&path);
    let id = groups_of(&s)[0];
    make_again(&mut s);
    let mut faults = Vec::new();
    save_and_hold(&mut faults, &mut s, &path, "another program's group made again");
    assert_no_faults(&faults);
    assert_eq!(group_names(&path), [format!("Group_{id}")]);
}
