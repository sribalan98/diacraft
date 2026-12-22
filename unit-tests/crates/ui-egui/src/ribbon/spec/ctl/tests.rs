//! The captions of the ribbon's tables against the list of translated words: each is a row of the list under the context it is looked up in, and a word with two
//! meanings has a context of its own at one of its places.

use std::collections::BTreeSet;

use super::super::*;
use crate::window::i18n::RIBBON_GROUP;

/// The list of the words to translate, as `cargo xtask i18n extract` writes it.
const LIST: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../i18n/app/source.tsv"));

/// The rows of the list: the context and the English text of each. No caption of the ribbon holds a character the list escapes.
fn listed() -> BTreeSet<(&'static str, &'static str)> {
    let rows = LIST.lines().filter(|line| !line.is_empty() && !line.starts_with('#'));
    rows.filter_map(|line| {
        let mut columns = line.split('\t');
        Some((columns.next()?, columns.next()?))
    })
    .collect()
}

/// Every control of the tabs and of the menus that stand outside them, each with the tab or the menu it is in.
fn every_control() -> Vec<(&'static str, Ctl)> {
    let mut found = Vec::new();
    for tab in all_tabs() {
        for group in tab.groups {
            group.walk(&mut |ctl| found.push((tab.label, *ctl)));
        }
    }
    let menus: [(&str, &[Ctl]); 7] = [
        ("the shape's menu", CANVAS_MENU),
        ("the page's menu", EMPTY_CANVAS_MENU),
        ("the text's menu", TEXT_MENU),
        ("the ribbon's menu", RIBBON_MENU),
        ("a lane's menu", LANE_MENU),
        ("a phase's menu", PHASE_MENU),
        ("a connector's menu", CONNECTOR_MENU),
    ];
    for (name, menu) in menus {
        menu.iter().for_each(|row| row.walk(&mut |ctl| found.push((name, *ctl))));
    }
    for ctl in [MINI_STYLES, MINI_ALIGN, MINI_BRING_TO_FRONT, MINI_SEND_TO_BACK, MINI_BRING_FORWARD, MINI_SEND_BACKWARD] {
        ctl.walk(&mut |ctl| found.push(("the mini toolbar", *ctl)));
    }
    found
}

/// The three copies for other programs read as the engine's commands do: the captions written here for the list are the engine's labels.
#[test]
fn the_copies_for_other_programs_have_the_engines_labels() {
    assert_eq!(COPY_DRAWIO, diacraft_engine::cmd::COPY_DRAWIO_LABEL);
    assert_eq!(COPY_EXCALIDRAW, diacraft_engine::cmd::COPY_EXCALIDRAW_LABEL);
    assert_eq!(COPY_PAGE_EXCALIDRAW, diacraft_engine::cmd::COPY_PAGE_EXCALIDRAW_LABEL);
    let rows = listed();
    for caption in [COPY_DRAWIO, COPY_EXCALIDRAW, COPY_PAGE_EXCALIDRAW] {
        assert!(rows.contains(&(RIBBON, caption)), "{caption} is a row of the list");
    }
    let held = |menu: &[Ctl], caption: &str| menu.iter().any(|row| row.label == caption);
    assert!(held(CANVAS_MENU, COPY_DRAWIO) && held(CANVAS_MENU, COPY_EXCALIDRAW) && held(CONNECTOR_MENU, COPY_DRAWIO));
    assert!(held(EMPTY_CANVAS_MENU, COPY_PAGE_EXCALIDRAW));
}

/// A caption is looked up in its context, so the list has the row there: a context written at a control with no row of that name would show the other meaning's word.
#[test]
fn every_caption_is_a_row_of_the_list_under_the_context_it_is_looked_up_in() {
    let rows = listed();
    let mut lacking = Vec::new();
    for tab in all_tabs() {
        if !rows.contains(&(RIBBON_TAB, tab.label)) && !rows.contains(&(RIBBON, tab.label)) {
            lacking.push(format!("the tab {}", tab.label));
        }
        for group in tab.groups {
            if !rows.contains(&(RIBBON_GROUP, group.label)) && !rows.contains(&(RIBBON, group.label)) {
                lacking.push(format!("{}: the group {}", tab.label, group.label));
            }
        }
    }
    // The decorative dashes and line ends of DiaCraft's own are named as designs are, and a name is not translated.
    let named_design = |id: &str| ["DashStyle", "BeginMarker", "EndMarker"].iter().any(|kind| id.starts_with(kind));
    for (place, ctl) in every_control() {
        if ctl.kind != Kind::Separator && !named_design(ctl.id) && !rows.contains(&(ctl.context, ctl.label)) {
            lacking.push(format!("{place}: {} `{}` in `{}`", ctl.id, ctl.label, ctl.context));
        }
    }
    assert!(lacking.is_empty(), "captions with no row in i18n/app/source.tsv (run `cargo xtask i18n extract`):\n{}", lacking.join("\n"));
}

/// The words that mean two things, and the place of each that has a context of its own. The other place keeps the ribbon's context.
#[test]
fn a_word_with_two_meanings_has_a_context_of_its_own_at_one_place() {
    let own: BTreeSet<(&str, &str, &str)> =
        every_control().into_iter().filter(|(_, ctl)| ctl.context != RIBBON).map(|(_, ctl)| (ctl.context, ctl.label, ctl.id)).collect();
    let expected: BTreeSet<(&str, &str, &str)> = [
        ("ribbon.bullet", "None", "BulletNone"),
        ("ribbon.data-graphic", "Center", "DataGraphicPositionCenter"),
        ("ribbon.fill", "Grid", "FillPattern3"),
        ("ribbon.fill", "Solid", "FillPatternSolid"),
        ("ribbon.tool", "Line", "LineTool"),
    ]
    .into_iter()
    .collect();
    assert_eq!(own, expected);
    let rows = listed();
    for (context, label, _) in expected {
        assert!(rows.contains(&(RIBBON, label)), "{label} has another place, which keeps the ribbon's row");
        assert!(rows.contains(&(context, label)));
    }
    let named = |context: &'static str| -> BTreeSet<&str> { rows.iter().filter(|(c, _)| *c == context).map(|(_, english)| *english).collect() };
    assert_eq!(named(RIBBON_TAB), ["Insert"].into_iter().collect());
    assert_eq!(named(RIBBON_GROUP), ["Design"].into_iter().collect());
    assert_eq!(named("ribbon.data-graphic"), ["Callout", "Center"].into_iter().collect());
    assert_eq!(named("ribbon.font"), ["Size"].into_iter().collect());
}
