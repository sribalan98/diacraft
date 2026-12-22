use super::*;

fn cell(shape: &diacraft_doc::Shape, name: &str) -> diacraft_doc::Cell {
    shape.sheet.cell(name).unwrap_or_else(|| panic!("no cell {name}")).clone()
}

fn number(shape: &diacraft_doc::Shape, name: &str) -> f64 {
    cell(shape, name).value.as_ref().and_then(|v| v.number()).unwrap_or_else(|| panic!("no number in {name}"))
}

/// The look: a fill formula that is settled to its value, a weight, a guarded pattern.
pub(super) fn check_look(shape: &diacraft_doc::Shape) {
    assert!(matches!(&cell(shape, "FillForegnd").formula, FormulaSlot::Local(f) if f.source.starts_with("THEMEVAL")));
    let fill = cell(shape, "FillForegnd").value.as_ref().map(|v| v.text().to_owned()).unwrap_or_default();
    assert!(fill.starts_with('#') && fill.len() == 7, "the fill formula is settled to a colour: `{fill}`");
    assert_eq!(number(shape, "FillPattern"), 1.0, "a fill given and no pattern is solid");
    assert!((number(shape, "LineWeight") - 2.0 / 72.0).abs() < 1e-9);
    assert!(matches!(&cell(shape, "LinePattern").formula, FormulaSlot::Local(f) if &*f.source == "GUARD(2)"));
    assert_eq!(number(shape, "LinePattern"), 2.0, "a guard is settled to its value");
}

/// Protection, group properties.
pub(super) fn check_protection(shape: &diacraft_doc::Shape) {
    assert_eq!((number(shape, "LockHeight"), number(shape, "LockRotate")), (1.0, 1.0));
    assert_eq!((number(shape, "SelectMode"), number(shape, "IsTextEditTarget")), (1.0, 0.0));
}

/// The Shape Data rows, in order, typed as `shapedata.define` types them.
pub(super) fn check_shape_data(shape: &diacraft_doc::Shape) {
    let property = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Property").expect("Shape Data");
    let rows: Vec<(&str, String, String, String, Option<&str>)> = property
        .rows
        .iter()
        .map(|r| {
            let text = |n: &str| {
                r.cells.get(&diacraft_doc::CellName::new(n)).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default()
            };
            let unit = r.cells.get(&diacraft_doc::CellName::new("Value")).and_then(|c| c.unit.as_deref());
            (r.name.as_deref().unwrap(), text("Type"), text("Value"), text("Format"), unit)
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("Name", "0".into(), "Name".into(), String::new(), Some("STR")),
            ("Kind", "1".into(), "Box".into(), "Box;Ring".into(), Some("STR")),
            ("Abstract", "3".into(), "0".into(), String::new(), Some("BOOL")),
            ("Count", "2".into(), "3".into(), String::new(), None),
        ]
    );
    let sort_keys: Vec<String> =
        property.rows.iter().map(|r| r.cells[&diacraft_doc::CellName::new("SortKey")].value.as_ref().unwrap().text().to_owned()).collect();
    assert_eq!(sort_keys, ["0001", "0002", "0003", "0004"]);
    assert_eq!(property.rows[0].cells[&diacraft_doc::CellName::new("Prompt")].value.as_ref().unwrap().text(), "The name");
}

/// The fields of the text, each the value of its Shape Data row, with the shown form they have at the master's data.
pub(super) fn check_text_fields(shape: &diacraft_doc::Shape) {
    let fields = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Field").expect("Field section");
    let shown: Vec<(String, String)> = fields
        .rows
        .iter()
        .map(|r| {
            let c = &r.cells[&diacraft_doc::CellName::new("Value")];
            (
                match &c.formula {
                    FormulaSlot::Local(f) => f.source.to_string(),
                    _ => String::new(),
                },
                c.value.as_ref().unwrap().text().to_owned(),
            )
        })
        .collect();
    assert_eq!(shown, [("Prop.Name".into(), "Name".into()), ("Prop.Kind".into(), "Box".into())]);
}

/// Character formats: size in inches, style bits, a colour formula that is settled.
pub(super) fn check_character_formats(shape: &diacraft_doc::Shape) {
    let chars = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Character").expect("Character section");
    assert_eq!(chars.rows.len(), 2);
    let num =
        |r: &std::sync::Arc<diacraft_doc::Row>, n: &str| r.cells[&diacraft_doc::CellName::new(n)].value.as_ref().and_then(|v| v.number()).unwrap();
    assert!((num(&chars.rows[0], "Size") - 11.0 / 72.0).abs() < 1e-9 && num(&chars.rows[0], "Style") == 1.0);
    assert!((num(&chars.rows[1], "Size") - 8.0 / 72.0).abs() < 1e-9);
    assert!(chars.rows[1].cells[&diacraft_doc::CellName::new("Color")].value.is_some(), "the colour formula is settled");
    assert!(!chars.rows[0].cells.contains_key(&diacraft_doc::CellName::new("Color")), "no colour formula: the style's");
}

/// The User rows: the container role and the rows of our own. A container master has its settings and no style row.
pub(super) fn check_user_rows(shape: &diacraft_doc::Shape) {
    let user = shape.sheet.sections.iter().find(|s| s.name.as_str() == "User").expect("User section");
    let named: Vec<&str> = user.rows.iter().filter_map(|r| r.name.as_deref()).collect();
    assert_eq!(
        named,
        [
            "msvStructureType",
            "DiaCraftContainerHeading",
            "DiaCraftContainerMargin",
            "DiaCraftContainerResize",
            "DiaCraftContainerLock",
            "DiaCraftTest"
        ]
    );
    let user_value = |n: &str| {
        user.rows.iter().find(|r| r.name.as_deref() == Some(n)).unwrap().cells[&diacraft_doc::CellName::new("Value")]
            .value
            .as_ref()
            .unwrap()
            .text()
            .to_owned()
    };
    assert_eq!(
        (user_value("msvStructureType").as_str(), user_value("DiaCraftContainerHeading").as_str(), user_value("DiaCraftTest").as_str()),
        ("Container", "3", "Marker")
    );
    assert!((user_value("DiaCraftContainerMargin").parse::<f64>().unwrap() - 0.3).abs() < 1e-9);
}

/// The master's own text shows the fields, a line break after the first.
pub(super) fn check_master_text(shape: &diacraft_doc::Shape) {
    let text = shape.text.as_ref().expect("the master has a text");
    let master_text = shown_text(text);
    assert_eq!(master_text, "Name\nBox");
}

/// A shape dropped from it keeps the text that shows the fields (the shown form of a field lives in the text that holds it), and reads the master's Shape Data.
pub(super) fn check_dropped_text(doc: &Document, page: u32, id: u32) {
    let instance = doc.shape(&doc.find_shape(Owner::Page(page), id).unwrap()).unwrap().clone();
    assert_eq!(shown_text(instance.text.as_ref().expect("an own text")), "Name\nBox");
    let sheet = sheet_of(doc, page, id);
    assert_eq!(effective(doc, &sheet, "LockHeight"), Some(1.0), "the instance reads the master's locks");
}

/// Every cached value of the master is what its formula gives.
pub(super) fn check_cached_values(doc: &mut Document) {
    let report = commit(doc, &Budget::default(), EvalOptions::default());
    assert_eq!((report.written, report.refused), (0, 0), "settled values are the formulas'");
}

/// The caps of the dress's master hold.
pub(super) fn check_caps() {
    assert_eq!(caps_problem(&DRESSED), None);
}
