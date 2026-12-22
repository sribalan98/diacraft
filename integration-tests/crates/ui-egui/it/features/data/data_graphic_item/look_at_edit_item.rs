use diacraft_engine::Session;

use super::*;

pub(super) fn look_at_edit_item_at(theme: &str, size: [f32; 2]) {
    let dir = std::path::PathBuf::from(std::env::var_os("DGITEM_DUMP").expect("DGITEM_DUMP names the folder to write to"));
    let textures = Textures::default();
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
    let mut w = egui_kittest::Harness::builder().with_size(size).with_step_dt(1.0 / 60.0).renderer(textures.clone()).build_eframe(|_| {
        app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
    });
    w.rest();
    run_command(&mut w, "window.theme", json!({ "theme": theme }));
    let id = run(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.0}))["id"].as_u64().unwrap() as u32;
    run(
        &mut w,
        "shapedata.define",
        json!({"id": id, "fields": [
            {"label": "Status", "name": "Status", "type": "string", "value": "On", "sort_key": "1"},
            {"label": "Value", "name": "Value", "type": "number", "value": "21", "sort_key": "2"}
        ]}),
    );
    run(&mut w, "data_graphic.define", json!({"name": "Graphic", "items": []}));
    w.state_mut().select(&[id]);
    w.rest();
    open_new(&mut w);
    let width = size[0] as u32;
    let shot = |w: &mut Window, name: &str| {
        w.rest();
        save_png(&dir.join(format!("{theme}-{width}-{name}.png")), paint(w, &textures));
    };
    shot(&mut w, "1-text");
    choose(&mut w, "dgitem.type", "dgitem.type.data_bar");
    shot(&mut w, "2-data-bar");
    click_on(&mut w, "dgitem.style");
    shot(&mut w, "2a-bar-styles");
    click_on(&mut w, "dgitem.style.people-rating");
    shot(&mut w, "2b-people-rating");
    // A short window scrolls the row out of sight, where a press does not reach it.
    if size[1] >= 900.0 {
        click_on(&mut w, "dgitem.detail.5");
        shot(&mut w, "2c-field-2-list");
        key(&mut w, Key::Escape, Modifiers::NONE);
    }
    choose(&mut w, "dgitem.style", "dgitem.style.thermometer");
    shot(&mut w, "2d-thermometer");
    choose(&mut w, "dgitem.type", "dgitem.type.icon_set");
    shot(&mut w, "2a-icon-set-new");
    choose(&mut w, "dgitem.style", "dgitem.style.faces");
    choose(&mut w, "dgitem.rule.0.operator", "dgitem.rule.0.operator.between");
    choose(&mut w, "dgitem.rule.1.operator", "dgitem.rule.1.operator.equals");
    shot(&mut w, "3-icon-set");
    choose(&mut w, "dgitem.style", "dgitem.style.icon-set-3");
    shot(&mut w, "3a-icon-set-3");
    choose(&mut w, "dgitem.style", "dgitem.style.faces");
    choose(&mut w, "dgitem.rule.0.value1", "dgitem.rule.0.value1.enter_date");
    shot(&mut w, "4-calendar");
    key(&mut w, Key::Escape, Modifiers::NONE);
    choose(&mut w, "dgitem.field", "dgitem.field.1");
    choose(&mut w, "dgitem.type", "dgitem.type.color_by_value");
    shot(&mut w, "4a-unique");
    choose(&mut w, "dgitem.method", "dgitem.method.range");
    shot(&mut w, "5-ranges");
    click_on(&mut w, "dgitem.assign.3.from");
    click_on(&mut w, "dgitem.insert");
    shot(&mut w, "5a-ranges-inserted");
    click_on(&mut w, "dgitem.delete");
    click_on(&mut w, "dgitem.assign.0.text");
    shot(&mut w, "6-palette");
    key(&mut w, Key::Escape, Modifiers::NONE);
    click_on(&mut w, "dgitem.field");
    shot(&mut w, "7-field-list");
    click_on(&mut w, "dgitem.field.more");
    shot(&mut w, "8-field-empty");
    click_on(&mut w, "field.category.shape_data");
    shot(&mut w, "9-field-shape-data");
    click_on(&mut w, "field.category.geometry");
    shot(&mut w, "10-field-geometry");
    click_on(&mut w, "field.category.custom");
    click_on(&mut w, "field.formula");
    type_text(&mut w, "Width+Height");
    shot(&mut w, "11-field-custom");
}
