use super::{Outline, bracketed, named};
use crate::cursor::Cursor;
use crate::notes::Notes;

const TABLE: &str = include_str!("tests.tsv");

fn read(text: &str) -> (Outline, Option<&'static str>, String) {
    let mut cursor = Cursor::new(text, 0);
    let (asked, label) = bracketed(&mut cursor).unwrap().unwrap();
    assert_eq!(cursor.rest(), "", "{text}");
    (asked.outline, asked.stands_for, label.shown("A", &mut Notes::default()))
}

fn outline(name: &str) -> Outline {
    match name {
        "Process" => Outline::Process,
        "Rounded" => Outline::Rounded,
        "Terminator" => Outline::Terminator,
        "Subroutine" => Outline::Subroutine,
        "Cylinder" => Outline::Cylinder,
        "Circle" => Outline::Circle,
        "Asymmetric" => Outline::Asymmetric,
        "Decision" => Outline::Decision,
        "Hexagon" => Outline::Hexagon,
        "LeanRight" => Outline::LeanRight,
        "LeanLeft" => Outline::LeanLeft,
        "Trapezoid" => Outline::Trapezoid,
        "ManualOperation" => Outline::ManualOperation,
        "DoubleCircle" => Outline::DoubleCircle,
        "Documents" => Outline::Documents,
        "FilledCircle" => Outline::FilledCircle,
        "FlippedTriangle" => Outline::FlippedTriangle,
        "Text" => Outline::Text,
        other => panic!("unknown outline {other:?}"),
    }
}

fn stand_in(name: &str) -> Option<&'static str> {
    match name {
        "" => None,
        "round" => Some("round"),
        "odd" => Some("odd"),
        "double circle" => Some("double circle"),
        other => panic!("unknown stand-in {other:?}"),
    }
}

#[test]
fn each_pair_of_brackets_asks_for_its_outline() {
    for row in diacraft_testkit_base::tsv::rows(TABLE).iter().filter(|row| row.get("case") == "pair") {
        let (open, close) = (row.get("open"), row.get("close"));
        let outline = outline(row.get("outline"));
        let stands_for = stand_in(row.get("stands_for"));
        for text in ["a/b \\ c", "\"a/b \\ c\"", " \"a/b \\ c\" ", "\n a/b \\ c\n"] {
            assert_eq!(read(&format!("{open}{text}{close}")), (outline, stands_for, "a/b \\ c".to_owned()), "{open}{text}{close}");
        }
    }
    assert_eq!(read("[]").2, "");
    assert_eq!(read("[\"a [b] (c)\"]").2, "a [b] (c)");
}

#[test]
fn brackets_that_do_not_close_or_hold_others_are_refused() {
    for text in ["[a", "[\"a]", "[\"a\" b]", "[a (b)]", "[a|b]", "[say \"hi\"]", "[/a]", "((a)", "{{a}", "[|f:v|a]", "[a [b]]", "[/api/users]"] {
        assert!(bracketed(&mut Cursor::new(text, 0)).is_err(), "{text}");
    }
    assert_eq!(bracketed(&mut Cursor::new("--> B", 0)).unwrap(), None);
}

#[test]
fn a_name_asks_for_its_outline_and_an_unknown_one_for_a_box() {
    for row in diacraft_testkit_base::tsv::rows(TABLE).iter().filter(|row| row.get("case") == "name") {
        let name = row.get("name");
        let outline = outline(row.get("outline"));
        let is_exact = row.bool("is_exact");
        let asked = named(name);
        assert_eq!((asked.outline, asked.stands_for.map(str::to_owned)), (outline, (!is_exact).then(|| name.to_owned())), "{name}");
    }
}
