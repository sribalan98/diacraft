use super::*;

fn cx() -> Cx {
    Cx {
        area: egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(960.0, 480.0)),
        view: crate::canvas::view::View { zoom: 1.0, center: (5.0, 2.5), ..crate::canvas::view::View::default() },
        page: 1,
        settings: crate::canvas::page_drawing::PageSettings::default(),
    }
}

#[test]
fn the_view_sent_is_the_visible_part_of_the_page_rounded_to_a_millionth() {
    // 96 points to an inch: 960 by 480 points are 10 by 5 inches round the middle (5, 2.5).
    assert_eq!(view_of(&cx()), [0.0, 0.0, 10.0, 5.0]);
    let shifted =
        Cx { view: crate::canvas::view::View { zoom: 1.0, center: (5.0 + 1.0 / 3.0, 2.5), ..crate::canvas::view::View::default() }, ..cx() };
    let view = view_of(&shifted);
    assert_eq!(view, [sent(1.0 / 3.0), 0.0, sent(10.0 + 1.0 / 3.0), 5.0]);
    assert_eq!(view[0], 0.333333, "a number as the command takes it");
}

#[test]
fn a_mark_is_told_with_its_segment_and_its_label() {
    use diacraft_engine::snap::Target;
    let gap = Mark::Gap {
        axis: Axis::X,
        normal: None,
        from: (1.0, 2.0),
        to: (2.5, 2.0),
        value: 1.5,
        label: "1.5 in".to_owned(),
        chain: 3,
        own: true,
        hit: true,
    };
    let told = mark_json(&gap);
    assert_eq!(told["mark"], "gap");
    assert_eq!((&told["axis"], &told["label"], &told["chain"]), (&serde_json::json!("x"), &serde_json::json!("1.5 in"), &serde_json::json!(3)));
    assert_eq!((&told["from"], &told["to"]), (&serde_json::json!([1.0, 2.0]), &serde_json::json!([2.5, 2.0])));
    // A line along no axis is told by its normal in degrees, and has no axis.
    let line = Mark::Line {
        axis: Axis::Y,
        normal: Some(std::f64::consts::FRAC_PI_3 * 2.0),
        at: 0.5,
        from: (0.0, 0.0),
        to: (1.0, 1.0),
        targets: vec![Target::Alignment],
        shape: Some(7),
        count: 2,
        hit: false,
    };
    let told = mark_json(&line);
    assert_eq!(
        (&told["axis"], &told["normal"], &told["targets"], &told["shape"]),
        (&serde_json::Value::Null, &serde_json::json!(120.0), &serde_json::json!(["alignment"]), &serde_json::json!(7))
    );
    let place = Mark::Place { at: (1.0, 2.0), target: Target::ConnectionPoint, shape: Some(1), point: Some(2), hit: true };
    assert_eq!(
        (mark_json(&place)["target"].clone(), mark_json(&place)["point"].clone()),
        (serde_json::json!("connection_point"), serde_json::json!(2))
    );
    let angle = Mark::Angle { pivot: (1.0, 1.0), degrees: 33.0, label: "33 deg".to_owned(), matched: Some(4), step: None, hit: true };
    assert_eq!((mark_json(&angle)["label"].clone(), mark_json(&angle)["matched"].clone()), (serde_json::json!("33 deg"), serde_json::json!(4)));
    let size = Mark::Size {
        value: 2.0,
        label: "2 in".to_owned(),
        side: ((0.0, 0.0), (2.0, 0.0)),
        matched: Some((5, ((0.0, 3.0), (2.0, 3.0)))),
        count: 1,
        hit: true,
    };
    let told = mark_json(&size);
    assert_eq!((&told["label"], &told["matched"]["shape"]), (&serde_json::json!("2 in"), &serde_json::json!(5)));
}

/// `counting_builds` counts what a query made on this thread: the index of the shapes and the set of targets, each once for a page nobody made ready, and none on a page
/// that was made ready (the count the tests of the window hold to 0 is not one that counts nothing).
#[test]
fn counting_builds_counts_the_index_and_the_targets_a_query_made() {
    use diacraft_engine::snap::{Extras, Kind, Query, Rect, SnapPage, SnapSettings, Subject, Use, make_ready, snap_ext};
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
    let shape = |id: u32, x: f64| {
        ShapeBuilder::new(id)
            .cell("PinX", &x.to_string())
            .cell("PinY", "4")
            .cell("Width", "1")
            .cell("Height", "1")
            .cell("LocPinX", "0.5")
            .cell("LocPinY", "0.5")
    };
    let doc = DocBuilder::new()
        .page(1, PageBuilder::new().cell("PageWidth", "20").cell("PageHeight", "20").shape(shape(1, 3.0)).shape(shape(2, 7.0)))
        .build();
    let settings = SnapSettings { alignment_box: true, ..SnapSettings::of(&doc) };
    let ask = |page: &SnapPage| {
        let query = Query {
            subject: Subject::Box(Rect { x0: 2.0, y0: 3.0, x1: 3.0, y1: 4.0 }),
            using: Use::Place,
            moving: &[1],
            zoom: 96.0,
            own_points: &[],
        };
        counting_builds(|| snap_ext(&doc, page, &settings, &query, Extras::default()));
    };
    crate::work::reset();
    let cold = SnapPage::read(&doc, 1).unwrap();
    ask(&cold);
    assert_eq!(
        (crate::work::work().index_built_here, crate::work::work().targets_built_here),
        (1, 1),
        "a page nobody made ready is made by the query"
    );
    ask(&cold);
    assert_eq!((crate::work::work().index_built_here, crate::work::work().targets_built_here), (1, 1), "and once");
    crate::work::reset();
    let ready = SnapPage::read(&doc, 1).unwrap();
    make_ready(&doc, &ready, &settings, &[1], Kind::Box { framed: false });
    crate::work::reset();
    ask(&ready);
    assert_eq!((crate::work::work().index_built_here, crate::work::work().targets_built_here), (0, 0), "a page made ready builds nothing");
}

/// What a page is ready for after each answer: the kinds of one landing stay together, an answer that comes twice is one
/// entry, and the answer for other shapes takes the others away (the engine holds the one set it built last).
#[test]
fn a_page_is_ready_for_the_kinds_of_the_shapes_of_the_last_answer_each_once() {
    use diacraft_engine::snap::{Kind, Use};
    let of = |moving: &[u32], kind: Kind| Warm::new(moving, kind);
    let (boxed, place) = (Kind::Box { framed: false }, Kind::Point(Use::Place));
    let mut warm = Vec::new();
    note_ready(&mut warm, of(&[1], boxed));
    note_ready(&mut warm, of(&[1], place));
    assert_eq!(warm, [of(&[1], boxed), of(&[1], place)], "the two kinds of one landing wait together, in the order they were answered");
    note_ready(&mut warm, of(&[1], boxed));
    assert_eq!(warm.len(), 2, "an answer that comes twice is one entry and does not push the others out");
    note_ready(&mut warm, of(&[1], Kind::Turn));
    assert_eq!(warm, [of(&[1], boxed), of(&[1], place), of(&[1], Kind::Turn)]);
    note_ready(&mut warm, of(&[2], boxed));
    assert_eq!(warm, [of(&[2], boxed)], "another drag's shapes: what was made ready for the first is not ready any more");
    note_ready(&mut warm, of(&[1], boxed));
    assert_eq!(warm, [of(&[1], boxed)], "and the first drag asked again is ready only for itself");
    // The order the shapes were named in is no difference.
    note_ready(&mut warm, of(&[5, 3], Kind::Turn));
    note_ready(&mut warm, of(&[3, 5], boxed));
    assert_eq!(warm.len(), 2, "{warm:?}");
}

#[test]
fn lengths_are_sent_to_a_millionth() {
    assert_eq!(sent(1.0 / 3.0), 0.333333);
    assert_eq!(sent(2.0000004), 2.0);
}

/// A batch turns Snap off and renames the page there and back: the page is as it was, and Snap stays off. What a drag snaps by is the drawing's options, not the ones read before the batch.
#[test]
fn the_snap_options_of_a_batch_whose_edits_cancel_out_are_the_ones_a_drag_reads() {
    use serde_json::json;
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    session.execute("page.rename", &json!({"id": page, "name": "Flow"})).unwrap();
    session.execute("snap.set", &json!({"snap": true})).unwrap();
    let mut w = egui_kittest::Harness::builder().with_size([1280.0, 900.0]).build_eframe(|_| {
        DiacraftApp::new(session, None).with_inline_pictures(crate::render_worker::bundled_drawer()).with_clock(crate::clock::Clock::manual())
    });
    w.run();
    assert!(w.state().snap_settings_now().unwrap().snap);
    let steps = json!({"commands": [
        {"command": "snap.set", "params": {"snap": false}},
        {"command": "page.rename", "params": {"id": page, "name": "Other"}},
        {"command": "page.rename", "params": {"id": page, "name": "Flow"}},
    ]});
    w.state_mut().execute("command.batch", &steps).unwrap();
    assert!(!SnapSettings::of(w.state().session().document().unwrap()).snap, "the batch left Snap off in the drawing");
    assert!(!w.state().snap_settings_now().unwrap().snap, "a drag reads the options the drawing holds");
}
