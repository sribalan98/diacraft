use super::*;

fn ties_of(formula: &str) -> Ties {
    let parsed = diacraft_formula::parse(formula);
    Ties::from_expr(parsed.ast.as_ref().unwrap())
}

#[test]
fn the_calls_of_a_relationships_formula_are_read_in_order_with_their_shapes() {
    let ties = ties_of("SUM(DEPENDSON(3,Sheet.7!SheetRef(),Sheet.9!SheetRef()),DEPENDSON(4),DEPENDSON(6,REF()))");
    assert_eq!(ties.targets(3), [7, 9]);
    assert!(ties.targets(4).is_empty());
    assert!(ties.targets(6).is_empty(), "a lost target is no target");
    assert_eq!(ties.calls.len(), 3);
}

#[test]
fn a_tie_is_added_removed_and_printed_as_the_files_write_it() {
    let mut ties = ties_of("SUM(DEPENDSON(1,Sheet.2!SheetRef()),DEPENDSON(3,Sheet.7!SheetRef()))");
    ties.add(3, 8);
    ties.add(3, 8);
    assert_eq!(ties.print(), "SUM(DEPENDSON(1,Sheet.2!SheetRef()),DEPENDSON(3,Sheet.7!SheetRef(),Sheet.8!SheetRef()))");
    assert!(ties.remove(3, 7));
    assert!(!ties.remove(3, 7));
    ties.add(6, 4);
    assert_eq!(ties.print(), "SUM(DEPENDSON(1,Sheet.2!SheetRef()),DEPENDSON(3,Sheet.8!SheetRef()),DEPENDSON(6,Sheet.4!SheetRef()))");
    ties.clear(3);
    assert_eq!(ties.print(), "SUM(DEPENDSON(1,Sheet.2!SheetRef()),DEPENDSON(3),DEPENDSON(6,Sheet.4!SheetRef()))");
}

#[test]
fn a_target_that_is_not_a_sheet_id_and_a_lost_one_are_kept_as_they_were() {
    let mut ties = ties_of("SUM(DEPENDSON(3,Door!SheetRef(),REF(),Sheet.7!SheetRef()))");
    ties.add(3, 9);
    assert_eq!(ties.print(), "SUM(DEPENDSON(3,Door!SheetRef(),REF(),Sheet.7!SheetRef(),Sheet.9!SheetRef()))");
    assert_eq!(ties.targets(3), [7, 9]);
}

// ---- what a file can make a move, a copy and a delete cost (counted, not timed) ----------------------------------------------

fn boxed(id: u32, x: f64, y: f64) -> Shape {
    let mut shape = Shape::new(id);
    let mut sheet = Sheet::default();
    for (name, value) in [("PinX", x), ("PinY", y), ("Width", 1.0), ("Height", 1.0), ("LocPinX", 0.0), ("LocPinY", 0.0)] {
        sheet.cells.insert(diacraft_doc::CellName::new(name), Cell::constant(Value::from_text(&value.to_string())).with_unit("IN"));
    }
    shape.sheet = Arc::new(sheet);
    shape
}

fn tie_cell(shape: &mut Shape, formula: &str) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.cells.insert(diacraft_doc::CellName::new("Relationships"), Cell::with_formula(formula, Some(Value::from_text("0"))));
}

fn doc_of(shapes: Vec<Shape>) -> Document {
    let mut doc = Document::new_blank();
    crate::draw::page_mut(&mut doc, 1).unwrap().shapes = diacraft_doc::ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect());
    doc
}

#[test]
fn a_masters_own_name_is_tried_when_its_universal_name_is_unknown() {
    let mut doc = Document::new_blank();
    let master = diacraft_doc::Master {
        id: 1,
        name_u: Some(Arc::from("Callout of Another Program")),
        name: Some(Arc::from("Text Callout")),
        ..Default::default()
    };
    doc.masters.push(Arc::new(master));
    let mut shape = Shape::new(1);
    shape.master = Some(1);
    assert_eq!(nearest_tile(&doc, &shape), Some("text_line"), "the name the tile knows is found though the universal name is not");
}

#[test]
fn callouts_whose_ids_run_out_are_refused_before_any_is_added() {
    let mut doc = doc_of((1..=3).map(|id| boxed(id, 0.0, 0.0)).collect());
    let before = doc.clone();
    let refused = add_callouts(&mut doc, 1, &crate::stencil::CALLOUT_STYLES[2], &[1, 2, 3], None, "Text", u32::MAX - 2).unwrap_err();
    assert!(refused.message.contains("ids"), "{}", refused.message);
    assert_eq!(doc, before, "a refusal changes nothing, not even the callouts of the plans before the one that found no ids");
}

/// `n` targets (1 to n), each with a callout (n + 1 to 2n); the ties are in the cells, or left out for the yardstick.
fn pairs(n: u32, tied: bool) -> Document {
    let mut shapes = Vec::new();
    for id in 1..=n {
        let mut target = boxed(id, f64::from(id % 50), f64::from(id / 50));
        if tied {
            tie_cell(&mut target, &format!("SUM(DEPENDSON(3,Sheet.{}!SheetRef()))", n + id));
        }
        shapes.push(target);
    }
    for id in 1..=n {
        let mut callout = boxed(n + id, f64::from(id % 50) + 0.5, f64::from(id / 50) + 0.5);
        if tied {
            tie_cell(&mut callout, &format!("SUM(DEPENDSON(6,Sheet.{id}!SheetRef()))"));
        }
        shapes.push(callout);
    }
    doc_of(shapes)
}

fn pin_x(doc: &Document, id: u32) -> f64 {
    Reader::new(doc).number(&SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap()), "PinX")
}

#[test]
fn moving_2000_shapes_that_each_have_a_callout_looks_up_no_shape_for_the_callouts_and_walks_the_page_once() {
    let n = 2_000_u32;
    let ids: Vec<u32> = (1..=n).collect();
    let cost = |tied: bool| {
        let mut doc = pairs(n, tied);
        diacraft_doc::work::reset();
        crate::tally::draw::reset();
        assert_eq!(crate::draw::move_shapes(&mut doc, 1, &ids, 1.0, 0.0).unwrap(), ids.len(), "the callouts are not counted among the shapes moved");
        (diacraft_doc::work::finds_visited(), crate::tally::draw::nodes_walked(), doc)
    };
    let (plain_finds, plain_walked, _) = cost(false);
    let (finds, walked, doc) = cost(true);
    assert_eq!(
        finds, plain_finds,
        "the callouts are found with the one walk of the page and not looked up from its top each: the yardstick is the move of the same shapes with no callout"
    );
    assert!(walked <= plain_walked + 2 * (2 * n as usize), "one walk of the page for all the callouts: {walked} against {plain_walked}");
    assert!((1..=n).all(|id| (pin_x(&doc, n + id) - (f64::from(id % 50) + 1.5)).abs() < 1e-9), "every callout went the distance of its target");
}

#[test]
fn a_shape_a_file_ties_4000_callouts_to_is_refused_in_words_when_it_is_moved_and_costs_no_search_each() {
    let n = 4_000_u32;
    let mut shapes = vec![boxed(1, 0.0, 0.0)];
    let targets: Vec<String> = (2..=n + 1).map(|id| format!("Sheet.{id}!SheetRef()")).collect();
    tie_cell(&mut shapes[0], &format!("SUM(DEPENDSON(3,{}))", targets.join(",")));
    for id in 2..=n + 1 {
        let mut callout = boxed(id, 1.0, 1.0);
        tie_cell(&mut callout, "SUM(DEPENDSON(6,Sheet.1!SheetRef()))");
        shapes.push(callout);
    }
    let mut doc = doc_of(shapes);
    let before = doc.clone();
    diacraft_doc::work::reset();
    match crate::draw::move_shapes(&mut doc, 1, &[1], 1.0, 0.0) {
        Err(problem) => {
            assert!(problem.message.contains("callouts"), "{}", problem.message);
            assert_eq!(doc, before, "a refusal changes nothing");
        }
        Ok(_) => assert!(
            diacraft_doc::work::finds_visited() <= 2 * u64::from(n),
            "a search of the page for each of {n} callouts: {}",
            diacraft_doc::work::finds_visited()
        ),
    }
}

#[test]
fn copying_a_callout_whose_formula_names_8000_shapes_that_are_not_copied_is_one_pass_over_them() {
    let n = 8_000_u32;
    let targets: Vec<String> = (2..=n + 1).map(|id| format!("Sheet.{id}!SheetRef()")).collect();
    let mut shape = boxed(1, 0.0, 0.0);
    tie_cell(&mut shape, &format!("SUM(DEPENDSON(3,{}),DEPENDSON(6,{}))", targets.join(","), targets.join(",")));
    let copied: HashMap<u32, u32> = [(1, 1)].into_iter().collect();
    assert_eq!(Ties::of_shape(&shape).expect("the formula parses").targets(CALLOUTS).len(), n as usize);
    crate::tally::draw::reset();
    let cut = cut_uncopied(1, &shape.sheet, &copied).unwrap();
    let scanned = crate::tally::draw::marks_scanned();
    assert!(scanned <= 8 * n as usize, "{scanned} marks looked at for {} in the formula", 2 * n);
    let ties = Ties::of_shape(&Shape { sheet: cut, ..Shape::new(1) }).unwrap();
    assert!(ties.targets(CALLOUTS).is_empty() && ties.targets(TARGET).is_empty(), "no shape that is not copied is named by the copy");
}

#[test]
fn a_callout_for_each_of_3000_shapes_finds_the_shapes_with_one_walk_of_the_page_and_searches_for_none() {
    let n = 3_000_u32;
    let mut doc = doc_of((1..=n).map(|id| boxed(id, f64::from(id % 50), f64::from(id / 50))).collect());
    let ids: Vec<u32> = (1..=n).collect();
    diacraft_doc::work::reset();
    crate::tally::draw::reset();
    let added = add_callouts(&mut doc, 1, &crate::stencil::CALLOUT_STYLES[2], &ids, None, "Text", 0).unwrap();
    assert_eq!(added.len(), n as usize);
    assert_eq!(diacraft_doc::work::finds_visited(), 0, "no shape is looked for from the top of the page");
    assert!(crate::tally::draw::nodes_walked() <= 2 * n as usize, "one walk of the page for the targets");
    let target = doc.shape(&doc.find_shape(Owner::Page(1), 7).unwrap()).unwrap();
    assert_eq!(Ties::of_shape(target).unwrap().targets(CALLOUTS), [n + 7]);
}

#[test]
fn a_formula_that_names_more_than_20000_shapes_is_read_that_far_and_a_copy_of_it_is_refused_in_words() {
    let list = |from: u32, to: u32| (from..to).map(|id| format!("Sheet.{id}!SheetRef()")).collect::<Vec<_>>().join(",");
    let mut shape = boxed(1, 0.0, 0.0);
    tie_cell(&mut shape, &format!("SUM(DEPENDSON(1,{}),DEPENDSON(2,{}),DEPENDSON(3,Sheet.9!SheetRef()))", list(2, 11_002), list(11_002, 22_002)));
    let ties = Ties::of_shape(&shape).expect("the formula parses");
    assert!(ties.truncated);
    assert_eq!(ties.targets(1).len() + ties.targets(2).len(), MAX_TIE_MARKS, "read as far as the cap");
    // Copied with the callout it names not copied, the formula would have to be rewritten and the rest dropped: refused, with nothing changed.
    let copied: HashMap<u32, u32> = [(1, 1)].into_iter().collect();
    let refusal = cut_uncopied(1, &shape.sheet, &copied).unwrap_err();
    assert!(refusal.message.contains("names more than 20000 shapes"), "{}", refusal.message);
    // So is a copy that would change none of it: what was not read could be a callout. A move of the shape, and a delete of it, are refused the same way.
    let all: HashMap<u32, u32> = (1..=22_002).map(|id| (id, id)).collect();
    assert!(cut_uncopied(1, &shape.sheet, &all).is_err());
    let mut doc = doc_of(vec![shape]);
    let before = doc.clone();
    assert!(crate::draw::move_shapes(&mut doc, 1, &[1], 1.0, 0.0).is_err());
    assert!(crate::draw::delete_shapes(&mut doc, 1, &[1]).is_err());
    assert_eq!(doc, before);
}

#[test]
fn deleting_4000_callouts_a_file_ties_to_one_shape_that_stays_is_one_pass_over_its_ties() {
    let n = 4_000_u32;
    let mut shapes = vec![boxed(1, 0.0, 0.0)];
    let targets: Vec<String> = (2..=n + 1).map(|id| format!("Sheet.{id}!SheetRef()")).collect();
    tie_cell(&mut shapes[0], &format!("SUM(DEPENDSON(3,{}))", targets.join(",")));
    for id in 2..=n + 1 {
        let mut callout = boxed(id, 1.0, 1.0);
        tie_cell(&mut callout, "SUM(DEPENDSON(6,Sheet.1!SheetRef()))");
        shapes.push(callout);
    }
    let mut doc = doc_of(shapes);
    let ids: Vec<u32> = (2..=n + 1).collect();
    crate::tally::draw::reset();
    crate::draw::delete_shapes(&mut doc, 1, &ids).unwrap();
    let scanned = crate::tally::draw::marks_scanned();
    assert!(scanned <= 8 * n as usize, "{scanned} marks looked at to take {n} callouts out of one shape's ties");
    assert!(doc.find_shape(Owner::Page(1), 1).is_some());
    let target = doc.shape(&doc.find_shape(Owner::Page(1), 1).unwrap()).unwrap();
    assert!(Ties::of_shape(target).unwrap().targets(CALLOUTS).is_empty(), "the shape that stays names none of them");
}

// ---- one walk for the callouts and the members ---------------------------------------------------------------

/// A container (`ID` `id`) that holds `members`, each of which names it back under 4.
fn container_of(id: u32, members: &[u32], x: f64) -> Shape {
    let mut shape = boxed(id, x, 0.0);
    let list: Vec<String> = members.iter().map(|m| format!("Sheet.{m}!SheetRef()")).collect();
    tie_cell(&mut shape, &format!("SUM(DEPENDSON(1,{}))", list.join(",")));
    shape
}

fn member_of(id: u32, container: u32, x: f64, extra: &str) -> Shape {
    let mut shape = boxed(id, x, 0.0);
    tie_cell(&mut shape, &format!("SUM(DEPENDSON(4,Sheet.{container}!SheetRef()){extra})"));
    shape
}

#[test]
fn a_container_that_moves_takes_its_members_and_what_is_tied_to_them_each_once_with_each_shapes_ties_read_once() {
    // 1 holds 2, 3 and the container 6, which holds 7; 4 is a callout of 2, 5 a callout of the callout 4, 8 a callout of 7.
    let mut shapes = vec![
        container_of(1, &[2, 3, 6], 0.0),
        member_of(2, 1, 1.0, ",DEPENDSON(3,Sheet.4!SheetRef())"),
        member_of(3, 1, 2.0, ""),
        boxed(9, 50.0, 0.0),
    ];
    let mut callout4 = boxed(4, 3.0, 0.0);
    tie_cell(&mut callout4, "SUM(DEPENDSON(6,Sheet.2!SheetRef()),DEPENDSON(3,Sheet.5!SheetRef()))");
    let mut callout5 = boxed(5, 4.0, 0.0);
    tie_cell(&mut callout5, "SUM(DEPENDSON(6,Sheet.4!SheetRef()))");
    let mut inner = container_of(6, &[7], 5.0);
    tie_cell(&mut inner, "SUM(DEPENDSON(1,Sheet.7!SheetRef()),DEPENDSON(4,Sheet.1!SheetRef()))");
    let seven = member_of(7, 6, 6.0, ",DEPENDSON(3,Sheet.8!SheetRef())");
    let mut callout8 = boxed(8, 7.0, 0.0);
    tie_cell(&mut callout8, "SUM(DEPENDSON(6,Sheet.7!SheetRef()))");
    shapes.extend([callout4, callout5, inner, seven, callout8]);
    let mut doc = doc_of(shapes);
    let at = doc.find_shape(Owner::Page(1), 1).unwrap();
    crate::tally::draw::reset();
    let walked = followers(&doc, 1, &[(1, at, (1.0, 0.0))]).unwrap();
    let reads = crate::tally::draw::ties_read();
    let mut ids: Vec<u32> = walked.iter().map(|(id, _, _)| *id).collect();
    ids.sort_unstable();
    assert_eq!(ids, [2, 3, 4, 5, 6, 7, 8], "the members, the callouts of the members and the callouts of those, the container inside too");
    assert!(walked.iter().all(|(_, _, d)| *d == (1.0, 0.0)));
    assert!(reads <= walked.len() + 1, "the ties of each shape are read once: {reads} reads for {} shapes", walked.len() + 1);
    // Moved: every one of them by the distance once, and the shape outside none.
    crate::draw::move_shapes(&mut doc, 1, &[1], 1.0, 0.0).unwrap();
    for (id, was) in [(1, 0.0), (2, 1.0), (3, 2.0), (4, 3.0), (5, 4.0), (6, 5.0), (7, 6.0), (8, 7.0), (9, 50.0)] {
        let now = pin_x(&doc, id);
        let want = if id == 9 { was } else { was + 1.0 };
        assert!((now - want).abs() < 1e-9, "shape {id} went to {now}, not {want}");
    }
}

#[test]
fn a_member_and_its_container_moved_together_go_once() {
    let mut doc = doc_of(vec![container_of(1, &[2], 0.0), member_of(2, 1, 1.0, "")]);
    crate::draw::move_shapes(&mut doc, 1, &[1, 2], 1.0, 0.0).unwrap();
    assert!((pin_x(&doc, 1) - 1.0).abs() < 1e-9 && (pin_x(&doc, 2) - 2.0).abs() < 1e-9, "each by the distance, once");
}

#[test]
fn containers_a_thousand_deep_move_with_two_walks_of_the_page_and_a_container_that_is_not_a_plain_list_takes_none() {
    let n = 1_000_u32;
    let mut shapes = Vec::new();
    for id in 1..=n {
        let mut shape = boxed(id, f64::from(id % 50), f64::from(id / 50));
        let down = if id < n { format!("DEPENDSON(1,Sheet.{}!SheetRef())", id + 1) } else { "DEPENDSON(1)".to_string() };
        let up = if id > 1 { format!(",DEPENDSON(4,Sheet.{}!SheetRef())", id - 1) } else { String::new() };
        tie_cell(&mut shape, &format!("SUM({down}{up})"));
        shapes.push(shape);
    }
    let mut doc = doc_of(shapes);
    diacraft_doc::work::reset();
    crate::tally::draw::reset();
    assert_eq!(crate::draw::move_shapes(&mut doc, 1, &[1], 1.0, 0.0).unwrap(), 1);
    let walked = crate::tally::draw::nodes_walked();
    assert!(walked <= 4 * n as usize, "one walk for the first round and one index for the rest, not one for each of {n} levels: {walked}");
    assert!(diacraft_doc::work::finds_visited() <= 2, "the shape named is looked for, the rest are not: {}", diacraft_doc::work::finds_visited());
    assert!((1..=n).all(|id| (pin_x(&doc, id) - (f64::from(id % 50) + 1.0)).abs() < 1e-9), "every level went the distance once");
    // A formula with anything else in it is not read as a container's list: its members stay.
    let mut odd = doc_of(vec![boxed(1, 0.0, 0.0), boxed(2, 1.0, 0.0)]);
    tie_cell(crate::draw::page_mut(&mut odd, 1).unwrap().shapes.get_mut(0).map(Arc::make_mut).unwrap(), "IF(1,DEPENDSON(1,Sheet.2!SheetRef()),0)");
    crate::draw::move_shapes(&mut odd, 1, &[1], 1.0, 0.0).unwrap();
    assert!((pin_x(&odd, 2) - 1.0).abs() < 1e-9, "no member of a formula that is not a list of ties");
}

#[test]
fn many_containers_that_hold_the_same_shapes_name_each_once_in_the_walk() {
    let (containers, held) = (3_000_u32, 50_u32);
    let members: Vec<u32> = (containers + 1..=containers + held).collect();
    let mut shapes: Vec<Shape> = (1..=containers).map(|id| container_of(id, &members, f64::from(id % 100))).collect();
    shapes.extend(members.iter().map(|m| member_of(*m, 1, 200.0, "")));
    let doc = doc_of(shapes);
    let ids: Vec<u32> = (1..=containers).collect();
    let moved: Vec<(u32, ShapeRef, P)> = ids.iter().map(|id| (*id, doc.find_shape(Owner::Page(1), *id).unwrap(), (1.0, 0.0))).collect();
    let walked = followers(&doc, 1, &moved).unwrap();
    assert_eq!(walked.len(), held as usize, "each shape the containers hold goes once, whatever the number of containers that hold it");
    let unique: HashSet<u32> = walked.iter().map(|(id, _, _)| *id).collect();
    assert_eq!(unique.len(), walked.len());
}

#[test]
#[expect(clippy::cast_possible_truncation, reason = "MAX_FOLLOWING is the engine's cap of 20,000 shapes, below u32")]
fn more_than_the_most_that_follow_an_edit_are_refused_in_words_with_nothing_moved() {
    let n = MAX_FOLLOWING as u32 + 1;
    let members: Vec<u32> = (2..=n + 1).collect();
    // A formula names at most MAX_TIE_MARKS shapes, so the members are held by two containers.
    let (a, b) = members.split_at(members.len() / 2);
    let mut shapes = vec![container_of(1, a, 0.0)];
    shapes.push(container_of(n + 2, b, 0.0));
    shapes.extend(members.iter().map(|m| boxed(*m, 1.0, 1.0)));
    let mut doc = doc_of(shapes);
    let before = doc.clone();
    let refusal = crate::draw::move_shapes(&mut doc, 1, &[1, n + 2], 1.0, 0.0).unwrap_err();
    assert!(refusal.message.contains("would follow"), "{}", refusal.message);
    assert_eq!(doc, before);
}

#[test]
fn a_number_that_is_not_a_whole_code_is_no_call() {
    assert!(ties_of("SUM(DEPENDSON(3.5,Sheet.7!SheetRef()),DEPENDSON(-1,Sheet.2!SheetRef()))").calls.is_empty());
}

#[test]
fn a_loop_of_containers_put_in_by_hand_moves_each_once_with_each_shapes_ties_read_once() {
    // No command makes a loop, and the walk stays bounded with one all the same: the one moved is not taken again by the last, which holds it.
    let n = 1_000_u32;
    let shapes: Vec<Shape> = (1..=n)
        .map(|id| {
            let mut shape = boxed(id, f64::from(id % 50), f64::from(id / 50));
            let (next, before) = (id % n + 1, if id == 1 { n } else { id - 1 });
            tie_cell(&mut shape, &format!("SUM(DEPENDSON(1,Sheet.{next}!SheetRef()),DEPENDSON(4,Sheet.{before}!SheetRef()))"));
            shape
        })
        .collect();
    let mut doc = doc_of(shapes);
    let at = doc.find_shape(Owner::Page(1), 1).unwrap();
    crate::tally::draw::reset();
    crate::tally::draw::reset();
    let walked = followers(&doc, 1, &[(1, at, (1.0, 0.0))]).unwrap();
    let reads = crate::tally::draw::ties_read();
    let mut ids: Vec<u32> = walked.iter().map(|(id, _, _)| *id).collect();
    ids.sort_unstable();
    assert_eq!(ids, (2..=n).collect::<Vec<u32>>(), "every other container of the loop, each once");
    assert!(reads <= walked.len() + 1, "the ties of each shape are read once: {reads} reads for {} shapes", walked.len() + 1);
    let nodes = crate::tally::draw::nodes_walked();
    assert!(nodes <= 4 * n as usize, "one walk for the first round and one index for the rest: {nodes}");
    crate::draw::move_shapes(&mut doc, 1, &[1], 1.0, 0.0).unwrap();
    assert!((1..=n).all(|id| (pin_x(&doc, id) - (f64::from(id % 50) + 1.0)).abs() < 1e-9), "each went the distance once");
}
