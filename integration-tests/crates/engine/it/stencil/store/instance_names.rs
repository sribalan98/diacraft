//! The name a page's instance of a master goes by (INAME-*): the first instance on a page is the master's name alone, a later one
//! `<name>.<ID>`. A drop, a paste, a duplicate and Change Shape follow it; opening a drawing renames nothing.

use std::sync::Arc;

use diacraft_doc::{Document, Owner, Shape};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, id_of};
use crate::support::odg_build::Dir;
use crate::{blank_session, check_session, run};

/// A drop of `master` on page `page` → the new shape's `ID`.
fn drop_on(s: &mut Session, master: &str, page: u32) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": master, "page": page, "x": 3.0, "y": 4.0})))
}

fn shape_of(d: &Document, page: u32, id: u32) -> &Arc<Shape> {
    let at = d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on page {page}"));
    d.shape(&at).unwrap()
}

/// The `Name` of the shape `id` of page `page`, and its `NameU` must be the same.
fn name_on(s: &Session, page: u32, id: u32) -> String {
    let shape = shape_of(doc(s), page, id);
    let name = shape.name.as_deref().unwrap_or_else(|| panic!("shape {id} has no name")).to_owned();
    assert_eq!(shape.name_u.as_deref(), Some(name.as_str()), "NameU equals Name, as built");
    assert_eq!(shape.raw.get("IsCustomName"), None, "no IsCustomName is written");
    name
}

/// The names of the top-level shapes of page `page`, back to front (a shape with no name is `-`).
fn page_names(s: &Session, page: u32) -> Vec<String> {
    doc(s).page(page).unwrap().shapes.iter().map(|shape| shape.name.as_deref().unwrap_or("-").to_owned()).collect()
}

/// Gives the shape `id` of page `page` the name `name`, as a person renaming it does.
fn rename(s: &mut Session, page: u32, id: u32, name: &str) {
    let name: Arc<str> = Arc::from(name);
    s.edit("rename", |d| {
        let at = d.find_shape(Owner::Page(page), id).unwrap();
        let index = d.pages.iter().position(|p| p.id == page).unwrap();
        let page = d.pages.get_mut(index).map(Arc::make_mut).unwrap();
        let (first, rest) = at.path.split_first().unwrap();
        let mut shape = Arc::make_mut(page.shapes.get_mut(*first as usize).unwrap());
        for step in rest {
            shape = Arc::make_mut(shape.children.get_mut(*step as usize).unwrap());
        }
        shape.name = Some(Arc::clone(&name));
        shape.name_u = Some(Arc::clone(&name));
        Ok(())
    })
    .unwrap();
}

fn add_page(s: &mut Session) -> u32 {
    u32::try_from(run(s, "page.add", json!({}))["id"].as_u64().unwrap()).unwrap()
}

fn ids_of(answer: &Json) -> Vec<u32> {
    answer["ids"].as_array().unwrap().iter().map(|n| u32::try_from(n.as_u64().unwrap()).unwrap()).collect()
}

fn copy(s: &mut Session, page: u32, ids: &[u32]) {
    run(s, "edit.copy", json!({"ids": ids, "page": page}));
}

fn paste(s: &mut Session, page: u32) -> Vec<u32> {
    ids_of(&run(s, "edit.paste", json!({"page": page})))
}

fn duplicate(s: &mut Session, page: u32, ids: &[u32]) -> Vec<u32> {
    ids_of(&run(s, "shape.duplicate", json!({"ids": ids, "page": page})))
}

/// Changes the shapes. → for each `ID` of `ids`, the one the shape has now (a changed shape takes the next free `ID`).
fn change(s: &mut Session, page: u32, ids: &[u32], master: &str) -> Vec<u32> {
    let r = run(s, "shape.change", json!({"ids": ids, "master": master, "page": page}));
    let pairs: Vec<(u64, u64)> =
        r["renumbered"].as_array().unwrap().iter().map(|p| (p["was"].as_u64().unwrap(), p["now"].as_u64().unwrap())).collect();
    ids.iter().map(|id| pairs.iter().find(|p| p.0 == u64::from(*id)).map_or(*id, |p| u32::try_from(p.1).unwrap())).collect()
}

// ------------------------------------------------------------------------------------------------------------------------------------------------- a drop

/// The first instance is the master's name alone, the second `<name>.<ID>`.
#[test]
fn the_first_instance_of_a_master_on_a_page_takes_the_name_alone_and_the_next_its_id() {
    let mut s = blank_session();
    let first = drop_on(&mut s, "rectangle", 1);
    let second = drop_on(&mut s, "rectangle", 1);
    assert_eq!((first, second), (1, 2));
    assert_eq!(name_on(&s, 1, first), "Rectangle");
    assert_eq!(name_on(&s, 1, second), "Rectangle.2");
    let third = drop_on(&mut s, "rectangle", 1);
    assert_eq!(name_on(&s, 1, third), "Rectangle.3");
    check_session(&s).unwrap();
}

/// The answer of `shape.drop` names the instance as it was written.
#[test]
fn the_answer_of_a_drop_names_the_instance_as_written() {
    let mut s = blank_session();
    assert_eq!(run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}))["name"], "Rectangle");
    assert_eq!(run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}))["name"], "Rectangle.2");
}

/// The rule is per page.
#[test]
fn each_page_has_its_own_first_instance() {
    let mut s = blank_session();
    drop_on(&mut s, "rectangle", 1);
    drop_on(&mut s, "rectangle", 1);
    let page = add_page(&mut s);
    let there = drop_on(&mut s, "rectangle", page);
    assert_eq!(name_on(&s, page, there), "Rectangle");
}

/// A renamed first instance holds no name, and `Rectangle.2` holds none either.
#[test]
fn a_renamed_first_instance_frees_the_name() {
    let mut s = blank_session();
    let first = drop_on(&mut s, "rectangle", 1);
    let second = drop_on(&mut s, "rectangle", 1);
    rename(&mut s, 1, first, "Box");
    let third = drop_on(&mut s, "rectangle", 1);
    assert_eq!(third, 3);
    assert_eq!(name_on(&s, 1, third), "Rectangle");
    assert_eq!(name_on(&s, 1, second), "Rectangle.2", "unchanged");
    assert_eq!(name_on(&s, 1, first), "Box");
}

/// After every instance is gone, the next takes the name alone, with an `ID` above every one the page held.
#[test]
fn the_name_is_free_again_once_every_instance_is_deleted() {
    let mut s = blank_session();
    let ids = [drop_on(&mut s, "rectangle", 1), drop_on(&mut s, "rectangle", 1), drop_on(&mut s, "rectangle", 1)];
    rename(&mut s, 1, ids[0], "Box");
    run(&mut s, "shape.delete", json!({"ids": ids, "page": 1}));
    assert!(page_names(&s, 1).is_empty());
    let next = drop_on(&mut s, "rectangle", 1);
    assert_eq!(next, 4, "above every ID the page held");
    assert_eq!(name_on(&s, 1, next), "Rectangle");
}

/// A name is compared as written, letter case included.
#[test]
fn a_name_that_differs_in_case_does_not_hold_the_name() {
    let mut s = blank_session();
    let first = drop_on(&mut s, "rectangle", 1);
    rename(&mut s, 1, first, "rectangle");
    let next = drop_on(&mut s, "rectangle", 1);
    assert_eq!(name_on(&s, 1, next), "Rectangle");
}

/// A shape inside a group holds the name too.
#[test]
fn a_member_of_a_group_holds_the_name() {
    let mut s = blank_session();
    let a = drop_on(&mut s, "rectangle", 1);
    let b = drop_on(&mut s, "ellipse", 1);
    run(&mut s, "shape.group", json!({"ids": [a, b], "page": 1}));
    let next = drop_on(&mut s, "rectangle", 1);
    assert_eq!(name_on(&s, 1, next), format!("Rectangle.{next}"));
}

/// A shape that a person named with the master's name holds it, whatever made it.
#[test]
fn a_shape_the_person_named_holds_the_name() {
    let mut s = blank_session();
    let other = drop_on(&mut s, "ellipse", 1);
    rename(&mut s, 1, other, "Rectangle");
    let next = drop_on(&mut s, "rectangle", 1);
    assert_eq!(name_on(&s, 1, next), format!("Rectangle.{next}"));
}

/// An undo takes the name back with the shape, and a redo gives it again.
#[test]
fn an_undone_first_instance_leaves_the_name_free() {
    let mut s = blank_session();
    drop_on(&mut s, "rectangle", 1);
    run(&mut s, "edit.undo", json!({}));
    let next = drop_on(&mut s, "rectangle", 1);
    assert_eq!(name_on(&s, 1, next), "Rectangle");
    drop_on(&mut s, "rectangle", 1);
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(page_names(&s, 1)[0], "Rectangle");
}

/// The items a classifier's drop makes follow the same rule, and the four parts have no name.
#[test]
fn a_class_and_its_items_are_named_by_the_rule() {
    let mut s = blank_session();
    drop_on(&mut s, "uml-class.class", 1);
    drop_on(&mut s, "uml-class.class", 1);
    let d = doc(&s);
    let names: Vec<(u32, Option<&str>)> = d.page(1).unwrap().shapes.iter().map(|shape| (shape.id, shape.name.as_deref())).collect();
    let named: Vec<(u32, &str)> = names.iter().filter_map(|(id, name)| name.map(|n| (*id, n))).collect();
    assert_eq!(
        named,
        [(1, "Class"), (6, "Member"), (7, "Separator"), (8, "Member.8"), (9, "Class.9"), (14, "Member.14"), (15, "Separator.15"), (16, "Member.16")],
        "{names:?}"
    );
    for shape in d.page(1).unwrap().shapes.iter().filter(|shape| shape.id == 1 || shape.id == 9) {
        assert_eq!(shape.children.len(), 4);
        assert!(shape.children.iter().all(|part| part.name.is_none() && part.name_u.is_none()), "the parts have no name");
    }
    check_session(&s).unwrap();
}

/// A connector master's instance is a master's instance; DiaCraft's own connector is not.
#[test]
fn a_connector_master_follows_the_rule_and_the_connector_tool_keeps_its_names() {
    let mut s = blank_session();
    let first = drop_on(&mut s, "uml-class.generalization", 1);
    let second = drop_on(&mut s, "uml-class.generalization", 1);
    assert_eq!(name_on(&s, 1, first), "Inheritance", "the name of the master uml-class.generalization");
    assert_eq!(name_on(&s, 1, second), format!("Inheritance.{second}"));
    let a = drop_on(&mut s, "rectangle", 1);
    let b = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 7.0, "y": 4.0})));
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}, "page": 1})));
    assert_eq!(name_on(&s, 1, c), format!("Connector.{c}"));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------- a paste

/// A copy of a first instance takes the name where no shape holds it, else `<name>.<ID>`.
#[test]
fn a_paste_of_a_first_instance_takes_the_name_where_the_page_holds_none() {
    let mut s = blank_session();
    let first = drop_on(&mut s, "rectangle", 1);
    let page = add_page(&mut s);
    copy(&mut s, 1, &[first]);
    let on_two = paste(&mut s, page);
    assert_eq!(name_on(&s, page, on_two[0]), "Rectangle");
    let again = paste(&mut s, page);
    assert_eq!(name_on(&s, page, again[0]), format!("Rectangle.{}", again[0]), "now the page holds it");
    let on_one = paste(&mut s, 1);
    assert_eq!(name_on(&s, 1, on_one[0]), format!("Rectangle.{}", on_one[0]));
    let copied = duplicate(&mut s, 1, &[first]);
    assert_eq!(name_on(&s, 1, copied[0]), format!("Rectangle.{}", copied[0]));
    assert_eq!(name_on(&s, 1, first), "Rectangle");
    check_session(&s).unwrap();
}

/// A cut and a paste on the same page gives the name back: no shape holds it then.
#[test]
fn a_cut_first_instance_pasted_back_takes_the_name() {
    let mut s = blank_session();
    let first = drop_on(&mut s, "rectangle", 1);
    run(&mut s, "edit.cut", json!({"ids": [first], "page": 1}));
    let back = paste(&mut s, 1);
    assert_eq!(name_on(&s, 1, back[0]), "Rectangle");
}

/// A copy of a Class on its own page: the Class and its items take their own `ID`s.
#[test]
fn a_copy_of_a_class_on_its_page_names_it_and_its_items_by_their_new_ids() {
    for by_duplicate in [false, true] {
        let mut s = blank_session();
        let class = drop_on(&mut s, "uml-class.class", 1);
        let made = if by_duplicate {
            duplicate(&mut s, 1, &[class])
        } else {
            copy(&mut s, 1, &[class]);
            paste(&mut s, 1)
        };
        let new = made[0];
        let names = page_names(&s, 1);
        assert_eq!(name_on(&s, 1, new), format!("Class.{new}"), "{names:?}");
        let items: Vec<(u32, String)> = doc(&s)
            .page(1)
            .unwrap()
            .shapes
            .iter()
            .filter(|shape| shape.id > new && shape.name.is_some())
            .map(|shape| (shape.id, shape.name.as_deref().unwrap().to_owned()))
            .collect();
        let expected: Vec<(u32, String)> =
            ["Member", "Separator", "Member"].iter().zip(&items).map(|(word, (id, _))| (*id, format!("{word}.{id}"))).collect();
        assert_eq!(items.len(), 3, "{names:?}");
        assert_eq!(items, expected, "{names:?}");
        check_session(&s).unwrap();
    }
}

/// A copy of a Class on a page that holds none takes every plain name; a source named `<name>.<ID>` keeps today's `<name>.<new ID>`.
#[test]
fn a_class_pasted_onto_an_empty_page_takes_the_plain_names_and_the_numbered_item_its_new_id() {
    let mut s = blank_session();
    let class = drop_on(&mut s, "uml-class.class", 1);
    let page = add_page(&mut s);
    copy(&mut s, 1, &[class]);
    let new = paste(&mut s, page)[0];
    assert_eq!(name_on(&s, page, new), "Class");
    let items: Vec<(u32, String)> = doc(&s)
        .page(page)
        .unwrap()
        .shapes
        .iter()
        .filter(|shape| shape.id != new)
        .filter_map(|shape| shape.name.as_deref().map(|n| (shape.id, n.to_owned())))
        .collect();
    let words: Vec<&str> = items.iter().map(|(_, n)| n.as_str()).collect();
    assert_eq!(words[0..2], ["Member", "Separator"], "{items:?}");
    assert_eq!(words[2], format!("Member.{}", items[2].0), "the numbered source keeps its form: {items:?}");
    check_session(&s).unwrap();
}

/// A name the person gave is kept, on its page and on another.
#[test]
fn a_copy_of_a_shape_the_person_named_keeps_the_name() {
    let mut s = blank_session();
    let first = drop_on(&mut s, "rectangle", 1);
    rename(&mut s, 1, first, "Box");
    copy(&mut s, 1, &[first]);
    let here = paste(&mut s, 1)[0];
    assert_eq!(name_on(&s, 1, here), "Box");
    let page = add_page(&mut s);
    let there = paste(&mut s, page)[0];
    assert_eq!(name_on(&s, page, there), "Box");
}

/// A numbered source pasted onto a page that holds none of its name takes its new `ID`.
#[test]
fn a_numbered_copy_on_another_page_takes_its_new_id() {
    let mut s = blank_session();
    drop_on(&mut s, "rectangle", 1);
    let second = drop_on(&mut s, "rectangle", 1);
    let page = add_page(&mut s);
    copy(&mut s, 1, &[second]);
    let there = paste(&mut s, page)[0];
    assert_eq!(name_on(&s, page, there), format!("Rectangle.{there}"));
}

/// The shapes one paste makes are named one after another, each seeing the names given before it.
#[test]
fn a_paste_of_two_copies_of_one_plain_name_gives_it_to_the_first() {
    let mut s = blank_session();
    let a = drop_on(&mut s, "rectangle", 1);
    let b = drop_on(&mut s, "rectangle", 1);
    rename(&mut s, 1, b, "Rectangle");
    let page = add_page(&mut s);
    copy(&mut s, 1, &[a, b]);
    let made = paste(&mut s, page);
    assert_eq!(page_names(&s, page), ["Rectangle".to_owned(), format!("Rectangle.{}", made[1])]);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------- Change Shape

/// An automatic name becomes the new master's by the rule, with the shape's new `ID`.
#[test]
fn change_shape_names_a_first_instance_by_the_new_master_alone() {
    let mut s = blank_session();
    let id = drop_on(&mut s, "rectangle", 1);
    let id = change(&mut s, 1, &[id], "ellipse")[0];
    assert_eq!(name_on(&s, 1, id), "Ellipse");
    // A numbered automatic name is judged automatic too, and takes the plain name where no other shape holds it.
    let mut s = blank_session();
    drop_on(&mut s, "ellipse", 1);
    drop_on(&mut s, "rectangle", 1);
    let numbered = drop_on(&mut s, "rectangle", 1);
    let numbered = change(&mut s, 1, &[numbered], "decision")[0];
    assert_eq!(name_on(&s, 1, numbered), "Decision");
}

/// Where another shape holds the new name, `<name>.<ID>`; a name the person gave stays.
#[test]
fn change_shape_on_a_page_that_holds_the_name_numbers_it_and_a_given_name_stays() {
    let mut s = blank_session();
    drop_on(&mut s, "ellipse", 1);
    let rectangle = drop_on(&mut s, "rectangle", 1);
    let boxed = drop_on(&mut s, "rectangle", 1);
    rename(&mut s, 1, boxed, "Box");
    let [rectangle, boxed] = change(&mut s, 1, &[rectangle, boxed], "ellipse")[..] else { panic!("two shapes") };
    assert_eq!(name_on(&s, 1, rectangle), format!("Ellipse.{rectangle}"));
    assert_eq!(name_on(&s, 1, boxed), "Box");
    check_session(&s).unwrap();
}

/// Several shapes changed at once are named one after another, in the order named (R31 (h), (a)), and the shape itself does not hold the name.
#[test]
fn change_shape_of_several_names_them_one_after_another() {
    let mut s = blank_session();
    let a = drop_on(&mut s, "rectangle", 1);
    let b = drop_on(&mut s, "rectangle", 1);
    let [a, b] = change(&mut s, 1, &[a, b], "ellipse")[..] else { panic!("two shapes") };
    assert_eq!(name_on(&s, 1, a), "Ellipse");
    assert_eq!(name_on(&s, 1, b), format!("Ellipse.{b}"));
}

/// An automatic name changed and then changed back takes the first name again: the shape itself does not count as its holder.
#[test]
fn change_shape_and_back_keeps_the_first_name() {
    let mut s = blank_session();
    let id = drop_on(&mut s, "rectangle", 1);
    let id = change(&mut s, 1, &[id], "ellipse")[0];
    let id = change(&mut s, 1, &[id], "rectangle")[0];
    assert_eq!(name_on(&s, 1, id), "Rectangle");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------- what stays

/// A group made from no master keeps its `<name>.<ID>`, the first one too, and a copy of it takes its new `ID`: the planting key and a report's table.
#[test]
fn a_group_made_from_no_master_keeps_its_numbered_name() {
    let mut s = blank_session();
    let keys = [drop_on(&mut s, "garden-planning.planting-key", 1), drop_on(&mut s, "garden-planning.planting-key", 1)];
    for id in keys {
        assert_eq!(name_on(&s, 1, id), format!("Planting Key.{id}"));
    }
    let page = add_page(&mut s);
    copy(&mut s, 1, &keys[..1]);
    let there = paste(&mut s, page)[0];
    assert_eq!(name_on(&s, page, there), format!("Planting Key.{there}"));

    let mut s = blank_session();
    let instrument = drop_on(&mut s, "rectangle", 1);
    run(&mut s, "sheet.add_section", json!({"id": instrument, "section": "User"}));
    run(&mut s, "sheet.add_row", json!({"id": instrument, "section": "User", "name": "ShapeClass"}));
    run(&mut s, "sheet.set_cell", json!({"id": instrument, "cell": "User.ShapeClass", "formula": "\"Instrument\""}));
    for _ in 0..2 {
        run(&mut s, "report.run", json!({"report": "instrument-list", "place": true}));
    }
    let tables: Vec<(u32, String)> =
        doc(&s).page(1).unwrap().shapes.iter().filter(|shape| shape.master.is_none()).map(|shape| (shape.id, name_on(&s, 1, shape.id))).collect();
    assert_eq!(tables.len(), 2, "{tables:?}");
    for (id, name) in &tables {
        assert!(name.ends_with(&format!(".{id}")) && name.len() > id.to_string().len() + 1, "{tables:?}");
    }
    check_session(&s).unwrap();
}

/// Formulas reach shapes by `Sheet.<ID>`, so a name is never written in one: after a drop, a paste, a duplicate and Change Shape no formula of the page names a shape.
#[test]
fn no_formula_names_a_shape_by_its_name() {
    let mut s = blank_session();
    let class = drop_on(&mut s, "uml-class.class", 1);
    let a = drop_on(&mut s, "rectangle", 1);
    let b = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 7.0, "y": 4.0})));
    run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}, "page": 1}));
    duplicate(&mut s, 1, &[class]);
    copy(&mut s, 1, &[a]);
    paste(&mut s, 1);
    change(&mut s, 1, &[b], "ellipse");
    let page = doc(&s).page(1).unwrap();
    let names: Vec<String> = page.shapes.iter().filter_map(|shape| shape.name.as_deref().map(str::to_owned)).collect();
    let mut formulas = 0;
    for shape in page.shapes.iter() {
        for formula in formulas_of(shape) {
            formulas += 1;
            for name in &names {
                assert!(!formula.contains(&format!("{name}!")) && !formula.contains(&format!("'{name}'!")), "{formula} names {name}");
            }
        }
    }
    assert!(formulas > 20, "the formulas were read: {formulas}");
}

/// Every formula of a shape's own sheet and of its members'.
fn formulas_of(shape: &Shape) -> Vec<String> {
    let local = |cell: &diacraft_doc::Cell| match &cell.formula {
        diacraft_doc::FormulaSlot::Local(formula) => Some(formula.source.to_string()),
        _ => None,
    };
    let mut out: Vec<String> = shape.sheet.cells.values().filter_map(local).collect();
    for section in &shape.sheet.sections {
        for row in &section.rows {
            out.extend(row.cells.values().filter_map(local));
        }
    }
    for child in shape.children.iter() {
        out.extend(formulas_of(child));
    }
    out
}

/// Opening a drawing renames nothing and makes no edit.
#[test]
fn opening_a_drawing_keeps_its_names_and_edits_nothing() {
    let dir = Dir::new();
    let path = dir.path("held.diacraft");
    {
        let mut s = blank_session();
        let a = drop_on(&mut s, "process", 1);
        let b = drop_on(&mut s, "decision", 1);
        rename(&mut s, 1, a, "Process.4");
        rename(&mut s, 1, b, "Decision");
        run(&mut s, "file.save_as", json!({"path": path}));
    }
    let mut s = blank_session();
    run(&mut s, "file.open", json!({"path": path}));
    assert_eq!(page_names(&s, 1), ["Process.4", "Decision"]);
    assert_eq!(s.history().unwrap().undo_len(), 0, "no edit was made");
    check_session(&s).unwrap();
}

/// The names a drawing holds are the names it holds after a trip through every format that keeps names. A `.drawio` file keeps none: DiaCraft writes no `Name` of a two-dimensional shape and
/// reads none back (and the third round trip).
#[test]
fn a_drawing_saved_and_read_again_keeps_its_names() {
    for file in ["trip.diacraft", "trip.vsdx", "trip.odg"] {
        let dir = Dir::new();
        let path = dir.path(file);
        let mut s = blank_session();
        let rectangle = drop_on(&mut s, "rectangle", 1);
        let second = drop_on(&mut s, "rectangle", 1);
        run(&mut s, "shape.move", json!({"ids": [second], "dx": 2.0, "dy": 0.0, "page": 1}));
        drop_on(&mut s, "uml-class.class", 1);
        let page = add_page(&mut s);
        copy(&mut s, 1, &[rectangle]);
        paste(&mut s, page);
        let before = (page_names(&s, 1), page_names(&s, page));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut again = blank_session();
        run(&mut again, "file.open", json!({"path": path}));
        let d = doc(&again);
        let second_page = d.pages.get(1).unwrap().id;
        let after = (page_names(&again, d.pages.get(0).unwrap().id), page_names(&again, second_page));
        assert_eq!(after, before, "{file}");
    }
}
