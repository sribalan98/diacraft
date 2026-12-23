//! A one-dimensional shape that holds shapes of its own (a block arrow, a bus) is written as a group: its two ends, and what they are glued to, ride in DiaCraft's data, and the save says what
//! other programs do not show of it.

use serde_json::{Value, json};

use super::{Trip, page, rect, root_style};
use crate::run;
use crate::support::odg_build::{content_of, part_of};
use diacraft_testkit::package::VsdxBuilder;

/// The formulas of the ends of an arrow: `None` for an end that stands where it is.
type Glued<'a> = [Option<(&'a str, &'a str)>; 2];

/// A rectangle of the group `of`: its middle at `at` and its size, in shares of the group's.
fn member(id: u32, of: u32, at: (f64, f64), size: (f64, f64), group: (f64, f64)) -> String {
    let (w, h) = (group.0 * size.0, group.1 * size.1);
    let cells = [
        ("PinX", group.0 * at.0, format!("Sheet.{of}!Width*{}", at.0)),
        ("PinY", group.1 * at.1, format!("Sheet.{of}!Height*{}", at.1)),
        ("Width", w, format!("Sheet.{of}!Width*{}", size.0)),
        ("Height", h, format!("Sheet.{of}!Height*{}", size.1)),
        ("LocPinX", w / 2.0, "Width*0.5".to_owned()),
        ("LocPinY", h / 2.0, "Height*0.5".to_owned()),
    ];
    let cells: String = cells.iter().map(|(name, v, f)| format!(r#"<Cell N="{name}" V="{v}" F="{f}"/>"#)).collect();
    let rows: String = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)]
        .iter()
        .enumerate()
        .map(|(i, (x, y))| {
            let kind = if i == 0 { "MoveTo" } else { "LineTo" };
            format!(r#"<Row T="{kind}" IX="{}"><Cell N="X" V="{}" F="Width*{x}"/><Cell N="Y" V="{}" F="Height*{y}"/></Row>"#, i + 1, w * x, h * y)
        })
        .collect();
    format!(r#"<Shape ID="{id}" Type="Shape" LineStyle="0" FillStyle="0" TextStyle="0">{cells}<Section N="Geometry" IX="0">{rows}</Section></Shape>"#)
}

/// An arrow of two rectangles, a one-dimensional group from `begin` to `end` as high as half an inch, with the formulas `glued` for its ends. Its members are the two shapes after `id`.
fn arrow(id: u32, begin: (f64, f64), end: (f64, f64), glued: Glued<'_>) -> String {
    let (dx, dy) = (end.0 - begin.0, end.1 - begin.1);
    let (w, h) = (dx.hypot(dy), 0.5);
    let end_cells = |names: [&str; 2], at: (f64, f64), formulas: Option<(&str, &str)>| {
        let formula = |f: Option<&str>| f.map(|f| format!(r#" F="{f}""#)).unwrap_or_default();
        format!(
            r#"<Cell N="{}" V="{}"{}/><Cell N="{}" V="{}"{}/>"#,
            names[0],
            at.0,
            formula(formulas.map(|f| f.0)),
            names[1],
            at.1,
            formula(formulas.map(|f| f.1))
        )
    };
    let cells = [
        ("PinX", (begin.0 + end.0) / 2.0, "(BeginX+EndX)/2"),
        ("PinY", (begin.1 + end.1) / 2.0, "(BeginY+EndY)/2"),
        ("Width", w, "SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"),
        ("LocPinX", w / 2.0, "Width*0.5"),
        ("LocPinY", h / 2.0, "Height*0.5"),
        ("Angle", dy.atan2(dx), "ATAN2(EndY-BeginY,EndX-BeginX)"),
    ];
    let cells: String = cells.iter().map(|(name, v, f)| format!(r#"<Cell N="{name}" V="{v}" F="{f}"/>"#)).collect();
    let members = [member(id + 1, id, (0.4, 0.5), (0.8, 0.5), (w, h)), member(id + 2, id, (0.9, 0.5), (0.2, 1.0), (w, h))].concat();
    format!(
        r#"<Shape ID="{id}" NameU="Arrow.{id}" Name="Arrow.{id}" Type="Group" LineStyle="0" FillStyle="0" TextStyle="0">{cells}<Cell N="Height" V="{h}"/>{}{}<Shapes>{members}</Shapes></Shape>"#,
        end_cells(["BeginX", "BeginY"], begin, glued[0]),
        end_cells(["EndX", "EndY"], end, glued[1])
    )
}

/// The drawing of the shapes and the connections given.
fn drawing(shapes: &str, connects: &str) -> Vec<u8> {
    VsdxBuilder::new().styles(&root_style("")).page(page("", shapes).connects(connects)).build()
}

/// The words of the save that speak of the ends of groups.
fn told(trip: &Trip) -> Vec<String> {
    let words = trip.said["warnings"].as_array().cloned().unwrap_or_default();
    words.iter().filter_map(Value::as_str).filter(|w| w.contains("its two ends") || w.contains("their two ends")).map(str::to_owned).collect()
}

/// The cells of the ends of the shape `id` of the first page, values and formulas.
fn ends(doc: &diacraft_doc::Document, id: u32) -> Vec<(f64, Option<String>)> {
    let page = doc.pages.get(0).unwrap();
    let mut stack: Vec<_> = page.shapes.iter().collect();
    while let Some(shape) = stack.pop() {
        if shape.id == id {
            let cell = |name: &str| shape.sheet.cell(name).unwrap_or_else(|| panic!("{name} of shape {id}"));
            return ["BeginX", "BeginY", "EndX", "EndY"]
                .map(|name| (cell(name).value.as_ref().unwrap().number().unwrap(), cell(name).formula.text().map(str::to_owned)))
                .to_vec();
        }
        stack.extend(shape.children.iter());
    }
    panic!("shape {id} is on the page");
}

#[test]
fn a_one_dimensional_group_is_saved_as_a_group_with_its_ends_and_the_save_says_so() {
    for (begin, end) in [((2.0, 3.0), (6.0, 3.0)), ((2.0, 3.0), (5.0, 7.0)), ((6.0, 7.0), (2.0, 3.0))] {
        let trip = Trip::of(&drawing(&arrow(1, begin, end, [None, None]), ""));
        let content = content_of(&trip.bytes());
        assert!(content.contains("<draw:g ") && !content.contains("<draw:connector"), "a group: {content}");
        assert_eq!(ends(&trip.after(), 1), [begin.0, begin.1, end.0, end.1].map(|v| (v, None)).to_vec(), "the ends");
        let told = told(&trip);
        assert_eq!(told.len(), 1, "{}", trip.said);
        assert!(told[0].starts_with("1 line or connector of page ") && !told[0].contains("joined to"), "{told:?}");
        trip.same();
    }
}

/// The begin is glued to a connection point and the end to a whole shape: the connections and the formulas of the ends come back, and the ends follow the shapes they are glued to.
#[test]
fn the_ends_of_a_one_dimensional_group_stay_glued() {
    let point = r#"<Section N="Connection"><Row T="Connection" IX="0"><Cell N="X" V="2" F="Width*1"/><Cell N="Y" V="0.5" F="Height*0.5"/></Row></Section><Text>hello"#;
    let glued = [
        Some(("PAR(PNT(Sheet.1!Connections.X1,Sheet.1!Connections.Y1))", "PAR(PNT(Sheet.1!Connections.X1,Sheet.1!Connections.Y1))")),
        Some(("_WALKGLUE(EndTrigger,BegTrigger,WalkPreference)", "_WALKGLUE(EndTrigger,BegTrigger,WalkPreference)")),
    ];
    let connects = concat!(
        r#"<Connect FromSheet="3" FromCell="BeginX" FromPart="9" ToSheet="1" ToCell="Connections.X1" ToPart="100"/>"#,
        r#"<Connect FromSheet="3" FromCell="EndX" FromPart="12" ToSheet="2" ToCell="PinX" ToPart="3"/>"#
    );
    let triggers =
        r#"<Cell N="BegTrigger" V="2" F="_XFTRIGGER(Sheet.1!EventXFMod)"/><Cell N="EndTrigger" V="2" F="_XFTRIGGER(Sheet.2!EventXFMod)"/><Shapes>"#;
    let shapes =
        [rect(1, 2.0, 5.0).replace("<Text>hello", point), rect(2, 7.0, 8.0), arrow(3, (3.0, 5.0), (6.0, 8.0), glued).replace("<Shapes>", triggers)]
            .concat();
    let trip = Trip::of(&drawing(&shapes, connects));
    assert_eq!(trip.after().pages.get(0).unwrap().connects.len(), 2, "both connections");
    let told = told(&trip);
    assert_eq!(told.len(), 1, "{}", trip.said);
    assert!(told[0].contains("2 of the ends are joined to"), "{told:?}");
    trip.same();
    // The shape at the begin is moved: the end glued to it goes with it.
    let mut s = trip.open();
    let was = ends(s.document().unwrap(), 3);
    run(&mut s, "shape.move", json!({ "ids": [1], "dx": 0.0, "dy": 1.0 }));
    let now = ends(s.document().unwrap(), 3);
    assert!((now[1].0 - was[1].0 - 1.0).abs() < 1e-6 && (now[0].0 - was[0].0).abs() < 1e-6, "{was:?} is {now:?}");
}

/// A one-dimensional group in another group, upright and turned: its ends are measured in the group round it.
#[test]
fn a_one_dimensional_group_in_a_group_keeps_its_ends() {
    for turn in ["0", "0.5235987755982988"] {
        let inner = [arrow(2, (0.5, 0.5), (3.5, 1.5), [None, None]), rect(5, 2.0, 2.5)].concat();
        let outer = format!(
            concat!(
                r#"<Shape ID="1" NameU="Both" Name="Both" Type="Group" LineStyle="0" FillStyle="0" TextStyle="0"><Cell N="PinX" V="4"/><Cell N="PinY" V="6"/>"#,
                r#"<Cell N="Width" V="4"/><Cell N="Height" V="3"/><Cell N="LocPinX" V="2" F="Width*0.5"/><Cell N="LocPinY" V="1.5" F="Height*0.5"/>"#,
                r#"<Cell N="Angle" V="{turn}"/><Shapes>{inner}</Shapes></Shape>"#
            ),
            turn = turn,
            inner = inner
        );
        let trip = Trip::of(&drawing(&outer, ""));
        trip.same();
    }
}

/// Several reasons in one drawing: page cells on the root style, a connector of several lines and a one-dimensional group.
#[test]
fn a_drawing_with_several_of_these_at_once_is_saved_whole() {
    let line = |ix: u32, x: f64| {
        format!(
            concat!(
                r#"<Section N="Geometry" IX="{ix}"><Cell N="NoFill" V="1"/><Row T="MoveTo" IX="1"><Cell N="X" V="{x}"/><Cell N="Y" V="0"/></Row>"#,
                r#"<Row T="LineTo" IX="2"><Cell N="X" V="{to}"/><Cell N="Y" V="0"/></Row></Section>"#
            ),
            ix = ix,
            x = x,
            to = x + 1.0
        )
    };
    let connector = format!(
        concat!(
            r#"<Shape ID="10" Type="Shape" LineStyle="0" FillStyle="0" TextStyle="0"><Cell N="PinX" V="3.5" F="(BeginX+EndX)/2"/><Cell N="PinY" V="9" F="(BeginY+EndY)/2"/>"#,
            r#"<Cell N="Width" V="3" F="SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"/><Cell N="Height" V="0"/><Cell N="LocPinX" V="1.5" F="Width*0.5"/><Cell N="LocPinY" V="0" F="Height*0.5"/>"#,
            r#"<Cell N="Angle" V="0" F="ATAN2(EndY-BeginY,EndX-BeginX)"/><Cell N="BeginX" V="2"/><Cell N="BeginY" V="9"/><Cell N="EndX" V="5"/><Cell N="EndY" V="9"/>"#,
            r#"<Cell N="ShapeRouteStyle" V="1"/>{}{}</Shape>"#
        ),
        line(0, 0.0),
        line(1, 2.0)
    );
    let shapes = [rect(1, 3.0, 5.0), arrow(2, (2.0, 3.0), (6.0, 3.0), [None, None]), connector].concat();
    let bytes = VsdxBuilder::new().styles(&root_style(r#"<Cell N="PageLeftMargin" V="0.25"/>"#)).page(page("", &shapes)).build();
    let trip = Trip::of(&bytes);
    assert_eq!(told(&trip).len(), 1, "{}", trip.said);
    trip.same();
}

/// The file of `trip` with the text `from` of its DiaCraft document file put as `to`, read again: what a file that lost it would give.
fn without(trip: &Trip, from: &str, to: &str) -> diacraft_doc::Document {
    let text = part_of(&trip.bytes(), "DiaCraft/document.xml");
    assert_eq!(text.matches(from).count(), 1, "{from} is in {text}");
    trip.with_part("DiaCraft/document.xml", text.replace(from, to))
}

/// **What the file does not hold is a difference the check of a save finds**: the glue of an end taken out of the entry of the group, the places of its ends taken out, or the entry another group's. (The
/// glue of an end whose cells name the point it is on is made again from them, so the one that is taken out here is of an end whose cells are numbers.)
#[test]
fn an_end_or_a_glue_that_is_not_in_the_file_is_found_by_the_check() {
    let formula = "PAR(PNT(Sheet.1!Connections.X1,Sheet.1!Connections.Y1))";
    let point = r#"<Section N="Connection"><Row T="Connection" IX="0"><Cell N="X" V="2" F="Width*1"/><Cell N="Y" V="0.5" F="Height*0.5"/></Row></Section><Text>hello"#;
    let connects = r#"<Connect FromSheet="3" FromCell="BeginX" FromPart="9" ToSheet="1" ToCell="Connections.X1" ToPart="100"/>"#;
    let glued = |begin: Option<(&str, &str)>| {
        let shapes = [rect(1, 2.0, 5.0).replace("<Text>hello", point), arrow(3, (3.0, 5.0), (6.0, 8.0), [begin, None])].concat();
        Trip::of(&drawing(&shapes, connects))
    };
    let (by_cells, by_row) = (glued(Some((formula, formula))), glued(None));
    for (what, trip, from, to) in [
        ("the glue", &by_row, " connects=\"", " lost=\""),
        ("the places of the ends", &by_cells, " ends=\"", " lost=\""),
        ("the entry", &by_cells, " name=\"Arrow.3\"", " name=\"Nobody\""),
    ] {
        let found = |doc: &diacraft_doc::Document| diacraft_engine::check::explain(&trip.before, doc);
        assert_eq!(found(&trip.after()), Vec::<String>::new(), "{what}");
        let read = without(trip, from, to);
        assert!(!found(&read).is_empty(), "{what} is missed: {:?} and {:?}", ends(&read, 3), read.pages.get(0).unwrap().connects);
    }
}
