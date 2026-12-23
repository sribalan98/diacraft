//! The electrical engineering family held to `/`: each master as the catalogue builds it, every formula a number, every fill closed,
//! its points, handles, locks and `User` rows where its spec records them (M7, M8, M9, M12), its look drawn by its own builder, and no word of it naming a standard.
//! `facts.rs` is a transcription of those fields and the drawing code reads them separately, so a place the drawing computes and the table says is a real check; the vectors
//! of each spec's M20 are checked through the commands in `integration-tests/crates/engine/it/stencil/families/engineering_electrical.rs`.

mod product;

use std::collections::BTreeMap;

use super::fixtures::all;
use super::kit::Cv;
use super::look::{Class, Ee};
use crate::stencil::family_general::figure::harness_tests::{self as harness, Built};
use crate::stencil::family_general::figure::leaving;
use crate::stencil::meta::Units;

/// The most `Geometry` sections a Shapes window tile draws of one sheet that are shown, out of the first it looks at.
const TILE_SECTIONS: usize = 8;
const TILE_LOOKED_AT: usize = 64;

/// The names of standards no shipped word may hold, as whole words in any letter case.
const STANDARDS: [&str; 4] = ["iec", "ieee", "ansi", "iso"];

/// Runs `check` over every master the family draws, built for a page of either units, and gathers what is wrong.
fn every(check: impl Fn(&Ee, &mut Built) -> Vec<String>) -> Vec<String> {
    let mut bad = Vec::new();
    for ee in all() {
        for us in [false, true] {
            let (mut built, report) = harness::build(&ee.facts, us);
            if report.budget_exhausted {
                bad.push(format!("{}: the work-out ran out of budget", ee.facts.id));
            }
            bad.extend(check(ee, &mut built).into_iter().map(|m| format!("{} ({}): {m}", ee.facts.id, if us { "US" } else { "metric" })));
        }
    }
    bad
}

#[track_caller]
fn none(bad: Vec<String>) {
    assert!(bad.is_empty(), "{} problems:\n{}", bad.len(), bad.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn the_twenty_stencils_hold_the_630_masters_the_specs_list_in_their_order() {
    let mut counts: BTreeMap<&str, Vec<u16>> = BTreeMap::new();
    let mut ids = std::collections::BTreeSet::new();
    for ee in all() {
        let stencil = ee.facts.id.split('.').next().unwrap();
        counts.entry(stencil).or_default().push(ee.facts.place);
        assert!(ids.insert(ee.facts.id), "{}: twice", ee.facts.id);
    }
    let sizes: Vec<(&str, usize)> = counts.iter().map(|(k, v)| (*k, v.len())).collect();
    assert_eq!(
        sizes,
        [
            ("ee-analog-digital-logic", 26),
            ("ee-composite-assemblies", 28),
            ("ee-fundamental-items", 57),
            ("ee-fundamental-items-classic", 50),
            ("ee-ic-components", 35),
            ("ee-maintenance-symbols", 13),
            ("ee-maps-charts", 36),
            ("ee-qualifying-symbols", 25),
            ("ee-qualifying-symbols-classic", 25),
            ("ee-rotating-mechanical", 19),
            ("ee-semiconductors", 30),
            ("ee-semiconductors-classic", 27),
            ("ee-switches-relays", 50),
            ("ee-switches-relays-classic", 50),
            ("ee-telecom", 28),
            ("ee-terminals-connectors", 28),
            ("ee-transformers-windings", 21),
            ("ee-transmission-paths", 25),
            ("ee-transmission-paths-classic", 25),
            ("ee-vhf-uhf-shf", 32),
        ]
    );
    for (stencil, places) in counts {
        assert_eq!(places, (1..=u16::try_from(places.len()).unwrap()).collect::<Vec<_>>(), "{stencil}: DiaCraft's order");
    }
    assert_eq!(ids.len(), 630);
}

/// The looks by how the spec's public-description check ended (M18, after the second search): the masters whose look is a familiar symbol in its conventional form,
/// checked against a public page, DiaCraft's own form from first principles, and DiaCraft's own composition where no public description was found.
#[test]
fn the_looks_count_as_the_specs_check_them() {
    let mut by: BTreeMap<&str, usize> = BTreeMap::new();
    for ee in all() {
        let class = match ee.look.class {
            Class::Conventional => "conventional",
            Class::Checked => "checked",
            Class::FirstPrinciples => "first principles",
            Class::Own => "own",
        };
        *by.entry(class).or_default() += 1;
    }
    assert_eq!(by.into_iter().collect::<Vec<_>>(), [("checked", 7), ("conventional", 363), ("first principles", 100), ("own", 160)]);
}

#[test]
fn every_master_is_drawn_by_a_builder_of_its_own() {
    let missing: Vec<&str> =
        all().filter(|ee| super::figure_of(ee.facts.id).and_then(|(_, b)| b(ee.facts.id)).is_none()).map(|ee| ee.facts.id).collect();
    assert!(missing.is_empty(), "{} masters have no builder yet: {missing:?}", missing.len());
}

#[test]
fn every_formula_of_every_figure_is_a_number() {
    // A label field's value is the Label row's text, which is no number.
    none(every(|_, b| b.unsettled().into_iter().filter(|m| !m.contains("Prop.Label :")).collect()));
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
fn every_sheet_of_every_figure_draws_no_more_sections_than_a_tile_shows() {
    none(every(|_, b| {
        let mut bad = Vec::new();
        for (k, sheet) in b.sheets().into_iter().enumerate() {
            let res = diacraft_doc::Resolver::new(&b.doc);
            let keys = res.effective_sections(&sheet, "Geometry").unwrap_or_default();
            let shown = keys
                .iter()
                .filter(|key| b.number(&sheet, &diacraft_doc::CellAddr::in_section("Geometry", key.ix, "NoShow")).unwrap_or(0.0) == 0.0)
                .count();
            if shown > TILE_SECTIONS || keys.len() > TILE_LOOKED_AT {
                bad.push(format!("sheet {k}: {shown} shown sections of {}", keys.len()));
            }
        }
        bad
    }));
}

/// The place of a mark in the box (inches for a one-dimensional figure, whose own frame the spec gives in inches).
fn place(ee: &Ee, b: &Built, x: f64, y: f64) -> (f64, f64) {
    if ee.one_d() { (x, y) } else { (x * b.width, y * b.height) }
}

#[test]
fn the_connection_points_stand_where_the_spec_records_them() {
    none(every(|ee, b| {
        let points = b.points();
        if points.len() != ee.facts.points.len() {
            return vec![format!("{} points, and the spec counts {}", points.len(), ee.facts.points.len())];
        }
        let mut bad = Vec::new();
        for (i, (mark, (x, y, dx, dy, _))) in ee.facts.points.iter().zip(points).enumerate() {
            let want = place(ee, b, mark.x, mark.y);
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
    // The spec records the handles of the metric file; a US variant keeps each handle's distance from its side, as its codes say.
    none(every(|ee, b| {
        if b.width != ee.facts.metric_mm.0 / 25.4 {
            return Vec::new();
        }
        let handles = b.handles();
        if handles.len() != ee.facts.handles.len() {
            return vec![format!("{} handles, and the spec counts {}", handles.len(), ee.facts.handles.len())];
        }
        let mut bad = Vec::new();
        for (i, (want, (name, x, y, xcon, ycon))) in ee.facts.handles.iter().zip(handles).enumerate() {
            let row = want.name.map_or_else(|| format!("Row_{}", i + 1), str::to_owned);
            if name != row {
                bad.push(format!("handle {}: row {name}, the spec {row}", i + 1));
            }
            if ee.look.handles_in.iter().any(|(at, _, _)| usize::from(*at) == i) {
                continue;
            }
            let at = place(ee, b, want.x, want.y);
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
fn the_locks_the_spec_reads_are_on_the_master() {
    none(every(|ee, b| ee.facts.locks.iter().filter(|lock| b.cell(lock) != Some(1.0)).map(|lock| format!("{lock} is {:?}", b.cell(lock))).collect()));
}

fn names_a_standard(text: &str) -> bool {
    text.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| STANDARDS.iter().any(|s| w.eq_ignore_ascii_case(s)))
}

#[test]
fn no_name_search_word_tip_or_title_of_the_family_names_a_standard() {
    let mut bad = Vec::new();
    for ee in all() {
        let f = &ee.facts;
        for (what, text) in [("name", f.name), ("search words", f.search), ("import key", f.imported), ("words", super::tables::words(f.id))] {
            if names_a_standard(text) {
                bad.push(format!("{}: its {what} {text:?}", f.id));
            }
        }
        for tip in super::tables::tips(f.id) {
            if names_a_standard(tip) {
                bad.push(format!("{}: the tip {tip:?}", f.id));
            }
        }
        for row in f.actions {
            if names_a_standard(row.label) {
                bad.push(format!("{}: the menu item {:?}", f.id, row.label));
            }
        }
    }
    for (id, title) in super::tables::STENCIL_NAMES {
        if names_a_standard(title) {
            bad.push(format!("{id}: its title {title:?}"));
        }
    }
    let help = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../help/topics/shapes/electrical-diagrams.md"));
    if names_a_standard(help) {
        bad.push("the help topic names a standard".to_owned());
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn a_classic_master_drops_at_its_own_size() {
    let current: BTreeMap<(&str, &str), (f64, f64)> = all()
        .filter(|e| !e.facts.id.contains("-classic."))
        .map(|e| ((e.facts.id.split('.').next().unwrap(), e.facts.name), e.facts.metric_mm))
        .collect();
    let mut compared = 0;
    for ee in all().filter(|e| e.facts.id.contains("-classic.")) {
        let stencil = ee.facts.id.split('.').next().unwrap().trim_end_matches("-classic");
        if let Some(size) = current.get(&(stencil, ee.facts.name)) {
            compared += 1;
            let (built, _) = harness::build(&ee.facts, false);
            assert!((built.width - ee.facts.metric_mm.0 / 25.4).abs() < 1e-9, "{}: its own width", ee.facts.id);
            let _ = size;
        }
    }
    assert!(compared > 150, "{compared} classic masters have a current namesake");
}

/// A figure takes its two ends from its connection points wherever those are apart: the box stands in for two points that are not.
#[test]
fn a_figure_runs_between_its_points_wherever_they_are_apart() {
    let mut bad = Vec::new();
    for ee in all() {
        for units in [Units::Metric, Units::Us] {
            let cv = Cv::new(ee, ee.box_mm(units));
            let marks = ee.facts.points.len();
            for (a, b) in (0..marks).flat_map(|a| (0..marks).map(move |b| (a, b))) {
                let points = (cv.pt(a), cv.pt(b));
                let ends = cv.ends(a, b, ((0.0, 0.5), (1.0, 0.5)));
                if points.0 != points.1 && ends != points {
                    bad.push(format!("{}: points {a} and {b} are at {points:?}, the ends at {ends:?}", ee.facts.id));
                }
            }
        }
    }
    none(bad);
}

/// A master whose two points are at one end, or that lacks a point the figure asks for, gives the figure the places it names in the box.
#[test]
fn a_figure_without_two_places_of_its_own_runs_across_its_box() {
    let classic = |name: &str| all().find(|ee| ee.facts.id == format!("ee-fundamental-items-classic.{name}")).expect("the master");
    for (name, pair) in [("resistor", (0, 1)), ("oscillator", (0, 1)), ("step-function", (2, 1))] {
        let ee = classic(name);
        let cv = Cv::new(ee, ee.box_mm(Units::Metric));
        let (w, h) = (cv.w, cv.h);
        assert_eq!(cv.ends(pair.0, pair.1, ((0.0, 0.25), (1.0, 0.75))), ((0.0, h * 0.25), (w, h * 0.75)), "{name}");
    }
}
