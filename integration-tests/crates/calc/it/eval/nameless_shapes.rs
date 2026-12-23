//! A shape with no name of its own answers to its master's name, a point and its `ID` (vectors), and a name with spaces needs no quotes.
//!
//! The page of V63 is built here: masters "Disc" (of `ID` 2, whose `Name` is "Scheibe") and "Ring.4" (of `ID` 4), and shapes as wide in inches as their `ID`.

use diacraft_calc::CellError::Ref;
use diacraft_calc::{CellAddress, EvalCtx, EvalOptions, Evaluator, Value};
use diacraft_doc::{Document, Owner, RowKey, ShapeRef, SheetRef};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

use crate::{E, mismatch, probe_addr};

const TABLE: &str = include_str!("nameless_shapes.tsv");

/// Where the probe of V63 sits.
#[derive(Clone, Copy)]
enum On {
    /// Shape 12, a plain shape of the page's top level.
    Plain,
    /// Shape 22, a plain member of group 20.
    Member,
}

fn leak(s: &str) -> &'static str {
    Box::leak(s.to_owned().into_boxed_str())
}

fn vectors(case: &str, count: usize) -> Vec<(&'static str, &'static str, E)> {
    let rows: Vec<_> = diacraft_testkit_base::tsv::rows(TABLE).into_iter().filter(|r| r.get("case") == case).collect();
    assert_eq!(rows.len(), count, "{case}");
    rows.into_iter()
        .map(|r| {
            let formula = leak(r.get("formula"));
            let expected = match r.get("result") {
                "any" => E::Any(r.f64("number")),
                "err" => E::Err(diacraft_calc::CellError::from_text(r.get("text")).unwrap()),
                other => panic!("nameless_shapes.tsv: unknown result {other:?}"),
            };
            (leak(r.id()), formula, expected)
        })
        .collect()
}

/// A shape as many inches wide as its `ID`.
fn wide(shape: ShapeBuilder, id: u32) -> ShapeBuilder {
    shape.cell("Width", &id.to_string())
}

/// The shape with the probe formula added.
fn probing(shape: ShapeBuilder, formula: &str) -> ShapeBuilder {
    shape.row_formula("User", None, RowKey::name("Probe"), "Value", formula, "0")
}

/// The value of the probe formula on the shape at `path` of page 1.
fn worked_out(doc: &Document, path: Vec<u32>) -> Value {
    let at = CellAddress::new(SheetRef::Shape(ShapeRef { owner: Owner::Page(1), path }), probe_addr());
    Evaluator::new(doc, &mut EvalCtx::new(EvalOptions::default(), Default::default())).evaluate(&at)
}

/// The page of V63, with the probe formula on shape 12 or shape 22.
fn v63(on: On, formula: &str) -> Value {
    let group = ShapeBuilder::new(20).group().child(wide(ShapeBuilder::new(21).master(2), 21)).child({
        let member = wide(ShapeBuilder::new(22), 22);
        if matches!(on, On::Member) { probing(member, formula) } else { member }
    });
    let plain = wide(ShapeBuilder::new(12), 12);
    let page = PageBuilder::new()
        .shape(wide(ShapeBuilder::new(7).master(2), 7))
        .shape(wide(ShapeBuilder::new(8).master(2).named("Disc.9", "Disc.9"), 8))
        .shape(wide(ShapeBuilder::new(9).master(2), 9))
        .shape(wide(ShapeBuilder::new(10).master(4), 10))
        .shape(wide(ShapeBuilder::new(11).master(2).local_name("Sheet.11"), 11))
        .shape(if matches!(on, On::Plain) { probing(plain, formula) } else { plain })
        .shape(group);
    let doc = DocBuilder::new()
        .master(2, MasterBuilder::new().named("Scheibe", "Disc").shape(ShapeBuilder::new(1)))
        .master(4, MasterBuilder::new().name("Ring.4").shape(ShapeBuilder::new(1)))
        .page(1, page)
        .build();
    worked_out(
        &doc,
        match on {
            On::Plain => vec![5],
            On::Member => vec![6, 1],
        },
    )
}

/// Every row `(vector, formula, expected)` on the probe at `on`; the rows that give another value are all reported.
fn check_v63(on: On, rows: &[(&str, &str, E)]) {
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(vector, formula, expected)| mismatch(&v63(on, formula), expected).map(|why| format!("{vector}: `{formula}`: {why}")))
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_shape_with_no_name_is_reached_by_its_masters_name_a_point_and_its_id() {
    check_v63(On::Plain, &vectors("a_shape_with_no_name_is_reached_by_its_masters_name_a_point_and_its_id", 6));
}

#[test]
fn a_name_that_is_no_shapes_stays_a_lost_reference() {
    // The master's name alone, the master's `Name` where it has a `NameU`, a shape with only a `Name` (it has one), a plain shape, a shape of another level, and the master's whole name
    // where it ends in its own `ID`.
    check_v63(On::Plain, &vectors("a_name_that_is_no_shapes_stays_a_lost_reference", 8));
}

#[test]
fn a_member_of_a_group_reads_the_nameless_shapes_of_its_own_level() {
    check_v63(On::Member, &[("V63", "Disc.21!Width", E::Any(21.0)), ("V63", "Disc.7!Width", E::Err(Ref)), ("V63", "'Disc.21'!Width", E::Any(21.0))]);
}

#[test]
fn a_page_or_master_qualifier_reads_the_nameless_shapes_of_its_top_level() {
    let probe = probing(wide(ShapeBuilder::new(1), 1), "Pages[There]!Disc.7!Width+Masters[Stencil]!Ring.31!Width");
    let doc = DocBuilder::new()
        .master(2, MasterBuilder::new().named("Scheibe", "Disc").shape(ShapeBuilder::new(1)))
        .master(
            3,
            MasterBuilder::new().name("Stencil").shape(wide(ShapeBuilder::new(30).master(2), 30)).shape(wide(ShapeBuilder::new(31).master(4), 31)),
        )
        .master(4, MasterBuilder::new().name("Ring.4").shape(ShapeBuilder::new(1)))
        .page(1, PageBuilder::new().name("Here").shape(probe))
        .page(2, PageBuilder::new().name("There").shape(wide(ShapeBuilder::new(7).master(2), 7)))
        .build();
    let value = worked_out(&doc, vec![0]);
    assert_eq!(mismatch(&value, &E::Any(7.0 + 31.0)), None, "{value:?}");
}

/// No masters.
fn no_masters() -> Vec<(u32, MasterBuilder)> {
    Vec::new()
}

/// A page of `shapes` with the probe formula on the one at `at`, over the masters `masters` builds.
fn on_page(masters: &dyn Fn() -> Vec<(u32, MasterBuilder)>, shapes: Vec<ShapeBuilder>, at: usize, formula: &str) -> Value {
    let mut page = PageBuilder::new();
    for (i, shape) in shapes.into_iter().enumerate() {
        page = page.shape(if i == at { probing(shape, formula) } else { shape });
    }
    let mut doc = DocBuilder::new();
    for (id, master) in masters() {
        doc = doc.master(id, master);
    }
    worked_out(&doc.page(1, page).build(), vec![u32::try_from(at).unwrap()])
}

#[test]
fn a_name_with_a_slash_or_spaces_is_found_by_its_masters_name_and_its_id() {
    // A master "On/Off" with a nameless instance 7 inches wide (quotes needed: `/`), and "Big disc", whose instance 8 reads bare and quoted.
    let masters = || {
        vec![
            (1, MasterBuilder::new().name("On/Off").shape(ShapeBuilder::new(1))),
            (2, MasterBuilder::new().name("Big disc").shape(ShapeBuilder::new(1))),
        ]
    };
    let shapes = || vec![wide(ShapeBuilder::new(7).master(1), 7), wide(ShapeBuilder::new(8).master(2), 8), ShapeBuilder::new(9)];
    let rows = vectors("a_name_with_a_slash_or_spaces_is_found_by_its_masters_name_and_its_id", 6);
    let failures: Vec<String> =
        rows.iter().filter_map(|(v, f, e)| mismatch(&on_page(&masters, shapes(), 2, f), e).map(|why| format!("{v}: `{f}`: {why}"))).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_name_with_spaces_needs_no_quotes_in_a_formula() {
    // A shape of `ID` 3 named "Big disc", 3 inches wide, read from a shape 1 inch wide.
    let shapes = || {
        vec![
            wide(ShapeBuilder::new(3).named("Big disc", "Big disc"), 3),
            wide(ShapeBuilder::new(5).named("a@b", "a@b"), 5),
            wide(ShapeBuilder::new(6).named("x$y.z", "x$y.z"), 6),
            wide(ShapeBuilder::new(1), 1),
        ]
    };
    let rows = vectors("a_name_with_spaces_needs_no_quotes_in_a_formula", 11);
    let failures: Vec<String> =
        rows.iter().filter_map(|(v, f, e)| mismatch(&on_page(&no_masters, shapes(), 3, f), e).map(|why| format!("{v}: `{f}`: {why}"))).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_whole_name_with_spaces_and_points_is_read_before_a_name_and_an_id() {
    // R69 with R67: the run is the name, its points included; the shape called "Big disc.8" is read before the shape "Big disc" of `ID` 8.
    let shapes = || {
        vec![
            wide(ShapeBuilder::new(8).named("Big disc", "Big disc"), 8),
            wide(ShapeBuilder::new(2).named("Big disc.8", "Big disc.8"), 2),
            wide(ShapeBuilder::new(1), 1),
        ]
    };
    let rows = [("R69", "Big disc.8!Width", E::Any(2.0)), ("R69", "'Big disc.8'!Width", E::Any(2.0)), ("R69", "Big disc!Width", E::Any(8.0))];
    let failures: Vec<String> =
        rows.iter().filter_map(|(v, f, e)| mismatch(&on_page(&no_masters, shapes(), 2, f), e).map(|why| format!("{v}: `{f}`: {why}"))).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_word_operator_between_names_that_read_without_the_second_reading_is_still_the_operator() {
    // The first reading is the one made before bare names with spaces were read: `GT` between two names is the operator.
    let shapes = || vec![wide(ShapeBuilder::new(3).named("Big disc", "Big disc"), 3), wide(ShapeBuilder::new(1), 1)];
    let rows = vectors("a_word_operator_between_names_that_read_without_the_second_reading_is_still_the_operator", 3);
    let failures: Vec<String> =
        rows.iter().filter_map(|(v, f, e)| mismatch(&on_page(&no_masters, shapes(), 1, f), e).map(|why| format!("{v}: `{f}`: {why}"))).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The whole name `shape_name_of` gives the qualifier of the reference in the formula `text`, and what `name_and_id` makes of it.
fn name_read(text: &str) -> (Option<String>, Option<(String, u32)>) {
    let Some(diacraft_formula::Expr::Ref(reference)) = diacraft_formula::parse(text).ast.ok() else { panic!("{text} is no reference") };
    let [diacraft_formula::Qualifier::Path(segments)] = reference.qualifiers.as_slice() else { return (None, None) };
    let whole = diacraft_calc::shape_name_of(segments);
    let split = whole.as_deref().and_then(diacraft_calc::name_and_id).map(|(name, id)| (name.to_owned(), id));
    (whole, split)
}

#[test]
fn a_qualifier_is_the_names_of_its_segments_joined_by_points_however_it_was_written() {
    let read = |text: &str| name_read(text);
    assert_eq!(read("'A.B'!Width").0.as_deref(), Some("A.B"));
    assert_eq!(read("A.B!Width").0.as_deref(), Some("A.B"));
    assert_eq!(read("Big disc.v2.8!Width"), (Some("Big disc.v2.8".to_owned()), Some(("Big disc.v2".to_owned(), 8))));
    assert_eq!(read("'Big disc.v2.8'!Width"), (Some("Big disc.v2.8".to_owned()), Some(("Big disc.v2".to_owned(), 8))));
    assert_eq!(read("Disc.7!Width"), (Some("Disc.7".to_owned()), Some(("Disc".to_owned(), 7))));
    assert_eq!(read("Door!Width"), (Some("Door".to_owned()), None));
    assert_eq!(read("Door.x!Width").1, None, "the part after the last point is no number");
}

#[test]
fn a_qualifier_that_means_something_else_is_no_name_of_a_shape() {
    for text in
        ["ThePage!Width", "TheDoc!Width", "Styles!Width", "Sheet.7!Width", "Pages[Page-1]!Width", "Pages[Page-1]!Door!Width", "Masters[Disc]!Width"]
    {
        assert_eq!(name_read(text).0, None, "{text}");
    }
}
