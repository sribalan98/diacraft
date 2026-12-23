//! A group whose frame goes left or down (a side below 0, as a line drawn from right to left gives a one-dimensional group) or has no height is written on the lengths it takes up: its words and its own
//! figure are drawn there, and its own numbers ride in DiaCraft's data.

use serde_json::json;

use super::{Trip, cells, drawing, lines, shape, value};
use crate::support::odg_build::content_of;

/// The cells of the frame of a group with the pin (`x`, `y`) at its middle.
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

/// A member of a group: a box with the middle and the size given.
fn member(id: u32, at: (f64, f64), (w, h): (f64, f64)) -> String {
    shape(id, r#"Type="Shape""#, &format!("{}{}", frame(at, (w, h), 0.0), lines(&[(0.0, 0.0), (w, 0.0), (w, h), (0.0, h), (0.0, 0.0)])))
}

/// The ends of a group that is a line from the one point to the other.
fn ends(begin: (f64, f64), end: (f64, f64)) -> String {
    cells(&[("BeginX", begin.0, ""), ("BeginY", begin.1, ""), ("EndX", end.0, ""), ("EndY", end.1, "")])
}

/// A group with the cells `own`, the outline and the text given, and two members in the frame of `size`.
fn group(own: &str, outline: &str, text: &str, size: (f64, f64)) -> Vec<u8> {
    let members = [member(1, (size.0 / 4.0, size.1 / 2.0), (0.5, 0.25)), member(2, (size.0 / 2.0, size.1), (0.25, 0.25))].concat();
    drawing(&shape(9, r#"Type="Group" NameU="Nine" Name="Nine""#, &format!("{own}{outline}<Shapes>{members}</Shapes>{text}")))
}

/// The edits every file here is saved after: the group moved, turned and given other words.
fn edited(trip: &Trip) {
    trip.holds_after("shape.move", json!({ "ids": [9], "dx": 0.5, "dy": 0.25 }));
    trip.holds_after("shape.rotate", json!({ "ids": [9], "angle": 30 }));
    trip.holds_after("shape.set_text", json!({ "id": 9, "text": "other words" }));
    trip.holds_after("shape.move", json!({ "ids": [1], "dx": 0.125, "dy": 0.125 }));
}

/// The size of the element that holds the words of the group: the custom shape with the paragraph.
fn face_size(content: &str, words: &str) -> (String, String) {
    // (The words stand in DiaCraft's data of the style too, before the paragraph.)
    let at = content.find(&format!(">{words}</text:")).unwrap_or_else(|| panic!("the words are in {content}"));
    let open = content[..at].rfind("<draw:custom-shape").expect("a custom shape holds the words");
    let attr = |name: &str| {
        let from = content[open..].find(&format!("{name}=\"")).unwrap() + open + name.len() + 2;
        content[from..from + content[from..].find('"').unwrap()].to_owned()
    };
    (attr("svg:width"), attr("svg:height"))
}

/// A two-dimensional group with one side or both below 0 that carries words, blank ones or none, with an outline of its own and without: every number is what it was, and the words are drawn on a frame of
/// their lengths.
#[test]
fn a_group_with_a_side_below_0_keeps_its_frame_and_its_words() {
    for size in [(-3.0, 2.0), (3.0, -2.0), (-3.0, -2.0)] {
        for (text, outline) in [("<Text>words</Text>", true), ("<Text>words</Text>", false), ("<Text> </Text>", false), ("", true)] {
            let (w, h) = size;
            let figure = if outline { lines(&[(0.0, 0.0), (w, 0.0), (w, h), (0.0, 0.0)]) } else { String::new() };
            for angle in [0.0, 0.75] {
                let trip = Trip::of(&group(&frame((3.0, 7.0), size, angle), &figure, text, size));
                let what = format!("{size:?} {text:?} {outline} {angle}");
                let content = content_of(&trip.bytes());
                assert!(!content.contains("svg:width=\"-") && !content.contains("svg:height=\"-"), "{what}: {content}");
                if text.contains("words") {
                    assert_eq!(face_size(&content, "words"), ("7.62cm".to_owned(), "5.08cm".to_owned()), "{what}");
                }
                let after = trip.after();
                assert_eq!((value(&after, 9, "Width"), value(&after, 9, "Height")), size, "{what}");
                trip.same();
                if text.contains("words") {
                    edited(&trip);
                }
            }
        }
    }
}

/// A one-dimensional group drawn to the left, down, or with no height, with words, blank words and none.
#[test]
fn a_one_dimensional_group_drawn_backward_or_flat_keeps_its_frame_and_its_words() {
    for (begin, end, size) in [
        ((6.0, 7.0), (2.0, 7.0), (-4.0, 0.5)),
        ((6.0, 7.0), (2.0, 5.0), (-4.0, -2.0)),
        ((2.0, 7.0), (6.0, 7.0), (4.0, 0.0)),
        ((6.0, 7.0), (2.0, 7.0), (-4.0, 0.0)),
        ((2.0, 7.0), (2.0, 3.0), (0.0, -4.0)),
    ] {
        for (text, outline) in [("<Text>words</Text>", true), ("<Text>words</Text>", false), ("<Text> </Text>", false), ("", false)] {
            let middle = ((begin.0 + end.0) / 2.0, (begin.1 + end.1) / 2.0);
            let own = format!("{}{}", frame(middle, size, 0.0), ends(begin, end));
            let figure = if outline { lines(&[(0.0, size.1 / 2.0), (size.0, size.1 / 2.0)]) } else { String::new() };
            let trip = Trip::of(&group(&own, &figure, text, size));
            let what = format!("{size:?} {text:?} {outline}");
            let content = content_of(&trip.bytes());
            if text.contains("words") {
                let height: f64 = face_size(&content, "words").1.trim_end_matches("cm").parse().unwrap();
                assert!(height > 0.6, "{what}: room for the words: {height} cm");
            }
            let after = trip.after();
            for (cell, was) in [("Width", size.0), ("Height", size.1), ("BeginX", begin.0), ("BeginY", begin.1), ("EndX", end.0), ("EndY", end.1)] {
                assert_eq!(value(&after, 9, cell), was, "{what}: {cell}");
            }
            trip.same();
            if text.contains("words") {
                edited(&trip);
            }
        }
    }
}

/// Such a group in another one, which is turned.
#[test]
fn a_backward_group_in_a_turned_group_keeps_its_frame_and_its_words() {
    let inner = shape(
        9,
        r#"Type="Group" NameU="Nine" Name="Nine""#,
        &format!(
            "{}{}<Shapes>{}</Shapes><Text>words</Text>",
            frame((2.0, 1.0), (-2.0, 0.0), 0.0),
            ends((3.0, 1.0), (1.0, 1.0)),
            member(1, (-0.5, 0.0), (0.5, 0.25))
        ),
    );
    for angle in [0.0, 0.5] {
        let outer = shape(
            20,
            r#"Type="Group" NameU="Twenty" Name="Twenty""#,
            &format!("{}<Shapes>{inner}{}</Shapes>", frame((4.0, 6.0), (4.0, 3.0), angle), member(21, (3.0, 2.0), (1.0, 0.5))),
        );
        let trip = Trip::of(&drawing(&outer));
        let after = trip.after();
        assert_eq!((value(&after, 9, "Width"), value(&after, 9, "Height"), value(&after, 9, "EndX")), (-2.0, 0.0, 1.0));
        trip.same();
        trip.holds_after("shape.rotate", json!({ "ids": [20], "angle": 30 }));
        trip.holds_after("shape.move", json!({ "ids": [9], "dx": 0.125, "dy": 0.125 }));
    }
}

/// A group with a frame cell that is no number is drawn by the 0 the cell counts for, and so are its words in the file; the cell itself is DiaCraft's data and is read back.
#[test]
fn a_group_with_words_and_a_frame_cell_of_no_number_keeps_both() {
    let own = frame((3.0, 7.0), (3.0, 2.0), 0.0);
    for (name, number) in [("Width", "3"), ("PinY", "7"), ("Angle", "0")] {
        let held = own.replace(&format!(r#"<Cell N="{name}" V="{number}""#), &format!(r#"<Cell N="{name}" V="wide""#));
        assert_ne!(held, own, "{name}");
        let trip = Trip::of(&group(&held, "", "<Text>words</Text>", (3.0, 2.0)));
        trip.same();
        assert!(content_of(&trip.bytes()).contains(">words</text:"), "{name}");
        trip.holds_after("shape.move", json!({ "ids": [1], "dx": 0.125, "dy": 0.125 }));
    }
}

/// A drawing may hold the number the pin's place had before the group was last made wider: the group is drawn by the number.
#[test]
fn a_group_whose_pin_is_not_the_middle_its_formula_says_keeps_both() {
    let own = frame((3.0, 7.0), (3.0, 2.0), 0.0);
    let held = own.replace(r#"<Cell N="LocPinX" V="1.5""#, r#"<Cell N="LocPinX" V="1.25""#);
    assert_ne!(held, own);
    let trip = Trip::of(&group(&held, "", "<Text>words</Text>", (3.0, 2.0)));
    trip.same();
    trip.holds_after("shape.move", json!({ "ids": [1], "dx": 0.125, "dy": 0.125 }));
}
