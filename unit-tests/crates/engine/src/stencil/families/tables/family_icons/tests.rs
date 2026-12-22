//! The Icons family inside: which definition each master draws, the own drawings, the fit and the sections the finisher writes. The specs'
//! own numbers are checked through the commands in `integration-tests/crates/engine/it/draw/shapes/icon_stencils.rs`.

use std::collections::BTreeMap;

use super::art::{Art, Glyph, Run};
use super::build::{Fit, GLYPH, OUTLINE_FORM, bounds, closes, sections};
use super::{STENCILS, art_of};
use crate::iconset::{IconDef, IconSeg};
use crate::stencil::icon_data::tabler;
use crate::stencil::{MAX_ROWS, MAX_SECTIONS, MasterSpec, Units, ensure_master_in, find_master};

/// Every master of the family with its art, in DiaCraft's order.
fn every() -> Vec<(&'static MasterSpec, &'static Art)> {
    STENCILS.iter().flat_map(|s| s.masters().iter()).map(|m| (m, art_of(m).unwrap_or_else(|| panic!("{}: no art", m.id)))).collect()
}

fn master(id: &str) -> &'static MasterSpec {
    find_master(id).unwrap_or_else(|| panic!("{id}"))
}

fn definitions_of(id: &str) -> Vec<&'static IconDef> {
    art_of(master(id)).unwrap().definitions()
}

#[test]
fn the_family_holds_160_masters_97_drawn_from_tabler_and_63_of_its_own() {
    let all = every();
    assert_eq!(all.len(), 160);
    let own = all.iter().filter(|(_, art)| matches!(art, Art::Own(_))).count();
    assert_eq!((all.len() - own, own), (97, 63));
    let files: std::collections::BTreeSet<&str> = all.iter().flat_map(|(_, art)| art.definitions()).map(|d| d.id).collect();
    assert_eq!(files.len(), 95, "the published definitions the family draws");
}

#[test]
fn two_masters_that_show_one_icon_refer_to_its_one_definition_with_their_own_ids_names_and_guids() {
    for (a, b, def) in [
        ("icons-bugs.bug", "icons-bugs.bug-under-magnifying-glass", &tabler::BUG),
        ("icons-holidays.skull", "icons-holidays.dia-de-muertos", &tabler::SKULL),
        ("icons-process.arrow-circle", "icons-process.cycle-with-people", &tabler::REFRESH),
        ("icons-process.lightbulb-and-gear", "icons-process.lightbulb-and-pencil", &tabler::BULB),
        ("icons-holidays.grain", "icons-landscape.crops", &tabler::WHEAT),
        ("icons-holidays.moon-viewing-ceremony", "icons-landscape.evening-moon", &tabler::MOON_STARS),
    ] {
        for id in [a, b] {
            assert!(definitions_of(id).iter().any(|d| std::ptr::eq(*d, def)), "{id} draws {}", def.id);
        }
        let (ma, mb) = (master(a), master(b));
        assert_ne!(ma.id, mb.id);
        assert_ne!(ma.name, mb.name);
        assert_ne!(ma.guid(), mb.guid());
    }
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
fn each_own_drawing_is_its_own_picture_and_none_is_a_tabler_icon() {
    let mut seen: BTreeMap<Vec<Vec<i64>>, &str> = BTreeMap::new();
    for (m, art) in every() {
        if let Art::Own(_) = art {
            let glyph = art.glyph();
            assert!(glyph.runs.iter().map(|r| r.segs.len()).sum::<usize>() >= 4, "{}: a picture of a few strokes", m.id);
            let b = bounds(&glyph.runs).unwrap();
            assert!(b.x0 > -0.05 && b.y0 > -0.05 && b.x1 < 1.05 && b.y1 < 1.05, "{}: on the grid {b:?}", m.id);
            if let Some(other) = seen.insert(shape_of(&glyph), m.id) {
                panic!("{} draws what {other} draws", m.id);
            }
        }
    }
    for def in tabler::TABLER {
        let glyph = Art::Tabler(def).glyph();
        assert!(!seen.contains_key(&shape_of(&glyph)), "{} is drawn by an own master", def.id);
    }
}

#[test]
fn a_mapped_master_draws_its_icons_runs_and_a_pair_draws_both() {
    for (m, art) in every() {
        let runs = art.glyph().runs.len();
        let want: usize = art.definitions().iter().map(|d| d.paths.len()).sum();
        if !matches!(art, Art::Own(_)) {
            assert_eq!(runs, want, "{}", m.id);
        }
    }
    assert_eq!(definitions_of("icons-bugs.bug-under-magnifying-glass").iter().map(|d| d.id).collect::<Vec<_>>(), ["tabler.bug", "tabler.search"]);
    assert_eq!(definitions_of("icons-process.cycle-with-people").iter().map(|d| d.id).collect::<Vec<_>>(), ["tabler.refresh", "tabler.users"]);
}

#[test]
fn the_fit_fills_the_box_on_one_side_and_centres_the_picture_on_the_other() {
    for (m, art) in every() {
        let glyph = art.glyph();
        let size = m.size_in(Units::Metric);
        let fit = Fit::of(&glyph, size).unwrap();
        let b = bounds(&glyph.runs).unwrap().inflate(glyph.stroke / 2.0, glyph.stroke / 2.0);
        let (lo, hi) = (fit.place((b.x0, b.y0)), fit.place((b.x1, b.y1)));
        let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
        let fills_x = near(lo.0, 0.0) && near(hi.0, 1.0);
        let fills_y = near(lo.1, 0.0) && near(hi.1, 1.0);
        assert!(fills_x || fills_y, "{}: {lo:?} {hi:?}", m.id);
        assert!(near(lo.0, 1.0 - hi.0) && near(lo.1, 1.0 - hi.1), "{}: centred, {lo:?} {hi:?}", m.id);
    }
}

#[test]
fn the_sections_keep_to_the_caps_put_strokes_together_and_fill_only_closed_shapes() {
    let mut most = (0, "");
    for (m, art) in every() {
        let glyph = art.glyph();
        let fit = Fit::of(&glyph, m.size_in(Units::Us)).unwrap();
        let made = sections(&glyph, &fit);
        let rows: usize = made.iter().map(|s| s.rows.len()).sum();
        assert!(made.len() <= MAX_SECTIONS && rows <= MAX_ROWS, "{}", m.id);
        if made.len() > most.0 {
            most = (made.len(), m.id);
        }
        // The window's tile draws the first eight shown sections (`ui-egui`'s scene): every master's picture is in them.
        assert!(made.len() <= 8, "{}: {} sections", m.id, made.len());
        let drawn: usize = made.iter().map(|s| s.rows.iter().filter(|r| r.row_type.as_deref() == Some("RelMoveTo")).count()).sum();
        assert_eq!(drawn, glyph.runs.len(), "{}: every run is drawn", m.id);
        for section in &made {
            let filled = section.cells.get(&diacraft_doc::CellName::new("NoFill")).is_some_and(|c| c.formula.text().is_some());
            let moves = section.rows.iter().filter(|r| r.row_type.as_deref() == Some("RelMoveTo")).count();
            if filled {
                assert_eq!(moves, 1, "{}: a filled section is one run", m.id);
                assert_eq!(section.rows.last().unwrap().row_type.as_deref(), Some("RelLineTo"), "{}: a filled run ends with a line", m.id);
            }
        }
    }
    assert!(most.0 >= 2, "{most:?}");
}

#[test]
fn a_closed_run_is_one_that_ends_where_it_starts() {
    let open = Run { start: (0.0, 0.0), segs: vec![IconSeg::Line(1.0, 0.0)] };
    let shut = Run { start: (0.0, 0.0), segs: vec![IconSeg::Line(1.0, 0.0), IconSeg::Line(0.0, 1.0), IconSeg::Line(0.0, 0.0)] };
    assert!(!closes(&open) && closes(&shut));
}

/// The `Geometry` sections of a sheet.
fn geometry_of(sheet: &diacraft_doc::Sheet) -> Vec<&diacraft_doc::Section> {
    sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").map(std::convert::AsRef::as_ref).collect()
}

/// Whether a section draws: a line or a fill.
fn paints(section: &diacraft_doc::Section) -> bool {
    let flag =
        |name: &str| section.cells.get(&diacraft_doc::CellName::new(name)).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number);
    !(flag("NoLine") == Some(1.0) && flag("NoFill") == Some(1.0))
}

#[test]
fn every_masters_group_holds_the_caption_and_no_member_a_text_block() {
    for (m, _) in every() {
        let mut doc = diacraft_doc::Document::new_blank();
        let id = ensure_master_in(&mut doc, m, Units::Metric).unwrap();
        let shape = doc.master(id).unwrap().shapes.get(0).unwrap();
        assert_eq!(shape.kind, diacraft_doc::ShapeType::Group, "{}", m.id);
        for cell in ["TxtPinX", "TxtPinY", "TxtWidth", "TxtHeight", "TxtLocPinX", "TxtLocPinY", "VerticalAlign"] {
            assert!(shape.sheet.cell(cell).is_some(), "{}: the group holds {cell}", m.id);
        }
        assert!(shape.sheet.cell("IsTextEditTarget").is_none(), "{}: the group takes typing by default", m.id);
        for member in &shape.children {
            for cell in ["TxtWidth", "TxtHeight", "TxtPinX", "TxtPinY", "TxtLocPinY", "VerticalAlign"] {
                assert!(member.sheet.cell(cell).is_none(), "{} {:?}: no text block of its own, and not {cell}", m.id, member.name);
            }
        }
    }
}

#[test]
fn every_master_is_a_group_of_the_outline_form_and_the_glyph_that_together_draw_its_picture_in_both_units() {
    for (m, art) in every() {
        let glyph = art.glyph();
        for units in [Units::Us, Units::Metric] {
            let mut doc = diacraft_doc::Document::new_blank();
            let id = ensure_master_in(&mut doc, m, units).unwrap();
            let master = doc.master(id).unwrap();
            let shape = master.shapes.get(0).unwrap();
            assert_eq!(shape.kind, diacraft_doc::ShapeType::Group, "{}: a group (M4)", m.id);
            assert!(geometry_of(&shape.sheet).is_empty(), "{}: the group draws through its members", m.id);
            assert!(shape.sheet.sections.iter().any(|s| s.name.as_str() == "Actions"), "{}: the drawing-mode items", m.id);
            assert!(shape.sheet.sections.iter().any(|s| s.name.as_str() == "Connection"), "{}: the points are the group's", m.id);
            let members: Vec<_> = shape.children.iter().collect();
            let names: Vec<&str> = members.iter().map(|c| c.name.as_deref().unwrap_or("")).collect();
            assert_eq!(names, [OUTLINE_FORM, GLYPH], "{}", m.id);
            // The outline form holds the closed shapes, each filled by the group's drawing mode; the glyph holds the strokes, never filled.
            let outline = geometry_of(&members[0].sheet);
            let strokes = geometry_of(&members[1].sheet);
            for section in outline.iter().filter(|s| paints(s)) {
                let fill = section.cells.get(&diacraft_doc::CellName::new("NoFill")).and_then(|c| c.formula.text().map(str::to_owned));
                assert_eq!(fill.as_deref(), Some("IF(Sheet.5!User.Monoline,1,0)"), "{}", m.id);
            }
            for section in strokes.iter().filter(|s| paints(s)) {
                let fill =
                    section.cells.get(&diacraft_doc::CellName::new("NoFill")).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number);
                assert_eq!(fill, Some(1.0), "{}", m.id);
            }
            // Together they draw every run of the picture, each run once.
            let moves: usize = outline
                .iter()
                .chain(strokes.iter())
                .filter(|s| paints(s))
                .map(|s| s.rows.iter().filter(|r| r.row_type.as_deref() == Some("RelMoveTo")).count())
                .sum();
            assert_eq!(moves, glyph.runs.len(), "{}: every run drawn once", m.id);
            assert!(outline.len() <= 8 && strokes.len() == 1, "{}: the window's tile draws them all", m.id);
        }
    }
}

/// The fan's inner arc is a run of its own: it must not join the last rib with a diagonal from the rib's outer end.
#[test]
fn the_fans_inner_arc_starts_a_run_of_its_own() {
    let glyph = super::art::Art::Own(super::own::holidays::fan).glyph();
    let at = |deg: f64| {
        let r = deg.to_radians();
        let (x, y) = (12.0 + 6.5 * r.cos(), 19.0 + 6.5 * r.sin());
        (x / 24.0, 1.0 - y / 24.0)
    };
    let (sx, sy) = at(205.0);
    let starts = glyph.runs.iter().map(|run| run.start).collect::<Vec<_>>();
    assert!(starts.iter().any(|&(x, y)| (x - sx).abs() < 1e-9 && (y - sy).abs() < 1e-9), "the inner arc starts a run: {starts:?}");
    assert_eq!(glyph.runs.len(), 9, "the outline, six ribs, the inner arc and the tassel: {starts:?}");
}
