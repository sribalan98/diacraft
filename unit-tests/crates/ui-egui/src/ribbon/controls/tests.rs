use super::*;

/// The row that adds and removes the paper reads what a press on it does; the row of another command keeps its caption.
#[test]
fn menu_item_now_reads_remove_paper_on_a_page_that_has_the_paper() {
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let mut app = DiacraftApp::new(session, None);
    let paper = Ctl { label: "Add Paper", command: Some("format.paper"), ..super::super::spec::c("AddPaper", icons::Icon::of(icons::Base::Rect)) };
    let other = Ctl { command: Some("format.backgroundColor"), label: "Background Color", ..paper };
    assert_eq!(menu_item_now(&app, &paper).label, "Add Paper");
    app.execute("page.design_background", &json!({ "design": "sketch-paper" })).unwrap();
    assert_eq!(menu_item_now(&app, &paper).label, "Remove Paper");
    assert_eq!(menu_item_now(&app, &paper).command, Some("format.paper"));
    assert_eq!(menu_item_now(&app, &other).label, "Background Color");
}

/// The Insert tab's Text Box button keeps the table's caption "Text Box" as its face after Vertical Text Box is chosen, while its own part runs the
/// vertical tool and its name and tip follow the row chosen last.
#[test]
fn the_text_box_button_keeps_its_caption_after_vertical_is_chosen() {
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let mut app = DiacraftApp::new(session, None).with_language_override("en");
    app.follow_display_language();
    let split = spec::tab_by_label("Insert")
        .and_then(|tab| tab.groups.iter().flat_map(|group| group.top_level()).find(|ctl| ctl.id == TEXT_BOX_SPLIT))
        .expect("the Insert tab holds the Text Box button");
    assert_eq!(own_part(&app, split).label, "Text Box", "a new window's face");
    assert_eq!(own_part_name(&app, split), "Draw Horizontal Text Box", "a new window's name and tip");
    app.ui.edit.vertical_text_box = true;
    let face = own_part(&app, split);
    assert_eq!(face.label, "Text Box", "the face keeps the table's caption");
    assert_eq!(face.command, Some("tool.vertical_text"), "and runs the row chosen last");
    assert_eq!(own_part_name(&app, split), "Vertical Text Box", "while its name and tip follow the row");
}

#[test]
fn a_submenu_is_as_tall_as_the_window_lets_it_be_and_never_less_than_four_rows() {
    assert_eq!(submenu_height(900.0), 876.0);
    assert_eq!(submenu_height(800.0), 776.0);
    assert_eq!(submenu_height(320.0), 296.0, "the app's least window");
    assert_eq!(submenu_height(100.0), SUBMENU_MIN_HEIGHT);
    for odd in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1.0, 0.0] {
        assert_eq!(submenu_height(odd), SUBMENU_MIN_HEIGHT, "{odd}");
    }
}

/// The right if the whole list fits there, else the left if it does, else the side with more room, cut to that room and never to less than the least.
#[test]
fn a_list_opens_on_the_side_with_room_for_it_and_is_cut_only_where_neither_has() {
    assert_eq!(submenu_placement(400.0, 100.0, 300.0), (Side::Right, 300.0), "room on the right: the right, whole");
    assert_eq!(submenu_placement(300.0, 900.0, 300.0), (Side::Right, 300.0), "just enough on the right");
    assert_eq!(submenu_placement(120.0, 400.0, 300.0), (Side::Left, 300.0), "the right is too narrow, the left is not");
    assert_eq!(submenu_placement(120.0, 260.0, 300.0), (Side::Left, 260.0), "neither: the side with more room, cut to it");
    assert_eq!(submenu_placement(260.0, 120.0, 300.0), (Side::Right, 260.0), "neither: the right has more");
    assert_eq!(submenu_placement(200.0, 200.0, 300.0), (Side::Right, 200.0), "a tie goes to the right");
    assert_eq!(submenu_placement(40.0, 60.0, 300.0), (Side::Left, SUBMENU_MIN_WIDTH), "no room to speak of: the least a list is cut to");
    assert_eq!(submenu_placement(40.0, 60.0, 100.0), (Side::Left, 100.0), "never wider than it wants");
    for odd in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -50.0] {
        let (_, width) = submenu_placement(odd, odd, 300.0);
        assert!(width.is_finite() && (0.0..=300.0).contains(&width), "{odd}: {width}");
        let (_, width) = submenu_placement(100.0, 100.0, odd);
        assert!(width.is_finite() && width >= 0.0, "{odd}: {width}");
    }
}
