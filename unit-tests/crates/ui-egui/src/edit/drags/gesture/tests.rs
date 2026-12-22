use super::*;

#[test]
fn a_stationary_drag_relands_on_the_new_displays_grid() {
    let mut session = diacraft_engine::Session::new();
    // US units: a blank drawing takes the system's measurement region, and the grid steps below are in inches. Decimal inches: a new US drawing measures in
    // fractional inches, whose grid steps are eighths.
    session.execute("file.new", &json!({"units": "us"})).unwrap();
    session.execute("page.units", &json!({"units": "IN"})).unwrap();
    session
        .execute("snap.set", &json!({"snap": true, "grid": true, "ruler": false, "guides": false, "dynamic_grid": false, "strength_grid": 20}))
        .unwrap();
    let made = session.execute("shape.draw", &json!({"page": 1, "tool": "rectangle", "points": [[3.0, 4.0], [4.2, 5.0]]})).unwrap();
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    let mut app = DiacraftApp::new(session, None).with_snap_reader(crate::snap_reader::SnapReader::inline());
    let cx = Cx {
        area: egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(800.0, 600.0)),
        view: crate::canvas::view::View { center: (3.6, 4.5), ..Default::default() },
        page: 1,
        settings: app.page_settings_now(1).unwrap(),
    };
    assert!(app.ensure_scene(1));
    let from = cx.area.center();
    let to = cx.screen_at((3.73, 4.5));
    app.begin_gesture(&cx, from, Modifiers::NONE);
    // Warm the move's targets and settle the inline reader answer before changing the display.
    app.update_gesture(&cx, to, Modifiers::NONE);
    for (scaling, want) in [(1.0, 0.2), (1.25, 0.1), (1.0, 0.2), (1.25, 0.1)] {
        app.ui.scaling = scaling;
        app.update_gesture(&cx, to, Modifiers::NONE);
        let dx = app.drag_preview().unwrap().delta.unwrap().0;
        assert!((dx - want).abs() < 1e-6, "at {scaling} the preview moved {dx}, expected {want}");
    }
    app.finish_gesture(&Context::default(), &cx, to, Modifiers::NONE);
    let shape = diacraft_engine::draw::shape_frame(app.session().document().unwrap(), 1, id).unwrap();
    assert!((shape.x - 3.1).abs() < 1e-6, "the release follows the preview");
}

#[test]
fn a_handle_is_found_within_reach_and_the_nearest_wins() {
    let cx = Cx {
        area: egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(800.0, 600.0)),
        view: crate::canvas::view::View { zoom: 1.0, center: (2.0, 1.5), ..crate::canvas::view::View::default() },
        page: 1,
        settings: crate::canvas::page_drawing::PageSettings::default(),
    };
    let basis = Basis { origin: (1.0, 1.0), ex: (1.0, 0.0), ey: (0.0, 1.0), w: 2.0, h: 1.0 };
    // 96 points to an inch: a reach of 8 points is about 0.083 inch.
    assert_eq!(handle_at(&basis, (3.02, 2.01), &cx), Some(Handle::NorthEast));
    assert_eq!(handle_at(&basis, (2.0, 1.0), &cx), Some(Handle::South));
    assert_eq!(handle_at(&basis, (2.0, 1.5), &cx), None);
    // A box too small for its side handles has none to take hold of.
    let small = Basis { origin: (1.0, 1.0), ex: (1.0, 0.0), ey: (0.0, 1.0), w: 0.2, h: 0.1 };
    assert_eq!(handle_at(&small, (1.1, 1.0), &cx), None);
    // A shape turned a quarter to the left has its own x axis going up the page: its east handle (the middle of the end of the x axis) is at
    // the top of the page's picture of it, and its south handle (the middle of the bottom edge of its own box) is on its right-hand side.
    let turned = Basis { origin: (3.0, 1.0), ex: (0.0, 1.0), ey: (-1.0, 0.0), w: 2.0, h: 1.0 };
    assert_eq!(handle_at(&turned, (2.0, 3.0), &cx), Some(Handle::NorthEast));
    assert_eq!(handle_at(&turned, (2.5, 3.0), &cx), Some(Handle::East));
    assert_eq!(handle_at(&turned, (3.0, 2.0), &cx), Some(Handle::South));
    assert_eq!(handle_at(&turned, (2.5, 2.0), &cx), None);
}

#[test]
fn the_end_of_a_connector_is_found_by_the_pointer() {
    let item = Item {
        id: 1,
        kind: Kind::Connector,
        open_line: false,
        corners: [(0.0, 0.0); 4],
        frame: ((0.0, 0.0), (4.0, 0.0)),
        turned: false,
        in_turned_group: false,
        rotate_locked: false,
        size_locks: Default::default(),
        no_obj_handles: false,
        no_align_box: false,
        select_mode: 1,
        holds_members: false,
        snap_members: true,
        pin: (2.0, 0.0),
        parent: None,
        degrees: 0.0,
        outline: vec![vec![(0.0, 0.0), (4.0, 0.0)]],
        painted: vec![true],
        inks: Vec::new(),
        hidden: false,
        text_blocks: Vec::new(),
        ends: Some(((0.0, 0.0), (4.0, 0.0))),
        glue: [None, None],
        bounds: ((0.0, 0.0), (4.0, 0.0)),
    };
    assert_eq!(end_at(&item, (0.05, 0.0), 0.1), Some(Which::Begin));
    assert_eq!(end_at(&item, (3.95, 0.02), 0.1), Some(Which::End));
    assert_eq!(end_at(&item, (2.0, 0.0), 0.1), None);
}
