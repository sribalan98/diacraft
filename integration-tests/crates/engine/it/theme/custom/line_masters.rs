//! The line masters of the Line Patterns stencil drawn as patterns: a shape formatted with a shipped line master is
//! exported with its line in the pattern, which the export says by skipping nothing.
//!
//! The rectangle is about 5.5 inches around: nine of these masters are longer than that, so that one copy covers the whole outline.

use serde_json::json;

use crate::support::odg_build::Dir;
use crate::{blank_session, run};

/// Draws a rectangle 1.5 by 1.25 inch with the line pattern of `master` and exports it as SVG.
fn assert_drawn_as_a_pattern(master: &str) {
    let mut s = blank_session();
    let dropped = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 3.0, "y": 3.0 }));
    let ids = json!([dropped["id"]]);
    run(&mut s, "shape.size", json!({ "ids": ids, "page": 1, "width": 1.5, "height": 1.25 }));
    run(&mut s, "shape.format", json!({ "ids": ids, "line_pattern_master": master }));
    let dir = Dir::new();
    let answer = run(&mut s, "file.export", json!({ "path": dir.path("line.svg") }));
    assert_eq!(answer["skipped"], json!([]), "{master} is drawn solid or left out");
}

#[test]
fn the_border_line_master_is_drawn_as_a_pattern() {
    assert_drawn_as_a_pattern("line-patterns.border");
}

#[test]
fn the_double_length_border_line_master_is_drawn_as_a_pattern() {
    assert_drawn_as_a_pattern("line-patterns.borderx2");
}

#[test]
fn the_center_line_master_is_drawn_as_a_pattern() {
    assert_drawn_as_a_pattern("line-patterns.center");
}

#[test]
fn the_double_length_center_line_master_is_drawn_as_a_pattern() {
    assert_drawn_as_a_pattern("line-patterns.centerx2");
}

#[test]
fn the_double_length_dash_dot_line_master_is_drawn_as_a_pattern() {
    assert_drawn_as_a_pattern("line-patterns.dashdotx2");
}

#[test]
fn the_double_length_dashed_line_master_is_drawn_as_a_pattern() {
    assert_drawn_as_a_pattern("line-patterns.dashedx2");
}

#[test]
fn the_double_length_divide_line_master_is_drawn_as_a_pattern() {
    assert_drawn_as_a_pattern("line-patterns.dividex2");
}

#[test]
fn the_phantom_line_master_is_drawn_as_a_pattern() {
    assert_drawn_as_a_pattern("line-patterns.phantom");
}

#[test]
fn the_double_length_phantom_line_master_is_drawn_as_a_pattern() {
    assert_drawn_as_a_pattern("line-patterns.phantomx2");
}

#[test]
fn the_dot_line_master_is_drawn_as_a_pattern() {
    assert_drawn_as_a_pattern("line-patterns.dot");
}

#[test]
fn the_half_length_dot_line_master_is_drawn_as_a_pattern() {
    assert_drawn_as_a_pattern("line-patterns.dot2");
}

#[test]
fn the_double_length_dot_line_master_is_drawn_as_a_pattern() {
    assert_drawn_as_a_pattern("line-patterns.dotx2");
}

#[test]
fn a_dropped_dot_line_master_shows_eight_dots_filled_in_black() {
    for master in ["line-patterns.dot", "line-patterns.dot2", "line-patterns.dotx2"] {
        let mut s = blank_session();
        run(&mut s, "shape.drop", json!({ "master": master, "page": 1, "x": 3.0, "y": 3.0 }));
        let dir = Dir::new();
        run(&mut s, "file.export", json!({ "path": dir.path("dots.svg") }));
        let svg = std::fs::read_to_string(dir.path("dots.svg")).unwrap();
        let dots: Vec<&str> = svg.lines().flat_map(|line| line.split("<path ")).filter(|p| p.contains("fill=\"#000000\"")).collect();
        let runs: usize = dots.iter().map(|p| p.matches('M').count()).sum();
        assert_eq!(runs, 8, "{master}: {svg}");
    }
}
