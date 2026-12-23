//! A connector that says no route of its own follows its page, and goes on doing so after the drawing is saved as an `.odg` and opened again: the file writes the type of the route it is drawn in for other
//! programs, and DiaCraft's data says that it is the page's.

use super::{Trip, page, rect, root_style};
use crate::support::odg_build::content_of;
use diacraft_doc::{CellAddr, Document, Owner, Resolver, ShapeRef, SheetRef};
use diacraft_testkit::package::{MasterSpec, VsdxBuilder};

/// The two route cells with these values, an empty text for one that is not there.
fn cells(names: [&str; 2], values: [&str; 2]) -> String {
    let cell = |(name, value): (&str, &str)| if value.is_empty() { String::new() } else { format!(r#"<Cell N="{name}" V="{value}"/>"#) };
    names.into_iter().zip(values).map(cell).collect()
}

/// A page whose sheet says `of_page`, with a connector glued to two shapes that says `own` and is an instance of a master that says `of_master`.
fn drawing(of_page: [&str; 2], of_master: [&str; 2], own: [&str; 2]) -> Vec<u8> {
    let frame = concat!(
        r#"<Cell N="PinX" V="5"/><Cell N="PinY" V="6.5"/><Cell N="Width" V="2"/><Cell N="Height" V="3"/><Cell N="LocPinX" V="1"/><Cell N="LocPinY" V="1.5"/>"#,
        r#"<Cell N="BeginX" V="4"/><Cell N="BeginY" V="5"/><Cell N="EndX" V="6"/><Cell N="EndY" V="8"/>"#
    );
    let line = concat!(
        r#"<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row>"#,
        r#"<Row T="LineTo" IX="2"><Cell N="X" V="2"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="3"><Cell N="X" V="2"/><Cell N="Y" V="3"/></Row></Section>"#
    );
    let names = ["ShapeRouteStyle", "ConLineRouteExt"];
    let master = format!(r#"<Shape ID="6" Type="Shape" LineStyle="0" FillStyle="0" TextStyle="0">{frame}{}{line}</Shape>"#, cells(names, of_master));
    let connector = format!(r#"<Shape ID="3" Type="Shape" Master="1">{frame}{}{line}</Shape>"#, cells(names, own));
    let connects = concat!(
        r#"<Connect FromSheet="3" FromCell="BeginX" FromPart="9" ToSheet="1" ToCell="PinX" ToPart="3"/>"#,
        r#"<Connect FromSheet="3" FromCell="EndX" FromPart="12" ToSheet="2" ToCell="PinX" ToPart="3"/>"#
    );
    let shapes = [rect(1, 3.0, 5.0), rect(2, 7.0, 8.0), connector].concat();
    VsdxBuilder::new()
        .styles(&root_style(""))
        .master(MasterSpec::new(1, "Link").shapes(&master))
        .page(page(&cells(["RouteStyle", "LineRouteExt"], of_page), &shapes).connects(connects))
        .build()
}

/// The two route cells the connector resolves to, 0 for none.
fn route(doc: &Document) -> [f64; 2] {
    let resolver = Resolver::new(doc);
    let at = SheetRef::Shape(ShapeRef { owner: Owner::Page(doc.pages.get(0).unwrap().id), path: vec![2] });
    ["ShapeRouteStyle", "ConLineRouteExt"]
        .map(|name| resolver.resolve(&at, &CellAddr::direct(name)).and_then(|found| found.value.cell?.value.as_ref()?.number()).unwrap_or(0.0))
}

/// The `draw:type` of the one connector of the file, `standard` where it says none.
fn drawn_type(bytes: &[u8]) -> String {
    let content = content_of(bytes);
    let tag = content.split("<draw:connector").nth(1).unwrap().split('>').next().unwrap().to_owned();
    tag.split("draw:type=\"").nth(1).map_or("standard".to_owned(), |rest| rest.split('"').next().unwrap().to_owned())
}

#[test]
fn a_connector_keeps_the_route_it_says_and_goes_on_following_its_page_where_it_says_none() {
    const NONE: [&str; 2] = ["", ""];
    const ZERO: [&str; 2] = ["0", "0"];
    // The page's, the master's and the connector's own; the route that is kept, and the type that is drawn.
    type Case = ([&'static str; 2], [&'static str; 2], [&'static str; 2], [f64; 2], &'static str);
    let cases: [Case; 10] = [
        (NONE, ZERO, NONE, [0.0, 0.0], "standard"),
        (NONE, NONE, NONE, [0.0, 0.0], "standard"),
        (NONE, NONE, ZERO, [0.0, 0.0], "standard"),
        (["2", "1"], ZERO, NONE, [0.0, 0.0], "line"),
        (["1", "2"], NONE, ZERO, [0.0, 0.0], "curve"),
        (["2", "1"], NONE, ["1", ""], [1.0, 0.0], "standard"),
        (["2", "1"], ["1", "2"], NONE, [1.0, 2.0], "curve"),
        (NONE, ["2", "0"], NONE, [2.0, 0.0], "line"),
        (NONE, ["2", "1"], ["0", ""], [0.0, 1.0], "standard"),
        (["5", "1"], NONE, NONE, [0.0, 0.0], "standard"),
    ];
    for (of_page, of_master, own, kept, drawn) in cases {
        let what = format!("page {of_page:?}, master {of_master:?}, own {own:?}");
        let trip = Trip::of(&drawing(of_page, of_master, own));
        assert_eq!(route(&trip.before), kept, "{what}: the drawing");
        assert_eq!(route(&trip.after()), kept, "{what}: the file");
        assert_eq!(drawn_type(&trip.bytes()), drawn, "{what}");
        trip.same();
    }
}
