use diacraft_doc::{CellName, Page, ShapeList, Value};

use super::*;
use crate::index::{PageShapes, PageSource, ReadCost};
use crate::limits::Limits;

fn row(name: &str, value: &str) -> Arc<Row> {
    let mut row = Row { name: Some(Arc::from(name)), ..Row::default() };
    row.cells.insert(CellName::new("Value"), diacraft_doc::Cell::constant(Value::from_text(value)));
    Arc::new(row)
}

/// A shape with a `Property` section of the rows `(name, value)`.
fn shape(id: u32, rows: &[(&str, &str)]) -> Shape {
    let mut s = Shape::new(id);
    if !rows.is_empty() {
        let mut prop = Section::new("Property", None);
        for (name, value) in rows {
            prop.rows.push(row(name, value));
        }
        Arc::make_mut(&mut s.sheet).sections.push(Arc::new(prop));
    }
    s
}

fn master(id: u32, shapes: Vec<Shape>) -> Arc<Master> {
    Arc::new(Master { id, shapes: ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect()), ..Master::default() })
}

fn page_of(shapes: Vec<Shape>) -> Arc<Page> {
    let mut page = Page::new(0, "p");
    page.shapes = ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect());
    Arc::new(page)
}

/// An index whose page 0 says each `(id, link)` was found stale.
fn index_of(stale: &[(u32, MasterLink)]) -> ShapeIndex {
    let mut page = PageShapes::new(PageSource::Page(0));
    for (id, link) in stale {
        page.note_stale(*id, Vec::new(), Some(*link));
    }
    ShapeIndex::from_pages(vec![page], ReadCost::default())
}

fn prop_names(shape: &Shape) -> Vec<String> {
    shape
        .sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "Property")
        .flat_map(|s| s.rows.iter().filter_map(|r| r.name.as_deref().map(str::to_owned)).collect::<Vec<_>>())
        .collect()
}

fn run(doc: &mut Document, index: &ShapeIndex) -> (Result<(), OdgError>, u64) {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    let done = keep_copies(&mut r, doc, index);
    (done, r.report.work.items)
}

/// An instance gets the rows of the master's one live shape that it does not hold itself; its own rows stay and a row of its own name keeps its own value.
#[test]
fn an_instance_gets_the_rows_of_the_masters_one_live_shape_and_keeps_its_own() {
    let mut deleted = shape(2, &[("Gone", "x")]);
    deleted.del = true;
    let mut doc = Document::empty();
    doc.masters.push(master(7, vec![shape(1, &[("A", "master a"), ("B", "master b")]), deleted]));
    doc.pages.push(page_of(vec![shape(10, &[("B", "mine")])]));
    let (done, items) = run(&mut doc, &index_of(&[(10, (Some(7), None))]));
    assert!(done.is_ok());
    assert!(items > 0, "the work is counted");
    let s = doc.pages.get(0).unwrap().shapes.get(0).unwrap().clone();
    assert_eq!(prop_names(&s), ["B", "A"], "its own row stays first, the master's other row is added, the deleted shape gives none");
    let b = s.sheet.sections[0].rows.iter().find(|r| r.name.as_deref() == Some("B")).unwrap();
    assert_eq!(b.cells.get("Value").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).as_deref(), Some("mine"));
}

/// A master of two live shapes has no one shape an instance stands for, and a master the document lacks has none: nothing is copied (and the second is said).
#[test]
fn a_master_with_two_live_shapes_or_none_in_the_document_gives_no_copies() {
    let mut doc = Document::empty();
    doc.masters.push(master(7, vec![shape(1, &[("A", "a")]), shape(2, &[("B", "b")])]));
    doc.pages.push(page_of(vec![shape(10, &[]), shape(11, &[])]));
    let before = doc.pages.get(0).unwrap().clone();
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    keep_copies(&mut r, &mut doc, &index_of(&[(10, (Some(7), None)), (11, (Some(99), None))])).unwrap();
    assert_eq!(*doc.pages.get(0).unwrap(), before);
    assert_eq!(r.report.warning_counts.get("diacraft_stale_link_without_master"), Some(&1));
}

/// A member of an instance gets the rows of the master's shape that has the `ID` it stood for, at any depth of the master, the first of an `ID` winning; the master
/// is the one of the nearest ancestor that holds `Master`.
#[test]
fn a_member_gets_the_rows_of_the_masters_shape_it_stood_for() {
    let mut inner = shape(21, &[("Deep", "d")]);
    inner.children = ShapeList::from_vec(vec![Arc::new(shape(22, &[("Deeper", "dd")]))]);
    let mut top = shape(20, &[("Top", "t")]);
    top.children = ShapeList::from_vec(vec![Arc::new(inner), Arc::new(shape(21, &[("Second", "s")]))]);
    let mut doc = Document::empty();
    doc.masters.push(master(7, vec![top, shape(30, &[("Sibling", "s")])]));
    // The instance (a group that holds `Master`) with two members and a member's member.
    let mut member_of_member = shape(6, &[]);
    let mut member = shape(5, &[]);
    member_of_member.children = ShapeList::new();
    member.children = ShapeList::from_vec(vec![Arc::new(member_of_member)]);
    let mut instance = shape(1, &[]);
    instance.master = Some(7);
    instance.children = ShapeList::from_vec(vec![Arc::new(member), Arc::new(shape(8, &[]))]);
    doc.pages.push(page_of(vec![instance]));
    let index = index_of(&[(5, (None, Some(21))), (6, (None, Some(22))), (8, (None, Some(30))), (1, (None, None))]);
    let (done, _) = run(&mut doc, &index);
    assert!(done.is_ok());
    let group = doc.pages.get(0).unwrap().shapes.get(0).unwrap().clone();
    let m5 = group.children.get(0).unwrap().clone();
    assert_eq!(prop_names(&m5), ["Deep"], "the first shape of ID 21, at depth 2 of the master");
    assert_eq!(prop_names(m5.children.get(0).unwrap()), ["Deeper"], "a member of a member, its master the nearest ancestor's");
    assert_eq!(prop_names(group.children.get(1).unwrap()), ["Sibling"]);
    assert!(prop_names(&group).is_empty(), "a link of neither number gives nothing");
}

/// A member with no ancestor that holds `Master` has no master to ask, a link to a shape the master lacks gives nothing, and the walk stops at the depth a model keeps.
#[test]
fn a_member_with_no_master_above_it_or_a_shape_the_master_lacks_or_a_tree_too_deep_gives_nothing() {
    let mut doc = Document::empty();
    doc.masters.push(master(7, vec![shape(1, &[("A", "a")])]));
    let mut group = shape(2, &[]);
    group.children = ShapeList::from_vec(vec![Arc::new(shape(3, &[]))]);
    let mut instance = shape(4, &[]);
    instance.master = Some(7);
    instance.children = ShapeList::from_vec(vec![Arc::new(shape(5, &[]))]);
    doc.pages.push(page_of(vec![group, instance]));
    let before = doc.pages.get(0).unwrap().clone();
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    keep_copies(&mut r, &mut doc, &index_of(&[(3, (None, Some(1))), (5, (None, Some(404)))])).unwrap();
    assert_eq!(*doc.pages.get(0).unwrap(), before);
    assert_eq!(r.report.warning_counts.get("diacraft_stale_link_without_master"), Some(&1), "the member that has no master above it is said");
    // Nested to the depth a model keeps, and one past it: the walk of the page stops, the deepest shape is not found.
    let depth = diacraft_doc::MAX_SHAPE_DEPTH;
    let mut deepest = shape(1000, &[]);
    for k in 0..depth {
        let mut outer = shape(2000 + k as u32, &[]);
        outer.children = ShapeList::from_vec(vec![Arc::new(deepest)]);
        deepest = outer;
    }
    let mut doc = Document::empty();
    doc.masters.push(master(7, vec![shape(1, &[("A", "a")])]));
    doc.pages.push(page_of(vec![deepest]));
    // The wrapper at the depth the model keeps (id 2000) is reached, and the shape inside it, one past, is not.
    let (done, _) = run(&mut doc, &index_of(&[(1000, (Some(7), None)), (2000, (Some(7), None))]));
    assert!(done.is_ok(), "a tree that deep ends the walk and is no error");
    let mut found = doc.pages.get(0).unwrap().shapes.get(0).unwrap().clone();
    let mut levels = 1;
    while let Some(child) = found.children.get(0).cloned() {
        if child.id == 1000 || levels + 1 == depth {
            break;
        }
        found = child;
        levels += 1;
    }
    let at_the_depth = found.children.get(0).cloned().unwrap_or_else(|| found.clone());
    assert_eq!(at_the_depth.id, 2000, "the wrapper at the depth the model keeps");
    assert_eq!(prop_names(&at_the_depth), ["A"], "it is reached");
    let past = at_the_depth.children.get(0).unwrap().clone();
    assert_eq!(past.id, 1000);
    assert!(prop_names(&past).is_empty(), "the shape past the depth is not reached");
}

/// The master's shapes are mapped to the depth a model keeps: a shape at that depth is found, and one past it is not.
#[test]
fn the_shapes_of_a_master_are_mapped_to_the_depth_a_model_keeps() {
    let depth = diacraft_doc::MAX_SHAPE_DEPTH;
    // A chain of `depth + 1` shapes whose ids are 1 (the top) to `depth + 1`; the one at level `depth` has a row, and so has the one past it.
    let mut chain = shape(depth as u32 + 1, &[("Past", "p")]);
    for level in (1..=depth as u32).rev() {
        let mut outer = shape(level, if level == depth as u32 { &[("At", "a")] } else { &[] });
        outer.children = ShapeList::from_vec(vec![Arc::new(chain)]);
        chain = outer;
    }
    let m = master(7, vec![chain]);
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    let map = ids_of(&mut r, &m).unwrap();
    assert!(map.contains_key(&(depth as u32)), "the shape at the depth is mapped");
    assert!(!map.contains_key(&(depth as u32 + 1)), "and the one past it is not");
    assert_eq!(map.len(), depth);
    assert_eq!(r.report.work.items, depth as u64, "an item for each shape visited");
}

/// The master's shapes by `ID` are mapped once for each master however many members ask, and every shape visited is an item: the work of many members is the master's
/// shapes once and the members' own.
#[test]
fn the_shapes_of_a_master_are_mapped_once_and_charged_by_the_shapes_visited() {
    let master_shapes: Vec<Shape> = (0..50u32).map(|k| shape(100 + k, &[("R", "r")])).collect();
    let members = |n: u32| -> (Document, ShapeIndex) {
        let mut doc = Document::empty();
        doc.masters.push(master(7, master_shapes.clone()));
        let mut instance = shape(1, &[]);
        instance.master = Some(7);
        instance.children = ShapeList::from_vec((0..n).map(|k| Arc::new(shape(10 + k, &[]))).collect());
        doc.pages.push(page_of(vec![instance]));
        let stale: Vec<(u32, MasterLink)> = (0..n).map(|k| (10 + k, (None, Some(100 + k % 50)))).collect();
        (doc, index_of(&stale))
    };
    let cost = |n: u32| {
        let (mut doc, index) = members(n);
        let (done, items) = run(&mut doc, &index);
        assert!(done.is_ok());
        let group = doc.pages.get(0).unwrap().shapes.get(0).unwrap().clone();
        assert!(group.children.iter().all(|m| prop_names(m) == ["R"]), "every member has its copy");
        items
    };
    let (a, b, c) = (cost(50), cost(100), cost(200));
    // The extra members cost their own visits and rows (a linear step), not a walk of the master for each: 50 more members cost less than the 50 shapes of the master
    // and the rows twice over.
    assert!(b - a < 400 && c - b < 800, "{a} {b} {c}");
    assert!(b - a > 50, "the members are charged: {a} {b}");
    assert!(a >= 50 + 50, "the master's 50 shapes are walked, and the page's: {a}");
}

/// The walk of a page for the shapes that went stale is one visit for each shape of the page, charged: the plain shapes beside the stale one cost
/// one item each.
#[test]
fn the_walk_of_a_page_for_the_stale_shapes_is_charged_by_the_shapes_it_visits() {
    let cost = |plain: u32| {
        let mut doc = Document::empty();
        doc.masters.push(master(7, vec![shape(1, &[("A", "a")])]));
        let mut shapes = vec![shape(10, &[])];
        shapes.extend((0..plain).map(|k| shape(1000 + k, &[])));
        doc.pages.push(page_of(shapes));
        let (done, items) = run(&mut doc, &index_of(&[(10, (Some(7), None))]));
        assert!(done.is_ok());
        assert_eq!(prop_names(doc.pages.get(0).unwrap().shapes.get(0).unwrap()), ["A"]);
        items
    };
    assert_eq!(cost(110) - cost(10), 100, "one item for each shape of the page that is only looked at");
}

/// The copies are put into a section the shape does not hold only while the shape has room for one more section; past the cap of a sheet the
/// read says so and stops (a model that holds more sections than a sheet can is no model), and with room for one it is made.
#[test]
fn a_section_the_shape_lacks_is_made_only_while_the_sheet_has_room_for_it() {
    let with_sections = |n: usize| {
        let mut doc = Document::empty();
        doc.masters.push(master(7, vec![shape(1, &[("A", "a")])]));
        let mut stale = shape(10, &[]);
        let sheet = Arc::make_mut(&mut stale.sheet);
        for k in 0..n {
            sheet.sections.push(Arc::new(Section::new(&format!("S{k}"), None)));
        }
        doc.pages.push(page_of(vec![stale]));
        let (done, _) = run(&mut doc, &index_of(&[(10, (Some(7), None))]));
        (done, doc)
    };
    let most = diacraft_doc::MAX_SECTIONS_PER_SHEET;
    let (done, doc) = with_sections(most - 1);
    assert!(done.is_ok(), "room for one more");
    let held = doc.pages.get(0).unwrap().shapes.get(0).unwrap().clone();
    assert_eq!(held.sheet.sections.len(), most);
    assert_eq!(prop_names(&held), ["A"]);
    let (done, _) = with_sections(most);
    assert!(matches!(done, Err(OdgError::TooComplex { max, .. }) if max == most as u64), "{done:?}");
}
