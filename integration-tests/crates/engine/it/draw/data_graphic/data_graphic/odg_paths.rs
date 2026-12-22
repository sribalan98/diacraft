//! Read only the standard outlines and frames from a copy of the saved drawing stripped of its private attributes.

use super::{apply_to, host};
use crate::draw::connect::conn_points::conn_points_files::without_extension_attributes;
use crate::io::check::save_check_misses::{all, graphic_styles, parse};
use crate::support::native_common::{Dir, opened};
use crate::support::odg_build::content_of;
use crate::{blank_session, run};
use diacraft_engine::Session;
use serde_json::json;

struct Outline {
    path: String,
    left: f64,
    width: f64,
}

fn outlines(bytes: &[u8]) -> Vec<Outline> {
    let content = content_of(&without_extension_attributes(bytes));
    assert!(!content.contains(" diacraft:"));
    let root = parse(&content);
    let mut elements = Vec::new();
    all(&root, &mut elements);
    elements
        .into_iter()
        .filter(|el| el.name == "draw:custom-shape")
        .map(|el| {
            let geom = el.child("enhanced-geometry").unwrap();
            assert_eq!(geom.attr("svg:viewBox"), Some("0 0 21600 21600"));
            let inches = |name| el.attr(name).unwrap().strip_suffix("in").unwrap().parse().unwrap();
            Outline { path: geom.attr("draw:enhanced-path").unwrap().to_owned(), left: inches("svg:x"), width: inches("svg:width") }
        })
        .collect()
}

fn save(s: &mut Session, dir: &Dir) -> Vec<Outline> {
    run(s, "file.save_as", json!({"path": dir.path("drawing.odg")}));
    outlines(&dir.read("drawing.odg"))
}

fn assert_path(got: &Outline, want: &str) {
    let tokens: Vec<_> = got.path.split_whitespace().collect();
    assert_eq!(tokens.len(), want.split_whitespace().count(), "{}", got.path);
    for (a, b) in tokens.into_iter().zip(want.split_whitespace()) {
        if let Ok(n) = b.parse::<f64>() {
            assert!((a.parse::<f64>().unwrap() - n).abs() < 0.01, "{a} against {b} in {}", got.path);
        } else {
            assert_eq!(a, b, "{}", got.path);
        }
    }
}

#[test]
fn quay_spliced_into_an_odg_has_two_leader_segments_and_a_stroked_open_tip() {
    let dir = Dir::new();
    let path = dir.path("drawing.odg");
    run(&mut blank_session(), "file.save_as", json!({"path":path}));
    let mut s = opened(&path);
    run(&mut s, "callout.insert", json!({"style":"quay_elbow","x":5,"y":3,"text":"Point"}));
    run(&mut s, "file.save", json!({}));
    let bytes = dir.read("drawing.odg");
    let shapes = outlines(&bytes);
    let [quay] = shapes.as_slice() else { panic!("expected the callout alone") };
    assert_path(
        quay,
        concat!("M 0 18360 L 10327.5 18360 10327.5 0 0 0 0 18360 Z N ", "M 10327.5 9180 L 20736 9180 20736 18912 U 20736 19872 540 960 0 360 F N"),
    );
    let mut again = opened(&path);
    run(&mut again, "file.save", json!({}));
    let saved = dir.read("drawing.odg");
    assert_eq!(content_of(&without_extension_attributes(&saved)), content_of(&without_extension_attributes(&bytes)));
    let geometry_rows = |bytes: &[u8]| -> std::collections::BTreeMap<_, _> {
        graphic_styles(bytes).into_values().flat_map(|(_, attrs)| attrs).filter(|(name, _)| name.starts_with("diacraft:s-Geometry-")).collect()
    };
    let rows = geometry_rows(&bytes);
    assert_eq!(rows.len(), 3, "the square, leader and ring keep their editable rows");
    assert_eq!(geometry_rows(&saved), rows);
    run(&mut again, "shape.set_text", json!({"id":1,"text":"Edited"}));
    run(&mut again, "file.save", json!({}));
    let edited = dir.read("drawing.odg");
    assert_eq!(outlines(&edited)[0].path, quay.path, "splicing text preserves the outline");
    assert_eq!(geometry_rows(&edited), rows);
}

#[test]
fn gauge_fill_follows_the_field_and_the_notch_stays_at_four_fifths() {
    for (progress, edge) in [(65, 14040), (25, 5400)] {
        let mut s = blank_session();
        let id = host(&mut s, 2.0, 6.0);
        apply_to(&mut s, "estuary-gauge", id);
        run(&mut s, "shapedata.set", json!({"id":id,"row":"Progress","value":progress.to_string()}));
        let parts = save(&mut s, &Dir::new());
        let [_, _, track, bar, border, notch] = parts.as_slice() else { panic!("expected the host and the five gauge parts") };
        assert_path(track, "M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z S N");
        assert_path(bar, &format!("M 0 21600 L {edge} 21600 {edge} 0 0 0 0 21600 Z S N"));
        assert_path(border, "M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z F N");
        assert_path(notch, "M 10800 0 L 10800 21600 F N");
        assert_eq!((bar.left, bar.width), (track.left, track.width));
        assert!(((notch.left + notch.width * 0.5 - track.left) / track.width - 0.8).abs() < 1e-7);
    }
}

#[test]
fn sail_tag_has_a_point_on_the_right() {
    let mut s = blank_session();
    let id = host(&mut s, 5.0, 6.0);
    apply_to(&mut s, "sail-tag", id);
    let parts = save(&mut s, &Dir::new());
    let [_, field, tag] = parts.as_slice() else { panic!("expected the host, field and tag") };
    assert_path(field, "M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z F S N");
    assert_path(tag, "M 0 0 L 19042.56 0 21600 10800 19042.56 21600 0 21600 0 0 Z S N");
}

#[test]
fn tally_has_four_separate_bounded_strokes_crossed_by_one_slash() {
    let mut s = blank_session();
    let id = host(&mut s, 4.0, 3.0);
    apply_to(&mut s, "quill-tally", id);
    let parts = save(&mut s, &Dir::new());
    let [_, _, a, b, c, d, slash] = parts.as_slice() else { panic!("expected the host, field and five strokes") };
    let mut last = slash.left;
    for stroke in [a, b, c, d] {
        assert_path(stroke, "M 10800 21600 L 10800 0 F N");
        assert!(stroke.left > last);
        last = stroke.left + stroke.width;
    }
    assert!(slash.left + slash.width > last);
    assert_path(slash, "M 0 21600 L 21600 0 F N");
}
