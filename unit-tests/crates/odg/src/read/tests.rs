use super::Reader;
use super::styling::styles::Tab;
use super::values::units::{LenUnit, Length};
use crate::limits::Limits;
use std::rc::Rc;

/// **The records of glue DiaCraft's formulas make are not all built before the items are charged** (CodeRabbit s3-05 #2): past the items left the read is refused, with no more records
/// made than the items pay for and one.
#[test]
fn glue_records_past_the_items_left_are_not_all_made_before_the_read_refuses() {
    use std::sync::Arc;

    use diacraft_doc::{Cell as Held, CellName, Document, Page, Row, Section, Shape, SharedVec, Value};

    use crate::{LimitKind, Limits};

    let pin = "LOCTOPAR(PNT(Sheet.1!Connections.X1,Sheet.1!Connections.Y1),Sheet.1!EventXFMod,EventXFMod)";
    let mut target = Shape::new(1);
    let mut section = Section::new("Connection", None);
    section.rows.push(Arc::new(Row { ix: Some(0), ..Row::default() }));
    Arc::make_mut(&mut target.sheet).sections.push(Arc::new(section));
    let mut pages = Vec::new();
    for at in 0..3u32 {
        let mut page = Page::new(at, "Page");
        page.shapes.push(Arc::new(target.clone()));
        for id in 2..102 {
            let mut shape = Shape::new(id);
            for name in ["PinX", "PinY"] {
                Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), Held::with_formula(pin, Some(Value::from_text("1"))));
            }
            page.shapes.push(Arc::new(shape));
        }
        pages.push(Arc::new(page));
    }
    let mut doc = Document::new_blank();
    doc.pages = SharedVec::from_vec(pages);
    // Enough records for a page and a half: the second page's are the last made, and no more than the items left pay for and one.
    let limits = Limits { max_items: 150 * super::cost::CONNECT, ..Limits::default() };
    let mut r = Reader::new(&limits);
    let refused = r.derive_glue(&mut doc).unwrap_err().to_string();
    assert!(refused.contains(LimitKind::Items.what()), "{refused}");
    assert!(r.report.work.glue_records <= 151, "{} records made", r.report.work.glue_records);
    // With the items to pay for them all, all are made and kept.
    let roomy = Limits::default();
    let mut r = Reader::new(&roomy);
    r.derive_glue(&mut doc).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(r.report.work.glue_records, 300);
    assert_eq!(doc.pages.iter().map(|p| p.connects.len()).sum::<usize>(), 300);
}

/// A tab stop at `position` in `unit`, in inches as the reader reads one.
fn tab(position: f64, unit: LenUnit, alignment: u8) -> Tab {
    Tab { position: Length { inches: position, unit }, alignment }
}

/// `warn_counted` counts every warning it is given, names a class once whatever the count, and names no class once the report holds its most entries.
/// A drawing of 100,000 stale items has one line of words.
#[test]
fn warnings_counted_at_once_are_all_counted_and_named_once_within_the_report_cap() {
    let limits = Limits { max_report_entries: 2, ..Limits::default() };
    let mut r = Reader::new(&limits);
    r.warn_counted("first", 100_000, || "one".to_owned());
    r.warn_counted("first", 5, || "again".to_owned());
    assert_eq!(r.report.warning_counts.get("first"), Some(&100_005));
    assert_eq!(r.report.warnings, ["one"], "named once");
    r.warn_counted("second", 1, || "two".to_owned());
    assert_eq!(r.report.warnings, ["one", "two"], "the report has room for two");
    r.warn_counted("third", 7, || "three".to_owned());
    assert_eq!(r.report.warnings.len(), 2, "and no more");
    assert_eq!(r.report.warning_counts.get("third"), Some(&7), "but a class past the cap is counted");
    r.warn_counted("max", u64::MAX, || "x".to_owned());
    r.warn_counted("max", 1, || "y".to_owned());
    assert_eq!(r.report.warning_counts.get("max"), Some(&u64::MAX), "saturating");
}

#[test]
fn equal_tab_lists_are_one_list_and_lists_that_differ_are_not() {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    let list = || vec![tab(1.0, LenUnit::Cm, 0), tab(2.0, LenUnit::Cm, 2)];
    let first = r.shared_tabs(list());
    assert_eq!(r.report.work.tab_stops_walked, 2, "the hash of two stops");
    let again = r.shared_tabs(list());
    assert!(Rc::ptr_eq(&first, &again));
    assert_eq!(r.report.work.tab_stops_walked, 2 + 2 + 2, "the hash, and the walk that found the first list equal");
    // A stop more, a stop fewer, another place, unit, alignment or order: another list each.
    let others = [
        vec![tab(1.0, LenUnit::Cm, 0)],
        vec![tab(1.0, LenUnit::Cm, 0), tab(2.0, LenUnit::Cm, 2), tab(3.0, LenUnit::Cm, 2)],
        vec![tab(1.0, LenUnit::Cm, 0), tab(2.5, LenUnit::Cm, 2)],
        vec![tab(1.0, LenUnit::Mm, 0), tab(2.0, LenUnit::Cm, 2)],
        vec![tab(1.0, LenUnit::Cm, 0), tab(2.0, LenUnit::Cm, 1)],
        vec![tab(2.0, LenUnit::Cm, 2), tab(1.0, LenUnit::Cm, 0)],
        Vec::new(),
    ];
    let mut seen = vec![first];
    for other in others {
        let made = r.shared_tabs(other.clone());
        assert!(seen.iter().all(|s| !Rc::ptr_eq(s, &made)), "{other:?}");
        assert_eq!(*made, *other);
        // Asked again, it is the same list it was.
        assert!(Rc::ptr_eq(&made, &r.shared_tabs(other)));
        seen.push(made);
    }
}

#[test]
fn minus_zero_and_zero_are_one_position() {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    let (zero, minus) = (r.shared_tabs(vec![tab(0.0, LenUnit::Cm, 0)]), r.shared_tabs(vec![tab(-0.0, LenUnit::Cm, 0)]));
    assert!(Rc::ptr_eq(&zero, &minus));
}

#[test]
fn a_list_is_hashed_once_and_walked_again_only_against_a_list_of_its_own_hash() {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    let of = |n: usize, last: f64| -> Vec<Tab> { (0..n).map(|k| tab(if k + 1 == n { last } else { k as f64 }, LenUnit::In, 0)).collect() };
    r.shared_tabs(of(100, 1.0));
    assert_eq!(r.report.work.tab_stops_walked, 100);
    // Lists of another length, and a list of the same length that differs in its last stop, are each hashed and found by no one: no
    // list has their hash, so none is walked to compare.
    r.shared_tabs(of(101, 1.0));
    r.shared_tabs(of(100, 2.0));
    assert_eq!(r.report.work.tab_stops_walked, 100 + 101 + 100);
    // Asked again, the first is hashed and walked once against its own copy.
    r.shared_tabs(of(100, 1.0));
    assert_eq!(r.report.work.tab_stops_walked, 100 + 101 + 100 + 100 + 100);
}

/// Each field of a stop takes part in the hash: lists that differ in one, and only in it, hash apart.
#[test]
fn every_field_of_a_tab_stop_and_the_length_of_the_list_is_hashed() {
    use super::tab_hash;
    let base = vec![tab(1.0, LenUnit::Cm, 0), tab(2.0, LenUnit::Cm, 2)];
    let h = tab_hash(&base);
    assert_eq!(h, tab_hash(&base.clone()), "the hash is a function of the list");
    let others = [
        ("position", vec![tab(1.5, LenUnit::Cm, 0), tab(2.0, LenUnit::Cm, 2)]),
        ("unit", vec![tab(1.0, LenUnit::Mm, 0), tab(2.0, LenUnit::Cm, 2)]),
        ("alignment", vec![tab(1.0, LenUnit::Cm, 1), tab(2.0, LenUnit::Cm, 2)]),
        ("alignment of the last", vec![tab(1.0, LenUnit::Cm, 0), tab(2.0, LenUnit::Cm, 3)]),
        ("length", vec![tab(1.0, LenUnit::Cm, 0)]),
        ("order", vec![tab(2.0, LenUnit::Cm, 2), tab(1.0, LenUnit::Cm, 0)]),
    ];
    for (field, list) in others {
        assert_ne!(h, tab_hash(&list), "{field}");
    }
    // `-0` and `0` are one position.
    assert_eq!(tab_hash(&[tab(0.0, LenUnit::Cm, 0)]), tab_hash(&[tab(-0.0, LenUnit::Cm, 0)]));
}

/// With every list hashing to one value, lists are found apart by the comparison that follows a hash hit, and the lists of another length
/// are not walked.
#[test]
fn lists_that_collide_are_told_apart_by_comparing_them() {
    crate::fault::arm_collide(true);
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    let a = r.shared_tabs(vec![tab(1.0, LenUnit::Cm, 0), tab(2.0, LenUnit::Cm, 2)]);
    assert_eq!(r.report.work.tab_stops_walked, 2, "the hash of two stops");
    // One alignment apart: the same hash, not the same list.
    let b = r.shared_tabs(vec![tab(1.0, LenUnit::Cm, 0), tab(2.0, LenUnit::Cm, 1)]);
    assert!(!Rc::ptr_eq(&a, &b));
    assert_eq!(b[1].alignment, 1);
    assert_eq!(r.report.work.tab_stops_walked, 2 + 2 + 2, "hashed, and walked against the one list of its length");
    // A list of another length shares the hash and is passed over without a walk.
    let c = r.shared_tabs(vec![tab(1.0, LenUnit::Cm, 0)]);
    assert!(!Rc::ptr_eq(&a, &c) && !Rc::ptr_eq(&b, &c));
    assert_eq!(c.len(), 1);
    assert_eq!(r.report.work.tab_stops_walked, 6 + 1, "hashed only: the two lists of two stops are not walked");
    // Each is found again as itself, whichever the order it is asked in.
    assert!(Rc::ptr_eq(&b, &r.shared_tabs(vec![tab(1.0, LenUnit::Cm, 0), tab(2.0, LenUnit::Cm, 1)])));
    assert!(Rc::ptr_eq(&a, &r.shared_tabs(vec![tab(1.0, LenUnit::Cm, 0), tab(2.0, LenUnit::Cm, 2)])));
    assert!(Rc::ptr_eq(&c, &r.shared_tabs(vec![tab(1.0, LenUnit::Cm, 0)])));
    // The position and the unit are told apart by the comparison too.
    let d = r.shared_tabs(vec![tab(1.0, LenUnit::Cm, 0), tab(2.5, LenUnit::Cm, 2)]);
    let e = r.shared_tabs(vec![tab(1.0, LenUnit::Cm, 0), tab(2.0, LenUnit::In, 2)]);
    assert!(!Rc::ptr_eq(&a, &d) && !Rc::ptr_eq(&a, &e) && !Rc::ptr_eq(&d, &e));
    crate::fault::arm_collide(false);
}

/// The formulas parsed since the last charge are paid for, exactly, with the next items taken: each node at 128 bytes and the text twice
/// (it is kept for sharing), in whole items, once.
#[test]
fn the_formulas_parsed_are_charged_by_their_nodes_with_the_next_items_taken() {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    r.forms.cell("Width*0.5", 1.0, None);
    let nodes = diacraft_formula::parse("Width*0.5").node_count();
    assert!(r.take_items(3).is_ok());
    assert_eq!(r.report.work.items, 3 + ((2 * 9 + nodes * 128) as u64).div_ceil(64));
    assert_eq!(r.report.work.formula_nodes, nodes as u64);
    // Paid once, and a text already parsed costs nothing more.
    r.forms.cell("Width*0.5", 1.0, None);
    assert!(r.take_items(1).is_ok());
    assert_eq!(r.report.work.items, 3 + ((2 * 9 + nodes * 128) as u64).div_ceil(64) + 1);
    assert_eq!(r.report.work.formula_nodes, nodes as u64);
    // Text of whole items: nodes alone are 2 items each, and a byte more is one more item.
    let mut r = Reader::new(&limits);
    r.forms.cell("1+1", 1.0, None);
    assert!(r.take_items(0).is_ok());
    assert_eq!(r.report.work.items, (2 * 3 + 3 * 128_u64).div_ceil(64));
    assert_eq!(r.report.work.items, 7);
}

/// A document's budget of nodes is its items at 64 bytes over 128 bytes a node: a tree that fits is built, one past it is not, and the
/// next charge refuses the document, and every one after.
#[test]
fn a_tree_past_the_budget_of_nodes_refuses_the_next_charge() {
    let limits = Limits { max_items: 2_000, ..Limits::default() };
    // A chain of `n` ones is 2n - 1 nodes.
    let chain = |n: usize| "1+".repeat(n - 1) + "1";
    let mut r = Reader::new(&limits);
    r.forms.cell(&chain(500), 1.0, None);
    assert!(!r.forms.over_budget(), "999 of 1,000 nodes are built");
    assert_eq!(r.forms.settle().1, 999);
    let mut r = Reader::new(&limits);
    r.forms.cell(&chain(501), 1.0, None);
    assert!(r.forms.over_budget(), "1,001 nodes are not");
    assert!(matches!(r.take_items(0), Err(crate::error::OdgError::Limit { kind: crate::error::LimitKind::Items, .. })));
    assert!(r.take_items(0).is_err(), "and the document stays refused");
}
