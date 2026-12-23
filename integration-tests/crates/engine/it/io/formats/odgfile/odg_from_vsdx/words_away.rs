//! **Words of its master that a shape took away** (item 5): the shape has a text of its own that is empty, and shows none. The file read again shows none either.

use diacraft_doc::Document;
use diacraft_testkit::package::{MasterSpec, VsdxBuilder};
use serde_json::json;

use super::{Trip, lines, page, root_style, shape, text};
use crate::support::odg_build::part_of;

/// The outline of a square of 2 inches.
const SQUARE: [(f64, f64); 5] = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0), (0.0, 0.0)];

/// The cells of a frame of `side` inches with its middle at (`at`, `at`).
fn frame(at: f64, side: f64) -> String {
    let half = side / 2.0;
    super::cells(&[
        ("PinX", at, ""),
        ("PinY", at, ""),
        ("Width", side, ""),
        ("Height", side, ""),
        ("LocPinX", half, "Width*0.5"),
        ("LocPinY", half, "Height*0.5"),
    ])
}

/// A drawing of two instances of a master that is a group with words, whose member has words too: `outline` is the group's own, `of_the_group` and `of_the_member` are what the first instance says of the
/// text of each, and the second instance says nothing of either.
fn drawn(outline: &str, of_the_group: &str, of_the_member: &str) -> Vec<u8> {
    let small: Vec<(f64, f64)> = SQUARE.iter().map(|(x, y)| (x / 2.0, y / 2.0)).collect();
    let member = shape(6, r#"Type="Shape""#, &format!("{}{}<Text>member words</Text>", frame(1.0, 1.0), lines(&small)));
    let master = shape(5, r#"Type="Group""#, &format!("{}{outline}<Text>made words</Text><Shapes>{member}</Shapes>", frame(1.0, 2.0)));
    let instance = |id: u32, y: f64, group: &str, member: &str| {
        format!(
            concat!(
                r#"<Shape ID="{id}" Type="Group" Master="1"><Cell N="PinX" V="4"/><Cell N="PinY" V="{y}"/>{group}<Shapes>"#,
                r#"<Shape ID="{inner}" Type="Shape" MasterShape="6">{member}</Shape></Shapes></Shape>"#
            ),
            id = id,
            y = y,
            group = group,
            inner = id + 1,
            member = member
        )
    };
    let shapes = instance(1, 8.0, of_the_group, of_the_member) + &instance(3, 4.0, "", "");
    VsdxBuilder::new().styles(&root_style("")).master(MasterSpec::new(1, "With words").shapes(&master)).page(page("", &shapes)).build()
}

/// Whether the shape `id` of the first page has a text of its own, the shape at any depth.
fn has_a_text(doc: &Document, id: u32) -> bool {
    let mut stack: Vec<_> = doc.pages.get(0).unwrap().shapes.iter().collect();
    while let Some(shape) = stack.pop() {
        if shape.id == id {
            return shape.text.is_some();
        }
        stack.extend(shape.children.iter());
    }
    panic!("shape {id} is on the page");
}

/// The group took the words away, its member did, and both did: each with a frame of the group's own and with none, and with an empty text that still names a row.
#[test]
fn words_a_shape_took_away_from_its_master_do_not_come_back() {
    let framed = lines(&SQUARE);
    for outline in ["", framed.as_str()] {
        for empty in ["<Text/>", r#"<Text><cp IX="0"/></Text>"#] {
            for (group, member) in [(empty, ""), ("", empty), (empty, empty)] {
                let trip = Trip::of(&drawn(outline, group, member));
                assert_eq!(trip.classes(), Vec::<String>::new(), "{}", trip.said["checked"]);
                let moved = trip.holds_after("shape.move", json!({ "page": 1, "ids": [1], "dx": 0.5, "dy": 0.25 }));
                for doc in [&trip.after(), &moved] {
                    for (id, away, words) in [
                        (1, !group.is_empty(), "made words"),
                        (2, !member.is_empty(), "member words"),
                        (3, false, "made words"),
                        (4, false, "member words"),
                    ] {
                        assert_eq!(text(doc, id), if away { "" } else { words }, "shape {id}");
                        assert!(has_a_text(doc, id), "shape {id} says itself what it shows");
                    }
                }
                trip.saves_again();
            }
        }
    }
}

/// Only the group that shows none says so in the file, and only the word the format knows says it: with the mark gone, or with another word in it, the group has no text of its own, and the check of a
/// save counts the words of its master that came back.
#[test]
fn a_group_that_shows_no_words_says_so_in_the_file() {
    let trip = Trip::of(&drawn(&lines(&SQUARE), "<Text/>", ""));
    let entries = part_of(&trip.bytes(), "DiaCraft/document.xml");
    let mark = r#" words="none""#;
    assert_eq!(entries.matches(mark).count(), 1, "the group of the first instance: {entries}");
    for other in ["", r#" words="some""#] {
        let read = trip.with_part("DiaCraft/document.xml", entries.replacen(mark, other, 1));
        assert!(!has_a_text(&read, 1), "{other:?}");
        assert_eq!(text(&read, 3), "made words");
        let found = diacraft_engine::check::explain(&trip.before, &read);
        assert!(found.iter().any(|line| line.contains("shows none of its master's words")), "the check counts it: {found:?}");
    }
    assert!(!diacraft_engine::check::explain(&trip.before, &trip.after()).iter().any(|line| line.contains("its master's words")));
}

/// Words taken away in the file: the save into it says that the group shows none.
#[test]
fn words_taken_away_after_the_save_stay_away() {
    let trip = Trip::of(&drawn(&lines(&SQUARE), "", ""));
    let after = trip.holds_after("shape.set_text", json!({ "page": 1, "id": 1, "text": "" }));
    assert_eq!(text(&after, 1), "");
    assert_eq!(text(&after, 3), "made words");
}
