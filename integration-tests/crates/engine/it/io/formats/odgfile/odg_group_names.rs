//! A name that several groups of a page share, in an `.odg`: the first group keeps it, each other new one is written as `<name>_<ID>`, and DiaCraft reads
//! the name it was given back.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::{assert_clean, assert_new_file_clean};
use crate::run;
use crate::support::native_common::{opened, pinned};
use crate::support::odg_build::{DRAWING, Dir, Drawing, content_of, package, part_bytes, part_of, rect};

/// The `ID` a command answered with.
fn id(answer: &Value) -> u64 {
    answer["id"].as_u64().or_else(|| answer["ids"][0].as_u64()).unwrap_or_else(|| panic!("no ID in {answer}"))
}

/// Two new rectangles of the first page, made one group of this name. → the group's `ID`.
fn group(s: &mut Session, name: &str, x: f64) -> u64 {
    let page = first_page(s);
    let of =
        |s: &mut Session, y: f64| id(&run(s, "shape.draw", json!({ "page": page, "tool": "rectangle", "points": [[x, y], [x + 1.0, y + 0.75]] })));
    let members = [of(s, 3.0), of(s, 5.0)];
    let group = id(&run(s, "shape.group", json!({ "page": page, "ids": members })));
    run(s, "shape.rename", json!({ "page": page, "id": group, "name": name }));
    group
}

fn first_page(s: &Session) -> u32 {
    s.document().unwrap().pages.get(0).unwrap().id
}

/// A new drawing of a group named `Engine` and its duplicate, with the `ID`s of the two.
fn engines() -> (Session, u64, u64) {
    let mut s = pinned();
    let first = group(&mut s, "Engine", 2.0);
    let second = copy_of(&mut s, first);
    (s, first, second)
}

/// The `ID` of a duplicate of the shape.
fn copy_of(s: &mut Session, shape: u64) -> u64 {
    let page = first_page(s);
    id(&run(s, "shape.duplicate", json!({ "ids": [shape], "page": page, "dx": 3.0, "dy": 0.0 })))
}

/// The groups of the first page, back to front, each as its `ID`, its `Name` and its `NameU`.
fn groups(s: &Session) -> Vec<(u64, String, String)> {
    let doc = s.document().unwrap();
    let of = |name: &Option<std::sync::Arc<str>>| name.as_deref().unwrap_or_default().to_owned();
    doc.pages.get(0).unwrap().shapes.iter().filter(|g| !g.children.is_empty()).map(|g| (u64::from(g.id), of(&g.name), of(&g.name_u))).collect()
}

/// The names of the groups of the first page, back to front.
fn names(s: &Session) -> Vec<String> {
    groups(s).into_iter().map(|(_, _, name)| name).collect()
}

/// Each `ID` with one name as both its names.
fn named(groups: &[(u64, &str)]) -> Vec<(u64, String, String)> {
    groups.iter().map(|(id, name)| (*id, (*name).to_owned(), (*name).to_owned())).collect()
}

/// The `draw:name` of each `draw:g` of the drawing, in the order of the file.
fn drawn(content: &str) -> Vec<String> {
    let tags = content.split("<draw:g").skip(1).filter(|rest| rest.starts_with([' ', '>', '/']));
    tags.map(|rest| {
        rest.split('>').next().and_then(|tag| tag.split_once("draw:name=\"")).map_or("", |(_, name)| name.split('"').next().unwrap()).to_owned()
    })
    .collect()
}

/// The `name` and the `given` of each `group` entry of DiaCraft's document file that has the first, in its order.
fn entries(bytes: &[u8]) -> Vec<(String, Option<String>)> {
    let file = part_of(bytes, "DiaCraft/document.xml");
    let attr = |tag: &str, name: &str| tag.split_once(&format!(" {name}=\"")).map(|(_, rest)| rest.split('"').next().unwrap().to_owned());
    file.split("<diacraft:group ")
        .skip(1)
        .filter_map(|rest| rest.split('>').next())
        .map(|tag| (attr(tag, "name").unwrap(), attr(tag, "given")))
        .collect()
}

/// The file as another program leaves it: with this `content.xml`, and with DiaCraft's document file or without it.
fn rewritten(bytes: &[u8], content: &str, with_data: bool) -> Vec<u8> {
    let kept = ["styles.xml", "meta.xml", "DiaCraft/document.xml"].into_iter().filter(|name| with_data || !name.starts_with("DiaCraft/"));
    let others = kept.filter_map(|name| Some((name.to_owned(), part_bytes(bytes, name)?)));
    package(DRAWING, std::iter::once(("content.xml".to_owned(), content.as_bytes().to_vec())).chain(others).collect())
}

fn save_as(s: &mut Session, path: &str) {
    let saved = run(s, "file.save_as", json!({ "path": path }));
    if path.ends_with(".odg") {
        assert_new_file_clean(&saved, "a save of two groups of one name");
    }
    assert_eq!(saved["warnings"], json!([]), "{saved}");
}

fn save(s: &mut Session) {
    let saved = run(s, "file.save", json!({}));
    assert_clean(&saved, "a save into the file");
    assert_eq!(saved["warnings"], json!([]), "{saved}");
}

#[test]
fn two_groups_of_one_name_have_it_again_when_the_odg_is_opened_and_each_has_a_name_of_its_own_for_another_program() {
    let dir = Dir::new();
    let (mut s, first, second) = engines();
    save_as(&mut s, &dir.path("a.odg"));
    let written = [("Engine".to_owned(), None), (format!("Engine_{second}"), Some("Engine".to_owned()))];
    let bytes = dir.read("a.odg");
    assert_eq!(drawn(&content_of(&bytes)), [written[0].0.clone(), written[1].0.clone()]);
    assert_eq!(entries(&bytes), written);
    // The drawing itself is as it was, and the file opens with the names it has.
    assert_eq!(groups(&s), named(&[(first, "Engine"), (second, "Engine")]));
    let mut back = opened(&dir.path("a.odg"));
    assert_eq!(groups(&back), named(&[(first, "Engine"), (second, "Engine")]));
    // A save of the opened file with no edit is the same file, and one after an edit names the groups as the first did.
    save(&mut back);
    assert_eq!(dir.read("a.odg"), bytes);
    let page = first_page(&back);
    run(&mut back, "shape.drop", json!({ "master": "ellipse", "page": page, "x": 7.0, "y": 8.0 }));
    save(&mut back);
    let third = dir.read("a.odg");
    assert_eq!((drawn(&content_of(&third)), entries(&third)), (vec![written[0].0.clone(), written[1].0.clone()], written.to_vec()));
    assert_eq!(groups(&opened(&dir.path("a.odg"))), named(&[(first, "Engine"), (second, "Engine")]));
}

#[test]
fn two_groups_of_one_name_of_a_diacraft_file_have_it_again_from_an_odg_saved_of_it() {
    let dir = Dir::new();
    let (mut s, first, second) = engines();
    save_as(&mut s, &dir.path("a.diacraft"));
    let mut native = opened(&dir.path("a.diacraft"));
    save_as(&mut native, &dir.path("a.odg"));
    assert_eq!(drawn(&content_of(&dir.read("a.odg"))), ["Engine".to_owned(), format!("Engine_{second}")]);
    let mut back = opened(&dir.path("a.odg"));
    assert_eq!(groups(&back), named(&[(first, "Engine"), (second, "Engine")]));
    // The way back, and a new `.odg` of what came back.
    save_as(&mut back, &dir.path("b.diacraft"));
    let mut again = opened(&dir.path("b.diacraft"));
    save_as(&mut again, &dir.path("b.odg"));
    assert_eq!(groups(&opened(&dir.path("b.odg"))), named(&[(first, "Engine"), (second, "Engine")]));
}

#[test]
fn an_odg_without_the_data_of_diacraft_has_the_name_and_the_name_with_the_id() {
    let dir = Dir::new();
    let (mut s, first, second) = engines();
    save_as(&mut s, &dir.path("a.odg"));
    let bytes = dir.read("a.odg");
    dir.write("other.odg", &rewritten(&bytes, &content_of(&bytes), false));
    assert_eq!(names(&opened(&dir.path("other.odg"))), ["Engine".to_owned(), format!("Engine_{second}")], "the first is the group {first}");
}

#[test]
fn the_group_at_the_back_keeps_the_name_the_groups_share() {
    let dir = Dir::new();
    let (mut s, first, second) = engines();
    let page = first_page(&s);
    run(&mut s, "shape.order", json!({ "ids": [second], "to": "back", "page": page }));
    // (The shapes are numbered in their order when the file is opened, which the check after the save says.)
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    assert_eq!(drawn(&content_of(&dir.read("a.odg"))), ["Engine".to_owned(), format!("Engine_{first}")]);
    assert_eq!(names(&opened(&dir.path("a.odg"))), ["Engine", "Engine"]);
}

#[test]
fn a_name_with_the_id_that_another_group_has_is_not_given_again() {
    let dir = Dir::new();
    let (mut s, first, second) = engines();
    let taken = format!("Engine_{second}");
    let third = group(&mut s, &taken, 6.0);
    save_as(&mut s, &dir.path("a.odg"));
    assert_eq!(drawn(&content_of(&dir.read("a.odg"))), ["Engine".to_owned(), format!("Engine_{second}_2"), taken.clone()]);
    assert_eq!(groups(&opened(&dir.path("a.odg"))), named(&[(first, "Engine"), (second, "Engine"), (third, &taken)]));
}

#[test]
fn a_group_keeps_the_name_a_save_wrote_for_it_when_the_group_that_kept_the_shared_one_is_deleted() {
    let dir = Dir::new();
    let (mut s, first, second) = engines();
    save_as(&mut s, &dir.path("a.odg"));
    let page = first_page(&s);
    run(&mut s, "shape.delete", json!({ "ids": [first], "page": page }));
    save(&mut s);
    let bytes = dir.read("a.odg");
    assert_eq!(drawn(&content_of(&bytes)), [format!("Engine_{second}")]);
    assert_eq!(entries(&bytes), [(format!("Engine_{second}"), Some("Engine".to_owned()))]);
    assert_eq!(names(&opened(&dir.path("a.odg"))), ["Engine"]);
}

#[test]
fn a_group_changed_after_a_save_is_written_with_the_name_that_save_gave_it() {
    let dir = Dir::new();
    let (mut s, _, second) = engines();
    save_as(&mut s, &dir.path("a.odg"));
    let page = first_page(&s);
    // The order of the two groups changes, and so does the one the first save named after its `ID`.
    run(&mut s, "shape.order", json!({ "ids": [second], "to": "back", "page": page }));
    run(&mut s, "sheet.set_cell", json!({ "id": second, "page": page, "cell": "LockRotate", "formula": "1" }));
    save(&mut s);
    assert_eq!(drawn(&content_of(&dir.read("a.odg"))), [format!("Engine_{second}"), "Engine".to_owned()]);
    assert_eq!(names(&opened(&dir.path("a.odg"))), ["Engine", "Engine"]);
}

#[test]
fn the_copy_of_a_group_of_the_file_is_named_after_its_own_id() {
    let dir = Dir::new();
    let (mut s, first, second) = engines();
    save_as(&mut s, &dir.path("a.odg"));
    let mut back = opened(&dir.path("a.odg"));
    let copy = copy_of(&mut back, second);
    save(&mut back);
    let written = ["Engine".to_owned(), format!("Engine_{second}"), format!("Engine_{copy}")];
    assert_eq!(drawn(&content_of(&dir.read("a.odg"))), written);
    assert_eq!(groups(&opened(&dir.path("a.odg"))), named(&[(first, "Engine"), (second, "Engine"), (copy, "Engine")]));
}

/// Two groups of a file another program wrote, each of a rectangle, with these attributes.
fn two_foreign(names: [&str; 2]) -> Drawing {
    let group = |name: &str, member: &str, x: f64| format!("<draw:g draw:name=\"{name}\">{}</draw:g>", rect(member, (x, 3.0, 2.0, 2.0), ""));
    Drawing::new().page(&format!("{}{}", group(names[0], "a", 2.0), group(names[1], "b", 8.0)))
}

#[test]
fn a_group_of_the_file_keeps_its_name_and_a_new_one_behind_it_is_named_after_its_id() {
    let dir = Dir::new();
    dir.write("a.odg", &two_foreign(["Engine", "Pump"]).bytes());
    let mut s = opened(&dir.path("a.odg"));
    let of_the_file = groups(&s);
    let new = copy_of(&mut s, of_the_file[0].0);
    let page = first_page(&s);
    // (A group that DiaCraft's document file has nothing to say of needs no name of its own.)
    run(&mut s, "sheet.set_cell", json!({ "id": new, "page": page, "cell": "LockRotate", "formula": "1" }));
    run(&mut s, "shape.order", json!({ "ids": [new], "to": "back", "page": page }));
    save(&mut s);
    assert_eq!(drawn(&content_of(&dir.read("a.odg"))), [format!("Engine_{new}"), "Engine".to_owned(), "Pump".to_owned()]);
    assert_eq!(names(&opened(&dir.path("a.odg"))), ["Engine", "Engine", "Pump"]);
}

#[test]
fn a_group_another_program_renamed_has_the_name_it_has_there() {
    let dir = Dir::new();
    let (mut s, _, second) = engines();
    save_as(&mut s, &dir.path("a.odg"));
    let bytes = dir.read("a.odg");
    let content = content_of(&bytes);
    let renamed = content.replace(&format!("draw:name=\"Engine_{second}\""), "draw:name=\"Motor\"");
    assert_ne!(renamed, content);
    dir.write("b.odg", &rewritten(&bytes, &renamed, true));
    let mut back = Session::isolated();
    let answer = run(&mut back, "file.open", json!({ "path": dir.path("b.odg") }));
    assert_eq!(names(&back), ["Engine", "Motor"]);
    assert!(answer["file"]["warnings"].to_string().contains("data for a group that its page does not have by that name"), "{answer}");
}

#[test]
fn two_groups_of_one_name_that_diacraft_holds_nothing_of_keep_it_in_a_new_file() {
    let dir = Dir::new();
    dir.write("a.odg", &two_foreign(["G", "G"]).bytes());
    let mut s = opened(&dir.path("a.odg"));
    save_as(&mut s, &dir.path("a.diacraft"));
    let mut native = opened(&dir.path("a.diacraft"));
    save_as(&mut native, &dir.path("b.odg"));
    let bytes = dir.read("b.odg");
    assert_eq!(drawn(&content_of(&bytes)), ["G", "G"]);
    assert!(part_bytes(&bytes, "DiaCraft/document.xml").is_none() || entries(&bytes).is_empty());
}

#[test]
fn the_new_groups_of_a_flat_drawing_keep_the_name_they_share() {
    let dir = Dir::new();
    dir.write("a.fodg", two_foreign(["Pump", "Fan"]).flat_xml(DRAWING).as_bytes());
    let mut s = opened(&dir.path("a.fodg"));
    let first = group(&mut s, "Engine", 5.0);
    copy_of(&mut s, first);
    run(&mut s, "file.save", json!({}));
    let content = String::from_utf8(dir.read("a.fodg")).unwrap();
    assert_eq!(drawn(&content), ["Pump", "Fan", "Engine", "Engine"]);
}
