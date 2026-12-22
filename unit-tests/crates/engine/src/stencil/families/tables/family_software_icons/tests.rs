//! The software icon and cursor family inside: which definition each master draws, the own drawings, the shared icons and the
//! finisher's cells. The specs' own numbers are checked through the commands in `integration-tests/crates/engine/it/stencil/families/software_icons.rs`.

use std::collections::{BTreeMap, BTreeSet};

use super::art::Pic;
use super::{HELD, Kind, STENCILS, held_of};
use crate::iconset::IconSeg;
use crate::stencil::family_icons::art::{Art, Glyph};
use crate::stencil::family_icons::build::{Fit, bounds};
use crate::stencil::icon_data::tabler;
use crate::stencil::{MasterSpec, Units, ensure_master_in, find_master};

/// Every master of the family with its art, in DiaCraft's order.
fn every() -> Vec<(&'static MasterSpec, &'static Pic)> {
    STENCILS.iter().zip(HELD.iter()).flat_map(|(s, held)| s.masters().iter().zip(held.art.iter())).collect()
}

fn master(id: &str) -> &'static MasterSpec {
    find_master(id).unwrap_or_else(|| panic!("{id}"))
}

fn pic_of(id: &str) -> &'static Pic {
    let (held, place) = held_of(master(id)).unwrap();
    &held.art[place]
}

#[test]
fn the_family_holds_203_masters_188_drawn_from_tabler_and_15_of_its_own_from_119_published_files() {
    let all = every();
    assert_eq!(all.len(), 203);
    let own = all.iter().filter(|(_, pic)| matches!(pic, Pic::Own(_))).count();
    assert_eq!((all.len() - own, own), (188, 15));
    let files: BTreeSet<&str> = all.iter().flat_map(|(_, pic)| pic.definitions()).map(|d| d.id).collect();
    assert_eq!(files.len(), 119, "the published definitions the family draws");
    for (stencil, held) in STENCILS.iter().zip(HELD.iter()) {
        assert_eq!(stencil.masters().len(), held.art.len(), "{}", stencil.id);
        assert!(held.below.is_empty() || held.below.len() == held.art.len(), "{}", stencil.id);
        assert_eq!(held.kind == Kind::Wireframe, !held.below.is_empty(), "{}", stencil.id);
    }
}

#[test]
fn each_master_is_found_with_its_own_art_by_its_identity() {
    for (m, pic) in every() {
        let (held, place) = held_of(m).unwrap_or_else(|| panic!("{}", m.id));
        assert!(std::ptr::eq(&held.art[place], pic), "{}", m.id);
    }
    let series: BTreeSet<u16> = STENCILS.iter().flat_map(|s| s.masters().iter().map(|m| m.identity.0)).collect();
    assert_eq!(series.into_iter().collect::<Vec<_>>(), [820, 821, 822, 823, 824, 825]);
}

#[test]
fn two_stencils_that_show_one_icon_refer_to_its_one_definition_with_their_own_ids_names_and_guids() {
    for (a, b, def) in [
        ("ui-common-icons.add", "wireframe-common-icons.add", &tabler::PLUS),
        ("ui-cursors.select", "wireframe-cursors-gestures.select", &tabler::POINTER),
        ("ui-web-media-icons.home", "wireframe-common-icons.home", &tabler::HOME),
        ("ui-web-media-icons.stop", "wireframe-web-media-icons.stop", &tabler::PLAYER_STOP),
        ("ui-cursors.text", "wireframe-cursors-gestures.text-cursor", &tabler::CURSOR_TEXT),
    ] {
        for id in [a, b] {
            assert!(pic_of(id).definitions().iter().any(|d| std::ptr::eq(*d, def)), "{id} draws {}", def.id);
        }
        let (ma, mb) = (master(a), master(b));
        assert_ne!(ma.id, mb.id);
        assert_ne!(ma.guid(), mb.guid());
    }
    // Two masters of one name in two stencils keep their own identities.
    assert_eq!(master("ui-cursors.select").name, master("wireframe-cursors-gestures.select").name);
    // The Background cursor sets the pointer and the hourglass together, which Select and Busy show alone.
    let both: Vec<&str> = pic_of("ui-cursors.background").definitions().iter().map(|d| d.id).collect();
    assert_eq!(both, ["tabler.pointer", "tabler.hourglass"]);
}

/// The runs of a glyph, rounded, to compare two pictures.
#[expect(clippy::cast_possible_truncation, reason = "glyph coordinates lie in the unit box, so their millionths fit i64")]
fn shape_of(glyph: &Glyph) -> Vec<Vec<i64>> {
    let r = |v: f64| (v * 1e6).round() as i64;
    glyph
        .runs
        .iter()
        .map(|run| {
            let mut out = vec![r(run.start.0), r(run.start.1)];
            for seg in &run.segs {
                match *seg {
                    IconSeg::Line(x, y) => out.extend([r(x), r(y)]),
                    IconSeg::Quad(a, b, x, y) => out.extend([r(a), r(b), r(x), r(y)]),
                    IconSeg::Cubic(a, b, c, d, x, y) => out.extend([r(a), r(b), r(c), r(d), r(x), r(y)]),
                }
            }
            out
        })
        .collect()
}

#[test]
fn each_own_drawing_is_its_own_picture_on_the_grid_and_none_is_a_tabler_icon() {
    let mut seen: BTreeMap<Vec<Vec<i64>>, &str> = BTreeMap::new();
    for (m, pic) in every() {
        let glyph = pic.glyph();
        let b = bounds(&glyph.runs).unwrap();
        assert!(b.x0 > -0.05 && b.y0 > -0.05 && b.x1 < 1.05 && b.y1 < 1.05, "{}: on the grid {b:?}", m.id);
        if let Pic::Own(_) = pic {
            assert!(glyph.runs.iter().map(|r| r.segs.len()).sum::<usize>() >= 4, "{}: a picture of a few strokes", m.id);
            if let Some(other) = seen.insert(shape_of(&glyph), m.id) {
                assert_eq!(m.name, master(other).name, "{} draws what {other} draws", m.id);
            }
        }
    }
    for def in tabler::TABLER {
        assert!(!seen.contains_key(&shape_of(&Art::Tabler(def).glyph())), "{} is drawn by an own master", def.id);
    }
}

#[test]
fn a_mapped_master_draws_its_icons_runs_and_a_marked_one_adds_its_own() {
    for (m, pic) in every() {
        let runs = pic.glyph().runs.len();
        let published: usize = pic.definitions().iter().map(|d| d.paths.len()).sum();
        match pic {
            Pic::Tabler(_) | Pic::Pair(_) => assert_eq!(runs, published, "{}", m.id),
            Pic::Over(..) => assert!(runs > published, "{}: the mark is drawn too", m.id),
            Pic::Own(_) => assert!(published == 0 && runs > 0, "{}", m.id),
        }
    }
}

#[test]
fn the_fit_fills_the_box_on_one_side_and_centres_the_picture_on_the_other() {
    for (m, pic) in every() {
        let glyph = pic.glyph();
        let fit = Fit::of(&glyph, m.size_in(Units::Metric)).unwrap();
        let b = bounds(&glyph.runs).unwrap().inflate(glyph.stroke / 2.0, glyph.stroke / 2.0);
        let (lo, hi) = (fit.place((b.x0, b.y0)), fit.place((b.x1, b.y1)));
        let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
        let fills_x = near(lo.0, 0.0) && near(hi.0, 1.0);
        let fills_y = near(lo.1, 0.0) && near(hi.1, 1.0);
        assert!(fills_x || fills_y, "{}: {lo:?} {hi:?}", m.id);
        assert!(near(lo.0 + hi.0, 1.0) && near(lo.1 + hi.1, 1.0), "{}: centred", m.id);
    }
}

/// A cell's number, as the build cached it.
fn number(cells: &std::collections::BTreeMap<diacraft_doc::CellName, diacraft_doc::Cell>, name: &str) -> Option<f64> {
    cells.get(&diacraft_doc::CellName::new(name)).and_then(|c| c.value.as_ref()?.number())
}

/// A cell's formula text.
fn formula_of(cells: &std::collections::BTreeMap<diacraft_doc::CellName, diacraft_doc::Cell>, name: &str) -> String {
    cells.get(&diacraft_doc::CellName::new(name)).and_then(|c| c.formula.text().map(str::to_owned)).unwrap_or_default()
}

/// The master `id` built in a blank drawing, metric.
fn built(id: &str) -> (diacraft_doc::Document, u32) {
    let mut doc = diacraft_doc::Document::new_blank();
    let made = ensure_master_in(&mut doc, master(id), Units::Metric).unwrap();
    (doc, made)
}

/// A part holds no text block of its own: the group holds the words.
fn no_text_block(member: &diacraft_doc::Shape, id: &str) {
    for cell in ["TxtWidth", "TxtHeight", "TxtPinX", "TxtPinY", "TxtLocPinY", "VerticalAlign"] {
        assert!(member.sheet.cell(cell).is_none(), "{id} {:?}: no text block of its own, and not {cell}", member.name);
    }
}

/// The group takes typing itself, and a Wireframe master's caption reads the group's own Reposition Text handle and angle.
fn group_holds_its_words(group: &diacraft_doc::Shape, id: &str, cursor: bool) {
    assert!(group.sheet.cell("IsTextEditTarget").is_none(), "{id}: the group takes typing by default");
    if !cursor {
        assert_eq!(formula_of(&group.sheet.cells, "TxtPinX"), "Controls.Row_1", "{id}: the handle's x");
        assert_eq!(formula_of(&group.sheet.cells, "TxtPinY"), "Controls.Row_1.Y", "{id}: the handle's y");
        assert_eq!(formula_of(&group.sheet.cells, "TxtAngle"), "-Angle", "{id}: the group's angle");
        assert_eq!(number(&group.sheet.cells, "VerticalAlign"), Some(0.0), "{id}: its words at the top");
    }
}

#[test]
fn an_icon_of_the_software_folder_is_one_shape_of_unfilled_geometry_with_its_locks_and_line() {
    for id in ["ui-common-icons.lock", "ui-common-icons.hard-drive", "ui-web-media-icons.rss", "ui-web-media-icons.stop"] {
        let (doc, made) = built(id);
        let shape = doc.master(made).unwrap().shapes.get(0).unwrap().clone();
        assert_eq!(shape.kind, diacraft_doc::ShapeType::Shape, "{id}");
        assert!(shape.children.is_empty(), "{id}");
        let geometry: Vec<_> = shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").collect();
        assert!(!geometry.is_empty(), "{id}");
        for section in &geometry {
            assert_eq!(number(&section.cells, "NoFill"), Some(1.0), "{id}");
        }
        assert_eq!(number(&shape.sheet.cells, "LockAspect"), Some(1.0), "{id}");
        assert!(formula_of(&shape.sheet.cells, "LineColor").starts_with("THEMEVAL("), "{id}");
    }
}

#[test]
fn every_cursor_and_wireframe_master_is_a_group_of_its_own_parts_over_its_whole_box_and_holds_its_menu() {
    let grouped: Vec<&MasterSpec> = STENCILS.iter().zip(HELD.iter()).filter(|(_, held)| held.grouped).flat_map(|(s, _)| s.masters().iter()).collect();
    assert_eq!(grouped.len(), 145, "the 14 cursors and the Wireframe folder's 79, 26 and 26");
    for m in grouped {
        let cursor = m.id.starts_with("ui-cursors.") || m.id.starts_with("wireframe-cursors-gestures.");
        let (doc, made) = built(m.id);
        let group = doc.master(made).unwrap().shapes.get(0).unwrap().clone();
        assert_eq!(group.kind, diacraft_doc::ShapeType::Group, "{}", m.id);
        assert!(!group.sheet.sections.iter().any(|s| s.name.as_str() == "Geometry"), "{}: the group draws nothing of its own", m.id);
        assert_eq!(number(&group.sheet.cells, "LockAspect"), Some(1.0), "{}", m.id);
        let names: Vec<&str> = group.children.iter().filter_map(|c| c.name.as_deref()).collect();
        let least = if cursor { 2 } else { 1 };
        assert!((least..=4).contains(&names.len()), "{}: {names:?}", m.id);
        assert!(names.contains(&"Outline"), "{}: {names:?}", m.id);
        let order = ["Body", "Outline", "Detail"];
        let mut last = None;
        for name in &names {
            let at = order.iter().position(|o| o == name).unwrap_or_else(|| panic!("{}: {name}", m.id));
            assert!(last.is_none_or(|l| l < at), "{}: {names:?} in order from the back", m.id);
            last = Some(at);
        }
        for member in group.children.iter() {
            let cells = &member.sheet.cells;
            for (cell, want) in [
                ("PinX", "GUARD(Sheet.5!Width*0.5)"),
                ("PinY", "GUARD(Sheet.5!Height*0.5)"),
                ("Width", "GUARD(Sheet.5!Width)"),
                ("Height", "GUARD(Sheet.5!Height)"),
            ] {
                assert_eq!(formula_of(cells, cell), want, "{} {:?}", m.id, member.name);
            }
            assert!(formula_of(cells, "LineColor").starts_with("THEMEVAL(\"LineColor\""), "{}", m.id);
            let body = member.name.as_deref() == Some("Body");
            let geometry: Vec<_> = member.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").collect();
            assert!(!geometry.is_empty(), "{} {:?}", m.id, member.name);
            for section in &geometry {
                assert_eq!(number(&section.cells, "NoFill"), Some(if body { 0.0 } else { 1.0 }), "{} {:?}", m.id, member.name);
                assert_eq!(number(&section.cells, "NoLine"), Some(if body { 1.0 } else { 0.0 }), "{} {:?}", m.id, member.name);
            }
            if body {
                assert!(formula_of(cells, "FillForegnd").starts_with("THEMEVAL(\"Light\""), "{}", m.id);
            }
            // No part holds the caption: the group holds the words.
            no_text_block(member, m.id);
        }
        group_holds_its_words(&group, m.id, cursor);
    }
    // The menu stays on the group: the kinds of pointer stand in the Cursor Type submenu.
    let (doc, made) = built("ui-cursors.busy");
    let group = doc.master(made).unwrap().shapes.get(0).unwrap().clone();
    let actions = group.sheet.sections.iter().find(|s| s.name.as_str() == "Actions").unwrap();
    let flyout = actions.rows.iter().filter(|r| number(&r.cells, "FlyoutChild") == Some(1.0)).count();
    assert_eq!(flyout, 15, "the fifteen kinds of pointer stand in the Cursor Type submenu");
    assert_eq!(number(&group.sheet.cells, "LockTextEdit"), Some(1.0));
}

#[test]
fn a_groups_parts_together_draw_its_whole_picture_and_the_body_is_its_closed_shapes() {
    for (m, pic) in every().into_iter().filter(|(m, _)| held_of(m).is_some_and(|(h, _)| h.grouped)) {
        let glyph = pic.glyph();
        let parts = super::group::parts(&glyph);
        let drawn: usize = parts.iter().filter(|p| !p.body).map(|p| p.runs.len()).sum();
        assert_eq!(drawn, glyph.runs.len(), "{}: every stroke is drawn once by the outline or the detail", m.id);
        if let Some(body) = parts.iter().find(|p| p.body) {
            let outline = parts.iter().find(|p| p.name == "Outline").unwrap();
            assert_eq!(body.runs, outline.runs, "{}: the body fills what the outline strokes", m.id);
        }
    }
    let names = |id: &str| super::group::parts(&pic_of(id).glyph()).into_iter().map(|p| p.name).collect::<Vec<_>>();
    assert_eq!(names("ui-cursors.select"), ["Body", "Outline"], "the pointer: its body and its outline");
    assert_eq!(names("ui-cursors.help"), ["Outline", "Detail"], "an open pointer, and the question mark is a detail");
    assert_eq!(names("ui-cursors.background"), ["Body", "Outline", "Detail"], "the pointer and the bulbs filled, the hourglass's rims a detail");
    assert_eq!(names("ui-cursors.vertical-resize"), ["Outline", "Detail"], "no closed shape: the shaft and the heads");
    assert_eq!(names("wireframe-common-icons.remove"), ["Outline"], "a single stroke is one part");
    assert_eq!(names("wireframe-web-media-icons.stop"), ["Body", "Outline"], "a square: its body and its outline");
}
