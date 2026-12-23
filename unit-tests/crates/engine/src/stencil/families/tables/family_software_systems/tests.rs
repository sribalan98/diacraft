//! The system, program and website family held to `/`: each master as the catalogue builds it, every formula a number, every fill closed,
//! and its points, handles, locks and `User` rows where its spec records them (M7, M8, M9, M12). `facts.rs` is a transcription of those fields and the drawing code reads them
//! separately, so a place the drawing computes and the table says is a real check; the vectors of each spec's M20 are checked through the commands in `integration-tests/crates/engine/it/stencil/families/software_systems.rs`.

mod product;

use std::sync::LazyLock;

use super::look::{Frame, Sys};
use super::site_map::kinds;
use super::{fixtures::all, site_map_master};
use crate::stencil::family_general::figure::harness_tests::{self as harness, Built};
use crate::stencil::family_general::figure::{Kind, leaving};
use crate::stencil::{Units, catalogue, find_master};

const TABLE: &str = include_str!("tests.tsv");

/// One kind per node: a word, a media type, a file extension or an address, and the node it gives.
static KINDS: LazyLock<Vec<(&'static str, &'static str)>> =
    LazyLock::new(|| rows("kinds", 38).iter().map(|row| (leak(row.get("kind")), leak(row.get("stem")))).collect());

fn rows(case: &str, count: usize) -> Vec<diacraft_testkit_base::tsv::Row> {
    let rows: Vec<_> = diacraft_testkit_base::tsv::rows(TABLE).into_iter().filter(|row| row.get("case") == case).collect();
    assert_eq!(rows.len(), count, "{case}");
    rows
}

fn leak(text: &str) -> &'static str {
    Box::leak(text.to_owned().into_boxed_str())
}

// ---- the site map wizard's function ------------------------------------------------------------------------------------

/// Runs `check` over every master the family draws, built for a page of either units, and gathers what is wrong.
fn every(check: impl Fn(&Sys, &mut Built) -> Vec<String>) -> Vec<String> {
    let mut bad = Vec::new();
    for sys in all().filter(|s| s.look.frame != Frame::Routed) {
        for us in [false, true] {
            let (mut built, report) = harness::build(&sys.facts, us);
            if report.budget_exhausted {
                bad.push(format!("{}: the work-out ran out of budget", sys.facts.id));
            }
            bad.extend(check(sys, &mut built).into_iter().map(|m| format!("{} ({}): {m}", sys.facts.id, if us { "US" } else { "metric" })));
        }
    }
    bad
}

#[track_caller]
fn none(bad: Vec<String>) {
    assert!(bad.is_empty(), "{} problems:\n{}", bad.len(), bad.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn the_six_stencils_hold_the_159_masters_the_specs_list_in_their_order() {
    let mut counts = std::collections::BTreeMap::new();
    let mut ids = std::collections::BTreeSet::new();
    for sys in all() {
        let stencil = sys.facts.id.split('.').next().unwrap();
        let places = counts.entry(stencil).or_insert_with(Vec::new);
        places.push(sys.facts.place);
        assert!(ids.insert(sys.facts.id), "{}: twice", sys.facts.id);
    }
    let sizes: Vec<(&str, usize)> = counts.iter().map(|(k, v)| (*k, v.len())).collect();
    let size_rows = rows("sizes", 6);
    let want: Vec<(&str, usize)> = size_rows.iter().map(|row| (row.get("stencil"), usize::try_from(row.i64("count")).unwrap())).collect();
    assert_eq!(sizes, want);
    for (stencil, places) in counts {
        assert_eq!(places, (1..=u16::try_from(places.len()).unwrap()).collect::<Vec<_>>(), "{stencil}: DiaCraft's order");
    }
    assert_eq!(ids.len(), 159);
}

#[test]
fn every_formula_of_every_figure_is_a_number() {
    none(every(|_, b| b.unsettled()));
}

#[test]
fn every_filled_path_of_every_figure_comes_back_to_its_start() {
    none(every(|_, b| b.open_fills()));
}

#[test]
fn every_figure_draws_a_path() {
    none(every(|_, b| if b.vertices().is_empty() { vec!["nothing is drawn".to_owned()] } else { Vec::new() }));
}

#[test]
fn a_site_map_node_and_its_link_form_are_groups_of_five_members() {
    none(every(|sys, b| {
        let node = sys.facts.id.starts_with("web-site-map.") && !sys.one_d();
        if node && b.members() != 5 { vec![format!("{} members", b.members())] } else { Vec::new() }
    }));
}

/// The place of a mark in the box (inches for a one-dimensional figure, whose own frame the spec gives in inches).
fn place(sys: &Sys, b: &Built, x: f64, y: f64) -> (f64, f64) {
    if sys.one_d() { (x, y) } else { (x * b.width, y * b.height) }
}

#[test]
fn the_connection_points_stand_where_the_spec_records_them() {
    none(every(|sys, b| {
        let points = b.points();
        if points.len() != sys.facts.points.len() {
            return vec![format!("{} points, and the spec counts {}", points.len(), sys.facts.points.len())];
        }
        let mut bad = Vec::new();
        for (i, (mark, (x, y, dx, dy, _))) in sys.facts.points.iter().zip(points).enumerate() {
            let want = place(sys, b, mark.x, mark.y);
            if (x - want.0).abs() > 0.004 || (y - want.1).abs() > 0.004 {
                bad.push(format!("point {}: ({x:.4}, {y:.4}), the spec ({:.4}, {:.4})", i + 1, want.0, want.1));
            }
            let (wx, wy) = leaving(mark.arrival);
            if (dx - wx).abs() > 1e-6 || (dy - wy).abs() > 1e-6 {
                bad.push(format!("point {}: direction ({dx}, {dy}), want ({wx}, {wy})", i + 1));
            }
        }
        bad
    }));
}

#[test]
fn the_control_handles_stand_where_the_spec_records_them_with_its_behaviour_codes() {
    none(every(|sys, b| {
        let handles = b.handles();
        if handles.len() != sys.facts.handles.len() {
            return vec![format!("{} handles, and the spec counts {}", handles.len(), sys.facts.handles.len())];
        }
        let mut bad = Vec::new();
        for (i, (want, (name, x, y, xcon, ycon))) in sys.facts.handles.iter().zip(handles).enumerate() {
            let row = want.name.map_or_else(|| format!("Row_{}", i + 1), str::to_owned);
            if name != row {
                bad.push(format!("handle {}: row {name}, the spec {row}", i + 1));
            }
            let at = place(sys, b, want.x, want.y);
            if (x - at.0).abs() > 0.004 || (y - at.1).abs() > 0.004 {
                bad.push(format!("handle {}: ({x:.4}, {y:.4}), the spec ({:.4}, {:.4})", i + 1, at.0, at.1));
            }
            if (xcon, ycon) != (f64::from(want.xcon), f64::from(want.ycon)) {
                bad.push(format!("handle {}: codes ({xcon}, {ycon}), the spec ({}, {})", i + 1, want.xcon, want.ycon));
            }
        }
        bad
    }));
}

#[test]
fn the_locks_and_user_rows_the_spec_reads_are_on_the_master() {
    none(every(|sys, b| {
        let mut bad = Vec::new();
        for lock in sys.facts.locks {
            if b.cell(lock) != Some(1.0) {
                bad.push(format!("{lock} is {:?}", b.cell(lock)));
            }
        }
        let rows = b.rows("User");
        for (name, value) in sys.facts.user.iter().filter(|(n, _)| *n != "visDescription") {
            let found = rows.iter().find(|(key, _)| matches!(key, diacraft_doc::RowKey::Name(n) if n.as_ref() == *name));
            let Some((_, cells)) = found else {
                bad.push(format!("no User.{name}"));
                continue;
            };
            // A number the spec reads, in inches for a length in millimetres.
            let number = value.split_whitespace().next().and_then(|n| n.parse::<f64>().ok());
            let want = match (number, value.ends_with(" mm")) {
                (Some(n), true) => Some(n / 25.4),
                (n, _) => n,
            };
            if let (Some(want), Some(got)) = (want, cells.get("Value"))
                && (want - got).abs() > 1e-6
            {
                bad.push(format!("User.{name} is {got}, the spec {value}"));
            }
        }
        bad
    }));
}

#[test]
fn a_one_dimensional_master_draws_the_line_ends_and_pattern_its_spec_reads() {
    for sys in all().filter(|s| s.one_d()) {
        let spec = find_master(sys.facts.id).unwrap();
        let ends = spec.look().unwrap_or_else(|| panic!("{}: a line", sys.facts.id)).numbers();
        // A line the observation reads with no pattern (0) is drawn solid: its figure is its line.
        assert_eq!((ends.0, ends.1, ends.2), (sys.look.begin, sys.look.end, sys.look.line_pattern.max(1)), "{}", sys.facts.id);
    }
}

#[test]
fn every_master_is_a_group_where_its_spec_counts_members_and_the_drawing_needs_them() {
    // The spec's member counts are the reference's drawing (DiaCraft draws its own); a node is the one whose five members the spec names.
    for sys in all().filter(|s| matches!(s.facts.kind, Kind::Group(5)) && s.facts.id.starts_with("web-site-map.")) {
        let (built, _) = harness::build(&sys.facts, false);
        assert_eq!(built.members(), 5, "{}", sys.facts.id);
    }
}

#[test]
fn the_site_map_function_names_the_node_of_each_kind_it_knows_and_its_link_form() {
    assert_eq!(KINDS.len(), 38);
    let known: Vec<&str> = kinds::tests::known().collect();
    for (kind, stem) in KINDS.iter().copied() {
        assert!(known.contains(&stem), "{stem}: a kind the function knows");
        let node = format!("web-site-map.{stem}");
        assert_eq!(site_map_master(kind, false), node, "{kind}");
        assert_eq!(site_map_master(kind, true), format!("{node}-links"), "{kind}: the link form");
        let master = find_master(&node).unwrap_or_else(|| panic!("{node} is a master"));
        assert!(!master.is_hidden(), "{node}: a node is shown");
        let link = find_master(&format!("{node}-links")).unwrap_or_else(|| panic!("{node}-links is a master"));
        assert!(link.is_hidden(), "{node}-links: a link form is hidden");
    }
    // Every node the stencil shows but the off-page node and the connectors is one kind's.
    let stems: std::collections::BTreeSet<&str> = KINDS.iter().map(|(_, stem)| *stem).collect();
    assert_eq!(stems.len(), 38);
}

#[test]
fn an_unknown_empty_or_overlong_kind_gives_the_plain_page_and_never_an_error() {
    for kind in [
        "",
        "   ",
        "nothing we know",
        "application/x-unheard-of",
        "https://example.org/",
        "https://example.org/page",
        "gopher://old",
        ".zzz",
        "a/b/c",
        "::::",
    ] {
        assert_eq!(site_map_master(kind, false), "web-site-map.html", "{kind:?}");
        assert_eq!(site_map_master(kind, true), "web-site-map.html-links", "{kind:?}");
    }
    let long = "x".repeat(10_000);
    assert_eq!(site_map_master(&long, false), "web-site-map.html");
    let long_image = format!("{}.png", "x".repeat(5_000));
    assert_eq!(site_map_master(&long_image, false), "web-site-map.html", "past the length read, a plain page");
    // A web address's file decides; its query and fragment do not.
    assert_eq!(site_map_master("https://example.org/a/b.css?v=2#x", false), "web-site-map.style-sheet");
    assert_eq!(site_map_master("https://example.org?next=/a.png", false), "web-site-map.html", "a query before any path names no file");
    assert_eq!(site_map_master("http://example.org/index.html", false), "web-site-map.html");
    assert_eq!(site_map_master("IMAGE/JPEG", false), "web-site-map.graphic-bitmap");
    assert_eq!(site_map_master("image/x-new-kind", false), "web-site-map.graphic-bitmap", "an image of a type not listed");
}

#[test]
fn the_family_is_built_for_both_units_at_the_metric_size_the_specs_record() {
    for sys in all() {
        let spec = catalogue::current().find_exact(sys.facts.id).unwrap();
        assert_eq!(spec.size_in(Units::Us), spec.size_in(Units::Metric), "{}: one size, no US size observed", sys.facts.id);
    }
}
