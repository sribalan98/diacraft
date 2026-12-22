//! The Define Shape Data dialog on a field whose texts a file holds and the engine does not take from a person: what was not changed is not sent (`docs/commands/data.md`).

use serde_json::json;

use crate::edit::text::editing::{key, shape_ids, type_text};
use crate::support::{Rest, Window, press, run_command};

/// A window on a shape with the field `Owner`, whose label a file wrote right to left with the mark U+200F after it. The shape is selected.
fn window_with_a_marked_label() -> (Window, u32) {
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 5.0})).unwrap();
    session
        .edit("a row as a file holds it", |d| {
            let page = std::sync::Arc::make_mut(d.pages.get_mut(0).unwrap());
            let shape = std::sync::Arc::make_mut(page.shapes.get_mut(0).unwrap());
            let mut row = diacraft_doc::Row { name: Some(std::sync::Arc::from("Owner")), ..diacraft_doc::Row::default() };
            for (cell, text) in [("Label", "\u{5d1}\u{5e2}\u{5dc}\u{5d9}\u{5dd}\u{200f}"), ("Type", "0"), ("Value", "Ann")] {
                row.cells.insert(cell.into(), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(text)));
            }
            let mut section = diacraft_doc::Section::new("Property", None);
            section.rows.push(std::sync::Arc::new(row));
            std::sync::Arc::make_mut(&mut shape.sheet).sections.push(std::sync::Arc::new(section));
            Ok(())
        })
        .unwrap();
    let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = crate::support::fast_window(app, [1280.0, 900.0]);
    w.rest();
    let id = shape_ids(&w)[0];
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    (w, id)
}

#[test]
fn a_value_is_changed_on_a_field_whose_label_a_person_could_not_have_typed() {
    let (mut w, id) = window_with_a_marked_label();
    // The test harness panics for a letter no bundled face draws; the app draws a box for it.
    w.ctx.set_missing_glyph_policy(egui::MissingGlyphPolicy::Tofu);
    run_command(&mut w, "window.defineShapeData", json!({}));
    press(&mut w, "data.value");
    w.rest();
    key(&mut w, egui::Key::A, crate::files::saving::ctrl());
    type_text(&mut w, "Bob");
    press(&mut w, "data.ok");
    w.rest();
    let said = w.state().window_state()["shapeData"]["define"]["error"].clone();
    let value = w.state_mut().execute("shapedata.list", &json!({"id": id})).unwrap()["fields"][0]["value"].clone();
    assert_eq!(value, "Bob", "OK refused the label nobody changed: {said}");
}
