//! The effect cells **saved and opened again in the three formats**: every cell, formula and value,
//! on a page shape, a master shape and a style sheet, as a new drawing (the model writers) and as an edit of an opened file (the splice writers). The cells of the five effect commands
//! go through the same way. A VSDX file and a `.diacraft` file hold the cells as they are; an `.odg` carries the ones no attribute of its own says in DiaCraft's data.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Links, Master, Shape, ShapeList, Sheet, Style, Value};
use diacraft_engine::Session;
use serde_json::json;

use crate::draw::alt_text::alt_text_files::{ids, reopened};
use crate::draw::data::hyperlinks::edit_shape;
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::odg_build::Dir;
use crate::{blank_session, run};

/// The three formats a drawing is saved as.
const FORMATS: [&str; 3] = ["vsdx", "diacraft", "odg"];

/// The id the test master takes, and the id of the test style sheet.
const MASTER: u32 = 7;
const STYLE: u32 = 9;

/// The name the test style sheet has, which a read finds it by.
const STYLE_NAME: &str = "Effects sheet";

const TABLE: &str = include_str!("effects_files.tsv");

/// **Every cell, each with a value that is not its default, some as formulas**.
static CELLS: std::sync::LazyLock<Vec<Wanted>> = std::sync::LazyLock::new(|| wanted("cells", 38));

/// The cells a theme answers: kept as written, with the value the theme gave or none ("a theme's effect formulas are kept as written").
static THEMED: std::sync::LazyLock<Vec<Wanted>> = std::sync::LazyLock::new(|| wanted("themed", 4));

static SHADOW_NAMES: std::sync::LazyLock<Vec<Wanted>> = std::sync::LazyLock::new(|| wanted("shadow_names", 6));

/// One effect cell: its name, its formula (none for a constant), its value and its unit.
type Wanted = (&'static str, Option<&'static str>, &'static str, Option<&'static str>);

fn rows(case: &str, count: usize) -> Vec<diacraft_testkit_base::tsv::Row> {
    let rows: Vec<_> = diacraft_testkit_base::tsv::rows(TABLE).into_iter().filter(|row| row.get("case") == case).collect();
    assert_eq!(rows.len(), count, "{case}");
    rows
}

fn leak(text: &str) -> &'static str {
    Box::leak(text.to_owned().into_boxed_str())
}

fn wanted(case: &str, count: usize) -> Vec<Wanted> {
    rows(case, count)
        .iter()
        .map(|row| (leak(row.get("name")), row.option("formula").map(leak), leak(row.get("value")), row.option("unit").map(leak)))
        .collect()
}

fn cell(wanted: &Wanted) -> Cell {
    let (_, formula, value, unit) = *wanted;
    let value = Value::from_text(value);
    let cell = match formula {
        Some(f) => Cell::with_formula(f, Some(value)),
        None => Cell::constant(value),
    };
    match unit {
        Some(u) => cell.with_unit(u),
        None => cell,
    }
}

fn give(sheet: &mut Sheet, wanted: &[Wanted]) {
    for w in wanted {
        sheet.cells.insert(CellName::new(w.0), cell(w));
    }
}

/// A drawing whose page shape, master shape and style sheet hold every effect cell, and a second page shape whose effect cells follow a theme.
fn made() -> Session {
    let mut s = blank_session();
    let mut master_shape = Shape::new(1);
    give(Arc::make_mut(&mut master_shape.sheet), CELLS.as_slice());
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    give(&mut sheet, CELLS.as_slice());
    s.edit("test: a master and a style sheet", |d| {
        d.add_master(Master { id: MASTER, shapes: ShapeList::from_vec(vec![Arc::new(master_shape)]), ..Master::default() }).unwrap();
        d.add_style(Style {
            id: STYLE,
            name: Some(Arc::from(STYLE_NAME)),
            name_u: Some(Arc::from(STYLE_NAME)),
            sheet: Arc::new(sheet),
            ..Style::default()
        })
        .unwrap();
        Ok(())
    })
    .unwrap();
    let all = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    let themed = drop_shape(&mut s, "rectangle", 5.0, 3.0);
    edit_shape(&mut s, all, |shape| give(Arc::make_mut(&mut shape.sheet), CELLS.as_slice()));
    edit_shape(&mut s, themed, |shape| give(Arc::make_mut(&mut shape.sheet), THEMED.as_slice()));
    s
}

/// The cells of `names` that `sheet` holds itself, as lines: the formula, the value (a number to nine places, a colour in lower case, a text as it is) and, with `units`, the unit.
fn lines(sheet: &Sheet, names: &[Wanted], units: bool) -> Vec<String> {
    names
        .iter()
        .map(|(name, ..)| {
            let Some(c) = sheet.cell(name) else { return format!("{name}: none") };
            let value = c.value.as_ref().map(|v| match v.number() {
                Some(x) => format!("{:.9}", x + 0.0),
                None => v.text().to_ascii_lowercase(),
            });
            // (An `.odg` writes the shadow's offsets as lengths of its own, so the unit a value shows in is the file's there.)
            let unit = if units { c.unit.as_deref() } else { None };
            format!("{name}: F={:?} V={value:?} U={unit:?}", c.formula.text())
        })
        .collect()
}

/// What a drawing holds of the effect cells: of each page shape, of the master's shape and of the style sheet.
fn held(d: &Document, units: bool) -> Vec<(&'static str, Vec<String>)> {
    let page = d.pages.iter().find(|p| !p.background).unwrap();
    let shapes: Vec<&Arc<Shape>> = page.shapes.iter().collect();
    let master = d.masters.iter().find(|m| m.id == MASTER).unwrap_or_else(|| panic!("no master {MASTER}"));
    let style = d.styles.iter().find(|s| s.name_u.as_deref() == Some(STYLE_NAME)).unwrap_or_else(|| panic!("no style sheet {STYLE_NAME}"));
    vec![
        ("page shape", lines(&shapes[0].sheet, CELLS.as_slice(), units)),
        ("themed page shape", lines(&shapes[1].sheet, THEMED.as_slice(), units)),
        ("master shape", lines(&master.shapes.iter().next().unwrap().sheet, CELLS.as_slice(), units)),
        ("style sheet", lines(&style.sheet, CELLS.as_slice(), units)),
    ]
}

/// Units are a matter of how a value shows: the VSDX and `.diacraft` files keep them; an `.odg` need not.
fn units_of(ext: &str) -> bool {
    ext != "odg"
}

/// Every effect cell, formula and value, comes back from a new drawing saved in each format and opened again.
#[test]
fn every_effect_cell_comes_back_from_a_new_drawing_in_each_format() {
    for ext in FORMATS {
        let mut s = made();
        let want = held(doc(&s), units_of(ext));
        assert!(want.iter().all(|(_, l)| l.iter().all(|x| !x.ends_with(": none"))), "{ext}: the drawing holds all the cells");
        let dir = Dir::new();
        let path = dir.path(&format!("effects.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let back = reopened(&path);
        for ((what, want), (_, got)) in want.iter().zip(held(doc(&back), units_of(ext))) {
            assert_eq!(&got, want, "{ext}: the {what}");
        }
    }
}

/// A save of the drawing that was opened again, with no change, and then with a change of one cell of each kind: the splice writer of the format.
#[test]
fn every_effect_cell_comes_back_from_a_drawing_saved_in_place_in_each_format() {
    for ext in FORMATS {
        let mut s = made();
        let dir = Dir::new();
        let path = dir.path(&format!("effects.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut open = reopened(&path);
        let want = held(doc(&open), units_of(ext));
        run(&mut open, "file.save", json!({}));
        let back = reopened(&path);
        for ((what, want), (_, got)) in want.iter().zip(held(doc(&back), units_of(ext))) {
            assert_eq!(&got, want, "{ext}: the {what}, after a save with no change");
        }

        // One cell of each kind changed on the first shape: everything else stays as it was.
        let mut open = reopened(&path);
        let id = ids(&open)[0];
        edit_shape(&mut open, id, |shape| {
            let sheet = Arc::make_mut(&mut shape.sheet);
            for row in rows("changed", 6) {
                let (name, value) = (row.get("name"), row.get("value"));
                sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
            }
        });
        let want = held(doc(&open), false);
        run(&mut open, "file.save", json!({}));
        let back = reopened(&path);
        for ((what, want), (_, got)) in want.iter().zip(held(doc(&back), false)) {
            assert_eq!(&got, want, "{ext}: the {what}, after an edit in place");
        }
    }
}

/// The cells the five effect commands and `shape.shadow` write come back the same.
#[test]
fn the_cells_the_effect_commands_write_come_back_in_each_format() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    for (command, params) in [
        ("shape.shadow", json!({"on": true, "transparency": 40, "blur": 6, "distance": 4, "angle": 45, "size": 110, "color": "#204060"})),
        ("shape.reflection", json!({"transparency": 40, "size": 28, "blur": 7, "distance": 4})),
        ("shape.glow", json!({"colour": "#3C78D8", "size": 5, "transparency": 60})),
        ("shape.soft_edges", json!({"size": 5})),
        (
            "shape.bevel",
            json!({"top": "angle", "top_width": 6, "top_height": 3, "bottom": "round", "depth_colour": "#808080", "depth_size": 12,
                   "contour_colour": "#FF0000", "contour_size": 2, "material": "warm_matte", "lighting": "three_point", "lighting_angle": 45}),
        ),
        ("shape.rotation_3d", json!({"x": 30, "y": 10, "z": 5, "perspective": 45, "keep_text_flat": true, "distance_from_ground": 3})),
    ] {
        let mut params = params;
        params["ids"] = json!([id]);
        run(&mut s, command, params);
    }
    // Everything in the table the commands wrote on the shape itself (a command writes only what it was given, so a cell of the table it did not write is none on both sides).
    let held_of = |d: &Document, units: bool| {
        let page = d.pages.iter().find(|p| !p.background).unwrap();
        lines(&page.shapes.iter().next().unwrap().sheet, CELLS.as_slice(), units)
    };
    let written = held_of(doc(&s), true).iter().filter(|l| !l.ends_with(": none")).count();
    assert!(written >= 30, "the commands wrote the cells: {written}");
    for ext in FORMATS {
        let dir = Dir::new();
        let path = dir.path(&format!("commands.{ext}"));
        let want = held_of(doc(&s), units_of(ext));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let back = reopened(&path);
        assert_eq!(held_of(doc(&back), units_of(ext)), want, "{ext}");
    }
}

/// The text of `content.xml` of the `.odg` at `path`.
fn content_of(path: &str) -> String {
    let bytes = std::fs::read(path).unwrap();
    let package = diacraft_odg::package::Package::read(&bytes, &diacraft_odg::Limits::default()).unwrap();
    String::from_utf8(package.part("content.xml").unwrap().to_vec()).unwrap()
}

/// The shadow cells of the drawing's only shape.
fn shadow_lines(s: &Session) -> Vec<String> {
    let page = doc(s).pages.iter().find(|p| !p.background).unwrap();
    lines(&page.shapes.iter().next().unwrap().sheet, SHADOW_NAMES.as_slice(), false)
}

/// **An inner shadow writes no visible shadow and reopens as type 3 with its offsets**, from a new drawing and from an edit of an opened file.
#[test]
fn an_inner_shadow_of_a_drawing_is_hidden_in_an_odg_and_reopens_as_an_inner_shadow() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(&mut s, "shape.shadow", json!({"ids": [id], "on": true, "distance": 4, "angle": 45, "blur": 6}));
    edit_shape(&mut s, id, |shape| {
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("ShapeShdwType"), Cell::constant(Value::from_text("3")));
    });
    let want = shadow_lines(&s);
    let dir = Dir::new();
    let path = dir.path("inner.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let content = content_of(&path);
    assert!(content.contains("draw:shadow=\"hidden\"") && !content.contains("draw:shadow=\"visible\""), "{content}");
    let back = reopened(&path);
    assert_eq!(shadow_lines(&back), want, "the inner shadow comes back, with its offsets and blur");

    // In place: back to an outer shadow, then to an inner one again.
    let mut open = reopened(&path);
    let id = ids(&open)[0];
    edit_shape(&mut open, id, |shape| {
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("ShapeShdwType"), Cell::constant(Value::from_text("1")));
    });
    run(&mut open, "file.save", json!({}));
    assert!(content_of(&path).contains("draw:shadow=\"visible\""), "an outer shadow is drawn again");
    let back = reopened(&path);
    assert_eq!(shadow_lines(&back)[1], "ShapeShdwType: F=None V=Some(\"1.000000000\") U=None");

    let mut open = reopened(&path);
    let id = ids(&open)[0];
    edit_shape(&mut open, id, |shape| {
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("ShapeShdwType"), Cell::constant(Value::from_text("3")));
    });
    run(&mut open, "file.save", json!({}));
    let content = content_of(&path);
    assert!(content.contains("draw:shadow=\"hidden\"") && !content.contains("draw:shadow=\"visible\""), "{content}");
    let back = reopened(&path);
    assert_eq!(shadow_lines(&back), want);
}
