//! A dashed line copied as an EMF: the pattern a converted picture takes, and the dashes and gaps a reader of its EMF+ half draws.

use diacraft_engine::Session;
use diacraft_metafile::{Cap, Drawn, Kind, PathItem, Seg};
use serde_json::json;

use crate::draw::copy::clip_picture::{budget, picture, svg_dasharray, svg_root};
use crate::draw::group::metafile_convert::{members_of, number};
use crate::{blank_session, run};

/// The lines' weight, in points.
const WEIGHT: f64 = 4.0;

/// The weight in pixels at 96 to the inch, which the pictures of a copy are made at.
const WIDTH: f64 = WEIGHT * 96.0 / 72.0;

/// A session whose clipboard holds a horizontal line 6 in long, of `pattern` and `cap`.
fn copied(pattern: u8, cap: &str) -> Session {
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = blank_session();
    let id = run(&mut s, "shape.draw", json!({"tool": "line", "page": 1, "points": [[1.0, 4.0], [7.0, 4.0]]}))["id"].clone();
    run(&mut s, "shape.format", json!({"ids": [id], "line": "#000000", "weight": WEIGHT, "pattern": pattern, "line_cap": cap}));
    run(&mut s, "edit.copy", json!({"ids": [id]}));
    s
}

/// The marks and gaps the canvas shows, in turn, as the copy's SVG says them: a round or square cap adds half the weight to each end of a mark.
fn shown(s: &Session, cap: &str) -> Vec<f64> {
    let laid = svg_dasharray(&svg_root(&picture(s).svg(&budget()).unwrap())).expect("the line is dashed");
    let caps = if cap == "flat" { 0.0 } else { WIDTH };
    laid.iter().enumerate().map(|(i, d)| if i % 2 == 0 { d + caps } else { d - caps }).collect()
}

/// The marks and gaps a reader of the copy's EMF+ half draws, in turn: the lengths of its dashed pen, or of the figures of its line when the
/// pen has no dashes (square caps). The last figure may be cut by the line's end, so it is left out.
fn read_back(s: &Session) -> Vec<f64> {
    let picture = diacraft_metafile::parse(&picture(s).emf(&budget()).unwrap()).unwrap();
    assert_eq!(picture.kind, Kind::EmfPlus);
    let lines: Vec<&PathItem> = picture
        .items
        .iter()
        .filter_map(|i| match &i.drawn {
            Drawn::Path(p) if p.stroke.is_some() => Some(&**p),
            _ => None,
        })
        .collect();
    assert_eq!(lines.len(), 1, "one line");
    let stroke = lines[0].stroke.as_ref().unwrap();
    let caps = if stroke.cap == Cap::Butt { 0.0 } else { stroke.width };
    if !stroke.dashes.is_empty() {
        return stroke.dashes.iter().enumerate().map(|(i, d)| if i % 2 == 0 { d + caps } else { d - caps }).collect();
    }
    let (mut out, mut start, mut end) = (Vec::new(), None, [0.0f64; 2]);
    let at = |p: [f32; 2]| [f64::from(p[0]), f64::from(p[1])];
    let apart = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
    for seg in &lines[0].path.segs {
        match *seg {
            Seg::Move(p) => {
                if let Some(first) = start.replace(at(p)) {
                    out.extend([apart(first, end) + caps, apart(end, at(p)) - caps]);
                }
            }
            Seg::Line(p) => end = at(p),
            other => panic!("a dash of a straight line: {other:?}"),
        }
    }
    out
}

/// What a line converted from a copy takes: the pattern of the program's own nearest to the marks, as before whatever the pen's caps are.
#[test]
fn a_copied_dashed_line_converts_to_the_pattern_nearest_to_its_marks() {
    // The pattern drawn, and the one the converted line takes: 1 solid, 2 dashed, 3 dotted, 4 a dash and a dot.
    let patterns: [(u8, u8); 22] = [
        (2, 2),
        (3, 3),
        (4, 4),
        (5, 4),
        (6, 4),
        (7, 2),
        (8, 2),
        (9, 2),
        (10, 3),
        (11, 4),
        (12, 4),
        (13, 4),
        (14, 2),
        (15, 2),
        (16, 2),
        (17, 3),
        (18, 4),
        (19, 4),
        (20, 4),
        (21, 2),
        (22, 2),
        (23, 2),
    ];
    let mut wrong = Vec::new();
    for cap in ["round", "flat"] {
        for (pattern, nearest) in patterns {
            let emf = picture(&copied(pattern, cap)).emf(&budget()).unwrap();
            let (_, members, answer) = members_of(&emf);
            let taken = number(&members[0], "LinePattern");
            if (taken - f64::from(nearest)).abs() > 1.0e-9 {
                wrong.push(format!("pattern {pattern}, {cap} caps: {taken} and not {nearest} ({answer})"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A dashed line of each cap, copied as an EMF and read back from its EMF+ half, is drawn with the dashes and gaps the canvas shows, within
/// half a pixel at 300 to the inch.
#[test]
fn a_copied_dashed_line_is_read_back_with_the_dashes_and_gaps_it_was_shown_with() {
    let to_300 = 300.0 / 96.0;
    let mut wrong = Vec::new();
    for cap in ["round", "flat", "square"] {
        for pattern in [2, 3, 4, 9, 16, 23] {
            let s = copied(pattern, cap);
            let (canvas, read) = (shown(&s, cap), read_back(&s));
            assert!(read.len() >= canvas.len(), "pattern {pattern}, {cap} caps: {read:?} against {canvas:?}");
            for (i, got) in read.iter().enumerate() {
                let want = canvas[i % canvas.len()];
                if (got - want).abs() * to_300 > 0.5 {
                    wrong.push(format!("pattern {pattern}, {cap} caps, entry {i}: {got} and not {want}"));
                    break;
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
