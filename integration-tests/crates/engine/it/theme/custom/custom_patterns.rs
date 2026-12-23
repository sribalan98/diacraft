//! Custom fill and line patterns through the commands:
//! a family's declaration of a pattern master and the `PatternFlags` it builds, `shape.format`'s `fill_pattern_master` and `line_pattern_master`
//! (one undo step, the master brought once, a refusal that changes nothing), copy and paste into another drawing, and the saves that keep the formula and the master.
//!
//! The pattern masters are the tests' own (`stencil::synthetic::patterns`): no shipped stencil is used.

use diacraft_doc::{Document, FormulaSlot};
use diacraft_engine::Session;
use diacraft_engine::stencil::synthetic::patterns::{self, BADGE, BRICKS, DASHES, NAMES, PLAIN, SCALED, STENCIL, STRETCH, ZIGZAG};
use serde_json::{Value, json};

use crate::draw::copy::clip_shapes::{fragment_of, paste_from};
use crate::support::odg_build::Dir;
use crate::{bad_params_msg, blank_session, run, snapshot};

/// A blank US drawing with the fixtures' stencil open.
fn session() -> Session {
    let mut s = blank_session();
    run(&mut s, "stencil.open", json!({ "id": STENCIL }));
    s
}

/// Drops the master `id` of the fixtures' stencil at (`x`, `y`) on page 1 → the new shape's id.
fn drop_at(s: &mut Session, id: &str, x: f64, y: f64) -> u32 {
    let answer = run(s, "shape.drop", json!({ "master": id, "stencil": STENCIL, "page": 1, "x": x, "y": y }));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn name_of(id: &str) -> &'static str {
    NAMES.iter().find(|(m, _)| *m == id).map(|(_, n)| *n).unwrap()
}

/// The masters of `doc` named `name`: their `PatternFlags`.
fn flags_of(doc: &Document, name: &str) -> Vec<Option<u32>> {
    doc.masters.iter().filter(|m| m.name_u.as_deref() == Some(name)).map(|m| m.pattern_flags).collect()
}

/// The formula and the value of the cell `cell` of the top shape `id` of page 1.
fn cell_of(doc: &Document, id: u32, cell: &str) -> (Option<String>, Option<String>) {
    let page = doc.pages.iter().next().unwrap();
    let shape = page.shapes.iter().find(|s| s.id == id).unwrap();
    let found = shape.sheet.cell(cell);
    let formula = found.and_then(|c| match &c.formula {
        FormulaSlot::Local(f) => Some(f.source.to_string()),
        _ => None,
    });
    (formula, found.and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()))
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the seven fixture patterns are exact in f64")]
fn a_declared_pattern_master_is_listed_as_one_and_built_with_the_flags_of_its_bits() {
    let _installed = patterns::install();
    let mut s = session();
    let listing = run(&mut s, "stencil.list", json!({}));
    let stencil = listing["stencils"].as_array().unwrap().iter().find(|st| st["id"] == STENCIL).expect("the fixtures' stencil is open");
    let word = |id: &str| stencil["masters"].as_array().unwrap().iter().find(|m| m["id"] == id).map(|m| m["pattern"].clone()).unwrap();
    for (id, expected) in [
        (BRICKS, json!("fill")),
        (BADGE, json!("fill")),
        (SCALED, json!("fill")),
        (ZIGZAG, json!("line")),
        (DASHES, json!("line")),
        (PLAIN, Value::Null),
    ] {
        assert_eq!(word(id), expected, "{id}");
    }
    // By the bits: 4 repeated, &H1000 centred, &H2000 stretched, &H4000 scaled; 1 a line, 16 tiled, 64 scaled (the 65: deformed and scaled).
    for (k, (id, flags)) in
        [(BRICKS, 4), (BADGE, 4100), (STRETCH, 8196), (SCALED, 16388), (ZIGZAG, 65), (DASHES, 17), (PLAIN, 0)].into_iter().enumerate()
    {
        drop_at(&mut s, id, 1.0 + k as f64, 1.0);
        assert_eq!(flags_of(s.document().unwrap(), name_of(id)), vec![Some(flags)], "{id}");
    }
}

#[test]
fn a_fill_pattern_master_is_brought_once_and_named_by_use_in_one_undo_step() {
    let _installed = patterns::install();
    let mut s = session();
    let shape = drop_at(&mut s, PLAIN, 3.0, 3.0);
    let undo = s.history().unwrap().undo_len();
    run(&mut s, "shape.format", json!({ "ids": [shape], "fill_pattern_master": BRICKS }));
    assert_eq!(s.history().unwrap().undo_len(), undo + 1, "one undo step");
    let doc = s.document().unwrap();
    assert_eq!(flags_of(doc, "Pattern Bricks"), vec![Some(4)], "the master is in the drawing, a fill pattern repeated");
    // The cell names the master by `USE` and holds 254.
    assert_eq!(cell_of(doc, shape, "FillPattern"), (Some("USE(\"Pattern Bricks\")".to_owned()), Some("254".to_owned())));
    // Applied again, and to a second shape: the master is the one already there.
    let other = drop_at(&mut s, PLAIN, 5.0, 3.0);
    run(&mut s, "shape.format", json!({ "ids": [shape, other], "fill_pattern_master": BRICKS }));
    let doc = s.document().unwrap();
    assert_eq!(flags_of(doc, "Pattern Bricks").len(), 1, "brought once");
    assert_eq!(cell_of(doc, other, "FillPattern").0.as_deref(), Some("USE(\"Pattern Bricks\")"));
    // Undo takes the second step back whole, and the first.
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    let doc = s.document().unwrap();
    assert!(flags_of(doc, "Pattern Bricks").is_empty(), "the master went with the step that brought it");
    assert_eq!(cell_of(doc, shape, "FillPattern").0, None);
}

#[test]
fn a_fill_pattern_master_turns_a_gradient_off_and_a_colour_after_it_keeps_it() {
    let _installed = patterns::install();
    let mut s = session();
    let shape = drop_at(&mut s, PLAIN, 3.0, 3.0);
    run(&mut s, "shape.gradient", json!({ "ids": [shape], "on": true }));
    run(&mut s, "shape.format", json!({ "ids": [shape], "fill_pattern_master": BADGE }));
    let doc = s.document().unwrap();
    assert_eq!(cell_of(doc, shape, "FillGradientEnabled").1.as_deref(), Some("0"), "The gradient would paint in its place");
    // The colour is the pattern master's foreground, so the master stays.
    run(&mut s, "shape.format", json!({ "ids": [shape], "fill": "#3C78D8" }));
    assert_eq!(
        cell_of(s.document().unwrap(), shape, "FillPattern"),
        (Some("USE(\"Pattern Badge\")".to_owned()), Some("254".to_owned())),
        "the colour edit keeps the master"
    );
}

#[test]
fn a_line_pattern_master_is_named_by_use_in_the_line_pattern() {
    let _installed = patterns::install();
    let mut s = session();
    let shape = drop_at(&mut s, PLAIN, 3.0, 3.0);
    run(&mut s, "shape.format", json!({ "ids": [shape], "line_pattern_master": ZIGZAG }));
    let doc = s.document().unwrap();
    assert_eq!(flags_of(doc, "Pattern Zigzag"), vec![Some(65)]);
    assert_eq!(cell_of(doc, shape, "LinePattern"), (Some("USE(\"Pattern Zigzag\")".to_owned()), Some("254".to_owned())));
    // A pattern number after it ends it.
    run(&mut s, "shape.format", json!({ "ids": [shape], "pattern": 2 }));
    assert_eq!(cell_of(s.document().unwrap(), shape, "LinePattern"), (None, Some("2".to_owned())));
}

#[test]
fn a_master_that_is_not_that_kind_of_pattern_or_not_there_is_refused_and_nothing_changes() {
    let _installed = patterns::install();
    let mut s = session();
    let shape = drop_at(&mut s, PLAIN, 3.0, 3.0);
    for params in [
        json!({ "ids": [shape], "fill_pattern_master": ZIGZAG }),
        json!({ "ids": [shape], "fill_pattern_master": PLAIN }),
        json!({ "ids": [shape], "fill_pattern_master": "syn-pat.nothing" }),
        json!({ "ids": [shape], "line_pattern_master": BRICKS }),
        json!({ "ids": [shape], "line_pattern_master": 7 }),
        json!({ "ids": [shape], "fill_pattern_master": BRICKS, "fill_pattern": 2 }),
        json!({ "ids": [shape], "line_pattern_master": DASHES, "pattern": 2 }),
        json!({ "ids": [shape], "line_pattern_master": DASHES, "dash_style": "dash" }),
    ] {
        let before = snapshot(&s);
        let err = s.execute("shape.format", &params).expect_err(&format!("{params} is refused"));
        let msg = bad_params_msg(&err);
        assert!(!msg.is_empty(), "{params}");
        let after = snapshot(&s);
        assert_eq!((after.document, after.undo_steps), (before.document, before.undo_steps), "{params}: nothing changes");
    }
}

#[test]
fn copy_and_paste_into_another_drawing_carries_the_pattern_masters() {
    let _installed = patterns::install();
    let mut source = session();
    let shape = drop_at(&mut source, PLAIN, 3.0, 3.0);
    run(&mut source, "shape.format", json!({ "ids": [shape], "fill_pattern_master": BRICKS, "line_pattern_master": DASHES }));
    run(&mut source, "edit.copy", json!({ "ids": [shape] }));
    let bytes = fragment_of(&source);
    let mut dest = blank_session();
    let answer = paste_from(&mut dest, &bytes);
    let pasted = u32::try_from(answer["ids"][0].as_u64().unwrap()).unwrap();
    let doc = dest.document().unwrap();
    assert_eq!(flags_of(doc, "Pattern Bricks"), vec![Some(4)]);
    assert_eq!(flags_of(doc, "Pattern Dashes"), vec![Some(17)]);
    assert_eq!(cell_of(doc, pasted, "FillPattern"), (Some("USE(\"Pattern Bricks\")".to_owned()), Some("254".to_owned())));
    assert_eq!(cell_of(doc, pasted, "LinePattern"), (Some("USE(\"Pattern Dashes\")".to_owned()), Some("254".to_owned())));
}

/// Saves `s` as `name` in `dir` and opens the file in a new session.
fn saved_and_reopened(s: &mut Session, dir: &Dir, name: &str) -> Session {
    let path = dir.path(name);
    run(s, "file.save_as", json!({ "path": path }));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    back
}

#[test]
fn every_save_keeps_the_use_formulas_and_the_pattern_masters() {
    let _installed = patterns::install();
    let mut s = session();
    let shape = drop_at(&mut s, PLAIN, 3.0, 3.0);
    run(&mut s, "shape.format", json!({ "ids": [shape], "fill_pattern_master": SCALED, "line_pattern_master": ZIGZAG }));
    let dir = Dir::new();
    for name in ["patterns.vsdx", "patterns.diacraft", "patterns.odg"] {
        let back = saved_and_reopened(&mut s, &dir, name);
        if name.ends_with(".odg") {
            // Another program sees the tile, which the engine drew, as a bitmap fill repeated, and the line as a solid one.
            let content = crate::support::odg_build::part_of(&std::fs::read(dir.path(name)).unwrap(), "content.xml");
            assert!(content.contains("draw:fill=\"bitmap\"") && content.contains("style:repeat=\"repeat\""), "{content}");
        }
        let doc = back.document().unwrap();
        assert_eq!(flags_of(doc, "Pattern Scaled"), vec![Some(16388)], "{name}");
        assert_eq!(flags_of(doc, "Pattern Zigzag"), vec![Some(65)], "{name}");
        let id = doc.pages.iter().next().unwrap().shapes.iter().map(|sh| sh.id).max().unwrap();
        assert_eq!(cell_of(doc, id, "FillPattern"), (Some("USE(\"Pattern Scaled\")".to_owned()), Some("254".to_owned())), "{name}");
        assert_eq!(cell_of(doc, id, "LinePattern"), (Some("USE(\"Pattern Zigzag\")".to_owned()), Some("254".to_owned())), "{name}");
    }
}

#[test]
fn a_colour_edit_keeps_a_fill_pattern_master() {
    let _installed = patterns::install();
    let mut s = session();
    let shape = drop_at(&mut s, PLAIN, 3.0, 3.0);
    run(&mut s, "shape.format", json!({ "ids": [shape], "fill_pattern_master": BRICKS }));
    run(&mut s, "shape.format", json!({ "ids": [shape], "fill": "#ff0000" }));
    assert_eq!(
        cell_of(s.document().unwrap(), shape, "FillPattern"),
        (Some("USE(\"Pattern Bricks\")".to_owned()), Some("254".to_owned())),
        "a colour edit replaced the fill pattern master"
    );
}

#[test]
fn a_colour_edit_keeps_a_line_pattern_master() {
    let _installed = patterns::install();
    let mut s = session();
    let shape = drop_at(&mut s, PLAIN, 3.0, 3.0);
    run(&mut s, "shape.format", json!({ "ids": [shape], "line_pattern_master": ZIGZAG }));
    run(&mut s, "shape.format", json!({ "ids": [shape], "line": "#ff0000" }));
    assert_eq!(
        cell_of(s.document().unwrap(), shape, "LinePattern"),
        (Some("USE(\"Pattern Zigzag\")".to_owned()), Some("254".to_owned())),
        "a colour edit replaced the line pattern master"
    );
}

#[test]
fn a_use_with_no_such_master_keeps_its_formula_on_every_save() {
    // No such master: 254, no custom paint, and the formula kept on save.
    let mut s = blank_session();
    let id = crate::draw::shapes::edit::drop_shape(&mut s, "rectangle", 3.0, 3.0);
    run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "FillPattern", "formula": "USE(\"Gx1\")" }));
    let dir = Dir::new();
    for name in ["missing.vsdx", "missing.diacraft", "missing.odg"] {
        let back = saved_and_reopened(&mut s, &dir, name);
        let doc = back.document().unwrap();
        let (formula, value) = cell_of(doc, id, "FillPattern");
        assert_eq!(formula.as_deref(), Some("USE(\"Gx1\")"), "{name}");
        assert_eq!(value.as_deref(), Some("254"), "{name}: USE always gives 254");
    }
}
