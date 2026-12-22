use diacraft_doc::Document;

use super::*;

/// Boxes 10 and 11 at (1, 1) and (5, 1), a connector 12 of ours between them, and a connector 13 of ours whose end is glued to a point of 12's own path.
fn connector_on_connector() -> Document {
    use diacraft_doc::{Connect, Connects, RowKey};
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

    let boxed = |id: u32, x: &str| ShapeBuilder::new(id).cell("PinX", x).cell("PinY", "1").cell("Width", "2").cell("Height", "1");
    let wire = |id: u32, begin: (&str, &str), end: (&str, &str), pin: &str| {
        ShapeBuilder::new(id)
            .cell("BeginX", begin.0)
            .cell("BeginY", begin.1)
            .cell("EndX", end.0)
            .cell("EndY", end.1)
            .cell("Width", "4")
            .cell("Height", "0")
            .cell("PinX", pin)
            .cell("PinY", "1")
            .row_cell("User", None, RowKey::name("DiaCraftRoute"), "Value", "1")
    };
    let through = wire(12, ("1", "1"), ("5", "1"), "3").row_cell("Connection", None, RowKey::Ix(0), "X", "2").row_cell(
        "Connection",
        None,
        RowKey::Ix(0),
        "Y",
        "0",
    );
    let hanging = wire(13, ("3", "3"), ("3", "2"), "3");
    let mut doc = DocBuilder::new().page(1, PageBuilder::new().shape(boxed(10, "1")).shape(boxed(11, "5")).shape(through).shape(hanging)).build();
    let page = doc.pages.get_mut(0).map(std::sync::Arc::make_mut).unwrap();
    page.connects = Connects::from_vec(vec![
        Connect {
            from_sheet: 12,
            from_cell: Some(std::sync::Arc::from("BeginX")),
            to_sheet: 10,
            to_cell: Some(std::sync::Arc::from("Connections.X1")),
            to_part: Some(100),
            ..Connect::default()
        },
        Connect {
            from_sheet: 13,
            from_cell: Some(std::sync::Arc::from("EndX")),
            to_sheet: 12,
            to_cell: Some(std::sync::Arc::from("Connections.X1")),
            to_part: Some(100),
            ..Connect::default()
        },
    ]);
    doc
}

/// A connector glued to one that the last try of the edit routs is still named among the connectors the edit left, and not dropped.
#[test]
fn a_connector_glued_to_the_one_routed_by_the_last_try_is_said_and_not_dropped() {
    let mut doc = connector_on_connector();
    let routes = EditRoutes::enter_with(1);
    crate::draw::move_shapes(&mut doc, 1, &[10], 0.0, 0.5).unwrap();
    let (left, unlisted) = routes.take_left();
    assert_eq!(unlisted, 0, "{left:?}");
    assert_eq!(left.iter().map(|left| (left.id, left.kind)).collect::<Vec<_>>(), vec![(13, "connector")], "{left:?}");
}
