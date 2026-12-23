use super::*;
use diacraft_doc::{CellName, Owner, ShapeList, ShapeType, Text, TextPart};
use proptest::prelude::*;
use std::sync::Arc;

/// A drawing whose position `orgchart.position` is turned into a Compact-like group: a card, a bar, the title and the name, each a member with its part.
fn compact() -> (diacraft_doc::Document, u32, [u32; 4]) {
    let mut doc = diacraft_doc::Document::new_blank();
    let spec = crate::stencil::find_master("orgchart.position").unwrap();
    let id = draw::drop_shape(&mut doc, 1, spec, 4.0, 5.0).unwrap().id;
    let members = [id + 1, id + 2, id + 3, id + 4];
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    // The master's shape is the group too, with a member for each of the instance's, as a group master is.
    let master = doc.shape(&at).unwrap().master.unwrap();
    let m = doc.masters.iter().position(|m| m.id == master).unwrap();
    let master = Arc::make_mut(doc.masters.get_mut(m).unwrap());
    let base = Arc::make_mut(master.shapes.get_mut(0).unwrap());
    let first = base.id + 1;
    base.kind = ShapeType::Group;
    base.children = ShapeList::from_vec((0..4).map(|k| Arc::new(diacraft_doc::Shape::new(first + k))).collect());
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let group = Arc::make_mut(page.shapes.get_mut(at.path[0] as usize).unwrap());
    group.kind = ShapeType::Group;
    let mut list = Vec::new();
    for (k, (member, part)) in members.iter().zip(["look", "look", "title", "name"]).enumerate() {
        let mut shape = diacraft_doc::Shape::new(*member);
        shape.master_shape = Some(first + u32::try_from(k).unwrap());
        shape.kind = ShapeType::Shape;
        let sheet = Arc::make_mut(&mut shape.sheet);
        for (cell, value) in [("PinX", "0.5"), ("PinY", "0.25"), ("Width", "0.4"), ("Height", "0.2")] {
            sheet.cells.insert(CellName::new(cell), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(value)).with_unit("IN"));
        }
        let mut user = diacraft_doc::Section::new("User", None);
        let mut row = diacraft_doc::Row { name: Some(Arc::from(org_group::PART_ROW)), ..diacraft_doc::Row::default() };
        row.cells.insert(CellName::new("Value"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(part)).with_unit("STR"));
        user.rows.push(Arc::new(row));
        sheet.sections.push(Arc::new(user));
        if part != "look" {
            shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(part))], ..Text::default() }));
        }
        list.push(Arc::new(shape));
    }
    group.children = ShapeList::from_vec(list);
    (doc, id, members)
}

fn table(name: &str) -> Table {
    Table {
        headers: vec!["Employee".into(), "Supervisor".into(), "Role".into()],
        rows: vec![vec![Cell::Text(name.into()), Cell::Blank, Cell::Text("Chief Engineer".into())]],
        blank_formulas: 0,
    }
}

fn words(doc: &diacraft_doc::Document, id: u32) -> String {
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    doc.shape(&at)
        .unwrap()
        .text
        .as_ref()
        .unwrap()
        .parts
        .iter()
        .map(|p| if let TextPart::Chars(c) = p { c.to_string() } else { String::new() })
        .collect()
}

#[test]
fn a_compact_position_gets_its_name_and_title_on_its_members_beside_the_groups_data() {
    let (mut doc, id, members) = compact();
    let map = Mapping { identifier: 0, reports_to: 1, name: 0, title: Some(2), properties: vec![] };
    write_fields(&mut doc, 1, id, &table("Ada Lovelace"), &map, 0).unwrap();
    assert_eq!((words(&doc, members[3]), words(&doc, members[2])), ("Ada Lovelace".to_owned(), "Chief Engineer".to_owned()));
    let data = shapedata::read_fields(&doc, 1, id).unwrap();
    assert!(data.fields.iter().any(|f| f.row == "Name" && f.value == "Ada Lovelace"), "the group holds the data");
    // Written again, the members take the new words.
    write_fields(&mut doc, 1, id, &table("Grace Hopper"), &map, 0).unwrap();
    assert_eq!(words(&doc, members[3]), "Grace Hopper");
}

/// A drawing whose position `orgchart.position` is turned into Belt's pattern: the group's text the field `Prop.Title` (its own `Field` row 0), a
/// band holding the `name` member whose text is the field `Sheet.<group>!Prop.Name`, and a direct frame.
fn belt() -> (diacraft_doc::Document, u32, u32) {
    let (mut doc, id, members) = compact();
    let field = |formula: &str| {
        let mut fields = diacraft_doc::Section::new("Field", None);
        let mut row = diacraft_doc::Row { ix: Some(0), ..diacraft_doc::Row::default() };
        row.cells
            .insert(CellName::new("Value"), diacraft_doc::Cell::with_formula(formula, Some(diacraft_doc::Value::from_text("x"))).with_unit("STR"));
        fields.rows.push(Arc::new(row));
        Arc::new(fields)
    };
    let fld = || Some(Arc::new(Text { parts: vec![TextPart::Cp(0), TextPart::Fld { ix: 0, text: Arc::from("x") }], ..Text::default() }));
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let group = Arc::make_mut(page.shapes.get_mut(at.path[0] as usize).unwrap());
    Arc::make_mut(&mut group.sheet).sections.push(field("Prop.Title"));
    group.text = fld();
    // Compact's title member goes (the title is the group's own); its name member moves into the band, its first member.
    let mut name = (*group.children.get(3).unwrap().clone()).clone();
    Arc::make_mut(&mut name.sheet).sections.push(field(&format!("Sheet.{id}!Prop.Name")));
    name.text = fld();
    let mut band = (*group.children.get(0).unwrap().clone()).clone();
    band.kind = ShapeType::Group;
    band.children = ShapeList::from_vec(vec![Arc::new(name)]);
    let frame = (*group.children.get(1).unwrap().clone()).clone();
    group.children = ShapeList::from_vec(vec![Arc::new(band), Arc::new(frame)]);
    (doc, id, members[3])
}

fn holds_field(doc: &diacraft_doc::Document, id: u32) -> bool {
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    doc.shape(&at)
        .unwrap()
        .text
        .as_ref()
        .is_some_and(|t| t.parts.iter().any(|p| matches!(p, TextPart::Fld { .. })) && !t.parts.iter().any(|p| matches!(p, TextPart::Chars(_))))
}

#[test]
fn a_home_that_shows_its_word_by_a_field_gets_no_plain_text_and_the_shared_title_is_found_by_its_formula() {
    let (mut doc, id, name) = belt();
    let map = Mapping { identifier: 0, reports_to: 1, name: 0, title: Some(2), properties: vec![] };
    write_fields(&mut doc, 1, id, &table("Ada Lovelace"), &map, 0).unwrap();
    assert!(holds_field(&doc, name) && holds_field(&doc, id), "the name's and the title's fields stay");
    let data = shapedata::read_fields(&doc, 1, id).unwrap();
    assert!(data.fields.iter().any(|f| f.row == "Name" && f.value == "Ada Lovelace"));
    // One column for both lines: the title's field, found by its formula on the group, reads the name.
    let shared = Mapping { identifier: 0, reports_to: 1, name: 0, title: Some(0), properties: vec![] };
    write_fields(&mut doc, 1, id, &table("Grace Hopper"), &shared, 0).unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let formula = diacraft_doc::Resolver::new(&doc)
        .resolve(&diacraft_doc::SheetRef::Shape(at), &diacraft_doc::CellAddr::in_row("Field", None, diacraft_doc::RowKey::Ix(0), "Value"))
        .and_then(|r| r.formula.cell.and_then(|c| c.formula.text().map(str::to_owned)));
    assert_eq!(formula.as_deref().map(|f| f.trim_start_matches('=')), Some("Prop.Name"), "{formula:?}");
    assert!(holds_field(&doc, name));
}

#[test]
fn a_name_longer_than_a_card_holds_is_refused_in_words() {
    let (mut doc, id, _) = compact();
    let map = Mapping { identifier: 0, reports_to: 1, name: 0, title: None, properties: vec![] };
    let err = write_fields(&mut doc, 1, id, &table(&"n".repeat(MAX_MEMBER_WORDS + 1)), &map, 0).unwrap_err().to_string();
    assert!(err.contains("512"), "{err}");
}

/// A table of `people` employees, five to a manager, the first at the head.
fn staff(people: u32) -> Table {
    let key = |n: u32| Cell::Text(format!("P{n}").into());
    Table {
        headers: vec!["Identifier".into(), "Reports To".into(), "Name".into()],
        rows: (0..people)
            .map(|n| vec![key(n), if n == 0 { Cell::Blank } else { key((n - 1) / 5) }, Cell::Text(format!("Person {n}").into())])
            .collect(),
        blank_formulas: 0,
    }
}

#[test]
fn an_import_reads_the_chart_as_often_for_forty_employees_as_for_ten() {
    let reads = |people: u32| {
        let mut s = crate::Session::isolated();
        s.execute("file.new", &serde_json::json!({"template": "organization_chart"})).unwrap();
        let table = staff(people);
        let map = Mapping { identifier: 0, reports_to: 1, name: 2, title: None, properties: vec![] };
        let plan = forest(&table, &map).unwrap();
        let base = s.document().unwrap().first_foreground_page().unwrap().id;
        crate::tally::draw::reset();
        let answer = place_chart(&mut s, base, true, &map, &table, &plan).unwrap();
        assert_eq!(answer["links"], serde_json::json!(people - 1));
        crate::tally::draw::positions_read()
    };
    assert_eq!(reads(40), reads(10), "the chart is read for the command, not for each person in it");
}

proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig { failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))), ..proptest::prelude::ProptestConfig::default() })]
    #[test]
    fn org_import_places_every_row_with_a_terminating_manager_chain_once(
        parents in prop::collection::vec(0u8..24,1..20)
    ) {
        let table = Table {
            headers: vec!["Employee".into(), "Supervisor".into()],
            rows: parents.iter().enumerate().map(|(i,&p)| {
                let supervisor = if p == 0 { Cell::Blank } else { Cell::Number(f64::from(p)) };
                vec![Cell::Number(f64::from(u32::try_from(i+1).unwrap())),supervisor]
            }).collect(),
            blank_formulas: 0,
        };
        let map = Mapping { identifier:0, reports_to:1, name:0, title:None, properties:vec![] };
        let plan = forest(&table,&map).map_err(|e|TestCaseError::fail(e.to_string()))?;
        let mut placed = HashSet::new();
        for branch in plan.branches {
            let mut managers = HashSet::new();
            for row in branch {
                prop_assert!(placed.insert(row));
                if let Some(parent) = plan.managers[row] {
                    prop_assert!(managers.contains(&parent));
                }
                managers.insert(row);
            }
        }
        for row in 0..parents.len() {
            let mut seen = HashSet::new();
            let mut at = row;
            let cyclic = loop {
                if !seen.insert(at) {break true;}
                let Some(&p) = parents.get(at) else {break false};
                let Some(next) = usize::from(p).checked_sub(1) else {break false};
                at = next;
            };
            prop_assert_eq!(placed.contains(&row),!cyclic);
        }
    }
}
