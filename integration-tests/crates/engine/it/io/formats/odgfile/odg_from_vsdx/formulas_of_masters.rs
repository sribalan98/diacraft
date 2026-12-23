//! What a master gives a shape by a formula stays the master's in an `.odg`: the file writes the value for other programs, and the drawing opened again resolves the cell to the same value **and the same
//! formula**, so that a change of the theme, of the shape's size, of its data or of its group does to it what it does in the drawing that was never saved.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Document, FormulaSlot, Owner, Resolver, ShapeRef, SheetRef};
use diacraft_engine::check::explain_odg;
use diacraft_testkit::package::{MasterSpec, VsdxBuilder};
use serde_json::{Value, json};

use super::{Trip, cells, differences, lines, page, root_style};
use crate::run;
use crate::support::odg_build::content_of;

/// The member of a group that the one member of its master stands for.
const MEMBER: &str = r#"<Shapes><Shape ID="1" Type="Shape" MasterShape="6"/></Shapes>"#;

/// The outline of a box `w` by `h`, with no formula.
fn outline(w: f64, h: f64) -> String {
    lines(&[(0.0, 0.0), (w, 0.0), (w, h), (0.0, h), (0.0, 0.0)])
}

/// A shape of a master, `kind` of it, with the cells `own` and what else it holds.
fn made(id: u32, kind: &str, own: &str, rest: &str) -> String {
    format!(r#"<Shape ID="{id}" Type="{kind}" LineStyle="0" FillStyle="0" TextStyle="0">{own}{rest}</Shape>"#)
}

/// The frame of a box `w` by `h` with its pin at 1, 1 and in its middle.
fn frame(w: f64, h: f64) -> String {
    cells(&[
        ("PinX", 1.0, ""),
        ("PinY", 1.0, ""),
        ("Width", w, ""),
        ("Height", h, ""),
        ("LocPinX", w / 2.0, "Width*0.5"),
        ("LocPinY", h / 2.0, "Height*0.5"),
    ])
}

/// An instance of the master that holds nothing but its place and the cells `own`.
fn instance(id: u32, kind: &str, x: f64, own: &str, members: &str) -> String {
    format!(r#"<Shape ID="{id}" Type="{kind}" Master="1">{}{own}{members}</Shape>"#, cells(&[("PinX", x, ""), ("PinY", 8.0, "")]))
}

/// The drawing of the instances `shapes` of the one master `master`.
fn drawing(master: &str, shapes: &str) -> Vec<u8> {
    VsdxBuilder::new().styles(&root_style("")).master(MasterSpec::new(1, "Made").shapes(master)).page(page("", shapes)).build()
}

/// The two shapes that take the width, the fill and the colour of their line from a master that asks the theme: the second holds the width as an inherited cell.
fn themed() -> Vec<u8> {
    let look = concat!(
        r#"<Cell N="LineWeight" V="0.03" F="THEMEVAL(&quot;LineWeight&quot;,0.03)"/>"#,
        r##"<Cell N="FillForegnd" V="#336699" F="THEMEGUARD(RGB(51,102,153))"/>"##,
        r##"<Cell N="LineColor" V="#993300" F="THEMEVAL(&quot;LineColor&quot;,RGB(153,51,0))"/>"##
    );
    let master = made(5, "Shape", &(frame(1.0, 1.0) + look), &outline(1.0, 1.0));
    drawing(&master, &[instance(1, "Shape", 3.0, "", ""), instance(2, "Shape", 6.0, &cells(&[("LineWeight", 0.03, "Inh")]), "")].concat())
}

/// Two shapes whose master has the pin at a corner by formulas: the second is taller, with the place of its pin as an inherited cell.
fn pinned_at_the_corner() -> Vec<u8> {
    let frame = cells(&[
        ("PinX", 1.0, ""),
        ("PinY", 1.0, ""),
        ("Width", 1.0, ""),
        ("Height", 1.0, ""),
        ("LocPinX", 0.0, "Width*0"),
        ("LocPinY", 1.0, "Height*1"),
    ]);
    let master = made(5, "Shape", &frame, &outline(1.0, 1.0));
    let taller = cells(&[("Height", 2.0, ""), ("LocPinY", 2.0, "Inh")]);
    drawing(&master, &[instance(1, "Shape", 3.0, "", ""), instance(2, "Shape", 6.0, &taller, "")].concat())
}

/// A shape as high as a user cell of its master says.
fn high_as_a_user_cell() -> Vec<u8> {
    let user = r#"<Section N="User"><Row N="MadeHeight"><Cell N="Value" V="1" F="2-1"/></Row></Section>"#;
    let frame = frame(1.0, 1.0).replace(r#"<Cell N="Height" V="1"/>"#, r#"<Cell N="Height" V="1" F="User.MadeHeight"/>"#);
    drawing(&made(5, "Shape", &frame, &(user.to_owned() + &outline(1.0, 1.0))), &instance(1, "Shape", 3.0, "", ""))
}

/// A group whose member is a line from a quarter to three quarters of the group.
fn line_across_a_group() -> Vec<u8> {
    let line = cells(&[
        ("PinX", 1.0, "(BeginX+EndX)/2"),
        ("PinY", 1.0, "(BeginY+EndY)/2"),
        ("Width", 1.0, "SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"),
        ("Height", 0.0, ""),
        ("LocPinX", 0.5, "Width*0.5"),
        ("LocPinY", 0.0, "Height*0.5"),
        ("Angle", 0.0, "ATAN2(EndY-BeginY,EndX-BeginX)"),
        ("BeginX", 0.5, "Sheet.5!Width*0.25"),
        ("BeginY", 1.0, "Sheet.5!Height*0.5"),
        ("EndX", 1.5, "Sheet.5!Width*0.75"),
        ("EndY", 1.0, "Sheet.5!Height*0.5"),
    ]);
    let member = made(6, "Shape", &line, &lines(&[(0.0, 0.0), (1.0, 0.0)]));
    let group = made(5, "Group", &frame(2.0, 2.0), &format!("<Shapes>{member}</Shapes>"));
    let own = cells(&[("Width", 2.0, ""), ("Height", 2.0, ""), ("LocPinX", 1.0, ""), ("LocPinY", 1.0, "")]);
    drawing(&group, &instance(9, "Group", 3.0, &own, MEMBER))
}

/// A group whose member has corners as round as the group is wide, a shadow and no gradient, each by a formula, and a line as wide as a formula of no theme says.
fn rounded_in_a_group() -> Vec<u8> {
    let look = cells(&[
        ("FillGradientEnabled", 0.0, "GUARD(FALSE)"),
        ("Rounding", 0.1, "Sheet.5!Width*0.05"),
        ("LineWeight", 0.02, "0.01*2"),
        ("ShdwPattern", 1.0, "GUARD(1)"),
        ("ShapeShdwOffsetX", 0.1, "Sheet.5!Width*0.05"),
    ]);
    let member = made(6, "Shape", &(frame(1.0, 1.0) + &look), &outline(1.0, 1.0));
    let group = made(5, "Group", &frame(2.0, 2.0), &format!("<Shapes>{member}</Shapes>"));
    drawing(&group, &instance(9, "Group", 3.0, "", MEMBER))
}

/// The outline of a box, each point of it a share of the frame by its formula: the rows that a path of the file says, where rows with no formula are left to DiaCraft's own data.
fn outline_by_shares() -> String {
    let rows: String = [(0, 0), (1, 0), (1, 1), (0, 1), (0, 0)]
        .iter()
        .enumerate()
        .map(|(i, &(x, y))| {
            let kind = if i == 0 { "MoveTo" } else { "LineTo" };
            let point = cells(&[("X", f64::from(x), &format!("Width*{x}")), ("Y", f64::from(y), &format!("Height*{y}"))]);
            format!(r#"<Row T="{kind}" IX="{}">{point}</Row>"#, i + 1)
        })
        .collect();
    format!(r#"<Section N="Geometry" IX="0">{rows}</Section>"#)
}

/// Two shapes of the page whose master rounds their corners: the second holds the same rounding as its own.
fn rounded_by_the_master() -> Vec<u8> {
    let rounding = cells(&[("Rounding", 0.1, "")]);
    let master = made(5, "Shape", &(frame(1.0, 1.0) + &rounding), &outline_by_shares());
    drawing(&master, &[instance(1, "Shape", 3.0, "", ""), instance(2, "Shape", 6.0, &rounding, "")].concat())
}

/// A group of two members, the second of which takes its shadow, cell by cell, from the first.
fn shadow_of_another_member() -> Vec<u8> {
    let shadow = |of: &str| {
        let by = |name: &str| if of.is_empty() { String::new() } else { format!(r#" F="{of}{name}""#) };
        let cells = [
            ("ShdwPattern", "1"),
            ("ShdwForegnd", "#336699"),
            ("ShdwForegndTrans", "0.5"),
            ("ShapeShdwType", "1"),
            ("ShapeShdwOffsetX", "0.1"),
            ("ShapeShdwOffsetY", "-0.1"),
        ];
        cells.iter().map(|(name, value)| format!(r#"<Cell N="{name}" V="{value}"{}/>"#, by(name))).collect::<String>()
    };
    let members = [
        made(6, "Shape", &(frame(1.5, 1.0) + &shadow("")), &outline(1.5, 1.0)),
        made(7, "Shape", &(frame(0.5, 0.5) + &shadow("Sheet.6!")), &outline(0.5, 0.5)),
    ];
    let group = made(5, "Group", &frame(2.0, 2.0), &format!("<Shapes>{}</Shapes>", members.concat()));
    let of_the_page = r#"<Shapes><Shape ID="6" Type="Shape" MasterShape="6"/><Shape ID="7" Type="Shape" MasterShape="7"/></Shapes>"#;
    drawing(&group, &instance(9, "Group", 3.0, "", of_the_page))
}

/// A shape whose master puts its pin at half its size, so that its lower left corner is the page's.
fn placed_by_its_size() -> Vec<u8> {
    let pins = [r#"<Cell N="PinX" V="1"/>"#, r#"<Cell N="PinY" V="1"/>"#];
    let placed = frame(2.0, 2.0)
        .replace(pins[0], r#"<Cell N="PinX" V="1" F="GUARD(Width/2)"/>"#)
        .replace(pins[1], r#"<Cell N="PinY" V="1" F="GUARD(Height/2)"/>"#);
    let own = cells(&[
        ("PinX", 2.0, "Inh"),
        ("PinY", 3.0, "Inh"),
        ("Width", 4.0, ""),
        ("Height", 6.0, ""),
        ("LocPinX", 2.0, "Inh"),
        ("LocPinY", 3.0, "Inh"),
    ]);
    drawing(&made(5, "Shape", &placed, &outline(2.0, 2.0)), &format!(r#"<Shape ID="1" Type="Shape" Master="1">{own}</Shape>"#))
}

/// Where the shape in the place `path` of the first page is.
fn at(doc: &Document, path: &[u32]) -> SheetRef {
    SheetRef::Shape(ShapeRef { owner: Owner::Page(doc.pages.get(0).unwrap().id), path: path.to_vec() })
}

/// What the cell `name` of the shape resolves to: its value, and its formula with the master's group 5 named as the page's 9.
fn given(doc: &Document, path: &[u32], name: &str) -> (Option<String>, Option<String>) {
    let resolver = Resolver::new(doc);
    let Some(found) = resolver.resolve(&at(doc, path), &CellAddr::direct(name)) else { return (None, None) };
    let formula = found.formula.cell.and_then(|cell| cell.formula.text()).map(|text| text.replace("Sheet.5!", "Sheet.9!"));
    (found.value.cell.and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_ascii_lowercase()), formula)
}

/// The number the cell resolves to.
fn number(doc: &Document, path: &[u32], name: &str) -> f64 {
    let resolver = Resolver::new(doc);
    let found = resolver.resolve(&at(doc, path), &CellAddr::direct(name)).unwrap_or_else(|| panic!("{name}"));
    found.value.cell.and_then(|cell| cell.value.as_ref()?.number()).unwrap_or_else(|| panic!("{name} is a number"))
}

/// Whether the shape itself holds a formula in the cell.
fn holds_a_formula(doc: &Document, path: &[u32], name: &str) -> bool {
    let resolver = Resolver::new(doc);
    let SheetRef::Shape(at) = at(doc, path) else { return false };
    resolver.shape(&at).and_then(|shape| shape.sheet.cell(name)).is_some_and(|cell| matches!(cell.formula, FormulaSlot::Local(_)))
}

/// The cells `names` of the shapes at `paths` resolve in the file to what they resolve to in the drawing, value and formula, the formula one of a master.
fn given_the_same(trip: &Trip, paths: &[&[u32]], names: &[&str]) {
    let after = trip.after();
    for path in paths {
        for name in names {
            let was = given(&trip.before, path, name);
            assert!(was.1.is_some(), "{path:?}.{name}: the master gives a formula");
            assert_eq!(given(&after, path, name), was, "{path:?}.{name}");
        }
    }
}

/// The command run in the drawing that was never saved and in the file opened again makes the same of the cells `names` of the shape at `path`, and something else than what they were.
fn moves_alike(trip: &Trip, (command, params): (&str, Value), path: &[u32], names: &[&str]) {
    let done = |mut session: diacraft_engine::Session| {
        run(&mut session, command, params.clone());
        session.document().unwrap().clone()
    };
    let (never_saved, reopened) = (done(trip.first()), done(trip.open()));
    let mut moved = false;
    for name in names {
        let (wanted, found) = (given(&never_saved, path, name), given(&reopened, path, name));
        moved |= wanted.0 != given(&trip.before, path, name).0;
        assert_eq!(found, wanted, "{command} {params}: {name}");
    }
    assert!(moved, "{command} {params}: something moves");
}

/// The file opened and saved under another name is the same file.
fn saved_again_the_same(trip: &Trip) {
    let mut session = trip.open();
    let path = trip.beside("c.odg");
    let said = run(&mut session, "file.save_as", json!({ "path": path }));
    assert_eq!(said["checked"]["classes"], json!([]), "{said}");
    assert_eq!(content_of(&std::fs::read(&path).unwrap()), content_of(&trip.bytes()));
}

/// The text of the value the cell resolves to.
fn value_text(doc: &Document, path: &[u32], name: &str) -> String {
    given(doc, path, name).0.unwrap_or_else(|| panic!("{path:?}.{name} has a value"))
}

#[test]
fn a_shape_goes_on_following_the_theme_formulas_of_its_master() {
    let trip = Trip::of(&themed());
    let names = ["LineWeight", "FillForegnd", "LineColor"];
    given_the_same(&trip, &[&[0], &[1]], &names);
    let after = trip.after();
    for name in names {
        assert!(!holds_a_formula(&after, &[0], name) && !holds_a_formula(&after, &[1], name), "{name} is the master's still");
    }
    for theme in ["fernwood", "none"] {
        let params = json!({ "theme": theme, "scope": "all" });
        let applied = |mut session: diacraft_engine::Session| {
            run(&mut session, "theme.apply", params.clone());
            session.document().unwrap().clone()
        };
        let (never_saved, reopened) = (applied(trip.first()), applied(trip.open()));
        for name in names {
            for path in [[0], [1]] {
                assert_eq!(given(&reopened, &path, name), given(&never_saved, &path, name), "{theme}: {path:?}.{name}");
            }
        }
    }
    trip.same();
    trip.holds_after("shape.format", json!({ "ids": [1], "fill": "#123456" }));
    trip.holds_after("theme.apply", json!({ "theme": "fernwood", "scope": "all" }));
    saved_again_the_same(&trip);
}

/// The file says the value of each cell in its markup, and a value that another program writes there is the shape's.
#[test]
fn a_look_another_program_gives_a_shape_stands_over_the_formula_of_its_master() {
    let trip = Trip::of(&themed());
    let content = content_of(&trip.bytes());
    for (said, other) in [
        ("svg:stroke-width=\"0.0762cm\"", "svg:stroke-width=\"0.2cm\""),
        ("draw:fill-color=\"#336699\"", "draw:fill-color=\"#00ff00\""),
        ("svg:stroke-color=\"#993300\"", "svg:stroke-color=\"#0000ff\""),
    ] {
        assert!(content.contains(said), "{said}: {content}");
        let read = trip.with_part("content.xml", content.replace(said, other));
        let shown = |name: &str| given(&read, &[0], name);
        match other.split('=').next().unwrap() {
            "svg:stroke-width" => {
                assert!((number(&read, &[0], "LineWeight") - 0.2 / 2.54).abs() < 1e-6, "{:?}", shown("LineWeight"));
                assert_eq!(shown("LineWeight").1, None);
            }
            "draw:fill-color" => assert_eq!(shown("FillForegnd"), (Some("#00ff00".to_owned()), None)),
            _ => assert_eq!(shown("LineColor"), (Some("#0000ff".to_owned()), None)),
        }
    }
}

#[test]
fn a_member_keeps_the_look_formulas_of_its_master() {
    let trip = Trip::of(&rounded_in_a_group());
    let names = ["FillGradientEnabled", "Rounding", "LineWeight", "ShdwPattern", "ShapeShdwOffsetX"];
    given_the_same(&trip, &[&[0, 0]], &names);
    moves_alike(&trip, ("shape.size", json!({ "ids": [9], "width": 4.0 })), &[0, 0], &["Rounding", "ShapeShdwOffsetX"]);
    trip.same();
    trip.holds_after("shape.size", json!({ "ids": [9], "width": 4.0 }));
    trip.holds_after("shape.format", json!({ "ids": [1], "fill": "#123456" }));
    saved_again_the_same(&trip);
}

#[test]
fn a_pin_that_is_not_in_the_middle_keeps_the_formula_of_its_master() {
    let trip = Trip::of(&pinned_at_the_corner());
    given_the_same(&trip, &[&[0], &[1]], &["LocPinX", "LocPinY"]);
    for (id, path) in [(1, [0]), (2, [1])] {
        let size = json!({ "ids": [id], "width": 1.5, "height": 3.0 });
        moves_alike(&trip, ("shape.size", size.clone()), &path, &["LocPinY", "PinY", "Height"]);
        trip.holds_after("shape.size", size);
    }
    trip.same();
    saved_again_the_same(&trip);
}

/// Another program makes the shape higher from its lower edge: the pin stays at the upper left corner.
#[test]
fn a_pin_by_a_formula_follows_the_size_another_program_gives() {
    let trip = Trip::of(&pinned_at_the_corner());
    let content = content_of(&trip.bytes());
    assert!(content.contains("svg:height=\"2.54cm\""), "{content}");
    let read = trip.with_part("content.xml", content.replacen("svg:height=\"2.54cm\"", "svg:height=\"7.62cm\"", 1));
    for (name, want) in [("Height", 3.0), ("LocPinY", 3.0), ("PinY", 8.0)] {
        assert!((number(&read, &[0], name) - want).abs() < 1e-9, "{name}: {}", number(&read, &[0], name));
    }
}

#[test]
fn a_size_keeps_the_formula_of_its_master() {
    let trip = Trip::of(&high_as_a_user_cell());
    given_the_same(&trip, &[&[0]], &["Height", "LocPinY"]);
    moves_alike(&trip, ("sheet.set_cell", json!({ "id": 1, "cell": "User.MadeHeight.Value", "formula": "2" })), &[0], &["Height", "LocPinY"]);
    trip.same();
    trip.holds_after("sheet.set_cell", json!({ "id": 1, "cell": "User.MadeHeight.Value", "formula": "2" }));
    trip.holds_after("shape.size", json!({ "ids": [1], "height": 3.0 }));
    saved_again_the_same(&trip);
}

/// A formula that asks the theme and one of a thousand sums are no formulas of a shape in the file: the shape leaves them to its master, and shows the size.
#[test]
fn a_size_by_a_formula_that_a_shape_cannot_hold_stays_its_masters() {
    let sums = format!("1{}", "+0".repeat(1000));
    for formula in ["THEMEVAL(&quot;LineWeight&quot;,1)", &sums] {
        let frame = frame(1.0, 1.0).replace(r#"<Cell N="Height" V="1"/>"#, &format!(r#"<Cell N="Height" V="1" F="{formula}"/>"#));
        let trip = Trip::of(&drawing(&made(5, "Shape", &frame, &outline(1.0, 1.0)), &instance(1, "Shape", 3.0, "", "")));
        given_the_same(&trip, &[&[0]], &["Height"]);
        assert!(!holds_a_formula(&trip.after(), &[0], "Height"), "{formula}");
        assert!(content_of(&trip.bytes()).contains("svg:height=\"2.54cm\""), "{formula}");
        trip.same();
        trip.holds_after("shape.size", json!({ "ids": [1], "height": 3.0 }));
        saved_again_the_same(&trip);
    }
}

#[test]
fn a_line_of_a_group_keeps_the_formulas_of_its_ends() {
    let trip = Trip::of(&line_across_a_group());
    let ends = ["BeginX", "BeginY", "EndX", "EndY"];
    given_the_same(&trip, &[&[0, 0]], &ends);
    moves_alike(&trip, ("shape.size", json!({ "ids": [9], "width": 4.0, "height": 3.0 })), &[0, 0], &["BeginX", "BeginY", "EndX", "EndY", "Width"]);
    trip.same();
    trip.holds_after("shape.size", json!({ "ids": [9], "width": 4.0, "height": 3.0 }));
    trip.holds_after("shape.rotate", json!({ "ids": [9], "angle": 30 }));
    saved_again_the_same(&trip);
}

#[test]
fn a_shadow_that_follows_another_member_goes_on_following_it() {
    let trip = Trip::of(&shadow_of_another_member());
    let names = ["ShdwPattern", "ShdwForegnd", "ShdwForegndTrans", "ShapeShdwType", "ShapeShdwOffsetX", "ShapeShdwOffsetY"];
    given_the_same(&trip, &[&[0, 1]], &names);
    let set = json!({ "id": 6, "cell": "ShapeShdwOffsetX", "formula": "0.3 in" });
    moves_alike(&trip, ("sheet.set_cell", set.clone()), &[0, 1], &["ShapeShdwOffsetX"]);
    trip.same();
    trip.holds_after("sheet.set_cell", set);
    saved_again_the_same(&trip);
}

#[test]
fn a_place_by_the_size_of_the_shape_keeps_the_formula_of_its_master() {
    let trip = Trip::of(&placed_by_its_size());
    given_the_same(&trip, &[&[0]], &["PinX", "PinY", "LocPinX", "LocPinY"]);
    let wider = json!({ "id": 1, "cell": "Width", "formula": "5 in" });
    moves_alike(&trip, ("sheet.set_cell", wider.clone()), &[0], &["PinX", "LocPinX"]);
    // (The place is guarded, so no drag moves the shape.)
    assert_eq!((trip.classes(), differences(&trip.before, &trip.after())), (Vec::new(), Vec::new()));
    trip.holds_after("sheet.set_cell", wider);
    saved_again_the_same(&trip);
}

/// The check after a save asks what each cell resolves to, value and formula: a file that lost the formula of a master is told, whatever cell it is.
#[test]
fn a_formula_of_a_master_that_a_file_stops_is_a_difference() {
    let stopped = |bytes: &[u8], path: &[u32], name: &str| {
        let trip = Trip::of(bytes);
        let mut after = trip.after();
        let shown = value_text(&after, path, name);
        let page = Arc::make_mut(after.pages.get_mut(0).unwrap());
        let mut list = &mut page.shapes;
        for place in &path[..path.len() - 1] {
            list = &mut Arc::make_mut(list.get_mut(*place as usize).unwrap()).children;
        }
        let shape = Arc::make_mut(list.get_mut(*path.last().unwrap() as usize).unwrap());
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), Cell::constant(diacraft_doc::Value::from_text(&shown)));
        (explain_odg(&trip.before, &after), trip)
    };
    let cases: [(Vec<u8>, &[u32], &str); 9] = [
        (themed(), &[0], "LineWeight"),
        (themed(), &[1], "LineWeight"),
        (themed(), &[0], "FillForegnd"),
        (rounded_in_a_group(), &[0, 0], "FillGradientEnabled"),
        (rounded_in_a_group(), &[0, 0], "Rounding"),
        (pinned_at_the_corner(), &[0], "LocPinY"),
        (pinned_at_the_corner(), &[1], "LocPinY"),
        (high_as_a_user_cell(), &[0], "Height"),
        (line_across_a_group(), &[0, 0], "BeginX"),
    ];
    for (bytes, path, name) in cases {
        let (found, trip) = stopped(&bytes, path, name);
        assert_eq!(explain_odg(&trip.before, &trip.after()), Vec::<String>::new(), "{path:?}.{name}: the file as it was written");
        assert_eq!(found.len(), 1, "{path:?}.{name}: {found:?}");
        assert!(found[0].contains(name) && found[0].contains("formula"), "{path:?}.{name}: {found:?}");
    }
}

/// A program that knows no master draws the corners of a shape of the page round, as round as its master says: the outline in the file is the one of a shape with the same rounding of its own, and the
/// shape opened again holds no rounding of its own.
#[test]
fn a_rounding_of_a_master_is_drawn_in_the_file_and_stays_the_masters() {
    let trip = Trip::of(&rounded_by_the_master());
    let content = content_of(&trip.bytes());
    let paths: Vec<&str> =
        content.match_indices("draw:enhanced-path=\"").map(|(at, found)| content[at + found.len()..].split('"').next().unwrap()).collect();
    assert_eq!(paths.len(), 2, "{content}");
    assert!(paths[1].contains(['A', 'W', 'C']), "a shape with a rounding of its own is drawn round: {}", paths[1]);
    assert_eq!(paths[0], paths[1], "the rounding of the master is written as the shape's own is");
    let after = trip.after();
    assert!((number(&after, &[0], "Rounding") - 0.1).abs() < 1e-9);
    let resolver = Resolver::new(&after);
    let SheetRef::Shape(first) = at(&after, &[0]) else { panic!("the first shape of the page") };
    let own = resolver.shape(&first).and_then(|shape| shape.sheet.cell("Rounding"));
    assert!(own.is_none_or(|cell| cell.formula == FormulaSlot::Inherit), "the shape holds no rounding of its own");
    trip.same();
}
