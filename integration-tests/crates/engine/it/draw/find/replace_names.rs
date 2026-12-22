//! A Replace All in shape names, one rename after another of one edit: what it writes into the names, the links, the formulas and the fields that read them, and its one undo step.

use diacraft_doc::{CellAddr, Document, Lookup, Owner, RowKey};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::shapes::edit::drop_shape;
use crate::{blank_session, check_session, run};

fn doc(s: &Session) -> &Document {
    s.document().unwrap()
}

/// The name and the universal name of shape `id` of page `page`.
fn names(s: &Session, page: u32, id: u32) -> (Option<String>, Option<String>) {
    let d = doc(s);
    let shape = d.shape(&d.find_shape(Owner::Page(page), id).unwrap()).unwrap();
    (shape.name.as_deref().map(str::to_owned), shape.name_u.as_deref().map(str::to_owned))
}

/// The value and the formula of a cell of shape `id` of page `page`.
fn cell(s: &Session, page: u32, id: u32, addr: &CellAddr) -> (String, String) {
    let d = doc(s);
    let shape = d.shape(&d.find_shape(Owner::Page(page), id).unwrap()).unwrap();
    match shape.sheet.lookup(addr) {
        Lookup::Found(cell) => {
            (cell.value.as_ref().map(|v| v.text().to_owned()).unwrap_or_default(), cell.formula.text().map(str::to_owned).unwrap_or_default())
        }
        other => panic!("page {page} shape {id} {addr:?}: {other:?}"),
    }
}

/// The value of the `SubAddress` of each link of shape `id` of page `page`, in the order of the rows.
fn links(s: &Session, page: u32, id: u32, rows: usize) -> Vec<String> {
    (1..=rows).map(|row| cell(s, page, id, &CellAddr::in_row("Hyperlink", None, RowKey::name(&format!("Row_{row}")), "SubAddress")).0).collect()
}

fn set_formula(s: &mut Session, page: u32, id: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"page": page, "id": id, "cell": cell, "formula": formula}));
}

fn link(s: &mut Session, page: u32, id: u32, subs: &[&str]) {
    let links: Vec<Value> = subs.iter().map(|sub| json!({"sub_address": sub})).collect();
    run(s, "hyperlink.add", json!({"page": page, "ids": [id], "links": links}));
}

#[test]
fn a_replace_all_renames_the_shapes_and_keeps_their_links_formulas_and_fields_reading_them_in_one_undo_step() {
    let mut s = blank_session();
    let door = drop_shape(&mut s, "rectangle", 1.0, 1.0);
    let second = drop_shape(&mut s, "rectangle", 1.0, 4.0);
    let third = drop_shape(&mut s, "rectangle", 1.0, 7.0);
    let window = drop_shape(&mut s, "rectangle", 4.0, 7.0);
    let reader = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    for (id, name) in [(door, "Door"), (second, "Door 2"), (third, "Door 3"), (window, "Window")] {
        run(&mut s, "shape.rename", json!({"id": id, "name": name}));
    }
    run(&mut s, "shape.group", json!({"page": 1, "ids": [third, window]}));
    set_formula(&mut s, 1, reader, "Width", "Door!Width*2");
    set_formula(&mut s, 1, second, "Height", "LEN(NAME())*0.25");
    run(&mut s, "connector.add", json!({"page": 1, "from": {"id": second}, "to": {"id": reader}}));
    run(&mut s, "shape.set_text", json!({"page": 1, "id": door, "text": "Door of "}));
    run(&mut s, "text.insert_field", json!({"id": door, "category": "custom", "formula": "NAME()"}));
    link(&mut s, 1, reader, &["Page-1/Door", "Page-1/Door 2", "Page-1/Window", &format!("Page-1/Sheet.{second}"), "Page-1/Door 3"]);
    run(&mut s, "page.add", json!({"name": "Other"}));
    let other = doc(&s).pages.iter().next_back().unwrap().id;
    let there = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": other, "x": 2.0, "y": 2.0}))["id"].as_u64().unwrap();
    let there = u32::try_from(there).unwrap();
    link(&mut s, other, there, &["Page-1/Door"]);
    set_formula(&mut s, other, there, "Width", "Pages[Page-1]!Door!Width");

    let before = doc(&s).clone();
    let done = run(&mut s, "edit.replace", json!({"what": "Door", "with": "Gateway", "scope": "all", "in": ["shape_name", "text"]}));
    // The three names and the text of the first shape are replaced; the match in that text's field is left.
    assert_eq!((done["replaced"].as_u64(), done["skipped_total"].as_u64()), (Some(4), Some(1)), "{done}");
    for (id, name) in [(door, "Gateway"), (second, "Gateway 2"), (third, "Gateway 3"), (window, "Window")] {
        assert_eq!(names(&s, 1, id), (Some(name.to_owned()), Some(name.to_owned())));
    }
    let by_id = |id: u32| format!("Page-1/Sheet.{id}");
    assert_eq!(links(&s, 1, reader, 5), [by_id(door), by_id(second), "Page-1/Window".to_owned(), by_id(second), by_id(third)]);
    assert_eq!(links(&s, other, there, 1), [by_id(door)]);
    assert_eq!(cell(&s, 1, reader, &CellAddr::direct("Width")).1, format!("Sheet.{door}!Width*2"));
    assert_eq!(cell(&s, other, there, &CellAddr::direct("Width")).1, format!("Pages[Page-1]!Sheet.{door}!Width"));
    assert_eq!(cell(&s, 1, second, &CellAddr::direct("Height")).0, "2.25", "nine characters of the new name");
    let view = diacraft_engine::draw::text_view(doc(&s), 1, door).unwrap();
    assert_eq!(view.chars, "Gateway of ", "the text is replaced around the field");
    assert_eq!(view.fields.iter().map(|field| field.text.as_str()).collect::<Vec<_>>(), ["Gateway"], "and the field shows the new name");
    assert_eq!(check_session(&s), Ok(()));
    let after = doc(&s).clone();

    assert_eq!(run(&mut s, "edit.undo", json!({}))["label"], "Replace All", "one undo step");
    assert_eq!(*doc(&s), before, "undo puts the drawing back");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(*doc(&s), after);
}

/// The same with many shapes, and the words of a refusal: a link that `GUARD` protects refuses the whole replace, which then writes nothing and leaves no undo step.
#[test]
fn a_replace_all_of_many_names_keeps_values_names_links_formulas_undo_and_the_words_of_a_refusal() {
    const SHAPES: u32 = 30;
    let mut s = blank_session();
    let ids: Vec<u32> = (0..SHAPES).map(|n| drop_shape(&mut s, "rectangle", 1.0 + f64::from(n % 6) * 1.7, 1.0 + f64::from(n / 6) * 1.4)).collect();
    for (n, &id) in (1..=SHAPES).zip(&ids) {
        run(&mut s, "shape.rename", json!({"id": id, "name": format!("Door {n}")}));
    }
    for (n, &id) in (1..=SHAPES).zip(&ids) {
        link(&mut s, 1, id, &[&format!("Page-1/Door {}", n % SHAPES + 1)]);
        if n % 3 == 0 {
            set_formula(&mut s, 1, id, "Height", "LEN(NAME())*0.25");
        }
        if n % 5 == 0 {
            set_formula(&mut s, 1, id, "Width", "'Door 1'!Width*2");
        }
    }
    let replace = json!({"what": "Door", "with": "Gateway", "scope": "all", "in": ["shape_name"]});

    set_formula(&mut s, 1, ids[6], "Hyperlink.Row_1.SubAddress", "=GUARD(\"Page-1/Door 8\")");
    let (guarded, steps) = (doc(&s).clone(), s.history().unwrap().undo_len());
    let refusal = s.execute("edit.replace", &replace).unwrap_err().to_string();
    assert!(refusal.contains("a cell of the shape is protected by GUARD and cannot be changed by a drag"), "{refusal}");
    assert_eq!((doc(&s), s.history().unwrap().undo_len()), (&guarded, steps), "a refused replace writes nothing and adds no step");
    run(&mut s, "edit.undo", json!({}));

    let (before, steps) = (doc(&s).clone(), s.history().unwrap().undo_len());
    let done = run(&mut s, "edit.replace", replace);
    assert_eq!((done["replaced"].as_u64(), done["skipped_total"].as_u64()), (Some(u64::from(SHAPES)), Some(0)), "{done}");
    for (n, &id) in (1..=SHAPES).zip(&ids) {
        let name = format!("Gateway {n}");
        assert_eq!(names(&s, 1, id), (Some(name.clone()), Some(name.clone())));
        let next = ids[usize::try_from(n % SHAPES).unwrap()];
        assert_eq!(links(&s, 1, id, 1), [format!("Page-1/Sheet.{next}")], "the link of shape {n}");
        if n % 3 == 0 {
            let height: f64 = cell(&s, 1, id, &CellAddr::direct("Height")).0.parse().unwrap();
            assert!((height - 0.25 * name.len() as f64).abs() < 1e-9, "shape {n}: {height}");
        }
        if n % 5 == 0 {
            assert_eq!(cell(&s, 1, id, &CellAddr::direct("Width")).1, format!("Sheet.{}!Width*2", ids[0]));
        }
    }
    assert_eq!(check_session(&s), Ok(()));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one undo step");
    assert_eq!(run(&mut s, "edit.undo", json!({}))["label"], "Replace All");
    assert_eq!(*doc(&s), before, "undo puts the drawing back");
}
