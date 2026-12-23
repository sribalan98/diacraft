use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::draw::data_graphic::definition;
use serde_json::{Value, json};

use crate::DiacraftApp;

fn run(app: &mut DiacraftApp, id: &str, params: Value) -> Value {
    app.execute(id, &params).unwrap_or_else(|e| panic!("{id}: {e}"))
}

fn drop_box(app: &mut DiacraftApp, x: f64) -> u32 {
    let made = run(app, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 6.0}));
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

/// A file may hold two shapes of one `ID`: Edit Data Graphic reads the first of them whose data graphic the drawing has.
#[test]
fn edit_data_graphic_passes_over_a_shape_of_the_same_id_whose_data_graphic_is_gone() {
    let mut app = DiacraftApp::new(Session::new(), None);
    run(&mut app, "file.new", json!({}));
    let held = drop_box(&mut app, 3.0);
    let other = drop_box(&mut app, 7.0);
    for (graphic, id) in [("Plan", held), ("Gone", other)] {
        run(&mut app, "data_graphic.define", json!({"name": graphic, "items": [{"type": "data_bar", "field": "{Progress}"}]}));
        run(&mut app, "data_graphic.apply", json!({"graphic": graphic, "ids": [id]}));
    }
    app.session
        .edit_if("test: a second shape of one ID", |doc| {
            let gone = doc.masters.iter().position(|m| definition::read(m).is_some_and(|d| d.name == "Gone")).unwrap();
            doc.masters.remove(gone);
            let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
            let at = page.shapes.iter().position(|s| s.id == other).unwrap();
            let mut first = (**page.shapes.get(at).unwrap()).clone();
            first.id = held;
            page.shapes.insert(0, Arc::new(first)).unwrap();
            Ok(((), true))
        })
        .unwrap();
    app.select(&[held]);
    assert_eq!(app.selection(), [held]);
    assert_eq!(app.data_graphic_edit_verdict("data_graphic.edit"), Ok(()));
}
