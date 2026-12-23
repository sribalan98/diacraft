//! Shapes, their masters, and the connections between them.

use diacraft_doc::ShapeType;

use crate::support::{document, open, shapes, value, with_shapes};

const BOX: &str = "<Masters><Master ID='2' NameU='Box' Name='Box' Prompt='p' IconSize='1' BaseID='{b}' PatternFlags='0'><Shapes><Shape ID='5' Type='Shape'/></Shapes></Master></Masters>";

const GROUP: &str = "<Masters><Master ID='0' NameU='G'><Shapes><Shape ID='5' Type='Group'><Shapes><Shape ID='6' Type='Shape'/><Shape ID='7' Type='Shape'/></Shapes></Shape></Shapes></Master></Masters>";

const LINE: &str = "<Shape ID='1' Type='Shape' NameU='Box'/><Shape ID='3' Type='Shape' NameU='Wire'><XForm1D><BeginX>1</BeginX><BeginY>1</BeginY><EndX>2</EndX><EndY>1</EndY></XForm1D></Shape>";

/// A type the format does not have is read by what the shape holds.
#[test]
fn a_shape_s_type_is_its_word_or_what_it_holds() {
    let opened = shapes(
        "<Shape ID='1' Type='Rectangle'/><Shape ID='2' Name='L' NameU='U' UniqueID='{1}'><Shapes><Shape ID='3'/></Shapes></Shape><Shape ID='4' Type='Guide'/>",
    );
    assert_eq!(opened.top(1).kind, ShapeType::Shape);
    let group = opened.top(2);
    assert_eq!((&group.kind, group.name.as_deref(), group.name_u.as_deref()), (&ShapeType::Group, Some("L"), Some("U")));
    assert_eq!(group.raw.get("UniqueID"), Some("{1}"));
    assert_eq!(group.children.get(0).unwrap().id, 3);
    assert_eq!(opened.top(4).kind, ShapeType::Guide);
    opened.counted(&[("vdx_value_invalid", 1, &["Type=Rectangle"])]);
}

/// An instance names its master, and one that names none is a plain shape.
#[test]
fn an_instance_has_its_master_and_a_missing_one_is_told_once() {
    let opened =
        open(&with_shapes(BOX, "<Shape ID='1' Master='2'/><Shape ID='4' Master='9'><Shapes><Shape ID='6' MasterShape='5'/></Shapes></Shape>"));
    assert_eq!((opened.top(1).master, opened.top(1).master_shape), (Some(2), None));
    let plain = opened.top(4);
    assert_eq!((plain.master, plain.children.get(0).unwrap().master_shape), (None, None));
    opened.counted(&[("vdx_master_missing", 1, &["9"])]);
    let master = opened.doc.master(2).unwrap();
    assert_eq!((master.name_u.as_deref(), master.raw.get("Prompt"), master.raw.get("BaseID")), (Some("Box"), Some("p"), Some("{b}")));
    assert_eq!((master.raw.get("IconSize"), master.pattern_flags), (Some("1"), Some(0)));
}

/// An instance that lists fewer members than its master has is counted, and one that lists them all is not.
#[test]
fn a_sparse_instance_is_told_by_its_master_s_name() {
    let opened = open(&with_shapes(GROUP, "<Shape ID='1' Master='0'/><Shape ID='4' Master='0'/>"));
    assert_eq!(opened.page().shapes.len(), 2);
    opened.counted(&[("vdx_instance_sparse", 2, &["G"])]);
    let whole =
        "<Shape ID='1' Master='0' Type='Group'><Shapes><Shape ID='2' MasterShape='6'/><Shape ID='3' MasterShape='7' Del='1'/></Shapes></Shape>";
    let opened = open(&with_shapes(GROUP, whole));
    let members = &opened.top(1).children;
    assert_eq!(members.len(), 1, "a deleted member is no shape of the new drawing");
    assert_eq!(members.get(0).unwrap().master_shape, Some(6));
    opened.counted(&[]);
    let opened = open(&with_shapes(GROUP, &whole.replace("MasterShape='6'", "MasterShape='8'")));
    assert_eq!(opened.top(1).children.get(0).unwrap().master_shape, None);
    opened.counted(&[("vdx_master_missing", 1, &["8"])]);
}

/// A master with two shapes at the top has instances that are groups made for it.
#[test]
fn an_instance_of_a_master_of_several_shapes_is_a_group() {
    let masters = "<Masters><Master ID='0' NameU='Two'><Shapes><Shape ID='5' Type='Shape'/><Shape ID='6' Type='Shape'/></Shapes></Master></Masters>";
    let opened = open(&with_shapes(masters, "<Shape ID='1' Master='0'/>"));
    assert_eq!(opened.top(1).kind, ShapeType::Group);
    opened.counted(&[("vdx_instance_sparse", 1, &["Two"])]);
}

/// Shapes that share a number are both kept, and two lists of shapes are one.
#[test]
fn no_shape_is_lost_to_a_repeated_number_or_a_second_list() {
    let opened = open(&document(
        "<Pages><Page ID='0'><Shapes><Shape ID='1' Type='Shape' NameU='a'/><Shape ID='1' Type='Shape' NameU='b'/></Shapes>\
         <Shapes><Shape ID='2' Type='Group'><Shapes><Shape ID='3' Type='Shape'/></Shapes><Shapes><Shape ID='4' Type='Shape'/></Shapes></Shape></Shapes></Page></Pages>",
    ));
    let ids: Vec<u32> = opened.page().shapes.iter().map(|shape| shape.id).collect();
    assert_eq!(ids, [1, 1, 2]);
    assert_eq!(opened.top(2).children.len(), 2);
    opened.counted(&[]);
}

/// The three texts about a shape are told when they hold something.
#[test]
fn the_texts_about_a_shape_are_told_when_they_are_not_empty() {
    let opened = shapes("<Shape ID='1' Type='Shape'><Data1>x</Data1><Data2/><Data3></Data3></Shape>");
    opened.counted(&[("vdx_element_unknown", 1, &["Data1"])]);
}

fn connected(line: &str, connects: &str) -> crate::support::Opened {
    open(&document(&format!("<Pages><Page ID='0'><Connects>{connects}</Connects><Shapes>{line}</Shapes></Page></Pages>")))
}

/// A connection of two shapes of the page is kept, one that names no shape is told, and so is an end no formula glues.
#[test]
fn a_connection_is_kept_between_shapes_there_are() {
    let opened = connected(
        LINE,
        "<Connect FromSheet='3' FromCell='BeginX' FromPart='9' ToSheet='1' ToCell='PinX' ToPart='3'/><Connect FromSheet='3' FromCell='EndX' FromPart='12' ToSheet='99' ToPart='3'/>",
    );
    assert_eq!(opened.page().connects.len(), 1);
    let held = opened.page().connects.get(0).unwrap();
    assert_eq!((held.from_sheet, held.from_part, held.to_sheet, held.to_part), (3, Some(9), 1, Some(3)));
    assert_eq!((held.from_cell.as_deref(), held.to_cell.as_deref()), (Some("BeginX"), Some("PinX")));
    opened.counted(&[("vdx_connect_invalid", 1, &["FromSheet=3 ToSheet=99"]), ("vdx_glue_unset", 1, &["Wire"])]);
}

/// A formula that glues the end says nothing is unset, and one end is told once.
#[test]
fn an_end_is_told_once_and_not_when_a_formula_glues_it() {
    let two = "<Connect FromSheet='3' FromCell='BeginX' ToSheet='1'/><Connect FromSheet='3' FromPart='8' ToSheet='1'/>";
    connected(LINE, two).counted(&[("vdx_glue_unset", 1, &["Wire"])]);
    let glued = LINE.replace("<BeginX>", "<BeginX F='_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)'>");
    let opened = connected(&glued, two);
    opened.counted(&[]);
    assert_eq!(value(opened.top(3).sheet.cell("BeginX")), Some("1"));
    connected(LINE, "<Connect FromSheet='3' FromCell='PinX' ToSheet='1'/>").counted(&[]);
}
