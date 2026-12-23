//! The behaviours of the title blocks, the pattern masters, the icon sets and the measure tools,
//! through the public commands.

use std::sync::LazyLock;

use diacraft_doc::{Owner, TextPart};
use serde_json::json;

use super::super::dims::tests::shown;
use super::{AT, PAGE_SIZED, cell, drawing, drop_at, run};
use crate::Session;

const TABLE: &str = include_str!("behaviour.tsv");

/// The codes of the pattern stencils' order tables: import keys and search words, never shown.
static CODES: LazyLock<Vec<(&'static str, &'static str)>> =
    LazyLock::new(|| rows("codes", 23).iter().map(|row| (leak(row.get("master")), leak(row.get("code")))).collect());

fn rows(case: &str, count: usize) -> Vec<diacraft_testkit_base::tsv::Row> {
    let rows: Vec<_> = diacraft_testkit_base::tsv::rows(TABLE).into_iter().filter(|row| row.get("case") == case).collect();
    assert_eq!(rows.len(), count, "{case}");
    rows
}

fn leak(text: &str) -> &'static str {
    Box::leak(text.to_owned().into_boxed_str())
}

/// The ids of the members of shape `id` of page 1, in order.
fn members(s: &Session, id: u32) -> Vec<u32> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    doc.shape(&at).unwrap().children.iter().map(|m| m.id).collect()
}

/// What member `member` of shape `id` shows: its words and its fields' text.
fn member_text(s: &Session, id: u32, member: u32) -> String {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let group = doc.shape(&at).unwrap();
    let held = group.children.iter().find(|m| m.id == member).unwrap();
    held.text
        .as_ref()
        .map(|t| {
            t.parts
                .iter()
                .filter_map(|p| match p {
                    TextPart::Chars(c) => Some(c.to_string()),
                    TextPart::Fld { text, .. } => Some(text.to_string()),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn a_date_field_fills_itself_with_the_day_the_block_lands_on() {
    let mut s = Session::new();
    // 2026-11-28, midnight UTC.
    s.pin_clock(Some(1_795_824_000));
    run(&mut s, "file.new", json!({"units": "metric"}));
    let id = drop_at(&mut s, "title-blocks.date", AT);
    let parts = members(&s, id);
    assert_eq!(parts.len(), 2, "a label and a field");
    assert_eq!(member_text(&s, id, parts[1]), "28 November 2026");
}

#[test]
fn a_page_number_field_fills_itself_and_follows_a_new_page() {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "title-blocks.page-number", AT);
    let field = *members(&s, id).last().unwrap();
    assert_eq!(member_text(&s, id, field), "1 of 1");
    run(&mut s, "page.add", json!({}));
    assert_eq!(member_text(&s, id, field), "1 of 2", "the page count follows a new page");
}

#[test]
fn a_scale_field_shows_the_pages_scale_and_follows_it() {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "title-blocks.scale", AT);
    let field = *members(&s, id).last().unwrap();
    assert_eq!(member_text(&s, id, field), "1 mm. = 1 mm.");
    run(&mut s, "page.scale", json!({"paper": 1.0, "paper_unit": "mm", "drawing": 100.0, "drawing_unit": "mm"}));
    assert_eq!(member_text(&s, id, field), "1 mm. = 100 mm.");
}

#[test]
fn a_title_is_edited_by_typing_over_its_field_in_one_undo_step() {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "title-blocks.title", AT);
    let field = *members(&s, id).last().unwrap();
    let steps = s.history().map_or(0, |h| h.undo_len());
    run(&mut s, "shape.set_text", json!({"id": field, "page": 1, "text": "Ground floor plan"}));
    assert_eq!(member_text(&s, id, field), "Ground floor plan");
    assert_eq!(s.history().map_or(0, |h| h.undo_len()), steps + 1);
    run(&mut s, "edit.undo", json!({}));
    assert_ne!(member_text(&s, id, field), "Ground floor plan");
}

#[test]
fn label_at_left_moves_the_label_beside_the_field() {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "title-blocks.drawn-by", AT);
    let label = members(&s, id)[0];
    let above = cell(&s, label, "PinY");
    let items = run(&mut s, "shape.actions", json!({"id": id, "page": 1}));
    let row = items["items"].as_array().unwrap().iter().find(|i| i["label"] == "Label At Left").unwrap()["row"].clone();
    run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": row}));
    let beside = cell(&s, label, "PinY");
    assert!(beside < above, "the label comes down beside the field: {above} then {beside}");
}

#[test]
fn the_sheet_frames_take_the_pages_size_and_stand_on_its_middle() {
    for (units, size) in [("metric", (210.0 / 25.4, 297.0 / 25.4)), ("us", (8.5, 11.0))] {
        for master in PAGE_SIZED {
            let mut s = drawing(units);
            let id = drop_at(&mut s, master, (1.0, 1.0));
            let got = (cell(&s, id, "Width"), cell(&s, id, "Height"), cell(&s, id, "PinX"), cell(&s, id, "PinY"));
            let want = (size.0, size.1, size.0 / 2.0, size.1 / 2.0);
            assert!(
                (got.0 - want.0).abs() < 1e-6 && (got.1 - want.1).abs() < 1e-6 && (got.2 - want.2).abs() < 1e-6 && (got.3 - want.3).abs() < 1e-6,
                "{master} on {units}: {got:?} for {want:?}"
            );
            for lock in ["LockWidth", "LockHeight", "LockMoveX", "LockMoveY"] {
                assert_eq!(cell(&s, id, lock), 1.0, "{master}: {lock}");
            }
        }
    }
}

#[test]
fn no_public_label_shows_a_pattern_code_and_each_code_finds_its_master_in_search_and_import() {
    assert_eq!(CODES.len(), 23);
    let mut s = drawing("metric");
    let mut names = Vec::new();
    for stencil in ["line-patterns", "fill-patterns-scaled", "fill-patterns-unscaled"] {
        names.extend(super::listing(&mut s, stencil).into_iter().map(|(_, name)| name));
    }
    for (id, code) in CODES.iter().copied() {
        assert!(
            !names.iter().any(|n| n.split(|c: char| !c.is_alphanumeric() && c != '-' && c != '_').any(|word| word == code)),
            "{code} is shown: {names:?}"
        );
        let found = run(&mut s, "stencil.search", json!({"text": code}));
        assert!(found.to_string().contains(id), "a search for {code} finds {id}: {found}");
        let stencil = crate::stencil::builtin_stencil(id.split('.').next().unwrap()).unwrap();
        assert_eq!(crate::stencil::find_master_in(stencil, code).map(|m| m.id), Some(id), "{code} imports as {id}");
    }
}

#[test]
fn the_pattern_masters_are_patterns_with_their_flags_and_pattern_help_is_none() {
    let mut s = drawing("metric");
    let answer = run(&mut s, "stencil.list", json!({}));
    let _ = answer;
    let mut wrong = Vec::new();
    for row in rows("flags", 3) {
        let (stencil, word, flags) = (row.get("stencil"), row.get("word"), u32::try_from(row.i64("flags")).unwrap());
        for spec in crate::stencil::builtin_stencil(stencil).unwrap().masters() {
            let help = spec.id.ends_with("pattern-help");
            match (spec.pattern(), help) {
                (None, true) => {}
                (Some(p), false) if p.word() == word && p.flags() == flags => {}
                (got, _) => wrong.push(format!("{}: {got:?}", spec.id)),
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_fill_pattern_master_fills_a_shape_and_a_line_pattern_master_strokes_one_each_in_one_undo_step() {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "rectangle", AT);
    for row in rows("fill", 2) {
        let (key, master, cell_name) = (row.get("key"), row.get("master"), row.get("cell"));
        let steps = s.history().map_or(0, |h| h.undo_len());
        run(&mut s, "shape.format", json!({"ids": [id], "page": 1, key: master}));
        assert_eq!(s.history().map_or(0, |h| h.undo_len()), steps + 1, "{key}: one undo step");
        assert_eq!(cell(&s, id, cell_name), 254.0, "{key}: the custom pattern");
        let doc = s.document().unwrap();
        assert!(doc.masters.iter().any(|m| m.name_u.as_deref().or(m.name.as_deref()).is_some()), "the pattern master is brought in");
    }
}

#[test]
fn an_icon_set_shows_the_icon_its_row_names_and_change_icon_opens_the_row() {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "icon-sets.status-icons", AT);
    let colour = |s: &mut Session| run(s, "sheet.evaluate", json!({"id": id, "page": 1, "formula": "FillForegnd"}))["shown"].clone();
    // Which of the shape's paths show: the box's, and the icon's own.
    let shown_paths = |s: &mut Session| -> Vec<bool> {
        (1..=40)
            .map_while(|n| {
                let v = run(s, "sheet.evaluate", json!({"id": id, "page": 1, "formula": format!("Geometry{n}.NoShow")}));
                v["error"].is_null().then(|| v["value"] == json!(0.0) || v["value"] == json!(false))
            })
            .collect()
    };
    let (first, paths_1) = (colour(&mut s), shown_paths(&mut s));
    run(&mut s, "shapedata.set", json!({"id": id, "page": 1, "values": [{"row": "DisplayIcon", "value": "3"}]}));
    let (third, paths_3) = (colour(&mut s), shown_paths(&mut s));
    assert_ne!(first, third, "the icon's colour follows the row");
    assert!(paths_1.len() > 5 && paths_1.len() == paths_3.len(), "{paths_1:?}");
    assert_ne!(paths_1, paths_3, "another icon's paths show");
    let items = run(&mut s, "shape.actions", json!({"id": id, "page": 1}));
    let change = items["items"].as_array().unwrap().iter().find(|i| i["label"] == "Change Icon...").unwrap().clone();
    let answer = run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": change["row"]}));
    assert_eq!(answer["rows"], json!(["DisplayIcon"]), "{answer}");
}

#[test]
fn a_measure_tool_shows_the_length_between_its_ends_in_the_pages_unit() {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "drawing-tools.measure-tool", AT);
    assert_eq!(shown(&s, id), "30.00mm");
    let end_x = cell(&s, id, "BeginX") + 60.0 / 25.4;
    run(&mut s, "shape.set_end", json!({"id": id, "end": "end", "x": end_x}));
    assert_eq!(shown(&s, id), "60.00mm");
}

#[test]
fn a_multigon_takes_the_sides_its_menu_picks() {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "drawing-tools.multigon-edge", AT);
    let corner = |s: &mut Session, k: usize| {
        run(s, "sheet.evaluate", json!({"id": id, "page": 1, "formula": format!("Geometry1.X{k}")}))["value"].as_f64().unwrap()
    };
    let triangle_back = corner(&mut s, 4);
    let items = run(&mut s, "shape.actions", json!({"id": id, "page": 1}));
    let hexagon = items["items"].as_array().unwrap().iter().find(|i| i["label"] == "Hexagon").unwrap()["row"].clone();
    run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": hexagon}));
    let hexagon_fourth = corner(&mut s, 4);
    assert!(triangle_back.abs() < 1e-9, "a triangle's fourth corner is its first: {triangle_back}");
    assert!(hexagon_fourth.abs() > 1e-3, "a hexagon's fourth corner stands apart: {hexagon_fourth}");
}

#[test]
fn a_scale_change_refreshes_a_title_block_after_four_thousand_shapes() {
    // The refresh looks at the page for a shape of the family before it works its fields out: a block past the first four thousand shapes is found too.
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "title-blocks.scale", AT);
    let field = *members(&s, id).last().unwrap();
    let mut doc = s.document().unwrap().clone();
    let mut pages: Vec<std::sync::Arc<diacraft_doc::Page>> = doc.pages.iter().cloned().collect();
    {
        let page = std::sync::Arc::make_mut(&mut pages[0]);
        let mut shapes: Vec<_> = (0..4_096).map(|k| std::sync::Arc::new(diacraft_doc::Shape::new(10_000 + k))).collect();
        shapes.extend(page.shapes.iter().cloned());
        page.shapes = diacraft_doc::ShapeList::from_vec(shapes);
    }
    doc.pages = diacraft_doc::SharedVec::from_vec(pages);
    let mut s = Session::with_test_document(doc).unwrap();
    assert_eq!(member_text(&s, id, field), "1 mm. = 1 mm.");
    run(&mut s, "page.scale", json!({"paper": 1.0, "paper_unit": "mm", "drawing": 100.0, "drawing_unit": "mm"}));
    assert_eq!(member_text(&s, id, field), "1 mm. = 100 mm.");
}
