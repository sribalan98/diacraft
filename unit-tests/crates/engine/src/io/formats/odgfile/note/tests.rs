use super::*;
use diacraft_doc::{Shape, ShapeList};
use serde_json::json;

const TABLE: &str = include_str!("tests.tsv");

fn rows(case: &str, count: usize) -> Vec<diacraft_testkit_base::tsv::Row> {
    let rows: Vec<_> = diacraft_testkit_base::tsv::rows(TABLE).into_iter().filter(|row| row.get("case") == case).collect();
    assert_eq!(rows.len(), count, "{case}");
    rows
}

#[test]
fn a_formula_names_another_shape_by_sheet_dot_and_an_id_that_is_not_its_own() {
    for row in rows("names_another_shape", 15) {
        let (formula, own, names) = (row.get("formula"), u32::try_from(row.i64("own")).unwrap(), row.bool("names"));
        assert_eq!(names_another_shape(formula, own), names, "{formula} on shape {own}");
    }
}

/// A session with `n` rectangles dropped on the first page: each an instance of the master the drop adds.
#[expect(clippy::cast_precision_loss, reason = "the test's shapes are at small whole positions, exact in f64")]
fn session_with(n: usize) -> crate::Session {
    let mut s = crate::Session::new();
    s.execute("file.new", &json!({})).unwrap();
    for k in 0..n {
        s.execute("shape.drop", &json!({ "master": "rectangle", "page": 1, "x": 2.0 + k as f64, "y": 4.0 })).unwrap();
    }
    s
}

/// Gives the shape at `at` on the first page a cell, and a `User` row with a cell, each holding `formula`.
fn give(s: &mut crate::Session, at: usize, section: &str, row: &str, formula: &str) {
    s.edit("Test edit", |doc| {
        let page = std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let shape = std::sync::Arc::make_mut(page.shapes.get_mut(at).unwrap());
        let sheet = std::sync::Arc::make_mut(&mut shape.sheet);
        let cell = Cell::with_formula(formula, Some(diacraft_doc::Value::from_text("1")));
        let mut made = diacraft_doc::Section::new(section, None);
        let mut r = diacraft_doc::Row { name: Some(std::sync::Arc::from(row)), ..diacraft_doc::Row::default() };
        r.cells.insert(diacraft_doc::CellName::new("Value"), cell);
        made.rows.push(std::sync::Arc::new(r));
        sheet.sections.push(std::sync::Arc::new(made));
        Ok(())
    })
    .unwrap();
}

/// A session with `n` dropped rectangles, each given a `Property` row: `n` shapes with data.
fn session_with_data(n: usize) -> crate::Session {
    let mut s = session_with(n);
    for k in 0..n {
        give(&mut s, k, "Property", "p", "1");
    }
    s
}

/// A shape that is an instance of a master is no trigger of the note (a dropped shape is one in every session), whatever number of them.
#[test]
fn a_shape_that_is_an_instance_of_a_master_is_no_trigger_and_nothing_is_found_in_plain_shapes() {
    let s = session_with(3);
    assert!(s.document().unwrap().pages.get(0).unwrap().shapes.iter().all(|x| x.master.is_some()), "each is an instance of a master");
    let found = find(s.document().unwrap());
    assert_eq!((found.cross_shape_formulas, found.shape_data), (0, 0), "{found:?}");
    assert!(!found.any() && !found.stopped, "{found:?}");
    assert!(note(&found).is_none());
    let none = find(session_with(0).document().unwrap());
    assert!(!none.any(), "{none:?}");
}

#[test]
fn a_shape_is_counted_once_for_each_kind_however_many_cells_hold_it_and_the_route_marker_is_no_data() {
    let mut s = session_with(2);
    give(&mut s, 0, "User", "k", "Sheet.2!Width");
    give(&mut s, 0, "Property", "p", "Sheet.2!Height+Sheet.2!Width");
    give(&mut s, 1, "User", ROUTE_ROW, "Width*2");
    let found = find(s.document().unwrap());
    assert_eq!(
        (found.cross_shape_formulas, found.shape_data),
        (1, 1),
        "the first shape reads the second twice and holds two rows; the second only the marker: {found:?}"
    );
}

/// `<name>.<n>!` reads the shape's whole name first, so a formula that names its own shape so (quoted or not) reads no other.
#[test]
fn a_formula_that_names_the_shape_by_its_whole_name_is_no_cross_shape_formula() {
    let mut s = session_with(1);
    s.edit("Test edit", |doc| {
        let page = std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let shape = std::sync::Arc::make_mut(page.shapes.get_mut(0).unwrap());
        shape.name_u = Some(std::sync::Arc::from("Step.9"));
        Ok(())
    })
    .unwrap();
    give(&mut s, 0, "User", "k", "Step.9!Width+'Step.9'!Height");
    assert_eq!(find(s.document().unwrap()).cross_shape_formulas, 0);
    give(&mut s, 0, "User", "other", "Step.8!Width");
    assert_eq!(find(s.document().unwrap()).cross_shape_formulas, 1, "another name");
}

#[test]
fn the_marker_of_doubled_points_is_no_data_of_a_persons_and_does_not_hide_a_row_that_is() {
    // The row that records which points a doubling made is the engine's, as the route marker is.
    let mut s = session_with(2);
    give(&mut s, 0, "User", POINTS_ROW, "0*(1*Connections.X5)");
    let found = find(s.document().unwrap());
    assert_eq!((found.cross_shape_formulas, found.shape_data), (0, 0), "{found:?}");
    assert!(!found.any());
    give(&mut s, 0, "User", "Cost", "Width");
    assert_eq!(find(s.document().unwrap()).shape_data, 1, "a row of a person's beside it is data");
}

#[test]
fn a_formula_that_names_the_shape_itself_is_no_cross_shape_formula() {
    let mut s = session_with(1);
    let id = s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
    give(&mut s, 0, "User", ROUTE_ROW, &format!("Sheet.{id}!Width"));
    assert_eq!(find(s.document().unwrap()).cross_shape_formulas, 0);
}

/// A session whose first shape holds, `levels` deep, a shape numbered 50 with a cell whose formula names shape 99: a chain of members each holding the next.
fn nested(levels: usize) -> crate::Session {
    let mut s = session_with(1);
    s.edit("Test edit", |doc| {
        let page = std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let top = std::sync::Arc::make_mut(page.shapes.get_mut(0).unwrap());
        let mut inner = Shape::new(50);
        let cost = Cell::with_formula("Sheet.99!Width", Some(diacraft_doc::Value::from_text("1")));
        std::sync::Arc::make_mut(&mut inner.sheet).cells.insert(diacraft_doc::CellName::new("Cost"), cost);
        for level in 1..levels {
            let mut outer = Shape::new(u32::try_from(50 + level).unwrap());
            outer.children = ShapeList::from_vec(vec![std::sync::Arc::new(inner)]);
            inner = outer;
        }
        top.children = ShapeList::from_vec(vec![std::sync::Arc::new(inner)]);
        Ok(())
    })
    .unwrap();
    s
}

#[test]
fn the_members_of_a_group_are_looked_at_to_the_depth_of_the_model_and_no_further() {
    let found = find(nested(1).document().unwrap());
    assert_eq!((found.cross_shape_formulas, found.shape_data), (1, 0), "a member's formula: {found:?}");
    // The walk goes down to the model's depth and stops there.
    let deepest = MAX_SHAPE_DEPTH - 1;
    assert_eq!(find(nested(deepest).document().unwrap()).cross_shape_formulas, 1, "at the deepest level the model has");
    assert_eq!(find(nested(deepest + 1).document().unwrap()).cross_shape_formulas, 0, "one level past it is not looked at, and the walk ends");
}

#[test]
fn the_steps_follow_the_size_of_the_drawing_and_a_count_past_the_bound_stops_and_keeps_what_it_found() {
    let (small, big) = (find(session_with_data(10).document().unwrap()), find(session_with_data(40).document().unwrap()));
    assert!(
        small.steps > 10 && big.steps > small.steps * 3 && big.steps < small.steps * 5,
        "{} steps for 10 shapes, {} for 40",
        small.steps,
        big.steps
    );
    let s = session_with_data(10);
    let cut = find_within(s.document().unwrap(), small.steps / 2);
    assert!(cut.stopped && cut.steps > small.steps / 2 && cut.shape_data < 10, "{cut:?}");
    let exact = find_within(s.document().unwrap(), small.steps);
    assert!(!exact.stopped && exact.shape_data == 10, "the bound itself is allowed: {exact:?}");
}

#[test]
fn a_step_is_taken_for_each_thing_looked_at_and_the_count_stops_at_the_bound() {
    let mut count = Count { found: Found::default(), most: 3 };
    assert!(count.take(1) && count.take(2), "three steps are the bound");
    assert!(!count.take(1), "the fourth is past it");
    assert!(count.found.stopped && count.found.steps == 4);
    assert!(!count.take(1), "and once stopped it stays stopped");
}

/// A formula costs a step and one for each 64 bytes it holds: 63 bytes one step, 64 two, 640 eleven; a cell with no formula one.
#[test]
fn a_formula_costs_a_step_for_each_sixty_four_bytes_and_one_more() {
    let cost = |formula: &str| {
        let mut count = Count { found: Found::default(), most: u64::MAX };
        let cell = Cell::with_formula(formula, Some(diacraft_doc::Value::from_text("1")));
        let mut cross = false;
        assert!(count.cells(std::iter::once(&cell), Own { id: 1, name: None }, &mut cross));
        (count.found.steps, cross)
    };
    let of = |bytes: usize| format!("{}11", "1+".repeat(bytes / 2 - 1));
    assert_eq!(of(64).len(), 64);
    assert_eq!(cost(&of(62)), (1, false), "62 bytes");
    assert_eq!(cost(&of(64)), (2, false), "64 bytes");
    assert_eq!(cost(&of(126)), (2, false), "126 bytes");
    assert_eq!(cost(&of(128)), (3, false), "128 bytes");
    assert_eq!(cost(&of(640)), (11, false), "640 bytes");
    let constant = Cell::constant(diacraft_doc::Value::from_text("1"));
    let mut count = Count { found: Found::default(), most: u64::MAX };
    assert!(count.cells(std::iter::once(&constant), Own { id: 1, name: None }, &mut false));
    assert_eq!(count.found.steps, 1, "a cell with no formula");
}

/// A count that has no step left at the header of a section stops there: the shape it is in is not counted (a mutant went on to count it).
#[test]
fn a_count_that_runs_out_at_a_sections_header_stops_there_and_does_not_count_the_shape() {
    let mut s = session_with(1);
    s.edit("Test edit", |doc| {
        let page = std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let shape = std::sync::Arc::make_mut(page.shapes.get_mut(0).unwrap());
        // A cell of its own that reads another shape, and one section with no row: the header of the section is the last step.
        let sheet = std::sync::Arc::make_mut(&mut shape.sheet);
        sheet.cells.insert(diacraft_doc::CellName::new("Cost"), Cell::with_formula("Sheet.99!Width", Some(diacraft_doc::Value::from_text("1"))));
        let mut empty = diacraft_doc::Section::new("Other", None);
        empty.rows.clear();
        sheet.sections.clear();
        sheet.sections.push(std::sync::Arc::new(empty));
        Ok(())
    })
    .unwrap();
    let all = find(s.document().unwrap());
    assert!(!all.stopped && all.cross_shape_formulas == 1, "{all:?}");
    let cut = find_within(s.document().unwrap(), all.steps - 1);
    assert!(cut.stopped, "{cut:?}");
    assert_eq!(cut.cross_shape_formulas, 0, "the shape in which the count ran out is not counted: {cut:?}");
}

/// What a parsed formula reads: `Sheet.<ID>`, a name (and the `ID` after it) in the first or any qualifier, in calls, operands and the arguments of a qualifier that is
/// a call; what names no shape and what names the shape it is in are not another shape.
#[test]
fn a_parsed_formula_reads_another_shape_by_id_by_name_and_through_any_operand_or_call() {
    let reads = |formula: &str, own: u32, name: Option<&str>| {
        let parsed = diacraft_formula::parse(formula);
        let expr = parsed.ast.as_ref().unwrap_or_else(|e| panic!("{formula} does not parse: {e:?}"));
        reads_another_shape(expr, Own { id: own, name })
    };
    for row in rows("parsed_formula", 30) {
        let (formula, own, name, another) = (row.get("formula"), u32::try_from(row.i64("own")).unwrap(), row.option("name"), row.bool("another"));
        assert_eq!(reads(formula, own, name), another, "{formula} in shape {own} {name:?}");
    }
    // A formula that does not parse is scanned as text for `Sheet.<ID>`, as before.
    let broken = Cell::with_formula("Sheet.9!(", Some(diacraft_doc::Value::from_text("1")));
    let mut cross = false;
    let mut count = Count { found: Found::default(), most: u64::MAX };
    assert!(count.cells(std::iter::once(&broken), Own { id: 1, name: None }, &mut cross));
    assert!(cross, "an unparsed formula is scanned as text");
    // The deepest tree the parser builds is walked without recursion.
    let deep = format!("{}B!Width{}", "(".repeat(150), ")".repeat(150));
    let parsed = diacraft_formula::parse(&deep);
    if let Ok(expr) = &parsed.ast {
        assert!(reads_another_shape(expr, Own { id: 1, name: Some("A") }));
    }
}
