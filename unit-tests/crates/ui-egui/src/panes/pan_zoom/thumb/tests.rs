use serde_json::json;

use super::*;

/// The picture of the page draws what the shape paints: a diamond's four corners, and when the shape paints nothing (no line and no fill) its box.
#[test]
fn a_shape_is_drawn_in_the_thumbnail_by_what_it_paints_and_by_its_box_when_it_paints_nothing() {
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    let id = u32::try_from(
        session.execute("shape.drop", &json!({"master": "diamond", "page": page, "x": 4.0, "y": 3.0})).unwrap()["id"].as_u64().unwrap(),
    )
    .unwrap();
    let thumb = |session: &diacraft_engine::Session| {
        let scene = Scene::build(session.document().unwrap(), page, session.revision()).unwrap();
        let item = scene.get(id).unwrap();
        let lines: Vec<Vec<P>> = Thumb::build(&scene, 0).lines.into_iter().map(|l| l.points).collect();
        (lines, box_of(&item.corners))
    };
    let (lines, boxed) = thumb(&session);
    assert_eq!(lines.len(), 1);
    assert_ne!(lines[0], boxed, "the diamond, not its box");
    for cell in ["LinePattern", "FillPattern"] {
        session.execute("sheet.set_cell", &json!({"id": id, "page": page, "cell": cell, "formula": "0"})).unwrap();
    }
    let (lines, boxed) = thumb(&session);
    assert_eq!(lines, vec![boxed], "a shape that paints nothing is its box");
}

#[test]
fn the_note_under_the_picture_counts_in_the_singular_and_the_plural() {
    let said = |simplified, left_out| Thumb { simplified, left_out, ..Thumb::default() }.words();
    assert_eq!(said(0, 0), None);
    assert_eq!(said(1, 0).as_deref(), Some("1 shape is drawn simplified."));
    assert_eq!(said(2, 0).as_deref(), Some("2 shapes are drawn simplified."));
    assert_eq!(said(0, 1).as_deref(), Some("1 shape is left out."));
    assert_eq!(said(3, 2).as_deref(), Some("3 shapes are drawn simplified and 2 left out."));
    assert_eq!(said(1, 1).as_deref(), Some("1 shape is drawn simplified and 1 left out."));
}

#[test]
fn a_long_path_is_thinned_to_the_most_a_path_keeps_with_its_ends_and_a_short_one_is_whole() {
    for len in [2usize, 5, 32, 33, 64, 1_000, 4_097] {
        let path: Vec<P> = (0..len).map(|i| (i as f64, (i * i % 7) as f64)).collect();
        let kept = thin(&path, PATH_POINTS);
        assert!(kept.len() <= PATH_POINTS && kept.len() >= 2, "{len}: {}", kept.len());
        assert_eq!(kept.first(), path.first());
        assert_eq!(kept.last(), path.last(), "the last point is kept: {len}");
        if len <= PATH_POINTS {
            assert_eq!(kept, path, "a short path is whole");
        }
    }
    assert!(thin(&[], PATH_POINTS).is_empty());
}
