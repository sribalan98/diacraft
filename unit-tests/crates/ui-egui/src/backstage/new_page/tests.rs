use super::*;

#[test]
fn a_hex_colour_is_read_and_anything_else_is_not() {
    assert_eq!(parse_hex("#336699"), Some((0x33, 0x66, 0x99)));
    assert_eq!(parse_hex("#FFffFF"), Some((255, 255, 255)));
    for bad in ["336699", "#33669", "#3366999", "#gg0000", "", "#", "#33 699"] {
        assert_eq!(parse_hex(bad), None, "{bad:?}");
    }
}

/// A pair of digits is two hexadecimal digits, and not a sign and one digit: `u8::from_str_radix` takes `+f` for 15, so `#+f+f+f` was read as a grey
/// (the counterexample of `a_tiles_colour_is_read_exactly_from_a_hash_and_six_hexadecimal_digits`).
#[test]
fn a_sign_among_the_digits_is_no_colour() {
    for bad in ["#+f+f+f", "#+0+0+0", "#33+699", "#3366+9", "#-1-1-1"] {
        assert_eq!(parse_hex(bad), None, "{bad:?}");
    }
}

/// The cards follow the engine's list: its order, names, categories and page shapes, with the colours of the template's theme and none for a template with no theme;
/// an entry without an id or a name is left out and a list that is no list is empty.
#[test]
fn the_cards_follow_the_engines_list() {
    let list = json!({"templates": [
        {"id": "a", "name": "Alpha", "category": "General", "description": "d", "page": {"width": 11.0, "height": 8.5}, "theme": null},
        {"id": "b", "name": "Beta", "category": "Flowchart", "description": "e", "page": {"width": 8.5, "height": 11.0}, "theme": {"id": "t1", "name": "T", "variant": 0}},
        {"name": "No id"},
        {"id": "c"},
    ]});
    let themes = json!({"themes": [{"id": "t1", "colours": {"accents": ["#102030", "#405060", "#708090", "#a0b0c0"]}}, {"id": "t2", "colours": {"accents": ["#000000"]}}]});
    let cards = cards_from(&list, Some(&themes));
    assert_eq!(cards.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    assert_eq!((cards[0].name.as_str(), cards[0].category.as_str(), cards[0].page), ("Alpha", "General", (11.0, 8.5)));
    assert!(cards[0].accents.is_empty(), "no theme, no colours");
    assert_eq!(cards[1].accents, [(0x10, 0x20, 0x30), (0x40, 0x50, 0x60), (0x70, 0x80, 0x90)], "the first three accents of the theme");
    assert_eq!(cards_from(&list, None)[1].accents, [], "and none when the themes could not be listed");
    assert!(cards_from(&json!({}), None).is_empty() && cards_from(&json!({"templates": 3}), None).is_empty());
}

/// A gallery is capped: a list of thousands is cut at the most the page shows.
#[test]
fn the_list_is_capped() {
    let many: Vec<Value> = (0..MAX_TEMPLATES + 40).map(|n| json!({"id": format!("t{n}"), "name": format!("T{n}")})).collect();
    assert_eq!(cards_from(&json!({ "templates": many }), None).len(), MAX_TEMPLATES);
}

/// A `template.list` that fails leaves no card. The New page still offers its Blank drawing tile, which starts a blank drawing.
#[test]
fn a_failed_template_list_leaves_the_blank_drawing_tile() {
    let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
    // What a failed `template.list` leaves: no card.
    app.ui.new_page.cards = Some(Arc::new(Vec::new()));
    app.ui.backstage = Some(crate::state::BackstagePage::New);
    let mut window = egui_kittest::Harness::builder().with_size([1200.0, 800.0]).build_eframe(|_| app);
    window.run_steps(4);
    for tab in [NewTab::Templates, NewTab::Featured] {
        window.state_mut().ui.new_page.tab = tab;
        window.run_steps(3);
        let tile = window.state().element("backstage.tile.blank").unwrap_or_else(|| panic!("{}: no Blank drawing tile", tab.heading()));
        assert!(tile.enabled, "{}", tab.heading());
    }
    let at = window.state().element("backstage.tile.blank").unwrap().rect.center();
    window.input_mut().events.push(egui::Event::PointerMoved(at));
    window.run_steps(2);
    for pressed in [true, false] {
        window.input_mut().events.push(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        window.run_steps(1);
    }
    window.run_steps(3);
    assert!(window.state().ui.backstage.is_none(), "the File view closes");
    assert!(window.state().session().document().is_some(), "on a new drawing");
}
