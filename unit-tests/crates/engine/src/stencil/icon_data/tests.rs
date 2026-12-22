//! The published icon data: every definition makes a master within the caps, is named after its file, and is the one definition of
//! its file.

use std::collections::BTreeSet;

use super::tabler;
use crate::iconset::{IconSeg, icon_master};

/// The pinned list, read as text: `(id, file)` of each row, in its order.
fn listed() -> Vec<(String, String)> {
    let text = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/icons/tabler/manifest.toml"));
    let value = |line: &str, key: &str| line.strip_prefix(key).map(|v| v.trim().trim_matches('"').to_owned());
    let ids: Vec<String> = text.lines().filter_map(|l| value(l, "id = ")).filter(|id| id.starts_with("tabler.")).collect();
    let files: Vec<String> = text.lines().filter_map(|l| value(l, "file = ")).collect();
    assert_eq!(ids.len(), files.len());
    ids.into_iter().zip(files).collect()
}

#[test]
fn each_listed_file_has_one_definition_named_after_it_in_the_lists_order() {
    let rows = listed();
    assert_eq!(tabler::TABLER.len(), rows.len(), "one definition for each file of the list");
    for (def, (id, file)) in tabler::TABLER.iter().zip(&rows) {
        assert_eq!(def.id, id, "in the list's order");
        assert_eq!(format!("outline/{}.svg", def.id.trim_start_matches("tabler.")), *file);
    }
    let files: BTreeSet<&String> = rows.iter().map(|(_, f)| f).collect();
    assert_eq!(files.len(), rows.len(), "no file is listed twice");
    let at: BTreeSet<*const crate::iconset::IconDef> = tabler::TABLER.iter().map(|d| std::ptr::from_ref(*d)).collect();
    assert_eq!(at.len(), rows.len(), "every definition is its own");
    assert!(std::ptr::eq(tabler::by_id("tabler.dice-5").unwrap(), &tabler::DICE_5));
    assert!(std::ptr::eq(tabler::by_id("tabler.bulb").unwrap(), &tabler::BULB));
    assert!(tabler::by_id("tabler.nothing").is_none());
}

#[test]
fn every_published_definition_makes_a_master_within_the_caps() {
    for def in tabler::TABLER {
        let master = icon_master(def, 1).unwrap_or_else(|e| panic!("{}: {e}", def.id));
        assert_eq!(master.name.as_deref(), Some(def.name));
        assert!((def.width - 1.0).abs() < 1e-12 && (def.height - 1.0).abs() < 1e-12, "{}: Tabler draws on a square", def.id);
        assert!((def.stroke - 2.0 / 24.0).abs() < 1e-9, "{}: the set's one stroke", def.id);
    }
}

#[test]
fn a_dot_the_file_fills_is_a_run_of_its_own_as_small_as_the_stroke() {
    // `dice-5` holds its box and five dots of half a unit across, which its file fills with the stroke's colour (the reading of the importer).
    let dice = &tabler::DICE_5;
    assert_eq!(dice.paths.len(), 6);
    for dot in &dice.paths[1..] {
        let xs = std::iter::once(dot.start.0).chain(dot.segs.iter().map(|s| match *s {
            IconSeg::Line(x, _) | IconSeg::Quad(_, _, x, _) | IconSeg::Cubic(_, _, _, _, x, _) => x,
        }));
        let (low, high) = xs.fold((f64::MAX, f64::MIN), |(l, h), x| (l.min(x), h.max(x)));
        assert!((high - low) * 24.0 <= 1.0 + 1e-6, "a dot of {}", (high - low) * 24.0);
    }
}
