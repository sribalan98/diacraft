//! The phases of the new-shape tests: the cells, sections and text a flattened copy carries, and the text a style sheet gives it.

use diacraft_doc::RowKey;

use super::*;

fn row(name: &str) -> Arc<Row> {
    let mut row = Row { name: Some(Arc::from(name)), ..Row::default() };
    row.cells.insert(CellName::new("Value"), Cell::constant(Value::from_text("1")));
    Arc::new(row)
}

fn section(name: &str, rows: &[&str]) -> Arc<Section> {
    let mut section = Section::new(name, None);
    for r in rows {
        section.rows.push(row(r));
    }
    Arc::new(section)
}

/// The names the writer is told to draw groups of the page with instead of their own, by the group's `ID`.
pub(super) fn drawn_names(s: &Session) -> Vec<(u32, String)> {
    let flat = flat_of(s, &Flattened::default()).0.unwrap();
    let mut names: Vec<_> = flat.group_drawn.iter().map(|((_, id), name)| (*id, name.to_string())).collect();
    names.sort();
    names
}

fn made(edit: &dyn Fn(&mut Shape)) -> (u16, Vec<String>, Shape) {
    let (mut s, dir) = opened(1);
    let made = s.execute("shape.drop", &json!({ "master": "rectangle", "page": 0, "x": 4.0, "y": 2.0 })).unwrap();
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    s.edit("Test edit", |doc: &mut Document| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let at = page.shapes.iter().position(|x| x.id == id).unwrap();
        edit(Arc::make_mut(page.shapes.get_mut(at).unwrap()));
        Ok(())
    })
    .unwrap();
    let flat = flat_of(&s, &Flattened::default()).0.unwrap();
    let _ = std::fs::remove_dir_all(dir);
    let copy = flat.doc.as_ref().unwrap().pages.get(0).unwrap().shapes.iter().find(|x| x.id == id).unwrap().clone();
    (flat.made.lost(0, id).unwrap(), flat.notes, Shape::clone(&copy))
}

pub(super) fn cells_and_sections_are_carried_or_inert() {
    // The cells, and whether the copy holds each.
    let cells: [(&str, bool); 12] = [
        ("ResizeMode", true),
        ("TextBkgnd", true),
        ("TextBkgndTrans", true),
        ("TextDirection", true),
        ("LayerMember", true),
        ("LockMoveX", true),
        ("Comment", true),
        ("FillBkgnd", true),
        ("ShdwForegnd", true),
        ("BeginArrowSize", false),
        ("Rounding", true),
        ("ShdwPattern", true),
    ];
    let sections: [(&str, &[&str]); 11] = [
        ("Character", &["Row_1"]),
        ("Paragraph", &["Row_1"]),
        ("Tabs", &["Row_1"]),
        ("Property", &["Row_1"]),
        ("Prop", &["Row_1"]),
        ("User", &["Row_1"]),
        ("User", &["DiaCraftRoute"]),
        ("Hyperlink", &["Row_1"]),
        ("Actions", &["Row_1"]),
        ("Scratch", &["Row_1"]),
        ("Controls", &["Row_1"]),
    ];
    for (name, held) in cells {
        let value = if name == "Rounding" || name == "ShdwPattern" { "2" } else { "1" };
        let (lost, notes, copy) = made(&|shape| {
            Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
        });
        assert_eq!(lost, 0, "the cell {name} is no loss: {notes:?}");
        assert!(notes.is_empty(), "the cell {name} is not said: {notes:?}");
        assert_eq!(
            copy.sheet.cell(name).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()),
            held.then(|| value.to_owned()),
            "the cell {name} in the copy"
        );
    }
    for (name, rows) in sections {
        let (lost, notes, copy) = made(&|shape| Arc::make_mut(&mut shape.sheet).sections.push(section(name, rows)));
        assert_eq!(lost, 0, "the section {name} {rows:?}: {notes:?}");
        assert!(notes.is_empty(), "{notes:?}");
        let held: Vec<Option<String>> = copy
            .sheet
            .sections
            .iter()
            .filter(|g| g.name.as_str() == name)
            .flat_map(|g| g.rows.iter().map(|r| r.name.as_deref().map(str::to_owned)))
            .collect();
        assert_eq!(held, rows.iter().map(|r| Some((*r).to_owned())).collect::<Vec<_>>(), "the section {name} in the copy");
    }
}

pub(super) fn text_is_carried_whole() {
    // The text is carried whole: the markers of a run and its fields are no loss.
    let text = diacraft_doc::Text {
        parts: vec![diacraft_doc::TextPart::Cp(0), diacraft_doc::TextPart::Chars(Arc::from("hello")), diacraft_doc::TextPart::Cp(1)],
        ..Default::default()
    };
    let (lost, notes, copy) = made(&|shape| shape.text = Some(Arc::new(text.clone())));
    assert_eq!((lost, notes.is_empty()), (0, true), "the markers of a run");
    assert_eq!(copy.text.as_deref(), Some(&text), "the text, whole");
}

fn style(id: u32, text_link: Option<u32>, rows: bool, cells: &[&str]) -> Arc<diacraft_doc::Style> {
    let mut sheet = diacraft_doc::Sheet::default();
    sheet.links.text = text_link;
    if rows {
        let mut section = Section::new("Character", None);
        let mut row = Row { ix: Some(0), ..Row::default() };
        row.cells.insert(CellName::new("Size"), Cell::constant(Value::from_text("0.125")));
        section.rows.push(Arc::new(row));
        sheet.sections.push(Arc::new(section));
    }
    for c in cells {
        sheet.cells.insert(CellName::new(c), Cell::constant(Value::from_text("1")));
    }
    Arc::new(diacraft_doc::Style { id, sheet: Arc::new(sheet), ..diacraft_doc::Style::default() })
}

/// The copy of a new shape whose text links to the style sheet `link`, itself or (`master`) through its master's shape, in a drawing with `styles`, and that nothing of it is said to be lost.
fn given(styles: Vec<Arc<diacraft_doc::Style>>, link: Option<u32>, master: bool) -> Shape {
    let (mut s, dir) = opened(1);
    let made = s.execute("shape.drop", &json!({ "master": "rectangle", "page": 0, "x": 4.0, "y": 2.0 })).unwrap();
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    s.edit("Test edit", |doc: &mut Document| {
        for st in styles {
            doc.styles.push(st);
        }
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let at = page.shapes.iter().position(|x| x.id == id).unwrap();
        let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
        if !master {
            Arc::make_mut(&mut shape.sheet).links.text = link;
        }
        // The shape of the master holds no size of its own, which would come before the style sheet's, and holds the link when the shape does not, as a stencil master's does.
        let m = shape.master.unwrap();
        let masters: Vec<Arc<Master>> = doc.masters.iter().cloned().collect();
        let mut changed = Vec::new();
        for mut one in masters {
            if one.id == m {
                let inner = Arc::make_mut(&mut one);
                if let Some(top) = inner.shapes.get(0).cloned() {
                    let mut top = Shape::clone(&top);
                    let sheet = Arc::make_mut(&mut top.sheet);
                    sheet.sections.retain(|section| section.name.as_str() != "Character");
                    if master {
                        sheet.links.text = link;
                    }
                    let mut list: Vec<Arc<Shape>> = vec![Arc::new(top)];
                    list.extend(inner.shapes.iter().skip(1).cloned());
                    inner.shapes = diacraft_doc::ShapeList::from_vec(list);
                }
            }
            changed.push(one);
        }
        doc.masters = diacraft_doc::SharedVec::from_vec(changed);
        Ok(())
    })
    .unwrap();
    let flat = flat_of(&s, &Flattened::default()).0.unwrap();
    let _ = std::fs::remove_dir_all(dir);
    assert_eq!((flat.made.lost(0, id), flat.notes), (Some(0), Vec::new()));
    let copy = flat.doc.as_ref().unwrap().pages.get(0).unwrap().shapes.iter().find(|x| x.id == id).unwrap().clone();
    Shape::clone(&copy)
}

/// The value of the cell `name` in the row 0 of `section` of the copy.
fn row_cell<'s>(copy: &'s Shape, section: &str, name: &str) -> Option<&'s str> {
    let section = copy.sheet.sections.iter().find(|held| held.name.as_str() == section)?;
    section.row(&RowKey::Ix(0))?.cells.get(name)?.value.as_ref().map(Value::text)
}

pub(super) fn the_rows_of_a_text_style_are_the_copys() {
    // The link is the shape's own, its master's, or leads to the style through another that is based on it.
    for (styles, master) in [
        (vec![style(7, None, true, &[])], false),
        (vec![style(7, None, true, &[])], true),
        (vec![style(7, Some(8), false, &[]), style(8, None, true, &[])], false),
    ] {
        let what = format!("{styles:?} {master}");
        let copy = given(styles, Some(7), master);
        assert_eq!(row_cell(&copy, "Character", "Size"), Some("0.125"), "{what}");
    }
}

pub(super) fn a_cell_of_a_text_style_that_qualifies_the_text_is_the_copys() {
    for cell in ["TextBkgnd", "TextDirection"] {
        let copy = given(vec![style(7, None, false, &[cell])], Some(7), false);
        assert_eq!(copy.sheet.cell(cell).and_then(|c| c.value.as_ref()).map(Value::text), Some("1"), "{cell}");
    }
}

pub(super) fn no_rows_no_style_no_link_and_the_root_style_give_nothing() {
    // A style with no rows, a link that names no style, no link, the root style, whose rows every shape reads, and a chain of links that goes round with no row on it.
    let ring = vec![style(7, Some(8), false, &[]), style(8, Some(7), false, &[])];
    for (styles, link) in
        [(vec![style(7, None, false, &[])], Some(7)), (Vec::new(), Some(99)), (Vec::new(), None), (Vec::new(), Some(0)), (ring, Some(7))]
    {
        let copy = given(styles, link, false);
        assert_eq!(row_cell(&copy, "Character", "Size"), None, "{link:?}");
    }
}

pub(super) fn only_sections_that_format_text_are_given() {
    let section_style = |id: u32, name: &str, cell: &str| {
        let mut sheet = diacraft_doc::Sheet::default();
        let mut section = Section::new(name, None);
        let mut row = Row { ix: Some(0), ..Row::default() };
        row.cells.insert(CellName::new(cell), Cell::constant(Value::from_text("1")));
        section.rows.push(Arc::new(row));
        sheet.sections.push(Arc::new(section));
        Arc::new(diacraft_doc::Style { id, sheet: Arc::new(sheet), ..diacraft_doc::Style::default() })
    };
    // (The last is a cell nobody lists among those of a run, which no shape takes from a style sheet.)
    for (name, cell, held) in [
        ("User", "Value", None),
        ("Scratch", "A", None),
        ("Character", "Size", Some("1")),
        ("Paragraph", "IndFirst", Some("1")),
        ("Tabs", "Position0", Some("1")),
        ("Character", "Value", None),
    ] {
        assert_eq!(row_cell(&given(vec![section_style(7, name, cell)], Some(7), false), name, cell), held, "{name}.{cell}");
    }
}
