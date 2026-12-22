//! Org chart positions as real groups (`docs/commands/diagrams.md`, "The Organization Chart").
//!
//! The fixtures make a position master: [`group_position`] is a group of two members, a `look` and a `frame`, with the marker,
//! the five data rows, the two fields of its text, `DisplayMode` 1 and `SelectMode` 1, made from a dropped `orgchart.position` whose master is turned into the group; and
//! [`compact_position`] is a group of four members whose third and fourth hold the title and the name, as Compact's do. The engine's tests and the `.odg` tests add their cases
//! here on the same fixtures. The reference's own positions ([`reference_group`]) carry `User.msvReplaceClass` and `User.ShapeType`, or Compact's
//! `User.msvShapeCategories`, and no marker.

use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellName, Document, ForeignData, FormulaSlot, Lookup, Master, Media, Owner, Resolver, Row, RowKey, Section, Shape, ShapeList,
    ShapeRef, ShapeType, Sheet, SheetRef, Text, TextPart, Value,
};
use diacraft_engine::Session;
use diacraft_engine::draw::Problem;
use diacraft_engine::draw::relayout::org;
use diacraft_engine::draw::relayout::org_group::{self, Form, MAX_MEMBERS, MAX_PART_SHAPES, PART_ROW, Part};
use serde_json::json;

use crate::draw::shapes::edit::{doc, id_of};
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run, snapshot};

/// A drawing of the six 0.2.5 single-shape positions (the old-six fixture).
const OLD_SIX: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../integration-tests/crates/engine/it/draw/relayout/org_families/old-six.diacraft");

/// The cells a family writes on a card that are compared between a group position and a single one.
const COMPARED: [&str; 12] = [
    "FillPattern",
    "FillForegnd",
    "FillBkgnd",
    "LinePattern",
    "LineColor",
    "ShdwPattern",
    "VerticalAlign",
    "TxtPinX",
    "TxtPinY",
    "TxtWidth",
    "TxtHeight",
    "Rounding",
];

/// The card of [`belt_position`], 1.625 by 0.875 inches, and its group's text block with the picture shown.
const CARD: (f64, f64) = (1.625, 0.875);

// ---- the fixtures of DiaCraft's own position groups ----------------------------------------------------------------------

/// A position group of the session's drawing, and the `ID`s of its members in their order.
pub(crate) struct Fixture {
    pub s: Session,
    pub group: u32,
    pub members: Vec<u32>,
}

/// A position group of Belt's pattern and the `ID`s of its shapes.
pub(crate) struct Belt {
    pub s: Session,
    pub group: u32,
    pub band: u32,
    pub name: u32,
    pub frame: u32,
}

// ---- building shapes -------------------------------------------------------------------------------------------------------

/// A cell that holds a string.
fn string(text: &str) -> Cell {
    Cell::constant(Value::from_text(text)).with_unit("STR")
}

/// A cell that holds a number with no unit.
fn number(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

/// Puts the rows into the sheet's `User` section, which is made when the sheet has none: a second `User` section would never be read.
fn add_user(sheet: &mut Sheet, rows: &[(&str, Cell)]) {
    let at = sheet.sections.iter().position(|s| s.name.as_str() == "User" && s.ix.is_none());
    let section = match at {
        Some(at) => Arc::make_mut(&mut sheet.sections[at]),
        None => {
            sheet.sections.push(Arc::new(Section::new("User", None)));
            let last = sheet.sections.len() - 1;
            Arc::make_mut(&mut sheet.sections[last])
        }
    };
    for (name, cell) in rows {
        let mut row = Row { name: Some(Arc::from(*name)), ..Row::default() };
        row.cells.insert(CellName::new("Value"), cell.clone());
        section.rows.push(Arc::new(row));
    }
}

/// Sets cells of the sheet's own, in inches.
fn put_cells(sheet: &mut Sheet, cells: &[(&str, f64)]) {
    for (name, value) in cells {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(&value.to_string())).with_unit("IN"));
    }
}

/// A shape `w` by `h` with its pin at its middle, at (`x`, `y`) of its parent.
fn boxed(id: u32, x: f64, y: f64, w: f64, h: f64) -> Shape {
    let mut shape = Shape::new(id);
    shape.kind = ShapeType::Shape;
    put_cells(Arc::make_mut(&mut shape.sheet), &[("PinX", x), ("PinY", y), ("Width", w), ("Height", h), ("LocPinX", w / 2.0), ("LocPinY", h / 2.0)]);
    shape
}

/// A member of a position group, with its part row when `part` is given.
fn member(id: u32, part: Option<&str>) -> Shape {
    let mut m = boxed(id, 0.5, 0.25, 0.4, 0.2);
    if let Some(part) = part {
        add_user(Arc::make_mut(&mut m.sheet), &[(PART_ROW, string(part))]);
    }
    m
}

/// A picture to put into `ForeignData`.
fn picture() -> Arc<ForeignData> {
    let media = Media { part: Arc::from("/media/image1.png"), content_type: Arc::from("image/png"), bytes: Arc::from(&b"\x89PNG\r\n\x1a\n"[..]) };
    Arc::new(ForeignData { picture: Some(Arc::new(media)), ..ForeignData::default() })
}

fn with_text(mut shape: Shape, words: &str) -> Shape {
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(words))], ..Text::default() }));
    shape
}

/// A group at the top of a page, 2 by 1 at (`x`, `y`), with `members` and these user rows of its own.
fn group(id: u32, x: f64, y: f64, members: Vec<Shape>, rows: &[(&str, Cell)]) -> Shape {
    let mut g = boxed(id, x, y, 2.0, 1.0);
    g.kind = ShapeType::Group;
    g.children = ShapeList::from_vec(members.into_iter().map(Arc::new).collect());
    add_user(Arc::make_mut(&mut g.sheet), rows);
    g
}

/// The reference's own position: a group of two plain members holding the reference's pair, `User.msvReplaceClass` "visOrgChart" and `User.ShapeType` `code`.
fn reference_group(id: u32, x: f64, y: f64, code: &str) -> Shape {
    group(
        id,
        x,
        y,
        vec![member(id * 10 + 1, None), member(id * 10 + 2, None)],
        &[("msvReplaceClass", string("visOrgChart")), ("ShapeType", number(code))],
    )
}

/// The reference's Compact card: a group of four plain members holding `User.msvShapeCategories` "OrgChart".
fn compact_card(id: u32, x: f64, y: f64) -> Shape {
    let members = (1..=4).map(|k| member(id * 10 + k, None)).collect();
    group(id, x, y, members, &[("msvShapeCategories", string("OrgChart"))])
}

/// A drawing whose page 1 holds `shapes` at its top, and these masters.
fn page_of(shapes: Vec<Shape>, masters: Vec<Master>) -> Document {
    let mut d = Document::new_blank();
    for m in masters {
        d.add_master(m).unwrap();
    }
    let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
    page.shapes = ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect());
    d
}

fn top(at: u32) -> ShapeRef {
    ShapeRef::top(Owner::Page(1), at)
}

fn kinds(d: &Document) -> Vec<(u32, String)> {
    org::positions(d, 1).unwrap().into_iter().map(|p| (p.id, p.kind)).collect()
}

/// The highest `ID` of page 1, nested shapes counted.
fn highest(d: &Document) -> u32 {
    let mut most = 0;
    let mut stack: Vec<&Arc<Shape>> = d.page(1).unwrap().shapes.iter().collect();
    while let Some(s) = stack.pop() {
        most = most.max(s.id);
        stack.extend(s.children.iter());
    }
    most
}

/// Drops `orgchart.position` and turns it, and its master, into a group of members with these parts (`None`: no part row): the master's members hold the part
/// rows, and so do the instance's own members (the drop copies them). The group keeps the marker of its own, the five data rows, the text with its two fields,
/// and takes `DisplayMode` 1 and `SelectMode` 1. A member's words (`Some`) are its own text.
fn position_group(parts: &[(Option<&str>, Option<&str>)]) -> Fixture {
    let mut s = blank_session();
    let group = id_of(&run(&mut s, "shape.drop", json!({"master": "orgchart.position", "page": 1, "x": 4.0, "y": 5.0})));
    let first = highest(doc(&s)) + 1;
    let members: Vec<u32> = (0..parts.len()).map(|k| first + u32::try_from(k).unwrap()).collect();
    let made = members.clone();
    s.edit("test: a position group", move |d| {
        let at = d.find_shape(Owner::Page(1), group).unwrap();
        let master = d.shape(&at).unwrap().master.unwrap();
        let m = d.masters.iter().position(|m| m.id == master).unwrap();
        let master = Arc::make_mut(d.masters.get_mut(m).unwrap());
        let shape = Arc::make_mut(master.shapes.get_mut(0).unwrap());
        let base = shape.id + 1;
        let mut in_master = Vec::new();
        for (k, (part, words)) in parts.iter().enumerate() {
            let mut one = member(base + u32::try_from(k).unwrap(), *part);
            if let Some(words) = words {
                one = with_text(one, words);
            }
            in_master.push(Arc::new(one));
        }
        shape.kind = ShapeType::Group;
        shape.children = ShapeList::from_vec(in_master);
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        let instance = Arc::make_mut(page.shapes.get_mut(usize::try_from(at.path[0]).unwrap()).unwrap());
        instance.kind = ShapeType::Group;
        let sheet = Arc::make_mut(&mut instance.sheet);
        sheet.cells.insert(CellName::new("DisplayMode"), number("1"));
        sheet.cells.insert(CellName::new("SelectMode"), number("1"));
        let mut own = Vec::new();
        for (k, ((part, words), id)) in parts.iter().zip(&made).enumerate() {
            let mut one = member(*id, *part);
            one.master_shape = Some(base + u32::try_from(k).unwrap());
            if let Some(words) = words {
                one = with_text(one, words);
            }
            own.push(Arc::new(one));
        }
        instance.children = ShapeList::from_vec(own);
        Ok(())
    })
    .unwrap();
    Fixture { s, group, members }
}

/// The synthetic position master: a group of a `look` and a `frame` (Outline's members).
pub(crate) fn group_position() -> Fixture {
    position_group(&[(Some("look"), None), (Some("frame"), None)])
}

/// A Compact-like position: a card, a bar, the title and the name, each a member, the words the members' own.
pub(crate) fn compact_position() -> Fixture {
    position_group(&[(Some("look"), None), (Some("look"), None), (Some("title"), Some("Position")), (Some("name"), Some("Name"))])
}

fn at_of(d: &Document, id: u32) -> ShapeRef {
    d.find_shape(Owner::Page(1), id).unwrap()
}

// ----: what a position is --------------------------------------------------------------------------------------

#[test]
fn the_fixtures_are_sound_positions() {
    let mut f = group_position();
    check_session(&f.s).unwrap();
    let data = run(&mut f.s, "shapedata.list", json!({"id": f.group}));
    assert_eq!(data["fields"].as_array().unwrap().len(), 5, "the five data rows: {data}");
    let d = doc(&f.s);
    assert_eq!(kinds(d), [(f.group, "Position".to_owned())], "the marker on the group makes it a position");
    let g = d.shape(&at_of(d, f.group)).unwrap();
    assert_eq!((g.kind.clone(), g.children.len()), (ShapeType::Group, 2));
    let text = g.text.as_ref().expect("the group holds its own text");
    // The group's own text holds the title field only; the name is the `name` member's.
    assert_eq!(text.parts.iter().filter(|p| matches!(p, TextPart::Fld { .. })).count(), 1, "the title field");
    let c = compact_position();
    check_session(&c.s).unwrap();
    assert_eq!(kinds(doc(&c.s)), [(c.group, "Position".to_owned())]);
}

#[test]
fn the_reference_pair_makes_a_position_of_the_kind_its_code_names() {
    let shapes = (0..=6).map(|code| reference_group(10 + code, 1.0 + f64::from(code) * 3.0, 5.0, &code.to_string())).collect();
    let d = page_of(shapes, Vec::new());
    let want = ["Executive", "Manager", "Position", "Consultant", "Vacancy", "Assistant", "Staff"];
    assert_eq!(kinds(&d), (10..=16).zip(want).map(|(id, k)| (id, k.to_owned())).collect::<Vec<_>>());
}

#[test]
fn a_code_past_the_table_is_a_position_and_one_that_is_no_whole_number_is_none() {
    let d = page_of(
        vec![
            reference_group(10, 2.0, 5.0, "9"),
            reference_group(11, 6.0, 5.0, "-1"),
            reference_group(12, 9.0, 5.0, "2.5"),
            reference_group(13, 12.0, 5.0, "two"),
        ],
        Vec::new(),
    );
    assert_eq!(
        kinds(&d),
        [(10, "Position".to_owned()), (11, "Position".to_owned())],
        "ShapeType 9 and -1 are positions; 2.5 and text are no whole number"
    );
}

#[test]
fn the_pair_needs_both_rows_and_the_class_of_the_org_chart() {
    let other_class = group(20, 2.0, 5.0, vec![member(201, None)], &[("msvReplaceClass", string("visFlowchart")), ("ShapeType", number("1"))]);
    let no_code = group(21, 5.0, 5.0, vec![member(211, None)], &[("msvReplaceClass", string("visOrgChart"))]);
    let no_class = group(22, 8.0, 5.0, vec![member(221, None)], &[("ShapeType", number("1"))]);
    let d = page_of(vec![other_class, no_code, no_class], Vec::new());
    assert!(kinds(&d).is_empty(), "{:?}", kinds(&d));
}

#[test]
fn a_single_shape_with_the_pair_is_a_position_too() {
    let mut one = boxed(30, 2.0, 5.0, 2.0, 1.0);
    add_user(Arc::make_mut(&mut one.sheet), &[("msvReplaceClass", string("visOrgChart")), ("ShapeType", number("1"))]);
    assert_eq!(kinds(&page_of(vec![one], Vec::new())), [(30, "Manager".to_owned())]);
}

#[test]
fn an_instance_inherits_the_pair_and_the_category_from_its_master() {
    let manager = Master { id: 50, shapes: ShapeList::from_vec(vec![Arc::new(reference_group(1, 1.0, 0.5, "1"))]), ..Master::default() };
    let card = Master { id: 51, shapes: ShapeList::from_vec(vec![Arc::new(compact_card(1, 1.0, 0.5))]), ..Master::default() };
    let mut a = group(40, 2.0, 5.0, vec![member(401, None)], &[]);
    a.master = Some(50);
    let mut b = group(41, 6.0, 5.0, vec![member(411, None)], &[]);
    b.master = Some(51);
    // The instance's own code wins over its master's.
    let mut c = group(42, 9.0, 5.0, vec![member(421, None)], &[("ShapeType", number("4"))]);
    c.master = Some(50);
    let d = page_of(vec![a, b, c], vec![manager, card]);
    assert_eq!(kinds(&d), [(40, "Manager".to_owned()), (41, "Position".to_owned()), (42, "Vacancy".to_owned())]);
}

#[test]
fn compacts_card_is_a_group_with_the_org_chart_category() {
    // 3: a group holding `User.msvShapeCategories` "OrgChart" is a position of kind Position; a shape that is no group, or another category, is not.
    let mut flat = boxed(61, 6.0, 5.0, 2.0, 1.0);
    add_user(Arc::make_mut(&mut flat.sheet), &[("msvShapeCategories", string("OrgChart"))]);
    let other = group(62, 9.0, 5.0, vec![member(621, None)], &[("msvShapeCategories", string("Flowchart"))]);
    let d = page_of(vec![compact_card(60, 2.0, 5.0), flat, other], Vec::new());
    assert_eq!(kinds(&d), [(60, "Position".to_owned())]);
}

#[test]
fn the_marker_wins_over_the_reference_rows() {
    let mut g = reference_group(70, 2.0, 5.0, "4");
    add_user(Arc::make_mut(&mut g.sheet), &[("DiaCraftOrgPosition", string("Executive"))]);
    assert_eq!(kinds(&page_of(vec![g], Vec::new())), [(70, "Executive".to_owned())]);
}

#[test]
fn a_marker_on_a_member_alone_makes_no_position() {
    // A member never is a position, whatever it holds.
    let mut marked = member(801, Some("frame"));
    add_user(
        Arc::make_mut(&mut marked.sheet),
        &[("DiaCraftOrgPosition", string("Manager")), ("msvReplaceClass", string("visOrgChart")), ("ShapeType", number("1"))],
    );
    let plain = group(80, 2.0, 5.0, vec![marked, member(802, None)], &[]);
    let d = page_of(vec![plain], Vec::new());
    assert!(kinds(&d).is_empty());
    assert_eq!(org::summary(&d, 1_000, false), (Vec::new(), 0, true));
    let refused = org_group::position_of(&d, 1, 801).unwrap_err();
    assert!(refused.message.contains("801") && refused.message.contains("not a position"), "{}", refused.message);
}

#[test]
fn the_summary_counts_the_reference_positions() {
    let d = page_of(vec![reference_group(10, 2.0, 5.0, "0"), compact_card(11, 6.0, 5.0), boxed(12, 9.0, 5.0, 1.0, 1.0)], Vec::new());
    assert_eq!(org::summary(&d, 1_000, false), (vec![(1, 2)], 2, true));
}

#[test]
fn a_reference_position_dropped_onto_another_becomes_its_report() {
    // Through `is_new_position`: the shape just dropped (the last of the page's list) is a reference position.
    let mut d = page_of(vec![reference_group(10, 4.0, 8.0, "0"), reference_group(11, 4.0, 8.0, "2")], Vec::new());
    let (done, words) = org::on_drop(&mut d, 1, 11, (4.0, 8.0), 112);
    assert_eq!(words, None);
    let done = done.expect("the drop links the new position to the one under it");
    assert_eq!(done.manager, 10);
    assert_eq!(org::chart(&d, 1).unwrap().links.len(), 1);
}

#[test]
fn the_org_chart_tab_sees_a_reference_chart() {
    let mut s = blank_session();
    s.edit("test: a reference chart", |d| {
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        page.shapes = ShapeList::from_vec(vec![Arc::new(reference_group(900, 3.0, 5.0, "0")), Arc::new(compact_card(901, 7.0, 5.0))]);
        Ok(())
    })
    .unwrap();
    let info = run(&mut s, "orgchart.info", json!({}));
    assert_eq!((info["positions"].as_u64(), info["document_positions"].as_u64()), (Some(2), Some(2)), "{info}");
}

// ----: the two forms ------------------------------------------------------------------------------------------------

#[test]
fn the_form_is_read_from_the_structure() {
    for (s, single) in single_forms() {
        assert_eq!(org_group::form(doc(&s), &at_of(doc(&s), single)), Form::Single, "a 0.2.5 position");
    }
    let f = group_position();
    assert_eq!(org_group::form(doc(&f.s), &at_of(doc(&f.s), f.group)), Form::Group);
    let empty = group(10, 2.0, 5.0, Vec::new(), &[("DiaCraftOrgPosition", string("Manager"))]);
    let d = page_of(vec![empty], Vec::new());
    assert_eq!(org_group::form(&d, &top(0)), Form::Single, "a group with no members is the single form");
    assert_eq!(kinds(&d), [(10, "Manager".to_owned())], "and still a position");
    assert_eq!(org_group::form(&d, &top(5)), Form::Single, "no shape there");
}

// ----: the parts --------------------------------------------------------------------------------------------------

#[test]
fn the_parts_of_the_fixture_are_a_look_and_a_frame() {
    let f = group_position();
    let d = doc(&f.s);
    let at = at_of(d, f.group);
    let parts = org_group::parts(d, &at);
    assert_eq!(parts.count, 2);
    assert_eq!(parts.members.iter().map(|m| (m.id, m.part)).collect::<Vec<_>>(), [(f.members[0], Part::Look), (f.members[1], Part::Frame)]);
    let frame = parts.frame().unwrap();
    assert_eq!((frame.id, frame.at.clone()), (f.members[1], at.child(1)));
    assert_eq!(parts.looks().map(|m| m.id).collect::<Vec<_>>(), [f.members[0]]);
    assert!(parts.name().is_none() && parts.title().is_none() && !parts.is_capped());
}

#[test]
fn the_parts_of_compact_are_two_looks_a_title_and_a_name() {
    let c = compact_position();
    let d = doc(&c.s);
    let parts = org_group::parts(d, &at_of(d, c.group));
    assert_eq!(parts.members.iter().map(|m| m.part).collect::<Vec<_>>(), [Part::Look, Part::Look, Part::Title, Part::Name]);
    assert_eq!((parts.title().unwrap().id, parts.name().unwrap().id), (c.members[2], c.members[3]));
    assert!(parts.frame().is_none(), "Compact has no picture frame");
}

#[test]
fn a_member_reads_its_part_through_its_master_member() {
    let f = group_position();
    let mut s = f.s;
    let look = f.members[0];
    crate::draw::shapeops::shapeops_cases::edit_shape(&mut s, look, |m| Arc::make_mut(&mut m.sheet).sections.retain(|s| s.name.as_str() != "User"));
    crate::draw::shapeops::shapeops_cases::edit_shape(&mut s, f.members[1], |m| {
        Arc::make_mut(&mut m.sheet).sections.retain(|s| s.name.as_str() != "User")
    });
    let d = doc(&s);
    let parts = org_group::parts(d, &at_of(d, f.group));
    assert_eq!(parts.members.iter().map(|m| m.part).collect::<Vec<_>>(), [Part::Look, Part::Frame], "the master's members hold the rows");
}

#[test]
fn with_no_frame_row_the_first_member_holding_a_picture_is_the_frame() {
    let mut pictured = member(103, None);
    pictured.foreign = Some(picture());
    let mut second = member(104, None);
    second.foreign = Some(picture());
    let g = group(10, 2.0, 5.0, vec![member(101, None), member(102, Some("look")), pictured, second], &[]);
    let d = page_of(vec![g], Vec::new());
    let parts = org_group::parts(&d, &top(0));
    assert_eq!(
        parts.members.iter().map(|m| (m.id, m.part)).collect::<Vec<_>>(),
        [(101, Part::Look), (102, Part::Look), (103, Part::Frame), (104, Part::Look)]
    );
    // With a frame row, a member with a picture is drawing only.
    let mut pictured = member(203, None);
    pictured.foreign = Some(picture());
    let g = group(20, 2.0, 5.0, vec![pictured, member(204, Some("frame"))], &[]);
    let d = page_of(vec![g], Vec::new());
    assert_eq!(org_group::parts(&d, &top(0)).frame().map(|m| m.id), Some(204));
}

#[test]
fn a_second_part_and_an_unknown_one_are_looks() {
    let long = "frame".to_owned() + &" ".repeat(40);
    let g = group(
        10,
        2.0,
        5.0,
        vec![
            member(101, Some("frame")),
            member(102, Some("frame")),
            member(103, Some("name")),
            member(104, Some("name")),
            member(105, Some("title")),
            member(106, Some("title")),
            member(107, Some("band")),
            member(108, Some(&long)),
            member(109, Some("")),
        ],
        &[],
    );
    let d = page_of(vec![g], Vec::new());
    let parts = org_group::parts(&d, &top(0));
    use Part::*;
    assert_eq!(parts.members.iter().map(|m| m.part).collect::<Vec<_>>(), [Frame, Look, Name, Look, Title, Look, Look, Look, Look]);
}

#[test]
fn parts_are_read_on_sixteen_direct_members_and_a_frame_is_direct_only() {
    let mut members: Vec<Shape> = (1..=20).map(|k| member(100 + k, Some("look"))).collect();
    members[17] = member(118, Some("frame"));
    // A `frame` row inside a member is a look (the frame is a direct member).
    let mut inner = group(121, 0.5, 0.5, vec![member(1210, Some("frame"))], &[]);
    inner.kind = ShapeType::Group;
    members[0] = inner;
    let g = group(10, 2.0, 5.0, members, &[]);
    let d = page_of(vec![g], Vec::new());
    let parts = org_group::parts(&d, &top(0));
    assert_eq!((parts.direct().count(), parts.count), (MAX_MEMBERS, 20));
    assert_eq!(parts.members.iter().map(|m| (m.id, m.depth)).take(3).collect::<Vec<_>>(), [(121, 1), (1210, 2), (102, 1)], "pre-order");
    assert!(parts.is_capped());
    assert!(parts.frame().is_none(), "member 18's frame is past the sixteen read; the nested one is a look");
    assert_eq!(parts.members.iter().find(|m| m.id == 1210).map(|m| m.part), Some(Part::Look));
    assert_eq!(parts.members.last().map(|m| m.id), Some(116));
}

#[test]
fn a_single_form_position_has_no_parts() {
    for (s, single) in single_forms() {
        let parts = org_group::parts(doc(&s), &at_of(doc(&s), single));
        assert_eq!((parts.members.len(), parts.count), (0, 0));
    }
}

// ----: finding a position ------------------------------------------------------------------------------------------

#[test]
fn a_position_is_found_by_its_own_id_or_any_members() {
    let f = group_position();
    let mut s = f.s;
    // A member of a member: the frame holds one of its own.
    let deep = f.members[1] + 10;
    crate::draw::shapeops::shapeops_cases::edit_shape(&mut s, f.members[1], |m| {
        m.kind = ShapeType::Group;
        m.children = ShapeList::from_vec(vec![Arc::new(member(deep, None))]);
    });
    let d = doc(&s);
    for id in [f.group, f.members[0], f.members[1], deep] {
        let found = org_group::position_of(d, 1, id).unwrap();
        assert_eq!((found.id, found.at.clone(), found.kind.as_str()), (f.group, at_of(d, f.group), "Position"), "shape {id}");
    }
}

#[test]
fn a_shape_of_a_plain_group_and_a_missing_one_are_refused_in_words() {
    let plain = group(10, 2.0, 5.0, vec![member(101, Some("frame"))], &[]);
    let d = page_of(vec![plain, reference_group(20, 6.0, 5.0, "1"), boxed(30, 9.0, 5.0, 1.0, 1.0)], Vec::new());
    let refused = org_group::position_of(&d, 1, 101).unwrap_err();
    assert!(refused.message.contains("101") && refused.message.contains("10") && refused.message.contains("not a position"), "{}", refused.message);
    let refused = org_group::position_of(&d, 1, 30).unwrap_err();
    assert!(refused.message.contains("30") && refused.message.contains("not a position"), "{}", refused.message);
    let refused = org_group::position_of(&d, 1, 999).unwrap_err();
    assert!(refused.message.contains("999") && refused.bad_params, "{}", refused.message);
    assert!(org_group::position_of(&d, 7, 20).is_err(), "no page 7");
    // A member of the reference's position finds it.
    assert_eq!(org_group::position_of(&d, 1, 202).unwrap().id, 20);
}

// ----: where the words are ----------------------------------------------------------------------------------------

#[test]
fn the_words_live_on_the_single_shape_on_compacts_members_or_on_the_group() {
    let mut s = blank_session();
    let single = single_position(&mut s, 4.0, 5.0);
    let at = at_of(doc(&s), single);
    let homes = org_group::text_homes(doc(&s), &at);
    assert_eq!((homes.name.at.clone(), homes.title.at.clone()), (at.clone(), at.clone()));
    assert_eq!(homes.sheets(), std::slice::from_ref(&at));
    assert!(homes.on(&at) && homes.members(&at).is_empty());
    let f = group_position();
    let at = at_of(doc(&f.s), f.group);
    let homes = org_group::text_homes(doc(&f.s), &at);
    assert_eq!((homes.name.at.clone(), homes.title.at.clone()), (at.clone(), at.clone()), "a group with no name or title member holds both");
    // The master's group text holds the title field only; this fixture's members (a look and a frame) hold no `name` member, so no field of the
    // name is on its home.
    assert!(!homes.name.field && homes.title.field, "the fixture's own text holds the title field");
    // The real master: the name on the `name` member the band holds, a field; the title on the group, a field (Belt's mixed home).
    let mut real = blank_session();
    let position = id_of(&run(&mut real, "shape.drop", json!({"master": "orgchart.position", "page": 1, "x": 4.0, "y": 5.0})));
    let at = at_of(doc(&real), position);
    let homes = org_group::text_homes(doc(&real), &at);
    assert_eq!((homes.name.at.clone(), homes.title.at.clone()), (at.child(0).child(0), at.clone()), "the band's name member and the group");
    assert!(homes.name.field && homes.title.field, "both are fields");
    let c = compact_position();
    let at = at_of(doc(&c.s), c.group);
    let homes = org_group::text_homes(doc(&c.s), &at);
    assert_eq!((homes.name.at.clone(), homes.title.at.clone()), (at.child(3), at.child(2)));
    assert!(!homes.name.field && !homes.title.field, "Compact's words are plain");
    assert_eq!(homes.sheets(), [at.child(3), at.child(2)], "the name first, then the title");
    assert!(!homes.on(&at));
}

#[test]
fn a_reference_card_with_no_part_rows_keeps_its_words_on_the_group() {
    let d = page_of(vec![compact_card(10, 2.0, 5.0)], Vec::new());
    let homes = org_group::text_homes(&d, &top(0));
    assert_eq!((homes.name.at.clone(), homes.title.at.clone()), (top(0), top(0)));
}

/// A position of the single form at (`x`, `y`): a dropped `orgchart.manager` whose instance holds no members (a group with none is the single form), so that
/// the case stands whether the built-in master is one shape (0.2.5's) or a group (the shipped position).
fn single_position(s: &mut Session, x: f64, y: f64) -> u32 {
    let id = id_of(&run(s, "shape.drop", json!({"master": "orgchart.manager", "page": 1, "x": x, "y": y})));
    crate::draw::shapeops::shapeops_cases::edit_shape(s, id, |shape| {
        shape.children = ShapeList::default();
        shape.kind = ShapeType::Shape;
    });
    id
}

/// The single-form positions the tests read, each in its own session: one made from a built-in master by taking its members
/// away, and the 0.2.5 manager of a drawing of the six 0.2.5 single-shape masters (shape 2 of the old-six fixture).
fn single_forms() -> Vec<(Session, u32)> {
    let mut made = blank_session();
    let single = single_position(&mut made, 4.0, 5.0);
    let mut old = blank_session();
    run(&mut old, "file.open", json!({"path": OLD_SIX}));
    vec![(made, single), (old, 2)]
}

// ----: the picture carried through a change of master ---------------------------------------------------------------

/// A PNG of `w` by `h` pixels.
fn png_bytes(w: u32, h: u32) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, w, h);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(&vec![180u8; (w * h * 4) as usize]).unwrap();
    out
}

/// A PNG of `w` by `h` pixels written to `dir` → its path.
fn png_file(dir: &Dir, name: &str, w: u32, h: u32) -> String {
    dir.write(name, &png_bytes(w, h))
}

/// A picture of `w` by `h` pixels, as a frame or a shape holds it.
fn png_picture(w: u32, h: u32) -> Arc<ForeignData> {
    let media = Media { part: Arc::from("/media/face.png"), content_type: Arc::from("image/png"), bytes: Arc::from(png_bytes(w, h)) };
    Arc::new(ForeignData { picture: Some(Arc::new(media)), ..ForeignData::default() })
}

/// Runs `f` on the session's drawing as one edit.
fn with_doc<T>(s: &mut Session, f: impl FnOnce(&mut Document) -> Result<T, Problem>) -> T {
    s.edit("test: org groups", |d| f(d).map_err(|p| p.into_engine("test"))).unwrap()
}

/// The shape `id` of page 1.
fn shape_of(d: &Document, id: u32) -> &Shape {
    d.shape(&at_of(d, id)).unwrap()
}

/// The formula of the cell of the shape `id`'s own.
fn own_formula(d: &Document, id: u32, name: &str) -> Option<String> {
    match shape_of(d, id).sheet.lookup(&CellAddr::direct(name)) {
        Lookup::Found(c) => c.formula.text().map(str::to_owned),
        _ => None,
    }
}

/// The number the cell of the shape `id` holds, its own or inherited.
fn number_of(d: &Document, id: u32, name: &str) -> Option<f64> {
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at_of(d, id)), &CellAddr::direct(name))?;
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(Value::number)
}

/// The hidden flag the shape `id` holds of its own, as a number.
fn flag_of(d: &Document, id: u32) -> Option<f64> {
    match shape_of(d, id).sheet.lookup(&CellAddr::in_row("User", None, RowKey::name("DiaCraftOrgPictureHidden"), "Value")) {
        Lookup::Found(c) => c.value.as_ref().and_then(Value::number),
        _ => None,
    }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

/// Whether the shape `id` holds no picture and none of its cells: what a position is once its picture is taken off.
fn holds_no_picture(d: &Document, id: u32) -> bool {
    let shape = shape_of(d, id);
    // A group position's text block is its master's Hide formulas, which no picture command writes, and its master holds the flag row at 0;
    // so on a group the text block's own cells (an `Inh` that keeps a value worked out) say nothing, and the flag is 0 or not there.
    let group = shape.kind == ShapeType::Group;
    let cells: &[&str] = if group {
        &["ImgOffsetX", "ImgOffsetY", "ImgWidth", "ImgHeight"]
    } else {
        &["ImgOffsetX", "ImgOffsetY", "ImgWidth", "ImgHeight", "TxtWidth", "TxtPinX"]
    };
    shape.foreign.is_none()
        && shape.kind != ShapeType::Foreign
        && cells.iter().all(|n| own_formula(d, id, n).is_none() && shape.sheet.cell(n).is_none())
        && if group { flag_of(d, id).is_none_or(|f| f == 0.0) } else { flag_of(d, id).is_none() }
}

#[test]
fn a_single_positions_picture_is_carried_to_the_new_frame() {
    let dir = Dir::new();
    let f = group_position();
    let mut s = f.s;
    let single = single_position(&mut s, 9.0, 2.0);
    run(&mut s, "orgchart.picture_set", json!({"id": single, "path": png_file(&dir, "face.png", 40, 60)}));
    let held = shape_of(doc(&s), single).foreign.clone().unwrap();
    let taken = with_doc(&mut s, |d| {
        let at = at_of(d, single);
        org_group::take_picture(d, 1, &at)
    })
    .expect("the single position held a picture");
    assert!(Arc::ptr_eq(&taken.foreign, &held) && !taken.hidden, "the very picture, shown");
    assert!(holds_no_picture(doc(&s), single), "the shape is plain again, its square and text block gone, so a change of master takes it");
    let done = with_doc(&mut s, |d| {
        let at = at_of(d, f.group);
        org_group::carry_picture(d, 1, &taken, &at)
    });
    assert_eq!(done, org_group::Carry::Placed);
    check_session(&s).unwrap();
    let d = doc(&s);
    let frame = shape_of(d, f.members[1]);
    assert!(
        frame.foreign.as_ref().is_some_and(|fd| Arc::ptr_eq(fd, &held)) && frame.kind == ShapeType::Foreign,
        "the frame member holds the picture"
    );
    let g = shape_of(d, f.group);
    assert!(g.foreign.is_none() && g.kind == ShapeType::Group, "the group stays a group with no picture of its own");
    assert_eq!(flag_of(d, f.group), Some(0.0), "the group holds the flag, shown");
    let flag = format!("Sheet.{}!User.DiaCraftOrgPictureHidden", f.group);
    for name in ["ImgWidth", "ImgHeight"] {
        assert!(own_formula(d, f.members[1], name).is_some_and(|t| t.contains(&flag) && t.contains("Width") && t.contains("Height")), "{name}");
    }
    // The fixture's frame is 0.4 by 0.2 and the picture 40 by 60: its width fills the frame's shorter side for it, its height runs past and is cropped, one to three as a
    // portrait picture.
    let [w, h, x, y] = ["ImgWidth", "ImgHeight", "ImgOffsetX", "ImgOffsetY"].map(|n| number_of(d, f.members[1], n).unwrap());
    assert!(near(w, 0.4) && near(w / h, 40.0 / 60.0) && near(x, 0.0) && near(y, (0.2 - h) * 0.75), "{w} {h} {x} {y}");
    // The text block is not written; the words stay where the master puts them (its values: the master's Hide formulas keep an `Inh` cell for a value worked out).
    let master_block = ["TxtWidth", "TxtPinX"].map(|n| number_of(d, f.group, n));
    assert!(
        own_formula(d, f.group, "TxtWidth").is_none_or(|t| t == "Inh") && own_formula(d, f.group, "TxtPinX").is_none_or(|t| t == "Inh"),
        "{master_block:?}"
    );
    let info = run(&mut s, "orgchart.info", json!({"ids": [f.group]}));
    assert_eq!(info["selected"][0]["picture"], json!({"has": true, "hidden": false}), "{info}");
}

#[test]
fn a_hidden_picture_goes_from_frame_to_frame_hidden() {
    let f = group_position();
    let mut s = f.s;
    let picture = png_picture(30, 10);
    let done = with_doc(&mut s, |d| {
        let at = at_of(d, f.group);
        org_group::carry_picture(d, 1, &org_group::Carried { foreign: Arc::clone(&picture), hidden: true }, &at)
    });
    assert_eq!(done, org_group::Carry::Placed);
    let d = doc(&s);
    assert_eq!(flag_of(d, f.group), Some(1.0));
    assert_eq!(number_of(d, f.members[1], "ImgWidth"), Some(0.0), "hidden: nothing of it is drawn");
    let taken = with_doc(&mut s, |d| {
        let at = at_of(d, f.group);
        org_group::take_picture(d, 1, &at)
    })
    .expect("the frame held the picture");
    assert!(Arc::ptr_eq(&taken.foreign, &picture) && taken.hidden);
    let d = doc(&s);
    assert!(holds_no_picture(d, f.members[1]), "the frame is plain again");
    assert_eq!(flag_of(d, f.group), Some(1.0), "the group's flag is left at 1, as Delete leaves it");
    check_session(&s).unwrap();
    with_doc(&mut s, |d| {
        let at = at_of(d, f.group);
        org_group::carry_picture(d, 1, &taken, &at)
    });
    let d = doc(&s);
    assert_eq!((flag_of(d, f.group), number_of(d, f.members[1], "ImgHeight")), (Some(1.0), Some(0.0)), "still hidden");
    let info = run(&mut s, "orgchart.info", json!({"ids": [f.group]}));
    assert_eq!(info["selected"][0]["picture"], json!({"has": true, "hidden": true}), "{info}");
}

#[test]
fn a_frame_of_no_size_holds_the_picture_and_draws_none_of_it() {
    // The Vacancy's frame is 0 by 0.
    let f = group_position();
    let mut s = f.s;
    crate::draw::shapeops::shapeops_cases::edit_shape(&mut s, f.members[1], |m| {
        let sheet = Arc::make_mut(&mut m.sheet);
        for name in ["Width", "Height", "LocPinX", "LocPinY"] {
            sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text("0")).with_unit("IN"));
        }
    });
    let done = with_doc(&mut s, |d| {
        let at = at_of(d, f.group);
        org_group::carry_picture(d, 1, &org_group::Carried { foreign: png_picture(20, 20), hidden: false }, &at)
    });
    assert_eq!(done, org_group::Carry::Held);
    let d = doc(&s);
    assert!(shape_of(d, f.members[1]).foreign.is_some(), "kept");
    assert_eq!((number_of(d, f.members[1], "ImgWidth"), number_of(d, f.members[1], "ImgHeight")), (Some(0.0), Some(0.0)));
    check_session(&s).unwrap();
}

#[test]
fn a_position_with_no_frame_keeps_no_picture() {
    let c = compact_position();
    let mut s = c.s;
    let before = doc(&s).clone();
    let done = with_doc(&mut s, |d| {
        let at = at_of(d, c.group);
        org_group::carry_picture(d, 1, &org_group::Carried { foreign: png_picture(20, 20), hidden: false }, &at)
    });
    assert_eq!(done, org_group::Carry::Dropped);
    assert!(*doc(&s) == before, "nothing written");
}

#[test]
fn a_picture_carried_to_a_single_form_position_takes_the_square_at_its_left() {
    for (mut s, single) in single_forms() {
        let done = with_doc(&mut s, |d| {
            let at = at_of(d, single);
            org_group::carry_picture(d, 1, &org_group::Carried { foreign: png_picture(40, 60), hidden: true }, &at)
        });
        assert_eq!(done, org_group::Carry::Placed);
        check_session(&s).unwrap();
        let d = doc(&s);
        assert_eq!(shape_of(d, single).kind, ShapeType::Foreign);
        assert_eq!(flag_of(d, single), Some(1.0));
        assert!(own_formula(d, single, "TxtWidth").is_some_and(|t| t.contains("DiaCraftOrgPictureHidden")), "The text block");
        let w = number_of(d, single, "Width").unwrap();
        assert!(near(number_of(d, single, "TxtWidth").unwrap(), w), "hidden: the text takes the whole shape");
    }
}

#[test]
fn taking_from_a_position_with_no_picture_changes_nothing() {
    let f = group_position();
    let mut s = f.s;
    let before = doc(&s).clone();
    let taken = with_doc(&mut s, |d| {
        let at = at_of(d, f.group);
        org_group::take_picture(d, 1, &at)
    });
    assert!(taken.is_none());
    assert!(*doc(&s) == before);
}

// ----: the picture commands on a group ----------------------------------------------------------------------------

/// The own cells of the group's text block, which no picture command writes on a group.
/// The values of the group's text block (the master's Hide formulas, which no picture command writes, are inherited; their values are what the words do).
fn text_block(d: &Document, id: u32) -> Vec<Option<f64>> {
    ["TxtPinX", "TxtPinY", "TxtWidth", "TxtHeight", "TxtLocPinX", "TxtLocPinY"].iter().map(|n| number_of(d, id, n)).collect()
}

/// The text block `words` widened to the whole card of width `w` while the picture is hidden: `TxtPinX` half the width, `TxtWidth` the
/// width, `TxtLocPinX` half of it; the rest as it was.
fn widened(words: &[Option<f64>], w: f64) -> Vec<Option<f64>> {
    vec![Some(w * 0.5), words[1], Some(w), words[3], Some(w * 0.5), words[5]]
}

#[test]
fn insert_change_hide_show_and_delete_a_picture_on_a_group_position() {
    let dir = Dir::new();
    let f = group_position();
    let mut s = f.s;
    let (group, look, frame) = (f.group, f.members[0], f.members[1]);
    // The master holds the flag at 1, so the words of a card with no picture take the card.
    let wide = text_block(doc(&s), group);
    // Given the look member's `ID`, the command acts on the position.
    let r = run(&mut s, "orgchart.picture_set", json!({"id": look, "path": png_file(&dir, "a.png", 60, 30)}));
    assert_eq!((r["id"].as_u64(), r["replaced"].as_bool()), (Some(u64::from(group)), Some(false)), "{r}");
    assert!(r.get("note").is_none(), "{r}");
    check_session(&s).unwrap();
    let d = doc(&s);
    let g = shape_of(d, group);
    assert!(g.foreign.is_none() && g.kind == ShapeType::Group && g.children.len() == 2, "the group stays a group of two");
    assert_eq!(shape_of(d, frame).kind, ShapeType::Foreign);
    assert!(shape_of(d, look).foreign.is_none());
    assert_eq!(flag_of(d, group), Some(0.0));
    // Insert Picture writes the flag 0, and the words move beside the picture.
    let words = text_block(d, group);
    assert_ne!(words, wide, "the words move beside the picture");
    assert_eq!(widened(&words, number_of(d, group, "Width").unwrap()), wide, "from the card's whole width");
    let [w, h] = ["ImgWidth", "ImgHeight"].map(|n| number_of(d, frame, n).unwrap());
    assert!(near(w, 0.4) && near(h, 0.2), "a 2:1 picture fills the 0.4 by 0.2 frame: {w} {h}");
    let first = shape_of(d, frame).foreign.clone().unwrap();
    // Change Picture, given the frame's own `ID`.
    let r = run(&mut s, "orgchart.picture_set", json!({"id": frame, "path": png_file(&dir, "b.png", 20, 40)}));
    assert_eq!(r["replaced"].as_bool(), Some(true), "{r}");
    let d = doc(&s);
    assert!(!Arc::ptr_eq(shape_of(d, frame).foreign.as_ref().unwrap(), &first));
    let [w, h] = ["ImgWidth", "ImgHeight"].map(|n| number_of(d, frame, n).unwrap());
    assert!(near(w, 0.4) && near(h, 0.8), "a tall picture fills the frame's width and is cropped: {w} {h}");
    // Hide, then show.
    let r = run(&mut s, "orgchart.picture_hide", json!({"id": look}));
    assert_eq!(r["id"].as_u64(), Some(u64::from(group)), "{r}");
    let d = doc(&s);
    assert_eq!((flag_of(d, group), number_of(d, frame, "ImgWidth")), (Some(1.0), Some(0.0)));
    assert!(shape_of(d, frame).foreign.is_some(), "kept while hidden");
    assert_eq!(text_block(d, group), widened(&words, number_of(d, group, "Width").unwrap()), "the words widen to the whole card");
    let info = run(&mut s, "orgchart.info", json!({"ids": [frame]}));
    assert_eq!(info["selected"][0]["picture"], json!({"has": true, "hidden": true}), "{info}");
    run(&mut s, "orgchart.picture_hide", json!({"id": group, "hidden": false}));
    assert!(near(number_of(doc(&s), frame, "ImgWidth").unwrap(), 0.4));
    assert_eq!(text_block(doc(&s), group), words, "and come back when it is shown");
    // Delete.
    let r = run(&mut s, "orgchart.picture_delete", json!({"id": frame}));
    assert_eq!((r["id"].as_u64(), r["deleted"].as_bool()), (Some(u64::from(group)), Some(true)), "{r}");
    check_session(&s).unwrap();
    let d = doc(&s);
    assert!(holds_no_picture(d, frame) && flag_of(d, group) == Some(1.0), "Delete leaves the flag at 1, as Hide");
    assert_eq!(shape_of(d, frame).kind, ShapeType::Shape);
    // Delete looks like Hide: the words stay widened to the whole card (provisional).
    assert_eq!(text_block(d, group), widened(&words, number_of(d, group, "Width").unwrap()), "the words stay wide after Delete");
    let info = run(&mut s, "orgchart.info", json!({"ids": [group]}));
    assert_eq!(info["selected"][0]["picture"], json!({"has": false, "hidden": false}), "{info}");
    // Five steps, each one undo.
    for _ in 0..5 {
        run(&mut s, "edit.undo", json!({}));
    }
    assert!(holds_no_picture(doc(&s), frame), "back to no picture");
}

#[test]
fn a_picture_on_a_frame_of_no_size_is_kept_and_the_answer_says_so() {
    let dir = Dir::new();
    let f = group_position();
    let mut s = f.s;
    crate::draw::shapeops::shapeops_cases::edit_shape(&mut s, f.members[1], |m| {
        let sheet = Arc::make_mut(&mut m.sheet);
        for name in ["Width", "Height"] {
            sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text("0")).with_unit("IN"));
        }
    });
    let r = run(&mut s, "orgchart.picture_set", json!({"id": f.group, "path": png_file(&dir, "a.png", 20, 20)}));
    let note = r["note"].as_str().unwrap_or_default();
    assert!(note.contains("frame") && note.contains(&f.group.to_string()), "{r}");
    assert!(shape_of(doc(&s), f.members[1]).foreign.is_some());
}

#[test]
fn insert_picture_on_a_position_with_no_frame_is_refused_in_words() {
    let dir = Dir::new();
    let c = compact_position();
    let mut s = c.s;
    for id in [c.group, c.members[3]] {
        let err = s.execute("orgchart.picture_set", &json!({"id": id, "path": png_file(&dir, "a.png", 20, 20)})).unwrap_err().to_string();
        assert!(err.contains(&c.group.to_string()) && err.contains("frame"), "{err}");
    }
    let err = s.execute("orgchart.picture_hide", &json!({"id": c.group})).unwrap_err().to_string();
    assert!(err.contains("no picture"), "{err}");
    let r = run(&mut s, "orgchart.picture_delete", json!({"id": c.group}));
    assert_eq!(r["deleted"].as_bool(), Some(false), "{r}");
}

// ----: every command finds the position of a member -------------------------------------------------------------

#[test]
fn every_org_chart_command_given_a_members_id_acts_on_its_position() {
    let f = group_position();
    let mut s = f.s;
    let report = id_of(&run(&mut s, "shape.drop", json!({"master": "orgchart.position", "page": 1, "x": 9.0, "y": 2.0})));
    // link: the report's own id, the manager named by its frame member.
    let r = run(&mut s, "orgchart.link", json!({"id": report, "manager": f.members[1]}));
    assert_eq!(r["manager"].as_u64(), Some(u64::from(f.group)), "{r}");
    let info = run(&mut s, "orgchart.info", json!({"ids": [f.members[0], report, 99_999]}));
    assert_eq!(info["links"].as_u64(), Some(1), "{info}");
    let member = &info["selected"][0];
    assert_eq!(
        (member["id"].as_u64(), member["position"].as_bool(), member["position_id"].as_u64(), member["reports"].as_u64()),
        (Some(u64::from(f.members[0])), Some(true), Some(u64::from(f.group)), Some(1)),
        "a member's entry names its position: {info}"
    );
    assert_eq!(info["selected"][1]["position_id"].as_u64(), Some(u64::from(report)));
    assert_eq!(info["selected"][2]["position"].as_bool(), Some(false));
    // arrange, by the look member.
    let r = run(&mut s, "orgchart.arrange", json!({"id": f.members[0], "arrangement": "vertical_right"}));
    assert_eq!(r["id"].as_u64(), Some(u64::from(f.group)), "{r}");
    let info = run(&mut s, "orgchart.info", json!({"ids": [f.group]}));
    assert_eq!(info["selected"][0]["arrangement"].as_str(), Some("vertical_right"), "{info}");
    check_session(&s).unwrap();
}

#[test]
fn a_member_of_a_plain_group_is_refused_in_words_by_the_commands() {
    let mut s = blank_session();
    let manager = id_of(&run(&mut s, "shape.drop", json!({"master": "orgchart.manager", "page": 1, "x": 3.0, "y": 6.0})));
    s.edit("test: a plain group", |d| {
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        page.push_shape(Arc::new(group(500, 8.0, 3.0, vec![member(501, None)], &[])));
        Ok(())
    })
    .unwrap();
    for (command, params) in [
        ("orgchart.arrange", json!({"id": 501, "arrangement": "horizontal"})),
        ("orgchart.link", json!({"id": 501, "manager": manager})),
        ("orgchart.picture_hide", json!({"id": 501})),
    ] {
        let err = s.execute(command, &params).unwrap_err().to_string();
        assert!(err.contains("501") && err.contains("500") && err.contains("not a position"), "{command}: {err}");
    }
}

// ----: a point chosen by its place on the box ------------------------------------------------------------------------

/// The fixture's master given the five points, none with a direction: 1 `Top` (0.5, 1), 2 `Left` (0, 0.5), 3 `Right` (1, 0.5), 4 `Bottom` (0.5, 0) and 5 `Float`
/// (0.5, 1), at the top like `Top`.
fn five_points(s: &mut Session, group: u32) {
    s.edit("test: the five points", move |d| {
        let at = d.find_shape(Owner::Page(1), group).unwrap();
        let master = d.shape(&at).unwrap().master.unwrap();
        let m = d.masters.iter().position(|m| m.id == master).unwrap();
        let master = Arc::make_mut(d.masters.get_mut(m).unwrap());
        let shape = Arc::make_mut(master.shapes.get_mut(0).unwrap());
        let sheet = Arc::make_mut(&mut shape.sheet);
        sheet.sections.retain(|s| s.name.as_str() != "Connection");
        let mut section = Section::new("Connection", None);
        for (ix, (x, y)) in [(0.5, 1.0), (0.0, 0.5), (1.0, 0.5), (0.5, 0.0), (0.5, 1.0)].into_iter().enumerate() {
            let mut row = Row { ix: Some(u32::try_from(ix).unwrap()), ..Row::default() };
            let x = Cell::with_formula(&format!("Width*{x}"), None).with_unit("IN");
            let y = Cell::with_formula(&format!("Height*{y}"), None).with_unit("IN");
            row.cells.insert(CellName::new("X"), x);
            row.cells.insert(CellName::new("Y"), y);
            section.rows.push(Arc::new(row));
        }
        sheet.sections.push(Arc::new(section));
        Ok(())
    })
    .unwrap();
}

/// The point of `shape` the connector's end `cell` (`BeginX` or `EndX`) is glued to: the `n` of `Connections.X<n>` in its formula.
fn glued_point(d: &Document, connector: u32, shape: u32, cell: &str) -> Option<u32> {
    let formula = own_formula(d, connector, cell)?;
    let tail = formula.split(&format!("Sheet.{shape}!Connections.X")).nth(1)?;
    tail.chars().take_while(char::is_ascii_digit).collect::<String>().parse().ok()
}

#[test]
fn a_chart_of_group_positions_glues_bottom_to_top_and_never_to_the_float_point() {
    let f = group_position();
    let mut s = f.s;
    five_points(&mut s, f.group);
    // Four reports, so that the outer ones stand nearer the manager's side points than its bottom.
    let mut links = Vec::new();
    for k in 0..4 {
        let report = id_of(&run(&mut s, "shape.drop", json!({"master": "orgchart.position", "page": 1, "x": 2.0 + 2.5 * f64::from(k), "y": 1.0})));
        let r = run(&mut s, "orgchart.link", json!({"id": report, "manager": f.group}));
        links.push((report, u32::try_from(r["connector"].as_u64().unwrap()).unwrap()));
    }
    let ends = |s: &Session| -> Vec<(Option<u32>, Option<u32>)> {
        let d = doc(s);
        links.iter().map(|(report, c)| (glued_point(d, *c, f.group, "BeginX"), glued_point(d, *c, *report, "EndX"))).collect()
    };
    run(&mut s, "orgchart.layout", json!({"layout": "top_to_bottom"}));
    assert_eq!(ends(&s), vec![(Some(4), Some(1)); 4], "out of the manager's bottom, into each report's top and never its float point");
    // Hanging to the right of the manager's middle line: out of its bottom, into the reports' left sides.
    run(&mut s, "orgchart.arrange", json!({"id": f.group, "arrangement": "vertical_right"}));
    assert_eq!(ends(&s), vec![(Some(4), Some(2)); 4]);
    // Across the page: out of the right side, into the left.
    run(&mut s, "orgchart.layout", json!({"layout": "left_to_right"}));
    assert_eq!(ends(&s), vec![(Some(3), Some(2)); 4]);
    // Up the page: out of the top (never the float point), into the bottom.
    run(&mut s, "orgchart.layout", json!({"layout": "bottom_to_top"}));
    assert_eq!(ends(&s), vec![(Some(1), Some(4)); 4]);
    check_session(&s).unwrap();
}

// ----: a style family on a group ---------------------------------------------------------------------------------

/// The ids of the twelve families and whether each has a photo slot, as `orgchart.styles` lists them.
fn families(s: &mut Session) -> Vec<(String, bool)> {
    let listed = run(s, "orgchart.styles", json!({}));
    listed["styles"].as_array().unwrap().iter().map(|f| (f["id"].as_str().unwrap().to_owned(), !f["photo"].is_null())).collect()
}

fn apply(s: &mut Session, style: &str) -> serde_json::Value {
    run(s, "orgchart.change_style", json!({"style": style, "page": 1}))
}

/// Gives every member of the master of the position `group` a rectangle of its own outline, which the instance's members inherit: what a family hides.
fn outlined_members(s: &mut Session, group: u32) {
    s.edit("test: members with outlines", move |d| {
        let at = d.find_shape(Owner::Page(1), group).unwrap();
        let master = d.shape(&at).unwrap().master.unwrap();
        let m = d.masters.iter().position(|m| m.id == master).unwrap();
        let master = Arc::make_mut(d.masters.get_mut(m).unwrap());
        let shape = Arc::make_mut(master.shapes.get_mut(0).unwrap());
        for k in 0..shape.children.len() {
            let member = Arc::make_mut(shape.children.get_mut(k).unwrap());
            let sheet = Arc::make_mut(&mut member.sheet);
            let mut section = Section::new("Geometry", Some(0));
            section.cells.insert(CellName::new("NoShow"), number("0"));
            for (ix, (kind, x, y)) in
                [("MoveTo", "0", "0"), ("LineTo", "Width", "0"), ("LineTo", "Width", "Height"), ("LineTo", "0", "0")].into_iter().enumerate()
            {
                let mut row = Row { ix: Some(u32::try_from(ix).unwrap() + 1), row_type: Some(Arc::from(kind)), ..Row::default() };
                row.cells.insert(CellName::new("X"), Cell::with_formula(x, None).with_unit("IN"));
                row.cells.insert(CellName::new("Y"), Cell::with_formula(y, None).with_unit("IN"));
                section.rows.push(Arc::new(row));
            }
            sheet.sections.push(Arc::new(section));
        }
        Ok(())
    })
    .unwrap();
}

/// A sheet's own cells, rows and sections: the results a recalculation keeps of the master's inherited cells (`Inherit`) left out, and what they alone made.
fn own_of(sheet: &Sheet) -> Sheet {
    let own = |cells: &diacraft_doc::Cells| -> diacraft_doc::Cells {
        let mut kept = cells.clone();
        let inherited: Vec<String> =
            cells.iter().filter(|(_, c)| matches!(c.formula, diacraft_doc::FormulaSlot::Inherit)).map(|(n, _)| n.as_str().to_owned()).collect();
        for name in inherited {
            kept.remove(name.as_str());
        }
        kept
    };
    let mut out = sheet.clone();
    out.cells = own(&sheet.cells);
    out.sections = sheet
        .sections
        .iter()
        .filter_map(|section| {
            let mut s = (**section).clone();
            s.cells = own(&section.cells);
            let rows: Vec<Arc<Row>> = section
                .rows
                .iter()
                .filter_map(|row| {
                    let mut r = (**row).clone();
                    r.cells = own(&row.cells);
                    (!r.cells.is_empty() || r.del || r.name.is_some()).then(|| Arc::new(r))
                })
                .collect();
            s.rows = rows.into_iter().collect();
            (!s.cells.is_empty() || !s.rows.is_empty() || s.del).then(|| Arc::new(s))
        })
        .collect();
    out
}

/// A cell of a section of the shape `id`, its own or inherited, as a number.
fn section_number(d: &Document, id: u32, section: &str, ix: u32, cell: &str) -> Option<f64> {
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at_of(d, id)), &CellAddr::in_section(section, Some(ix), cell))?;
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(Value::number)
}

/// A group position with outlined members and a picture on its frame, and a single position of another master, both on page 1.
fn styled_pair() -> (Fixture, u32) {
    let dir = Dir::new();
    let mut f = group_position();
    outlined_members(&mut f.s, f.group);
    run(&mut f.s, "orgchart.picture_set", json!({"id": f.group, "path": png_file(&dir, "a.png", 30, 30)}));
    let single = single_position(&mut f.s, 9.0, 2.0);
    (f, single)
}

#[test]
fn every_family_styles_a_group_position_as_a_single_one_hides_its_looks_and_poses_its_frame() {
    let (f, single) = styled_pair();
    let mut s = f.s;
    let (group, look, frame) = (f.group, f.members[0], f.members[1]);
    let members_before: Vec<Sheet> = f.members.iter().map(|id| own_of(&shape_of(doc(&s), *id).sheet)).collect();
    for (id, photo) in families(&mut s) {
        let r = apply(&mut s, &id);
        assert_eq!(r["positions"].as_u64(), Some(2), "{id}: {r}");
        assert_eq!(r["pictures_not_shown"].as_u64(), Some(u64::from(!photo)), "{id}: {r}");
        check_session(&s).unwrap();
        let info = run(&mut s, "orgchart.info", json!({"ids": [group, look]}));
        assert_eq!((info["style"].as_str(), info["selected"][1]["style"].as_str()), (Some(id.as_str()), Some(id.as_str())), "{info}");
        let d = doc(&s);
        // 1: the group gets what a single shape gets.
        for name in COMPARED {
            assert_eq!(own_formula(d, group, name), own_formula(d, single, name), "{id}: {name}");
        }
        assert!(shape_of(d, group).sheet.sections.iter().any(|s| s.name.as_str() == "Geometry" && !s.rows.is_empty()), "{id}: the family's outline");
        // 2: the look member is hidden, its cells kept.
        assert_eq!(section_number(d, look, "Geometry", 0, "NoShow"), Some(1.0), "{id}");
        assert_eq!((number_of(d, look, "HideText"), number_of(d, look, "ShdwPattern")), (Some(1.0), Some(0.0)), "{id}");
        // 3: the frame is in the family's slot, its own outline hidden; a family with no slot gives it no size.
        assert_eq!(section_number(d, frame, "Geometry", 0, "NoShow"), Some(1.0), "{id}");
        let (fw, fh) = (number_of(d, frame, "Width").unwrap(), number_of(d, frame, "Height").unwrap());
        if photo {
            assert!(own_formula(d, frame, "Width").is_some_and(|t| t.contains(&format!("Sheet.{group}!User.DiaCraftOrgUnit"))), "{id}");
            let (gw, gh) = (number_of(d, group, "Width").unwrap(), number_of(d, group, "Height").unwrap());
            let (px, py) = (number_of(d, frame, "PinX").unwrap(), number_of(d, frame, "PinY").unwrap());
            assert!(fw > 0.0 && fh > 0.0 && px > 0.0 && px < gw && py > 0.0 && py < gh, "{id}: the slot inside the card: {fw} {fh} {px} {py}");
            let (iw, ih) = (number_of(d, frame, "ImgWidth").unwrap(), number_of(d, frame, "ImgHeight").unwrap());
            assert!(iw > 0.0 && iw <= fw + 1e-9 && ih <= fh + 1e-9, "{id}: the picture in the slot: {iw} {ih}");
        } else {
            assert_eq!((fw, fh), (0.0, 0.0), "{id}");
        }
    }
    let steps = snapshot(&s).undo_steps;
    apply(&mut s, "default");
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "one undo step");
    let d = doc(&s);
    for (id, before) in f.members.iter().zip(&members_before) {
        assert_eq!(&own_of(&shape_of(d, *id).sheet), before, "member {id} is given back as it was");
    }
    assert_eq!(run(&mut s, "orgchart.info", json!({}))["style"], "default");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(run(&mut s, "orgchart.info", json!({}))["style"].as_str(), families(&mut s).last().map(|(id, _)| id.as_str()));
    check_session(&s).unwrap();
}

#[test]
fn a_family_on_compact_poses_the_name_and_the_title_in_its_words_block_at_one_size() {
    let c = compact_position();
    let mut s = c.s;
    let (title, name) = (c.members[2], c.members[3]);
    let before: Vec<Sheet> = c.members.iter().map(|id| own_of(&shape_of(doc(&s), *id).sheet)).collect();
    for (id, _) in families(&mut s) {
        apply(&mut s, &id);
        check_session(&s).unwrap();
        let d = doc(&s);
        for member in [title, name] {
            assert!(own_formula(d, member, "PinY").is_some_and(|t| t.contains(&format!("Sheet.{}!", c.group))), "{id}: {member}");
        }
        assert!(number_of(d, name, "PinY").unwrap() > number_of(d, title, "PinY").unwrap(), "{id}: the name over the title");
        let size = |member: u32| section_row_number(d, member, "Character", 0, "Size");
        assert!(size(name).is_some() && size(name) == size(title), "{id}: one fitted size: {:?} {:?}", size(name), size(title));
        let colour = |member: u32| own_row_value(d, member, "Character", 0, "Color");
        assert!(colour(name).is_some() && colour(name) == colour(title), "{id}");
        for look in [c.members[0], c.members[1]] {
            assert_eq!(number_of(d, look, "HideText"), Some(1.0), "{id}");
        }
    }
    apply(&mut s, "default");
    let d = doc(&s);
    for (id, sheet) in c.members.iter().zip(&before) {
        assert_eq!(&own_of(&shape_of(d, *id).sheet), sheet, "member {id} back as it was");
    }
}

/// A cell of a row of a section, its own or inherited, as a number.
fn section_row_number(d: &Document, id: u32, section: &str, ix: u32, cell: &str) -> Option<f64> {
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at_of(d, id)), &CellAddr::in_row(section, None, RowKey::Ix(ix), cell))?;
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(Value::number)
}

/// The text of a cell of a row of the shape's own.
fn own_row_value(d: &Document, id: u32, section: &str, ix: u32, cell: &str) -> Option<String> {
    match shape_of(d, id).sheet.lookup(&CellAddr::in_row(section, None, RowKey::Ix(ix), cell)) {
        Lookup::Found(c) => c.value.as_ref().map(|v| v.text().to_owned()),
        _ => None,
    }
}

#[test]
fn a_member_with_lock_format_refuses_the_family_in_words_that_name_the_position() {
    let f = group_position();
    let mut s = f.s;
    crate::draw::shapeops::shapeops_cases::edit_shape(&mut s, f.members[0], |m| {
        Arc::make_mut(&mut m.sheet).cells.insert(CellName::new("LockFormat"), number("1"));
    });
    let before = doc(&s).clone();
    let err = s.execute("orgchart.change_style", &json!({"style": "tide-ledger", "page": 1})).unwrap_err().to_string();
    assert!(err.contains(&f.group.to_string()) && err.contains("LockFormat"), "{err}");
    assert!(*doc(&s) == before);
}

#[test]
fn a_position_of_more_than_sixteen_members_is_refused_a_family_in_words() {
    let parts: Vec<(Option<&str>, Option<&str>)> = (0..17).map(|k| (Some(if k == 1 { "frame" } else { "look" }), None)).collect();
    let f = position_group(&parts);
    let mut s = f.s;
    let err = s.execute("orgchart.change_style", &json!({"style": "tide-ledger", "page": 1})).unwrap_err().to_string();
    assert!(err.contains(&f.group.to_string()) && err.contains("16"), "{err}");
}

#[test]
fn a_position_whose_members_would_take_more_cells_than_one_position_holds_is_refused_before_anything_is_written() {
    let f = group_position();
    let mut s = f.s;
    // The look member draws 4,097 outlines of its own: hiding each writes a cell, more than the 4,096 one position's members take ((7)).
    crate::draw::shapeops::shapeops_cases::edit_shape(&mut s, f.members[0], |m| {
        let sheet = Arc::make_mut(&mut m.sheet);
        for ix in 0..4_097 {
            let mut section = Section::new("Geometry", Some(ix));
            section.cells.insert(CellName::new("NoShow"), number("0"));
            sheet.sections.push(Arc::new(section));
        }
    });
    let before = doc(&s).clone();
    let err = s.execute("orgchart.change_style", &json!({"style": "tide-ledger", "page": 1})).unwrap_err().to_string();
    assert!(err.contains("4096") && err.contains(&f.group.to_string()), "{err}");
    assert!(*doc(&s) == before);
}

/// Whether any formula of `shape` or its members names `Sheet.{group}!`: a copy's pose must name its own group, never the original's.
fn names_sheet(shape: &Shape, group: u32) -> bool {
    let wanted = format!("Sheet.{group}!");
    let formula_names = |cell: &Cell| matches!(&cell.formula, FormulaSlot::Local(f) if f.source.contains(&wanted));
    let sheet_names = shape.sheet.cells.values().any(formula_names)
        || shape.sheet.sections.iter().any(|s| s.cells.values().any(formula_names) || s.rows.iter().any(|r| r.cells.values().any(formula_names)));
    sheet_names || shape.children.iter().any(|child| names_sheet(child, group))
}

/// Replaces `Sheet.from!` with `Sheet.to!` in every formula of `shape` and its members, as a copy's pose must name the copy's group.
fn retarget_shape(shape: &mut Shape, from: u32, to: u32) {
    let (old, new) = (format!("Sheet.{from}!"), format!("Sheet.{to}!"));
    let mut budget = usize::MAX;
    let retarget = |cell: &mut Cell, budget: &mut usize| {
        let FormulaSlot::Local(formula) = &cell.formula else { return };
        let source = formula.source.replace(&old, &new);
        if source != formula.source.as_ref() {
            cell.formula = FormulaSlot::read(&source, budget);
        }
    };
    {
        let sheet = Arc::make_mut(&mut shape.sheet);
        for cell in sheet.cells.values_mut() {
            retarget(cell, &mut budget);
        }
        for section in &mut sheet.sections {
            let section = Arc::make_mut(section);
            for cell in section.cells.values_mut() {
                retarget(cell, &mut budget);
            }
            for row in section.rows.iter_mut() {
                let row = Arc::make_mut(row);
                for cell in row.cells.values_mut() {
                    retarget(cell, &mut budget);
                }
            }
        }
    }
    let children: Vec<Arc<Shape>> = shape
        .children
        .iter()
        .map(|child| {
            let mut child = (**child).clone();
            retarget_shape(&mut child, from, to);
            Arc::new(child)
        })
        .collect();
    shape.children = ShapeList::from_vec(children);
}

/// The position of [`belt_position`] copied `n` times more on its page, each copy with `ID`s of its own (the group, then its band, its name and its frame) and its name's
/// field reading its own group. → the `ID`s of the groups, the original's first.
fn belt_chart(b: &mut Belt, n: u32) -> Vec<u32> {
    let base = highest(doc(&b.s)) + 1;
    let group = b.group;
    let ids: Vec<u32> = std::iter::once(group).chain((0..n).map(|k| base + 4 * k)).collect();
    b.s.edit("test: a chart of Belt's positions", move |d| {
        let at = d.find_shape(Owner::Page(1), group).unwrap();
        let original: Shape = (**d.shape(&at).unwrap()).clone();
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        for k in 0..n {
            let id = base + 4 * k;
            let mut g = original.clone();
            g.id = id;
            let mut band = (**g.children.get(0).unwrap()).clone();
            band.id = id + 1;
            let mut name = (**band.children.get(0).unwrap()).clone();
            name.id = id + 2;
            let sheet = Arc::make_mut(&mut name.sheet);
            sheet.sections.retain(|s| s.name.as_str() != "Field");
            sheet.sections.push(Arc::new(field_section(0, &format!("Sheet.{id}!Prop.Name"), "Name")));
            band.children = ShapeList::from_vec(vec![Arc::new(name)]);
            let mut frame = (**g.children.get(1).unwrap()).clone();
            frame.id = id + 3;
            g.children = ShapeList::from_vec(vec![Arc::new(band), Arc::new(frame)]);
            put_cells(Arc::make_mut(&mut g.sheet), &[("PinX", 2.0 + f64::from(k % 50) * 2.0), ("PinY", 2.0 + f64::from(k / 50) * 1.2)]);
            retarget_shape(&mut g, group, id);
            assert!(!names_sheet(&g, group), "copy {id}: no formula names the original group {group}");
            assert!(names_sheet(&g, id), "copy {id}: its pose names its own group");
            page.push_shape(Arc::new(g));
        }
        Ok(())
    })
    .unwrap();
    ids
}

#[test]
fn a_style_on_two_thousand_group_positions_is_not_refused_for_their_members_cells() {
    // Each of Belt's positions has a band, a nested name and a frame, about twenty cells of members a family writes with their kept rows: two thousand of them are
    // a legitimate chart, past the 40,000 member cells one change wrote at the most before the cap was made one for each position ((7)).
    let mut b = belt_position();
    let ids = belt_chart(&mut b, 1_999);
    let r = apply(&mut b.s, "tide-ledger");
    assert_eq!(r["positions"].as_u64(), Some(2_000), "{r}");
    let d = doc(&b.s);
    let last = *ids.last().unwrap();
    let parts = org_group::parts(d, &at_of(d, last));
    let (band, name) = (parts.members[0].id, parts.name().unwrap().id);
    assert_eq!(section_number(d, band, "Geometry", 0, "NoShow"), Some(1.0), "the last position's band is hidden");
    assert!(own_formula(d, name, "PinX").is_some_and(|t| t.contains(&format!("Sheet.{last}!"))), "and its name posed");
    let r = apply(&mut b.s, "default");
    assert_eq!(r["positions"].as_u64(), Some(2_000), "{r}");
}

#[test]
fn a_mixed_page_of_single_and_group_positions_is_laid_out_styled_and_given_pictures() {
    let dir = Dir::new();
    let f = group_position();
    let mut s = f.s;
    let single = single_position(&mut s, 9.0, 2.0);
    run(&mut s, "orgchart.link", json!({"id": single, "manager": f.group}));
    for id in [f.group, single] {
        run(&mut s, "orgchart.picture_set", json!({"id": id, "path": png_file(&dir, "p.png", 20, 30)}));
    }
    run(&mut s, "orgchart.layout", json!({"layout": "top_to_bottom"}));
    apply(&mut s, "shell-locket");
    run(&mut s, "orgchart.relayout", json!({}));
    check_session(&s).unwrap();
    let info = run(&mut s, "orgchart.info", json!({"ids": [f.group, single]}));
    assert_eq!(info["style"], "shell-locket", "{info}");
    for k in 0..2 {
        assert_eq!(info["selected"][k]["picture"], json!({"has": true, "hidden": false}), "{info}");
    }
    assert_eq!(info["selected"][1]["manager"].as_u64(), Some(u64::from(f.group)));
    let d = doc(&s);
    assert_eq!(shape_of(d, single).kind, ShapeType::Foreign);
    assert!(shape_of(d, f.members[1]).foreign.is_some() && shape_of(d, f.group).foreign.is_none());
    apply(&mut s, "default");
    check_session(&s).unwrap();
}

#[test]
fn a_position_dropped_onto_a_group_manager_becomes_its_report() {
    let f = group_position();
    let mut s = f.s;
    let (x, y) = (number_of(doc(&s), f.group, "PinX").unwrap(), number_of(doc(&s), f.group, "PinY").unwrap());
    let r = run(&mut s, "shape.drop", json!({"master": "orgchart.manager", "page": 1, "x": x, "y": y}));
    assert_eq!(r["reports_to"].as_u64(), Some(u64::from(f.group)), "{r}");
}

#[test]
fn a_styled_group_chart_with_a_picture_is_kept_by_a_vsdx_save() {
    let (f, single) = styled_pair();
    let mut s = f.s;
    run(&mut s, "orgchart.link", json!({"id": single, "manager": f.group}));
    apply(&mut s, "shell-locket");
    let dir = Dir::new();
    let path = dir.path("chart.vsdx");
    let saved = run(&mut s, "file.save_as", json!({ "path": path }));
    assert_eq!((saved["checked"]["done"].as_bool(), saved["checked"]["classes"].clone()), (Some(true), json!([])), "{saved}");
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    let ids: Vec<u32> = [f.group, single].into_iter().chain(f.members.iter().copied()).collect();
    let cells = |d: &Document| -> Vec<(u32, String, Option<String>, Option<String>)> {
        let mut out = Vec::new();
        for id in &ids {
            let shape = shape_of(d, *id);
            for (name, cell) in shape.sheet.cells.iter() {
                out.push((*id, name.as_str().to_owned(), cell.formula.text().map(str::to_owned), cell.value.as_ref().map(|v| v.text().to_owned())));
            }
        }
        out.sort();
        out
    };
    let (was, now) = (cells(doc(&s)), cells(doc(&back)));
    let lost: Vec<_> = was.iter().filter(|c| !now.iter().any(|n| n.0 == c.0 && n.1 == c.1 && n.2 == c.2 && n.3 == c.3)).collect();
    assert!(lost.is_empty(), "cells lost or changed by the round trip: {lost:?}");
    let info = run(&mut back, "orgchart.info", json!({"ids": [f.group, f.members[1]]}));
    assert_eq!(info["style"], "shell-locket", "{info}");
    assert_eq!(info["selected"][1]["picture"], json!({"has": true, "hidden": false}), "{info}");
    assert_eq!(info["links"].as_u64(), Some(1));
    let d = doc(&back);
    assert!(shape_of(d, f.members[1]).foreign.is_some());
    assert_eq!(org_group::parts(d, &at_of(d, f.group)).frame().map(|m| m.id), Some(f.members[1]));
    apply(&mut back, "default");
    check_session(&back).unwrap();
}

#[test]
fn a_picture_put_on_a_styled_group_goes_in_the_slot_and_hide_and_delete_keep_the_family() {
    let dir = Dir::new();
    let mut f = group_position();
    outlined_members(&mut f.s, f.group);
    let mut s = f.s;
    let (group, frame) = (f.group, f.members[1]);
    let before: Vec<Sheet> = f.members.iter().map(|id| own_of(&shape_of(doc(&s), *id).sheet)).collect();
    apply(&mut s, "shell-locket");
    let unit = format!("Sheet.{group}!User.DiaCraftOrgUnit");
    run(&mut s, "orgchart.picture_set", json!({"id": group, "path": png_file(&dir, "a.png", 40, 20)}));
    check_session(&s).unwrap();
    let d = doc(&s);
    assert!(own_formula(d, frame, "Width").is_some_and(|t| t.contains(&unit)), "the frame stays in the slot");
    let (fh, iw, ih) = (number_of(d, frame, "Height").unwrap(), number_of(d, frame, "ImgWidth").unwrap(), number_of(d, frame, "ImgHeight").unwrap());
    assert!(near(ih, fh) && near(iw, 2.0 * fh), "a wide picture fills the slot's height and is cropped: {iw} {ih} {fh}");
    run(&mut s, "orgchart.picture_hide", json!({"id": frame}));
    assert_eq!(number_of(doc(&s), frame, "ImgWidth"), Some(0.0));
    run(&mut s, "orgchart.picture_hide", json!({"id": frame, "hidden": false}));
    run(&mut s, "orgchart.picture_delete", json!({"id": group}));
    check_session(&s).unwrap();
    let d = doc(&s);
    assert!(shape_of(d, frame).foreign.is_none() && own_formula(d, frame, "Width").is_some_and(|t| t.contains(&unit)));
    assert_eq!(run(&mut s, "orgchart.info", json!({}))["style"], "shell-locket");
    apply(&mut s, "default");
    let d = doc(&s);
    for (id, sheet) in f.members.iter().zip(&before) {
        assert_eq!(&own_of(&shape_of(d, *id).sheet), sheet, "member {id} back as it was");
    }
}

// ----: a group's own words take text formatting ---------------------------------------------------------------

/// A cell of the shape `id`'s own `Character` row `ix`, as a number.
fn own_run(d: &Document, id: u32, ix: u32, cell: &str) -> Option<f64> {
    match shape_of(d, id).sheet.lookup(&CellAddr::in_row("Character", None, RowKey::Ix(ix), cell)) {
        Lookup::Found(c) => c.value.as_ref().and_then(Value::number),
        _ => None,
    }
}

fn near_size(inches: Option<f64>, points: f64) -> bool {
    inches.is_some_and(|v| (v * 72.0 - points).abs() < 1e-6)
}
#[test]
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a Character Style cell is a small non-negative whole number")]
fn bold_and_size_on_a_group_position_format_the_groups_own_words_in_one_undo_step() {
    let f = group_position();
    let mut s = f.s;
    let group = f.group;
    let steps = snapshot(&s).undo_steps;
    let r = run(&mut s, "text.format", json!({"ids": [group], "bold": true, "size": 14}));
    assert!(r["formatted"].as_u64().unwrap_or(0) >= 1, "{r}");
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "one undo step");
    check_session(&s).unwrap();
    let d = doc(&s);
    // The group's own words are the title, in its Character row 0 (regular by its master); the name is the `name` member's, which this fixture's
    // members (a look and a frame) do not hold. The title's row is bold and 14 points, written on the group's own sheet.
    assert_eq!(section_row_number(d, group, "Character", 0, "Style").map(|v| v as u32 & 1), Some(1), "row 0 bold");
    assert!(near_size(own_run(d, group, 0, "Size"), 14.0), "row 0: {:?}", own_run(d, group, 0, "Size"));
    assert_eq!(own_run(d, group, 0, "Style").map(|v| v as u32 & 1), Some(1), "the title's row written on the group's own sheet");
    // What the window's Font group shows for the position.
    let look = run(&mut s, "shape.formatting", json!({"ids": [group]}));
    assert_eq!((look["shapes"][0]["bold"].as_bool(), look["shapes"][0]["size"].as_f64()), (Some(true), Some(14.0)), "{look}");
    run(&mut s, "edit.undo", json!({}));
    let d = doc(&s);
    assert!(own_run(d, group, 0, "Style").is_none_or(|v| v as u32 & 1 == 0) && own_run(d, group, 0, "Size").is_none(), "undone");
}

#[test]
fn a_range_of_a_group_positions_own_words_is_formatted_and_read() {
    let f = group_position();
    let mut s = f.s;
    let group = f.group;
    run(&mut s, "shape.set_text", json!({"id": group, "text": "Ada Lovelace\nChief"}));
    run(&mut s, "text.format", json!({"ids": [group], "start": 0, "end": 3, "italic": true}));
    check_session(&s).unwrap();
    let r = run(&mut s, "shape.formatting", json!({"ids": [group], "start": 0, "end": 3}));
    assert_eq!(r["shapes"][0]["italic"].as_bool(), Some(true), "{r}");
    let r = run(&mut s, "shape.formatting", json!({"ids": [group], "start": 4, "end": 8}));
    assert_eq!(r["shapes"][0]["italic"].as_bool(), Some(false), "{r}");
    // A group with no text of its own still refuses a range, in words.
    let plain = group_position();
    let mut p = plain.s;
    crate::draw::shapeops::shapeops_cases::edit_shape(&mut p, plain.group, |g| g.text = Some(Arc::new(Text::default())));
    let err = p.execute("text.format", &json!({"ids": [plain.group], "start": 0, "end": 1, "bold": true})).unwrap_err().to_string();
    assert!(err.contains("a group holds no characters of its own"), "{err}");
}
#[test]
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a Character Style cell is a small non-negative whole number")]
fn compacts_member_words_take_bold_and_size_by_the_member_and_by_the_card() {
    let c = compact_position();
    let mut s = c.s;
    let (title, name) = (c.members[2], c.members[3]);
    run(&mut s, "text.format", json!({"ids": [name], "bold": true, "size": 12}));
    let d = doc(&s);
    assert_eq!(own_run(d, name, 0, "Style").map(|v| v as u32 & 1), Some(1));
    assert!(near_size(own_run(d, name, 0, "Size"), 12.0));
    assert!(own_run(d, title, 0, "Style").is_none(), "the title member is another shape");
    // The card named: its members' words, the title's among them.
    run(&mut s, "text.format", json!({"ids": [c.group], "italic": true}));
    let d = doc(&s);
    for member in [title, name] {
        assert_eq!(own_run(d, member, 0, "Style").map(|v| v as u32 & 2), Some(2), "member {member}");
    }
    check_session(&s).unwrap();
}
#[test]
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a Character Style cell is a small non-negative whole number")]
fn a_group_positions_formatted_words_are_kept_by_a_vsdx_round_trip() {
    let f = group_position();
    let mut s = f.s;
    run(&mut s, "text.format", json!({"ids": [f.group], "bold": true, "size": 13, "color": "#3c78d8"}));
    let dir = Dir::new();
    let path = dir.path("words.vsdx");
    let saved = run(&mut s, "file.save_as", json!({ "path": path }));
    assert_eq!((saved["checked"]["done"].as_bool(), saved["checked"]["classes"].clone()), (Some(true), json!([])), "{saved}");
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    let d = doc(&back);
    // The group's own words, the title, are its Character row 0.
    assert_eq!(section_row_number(d, f.group, "Character", 0, "Style").map(|v| v as u32 & 1), Some(1), "row 0");
    assert!(near_size(own_run(d, f.group, 0, "Size"), 13.0), "row 0");
    assert_eq!(own_run(d, f.group, 0, "Style").map(|v| v as u32 & 1), Some(1), "the title's own row came back");
    let look = run(&mut back, "shape.formatting", json!({"ids": [f.group]}));
    assert_eq!(
        (look["shapes"][0]["bold"].as_bool(), look["shapes"][0]["size"].as_f64(), look["shapes"][0]["color"].as_str()),
        (Some(true), Some(13.0), Some("#3c78d8")),
        "{look}"
    );
}

// ---- the contract (Belt's pattern) -----------------------------------------------------------

/// A shape `w` by `h` at (`x`, `y`) of its parent, of `kind`, holding its part.
fn part_shape(id: u32, kind: ShapeType, part: &str, (x, y, w, h): (f64, f64, f64, f64)) -> Shape {
    let mut shape = boxed(id, x, y, w, h);
    shape.kind = kind;
    add_user(Arc::make_mut(&mut shape.sheet), &[(PART_ROW, string(part))]);
    shape
}

/// An instance member: tied to its master's member, and kept from moving apart from its group (`LockMoveX` and `LockMoveY` 1, provisional).
fn locked_member(mut shape: Shape, master_shape: u32) -> Shape {
    shape.master_shape = Some(master_shape);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for lock in ["LockMoveX", "LockMoveY"] {
        sheet.cells.insert(CellName::new(lock), number("1"));
    }
    shape
}

/// A text of one field, `Field` row `ix`, shown as `shown`, in `Character` row 0.
fn field_text(ix: u32, shown: &str) -> Arc<Text> {
    Arc::new(Text { parts: vec![TextPart::Cp(0), TextPart::Fld { ix, text: Arc::from(shown) }], ..Text::default() })
}

/// A `Field` section of one row `ix` whose value is `formula`, shown as `shown`.
fn field_section(ix: u32, formula: &str, shown: &str) -> Section {
    let mut fields = Section::new("Field", None);
    let mut row = Row { ix: Some(ix), ..Row::default() };
    row.cells.insert(CellName::new("Value"), Cell::with_formula(formula, Some(Value::from_text(shown))).with_unit("STR"));
    fields.rows.push(Arc::new(row));
    fields
}

/// An outline the size of a shape `w` by `h`, as its own `Geometry` 0.
fn outline(w: f64, h: f64) -> Section {
    let mut section = Section::new("Geometry", Some(0));
    section.cells.insert(CellName::new("NoShow"), number("0"));
    for (ix, (kind, x, y)) in [("MoveTo", 0.0, 0.0), ("LineTo", w, 0.0), ("LineTo", w, h), ("LineTo", 0.0, 0.0)].into_iter().enumerate() {
        let mut row = Row { ix: Some(u32::try_from(ix).unwrap() + 1), row_type: Some(Arc::from(kind)), ..Row::default() };
        row.cells.insert(CellName::new("X"), Cell::constant(Value::from_text(&x.to_string())).with_unit("IN"));
        row.cells.insert(CellName::new("Y"), Cell::constant(Value::from_text(&y.to_string())).with_unit("IN"));
        section.rows.push(Arc::new(row));
    }
    section
}

/// The synthetic position to the contract: a dropped `orgchart.position` whose master's shape and
/// whose instance become a 1.625 by 0.875 in group of **a band, a group that draws itself and holds the `name` member** (its text the field `Sheet.<group>!Prop.Name`), and
/// **the `frame`, a direct member**. The group's own text is the title, the field `Prop.Title`; its master holds Hide's three formulas of over the text block and the
/// flag row at 0. Every instance member is tied to its master's, holds its own part row and `LockMoveX` and `LockMoveY` 1; the group keeps the marker and the five data rows.
pub(crate) fn belt_position() -> Belt {
    let mut s = blank_session();
    let group = id_of(&run(&mut s, "shape.drop", json!({"master": "orgchart.position", "page": 1, "x": 4.0, "y": 5.0})));
    let first = highest(doc(&s)) + 1;
    let (band, name, frame) = (first, first + 1, first + 2);
    let (band_pose, name_pose, frame_pose) = ((1.0, 0.7, 1.1, 0.16), (0.55, 0.08, 1.1, 0.16), (0.32, 0.4, 0.542, 0.542));
    s.edit("test: a position of Belt's pattern", move |d| {
        let at = d.find_shape(Owner::Page(1), group).unwrap();
        let master = d.shape(&at).unwrap().master.unwrap();
        let m = d.masters.iter().position(|m| m.id == master).unwrap();
        let master = Arc::make_mut(d.masters.get_mut(m).unwrap());
        let shape = Arc::make_mut(master.shapes.get_mut(0).unwrap());
        let (m_band, m_name, m_frame) = (shape.id + 1, shape.id + 2, shape.id + 3);
        let mut in_band = part_shape(m_band, ShapeType::Group, "look", band_pose);
        Arc::make_mut(&mut in_band.sheet).sections.push(Arc::new(outline(band_pose.2, band_pose.3)));
        in_band.children = ShapeList::from_vec(vec![Arc::new(part_shape(m_name, ShapeType::Shape, "name", name_pose))]);
        // The picture member draws no frame (its outline's `NoShow` 1) and holds the picture box from the drop.
        let mut in_frame = part_shape(m_frame, ShapeType::Shape, "frame", frame_pose);
        {
            let sheet = Arc::make_mut(&mut in_frame.sheet);
            let mut hidden_outline = outline(frame_pose.2, frame_pose.3);
            hidden_outline.cells.insert(CellName::new("NoShow"), number("1"));
            sheet.sections.push(Arc::new(hidden_outline));
            put_cells(sheet, &[("ImgOffsetX", 0.0), ("ImgOffsetY", 0.0)]);
            sheet
                .cells
                .insert(CellName::new("ImgWidth"), Cell::with_formula("Width", Some(Value::from_text(&frame_pose.2.to_string()))).with_unit("IN"));
            sheet
                .cells
                .insert(CellName::new("ImgHeight"), Cell::with_formula("Height", Some(Value::from_text(&frame_pose.3.to_string()))).with_unit("IN"));
        }
        shape.kind = ShapeType::Group;
        shape.children = ShapeList::from_vec(vec![Arc::new(in_band), Arc::new(in_frame)]);
        // The master holds Hide's rule over its own text block (Belt's numbers) and the flag at 0.
        let sheet = Arc::make_mut(&mut shape.sheet);
        let hide = |hidden: &str, shown: f64| {
            Cell::with_formula(&format!("IF(User.DiaCraftOrgPictureHidden=1,{hidden},{shown})"), Some(Value::from_text(&shown.to_string())))
                .with_unit("IN")
        };
        sheet.cells.insert(CellName::new("TxtPinX"), hide("Width*0.5", 0.7448));
        sheet.cells.insert(CellName::new("TxtWidth"), hide("Width", 0.8802));
        sheet.cells.insert(CellName::new("TxtLocPinX"), hide("TxtWidth*0.5", 0.0));
        add_user(sheet, &[("DiaCraftOrgPictureHidden", number("0"))]);
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        let instance = Arc::make_mut(page.shapes.get_mut(usize::try_from(at.path[0]).unwrap()).unwrap());
        instance.kind = ShapeType::Group;
        let sheet = Arc::make_mut(&mut instance.sheet);
        put_cells(sheet, &[("Width", CARD.0), ("Height", CARD.1), ("LocPinX", CARD.0 / 2.0), ("LocPinY", CARD.1 / 2.0)]);
        sheet.cells.insert(CellName::new("DisplayMode"), number("1"));
        sheet.cells.insert(CellName::new("SelectMode"), number("1"));
        // The group's own text is the title: its `Field` row 0 is `Prop.Title`.
        sheet.sections.push(Arc::new(field_section(0, "Prop.Title", "Position")));
        instance.text = Some(field_text(0, "Position"));
        let mut own_name = locked_member(part_shape(name, ShapeType::Shape, "name", name_pose), m_name);
        Arc::make_mut(&mut own_name.sheet).sections.push(Arc::new(field_section(0, &format!("Sheet.{group}!Prop.Name"), "Name")));
        own_name.text = Some(field_text(0, "Name"));
        let mut own_band = locked_member(part_shape(band, ShapeType::Group, "look", band_pose), m_band);
        own_band.children = ShapeList::from_vec(vec![Arc::new(own_name)]);
        // Hide and Delete shrink the picture member to nothing at the card's left edge, half way up: its pose ties to the group's flag, as the drop writes it.
        let mut own_frame = locked_member(part_shape(frame, ShapeType::Shape, "frame", frame_pose), m_frame);
        {
            let sheet = Arc::make_mut(&mut own_frame.sheet);
            let flag = format!("Sheet.{group}!User.DiaCraftOrgPictureHidden=1");
            let tie = |hidden: &str, shown: f64| {
                Cell::with_formula(&format!("IF({flag},{hidden},{shown})"), Some(Value::from_text(&shown.to_string()))).with_unit("IN")
            };
            sheet.cells.insert(CellName::new("Width"), tie("0", frame_pose.2));
            sheet.cells.insert(CellName::new("Height"), tie("0", frame_pose.3));
            sheet.cells.insert(CellName::new("PinX"), tie("0", frame_pose.0));
            sheet.cells.insert(CellName::new("PinY"), tie(&format!("Sheet.{group}!Height*0.5"), frame_pose.1));
            sheet.cells.insert(
                CellName::new("LocPinX"),
                Cell::with_formula("Width*0.5", Some(Value::from_text(&(frame_pose.2 / 2.0).to_string()))).with_unit("IN"),
            );
            sheet.cells.insert(
                CellName::new("LocPinY"),
                Cell::with_formula(&format!("IF({flag},0,Height*0.5)"), Some(Value::from_text(&(frame_pose.3 / 2.0).to_string()))).with_unit("IN"),
            );
        }
        instance.children = ShapeList::from_vec(vec![Arc::new(own_band), Arc::new(own_frame)]);
        Ok(())
    })
    .unwrap();
    Belt { s, group, band, name, frame }
}

/// What the shape `id`'s text shows: its characters and its fields' shown forms.
fn shown(d: &Document, id: u32) -> String {
    shape_of(d, id)
        .text
        .as_ref()
        .map(|t| {
            t.parts
                .iter()
                .map(|p| match p {
                    TextPart::Chars(c) => c.to_string(),
                    TextPart::Fld { text, .. } => text.to_string(),
                    _ => String::new(),
                })
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn the_fixture_of_belts_pattern_is_a_sound_position() {
    let b = belt_position();
    check_session(&b.s).unwrap();
    let d = doc(&b.s);
    assert_eq!(kinds(d), [(b.group, "Position".to_owned())]);
    assert_eq!((shown(d, b.group), shown(d, b.name)), ("Position".to_owned(), "Name".to_owned()));
}

#[test]
fn the_parts_of_belts_tree_are_read_at_depth_and_the_frame_is_direct() {
    let b = belt_position();
    let d = doc(&b.s);
    let at = at_of(d, b.group);
    let parts = org_group::parts(d, &at);
    assert_eq!(
        parts.members.iter().map(|m| (m.id, m.part, m.depth)).collect::<Vec<_>>(),
        [(b.band, Part::Look, 1), (b.name, Part::Name, 2), (b.frame, Part::Frame, 1)]
    );
    assert!(!parts.is_capped());
    let homes = org_group::text_homes(d, &at);
    assert_eq!(
        (homes.name.at.clone(), homes.title.at.clone()),
        (at_of(d, b.name), at.clone()),
        "a mixed home: the name a member's, the title the group's"
    );
    assert!(homes.name.field && homes.title.field, "both are fields");
    assert!(homes.on(&at) && homes.members(&at).len() == 1);
}

/// A group of `depth` levels below the top shape: each level one group, the last holding a `name` member; the top a position group of `id`.
fn nested(id: u32, depth: u32) -> Shape {
    let mut inner = member(id * 100 + depth, Some("name"));
    for level in (1..depth).rev() {
        let mut g = group(id * 100 + level, 0.5, 0.5, vec![inner], &[]);
        g.kind = ShapeType::Group;
        add_user(Arc::make_mut(&mut g.sheet), &[(PART_ROW, string("look"))]);
        inner = g;
    }
    group(id, 2.0, 5.0, vec![inner, member(id * 100 + 50, Some("frame"))], &[("DiaCraftOrgPosition", string("Position"))])
}

#[test]
fn parts_are_read_four_levels_deep_and_sixty_four_shapes_at_most() {
    // The name three levels down (the reference's Belt: group › 2 › 3 › 6) is read.
    let d = page_of(vec![nested(10, 3)], Vec::new());
    let parts = org_group::parts(&d, &top(0));
    assert_eq!(parts.name().map(|m| (m.id, m.depth)), Some((1003, 3)));
    assert_eq!(parts.frame().map(|m| m.id), Some(1050));
    assert!(!parts.is_capped());
    // Four levels are read; a fifth is drawing only, and the position is capped.
    let d = page_of(vec![nested(10, 4)], Vec::new());
    assert_eq!(org_group::parts(&d, &top(0)).name().map(|m| m.depth), Some(4));
    let d = page_of(vec![nested(10, 5)], Vec::new());
    let parts = org_group::parts(&d, &top(0));
    assert!(parts.name().is_none() && parts.is_capped(), "{:?}", parts.members.iter().map(|m| (m.id, m.depth)).collect::<Vec<_>>());
    // A tree of 70 shapes: 64 read.
    let bands: Vec<Shape> = (0..7)
        .map(|k| {
            let mut g = group(200 + k, 0.5, 0.5, (0..9).map(|j| member(2000 + k * 10 + j, Some("look"))).collect(), &[]);
            g.kind = ShapeType::Group;
            g
        })
        .collect();
    let d = page_of(vec![group(20, 2.0, 5.0, bands, &[])], Vec::new());
    let parts = org_group::parts(&d, &top(0));
    assert_eq!(parts.members.len(), MAX_PART_SHAPES);
    assert!(parts.is_capped());
}

#[test]
fn a_shape_data_edit_shows_the_new_name_on_the_nested_member_in_the_same_step() {
    let mut b = belt_position();
    let steps = snapshot(&b.s).undo_steps;
    run(&mut b.s, "shapedata.set", json!({"id": b.group, "row": "Name", "value": "Ada Lovelace"}));
    run(&mut b.s, "shapedata.set", json!({"id": b.group, "row": "Title", "value": "Chief Engineer"}));
    assert_eq!(snapshot(&b.s).undo_steps, steps + 2);
    let d = doc(&b.s);
    assert_eq!((shown(d, b.name), shown(d, b.group)), ("Ada Lovelace".to_owned(), "Chief Engineer".to_owned()));
    check_session(&b.s).unwrap();
    run(&mut b.s, "edit.undo", json!({}));
    run(&mut b.s, "edit.undo", json!({}));
    let d = doc(&b.s);
    assert_eq!((shown(d, b.name), shown(d, b.group)), ("Name".to_owned(), "Position".to_owned()), "one undo each gives the words back");
}

#[test]
fn hide_picture_widens_the_groups_words_by_the_masters_formulas_and_show_gives_them_back() {
    let dir = Dir::new();
    let mut b = belt_position();
    run(&mut b.s, "orgchart.picture_set", json!({"id": b.group, "path": png_file(&dir, "a.png", 20, 20)}));
    let block = |d: &Document| ["TxtPinX", "TxtWidth", "TxtLocPinX"].map(|n| number_of(d, b.group, n).unwrap());
    let near4 = |a: [f64; 3], b: [f64; 3]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-4);
    assert!(near4(block(doc(&b.s)), [0.7448, 0.8802, 0.0]), "{:?}", block(doc(&b.s)));
    run(&mut b.s, "orgchart.picture_hide", json!({"id": b.group}));
    assert!(near4(block(doc(&b.s)), [0.8125, 1.625, 0.8125]), "hidden: {:?}", block(doc(&b.s)));
    run(&mut b.s, "orgchart.picture_hide", json!({"id": b.group, "hidden": false}));
    assert!(near4(block(doc(&b.s)), [0.7448, 0.8802, 0.0]), "shown: {:?}", block(doc(&b.s)));
    check_session(&b.s).unwrap();
}

#[test]
fn every_family_hides_belts_band_poses_its_nested_name_and_fits_both_homes_to_one_size() {
    let mut b = belt_position();
    // The card's own flag at 0, as Insert Picture writes it: a family's master holds it at 1, and the default style gives the
    // card that master, so a card that left its picture's place to its master would come back without it.
    run(&mut b.s, "sheet.set_cell", json!({"id": b.group, "cell": "User.DiaCraftOrgPictureHidden", "formula": "0"}));
    let before: Vec<Sheet> = [b.band, b.name, b.frame].iter().map(|id| own_of(&shape_of(doc(&b.s), *id).sheet)).collect();
    let tie = format!("-(Sheet.{}!PinX-Sheet.{}!LocPinX)", b.band, b.band);
    for (id, _) in families(&mut b.s) {
        apply(&mut b.s, &id);
        check_session(&b.s).unwrap();
        let d = doc(&b.s);
        assert_eq!(section_number(d, b.band, "Geometry", 0, "NoShow"), Some(1.0), "{id}: the band hidden");
        assert_eq!(number_of(d, b.band, "HideText"), Some(1.0), "{id}");
        assert!(number_of(d, b.name, "HideText").is_none_or(|v| v == 0.0), "{id}: the name shown");
        let pin = own_formula(d, b.name, "PinX").unwrap_or_default();
        assert!(pin.contains(&format!("Sheet.{}!", b.group)) && pin.contains(&tie), "{id}: posed through the band: {pin}");
        // The name stands in the upper half of the words block, the title's block in the lower half.
        let (band_y, band_loc) = (number_of(d, b.band, "PinY").unwrap(), number_of(d, b.band, "LocPinY").unwrap());
        let name_y = number_of(d, b.name, "PinY").unwrap() + band_y - band_loc;
        assert!(name_y > number_of(d, b.group, "TxtPinY").unwrap(), "{id}: the name over the title: {name_y}");
        let (group_size, name_size) = (own_run(d, b.group, 0, "Size"), own_run(d, b.name, 0, "Size"));
        assert!(group_size.is_some() && group_size == name_size, "{id}: one fitted size: {group_size:?} {name_size:?}");
    }
    apply(&mut b.s, "default");
    let d = doc(&b.s);
    for (id, sheet) in [b.band, b.name, b.frame].iter().zip(&before) {
        assert_eq!(&own_of(&shape_of(d, *id).sheet), sheet, "shape {id} back as it was");
    }
}

#[test]
fn a_turned_band_refuses_a_family_in_words() {
    let mut b = belt_position();
    crate::draw::shapeops::shapeops_cases::edit_shape(&mut b.s, b.band, |m| {
        Arc::make_mut(&mut m.sheet).cells.insert(CellName::new("Angle"), Cell::constant(Value::from_text("0.2")).with_unit("RAD"));
    });
    let before = doc(&b.s).clone();
    let err = b.s.execute("orgchart.change_style", &json!({"style": "tide-ledger", "page": 1})).unwrap_err().to_string();
    assert!(err.contains(&b.band.to_string()) && err.contains("turned or flipped"), "{err}");
    assert!(*doc(&b.s) == before);
}

// ---- on a group's master: the sizes a position drops with are its master's ---------------------

/// The size of the `Character` row `ix` of the master shape the position `group` stands for, in inches.
fn master_run(d: &Document, group: u32, ix: u32) -> Option<f64> {
    let master = shape_of(d, group).master?;
    let shape = d.masters.iter().find(|m| m.id == master)?.shapes.get(0)?.clone();
    match shape.sheet.lookup(&CellAddr::in_row("Character", None, RowKey::Ix(ix), "Size")) {
        Lookup::Found(c) => c.value.as_ref().and_then(Value::number),
        _ => None,
    }
}

#[test]
fn a_guard_at_the_size_the_master_drops_a_run_with_refuses_a_family() {
    // The group's title is its text's row 0, whose size the master gives (10 pt on this master's row 0): a `GUARD` at that size is a size a family is to set, so
    // the family is refused ((5)), whatever size the 0.2.5 masters dropped a title with.
    let mut b = belt_position();
    let master = master_run(doc(&b.s), b.group, 0).unwrap();
    let points = (master * 72.0).round();
    run(&mut b.s, "sheet.set_cell", json!({"id": b.group, "cell": "Char.Size", "formula": format!("GUARD({points} pt)")}));
    let before = doc(&b.s).clone();
    let e = b.s.execute("orgchart.change_style", &json!({"style": "tide-ledger", "page": 1})).unwrap_err().to_string();
    assert!(e.contains("GUARD") && e.contains(&b.group.to_string()), "{e}");
    assert!(*doc(&b.s) == before);
}

#[test]
fn a_run_split_off_after_a_family_takes_the_masters_size_back_where_the_master_has_no_row_for_it() {
    // A master whose text has one row, as the shipped groups have: the run split off after the family has no master row to inherit, so the default gives it the
    // master's own size for its line, never no size at all.
    let mut b = belt_position();
    let group = b.group;
    b.s.edit("test: a master of one run", move |d| {
        let at = d.find_shape(Owner::Page(1), group).unwrap();
        let master = d.shape(&at).unwrap().master.unwrap();
        let m = d.masters.iter().position(|m| m.id == master).unwrap();
        let master = Arc::make_mut(d.masters.get_mut(m).unwrap());
        let shape = Arc::make_mut(master.shapes.get_mut(0).unwrap());
        let sheet = Arc::make_mut(&mut shape.sheet);
        for section in sheet.sections.iter_mut().filter(|s| s.name.as_str() == "Character") {
            Arc::make_mut(section).retain_rows(|row| row.ix == Some(0));
        }
        Ok(())
    })
    .unwrap();
    let master = master_run(doc(&b.s), group, 0).unwrap();
    apply(&mut b.s, "tide-ledger");
    run(&mut b.s, "shape.set_text", json!({"id": group, "text": "Jo\nHead"}));
    run(&mut b.s, "text.format", json!({"ids": [group], "start": 3, "end": 7, "italic": true}));
    apply(&mut b.s, "default");
    check_session(&b.s).unwrap();
    let d = doc(&b.s);
    let rows: Vec<u32> = shape_of(d, group)
        .sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "Character")
        .flat_map(|s| s.rows.iter().filter_map(|r| r.ix))
        .collect();
    assert!(rows.iter().any(|ix| *ix > 0), "the split run has a row of its own: {rows:?}");
    for ix in rows {
        let size = section_row_number(d, group, "Character", ix, "Size");
        assert!(size.is_some_and(|v| (v - master).abs() < 1e-6), "row {ix}: {size:?}, the master's {master}");
    }
}

// ----: the crop, and Hide, Show and Delete through the group's flag -------------------------------------------

/// The picture member's pose and box, as numbers: `Width`, `Height`, `PinX`, `PinY`, `ImgOffsetX`, `ImgOffsetY`, `ImgWidth`, `ImgHeight`.
fn frame_state(d: &Document, frame: u32) -> [f64; 8] {
    ["Width", "Height", "PinX", "PinY", "ImgOffsetX", "ImgOffsetY", "ImgWidth", "ImgHeight"].map(|n| number_of(d, frame, n).unwrap_or(f64::NAN))
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn a_picture_fills_the_shorter_side_of_the_frame_centred_and_cropped() {
    // A picture wider than tall takes the box's height and its own width beyond the box, centred (ImgOffsetX negative); the renderer cuts it to the frame.
    let dir = Dir::new();
    let mut b = belt_position();
    run(&mut b.s, "orgchart.picture_set", json!({"id": b.group, "path": png_file(&dir, "wide.png", 40, 30)}));
    let [w, h, _, _, ox, oy, iw, ih] = frame_state(doc(&b.s), b.frame);
    assert!(close(ih, h) && close(iw, h * 40.0 / 30.0) && close(ox, (w - iw) / 2.0) && ox < 0.0 && close(oy, 0.0), "wide: {iw} {ih} {ox} {oy}");
    // A picture taller than wide: its width fills the box, its height beyond it, cut one to three, top to bottom.
    run(&mut b.s, "orgchart.picture_set", json!({"id": b.group, "path": png_file(&dir, "tall.png", 30, 40)}));
    let [w, h, _, _, ox, oy, iw, ih] = frame_state(doc(&b.s), b.frame);
    assert!(close(iw, w) && close(ih, w * 40.0 / 30.0) && close(oy, (h - ih) * 0.75) && oy < 0.0 && close(ox, 0.0), "tall: {iw} {ih} {ox} {oy}");
    check_session(&b.s).unwrap();
}

#[test]
fn a_portrait_picture_is_cut_one_to_three_and_a_landscape_one_stays_centred() {
    // The plan's numbers on Belt's 0.542 in frame: a picture 1 wide to 2 high gives ImgOffsetY -0.4063 in (a quarter of what passes the frame
    // above it, three quarters below), one 2 wide to 1 high ImgOffsetX -0.2708 in (centred).
    let dir = Dir::new();
    let mut b = belt_position();
    run(&mut b.s, "orgchart.picture_set", json!({"id": b.group, "path": png_file(&dir, "portrait.png", 20, 40)}));
    let [_, h, _, _, ox, oy, _, ih] = frame_state(doc(&b.s), b.frame);
    assert!((oy + 0.4063).abs() < 1e-3 && close(oy, (h - ih) * 0.75) && close(ox, 0.0), "portrait: {ox} {oy}");
    let formula = shape_of(doc(&b.s), b.frame).sheet.cell("ImgOffsetY").and_then(|c| c.formula.text().map(str::to_owned));
    assert_eq!(formula.as_deref(), Some("(Height-ImgHeight)*0.75"), "the offset follows a resize");
    run(&mut b.s, "orgchart.picture_set", json!({"id": b.group, "path": png_file(&dir, "landscape.png", 40, 20)}));
    let [w, _, _, _, ox, oy, iw, _] = frame_state(doc(&b.s), b.frame);
    assert!((ox + 0.2708).abs() < 1e-3 && close(ox, (w - iw) * 0.5) && close(oy, 0.0), "landscape: {ox} {oy}");
    // The Coin frame (1.2462 x 0.7462 in, wider than tall): a square picture fills its width and is centred top and bottom
    // (ImgOffsetY -0.25 in); one 1 wide to 3 high fills its width too and is cut one to three (ImgOffsetY -2.2442 in). Built as the cases above, with the frame at Coin's size.
    let mut c = belt_position();
    for (cell, formula) in [("Width", "1.2462 in"), ("Height", "0.7462 in")] {
        run(&mut c.s, "sheet.set_cell", json!({"id": c.frame, "cell": cell, "formula": formula}));
    }
    let [w, h, ..] = frame_state(doc(&c.s), c.frame);
    assert!((w - 1.2462).abs() < 1e-4 && (h - 0.7462).abs() < 1e-4, "Coin's frame: {w} {h}");
    run(&mut c.s, "orgchart.picture_set", json!({"id": c.group, "path": png_file(&dir, "coin-square.png", 96, 96)}));
    let [_, _, _, _, ox, oy, iw, ih] = frame_state(doc(&c.s), c.frame);
    assert!(
        ox.abs() < 1e-4 && (iw - 1.2462).abs() < 1e-4 && (ih - 1.2462).abs() < 1e-4 && (oy + 0.25).abs() < 1e-4,
        "coin square: {ox} {oy} {iw} {ih}"
    );
    run(&mut c.s, "orgchart.picture_set", json!({"id": c.group, "path": png_file(&dir, "coin-portrait.png", 40, 120)}));
    let [_, _, _, _, ox, oy, iw, ih] = frame_state(doc(&c.s), c.frame);
    assert!(
        ox.abs() < 1e-4 && (iw - 1.2462).abs() < 1e-4 && (ih - 3.7385).abs() < 1e-4 && (oy + 2.2442).abs() < 1e-4,
        "coin 1:3: {ox} {oy} {iw} {ih}"
    );
    check_session(&c.s).unwrap();
}

#[test]
fn hide_shrinks_the_picture_member_to_nothing_and_show_gives_it_back() {
    let dir = Dir::new();
    let mut b = belt_position();
    run(&mut b.s, "orgchart.picture_set", json!({"id": b.group, "path": png_file(&dir, "a.png", 20, 20)}));
    let shown = frame_state(doc(&b.s), b.frame);
    run(&mut b.s, "orgchart.picture_hide", json!({"id": b.group}));
    let [w, h, x, y, _, _, iw, ih] = frame_state(doc(&b.s), b.frame);
    assert!(close(w, 0.0) && close(h, 0.0) && close(x, 0.0) && close(y, CARD.1 / 2.0), "hidden: 0 x 0 at the left edge half way up: {w} {h} {x} {y}");
    assert!(close(iw, 0.0) && close(ih, 0.0));
    run(&mut b.s, "orgchart.picture_hide", json!({"id": b.group, "hidden": false}));
    let back = frame_state(doc(&b.s), b.frame);
    assert!(back.iter().zip(shown).all(|(a, b)| close(*a, b)), "shown again: {back:?} {shown:?}");
}

#[test]
fn delete_leaves_the_member_as_hidden_and_insert_after_delete_takes_the_full_size() {
    let dir = Dir::new();
    let mut b = belt_position();
    run(&mut b.s, "orgchart.picture_set", json!({"id": b.group, "path": png_file(&dir, "a.png", 20, 20)}));
    let shown = frame_state(doc(&b.s), b.frame);
    run(&mut b.s, "orgchart.picture_delete", json!({"id": b.group}));
    check_session(&b.s).unwrap();
    let d = doc(&b.s);
    let frame = shape_of(d, b.frame);
    assert!(frame.foreign.is_none() && frame.kind == ShapeType::Shape, "no picture, a plain shape");
    assert!(
        ["ImgOffsetX", "ImgOffsetY", "ImgWidth", "ImgHeight"]
            .iter()
            .all(|n| frame.sheet.cell(n).is_none_or(|c| matches!(c.formula, diacraft_doc::FormulaSlot::Inherit))),
        "no picture box of its own (the master's, worked out, may be held)"
    );
    assert_eq!(flag_of(d, b.group), Some(1.0), "Delete writes the flag 1");
    let [w, h, x, _, ..] = frame_state(d, b.frame);
    assert!(close(w, 0.0) && close(h, 0.0) && close(x, 0.0), "0 x 0 as hidden: {w} {h}");
    let info = run(&mut b.s, "orgchart.info", json!({"ids": [b.group]}));
    assert_eq!(info["selected"][0]["picture"], json!({"has": false, "hidden": false}), "hidden only with a picture: {info}");
    // Insert after Delete finds the member's shown size: placed, not held.
    let r = run(&mut b.s, "orgchart.picture_set", json!({"id": b.group, "path": png_file(&dir, "b.png", 20, 20)}));
    assert!(r.get("note").is_none(), "placed at its full size: {r}");
    let again = frame_state(doc(&b.s), b.frame);
    assert!(again.iter().zip(shown).all(|(a, b)| close(*a, b)), "{again:?} {shown:?}");
    assert_eq!(flag_of(doc(&b.s), b.group), Some(0.0));
}

#[test]
fn a_hidden_picture_carried_to_belts_frame_is_placed_and_stays_hidden() {
    let mut b = belt_position();
    let done = with_doc(&mut b.s, |d| {
        let at = at_of(d, b.group);
        org_group::carry_picture(d, 1, &org_group::Carried { foreign: png_picture(40, 30), hidden: true }, &at)
    });
    assert_eq!(done, org_group::Carry::Placed, "the member's shown size, not the hidden 0 x 0");
    let d = doc(&b.s);
    assert_eq!(flag_of(d, b.group), Some(1.0));
    let [w, h, ..] = frame_state(d, b.frame);
    assert!(close(w, 0.0) && close(h, 0.0), "hidden: {w} {h}");
    let info = run(&mut b.s, "orgchart.info", json!({"ids": [b.group]}));
    assert_eq!(info["selected"][0]["picture"], json!({"has": true, "hidden": true}), "{info}");
}

#[test]
fn under_a_family_hide_and_delete_keep_the_slots_pose_and_hide_takes_the_box_to_nothing() {
    let dir = Dir::new();
    let mut b = belt_position();
    apply(&mut b.s, "shell-locket");
    run(&mut b.s, "orgchart.picture_set", json!({"id": b.group, "path": png_file(&dir, "a.png", 20, 20)}));
    let posed = frame_state(doc(&b.s), b.frame);
    assert!(posed[0] > 0.0 && posed[6] > 0.0, "in the slot: {posed:?}");
    run(&mut b.s, "orgchart.picture_hide", json!({"id": b.group}));
    let hidden = frame_state(doc(&b.s), b.frame);
    assert!(hidden[..4].iter().zip(&posed[..4]).all(|(a, b)| close(*a, *b)), "the slot's pose kept: {hidden:?} {posed:?}");
    assert!(close(hidden[6], 0.0) && close(hidden[7], 0.0), "the picture box at nothing");
    run(&mut b.s, "orgchart.picture_delete", json!({"id": b.group}));
    check_session(&b.s).unwrap();
    let deleted = frame_state(doc(&b.s), b.frame);
    assert!(deleted[..4].iter().zip(&posed[..4]).all(|(a, b)| close(*a, *b)), "the slot's pose kept: {deleted:?}");
    assert!(shape_of(doc(&b.s), b.frame).foreign.is_none());
}

/// A frame known only by the picture it holds (a reference drawing's position: no part row) is still the frame after Delete Picture, so Insert Picture
/// puts the next one on it.
#[test]
fn an_untagged_picture_frame_is_still_the_frame_after_delete_picture() {
    let dir = Dir::new();
    let f = position_group(&[(Some("look"), None), (None, None)]);
    let mut s = f.s;
    let (group, frame) = (f.group, f.members[1]);
    crate::draw::shapeops::shapeops_cases::edit_shape(&mut s, frame, |m| {
        m.kind = ShapeType::Foreign;
        m.foreign = Some(picture());
    });
    assert_eq!(org_group::parts(doc(&s), &at_of(doc(&s), group)).frame().map(|m| m.id), Some(frame), "the picture makes it the frame");
    let r = run(&mut s, "orgchart.picture_delete", json!({"id": group}));
    assert_eq!(r["deleted"].as_bool(), Some(true), "{r}");
    assert_eq!(org_group::parts(doc(&s), &at_of(doc(&s), group)).frame().map(|m| m.id), Some(frame), "the frame is still the frame with no picture");
    let r = run(&mut s, "orgchart.picture_set", json!({"id": group, "path": png_file(&dir, "again.png", 20, 30)}));
    assert_eq!(r["id"].as_u64(), Some(u64::from(group)), "{r}");
    assert!(shape_of(doc(&s), frame).foreign.is_some(), "the picture is on the frame again");
    check_session(&s).unwrap();
}

/// Members deleted from their master take no place among the shapes whose parts are read, and a walk that leaves some out says so.
#[test]
fn deleted_members_take_no_place_among_the_parts_read_and_a_cut_is_reported() {
    let nest = |deleted: usize, live: usize| {
        let mut inner = Vec::new();
        for k in 0..deleted {
            let mut one = member(100 + u32::try_from(k).unwrap(), None);
            one.del = true;
            inner.push(Arc::new(one));
        }
        for k in 0..live {
            let part = if k + 1 == live { Some("name") } else { None };
            inner.push(Arc::new(member(500 + u32::try_from(k).unwrap(), part)));
        }
        let mut holder = member(2, None);
        holder.kind = ShapeType::Group;
        holder.children = ShapeList::from_vec(inner);
        page_of(vec![group(1, 3.0, 3.0, vec![holder], &[])], Vec::new())
    };
    // Sixty-four deleted members before the name: the name is read.
    let d = nest(64, 1);
    let found = org_group::parts(&d, &top(0));
    assert!(found.name().is_some(), "the name past the deleted members is read: {found:?}");
    assert!(!found.beyond, "{found:?}");
    // One more live member than the walk reads, and a deleted one in the way: the walk says it left shapes out.
    let d = nest(1, MAX_PART_SHAPES + 1);
    assert!(org_group::parts(&d, &top(0)).beyond, "a cut walk says so");
}
