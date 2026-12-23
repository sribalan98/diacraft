//! The numbers of a group's member that the markup of an `.odg` does not say come back as they were: a turn of half a turn written the other way round, a pin beside the line it belongs to, the turn of a
//! line of no length, and a side below 0.

use std::f64::consts::{FRAC_PI_2, PI};

use diacraft_testkit::package::{MasterSpec, VsdxBuilder};
use serde_json::json;

use super::{Trip, cells, drawing, lines, page, root_style, shape, value};
use crate::support::odg_build::content_of;

/// The ends of a line that reads the size of its group, each with its formula.
const BY_THE_GROUP: [(&str, f64, &str); 4] = [
    ("BeginX", 0.5, "Sheet.9!Width*0.1666666667"),
    ("BeginY", 1.0, "Sheet.9!Height*0.5"),
    ("EndX", 2.5, "Sheet.9!Width-0.5"),
    ("EndY", 1.0, "Sheet.9!Height*0.5"),
];

/// The frame of a shape whose pin is at its middle, turned `angle`.
fn frame((x, y): (f64, f64), (w, h): (f64, f64), angle: f64) -> String {
    cells(&[
        ("PinX", x, ""),
        ("PinY", y, ""),
        ("Width", w, ""),
        ("Height", h, ""),
        ("LocPinX", w / 2.0, "Width*0.5"),
        ("LocPinY", h / 2.0, "Height*0.5"),
        ("Angle", angle, ""),
    ])
}

/// A drawing of a group 3 by 2, turned `angle`, that holds the member `member` (its ID 1) and a plain box beside it.
fn grouped(angle: f64, member: &str) -> Vec<u8> {
    let beside =
        shape(2, r#"Type="Shape""#, &format!("{}{}", frame((2.5, 1.6), (0.5, 0.4), 0.0), lines(&[(0.0, 0.0), (0.5, 0.0), (0.5, 0.4), (0.0, 0.0)])));
    drawing(&shape(
        9,
        r#"Type="Group" NameU="Nine" Name="Nine""#,
        &format!("{}<Shapes>{member}{beside}</Shapes>", frame((3.0, 8.0), (3.0, 2.0), angle)),
    ))
}

/// The edits every file here is saved after: the group moved and turned, the member moved, and the member given another fill.
fn edited(trip: &Trip) {
    trip.holds_after("shape.move", json!({ "ids": [9], "dx": 0.5, "dy": 0.25 }));
    trip.holds_after("shape.rotate", json!({ "ids": [9], "angle": 30 }));
    trip.holds_after("shape.move", json!({ "ids": [1], "dx": 0.25, "dy": -0.125 }));
    trip.holds_after("shape.format", json!({ "ids": [1], "line": "#123456" }));
}

/// A member turned by minus half a turn, and by more than one, in an upright and a turned group: the angle comes back as the number it was.
#[test]
fn a_member_turned_half_a_turn_back_keeps_its_angle_in_a_turned_group() {
    // Half a turn as a file writes it, with 13 decimals.
    let half = (PI * 1e13).round() / 1e13;
    for group in [0.0, PI, half, -FRAC_PI_2, 2.0, 0.3] {
        for own in [-PI, -half, PI, -3.5, 4.0, 7.0, 2.0, 0.0] {
            let member = shape(
                1,
                r#"Type="Shape""#,
                &format!("{}{}", frame((1.0, 1.0), (1.5, 1.0), own), lines(&[(0.0, 0.0), (1.5, 0.0), (1.5, 1.0), (0.0, 0.0)])),
            );
            let trip = Trip::of(&grouped(group, &member));
            // (A turn of 0 is no turn, which a file has no cell for.)
            let read = if own == 0.0 { own } else { value(&trip.after(), 1, "Angle") };
            assert!((read - own).abs() < 1e-9, "{own} in a group turned {group}: {read}");
            if group != 0.3 && own < 0.0 {
                trip.same();
                edited(&trip);
            }
        }
    }
}

/// A line of the group from `begin` to `end` with the pin and the turn given, and the formula of its `BeginX`.
fn line(begin: (f64, f64), end: (f64, f64), pin: (f64, f64), angle: f64, begin_x: &str) -> String {
    let w = (end.0 - begin.0).hypot(end.1 - begin.1);
    let own = cells(&[
        ("PinX", pin.0, ""),
        ("PinY", pin.1, ""),
        ("Width", w, ""),
        ("Height", 0.0, ""),
        ("LocPinX", w / 2.0, ""),
        ("LocPinY", 0.0, ""),
        ("Angle", angle, ""),
        ("BeginX", begin.0, begin_x),
        ("BeginY", begin.1, ""),
        ("EndX", end.0, ""),
        ("EndY", end.1, ""),
    ]);
    shape(1, r#"Type="Shape""#, &format!("{own}{}", lines(&[(0.0, 0.0), (w, 0.0)])))
}

/// A line whose pin is not the middle of its ends, by a number of its own or by a formula of an end, and one whose turn is not the way from one end to the other: the numbers come back, in an upright, a
/// turned and a flipped group.
#[test]
fn a_line_of_a_group_whose_pin_is_beside_it_keeps_the_pin() {
    let lines = [
        ("a pin above the line", line((0.5, 0.5), (2.5, 0.5), (1.5, 1.0), 0.0, "")),
        ("a begin worked out elsewhere", line((0.9, 0.5), (2.5, 0.5), (1.5, 0.5), 0.0, "Sheet.9!Width*0.3")),
        ("a pin off by the fourth place", line((0.5, 0.5), (2.5, 1.5), (1.5001, 0.9999), 0.4636, "")),
        ("a turn of its own", line((0.5, 0.5), (2.5, 0.5), (1.5, 0.5), 0.25, "")),
    ];
    for (what, member) in &lines {
        for group in [0.0, 0.5, PI] {
            let trip = Trip::of(&grouped(group, member));
            assert!(content_of(&trip.bytes()).contains("<draw:line"), "{what}: a line");
            let after = trip.after();
            for cell in ["PinX", "PinY", "Angle"] {
                let (was, read) = (value(&trip.before, 1, cell), value(&after, 1, cell));
                assert!((was - read).abs() < 1e-9, "{what}, in a group turned {group}: {cell} is {was} and reads {read}");
            }
            trip.same();
            edited(&trip);
        }
    }
}

/// A line whose pin another program did not see: it moves the end in the file, and the line reads as its ends say.
#[test]
fn a_line_another_program_stretched_is_read_as_its_ends_say() {
    let trip = Trip::of(&grouped(0.0, &line((0.5, 0.5), (2.5, 0.5), (1.5, 1.0), 0.0, "")));
    let content = content_of(&trip.bytes());
    let from = content.find("svg:x2=\"").unwrap() + "svg:x2=\"".len();
    let to = from + content[from..].find('"').unwrap();
    let stretched = format!("{}12cm{}", &content[..from], &content[to..]);
    let read = trip.with_part("content.xml", stretched);
    let middle = (value(&read, 1, "BeginY") + value(&read, 1, "EndY")) / 2.0;
    assert!((value(&read, 1, "PinY") - middle).abs() < 1e-6, "{} beside {middle}", value(&read, 1, "PinY"));
}

/// A drawing of an instance of a master, a group 2 by 2 that holds `made`: the instance has the size `(w, h)`, and its one member holds the cells `own` as inherited ones.
fn of_master(made: &str, (w, h): (f64, f64), own: &[(&str, f64)]) -> Vec<u8> {
    let group = shape(5, r#"Type="Group" NameU="Made" Name="Made""#, &format!("{}<Shapes>{made}</Shapes>", frame((1.0, 1.0), (2.0, 2.0), 0.0)));
    let inherited: Vec<(&str, f64, &str)> = own.iter().map(|(name, v)| (*name, *v, "Inh")).collect();
    let member = format!(r#"<Shape ID="1" Type="Shape" MasterShape="6">{}</Shape>"#, cells(&inherited));
    let instance = format!(
        r#"<Shape ID="9" Type="Group" Master="2" NameU="Nine" Name="Nine">{}<Shapes>{member}</Shapes></Shape>"#,
        cells(&[("PinX", 3.0, ""), ("PinY", 8.0, ""), ("Width", w, ""), ("Height", h, ""), ("LocPinX", w / 2.0, ""), ("LocPinY", h / 2.0, "")])
    );
    VsdxBuilder::new().styles(&root_style("")).master(MasterSpec::new(2, "Made").shapes(&group)).page(page("", &instance)).build()
}

/// A line of a master whose ends come together, or a rounding apart, in the instance: its turn is what the cell holds, whatever the ends say of it.
#[test]
fn a_line_of_no_length_in_an_instance_keeps_its_turn() {
    let made = shape(
        6,
        r#"Type="Shape""#,
        &format!(
            "{}{}",
            cells(&[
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
            ]),
            lines(&[(0.0, 0.0), (1.0, 0.0)])
        ),
    );
    let at = |x: f64, y: f64, apart: f64| {
        [
            ("PinX", x),
            ("PinY", y),
            ("Width", 2.0 * apart),
            ("LocPinX", apart),
            ("Angle", 0.023),
            ("BeginX", x - apart),
            ("BeginY", y),
            ("EndX", x + apart),
            ("EndY", y),
        ]
    };
    for (size, own) in
        [((2.0, 2.0), at(1.0, 1.0, 1e-14)), ((2.0, 2.0), at(1.0, 1.0, 0.0)), ((0.2, -4.0), at(-1.0, -2.0, 1e-14)), ((0.2, -4.0), at(-1.0, -2.0, 0.5))]
    {
        let trip = Trip::of(&of_master(&made, size, &own));
        trip.same();
        assert!((value(&trip.after(), 1, "Angle") - 0.023).abs() < 1e-9, "{size:?}");
    }
}

/// A member with a side below 0, by a number of its own or by its master's: written on the frame it takes up, and read with the side it has.
#[test]
fn a_member_with_a_side_below_0_keeps_it() {
    let made = shape(
        6,
        r#"Type="Shape""#,
        &format!(
            "{}{}",
            cells(&[
                ("PinX", 1.0, "Sheet.5!Width*0.5"),
                ("PinY", 0.0, "Sheet.5!Height*0"),
                ("Width", 1.0, "Sheet.5!Width*0.5"),
                ("Height", 0.2, "Sheet.5!Height*0.1"),
                ("LocPinX", 0.5, "Width*0.5"),
                ("LocPinY", 0.0, "Height*0"),
                ("Angle", 0.0, ""),
            ]),
            lines(&[(0.0, 0.0), (1.0, 0.0)])
        ),
    );
    let trip = Trip::of(&of_master(&made, (2.0, 2.0), &[("Height", -0.2)]));
    assert!(!content_of(&trip.bytes()).contains("svg:height=\"-"), "a length of an element is none below 0");
    assert_eq!(value(&trip.after(), 1, "Height"), -0.2);
    trip.same();
    for (w, h) in [(1.5, -1.0), (-1.5, 1.0), (-1.5, -1.0)] {
        for (group, own) in [(0.0, 0.0), (0.7, 0.0), (0.0, 0.4), (-1.0, 0.4)] {
            let outline = lines(&[(0.0, 0.0), (w, 0.0), (w, h), (0.0, 0.0)]);
            let trip =
                Trip::of(&grouped(group, &shape(1, r#"Type="Shape""#, &format!("{}{outline}<Text>in</Text>", frame((1.0, 1.0), (w, h), own)))));
            assert!(!content_of(&trip.bytes()).contains("=\"-0."), "no side below 0");
            assert_eq!((value(&trip.after(), 1, "Width"), value(&trip.after(), 1, "Height")), (w, h));
            trip.same();
            edited(&trip);
        }
    }
}

/// The same on the page itself: the drawing and the connection points of the shape stand where they were.
#[test]
fn a_shape_with_a_side_below_0_keeps_it() {
    let point = |ix: u32, x: f64, y: f64| format!(r#"<Row T="Connection" IX="{ix}">{}</Row>"#, cells(&[("X", x, ""), ("Y", y, "")]));
    let points = format!(r#"<Section N="Connection">{}{}</Section>"#, point(0, -0.5, 0.25), point(1, -1.5, 1.0));
    let own = format!("{}{points}{}<Text>in</Text>", frame((3.0, 8.0), (-1.5, 1.0), 0.0), lines(&[(0.0, 0.0), (-1.5, 0.0), (-1.5, 1.0), (0.0, 0.0)]));
    let trip = Trip::of(&drawing(&shape(1, r#"Type="Shape""#, &own)));
    let content = content_of(&trip.bytes());
    assert!(content.contains("draw:glue-points=\"14400 16200 0 0\""), "the points of the frame drawn: {content}");
    trip.same();
    trip.holds_after("shape.rotate", json!({ "ids": [1], "angle": 30 }));
    trip.holds_after("shape.format", json!({ "ids": [1], "fill": "#123456" }));
}

/// A group 3 by 2 with the text `words`, a box that fills it and a line with the ends [`BY_THE_GROUP`].
fn worded(words: &str) -> Vec<u8> {
    let frame_of_line = cells(&[
        ("PinX", 1.5, "(BeginX+EndX)/2"),
        ("PinY", 1.0, "(BeginY+EndY)/2"),
        ("Width", 2.0, "SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"),
        ("Height", 0.0, ""),
        ("LocPinX", 1.0, "Width*0.5"),
        ("LocPinY", 0.0, "Height*0.5"),
        ("Angle", 0.0, "ATAN2(EndY-BeginY,EndX-BeginX)"),
    ]);
    let line = shape(1, r#"Type="Shape""#, &format!("{frame_of_line}{}{}", cells(&BY_THE_GROUP), lines(&[(0.0, 0.0), (2.0, 0.0)])));
    let filling = shape(
        2,
        r#"Type="Shape""#,
        &format!("{}{}", frame((1.5, 1.0), (3.0, 2.0), 0.0), lines(&[(0.0, 0.0), (3.0, 0.0), (3.0, 2.0), (0.0, 2.0), (0.0, 0.0)])),
    );
    let inner = format!("{}{words}<Shapes>{line}{filling}</Shapes>", frame((3.0, 8.0), (3.0, 2.0), 0.0));
    drawing(&shape(9, r#"Type="Group" NameU="Nine" Name="Nine""#, &inner))
}

/// The formula of the cell `name` of the shape 1, a member of the group 9.
fn formula(doc: &diacraft_doc::Document, name: &str) -> Option<String> {
    let page = doc.pages.get(0).unwrap();
    let group = page.shapes.iter().find(|shape| shape.id == 9).unwrap();
    let line = group.children.iter().find(|shape| shape.id == 1).unwrap();
    line.sheet.cell(name).and_then(|cell| cell.formula.text().map(str::to_owned))
}

/// **The ends of a line that read the size of its group keep their formulas in a group with a text of its own whose members fill it**: the group is read back on the frame of the shape that shows the text, and
/// the ends of its lines are judged in that frame. One mark of a text is a text.
#[test]
fn the_ends_of_a_line_that_read_the_group_keep_their_formulas_in_a_group_with_words() {
    for words in ["", "<Text>made words</Text>", r#"<Text><cp IX="0"/></Text>"#] {
        let trip = Trip::try_of(&worded(words)).unwrap_or_else(|refused| panic!("{words}: {refused}"));
        for (name, was, by) in BY_THE_GROUP {
            assert_eq!(formula(&trip.after(), name).as_deref(), Some(by), "{words}: {name}");
            assert!((value(&trip.after(), 1, name) - was).abs() < 1e-9, "{words}: {name} is {}", value(&trip.after(), 1, name));
        }
        trip.same();
        trip.holds_after("shape.move", json!({ "ids": [9], "dx": 0.5, "dy": 0.25 }));
        trip.holds_after("shape.format", json!({ "ids": [1], "line": "#123456" }));
    }
}

/// **An end that another program moved in such a group is where the file says**: its formula no longer gives the place, and is left out.
#[test]
fn an_end_another_program_moved_in_a_group_with_words_is_read_where_it_is() {
    let trip = Trip::of(&worded("<Text>made words</Text>"));
    let content = content_of(&trip.bytes());
    let line = content.find("<draw:line").unwrap();
    let from = line + content[line..].find("svg:x2=\"").unwrap() + "svg:x2=\"".len();
    let to = from + content[from..].find('"').unwrap();
    // The group's left edge is 1.5 in from the page's: 9.398 cm is 2.2 in from it.
    let read = trip.with_part("content.xml", format!("{}9.398cm{}", &content[..from], &content[to..]));
    assert!((value(&read, 1, "EndX") - 2.2).abs() < 1e-3, "{}", value(&read, 1, "EndX"));
    assert_eq!(formula(&read, "EndX"), None);
    assert_eq!(formula(&read, "BeginX").as_deref(), Some("Sheet.9!Width*0.1666666667"));
}

/// **A group with words that another program moved as a whole keeps the formulas of its lines**: every element of the group stands as far from the others as it did.
#[test]
fn a_group_with_words_another_program_moved_keeps_the_formulas_of_its_lines() {
    let trip = Trip::of(&worded("<Text>made words</Text>"));
    let mut content = content_of(&trip.bytes());
    for name in ["svg:x=\"", "svg:x1=\"", "svg:x2=\""] {
        let mut from = 0;
        while let Some(at) = content[from..].find(name).map(|at| from + at + name.len()) {
            let to = at + content[at..].find("cm\"").unwrap();
            let moved = content[at..to].parse::<f64>().unwrap() + 2.54;
            content.replace_range(at..to, &format!("{moved}"));
            from = at;
        }
    }
    let read = trip.with_part("content.xml", content);
    assert!((value(&read, 9, "PinX") - 4.0).abs() < 1e-3, "{}", value(&read, 9, "PinX"));
    for (name, was, by) in BY_THE_GROUP {
        assert_eq!(formula(&read, name).as_deref(), Some(by), "{name}");
        assert!((value(&read, 1, name) - was).abs() < 1e-3, "{name} is {}", value(&read, 1, name));
    }
}
