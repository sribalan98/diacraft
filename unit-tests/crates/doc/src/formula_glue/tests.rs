use super::*;

fn parsed(text: &str) -> Expr {
    diacraft_formula::parse(text).ast.unwrap()
}

/// A caller that keeps a budget asks for no more records than it can pay for and one (CodeRabbit s3-05 #2).
#[test]
fn a_page_makes_no_more_records_than_it_is_asked_for() {
    use crate::{Cell, CellName, Row, Section, Value};

    let pin = "LOCTOPAR(PNT(Sheet.1!Connections.X1,Sheet.1!Connections.Y1),Sheet.1!EventXFMod,EventXFMod)";
    let mut target = Shape::new(1);
    let mut section = Section::new("Connection", None);
    section.rows.push(Arc::new(Row { ix: Some(0), ..Row::default() }));
    Arc::make_mut(&mut target.sheet).sections.push(Arc::new(section));
    let mut page = Page::new(0, "Page");
    page.shapes.push(Arc::new(target));
    for id in 2..5 {
        let mut shape = Shape::new(id);
        for name in ["PinX", "PinY"] {
            Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), Cell::with_formula(pin, Some(Value::from_text("1"))));
        }
        page.shapes.push(Arc::new(shape));
    }
    let mut doc = Document::new_blank();
    doc.pages = crate::SharedVec::from_vec(vec![Arc::new(page)]);
    let Some(page) = doc.pages.get(0) else { panic!("no page") };
    let res = Resolver::new(&doc);
    for (most, made) in [(0, 0), (2, 2), (3, 3), (usize::MAX, 3)] {
        assert_eq!(derive_page_within(&res, page, most).len(), made, "asked for {most}");
    }
    assert_eq!(derive_page(&res, page).len(), 3);
}

/// A deleted-member marker is no shape (left out of every lookup by `ID`): one that holds the `ID` of the shape a glue names, and stands ahead
/// of it, does not stand in for that shape, and the glue to its row is a record.
#[test]
fn a_deleted_member_marker_with_the_id_a_glue_names_does_not_hide_the_shape() {
    use crate::{Cell, CellName, Row, Section, Value};

    let pin = "LOCTOPAR(PNT(Sheet.1!Connections.X1,Sheet.1!Connections.Y1),Sheet.1!EventXFMod,EventXFMod)";
    let marker = Shape { del: true, ..Shape::new(1) };
    let mut target = Shape::new(1);
    let mut section = Section::new("Connection", None);
    section.rows.push(Arc::new(Row { ix: Some(0), ..Row::default() }));
    Arc::make_mut(&mut target.sheet).sections.push(Arc::new(section));
    let mut glued = Shape::new(2);
    for name in ["PinX", "PinY"] {
        Arc::make_mut(&mut glued.sheet).cells.insert(CellName::new(name), Cell::with_formula(pin, Some(Value::from_text("1"))));
    }
    let mut page = Page::new(0, "Page");
    for shape in [marker, target, glued] {
        page.shapes.push(Arc::new(shape));
    }
    let mut doc = Document::new_blank();
    doc.pages = crate::SharedVec::from_vec(vec![Arc::new(page)]);
    let Some(page) = doc.pages.get(0) else { panic!("no page") };
    let res = Resolver::new(&doc);
    assert_eq!(res.find_shape(Owner::Page(0), 1).map(|at| at.path), Some(vec![1]), "a lookup by ID passes the marker over");
    assert_eq!(derive_page(&res, page).len(), 1, "the pin glued to shape 1's first point is a record");
}

#[test]
fn a_1d_end_names_the_shape_and_the_row() {
    let e = parsed("PAR(PNT(Sheet.1!Connections.X3,Sheet.1!Connections.Y3))");
    assert_eq!(end_glue(&e), Some(Target { shape: 1, row: 3 }));
    assert_eq!(end_glue(&parsed("par(pnt(Sheet.12!Connections.X1, Sheet.12!Connections.Y1))")), Some(Target { shape: 12, row: 1 }));
}

#[test]
fn an_end_whose_two_coordinates_name_different_rows_or_shapes_is_no_glue() {
    assert_eq!(end_glue(&parsed("PAR(PNT(Sheet.1!Connections.X3,Sheet.1!Connections.Y2))")), None);
    assert_eq!(end_glue(&parsed("PAR(PNT(Sheet.1!Connections.X3,Sheet.2!Connections.Y3))")), None);
    assert_eq!(end_glue(&parsed("PAR(PNT(Sheet.1!Connections.Y3,Sheet.1!Connections.X3))")), None);
    assert_eq!(end_glue(&parsed("PAR(PNT(Sheet.1!Connections.X0,Sheet.1!Connections.Y0))")), None);
    assert_eq!(end_glue(&parsed("PAR(PNT(Sheet.1!Width,Sheet.1!Height))")), None);
    assert_eq!(end_glue(&parsed("PAR(PNT(Sheet.1!Connections.X3,Sheet.1!Connections.Y3))+1 in")), None);
    assert_eq!(end_glue(&parsed("Sheet.1!PinX")), None);
}

#[test]
fn a_pin_glue_is_the_bare_loctopar_or_the_picked_coordinate_with_offsets() {
    let bare = parsed("LOCTOPAR(PNT(Sheet.10!Connections.X2,Sheet.10!Connections.Y2),Sheet.10!EventXFMod,EventXFMod)");
    assert_eq!(pin_glue(&bare, "PNTX"), Some(Target { shape: 10, row: 2 }));
    let offset = parsed("PNTX(LOCTOPAR(PNT(Sheet.10!Connections.X3,Sheet.10!Connections.Y3),Sheet.10!EventXFMod,EventXFMod))+0.5 in");
    assert_eq!(pin_glue(&offset, "PNTX"), Some(Target { shape: 10, row: 3 }));
    assert_eq!(pin_glue(&offset, "PNTY"), None, "PinY picks the y");
    let two = parsed("PNTY(LOCTOPAR(PNT(Sheet.10!Connections.X3,Sheet.10!Connections.Y3),Sheet.10!EventXFMod,EventXFMod))-1 in+2 mm");
    assert_eq!(pin_glue(&two, "PNTY"), Some(Target { shape: 10, row: 3 }));
    let bare_plus = parsed("LOCTOPAR(PNT(Sheet.10!Connections.X2,Sheet.10!Connections.Y2),Sheet.10!EventXFMod,EventXFMod)+1 in");
    assert_eq!(pin_glue(&bare_plus, "PNTX"), None);
    let other_frame = parsed("LOCTOPAR(PNT(Sheet.10!Connections.X2,Sheet.10!Connections.Y2),Sheet.11!EventXFMod,EventXFMod)");
    assert_eq!(pin_glue(&other_frame, "PNTX"), None);
    assert_eq!(pin_glue(&parsed("Sheet.10!PinX+1 in"), "PNTX"), None);
}

#[test]
fn an_angle_is_tied_only_when_it_is_read_in_the_targets_frame() {
    assert!(angle_in_frame_of(&parsed("ANGLETOPAR(0 deg,Sheet.10!EventXFMod,EventXFMod)"), 10));
    assert!(!angle_in_frame_of(&parsed("ANGLETOPAR(0 deg,Sheet.11!EventXFMod,EventXFMod)"), 10));
    assert!(!angle_in_frame_of(&parsed("0 deg"), 10));
}
