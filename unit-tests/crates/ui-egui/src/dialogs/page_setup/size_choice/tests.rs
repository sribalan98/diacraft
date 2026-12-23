//! The size each family of the Page Size tab's list opens on, checked against the engine's table of sizes, and the size a choice after another shows and sends.

use diacraft_engine::draw::paper::{Orientation, SIZES, scale_preset};
use diacraft_engine::draw::{PageSetup, PaperSetup, ScaleSetup};
use diacraft_units::Unit;

use super::{OPENING, family_opening};
use crate::dialogs::page_setup::{Dialog, DialogTab, Draft, SizeOption, alt_text};

/// The sizes the reference does not list in the family they are filed under.
const DIACRAFT_ONLY: [&str; 4] = ["executive", "statement", "a6", "arch_e"];

fn area(id: &str) -> f64 {
    SIZES.iter().find(|s| s.id == id).map_or(f64::NAN, |s| s.width * s.height)
}

#[test]
fn each_family_opens_on_the_smallest_size_the_reference_lists_in_it() {
    let opened: Vec<(&str, &str)> = OPENING.iter().filter_map(|(group, _)| family_opening(group).map(|s| (s.group, s.id))).collect();
    assert_eq!(
        opened,
        [("Standard", "letter"), ("Metric (ISO)", "a5"), ("JIS", "b5_jis"), ("ANSI Engineering", "ansi_a"), ("ANSI Architectural", "arch_a")]
    );
    for (group, id) in OPENING {
        let smaller = SIZES.iter().find(|s| s.group == group && !DIACRAFT_ONLY.contains(&s.id) && s.width * s.height < area(id) - 1.0e-9);
        assert!(smaller.is_none(), "{group}: {id} is not the smallest, {smaller:?} is smaller");
    }
}

#[test]
fn every_family_of_the_table_has_an_opening_size_of_its_own() {
    let mut groups: Vec<&str> = SIZES.iter().map(|s| s.group).collect();
    groups.dedup();
    assert_eq!(groups.len(), OPENING.len(), "a family the table lists has an opening size");
    for group in groups {
        assert!(OPENING.iter().any(|(family, _)| *family == group), "{group}");
        assert_eq!(family_opening(group).map(|s| s.group), Some(group));
    }
    assert!(family_opening("No such family").is_none());
}

fn portrait_page() -> PageSetup {
    let letter = SIZES.iter().find(|s| s.id == "letter").unwrap_or_else(|| panic!("the table lists Letter"));
    let scale = scale_preset("none").unwrap_or_else(|| panic!("the table lists no scale"));
    PageSetup {
        page: 1,
        name: "Page-1".to_owned(),
        background: false,
        back_page: None,
        width: letter.width,
        height: letter.height,
        drawing_width: letter.width,
        drawing_height: letter.height,
        units_per_inch: 1.0,
        orientation: Orientation::Portrait,
        size: Some(letter),
        paper: PaperSetup {
            kind: letter.paper_kind,
            known: None,
            assumed: true,
            width: letter.width,
            height: letter.height,
            orientation: Orientation::Portrait,
            orientation_set: false,
        },
        scale: ScaleSetup { paper: 1.0, drawing: 1.0, paper_unit: "in".to_owned(), drawing_unit: "in".to_owned(), kind: 0, preset: Some(scale) },
        units: Unit::Inch,
        auto_size: false,
        sheets: (1, 1),
    }
}

fn dialog_on(base: PageSetup) -> Dialog {
    let draft = Draft::of(&base, false);
    Dialog {
        tab: DialogTab::PageSize,
        page: base.page,
        fresh: None,
        base,
        print: None,
        draft,
        backgrounds: Vec::new(),
        can_be_background: true,
        error: None,
        scrolled_for: None,
        routing: None,
        alt: alt_text::Alt::default(),
        can_fit: false,
        fitted: None,
    }
}

#[test]
fn a_size_chosen_after_an_earlier_orientation_does_not_turn_the_page_away_from_its_boxes() {
    let mut dialog = dialog_on(portrait_page());
    assert_eq!(dialog.draft.size_option, SizeOption::Predefined);
    dialog.draft.orientation = Orientation::Landscape;
    std::mem::swap(&mut dialog.draft.width, &mut dialog.draft.height);
    dialog.draft.exact = dialog.draft.exact.map(|(w, h)| (h, w));
    dialog.draft.orientation_chosen = true;
    dialog.follow_size();
    dialog.draft.size_option = SizeOption::Auto;
    dialog.follow_size();
    dialog.draft.size_option = SizeOption::Custom;
    dialog.follow_size();
    let (width, height) = dialog.draft.custom_size().expect("the boxes show a size");
    let shown = Orientation::of(width, height);
    let commands = dialog.commands().expect("the dialog sends commands");
    let turns_away =
        commands.iter().find(|(id, params)| *id == "page.orientation" && params.get("orientation").and_then(|v| v.as_str()) != Some(shown.name()));
    assert!(turns_away.is_none(), "OK turns the page away from the size the boxes show: {commands:?}");
}
