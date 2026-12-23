//! And the menu tree held against hostile rows, and the order of any sort keys, which is total.

use diacraft_doc::{Cell, CellAddr, RowKey};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::{Effect, MAX_ACTIONS, Reason, item, menu, order, sort_key};

const IN: (&str, &str) = ("FlyoutChild", "1");
const HIDDEN: (&str, &str) = ("Invisible", "1");

/// A shape of `n` rows, each with a long label, an action formula far longer than a call needs and cells with no saved value that name one another, as a file written to hang a reader would.
fn hostile_rows(n: usize) -> diacraft_doc::Document {
    let mut shape = ShapeBuilder::new(1).cell("Width", "1").cell("Height", "1");
    let long = "x".repeat(20_000);
    let call = format!("DOCMD({}1)", "1+".repeat(8_000));
    for i in 0..n {
        let name = format!("R{i}");
        let at = |cell: &str| CellAddr::in_row("Actions", None, RowKey::name(&name), cell);
        let cycle = |cell: &str, formula: String| (at(cell), Cell::with_formula(&formula, None));
        shape = shape
            .set(at("Menu"), Cell::constant(diacraft_doc::Value::from_text(&long)).with_unit("STR"))
            .set(at("Action"), Cell::with_formula(&call, None));
        for (addr, cell) in [
            cycle("SortKey", format!("Actions.{name}.SortKey&Actions.R{}.SortKey", (i + 1) % n.max(1))),
            cycle("Disabled", format!("Actions.{name}.Checked")),
            cycle("Checked", format!("Actions.{name}.Disabled")),
            cycle("Invisible", format!("Actions.R{}.Invisible", (i + 1) % n.max(1))),
        ] {
            shape = shape.set(addr, cell);
        }
    }
    DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build()
}

#[test]
fn a_hostile_menu_is_read_within_its_budget() {
    let doc = hostile_rows(MAX_ACTIONS);
    let items = menu(&doc, 1, 1).unwrap();
    assert!(items.len() <= MAX_ACTIONS);
    for item in &items {
        assert!(item.label.chars().count() <= 256, "the label is cut");
        assert_eq!(item.why, Some(Reason::NoEffect), "a command whose number is worked out runs nothing");
    }
    let past = hostile_rows(MAX_ACTIONS + 1);
    assert!(menu(&past, 1, 1).unwrap_err().message.contains("256"));
}

/// A shape whose `Actions` rows are `rows`: the name of each, which is its text too, and its other cells.
fn with_rows(rows: &[(&str, Vec<(&str, &str)>)]) -> diacraft_doc::Document {
    let mut shape = ShapeBuilder::new(1).cell("Width", "1").cell("Height", "1");
    for (name, cells) in rows {
        let at = |cell: &str| CellAddr::in_row("Actions", None, RowKey::name(name), cell);
        shape = shape
            .set(at("Menu"), Cell::constant(diacraft_doc::Value::from_text(name)).with_unit("STR"))
            .set(at("Action"), Cell::with_formula("DOCMD(1058)", None));
        for (cell, value) in cells {
            shape = shape.set(at(cell), Cell::constant(diacraft_doc::Value::from_text(value)));
        }
    }
    DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build()
}

/// The menu as text: each item with those of its submenu in brackets.
fn shown(doc: &diacraft_doc::Document) -> String {
    let text = |item: &super::Item| {
        let inside: Vec<&str> = item.submenu.iter().map(|child| child.label.as_str()).collect();
        if inside.is_empty() { item.label.clone() } else { format!("{}({})", item.label, inside.join(" ")) }
    };
    menu(doc, 1, 1).unwrap().iter().map(text).collect::<Vec<_>>().join(" ")
}

/// And the same menu with one of its items hidden: the rows are sorted before they go into submenus, hidden ones too.
#[test]
fn the_rows_are_sorted_before_they_go_into_submenus() {
    let menu = |harl: &[(&'static str, &'static str)]| {
        let top = |key| vec![("SortKey", key)];
        let child = |key| vec![IN, ("SortKey", key)];
        let hidden = [&top("C30")[..], harl].concat();
        shown(&with_rows(&[
            ("Tavrin", top("A0")),
            ("One", child("A1")),
            ("Mossel", top("B0")),
            ("Two", child("B1")),
            ("Quor", top("C2")),
            ("Vell", child("C34")),
            ("Brack", top("D1")),
            ("Three", child("D2")),
            ("Four", child("A2")),
            ("Five", child("B2")),
            ("Harl", hidden),
            ("Six", child("C31")),
        ]))
    };
    assert_eq!(menu(&[]), "Tavrin(One Four) Mossel(Two Five) Quor Harl(Six Vell) Brack(Three)");
    assert_eq!(menu(&[HIDDEN]), "Tavrin(One Four) Mossel(Two Five) Quor Brack(Three)");
}

/// And what says of a hidden parent.
#[test]
fn the_rows_of_a_submenu_go_to_the_nearest_row_above_that_is_in_none() {
    let none = Vec::new;
    for (rows, want) in [
        (vec![("A", none()), ("B", vec![IN]), ("C", vec![IN]), ("D", none()), ("E", vec![IN])], "A(B C) D(E)"),
        (vec![("A", vec![IN]), ("B", vec![IN]), ("C", none()), ("D", vec![IN])], "A B C(D)"),
        // The menu and each submenu go by their sort keys.
        (
            vec![("A", vec![("SortKey", "2")]), ("B", vec![IN, ("SortKey", "4")]), ("C", vec![IN, ("SortKey", "3")]), ("D", vec![("SortKey", "1")])],
            "D A(C B)",
        ),
        // A hidden parent takes its submenu with it, and a hidden child leaves only itself out.
        (vec![("A", vec![HIDDEN]), ("B", vec![IN]), ("C", none()), ("D", vec![IN, HIDDEN]), ("E", vec![IN])], "C(E)"),
        (vec![("A", none()), ("B", vec![IN, HIDDEN])], "A"),
        (vec![("%A", none()), ("%B", vec![IN]), ("C", vec![IN]), ("D", none())], "D A(C B)"),
        // A child that sorts above every item stays on the menu.
        (vec![("A", vec![("SortKey", "K1")]), ("B", vec![IN])], "B A"),
        (Vec::new(), ""),
    ] {
        assert_eq!(shown(&with_rows(&rows)), want, "{rows:?}");
    }
}

/// An item with a submenu runs nothing itself, and nothing in a submenu that does not open can be chosen.
#[test]
fn an_item_with_a_submenu_opens_it_and_a_disabled_one_does_not() {
    let doc = with_rows(&[("A", Vec::new()), ("B", vec![IN]), ("C", vec![("Disabled", "1")]), ("D", vec![IN])]);
    let a = item(&doc, 1, 1, "a").unwrap();
    assert_eq!((a.effect, a.why, a.submenu.len()), (None, None, 1));
    assert_eq!(item(&doc, 1, 1, "B").unwrap().effect, Some(Effect::FlipHorizontal));
    for row in ["C", "D"] {
        assert_eq!(item(&doc, 1, 1, row).unwrap().why, Some(Reason::Disabled), "{row}");
    }
    let hidden = with_rows(&[("A", vec![HIDDEN]), ("B", vec![IN])]);
    for (row, words) in [("B", "not on the shape's menu"), ("Z", "has no menu row")] {
        let refused = item(&hidden, 1, 1, row).unwrap_err().message;
        assert!(refused.contains(words), "{row}: {refused}");
    }
}

/// The formulas of a menu are read to a limit in all: past it an item does not run, and the ones before it do.
#[test]
fn the_formulas_of_a_menu_are_read_to_a_limit_in_all() {
    let long = vec!["SETF(GETREF(Width),1)"; 400].join("+");
    let wide = format!("MAX({})", vec![long.as_str(); 38].join(","));
    let mut shape = ShapeBuilder::new(1).cell("Width", "1").cell("Height", "1");
    for i in 0..40 {
        let at = |cell: &str| CellAddr::in_row("Actions", None, RowKey::name(&format!("R{i}")), cell);
        shape = shape
            .set(at("Menu"), Cell::constant(diacraft_doc::Value::from_text("Row")).with_unit("STR"))
            .set(at("Action"), Cell::with_formula(&wide, None));
    }
    let items = menu(&DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build(), 1, 1).unwrap();
    assert_eq!(items.len(), 40);
    assert_eq!((items[0].effect, items[0].why), (Some(Effect::SetCells), None));
    assert_eq!(items[39].why, Some(Reason::TooLong));
}

#[test]
fn the_ids_have_commands_only_where_one_is_ours() {
    assert_eq!(Effect::of_command_id(1312), Some(Effect::ShapeData));
    assert_eq!(Effect::of_command_id(1057), Some(Effect::FlipVertical));
    assert_eq!(Effect::of_command_id(1058), Some(Effect::FlipHorizontal));
    for id in [0, 1, 1009, 1065, 2499, 64_999, u32::MAX] {
        assert_eq!(Effect::of_command_id(id), None, "{id}");
    }
}

#[test]
fn sort_keys_have_a_total_order() {
    let keys = ["", "0", "1", "10", "9", "2.5", "-1", "a", "B", "5x", " 7 ", "nan", "inf", "!", "~", "1e3", "Z"];
    let made: Vec<_> = keys.iter().map(|k| sort_key(k)).collect();
    for a in &made {
        for b in &made {
            assert_eq!(order(a, b), order(b, a).reverse(), "{a:?} {b:?}");
            for c in &made {
                if order(a, b).is_le() && order(b, c).is_le() {
                    assert!(order(a, c).is_le(), "{a:?} <= {b:?} <= {c:?}");
                }
            }
        }
    }
    // Numbers by value, an empty key as 0, then text in any letter case.
    let mut sorted = ["10", "b", "9", "", "A"].map(sort_key).to_vec();
    sorted.sort_by(order);
    assert_eq!(format!("{sorted:?}"), "[Number(0.0), Number(9.0), Number(10.0), Text(\"a\"), Text(\"b\")]");
}
