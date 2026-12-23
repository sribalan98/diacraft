//! A connector of a file whose text stands on its **text control** (`TxtPinX` and `TxtPinY` read `Controls.TextPosition`, mostly through `SETATREF`), routed again.
//!
//! The package is built in code from the specifications' cells (masters drive the pin from a control handle through
//! `SETATREF`; a write goes to the cell the call names and the formula stays). No file from
//! another application is used. A reroute must not write over such a pin: the number goes to the control's `X` and `Y`, and the text and the yellow handle stay together.
//!
//! The control is the handle a person drags, so that leaves it where it is unless the route takes another shape, and then it keeps the handle's place
//! along the route (its share of the length and its offset to the left of the way).

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};
use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape, shape_with};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, route};
use crate::draw::shapes::edit_foreign::{Dir, box_master, label_on_page, middle_leg_centre, point_of};
use crate::{blank_session, check_session, run};

const LINE: &str = r##"<Cell N="LinePattern" V="1"/><Cell N="LineColor" V="#000000"/><Cell N="LineWeight" V="0.01"/>"##;

/// The pins of a connector as the master of a right-angle link writes them.
const SETATREF: (&str, &str) = ("SETATREF(Controls.TextPosition)", "SETATREF(Controls.TextPosition.Y)");
const PLAIN: (&str, &str) = ("Controls.TextPosition", "Controls.TextPosition.Y");

/// The cells of the text control, a quarter of the way along the chord, so that the middle of a leg is another place. Every saved value is what its formula gives.
const CONTROL: &str = r#"<Section N="Control"><Row N="TextPosition"><Cell N="X" V="1" F="Width*0.25"/><Cell N="Y" V="0" F="Height*0.5"/>
<Cell N="XDyn" V="1" F="Controls.TextPosition"/><Cell N="YDyn" V="0" F="Controls.TextPosition.Y"/><Cell N="XCon" V="0"/><Cell N="YCon" V="0"/></Row></Section>"#;

/// The text-transform cells of a connector besides its pin.
const BLOCK: &str = r#"<Cell N="TxtLocPinX" V="0.5" F="TxtWidth*0.5"/><Cell N="TxtLocPinY" V="0.125" F="TxtHeight*0.5"/><Cell N="TxtWidth" V="1"/>
<Cell N="TxtHeight" V="0.25"/><Cell N="TxtAngle" V="0"/>"#;

type P = (f64, f64);

/// The ends and the frame of connector 20, from box 10's right point (3, 2) to box 11's left point (7, 2), and its two route rows.
fn frame() -> String {
    let glue = |target: u32, n: u32| format!("PAR(PNT(Sheet.{target}!Connections.X{n},Sheet.{target}!Connections.Y{n}))");
    let (b, e) = (glue(10, 1), glue(11, 2));
    format!(
        r#"<Cell N="BeginX" V="3" F="{b}"/><Cell N="BeginY" V="2" F="{b}"/><Cell N="EndX" V="7" F="{e}"/><Cell N="EndY" V="2" F="{e}"/>
<Cell N="PinX" V="5" F="(BeginX+EndX)/2"/><Cell N="PinY" V="2" F="(BeginY+EndY)/2"/><Cell N="Width" V="4" F="SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"/>
<Cell N="Height" V="0"/><Cell N="LocPinX" V="2" F="Width*0.5"/><Cell N="LocPinY" V="0" F="Height*0.5"/><Cell N="Angle" V="0" F="ATAN2(EndY-BeginY,EndX-BeginX)"/>
<Cell N="EndArrow" V="4"/>{LINE}
<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row>
<Row T="LineTo" IX="2"><Cell N="X" V="4"/><Cell N="Y" V="0"/></Row></Section>"#
    )
}

/// Boxes 10 and 11 side by side and connector `link` between them, with the masters `more`.
fn drawing(link: &str, more: Option<&str>) -> Vec<u8> {
    let (a, b) = ((2.0, 2.0), (8.0, 2.0));
    assert_eq!((point_of(a.0, a.1, 0), point_of(b.0, b.1, 1)), ((3.0, 2.0), (7.0, 2.0)));
    let inst = |id: u32, at: P| shape_with(id, r#" Master="7""#, &format!(r#"<Cell N="PinX" V="{}"/><Cell N="PinY" V="{}"/>{LINE}"#, at.0, at.1));
    let connects = r#"<Connect FromSheet="20" FromCell="BeginX" FromPart="9" ToSheet="10" ToCell="Connections.X1" ToPart="100"/>
<Connect FromSheet="20" FromCell="EndX" FromPart="12" ToSheet="11" ToCell="Connections.X2" ToPart="101"/>"#;
    let mut builder = VsdxBuilder::new().master(MasterSpec::new(7, "Box").shapes(&box_master()));
    if let Some(master) = more {
        builder = builder.master(MasterSpec::new(9, "Link").shapes(master));
    }
    builder.page(PageSpec::new(1, "Page-1").shapes(&format!("{}{}{link}", inst(10, a), inst(11, b))).connects(connects)).build()
}

/// Connector 20 with its pin cells holding `pin` and the saved values `saved`, and the control row, all on the shape.
fn local(pin: (&str, &str), saved: P) -> String {
    let cells = format!(r#"<Cell N="TxtPinX" V="{}" F="{}"/><Cell N="TxtPinY" V="{}" F="{}"/>"#, saved.0, pin.0, saved.1, pin.1);
    shape(20, &format!(r#"{}{cells}{BLOCK}<Text>to B</Text>{CONTROL}"#, frame()))
}

/// Connector 20 whose pin reads the control: where the control is.
fn on_control(pin: (&str, &str)) -> String {
    local(pin, (1.0, 0.0))
}

fn opened(dir: &Dir, bytes: Vec<u8>) -> Session {
    let path = dir.path("in.vsdx");
    std::fs::write(&path, bytes).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    s
}

/// The formula connector 20 has for the cell, its own or its master's.
fn formula(d: &Document, addr: &CellAddr) -> Option<String> {
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), 20)?);
    let found = Resolver::new(d).resolve(&sheet, addr)?;
    found.formula.cell?.formula.text().map(str::to_owned)
}

fn value(d: &Document, addr: &CellAddr) -> f64 {
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), 20).unwrap());
    let found = Resolver::new(d).resolve(&sheet, addr).unwrap();
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap()
}

fn pin_x() -> CellAddr {
    CellAddr::direct("TxtPinX")
}

fn pin_y() -> CellAddr {
    CellAddr::direct("TxtPinY")
}

fn control(cell: &str) -> CellAddr {
    CellAddr::in_row("Control", None, RowKey::name("TextPosition"), cell)
}

/// Where the yellow handle is on the page, as the engine lists it for the window.
fn handle(s: &mut Session) -> P {
    let answer: Value = run(s, "shape.controls", json!({"id": 20}));
    let at = &answer["handles"][0];
    (at["x"].as_f64().unwrap(), at["y"].as_f64().unwrap())
}

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6
}

/// The point of the route at `share` of its length from the begin, `left` inches to the left of the way.
fn along(route: &[P], share: f64, left: f64) -> P {
    let legs: Vec<(P, P, f64)> = route.windows(2).map(|w| (w[0], w[1], (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1))).collect();
    let mut wanted = share * legs.iter().map(|leg| leg.2).sum::<f64>();
    for (a, b, length) in legs {
        if wanted <= length + 1.0e-9 && length > 0.0 {
            let (ux, uy) = ((b.0 - a.0) / length, (b.1 - a.1) / length);
            return (a.0 + ux * wanted - uy * left, a.1 + uy * wanted + ux * left);
        }
        wanted -= length;
    }
    panic!("no place at {share} of {route:?}");
}

/// The text is at `want`, the yellow handle is where the text is, the pin cells keep the formulas `pin`, and the control holds the pin's numbers.
fn assert_together(s: &mut Session, want: P, pin: (&str, &str), what: &str) {
    let (centre, _) = label_on_page(doc(s), 20);
    assert!(near(centre, want), "{what}: the label is at {centre:?}, it belongs at {want:?}; the route is {:?}", route(doc(s), 20));
    let at = handle(s);
    assert!(near(at, centre), "{what}: the handle is at {at:?}, the label at {centre:?}");
    let d = doc(s);
    assert_eq!(formula(d, &pin_x()).as_deref(), Some(pin.0), "{what}: TxtPinX keeps its formula");
    assert_eq!(formula(d, &pin_y()).as_deref(), Some(pin.1), "{what}: TxtPinY keeps its formula");
    assert!((value(d, &pin_x()) - value(d, &control("X"))).abs() < 1.0e-9, "{what}");
    assert!((value(d, &pin_y()) - value(d, &control("Y"))).abs() < 1.0e-9, "{what}");
    assert_eq!(check_session(s), Ok(()));
}

/// A glued shape moved: the connector is routed again, as a Z whose middle leg is upright at x 5. The text, a quarter of the way along the line before, is a quarter of the way
/// along the new route. Then one undo, and a save and reopen.
fn move_a_glued_shape(bytes: Vec<u8>, pin: (&str, &str)) {
    let dir = Dir::new();
    let mut s = opened(&dir, bytes);
    let before = (label_on_page(doc(&s), 20).0, handle(&mut s));
    assert!(near(before.0, (4.0, 2.0)) && near(before.1, (4.0, 2.0)), "as the file has it: {before:?}");
    run(&mut s, "shape.move", json!({"ids": [11], "dx": 0.0, "dy": 2.0}));
    assert!(near(middle_leg_centre(&route(doc(&s), 20)), (5.0, 3.0)), "{:?}", route(doc(&s), 20));
    assert_together(&mut s, (4.5, 2.0), pin, "after the move");
    let out = dir.path("out.vsdx");
    run(&mut s, "file.save_as", json!({"path": out}));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": out}));
    assert_together(&mut again, (4.5, 2.0), pin, "after a save and reopen");
    run(&mut s, "edit.undo", json!({}));
    assert!(near(label_on_page(doc(&s), 20).0, (4.0, 2.0)) && near(handle(&mut s), (4.0, 2.0)), "one undo takes the label and the handle back");
}

/// A leg moved by hand: the middle leg of the five is level at y 3. The text keeps its share of the way.
fn move_a_leg(bytes: Vec<u8>, pin: (&str, &str)) {
    let dir = Dir::new();
    let mut s = opened(&dir, bytes);
    run(&mut s, "connector.edit_path", json!({"id": 20, "leg": 0, "to": 3.0}));
    assert!(near(middle_leg_centre(&route(doc(&s), 20)), (5.0, 3.0)), "{:?}", route(doc(&s), 20));
    let want = along(&route(doc(&s), 20), 0.25, 0.0);
    assert_together(&mut s, want, pin, "after the leg moved");
}

#[test]
fn a_pin_that_passes_writes_to_the_text_control_keeps_its_formula_and_goes_with_the_handle() {
    move_a_glued_shape(drawing(&on_control(SETATREF), None), SETATREF);
    move_a_leg(drawing(&on_control(SETATREF), None), SETATREF);
}

#[test]
fn a_pin_that_reads_the_text_control_keeps_its_formula_and_the_control_takes_the_place() {
    move_a_glued_shape(drawing(&on_control(PLAIN), None), PLAIN);
    move_a_leg(drawing(&on_control(PLAIN), None), PLAIN);
}

/// A control in the middle of the line is a text that nobody has placed: it goes to the middle of the middle leg, as a file connector's text does.
#[test]
fn a_text_control_in_the_middle_of_the_line_goes_to_the_middle_of_the_new_route() {
    let middle = CONTROL.replace(r#"V="1" F="Width*0.25""#, r#"V="2" F="Width*0.5""#).replace(r#"N="XDyn" V="1""#, r#"N="XDyn" V="2""#);
    let cells = format!(r#"<Cell N="TxtPinX" V="2" F="{}"/><Cell N="TxtPinY" V="0" F="{}"/>"#, PLAIN.0, PLAIN.1);
    let link = shape(20, &format!(r#"{}{cells}{BLOCK}<Text>to B</Text>{middle}"#, frame()));
    let dir = Dir::new();
    let mut s = opened(&dir, drawing(&link, None));
    assert!(near(handle(&mut s), (5.0, 2.0)), "as the file has it: {:?}", handle(&mut s));
    run(&mut s, "shape.move", json!({"ids": [11], "dx": 0.0, "dy": 2.0}));
    assert_together(&mut s, (5.0, 3.0), PLAIN, "after the move");
}

/// A person's drag of the text handle stays, and a later reroute keeps the text where the person put it relative to the route: here three quarters of the way and half an
/// inch to the left.
#[test]
fn a_persons_move_of_the_text_handle_sticks_and_a_reroute_keeps_its_place_along_the_route() {
    for pin in [SETATREF, PLAIN] {
        let dir = Dir::new();
        let mut s = opened(&dir, drawing(&on_control(pin), None));
        run(&mut s, "shape.move_control", json!({"id": 20, "row": "TextPosition", "x": 6.0, "y": 2.5}));
        assert_together(&mut s, (6.0, 2.5), pin, "after the drag");
        run(&mut s, "shape.move", json!({"ids": [11], "dx": 0.0, "dy": 2.0}));
        // The Z is 6 long: 4.5 along it is half an inch into the last leg, whose left is up.
        assert_together(&mut s, (5.5, 4.5), pin, "after the move");
        let want = along(&route(doc(&s), 20), 0.75, 0.5);
        assert!(near(want, (5.5, 4.5)), "{want:?}");
    }
}

/// One command that moves a glued shape and writes the text control: the route takes another shape, and the place written into the control stays.
#[test]
fn a_write_of_the_text_control_stays_when_the_same_command_reroutes() {
    let dir = Dir::new();
    let mut s = opened(&dir, drawing(&on_control(PLAIN), None));
    let writes = json!([
        {"id": 11, "cell": "PinY", "formula": "4 in"},
        {"id": 20, "cell": "Controls.TextPosition", "formula": "3 in"},
        {"id": 20, "cell": "Controls.TextPosition.Y", "formula": "0.5 in"}]);
    run(&mut s, "sheet.set_cells", json!({"writes": writes}));
    assert!(route(doc(&s), 20).len() > 2, "it was routed again: {:?}", route(doc(&s), 20));
    let d = doc(&s);
    assert_eq!((value(d, &control("X")), value(d, &control("Y"))), (3.0, 0.5), "the written place stays");
    assert_eq!((value(d, &pin_x()), value(d, &pin_y())), (3.0, 0.5));
    assert_eq!((formula(d, &pin_x()).as_deref(), formula(d, &pin_y()).as_deref()), (Some(PLAIN.0), Some(PLAIN.1)));
    assert_eq!(check_session(&s), Ok(()));
}

/// One of DiaCraft's own connectors with a text control of the person's making: the drag stays, a longer route keeps the share of the way and the offset, and a move of the
/// whole connector takes the text along, past its end too.
#[test]
fn a_text_handle_on_a_connector_of_ours_stays_where_it_was_dragged() {
    let mut s = blank_session();
    let c = run(&mut s, "connector.add", json!({"from": {"x": 2.0, "y": 3.0}, "to": {"x": 6.0, "y": 3.0}}))["id"].as_u64().unwrap();
    run(&mut s, "sheet.add_section", json!({"id": c, "section": "Controls"}));
    let writes = json!([
        {"id": c, "cell": "Controls.Row_1.X", "formula": "0 in"}, {"id": c, "cell": "Controls.Row_1.Y", "formula": "0 in"},
        {"id": c, "cell": "TxtPinX", "formula": "Controls.Row_1"}, {"id": c, "cell": "TxtPinY", "formula": "Controls.Row_1.Y"}]);
    run(&mut s, "sheet.set_cells", json!({"writes": writes}));
    run(&mut s, "shape.set_text", json!({"id": c, "text": "go"}));
    let marker = |s: &mut Session| {
        let answer: Value = run(s, "shape.controls", json!({"id": c}));
        (answer["handles"][0]["x"].as_f64().unwrap(), answer["handles"][0]["y"].as_f64().unwrap())
    };
    run(&mut s, "shape.move_control", json!({"id": c, "row": 0, "x": 3.0, "y": 3.5}));
    assert!(near(marker(&mut s), (3.0, 3.5)), "after the drag: {:?}", marker(&mut s));
    run(&mut s, "sheet.set_cells", json!({"writes": [{"id": c, "cell": "EndX", "formula": "10 in"}]}));
    assert!(near(marker(&mut s), (4.0, 3.5)), "a quarter of the longer line: {:?}", marker(&mut s));
    run(&mut s, "shape.move_control", json!({"id": c, "row": 0, "x": 11.0, "y": 3.5}));
    run(&mut s, "shape.move", json!({"ids": [c], "dx": 0.0, "dy": 1.0}));
    assert!(near(marker(&mut s), (11.0, 4.5)), "the whole connector moved: {:?}", marker(&mut s));
    run(&mut s, "shape.set_text", json!({"id": c, "text": "gone"}));
    assert!(near(marker(&mut s), (11.0, 4.5)), "a change of the words: {:?}", marker(&mut s));
    assert_eq!(check_session(&s), Ok(()));
}

/// As a file written from a master holds it: the master drives the pin from the control, and the instance leaves the pins and the control inherited (`F="Inh"`).
#[test]
fn a_pin_inherited_from_a_master_stays_inherited_and_the_instance_s_control_takes_the_place() {
    let master =
        shape(5, &format!(r#"{}<Cell N="TxtPinX" V="1" F="{}"/><Cell N="TxtPinY" V="0" F="{}"/>{BLOCK}{CONTROL}"#, frame(), SETATREF.0, SETATREF.1));
    let instance = shape_with(
        20,
        r#" Master="9""#,
        &format!(r#"{}<Cell N="TxtPinX" V="1" F="Inh"/><Cell N="TxtPinY" V="0" F="Inh"/><Text>to B</Text>"#, frame()),
    );
    move_a_glued_shape(drawing(&instance, Some(&master)), SETATREF);
    move_a_leg(drawing(&instance, Some(&master)), SETATREF);
}

/// A formula of the file's own that is not one of the creation formulas is kept: the text follows through it. `BOUND` is one such formula here.
#[test]
fn a_pin_with_a_formula_of_its_own_keeps_it_through_a_reroute() {
    for own in [("Width*0.125", "Height*0.5+0.5"), ("BOUND(Width*0.125,0,FALSE,-10,10)", "Height*0.5+0.5")] {
        keeps_its_own(own);
    }
}

fn keeps_its_own(own: (&str, &str)) {
    let dir = Dir::new();
    let mut s = opened(&dir, drawing(&local(own, (0.5, 0.5)), None));
    run(&mut s, "shape.move", json!({"ids": [11], "dx": 0.0, "dy": 2.0}));
    let d = doc(&s);
    assert_eq!((formula(d, &pin_x()), formula(d, &pin_y())), (Some(own.0.to_owned()), Some(own.1.to_owned())));
    let width = value(d, &CellAddr::direct("Width"));
    assert!((value(d, &pin_x()) - width * 0.125).abs() < 1.0e-9, "worked out for the new frame: {} of {width}", value(d, &pin_x()));
    // The control is not the pin's and stays as the file has it.
    assert_eq!(formula(d, &control("X")).as_deref(), Some("Width*0.25"));
    assert_eq!(check_session(&s), Ok(()));
}

/// The creation formulas (`Width*0.5`, `Height*0.5`) are no formula of the file's own: writes the place as before, and the control stays.
#[test]
fn the_creation_formulas_are_replaced_as_before() {
    let dir = Dir::new();
    let mut s = opened(&dir, drawing(&local(("Width*0.5", "Height*0.5"), (2.0, 0.0)), None));
    run(&mut s, "connector.edit_path", json!({"id": 20, "leg": 0, "to": 3.0}));
    let d = doc(&s);
    // The leg moved up from the chord: the height changed and `TxtPinY` holds it as a number; `TxtPinX` holds the number its formula gave already.
    assert_eq!(formula(d, &pin_y()), None);
    assert!(near(label_on_page(d, 20).0, (5.0, 3.0)), "{:?}", label_on_page(d, 20).0);
    assert_eq!(formula(d, &control("X")).as_deref(), Some("Width*0.25"), "the control is not touched");
    assert_eq!(check_session(&s), Ok(()));
}

/// Reverse Ends swaps the ends and leaves the text where it is on the page: the control takes the pin's place in the new frame, so the yellow handle stays with
/// the text, and the pin cells keep their formulas.
fn reverse(bytes: Vec<u8>, pin: (&str, &str)) {
    let dir = Dir::new();
    let mut s = opened(&dir, bytes);
    let was = label_on_page(doc(&s), 20).0;
    assert!(near(was, (4.0, 2.0)), "as the file has it: {was:?}");
    run(&mut s, "connector.reverse_ends", json!({"id": 20}));
    assert!(near(route(doc(&s), 20)[0], (7.0, 2.0)), "the ends swapped: {:?}", route(doc(&s), 20));
    let now = label_on_page(doc(&s), 20).0;
    assert!(near(now, was), "the text stays: {now:?}");
    let at = handle(&mut s);
    assert!(near(at, was), "the handle is at {at:?}, the text at {was:?}");
    let d = doc(&s);
    assert_eq!((formula(d, &pin_x()).as_deref(), formula(d, &pin_y()).as_deref()), (Some(pin.0), Some(pin.1)), "the pins keep their formulas");
    assert!((value(d, &pin_x()) - value(d, &control("X"))).abs() < 1.0e-9 && (value(d, &pin_y()) - value(d, &control("Y"))).abs() < 1.0e-9);
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert!(near(label_on_page(doc(&s), 20).0, was) && near(handle(&mut s), was), "one undo takes the swap back");
    assert!(near(route(doc(&s), 20)[0], (3.0, 2.0)));
}

#[test]
fn reverse_ends_keeps_the_pin_formulas_and_the_handle_with_the_text() {
    reverse(drawing(&on_control(SETATREF), None), SETATREF);
    reverse(drawing(&on_control(PLAIN), None), PLAIN);
}
