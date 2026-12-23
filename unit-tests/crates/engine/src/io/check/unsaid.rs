//! What a drawing holds that a comparison of cell values alone would pass over: the characters a format is given to, the order the shapes are drawn in, the glue inside a master and the parts
//! glued, the links to style sheets, the formulas of style sheets and rows, and the document's rules and sets. A file that lost one of them is not the drawing, and the check says so.

use diacraft_doc::{Connects, SetField, ShapeDataSet};

use super::*;

/// The drawing with a third style sheet that draws dashed lines, followed by the shape on the master.
fn with_a_dashed_style() -> Document {
    let mut doc = base();
    let mut dashed = (**doc.styles.get(1).unwrap()).clone();
    dashed.id = 9;
    dashed.name = Some(Arc::from("Dashed"));
    dashed.name_u = Some(Arc::from("Dashed"));
    Arc::make_mut(&mut dashed.sheet).cells.insert(CellName::new("LinePattern"), Cell::constant(Value::from_text("2")));
    doc.styles.push(Arc::new(dashed));
    Arc::make_mut(&mut shape_mut(&mut doc, 6).sheet).links.line = Some(9);
    doc
}

/// The drawing with a master of a connector glued to a box.
fn with_glue_in_a_master() -> Document {
    let mut doc = base();
    let master = Arc::make_mut(doc.masters.get_mut(0).unwrap());
    master.shapes.push(Arc::new(Shape::new(7)));
    master.connects.push(Connect {
        from_sheet: 7,
        from_cell: Some(Arc::from("BeginX")),
        to_sheet: 5,
        to_cell: Some(Arc::from("PinX")),
        ..Connect::default()
    });
    doc
}

#[test]
fn a_character_format_on_other_characters_is_text_formatting() {
    let runs = |first: &str, second: &str| {
        damaged(&base(), |doc| {
            let shape = shape_mut(doc, 3);
            set_text_parts(shape, vec![TextPart::Cp(0), TextPart::Chars(Arc::from(first)), TextPart::Cp(1), TextPart::Chars(Arc::from(second))]);
            let sheet = Arc::make_mut(&mut shape.sheet);
            for (ix, style) in [(0, "0"), (1, "1")] {
                let key = diacraft_doc::SectionKey::new("Character", None);
                sheet.row_mut(&key, &RowKey::Ix(ix)).unwrap().cells.insert(CellName::new("Style"), Cell::constant(Value::from_text(style)));
            }
        })
    };
    let before = runs("Hello ", "world");
    assert_eq!(said(&before, &before.clone()).0, vec![], "the same runs");
    assert_eq!(said(&before, &runs("Hel", "lo world")).0, vec![(Class::TextFormatting, 1)], "the bold run starts three characters early");
}

#[test]
fn shapes_drawn_in_another_order_are_a_difference() {
    let told = classes(|doc| {
        let page = page_mut(doc, 0);
        let first = page.shapes.remove(0).unwrap();
        page.shapes.push(first);
    });
    assert_ne!(told, vec![], "the rectangle that was at the back is in front of every shape");
}

#[test]
fn glue_inside_a_master_is_a_connection() {
    let before = with_glue_in_a_master();
    let after = damaged(&before, |doc| Arc::make_mut(doc.masters.get_mut(0).unwrap()).connects = Default::default());
    assert_eq!(said(&before, &after).0, vec![(Class::Connections, 1)]);
}

#[test]
fn a_look_that_only_a_lost_style_link_gave_is_style_content() {
    let before = with_a_dashed_style();
    let after = damaged(&before, |doc| Arc::make_mut(&mut shape_mut(doc, 6).sheet).links.line = Some(1));
    assert_eq!(said(&before, &after).0, vec![(Class::StyleContent, 1)], "the line is dashed in the drawing and solid in the file");
}

#[test]
fn the_rules_and_the_shape_data_sets_of_a_document_that_do_not_come_back_are_told() {
    let mut before = base();
    Arc::make_mut(&mut before.validation).rule_sets.push(Arc::new(crate::validate::rule_sets::flowchart()));
    let after = damaged(&before, |doc| doc.validation = Default::default());
    let rules = said(&before, &after).0;
    let mut before = base();
    let set = ShapeDataSet { name: Arc::from("Assets"), fields: Vec::<SetField>::new(), kept: Default::default() };
    Arc::make_mut(&mut before.shape_data_sets).sets.push(Arc::new(set));
    let after = damaged(&before, |doc| doc.shape_data_sets = Default::default());
    let sets = said(&before, &after).0;
    assert!(!rules.is_empty() && !sets.is_empty(), "the rule sets: {rules:?}; the shape data sets: {sets:?}");
}

#[test]
fn a_code_with_leading_zeros_that_comes_back_as_a_number_is_a_user_cell() {
    let held = |value: Value| {
        damaged(&base(), |doc| {
            let sheet = Arc::make_mut(&mut shape_mut(doc, 1).sheet);
            let key = diacraft_doc::SectionKey::new("Property", None);
            sheet.row_mut(&key, &RowKey::name("Cost")).unwrap().cells.insert(CellName::new("Value"), Cell::constant(value));
        })
    };
    let code = held(Value::from_text("007"));
    assert_eq!(said(&code, &held(Value::from_text("7"))).0, vec![(Class::UserCells, 1)]);
}

/// The base drawing with its one connection glued from the begin of the rectangle to the first connection point of the shape on the master, naming these parts.
fn with_point_glue(from_part: Option<u32>, to_part: Option<u32>) -> Document {
    damaged(&base(), |doc| {
        page_mut(doc, 0).connects = Connects::from_vec(vec![Connect {
            from_sheet: 1,
            from_cell: Some(Arc::from("BeginX")),
            from_part,
            to_sheet: 6,
            to_cell: Some(Arc::from("Connections.X1")),
            to_part,
            ..Connect::default()
        }]);
    })
}

#[test]
fn a_connection_glued_to_another_part_by_the_same_cells_is_a_connection() {
    let before = with_point_glue(Some(9), Some(100));
    assert_eq!(said(&before, &before.clone()).0, vec![], "the same glue");
    assert_eq!(said(&before, &with_point_glue(Some(9), Some(101))).0, vec![(Class::Connections, 1)], "another connection point");
    assert_eq!(said(&before, &with_point_glue(Some(12), Some(100))).0, vec![(Class::Connections, 1)], "another end of the connector");
    assert_eq!(
        said(&with_point_glue(None, None), &with_point_glue(Some(9), Some(101))).0,
        vec![(Class::Connections, 1)],
        "not the point the cell names"
    );
}

#[test]
fn a_part_a_connection_leaves_unnamed_is_the_part_its_cell_names() {
    let (named, unnamed) = (with_point_glue(Some(9), Some(100)), with_point_glue(None, None));
    assert_eq!(said(&unnamed, &named).0, vec![], "the file names what the cells say");
    assert_eq!(said(&named, &unnamed).0, vec![], "the file says it by the cells");
}

/// The base drawing with a formula on a cell of its style sheet and one in a row of the style sheet's `Character` section.
fn with_style_formulas() -> Document {
    damaged(&base(), |doc| {
        let sheet = Arc::make_mut(&mut Arc::make_mut(doc.styles.get_mut(1).unwrap()).sheet);
        sheet.cells.insert(CellName::new("FillForegnd"), Cell::with_formula("RGB(255,0,0)", Some(Value::from_text("#ff0000"))));
        let key = diacraft_doc::SectionKey::new("Character", None);
        sheet
            .row_mut(&key, &RowKey::Ix(0))
            .unwrap()
            .cells
            .insert(CellName::new("Size"), Cell::with_formula("0.17*1", Some(Value::from_text("0.17"))));
    })
}

#[test]
fn a_formula_of_a_style_sheet_that_the_file_holds_as_its_value_is_a_formula() {
    let before = with_style_formulas();
    assert_eq!(said(&before, &before.clone()).0, vec![], "the same formulas");
    let cell = damaged(&before, |doc| {
        let sheet = Arc::make_mut(&mut Arc::make_mut(doc.styles.get_mut(1).unwrap()).sheet);
        sheet.cells.insert(CellName::new("FillForegnd"), Cell::constant(Value::from_text("#ff0000")));
    });
    assert_eq!(said(&before, &cell).0, vec![(Class::Formulas, 1)], "a cell of the style sheet");
    let row = damaged(&before, |doc| {
        let sheet = Arc::make_mut(&mut Arc::make_mut(doc.styles.get_mut(1).unwrap()).sheet);
        let key = diacraft_doc::SectionKey::new("Character", None);
        sheet.row_mut(&key, &RowKey::Ix(0)).unwrap().cells.insert(CellName::new("Size"), Cell::constant(Value::from_text("0.17")));
    });
    assert_eq!(said(&before, &row).0, vec![(Class::Formulas, 1)], "a cell of a row");
}

#[test]
fn a_row_the_file_lost_is_told_with_its_formulas() {
    let before = with_style_formulas();
    let style = damaged(&before, |doc| {
        Arc::make_mut(&mut Arc::make_mut(doc.styles.get_mut(1).unwrap()).sheet).sections.retain(|s| s.name.as_str() != "Character");
    });
    let told = said(&before, &style).0;
    assert!(told.contains(&(Class::Formulas, 1)) && told.len() == 2, "a section of the style sheet and its formula: {told:?}");
}
