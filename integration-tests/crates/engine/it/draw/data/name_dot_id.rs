//! `<name>.<id>!` reaching a shape whose own `NameU` is `<name>.<id>` (a second instance of a master is so named),
//! as a person types it, as a drawing opened from a file holds it, and as Change Shape writes it after it renames a shape.

use diacraft_doc::{FormulaSlot, Owner};
use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape_with};
use serde_json::json;

use crate::draw::shapes::edit::{doc, drop_shape, num};
use crate::stencil::store::stencil_open::Dir;
use crate::{blank_session, check_session, run};

/// One shape of a drawing built here: its `ID`, its `NameU` (and `Name`), its `Width`, and the cells it holds besides (XML).
type Built<'a> = (u32, &'a str, f64, &'a str);

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

/// Writes `formula` into `cell` of shape `id`; the answer's `error` is what the formula worked out to if it is one.
fn set(s: &mut Session, id: u32, cell: &str, formula: &str) -> serde_json::Value {
    run(s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": cell, "formula": formula}))
}

/// The formula a cell directly under shape `id` of page 1 holds of its own.
fn held(s: &Session, id: u32, cell: &str) -> String {
    let d = doc(s);
    let shape = d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap();
    match &shape.sheet.cell(cell).unwrap().formula {
        FormulaSlot::Local(f) => f.source.to_string(),
        other => panic!("shape {id}: {cell} holds {other:?}"),
    }
}

/// A drawing of `shapes`, built in code, saved as `names.vsdx` in `dir` and opened.
fn opened(dir: &Dir, shapes: &[Built<'_>]) -> Session {
    let xml: String = shapes
        .iter()
        .map(|(id, name, width, extra)| {
            let cells = format!(
                r#"<Cell N="PinX" V="4"/><Cell N="PinY" V="4"/><Cell N="Width" V="{width}"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="0.5"/><Cell N="LocPinY" V="0.5"/>{extra}"#
            );
            shape_with(*id, &format!(r#" NameU="{name}" Name="{name}" Type="Shape""#), &cells)
        })
        .collect();
    let built = VsdxBuilder::new().page(PageSpec::new(1, "Page-1").shapes(&xml)).build();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.write("names.vsdx", &built) }));
    s
}

/// The page: four rectangles, `ID` 1 to 4, 30, 40, 50 and 60 wide, `ID` 1 named "Step.3" and `ID` 3 named `third`.
fn four(dir: &Dir, third: &str) -> Session {
    opened(dir, &[(1, "Step.3", 30.0, ""), (2, "Rectangle.2", 40.0, ""), (3, third, 50.0, ""), (4, "Rectangle.4", 60.0, "")])
}

/// Writes `typed` into `ID` 2's `Height` and checks the text the cell holds and the value it gives.
#[track_caller]
fn entered(s: &mut Session, typed: &str, kept: &str, value: f64) {
    let answer = set(s, 2, "Height", typed);
    assert_eq!(held(s, 2, "Height"), kept, "typed {typed}: {answer}");
    assert_eq!(answer["formula"], json!(kept), "{answer}");
    assert!(near(num(doc(s), 2, "Height"), value), "typed {typed}: {}", num(doc(s), 2, "Height"));
}

#[test]
fn a_typed_formula_reads_a_shape_by_its_whole_name_and_drops_quotes_it_does_not_need() {
    // V61, cases 1, 3 and 5.
    let dir = Dir::new();
    let mut s = four(&dir, "Rectangle.3");
    entered(&mut s, "=Step.3!Width", "Step.3!Width", 30.0);
    entered(&mut s, "=Rectangle.4!Width", "Rectangle.4!Width", 60.0);
    entered(&mut s, "='Step.3'!Width", "Step.3!Width", 30.0);
    check_session(&s).unwrap();
    // Case 2: with `ID` 3 named "Step", the whole name still wins; its own quotes are not needed either.
    let mut s = four(&dir, "Step");
    entered(&mut s, "=Step.3!Width", "Step.3!Width", 30.0);
    entered(&mut s, "='Step'!Width", "Step!Width", 50.0);
    entered(&mut s, "='Step.3'!Width", "Step.3!Width", 30.0);
    check_session(&s).unwrap();
}

#[test]
fn entry_changes_nothing_but_the_quotes_a_shapes_name_does_not_need() {
    let dir = Dir::new();
    let mut s = opened(
        &dir,
        &[
            (1, "Step.3", 30.0, ""),
            (2, "Probe", 1.0, ""),
            (3, "Door", 3.0, ""),
            (5, "Left-Door", 5.0, ""),
            (6, "User", 6.0, ""),
            (7, "Sum", 7.0, ""),
            (8, "Sheet.1", 8.0, ""),
            (9, "ThePage", 9.0, ""),
        ],
    );
    // A space round the whole text is cut as ever; every other character stays.
    entered(&mut s, "= 'Step.3'!Width  *  2 ", "Step.3!Width  *  2", 60.0);
    entered(&mut s, "='Door'.3!Width", "Door.3!Width", 3.0);
    entered(&mut s, "=LEN(\"'Step.3'!Width\")+'Step.3'!Width", "LEN(\"'Step.3'!Width\")+Step.3!Width", 44.0);
    entered(&mut s, "=LEN('Step.3'!SHAPETEXT(TheText))+'Step.3'!Width", "LEN(Step.3!SHAPETEXT(TheText))+Step.3!Width", 30.0);
    entered(&mut s, "=Pages['Page-1']!'Step.3'!Width", "Pages['Page-1']!Step.3!Width", 30.0);
    // A name that needs its quotes keeps them: a hyphen, a section word, a function's name, a name whose bare form reads another shape (`Sheet.1` is the shape of `ID` 1) and
    // the words that are no shape's name.
    entered(&mut s, "='Left-Door'!Width", "'Left-Door'!Width", 5.0);
    entered(&mut s, "='User'!Width", "'User'!Width", 6.0);
    entered(&mut s, "='Sum'!Width", "'Sum'!Width", 7.0);
    entered(&mut s, "='Sheet.1'!Width", "'Sheet.1'!Width", 8.0);
    let answer = set(&mut s, 2, "Height", "='Nothing'!Width");
    assert_eq!((held(&s, 2, "Height"), answer["error"].clone()), ("'Nothing'!Width".to_owned(), json!("#REF!")), "a name that reads no shape");
    set(&mut s, 2, "Height", "='ThePage'!PageWidth");
    assert_eq!(held(&s, 2, "Height"), "'ThePage'!PageWidth");
    check_session(&s).unwrap();
}

#[test]
fn a_batch_of_writes_drops_the_quotes_of_each_and_the_same_text_again_is_no_step() {
    let dir = Dir::new();
    let mut s = four(&dir, "Step");
    let writes = json!([{"id": 2, "cell": "Height", "formula": "='Step.3'!Width"}, {"id": 4, "cell": "Height", "formula": "='Step'!Width+1"}]);
    run(&mut s, "sheet.set_cells", json!({"page": 1, "writes": writes}));
    assert_eq!((held(&s, 2, "Height"), held(&s, 4, "Height")), ("Step.3!Width".to_owned(), "Step!Width+1".to_owned()));
    assert!(near(num(doc(&s), 4, "Height"), 51.0));
    let again = set(&mut s, 2, "Height", "='Step.3'!Width");
    assert_eq!(again["changed"], json!(false), "the cell holds the text already: {again}");
    check_session(&s).unwrap();
}

#[test]
fn a_formula_of_thousands_of_quoted_names_is_entered_with_each_made_bare() {
    let dir = Dir::new();
    let mut s = four(&dir, "Step");
    // One call with many arguments: a chain of operators is no more than 512 terms deep.
    let many = |quote: &str| format!("SUM({})", vec![format!("{quote}Step.3{quote}!Width"); 1500].join(","));
    let answer = set(&mut s, 2, "Height", &format!("={}", many("'")));
    assert_eq!(held(&s, 2, "Height"), many(""), "{}", answer["error"]);
    assert!(near(num(doc(&s), 2, "Height"), 1500.0 * 30.0), "{}", num(doc(&s), 2, "Height"));
    // A batch: each of its writes, the names of a level listed once.
    let writes: Vec<_> = (0..300).map(|k| json!({"id": 4, "cell": "Height", "formula": format!("='Step.3'!Width+{k}")})).collect();
    run(&mut s, "sheet.set_cells", json!({"page": 1, "writes": writes}));
    assert_eq!(held(&s, 4, "Height"), "Step.3!Width+299");
    check_session(&s).unwrap();
}

#[test]
fn a_string_typed_into_a_cell_that_expects_text_is_kept_as_typed() {
    let dir = Dir::new();
    let row = r#"<Section N="Property"><Row N="Cost"><Cell N="Label" V="Cost"/><Cell N="Value" V="9"/></Row></Section>"#;
    let mut s = opened(&dir, &[(1, "Step.3", 30.0, ""), (2, "Probe", 1.0, row)]);
    let typed = set(&mut s, 2, "Prop.Cost.Label", "'Step.3'!Width");
    assert_eq!((typed["formula"].clone(), typed["value"].clone()), (json!("\"'Step.3'!Width\""), json!("'Step.3'!Width")));
}

#[test]
fn a_formula_of_a_file_keeps_its_quotes_through_open_recalculation_and_save() {
    let dir = Dir::new();
    let quoted = r#"<Cell N="Angle" V="30" F="'Step.3'!Width"/>"#;
    let mut s = opened(&dir, &[(1, "Step.3", 30.0, ""), (2, "Reader", 1.0, quoted)]);
    set(&mut s, 1, "Width", "33");
    assert!(near(num(doc(&s), 2, "Angle"), 33.0), "{}", num(doc(&s), 2, "Angle"));
    assert_eq!(held(&s, 2, "Angle"), "'Step.3'!Width");
    run(&mut s, "file.save_as", json!({ "path": dir.path("again.vsdx") }));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": dir.path("again.vsdx") }));
    assert_eq!(held(&back, 2, "Angle"), "'Step.3'!Width");
}

#[test]
fn a_formula_of_a_drawing_from_a_file_reads_a_whole_name_whose_number_is_not_the_id() {
    let dir = Dir::new();
    let reader = r#"<Cell N="Angle" V="1" F="Step.3!Width"/>"#;
    let mut s = opened(&dir, &[(3, "Step", 5.0, ""), (9, "Step.3", 7.0, ""), (12, "Reader", 1.0, reader)]);
    set(&mut s, 9, "Width", "4");
    assert!(near(num(doc(&s), 12, "Angle"), 4.0), "the reader follows shape 9: {}", num(doc(&s), 12, "Angle"));
    set(&mut s, 3, "Width", "6");
    assert!(near(num(doc(&s), 12, "Angle"), 4.0), "and not shape 3: {}", num(doc(&s), 12, "Angle"));
    check_session(&s).unwrap();
}

#[test]
fn the_second_rectangle_is_reached_by_its_own_name() {
    let mut s = blank_session();
    drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let second = drop_shape(&mut s, "rectangle", 6.0, 2.0);
    assert_eq!(second, 2, "named \"Rectangle.2\"");
    set(&mut s, second, "Width", "3");
    let diamond = drop_shape(&mut s, "diamond", 4.0, 6.0);
    let answer = set(&mut s, diamond, "Width", "Rectangle.2!Width");
    assert_eq!(answer["error"], serde_json::Value::Null, "{answer}");
    assert!(near(num(doc(&s), diamond, "Width"), 3.0), "{}", num(doc(&s), diamond, "Width"));
    set(&mut s, second, "Width", "2.5");
    assert!(near(num(doc(&s), diamond, "Width"), 2.5), "the diamond follows it: {}", num(doc(&s), diamond, "Width"));
    check_session(&s).unwrap();
}

#[test]
fn a_formula_of_a_drawing_from_a_file_that_names_a_shape_by_its_own_name_follows_it() {
    let dir = Dir::new();
    let boxed = |width: &str, extra: &str| {
        format!(
            r#"<Cell N="PinX" V="4"/><Cell N="PinY" V="4"/>{width}<Cell N="Height" V="1"/><Cell N="LocPinX" V="0.5"/><Cell N="LocPinY" V="0.5"/>{extra}"#
        )
    };
    let shapes = [
        shape_with(1, r#" NameU="Rectangle" Name="Rectangle" Type="Shape""#, &boxed(r#"<Cell N="Width" V="1"/>"#, "")),
        shape_with(2, r#" NameU="Rectangle.2" Name="Rectangle.2" Type="Shape""#, &boxed(r#"<Cell N="Width" V="3"/>"#, "")),
        shape_with(3, r#" NameU="Reader" Name="Reader" Type="Shape""#, &boxed(r#"<Cell N="Width" V="3" F="Rectangle.2!Width"/>"#, "")),
    ]
    .concat();
    let built = VsdxBuilder::new().page(PageSpec::new(1, "Page-1").shapes(&shapes)).build();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.write("names.vsdx", &built) }));
    set(&mut s, 2, "Width", "2");
    assert!(near(num(doc(&s), 3, "Width"), 2.0), "the reader follows Rectangle.2: {}", num(doc(&s), 3, "Width"));
    check_session(&s).unwrap();
}

#[test]
fn the_name_change_shape_gives_a_renamed_shape_is_reached_by_the_formulas_it_rewrote() {
    let mut s = blank_session();
    drop_shape(&mut s, "ellipse", 2.0, 2.0);
    let rect = drop_shape(&mut s, "rectangle", 6.0, 2.0);
    let diamond = drop_shape(&mut s, "diamond", 4.0, 6.0);
    set(&mut s, diamond, "Width", "Rectangle!Width");
    let r = run(&mut s, "shape.change", json!({"ids": [rect], "master": "ellipse"}));
    let new = u32::try_from(r["renumbered"][0]["now"].as_u64().unwrap()).unwrap();
    let source = doc(&s)
        .shape(&doc(&s).find_shape(diacraft_doc::Owner::Page(1), diamond).unwrap())
        .unwrap()
        .sheet
        .cell("Width")
        .unwrap()
        .formula
        .text()
        .map(str::to_owned);
    assert_eq!(source, Some(format!("Ellipse.{new}!Width")), "the page's second Ellipse");
    set(&mut s, new, "Width", "2.25");
    assert!(near(num(doc(&s), diamond, "Width"), 2.25), "the diamond follows the new shape: {}", num(doc(&s), diamond, "Width"));
    check_session(&s).unwrap();
}

#[test]
fn a_name_with_spaces_is_entered_without_its_quotes_and_follows_the_shape_through_a_save() {
    // `Big disc` reads bare, so the quotes a person typed are not kept; saved and opened again the formula is as it was and still follows the shape.
    let dir = Dir::new();
    let mut s = opened(&dir, &[(1, "Big disc", 30.0, ""), (2, "Probe", 1.0, "")]);
    entered(&mut s, "='Big disc'!Width", "Big disc!Width", 30.0);
    entered(&mut s, "=Big disc!Width*2", "Big disc!Width*2", 60.0);
    entered(&mut s, "='Big disc'!Width+'Big disc'!Width", "Big disc!Width+Big disc!Width", 60.0);
    // A word before the name would be read as part of it: every quote stays, and the formula reads as typed.
    entered(&mut s, "=IF(Width GT 'Big disc'!Width,1,0)", "IF(Width GT 'Big disc'!Width,1,0)", 0.0);
    // A name with a space at its end keeps its quotes, as does one with a character a name may not hold.
    set(&mut s, 2, "Height", "='Big disc '!Width");
    assert_eq!(held(&s, 2, "Height"), "'Big disc '!Width");
    entered(&mut s, "='Big disc'!Width", "Big disc!Width", 30.0);
    run(&mut s, "file.save_as", json!({ "path": dir.path("spaces.vsdx") }));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": dir.path("spaces.vsdx") }));
    assert_eq!(held(&back, 2, "Height"), "Big disc!Width");
    assert!(near(num(doc(&back), 2, "Height"), 30.0), "{}", num(doc(&back), 2, "Height"));
    set(&mut back, 1, "Width", "33");
    assert!(near(num(doc(&back), 2, "Height"), 33.0), "the reader follows the shape after the reopen: {}", num(doc(&back), 2, "Height"));
    check_session(&back).unwrap();
}

#[test]
fn a_formula_of_a_drawing_from_a_file_that_holds_a_name_with_spaces_bare_follows_the_shape() {
    // The formulas of legacy drawings hold such names bare. The cell was kept with its saved value and no error, and so stayed behind when the shape changed. A file's cell is not worked out on open, only when what it reads changes.
    let dir = Dir::new();
    let reader = r#"<Cell N="Angle" V="1" F="Big disc!Width"/>"#;
    let mut s = opened(&dir, &[(1, "Big disc", 30.0, ""), (2, "Reader", 1.0, reader)]);
    set(&mut s, 1, "Width", "33");
    assert!(near(num(doc(&s), 2, "Angle"), 33.0), "{}", num(doc(&s), 2, "Angle"));
    assert_eq!(held(&s, 2, "Angle"), "Big disc!Width");
    check_session(&s).unwrap();
}
