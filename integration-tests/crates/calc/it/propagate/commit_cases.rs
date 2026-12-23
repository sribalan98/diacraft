//! `commit`, case by case: what it writes, what it leaves, and that a second commit writes nothing.

use std::sync::Arc;

use diacraft_calc::{Budget, EvalOptions, OperandMode, commit, write_value};
use diacraft_doc::{Cell, CellAddr, Document, Lookup, Owner, RowKey, ShapeRef, SheetRef, Value as DocValue, WriteOrigin};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use diacraft_units::Quantity;
use diacraft_units::Unit::Inch;

fn user(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

fn cell(formula: &str, v: &str, u: Option<&str>, e: Option<&str>) -> Cell {
    let mut c = Cell::with_formula(formula, Some(DocValue::from_text(v)));
    if let Some(u) = u {
        c = c.with_unit(u);
    }
    c.error = e.map(Arc::from);
    c
}

fn doc_of(shape: ShapeBuilder) -> Document {
    DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build()
}

fn held(doc: &Document, addr: &CellAddr) -> Cell {
    let sheet = &doc.shape(&ShapeRef::top(Owner::Page(1), 0)).expect("shape").sheet;
    match sheet.lookup(addr) {
        Lookup::Found(c) => c.clone(),
        other => panic!("{other:?}"),
    }
}

fn text_of(c: &Cell) -> Option<String> {
    c.value.as_ref().map(|v| v.text().to_owned())
}

fn options() -> EvalOptions {
    EvalOptions::default()
}

#[test]
fn a_second_commit_writes_nothing_and_a_kind_keeps_its_unit() {
    // Unless `U` is written, a date, a currency, a point, a polyline, a multidimensional value and a text that spells a colour are
    // read back as numbers or text, and written again on each repeat.
    let kinds: &[(&str, &str, &str, &str)] = &[
        ("D", "DATE(2031,3,7)", "DATE", "2031-03-07T00:00:00"),
        ("Cy", r#"CY(12.5,"EUR")"#, "CY", "12.5000EUR"),
        ("P", "PNT(1,2)", "PNT", "PNT(1,2)"),
        ("L", "POLYLINE(1,1,2,2)", "POLYLINE", "POLYLINE(1, 1, 2, 2)"),
        ("M", "3 IN^2", "MULTIDIM", "3IN^2"),
        ("S", r##""#ff0000""##, "STR", "#ff0000"),
        ("B", "1=1", "BOOL", "1"),
    ];
    let mut shape = ShapeBuilder::new(1).set(user("N"), cell("1.5", "1.50", None, None));
    for (name, formula, _, _) in kinds {
        shape = shape.set(user(name), cell(formula, "0", None, None));
    }
    let mut doc = doc_of(shape);
    let first = commit(&mut doc, &Budget::default(), options());
    assert_eq!((first.written, first.unchanged, first.skipped), (7, 1, 0), "{first:?}");
    for (name, _, unit, v) in kinds {
        let c = held(&doc, &user(name));
        assert_eq!((c.unit.as_deref(), text_of(&c).as_deref()), (Some(*unit), Some(*v)), "{name}");
    }
    // The cell that agreed keeps its text: `1.50` is not `1.5`.
    assert_eq!(text_of(&held(&doc, &user("N"))).as_deref(), Some("1.50"));
    let second = commit(&mut doc, &Budget::default(), options());
    assert_eq!((second.written, second.unchanged), (0, 8), "{second:?}");
    let third = commit(&mut doc, &Budget::default(), options());
    assert_eq!(third.written, 0, "{third:?}");
}

#[test]
fn a_unit_that_only_says_how_a_number_is_shown_is_not_added() {
    // `U` is written for a kind (`DATE`, `CY`...) and not for a measure: a width with no `U` stays with none.
    let mut doc = doc_of(ShapeBuilder::new(1).cell("Height", "2").formula("Width", "Height*2", "9"));
    let r = commit(&mut doc, &Budget::default(), options());
    assert_eq!(r.written, 1, "{r:?}");
    let c = held(&doc, &CellAddr::direct("Width"));
    assert_eq!((text_of(&c).as_deref(), c.unit.as_deref()), (Some("4"), None));
}

fn healthy(n: u32) -> Document {
    let mut s = ShapeBuilder::new(1);
    for k in 0..n {
        s = s.row_formula("Scratch", None, RowKey::Ix(k), "A", &format!("{k}+{k}"), "0");
    }
    doc_of(s)
}

fn errors_in(doc: &Document, n: u32) -> Vec<u32> {
    (0..n).filter(|&k| held(doc, &CellAddr::in_row("Scratch", None, RowKey::Ix(k), "A")).error.is_some()).collect()
}

#[test]
fn a_spent_budget_writes_no_error_on_a_healthy_cell() {
    // A spent budget made `#VALUE!` the result of every cell after it, and the commit wrote it, at all 8 budgets tried.
    for steps in [1u64, 2, 3, 5, 8, 13, 21, 40, 80, 120] {
        let mut doc = healthy(40);
        let r = commit(&mut doc, &Budget::with_steps(steps), options());
        assert!(r.budget_exhausted, "{steps}: {r:?}");
        assert_eq!(errors_in(&doc, 40), Vec::<u32>::new(), "{steps} steps: {r:?}");
    }
    // The same for memory.
    for bytes in [0u64, 300, 2_000, 10_000] {
        let mut doc = healthy(40);
        let r = commit(&mut doc, &Budget { steps: Budget::DEFAULT_STEPS, bytes }, options());
        assert_eq!(errors_in(&doc, 40), Vec::<u32>::new(), "{bytes} bytes: {r:?}");
    }
    // With room, every cell is written as what it is.
    let mut doc = healthy(40);
    let r = commit(&mut doc, &Budget::default(), options());
    assert_eq!((r.written, r.budget_exhausted), (39, false), "{r:?}");
}

#[test]
fn a_spent_budget_counts_no_cell_it_did_not_finish() {
    // The cell the budget ran out in has no result. It is not written, and it is not counted as left alone either: every cell that did
    // finish here has a result and nothing saved, so each is a write, and `skipped` and `unchanged` stay 0 at every budget.
    let shape = || {
        let mut s = ShapeBuilder::new(1);
        for k in 0..40u32 {
            s = s.set(CellAddr::in_row("Scratch", None, RowKey::Ix(k), "A"), Cell::with_formula(&format!("{k}+{k}"), None));
        }
        s
    };
    for steps in [1u64, 2, 3, 5, 8, 13, 21, 40, 80, 120] {
        let mut doc = doc_of(shape());
        let r = commit(&mut doc, &Budget::with_steps(steps), options());
        assert!(r.budget_exhausted, "{steps}: {r:?}");
        assert_eq!((r.skipped, r.unchanged), (0, 0), "{steps} steps: {r:?}");
    }
}

#[test]
fn the_depth_limit_writes_no_error_and_a_real_cycle_writes_the_one_the_rule_gives() {
    // A cell that met the native depth limit has the limit's result and not its own; a cell in a cycle has the rule's.
    let mut shape = ShapeBuilder::new(1).set(user("A"), cell("User.B+1", "5", None, None)).set(user("B"), cell("User.A+1", "5", None, None));
    for k in 0..60u32 {
        shape = shape.set(user(&format!("C{k}")), cell(&format!("SHEETREF()!User.C{}+1", k + 1), "7", None, None));
    }
    shape = shape.set(user("C60"), cell("0", "0", None, None));
    let mut doc = doc_of(shape);
    let r = commit(&mut doc, &Budget::default(), options());
    assert!(r.stats.depth_limit_hits > 0, "{r:?}");
    assert_eq!(held(&doc, &user("C0")).error, None, "the limit is not a result");
    assert_eq!(text_of(&held(&doc, &user("C0"))).as_deref(), Some("7"));
    // The cycle is a result of the cell that met itself (here `A`, the first worked out): `#VALUE!` by the rule, its value kept. The other
    // reads that cell at its last good value, and is a number.
    let a = held(&doc, &user("A"));
    assert_eq!((a.error.as_deref(), text_of(&a).as_deref()), (Some("#VALUE!"), Some("5")));
}

/// A hidden chain of 100 cells (each reads the next through `SHEETREF()!`, which the walk of names cannot see, and the last is 1) and, in
/// a section of their own, cells that read a cell of the chain. Every saved value is what the formula gives where the chain is not cut short,
/// so a commit has nothing to write.
fn chain_with_readers(readers_first: bool) -> Document {
    let mut shape = ShapeBuilder::new(1);
    let readers = |mut s: ShapeBuilder| {
        for k in 0..20u32 {
            s = s.set(user(&format!("R{k}")), cell("ISERROR(SHEETREF()!Scratch.A18)", "0", None, None));
            s = s.set(user(&format!("Q{k}")), cell("IFERROR(SHEETREF()!Scratch.A18,7)", "1", None, None));
        }
        s
    };
    if readers_first {
        shape = readers(shape);
    }
    for k in 0..100u32 {
        let formula = if k == 99 { "1".to_owned() } else { format!("SHEETREF()!Scratch.A{}", k + 2) };
        shape = shape.set(CellAddr::in_row("Scratch", None, RowKey::Ix(k), "A"), cell(&formula, "1", None, None));
    }
    if !readers_first {
        shape = readers(shape);
    }
    doc_of(shape)
}

#[test]
fn a_cell_that_reads_one_the_depth_limit_cut_short_is_not_written_either() {
    // A reader that finds the cut-short cell already worked out (a memo hit) is cut short too: without that, `ISERROR` of it would be written
    // as 1 over a saved 0 and `IFERROR` of it as 7 over a saved 1, over healthy cells. Here every saved value is right.
    for readers_first in [false, true] {
        let mut doc = chain_with_readers(readers_first);
        let r = commit(&mut doc, &Budget::default(), options());
        assert!(r.stats.depth_limit_hits > 0, "{r:?}");
        let mut wrong = Vec::new();
        for k in 0..20u32 {
            for (name, want) in [(format!("R{k}"), "0"), (format!("Q{k}"), "1")] {
                let c = held(&doc, &user(&name));
                if (text_of(&c).as_deref(), c.error.as_deref()) != (Some(want), None) {
                    wrong.push(format!("{name}: {:?} {:?}", text_of(&c), c.error));
                }
            }
        }
        for k in 0..100u32 {
            let c = held(&doc, &CellAddr::in_row("Scratch", None, RowKey::Ix(k), "A"));
            if (text_of(&c).as_deref(), c.error.as_deref()) != (Some("1"), None) {
                wrong.push(format!("chain {k}: {:?} {:?}", text_of(&c), c.error));
            }
        }
        assert!(wrong.is_empty(), "readers first {readers_first}: {} cells damaged: {wrong:?} {r:?}", wrong.len());
        assert_eq!(r.written, 0, "readers first {readers_first}: {r:?}");
    }
}

#[test]
fn a_themed_value_a_far_date_and_a_colour_index_are_left_as_they_are() {
    // A write over `Themed` or over a saved colour index 2 would put a hexadecimal colour (`#96afcf`, `#ff0000`) in its place.
    let shape = ShapeBuilder::new(1)
        .set(user("T"), cell("RGB(1,2,3)", "Themed", None, None))
        .set(user("F"), cell("DATE(2031,3,7)", "30177-04-13T00:00:00", Some("DATE"), None))
        .set(user("I"), cell("RGB(255,0,0)", "2", None, None));
    let mut doc = doc_of(shape);
    let r = commit(&mut doc, &Budget::default(), options());
    assert_eq!((r.written, r.unchanged, r.skipped), (0, 1, 2), "{r:?}");
    assert_eq!(text_of(&held(&doc, &user("T"))).as_deref(), Some("Themed"));
    assert_eq!(text_of(&held(&doc, &user("F"))).as_deref(), Some("30177-04-13T00:00:00"));
    assert_eq!(text_of(&held(&doc, &user("I"))).as_deref(), Some("2"));
}

#[test]
fn a_stale_error_goes_and_the_text_of_the_value_stays() {
    // `1.50` with a stale `E` became `1.5`: the value agrees, so only the `E` is cleared.
    let shape = ShapeBuilder::new(1)
        .set(user("S"), cell("1.5", "1.50", None, Some("#VALUE!")))
        // An error the formula does give: the value stays as the file had it, byte for byte, and the error is recorded.
        .set(user("E"), cell("1/0", "1.50", None, Some("#N/A")));
    let mut doc = doc_of(shape);
    let r = commit(&mut doc, &Budget::default(), options());
    assert_eq!(r.written, 2, "{r:?}");
    let s = held(&doc, &user("S"));
    assert_eq!((text_of(&s).as_deref(), s.error.as_deref()), (Some("1.50"), None));
    let e = held(&doc, &user("E"));
    assert_eq!((text_of(&e).as_deref(), e.error.as_deref()), (Some("1.50"), Some("#DIV/0!")));
    assert_eq!(commit(&mut doc, &Budget::default(), options()).written, 0);
}

#[test]
fn a_commit_works_each_cell_out_from_the_ones_it_reads_whatever_the_options_say() {
    // `commit` is `Live`: `B` reads `A` as worked out (4), and not as saved (0).
    let shape = ShapeBuilder::new(1).set(user("A"), cell("2+2", "0", None, None)).set(user("B"), cell("User.A*2", "0", None, None));
    let mut doc = doc_of(shape);
    let cached = EvalOptions { operands: OperandMode::Cached, ..EvalOptions::default() };
    commit(&mut doc, &Budget::default(), cached);
    assert_eq!(text_of(&held(&doc, &user("B"))).as_deref(), Some("8"));
}

#[test]
fn a_write_through_bound_keeps_the_unit_the_cell_shows() {
    // 1 inch written to a cell in millimetres is 25.4 mm in the first argument, not 1 `DL` or 25.4 inches.
    let shape = ShapeBuilder::new(1).set(CellAddr::direct("Width"), cell("BOUND(5 mm,0,FALSE,0 mm,100 mm)", "5", Some("MM"), None));
    let mut doc = doc_of(shape);
    let at = SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0));
    write_value(&mut doc, &at, &CellAddr::direct("Width"), &Quantity::from_value(1.0, Inch), WriteOrigin::Drawing).expect("written");
    let c = held(&doc, &CellAddr::direct("Width"));
    let f = c.formula.text().expect("a formula").to_ascii_lowercase();
    assert!(f.starts_with("bound(25.4") && f.contains("mm") && !f.contains("dl"), "{f}");
}

#[test]
fn a_write_through_bound_keeps_every_byte_outside_the_first_argument() {
    let prefix = "BOUND( 2 IN ,0,FALSE,UPPER( \"a\"  &  \"b\" )&0+0+0+0+0+0+0+0+0+0,\"";
    let suffix = "\")";
    let fill = diacraft_formula::MAX_SOURCE_BYTES - prefix.len() - suffix.len();
    let formula = format!("{prefix}{}{suffix}", "x".repeat(fill));
    let kept = &formula[formula.find(" ,0,FALSE").expect("the first argument's end")..];
    let shape = ShapeBuilder::new(1).set(CellAddr::direct("Width"), cell(&formula, "2", Some("IN"), None));
    let mut doc = doc_of(shape);
    let at = SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0));
    write_value(&mut doc, &at, &CellAddr::direct("Width"), &Quantity::from_value(5.0, Inch), WriteOrigin::Drawing).expect("written");
    let c = held(&doc, &CellAddr::direct("Width"));
    let after = c.formula.text().expect("a formula");
    assert!(after.ends_with(kept), "the bytes after the first argument changed");
    let parsed = diacraft_formula::parse(after);
    assert!(parsed.is_parsed(), "the rewritten formula parses");
    let Ok(diacraft_formula::Expr::Call(call)) = &parsed.ast else { panic!("the formula is still a call") };
    assert!(call.is("BOUND") && call.args.len() == 5, "the BOUND call is kept");
    let Some(Some(diacraft_formula::Expr::Number(first))) = call.args.first() else { panic!("the first argument is a number") };
    assert_eq!(first.quantity().map(|q| (q.stored, q.unit)), Some((5.0, Inch)));
}

#[test]
fn a_write_through_bound_in_a_degrees_minutes_seconds_cell_survives_a_second_write() {
    let formula = r#"BOUND( 10°15'30" ,0,FALSE,UPPER( "a"  &  "b" ),'Pages[Hidden]'!Width)"#;
    let kept = &formula[formula.find(" ,0,FALSE").expect("the first argument's end")..];
    let shape = ShapeBuilder::new(1).set(CellAddr::direct("Angle"), cell(formula, "10", Some("AD"), None));
    let mut doc = doc_of(shape);
    let at = SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0));
    write_value(&mut doc, &at, &CellAddr::direct("Angle"), &Quantity::degrees_minutes_seconds(10.0, 15.0, 30.0), WriteOrigin::Drawing)
        .expect("first write");
    let after_first = held(&doc, &CellAddr::direct("Angle")).formula.text().expect("a formula").to_owned();
    assert!(after_first.ends_with(kept), "the first write changed the bytes after the first argument: {after_first}");
    let first_argument = &after_first[after_first.find('(').expect("the call") + 1..after_first.find(" ,0,FALSE").expect("the comma")];
    assert!(first_argument.contains('°') && first_argument.contains('\''), "the first write keeps a degrees literal: {first_argument}");
    write_value(&mut doc, &at, &CellAddr::direct("Angle"), &Quantity::degrees_minutes_seconds(20.0, 45.0, 50.0), WriteOrigin::Drawing)
        .expect("second write");
    let after_second = held(&doc, &CellAddr::direct("Angle")).formula.text().expect("a formula").to_owned();
    assert!(after_second.ends_with(kept), "the second write changed the bytes after the first argument: {after_second}");
    let parsed = diacraft_formula::parse(&after_second);
    assert!(parsed.is_parsed(), "the rewritten formula parses: {after_second}");
    let Ok(diacraft_formula::Expr::Call(call)) = &parsed.ast else { panic!("the formula is still a call") };
    assert!(call.is("BOUND") && call.args.len() == 5, "the BOUND call is kept");
    let Some(Some(diacraft_formula::Expr::Number(first))) = call.args.first() else { panic!("the first argument is a number") };
    let q = first.quantity().expect("a number with a unit");
    let expected = Quantity::degrees_minutes_seconds(20.0, 45.0, 50.0);
    assert_eq!(q.unit.code(), "AD");
    assert!((q.stored - expected.stored).abs() <= 1e-12, "{} vs {}", q.stored, expected.stored);
}

#[test]
fn a_write_through_bound_whose_first_argument_follows_a_word_operator_with_a_degrees_literal_keeps_the_other_bytes() {
    // `_GT_` needs no blank after it: the minute mark of the literal behind it opens no quoted name, so the argument ends at its comma.
    let formula = r#"BOUND( IF(1 _GT_10°15',2 IN,3 IN) ,0,FALSE,UPPER( "a"  &  "b" ),'Pages[Hidden]'!Width)"#;
    let kept = &formula[formula.find(" ,0,FALSE").expect("the first argument's end")..];
    let shape = ShapeBuilder::new(1).set(CellAddr::direct("Width"), cell(formula, "3", Some("IN"), None));
    let mut doc = doc_of(shape);
    let at = SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0));
    write_value(&mut doc, &at, &CellAddr::direct("Width"), &Quantity::from_value(5.0, Inch), WriteOrigin::Drawing).expect("written");
    let after = held(&doc, &CellAddr::direct("Width")).formula.text().expect("a formula").to_owned();
    assert!(after.ends_with(kept), "the bytes after the first argument changed: {after}");
}

#[test]
fn a_write_through_bound_in_a_feet_and_inches_cell_survives_a_second_write() {
    let formula = r#"BOUND( 8 FT 4 IN ,0,FALSE,UPPER( "a"  &  "b" ),'Pages[Hidden]'!Width)"#;
    let kept = &formula[formula.find(" ,0,FALSE").expect("the first argument's end")..];
    let shape = ShapeBuilder::new(1).set(CellAddr::direct("Length"), cell(formula, "100", Some("F_I"), None));
    let mut doc = doc_of(shape);
    let at = SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0));
    write_value(&mut doc, &at, &CellAddr::direct("Length"), &Quantity::feet_inches(10.0, 6.0), WriteOrigin::Drawing).expect("first write");
    let after_first = held(&doc, &CellAddr::direct("Length")).formula.text().expect("a formula").to_owned();
    assert!(after_first.ends_with(kept), "the first write changed the bytes after the first argument: {after_first}");
    let first_argument = &after_first[after_first.find('(').expect("the call") + 1..after_first.find(" ,0,FALSE").expect("the comma")];
    assert!(first_argument.contains("FT") && first_argument.contains("IN"), "the first write keeps a feet and inches literal: {first_argument}");
    write_value(&mut doc, &at, &CellAddr::direct("Length"), &Quantity::feet_inches(20.0, 3.0), WriteOrigin::Drawing).expect("second write");
    let after_second = held(&doc, &CellAddr::direct("Length")).formula.text().expect("a formula").to_owned();
    assert!(after_second.ends_with(kept), "the second write changed the bytes after the first argument: {after_second}");
    let parsed = diacraft_formula::parse(&after_second);
    assert!(parsed.is_parsed(), "the rewritten formula parses: {after_second}");
    let Ok(diacraft_formula::Expr::Call(call)) = &parsed.ast else { panic!("the formula is still a call") };
    assert!(call.is("BOUND") && call.args.len() == 5, "the BOUND call is kept");
    let Some(Some(diacraft_formula::Expr::Number(first))) = call.args.first() else { panic!("the first argument is a number") };
    let q = first.quantity().expect("a number with a unit");
    let expected = Quantity::feet_inches(20.0, 3.0);
    assert_eq!(q.unit.code(), "F_I");
    assert!((q.stored - expected.stored).abs() <= 1e-12, "{} vs {}", q.stored, expected.stored);
}

#[test]
fn a_write_through_bound_in_a_ciceros_and_didots_cell_survives_a_second_write() {
    let formula = r#"BOUND( 2C4 ,0,FALSE,UPPER( "a"  &  "b" ),'Pages[Hidden]'!Width)"#;
    let kept = &formula[formula.find(" ,0,FALSE").expect("the first argument's end")..];
    let shape = ShapeBuilder::new(1).set(CellAddr::direct("Length"), cell(formula, "4", Some("C_D"), None));
    let mut doc = doc_of(shape);
    let at = SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0));
    write_value(&mut doc, &at, &CellAddr::direct("Length"), &Quantity::cicero_didot(3.0, 5.0), WriteOrigin::Drawing).expect("first write");
    let after_first = held(&doc, &CellAddr::direct("Length")).formula.text().expect("a formula").to_owned();
    assert!(after_first.ends_with(kept), "the first write changed the bytes after the first argument: {after_first}");
    let first_argument = &after_first[after_first.find('(').expect("the call") + 1..after_first.find(" ,0,FALSE").expect("the comma")];
    assert!(first_argument.contains('C'), "the first write keeps a ciceros and didots literal: {first_argument}");
    write_value(&mut doc, &at, &CellAddr::direct("Length"), &Quantity::cicero_didot(5.0, 7.0), WriteOrigin::Drawing).expect("second write");
    let after_second = held(&doc, &CellAddr::direct("Length")).formula.text().expect("a formula").to_owned();
    assert!(after_second.ends_with(kept), "the second write changed the bytes after the first argument: {after_second}");
    let parsed = diacraft_formula::parse(&after_second);
    assert!(parsed.is_parsed(), "the rewritten formula parses: {after_second}");
    let Ok(diacraft_formula::Expr::Call(call)) = &parsed.ast else { panic!("the formula is still a call") };
    assert!(call.is("BOUND") && call.args.len() == 5, "the BOUND call is kept");
    let Some(Some(diacraft_formula::Expr::Number(first))) = call.args.first() else { panic!("the first argument is a number") };
    let q = first.quantity().expect("a number with a unit");
    let expected = Quantity::cicero_didot(5.0, 7.0);
    assert_eq!(q.unit.code(), "C_D");
    assert!((q.stored - expected.stored).abs() <= 1e-12, "{} vs {}", q.stored, expected.stored);
}

#[test]
fn a_write_through_bound_in_a_picas_and_points_cell_survives_a_second_write() {
    let formula = r#"BOUND( 3P6 ,0,FALSE,UPPER( "a"  &  "b" ),'Pages[Hidden]'!Width)"#;
    let kept = &formula[formula.find(" ,0,FALSE").expect("the first argument's end")..];
    let shape = ShapeBuilder::new(1).set(CellAddr::direct("Length"), cell(formula, "0.5", Some("P_PT"), None));
    let mut doc = doc_of(shape);
    let at = SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0));
    write_value(&mut doc, &at, &CellAddr::direct("Length"), &Quantity::pica_points(4.0, 8.0), WriteOrigin::Drawing).expect("first write");
    let after_first = held(&doc, &CellAddr::direct("Length")).formula.text().expect("a formula").to_owned();
    assert!(after_first.ends_with(kept), "the first write changed the bytes after the first argument: {after_first}");
    let first_argument = &after_first[after_first.find('(').expect("the call") + 1..after_first.find(" ,0,FALSE").expect("the comma")];
    assert!(first_argument.contains('P'), "the first write keeps a picas and points literal: {first_argument}");
    write_value(&mut doc, &at, &CellAddr::direct("Length"), &Quantity::pica_points(2.0, 10.0), WriteOrigin::Drawing).expect("second write");
    let after_second = held(&doc, &CellAddr::direct("Length")).formula.text().expect("a formula").to_owned();
    assert!(after_second.ends_with(kept), "the second write changed the bytes after the first argument: {after_second}");
    let parsed = diacraft_formula::parse(&after_second);
    assert!(parsed.is_parsed(), "the rewritten formula parses: {after_second}");
    let Ok(diacraft_formula::Expr::Call(call)) = &parsed.ast else { panic!("the formula is still a call") };
    assert!(call.is("BOUND") && call.args.len() == 5, "the BOUND call is kept");
    let Some(Some(diacraft_formula::Expr::Number(first))) = call.args.first() else { panic!("the first argument is a number") };
    let q = first.quantity().expect("a number with a unit");
    let expected = Quantity::pica_points(2.0, 10.0);
    assert_eq!(q.unit.code(), "P_PT");
    assert!((q.stored - expected.stored).abs() <= 1e-12, "{} vs {}", q.stored, expected.stored);
}

#[test]
fn a_long_text_costs_steps_by_its_length_in_a_commit_too() {
    // A megabyte of text is charged at 64 bytes a step, before the work. 1,000 steps cannot buy it.
    let mut doc = doc_of(ShapeBuilder::new(1).set(user("U"), cell(r#"LEN(UPPER(REPT("x",1000000)))"#, "0", None, None)));
    let r = commit(&mut doc, &Budget::with_steps(1_000), options());
    assert!(r.budget_exhausted && r.written == 0, "{r:?}");
    let r = commit(&mut doc, &Budget::default(), options());
    assert!(r.stats.steps > 1_000_000 / 64, "charged by length: {} steps", r.stats.steps);
    assert_eq!(text_of(&held(&doc, &user("U"))).as_deref(), Some("1000000"));
}

#[test]
fn a_saved_colour_index_of_the_documents_table_is_kept_when_it_names_the_colour() {
    // An index past the fixed palette names an entry of the document's colour table; `agrees` reads it there.
    let mut doc = doc_of(ShapeBuilder::new(1).set(user("I"), cell("RGB(1,2,3)", "30", None, None)));
    doc.colors = Arc::new(vec![diacraft_doc::ColorEntry { ix: 30, rgb: "#010203".into() }]);
    let r = commit(&mut doc, &Budget::default(), options());
    assert_eq!((r.written, r.unchanged), (0, 1), "{r:?}");
    assert_eq!(text_of(&held(&doc, &user("I"))).as_deref(), Some("30"));
}

#[test]
fn the_writes_not_yet_made_are_held_memory() {
    // A cell costs its memo entry and its pending write; at a budget of 200,000 bytes about 190 of 400 are made, and the commit says so.
    let mut s = ShapeBuilder::new(1);
    for k in 0..400u32 {
        s = s.row_formula("Scratch", None, RowKey::Ix(k), "A", &format!("{k}+{k}"), "x");
    }
    let mut doc = doc_of(s);
    let r = commit(&mut doc, &Budget { steps: Budget::DEFAULT_STEPS, bytes: 200_000 }, options());
    assert!(r.memory_exhausted && r.budget_exhausted, "{r:?}");
    assert!(r.written > 100 && r.written < 215, "{} written; held at most {}", r.written, r.stats.bytes_peak);
}

#[test]
fn a_kind_unit_goes_with_the_result_in_a_typed_cell_too() {
    // A width is a measure, and holds no unit of its own to say how it is shown; a date, a currency, a truth value or a text in it is
    // another kind, and the kind is what `U` says. Each is written once.
    let kinds: &[(&str, &str, &str)] = &[
        ("DATE(2031,3,7)", "DATE", "2031-03-07T00:00:00"),
        (r#"CY(12.5,"EUR")"#, "CY", "12.5000EUR"),
        ("1=1", "BOOL", "1"),
        (r##""#ff0000""##, "STR", "#ff0000"),
    ];
    for (formula, unit, text) in kinds {
        let mut doc = doc_of(ShapeBuilder::new(1).formula("Width", formula, "9"));
        let first = commit(&mut doc, &Budget::default(), options());
        assert_eq!(first.written, 1, "{formula}: {first:?}");
        let c = held(&doc, &CellAddr::direct("Width"));
        assert_eq!((c.unit.as_deref(), text_of(&c).as_deref()), (Some(*unit), Some(*text)), "{formula}");
        let second = commit(&mut doc, &Budget::default(), options());
        assert_eq!(second.written, 0, "{formula}: {second:?}");
    }
}

#[test]
fn a_page_scoped_commit_works_out_that_page_and_leaves_the_others() {
    // An editing command recalculates the page it edited. Two pages each hold a stale formula; the scope picks one.
    let stale = |id: u32| ShapeBuilder::new(id).set(user("N"), cell("2+3", "0", None, None));
    let mut doc = DocBuilder::new().page(1, PageBuilder::new().shape(stale(1))).page(2, PageBuilder::new().shape(stale(1))).build();
    let report = diacraft_calc::commit_in(&mut doc, &Budget::default(), options(), diacraft_calc::Scope::Page(2));
    assert_eq!(report.written, 1);
    let value_on = |doc: &Document, page: u32| {
        let sheet = &doc.shape(&ShapeRef::top(Owner::Page(page), 0)).expect("shape").sheet;
        match sheet.lookup(&user("N")) {
            Lookup::Found(c) => text_of(c),
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(value_on(&doc, 1).as_deref(), Some("0"), "page 1 is not in the scope");
    assert_eq!(value_on(&doc, 2).as_deref(), Some("5"));
    // A page that is not there is an empty commit, and the whole-document form still reaches page 1.
    let none = diacraft_calc::commit_in(&mut doc, &Budget::default(), options(), diacraft_calc::Scope::Page(9));
    assert_eq!((none.written, none.unchanged, none.skipped), (0, 0, 0));
    assert_eq!(commit(&mut doc, &Budget::default(), options()).written, 1);
    assert_eq!(value_on(&doc, 1).as_deref(), Some("5"));
}

#[test]
fn a_result_of_another_kind_takes_the_old_kinds_unit_away() {
    // A cell that held a text, a truth value, a date, a currency or a point, and whose formula now gives a plain number: the number is what the cell reads back,
    // and a second commit has nothing to write.
    let cases = [
        ("STR", "Wide", r#"IF(Width>2,"Wide",5)"#),
        ("BOOL", "1", "IF(Width>2,1=1,5)"),
        ("DATE", "2031-03-07T00:00:00", "IF(Width>2,DATE(2031,3,7),5)"),
        ("CY", "12.5000EUR", r#"IF(Width>2,CY(12.5,"EUR"),5)"#),
        ("PNT", "PNT(1,2)", "IF(Width>2,PNT(1,2),5)"),
    ];
    let mut failures = Vec::new();
    for (unit, saved, formula) in cases {
        let mut doc = doc_of(ShapeBuilder::new(1).cell("Width", "1").set(user("A"), cell(formula, saved, Some(unit), None)));
        let first = commit(&mut doc, &Budget::default(), options());
        let c = held(&doc, &user("A"));
        let second = commit(&mut doc, &Budget::default(), options());
        if (first.written, text_of(&c).as_deref(), second.written) != (1, Some("5"), 0) || c.unit.as_deref() == Some(unit) {
            failures.push(format!("{unit}: V={:?} U={:?}, written {} then {}", text_of(&c), c.unit, first.written, second.written));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn an_instance_of_a_master_that_says_a_kind_says_num_for_a_number() {
    // A value with no `U` is read with the unit of the cell its formula is in, so an instance says `NUM` for a number that the master's `BOOL` would read as a truth value.
    let master =
        || MasterBuilder::new().shape(ShapeBuilder::new(5).cell("Width", "3").set(user("Flag"), cell("IF(Width>2,1=1,5)", "1", Some("BOOL"), None)));
    let cached = Cell::inherited(Some(DocValue::from_text("1"))).with_unit("BOOL");
    let instances = [
        ("a cell the instance does not hold", ShapeBuilder::new(1).master(1).cell("Width", "1")),
        ("a cached result of its own", ShapeBuilder::new(1).master(1).cell("Width", "1").set(user("Flag"), cached)),
    ];
    for (what, instance) in instances {
        let mut doc = DocBuilder::new().master(1, master()).page(1, PageBuilder::new().shape(instance)).build();
        let first = commit(&mut doc, &Budget::default(), options());
        let c = held(&doc, &user("Flag"));
        let second = commit(&mut doc, &Budget::default(), options());
        let written = (first.written, second.written);
        assert_eq!((written, text_of(&c).as_deref(), c.unit.as_deref()), ((1, 0), Some("5"), Some("NUM")), "{what}");
    }
}

#[test]
fn a_unit_stays_where_the_result_writes_the_value_the_cell_holds_or_it_holds_none() {
    // A `U` that a definition declares for a formula: a result that writes no other `V` than the cell holds, or the first one of a cell that holds none, changes nothing that is read.
    let cases = [
        ("a truth value held, and its number", cell("IF(Width>2,1,0)", "1", Some("BOOL"), None), "1", "BOOL"),
        ("a text held, and its number", cell("IF(Width>2,1,0)", "1", Some("STR"), None), "1", "STR"),
        ("no value held yet", Cell::with_formula("IF(Width>2,0,1)", None).with_unit("BOOL"), "0", "BOOL"),
    ];
    let mut failures = Vec::new();
    for (what, start, v, unit) in cases {
        let mut doc = doc_of(ShapeBuilder::new(1).cell("Width", "3").set(user("A"), start));
        commit(&mut doc, &Budget::default(), options());
        let c = held(&doc, &user("A"));
        if (text_of(&c).as_deref(), c.unit.as_deref()) != (Some(v), Some(unit)) {
            failures.push(format!("{what}: V={:?} U={:?}", text_of(&c), c.unit));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
