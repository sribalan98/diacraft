use super::super::*;
use crate::ext::docfile::tests::constant;
use crate::ext::docfile::tests::four_rows;
use crate::ext::docfile::tests::groups_of;
use crate::ext::docfile::tests::page_of_groups;
use diacraft_doc::{Cell, CellName, Page, Value};

/// An entry is made for a group with a `Connection` section that is not the standard one, and for none that has the standard one. **A group with a name of its own
/// and no `Connection` section has an entry that says the section is gone**: the reader gives every group the standard rows, so without it the group
/// came back with four connection points it did not have. A group with no key of its own is given none for that alone.
#[test]
fn a_group_whose_connection_rows_are_the_standard_ones_has_no_entry_and_one_whose_are_not_has() {
    let page_of = |section: Option<diacraft_doc::Section>| {
        let mut group = diacraft_doc::Shape::new(1);
        group.children = diacraft_doc::ShapeList::from_vec(vec![Arc::new(diacraft_doc::Shape::new(2))]);
        group.kind = diacraft_doc::ShapeType::Group;
        if let Some(section) = section {
            Arc::make_mut(&mut group.sheet).sections.push(Arc::new(section));
        }
        let mut page = Page::new(1, "P");
        page.shapes = diacraft_doc::ShapeList::from_vec(vec![Arc::new(group)]);
        page
    };
    let entries = |section| groups_of(&page_of(section), 1, &mut Steps::new(u64::MAX)).len();
    assert_eq!(entries(None), 0, "a group with no key of its own is given no entry for having no connection points");
    let mut named = page_of(None);
    Arc::make_mut(named.shapes.get_mut(0).unwrap()).name_u = Some(Arc::from("G"));
    let none = groups_of(&named, 1, &mut Steps::new(u64::MAX));
    assert_eq!(none.len(), 1, "a group with a name of its own and no connection points says so: {none:?}");
    assert_eq!(none[0].attr("gone"), Some("s.Connection._"), "{:?}", none[0]);
    assert_eq!(none[0].elements().count(), 0, "and holds nothing else: {:?}", none[0]);
    assert_eq!(entries(Some(four_rows("Connection"))), 0, "the standard rows are rebuilt by the reader");
    let mut three = four_rows("Connection");
    three.rows.pop();
    assert_eq!(entries(Some(three)), 1, "other rows are the group's data");
    assert_eq!(entries(Some(four_rows("User"))), 1, "a section of another name is data");
}

/// A page of one group (`1`, one member `2`) that holds the cell `Cost`, so that it has an entry; with the `Connect` rows `connects` (each names the shape `to`).
fn page_with_a_group(connects: &[u32]) -> Page {
    let mut group = diacraft_doc::Shape::new(1);
    group.children = diacraft_doc::ShapeList::from_vec(vec![Arc::new(diacraft_doc::Shape::new(2))]);
    group.kind = diacraft_doc::ShapeType::Group;
    Arc::make_mut(&mut group.sheet).cells.insert(CellName::new("Cost"), constant("3"));
    let mut page = Page::new(1, "P");
    page.shapes = diacraft_doc::ShapeList::from_vec(vec![Arc::new(group)]);
    let rows: Vec<diacraft_doc::Connect> =
        connects.iter().map(|to| diacraft_doc::Connect { from_sheet: 2, to_sheet: *to, ..diacraft_doc::Connect::default() }).collect();
    page.connects = diacraft_doc::Connects::from_vec(rows);
    page
}

/// An entry is keyed by the name of its group when no other group of the page has it (no `nth`); one whose group has no name, an empty
/// one or one another group has says its place among the groups of the name in `nth`, always (even the first), which is the mark of an entry with no key.
#[test]
fn an_entry_is_keyed_by_a_name_unique_on_the_page_and_the_others_say_their_number() {
    let entries = |names: &[Option<&str>]| -> Vec<(String, Option<String>)> {
        groups_of(&page_of_groups(names, Some("1")), 1, &mut Steps::new(u64::MAX))
            .iter()
            .map(|e| (e.attr("name").unwrap().to_owned(), e.attr("nth").map(str::to_owned)))
            .collect()
    };
    let pair = |a: &str, n: Option<&str>| (a.to_owned(), n.map(str::to_owned));
    assert_eq!(entries(&[Some("A"), Some("B")]), [pair("A", None), pair("B", None)]);
    assert_eq!(entries(&[Some("T"), Some("T")]), [pair("T", Some("1")), pair("T", Some("2"))]);
    assert_eq!(entries(&[None]), [pair("", Some("1"))]);
    assert_eq!(entries(&[Some("")]), [pair("", Some("1"))], "an empty name is none");
    assert_eq!(entries(&[None, None]), [pair("", Some("1")), pair("", Some("2"))]);
    assert_eq!(entries(&[Some("A"), Some("T"), Some("T")]), [pair("A", None), pair("T", Some("1")), pair("T", Some("2"))]);
    // A group inside a group counts for its name too.
    let mut page = page_of_groups(&[Some("A"), Some("B")], Some("1"));
    let inner = Arc::make_mut(Arc::make_mut(page.shapes.get_mut(0).unwrap()).children.get_mut(0).unwrap());
    inner.name_u = Some(Arc::from("B"));
    inner.children = diacraft_doc::ShapeList::from_vec(vec![Arc::new(diacraft_doc::Shape::new(99))]);
    inner.kind = diacraft_doc::ShapeType::Group;
    Arc::make_mut(&mut inner.sheet).cells.insert(CellName::new("Cost"), constant("1"));
    let nested: Vec<(String, Option<String>)> = groups_of(&page, 1, &mut Steps::new(u64::MAX))
        .iter()
        .map(|e| (e.attr("name").unwrap().to_owned(), e.attr("nth").map(str::to_owned)))
        .collect();
    assert_eq!(nested, [pair("A", None), pair("B", Some("1")), pair("B", Some("2"))], "the inner group has the name of the second: neither is keyed");
}

/// An `ID` that a `Connect` row names is kept for a group that has a key, and is not kept for one with none (it would be found by its place): the entry is for data and
/// for a link to a master then.
#[test]
fn an_id_alone_is_kept_for_a_keyed_group_and_not_for_one_with_no_key() {
    let connect = |to: u32| diacraft_doc::Connect { from_sheet: 11, to_sheet: to, ..diacraft_doc::Connect::default() };
    let with_connect = |names: &[Option<&str>]| {
        let mut page = page_of_groups(names, None);
        page.connects = diacraft_doc::Connects::from_vec(vec![connect(10)]);
        groups_of(&page, 1, &mut Steps::new(u64::MAX))
    };
    let keyed = with_connect(&[Some("A")]);
    assert_eq!((keyed.len(), keyed[0].attr("id"), keyed[0].attr("nth")), (1, Some("10"), None), "a keyed group keeps the `ID` a row names");
    let mut plain = page_of_groups(&[Some("A")], None);
    Arc::make_mut(&mut Arc::make_mut(plain.shapes.get_mut(0).unwrap()).sheet).sections.push(Arc::new(four_rows("Connection")));
    assert!(groups_of(&plain, 1, &mut Steps::new(u64::MAX)).is_empty(), "one that no row names has no entry for its `ID`");
    assert!(with_connect(&[None]).is_empty(), "a group with no name keeps none");
    assert!(with_connect(&[Some("T"), Some("T")]).is_empty(), "nor does one whose name another group has");
    // With data, or a link to a master, the unkeyed group has an entry that says so, and the `ID` is in it when a row names it.
    let mut page = page_of_groups(&[None], Some("1"));
    page.connects = diacraft_doc::Connects::from_vec(vec![connect(10)]);
    let held = groups_of(&page, 1, &mut Steps::new(u64::MAX));
    assert_eq!((held.len(), held[0].attr("id"), held[0].attr("nth")), (1, Some("10"), Some("1")));
    let mut linked = page_of_groups(&[None], None);
    Arc::make_mut(linked.shapes.get_mut(0).unwrap()).master = Some(4);
    let held = groups_of(&linked, 1, &mut Steps::new(u64::MAX));
    assert_eq!((held.len(), held[0].attr("master"), held[0].attr("nth")), (1, Some("4"), Some("1")));
}

/// The survivors of the mutation run: what the walks of a sheet cost, exactly: a step for the sheet and each of its cells and sections, for each section
/// and each of its cells and rows (an empty section is one), and for each cell of each row (a row with none is none); and the walk stops where the room ends.
#[test]
fn a_sheet_is_charged_for_each_cell_section_row_and_row_cell_and_the_charge_stops_at_the_room() {
    let mut sheet = Sheet::default();
    for name in ["A", "B"] {
        sheet.cells.insert(CellName::new(name), constant("1"));
    }
    let mut user = diacraft_doc::Section::new("User", None);
    for name in ["X", "Y", "Z"] {
        user.cells.insert(CellName::new(name), constant("1"));
    }
    let mut four = diacraft_doc::Row { name: Some(Arc::from("r1")), ..diacraft_doc::Row::default() };
    for name in ["C0", "C1", "C2", "C3"] {
        four.cells.insert(CellName::new(name), constant("1"));
    }
    user.rows.push(Arc::new(four));
    user.rows.push(Arc::new(diacraft_doc::Row { name: Some(Arc::from("r2")), ..diacraft_doc::Row::default() }));
    sheet.sections.push(Arc::new(user));
    sheet.sections.push(Arc::new(diacraft_doc::Section::new("Prop", None)));
    // The sheet: 1 + 2 cells + 2 sections; the first section: 1 + 3 cells + 2 rows, and 4 and 0 cells of its rows; the empty one: 1.
    let cost = 1 + 2 + 2 + (1 + 3 + 2) + 4 + 1;
    let mut all = Steps::new(u64::MAX);
    assert!(charge_sheet(&mut all, &sheet));
    assert_eq!(all.used(), cost);
    let enough = |room: u64| charge_sheet(&mut Steps::new(room), &sheet);
    assert!(enough(cost), "exactly the room");
    assert!(!enough(cost - 1), "one step short: the empty section is not charged");
    assert!(!enough(5 + 6 + 3), "short in the cells of the rows");
    assert!(enough(5 + 6 + 4 + 1), "the first row's four cells and the empty section fit exactly");
    assert!(!enough(5 + 5), "short in the first section: its header, cells and rows");
    assert!(!enough(4), "short in the sheet's own");
    assert!(enough(5 + 6 + 4 + 1) && !enough(5 + 6 + 4), "an empty section costs the step of its own");
    // A sheet with nothing in it is one step.
    let mut one = Steps::new(u64::MAX);
    assert!(charge_sheet(&mut one, &Sheet::default()));
    assert_eq!(one.used(), 1);
}

/// The set of the `ID`s a page's shapes name is the groups' and no more: a `Connect` row that names a shape that is no group, and a formula that reads one, name none;
/// a row and a formula that name a group do; a formula that reads an `ID` of no shape does not (the filters to groups were not pinned).
#[test]
fn the_ids_a_page_names_are_those_of_its_groups_and_no_other_shape() {
    let mut group = diacraft_doc::Shape::new(10);
    group.children = diacraft_doc::ShapeList::from_vec(vec![Arc::new(diacraft_doc::Shape::new(11))]);
    group.kind = diacraft_doc::ShapeType::Group;
    let mut reader = diacraft_doc::Shape::new(30);
    Arc::make_mut(&mut reader.sheet)
        .cells
        .insert(CellName::new("Cost"), Cell::with_formula("Sheet.30!X+Sheet.20!X+Sheet.77!X", Some(Value::from_text("1"))));
    let plain = diacraft_doc::Shape::new(20);
    let mut page = Page::new(1, "P");
    page.shapes = diacraft_doc::ShapeList::from_vec(vec![Arc::new(group), Arc::new(plain), Arc::new(reader)]);
    page.connects = diacraft_doc::Connects::from_vec(vec![
        diacraft_doc::Connect { from_sheet: 30, to_sheet: 20, ..diacraft_doc::Connect::default() },
        diacraft_doc::Connect { from_sheet: 30, to_sheet: 11, ..diacraft_doc::Connect::default() },
    ]);
    let named = |p: &Page| -> Vec<u32> {
        let mut ids: Vec<u32> = named_ids(p, &[], &mut Steps::new(u64::MAX)).into_iter().collect();
        ids.sort_unstable();
        ids
    };
    assert!(named(&page).is_empty(), "rows and formulas that name shapes that are no group name none");
    let mut by_row = page.clone();
    by_row.connects =
        diacraft_doc::Connects::from_vec(vec![diacraft_doc::Connect { from_sheet: 30, to_sheet: 10, ..diacraft_doc::Connect::default() }]);
    assert_eq!(named(&by_row), [10], "a row that names the group");
    let mut by_formula = page.clone();
    let reader = Arc::make_mut(by_formula.shapes.get_mut(2).unwrap());
    Arc::make_mut(&mut reader.sheet).cells.insert(CellName::new("Cost"), Cell::with_formula("Sheet.10!X+Sheet.20!X", Some(Value::from_text("1"))));
    assert_eq!(named(&by_formula), [10], "a formula that reads the group");
    let kept = |from_sheet: u32, to_sheet: u32| KeptRow {
        row: diacraft_doc::Connect { from_sheet, to_sheet, ..diacraft_doc::Connect::default() },
        by_element: false,
        missing: [false; 2],
        at: None,
    };
    for rows in [[kept(10, 77)], [kept(77, 10)]] {
        let ids = named_ids(&page, &rows, &mut Steps::new(u64::MAX));
        assert_eq!(ids.into_iter().collect::<Vec<_>>(), [10], "a row that DiaCraft's data keeps names the group by either of its shapes");
    }
}

/// A group with a link to a master has an entry for it whatever else it holds (a group has no style of its own to carry the link): the
/// attributes `master` and `master-shape` are written for the link each has, and a group with neither and nothing else has none.
#[test]
fn a_group_linked_to_a_master_has_an_entry_that_names_the_link() {
    let entry_of = |master: Option<u32>, master_shape: Option<u32>| {
        let mut page = page_with_a_group(&[]);
        let group = Arc::make_mut(page.shapes.get_mut(0).unwrap());
        Arc::make_mut(&mut group.sheet).cells.clear();
        (group.master, group.master_shape) = (master, master_shape);
        groups_of(&page, 1, &mut Steps::new(u64::MAX))
    };
    assert!(entry_of(None, None).is_empty(), "no data, no name and no link: no entry");
    let both = entry_of(Some(4), Some(9));
    assert_eq!(both.len(), 1);
    assert_eq!((both[0].attr("master"), both[0].attr("master-shape")), (Some("4"), Some("9")));
    let only_master = entry_of(Some(4), None);
    assert_eq!((only_master.len(), only_master[0].attr("master"), only_master[0].attr("master-shape")), (1, Some("4"), None));
    let only_shape = entry_of(None, Some(9));
    assert_eq!((only_shape.len(), only_shape[0].attr("master"), only_shape[0].attr("master-shape")), (1, None, Some("9")));
}

/// The entry of a group holds its `ID`, whether something names the group (a `Connect` row, for a connector glued to it) or not. Each `Connect` row is a step, charged before it is looked at (the look at the groups whose frame an entry keeps has none for them: a glued group keeps its frame). A page that has any has its groups
/// looked through once for the one-dimensional ones, whose entries hold the glue of their ends: a step for the group and one for its member.
#[test]
fn an_entry_holds_the_id_of_its_group_and_each_connect_row_is_a_step() {
    let entry = |connects: &[u32]| {
        let mut steps = Steps::new(u64::MAX);
        let out = groups_of(&page_with_a_group(connects), 1, &mut steps);
        (out.first().and_then(|e| e.attr("id").map(str::to_owned)), steps.used())
    };
    let (none, base) = entry(&[]);
    assert_eq!(none.as_deref(), Some("1"), "nothing names it, and it has an entry for its data");
    assert_eq!(entry(&[7]).0.as_deref(), Some("1"), "a row that names another shape");
    let (named, with_one) = entry(&[1]);
    assert_eq!(named.as_deref(), Some("1"), "a row that names the group");
    let looked_through = 2;
    assert_eq!(with_one, base + looked_through + 1, "one row is one step");
    assert_eq!(entry(&[7, 1, 7, 7]).1, base + looked_through + 4, "four rows are four steps, whatever they name");
    assert_eq!(entry(&[7, 1]).0.as_deref(), Some("1"), "the first row does not end the look");
}

/// The steps a page of one group costs, exactly: `named_ids` takes a step for each of the two shapes to find the groups (2), then charges each shape's sheet (the
/// group's: one and its one cell; the member's: one), `group_name_counts` takes a step for each of the two shapes (2), the look at the groups whose frame an entry keeps
/// (`write::groups::frames_off_box`) a step for each of the two shapes (2), and `group_entries` takes a step for each of the two shapes and charges the
/// group's sheet twice (2 each).
#[test]
fn the_steps_of_a_page_of_one_group_are_counted_to_the_step() {
    let mut steps = Steps::new(u64::MAX);
    let out = groups_of(&page_with_a_group(&[]), 1, &mut steps);
    assert_eq!(out.len(), 1);
    assert_eq!(steps.used(), 2 + (2 + 1) + 2 + 2 + (1 + 2 * 2 + 1), "{}", steps.used());
}

/// A page that is not the first of its name says so in each entry (`page-nth`), and the first does not.
#[test]
fn the_entries_of_a_page_that_is_not_the_first_of_its_name_say_which_it_is() {
    let entries = |nth: u32| groups_of(&page_with_a_group(&[]), nth, &mut Steps::new(u64::MAX));
    assert_eq!(entries(1)[0].attr("page-nth"), None);
    assert_eq!(entries(2)[0].attr("page-nth"), Some("2"));
    assert_eq!(entries(5)[0].attr("page-nth"), Some("5"));
    assert_eq!(entries(1)[0].attr("page"), Some("P"));
}

/// A count of steps is charged before the work: exactly the room is taken, one more is refused and stays refused, and what was used is all the room once over.
#[test]
fn steps_take_the_room_and_no_more_and_say_so() {
    let mut steps = Steps::new(5);
    assert!(!steps.over() && steps.used() == 0);
    assert!(steps.take(3) && steps.take(2), "exactly the room is taken");
    assert!(!steps.over() && steps.used() == 5, "and that is not over");
    assert!(!steps.take(1), "one more is refused");
    assert!(steps.over() && steps.used() == 5, "all the room is used once over");
    assert!(!steps.take(0), "and it stays refused");
    // A request of more than is left at once is refused, whole.
    let mut steps = Steps::new(5);
    assert!(!steps.take(6) && steps.over() && steps.used() == 5);
    // Nothing asked of nothing is no refusal.
    let mut none = Steps::new(0);
    assert!(none.take(0) && !none.over());
}

/// A `Cell` element of the entry's sheet, as the codec makes it: `N`, then `V`, and `F` and `U` when given.
fn cell_el(v: &str, f: Option<&str>) -> Node {
    let mut attrs = vec![("N".to_owned(), "X".to_owned()), ("V".to_owned(), v.to_owned())];
    if let Some(f) = f {
        attrs.push(("F".to_owned(), f.to_owned()));
    }
    Node::El(el("Cell", attrs, Vec::new()))
}

/// A number of a cell's value that differs by rounding alone is the same; a number that is a person's change, and anything but a cell's `V`, is not.
#[test]
fn a_cells_value_is_the_same_within_the_rounding_of_a_save_and_nothing_else_is() {
    let same = |a: &[Node], b: &[Node]| same_nodes(a, b, false, &mut Steps::new(u64::MAX));
    let (a, b) = ("0.9842519685039369", "0.984251968503937");
    assert!(same(&[cell_el(a, Some("Width*0.5"))], &[cell_el(b, Some("Width*0.5"))]), "the last places of a cached value");
    assert!(same(&[cell_el("0", None)], &[cell_el("-0", None)]), "a zero is a zero");
    assert!(!same(&[cell_el(a, None)], &[cell_el("0.9942519685039369", None)]), "a hundredth is a change");
    assert!(!same(&[cell_el("1", None)], &[cell_el("1.000000001", None)]), "a billionth is a change: the rounding is a trillionth of the size");
    assert!(!same(&[cell_el(a, Some("Width*0.5"))], &[cell_el(b, Some("Width*0.25"))]), "a formula is not a number");
    assert!(
        !same(&[cell_el("NaN", None)], &[cell_el("NaN ", None)]) && !same(&[cell_el("inf", None)], &[cell_el("infinity", None)]),
        "no number that is not finite"
    );
    assert!(!same(&[cell_el(a, None)], &[cell_el(a, None), cell_el(a, None)]), "the shape of the tree is the same");
    // The attributes and elements that are not a cell's value.
    let named = |n: &str, v: &str| vec![Node::El(el(n, vec![("V".to_owned(), v.to_owned())], Vec::new()))];
    assert!(!same(&named("Row", "1"), &named("Row", "1.0000000000001")), "a `V` of another element");
    assert!(!same(&named("Cell", "1"), &named("Cell2", "1")), "a name");
    let unit = |u: &str| vec![Node::El(el("Cell", vec![("U".to_owned(), u.to_owned())], Vec::new()))];
    assert!(!same(&unit("1"), &unit("1.0000000000001")), "an attribute of a cell that is not its value");
    assert!(!same(&[Node::Text("1".to_owned())], &[Node::Text("1.0000000000001".to_owned())]), "a text");
}

/// For an entry that is left out of the file (`derived`), the value of a cell of a formula is not judged, and nothing else is judged the less.
#[test]
fn the_value_of_a_cell_of_a_formula_is_not_judged_of_an_entry_the_markup_gives() {
    let derived = |a: &[Node], b: &[Node]| same_nodes(a, b, true, &mut Steps::new(u64::MAX));
    let plain = |a: &[Node], b: &[Node]| same_nodes(a, b, false, &mut Steps::new(u64::MAX));
    let (was, now) = (cell_el("0.98", Some("Width*0.5")), cell_el("1.35", Some("Width*0.5")));
    assert!(derived(std::slice::from_ref(&was), std::slice::from_ref(&now)), "a value the box makes, the formula the same");
    assert!(!plain(std::slice::from_ref(&was), std::slice::from_ref(&now)), "an entry that is written is judged by rounding alone");
    assert!(!derived(&[cell_el("0.98", None)], &[cell_el("1.35", None)]), "a place the markup gives is data");
    assert!(!derived(&[cell_el("0.98", Some("Width*0.5"))], &[cell_el("0.98", Some("Width*0.25"))]), "another formula is another cell");
    assert!(!derived(&[cell_el("0.98", Some("Width*0.5"))], &[cell_el("0.98", None)]), "a formula taken away is another cell");
    assert!(!derived(&[cell_el("0.98", None)], &[cell_el("0.98", Some("Width*0.5"))]), "and one put in");
    let unit = |u: &str| {
        Node::El(el("Cell", vec![("V".to_owned(), "1".to_owned()), ("F".to_owned(), "W".to_owned()), ("U".to_owned(), u.to_owned())], Vec::new()))
    };
    assert!(!derived(&[unit("CM")], &[unit("IN")]), "the unit of a cell of a formula is judged");
    let row = |v: &str| Node::El(el("Row", vec![("V".to_owned(), v.to_owned())], Vec::new()));
    assert!(!derived(&[row("1")], &[row("2")]), "only a cell's value is not judged");
}

/// The walk takes a step for each node, says `false` when the room is not enough, and walks a tree a hundred thousand deep with no recursion.
#[test]
fn the_comparison_of_entries_is_charged_by_node_and_walks_a_deep_tree() {
    let nest = |depth: usize, v: &str| -> Node {
        let mut node = cell_el(v, None);
        for _ in 0..depth {
            node = Node::El(el("Section", Vec::new(), vec![node]));
        }
        node
    };
    let (a, b) = (nest(100_000, "1"), nest(100_000, "1.00000000000000001"));
    let mut steps = Steps::new(u64::MAX);
    assert!(same_nodes(std::slice::from_ref(&a), std::slice::from_ref(&b), false, &mut steps));
    assert_eq!(steps.used(), 100_001, "a step for each node");
    let mut short = Steps::new(1_000);
    assert!(!same_nodes(std::slice::from_ref(&a), std::slice::from_ref(&b), false, &mut short) && short.over(), "the room runs out");
    // (Dropped one level at a time: the nodes' own drop is recursive, and a tree this deep is no test of it.)
    std::mem::forget(a);
    std::mem::forget(b);
}

/// The entries of two lists are the same when each is, a group's within rounding and any other exactly.
#[test]
fn two_lists_of_entries_are_the_same_when_each_is_and_a_groups_within_rounding() {
    let entry = |name: &str, v: &str| {
        let mut e = el(name, vec![("page".to_owned(), "P".to_owned())], vec![cell_el(v, None)]);
        e.attrs.push(("nth".to_owned(), "1".to_owned()));
        e
    };
    let same = |a: Vec<El>, b: Vec<El>| same_entries(Some(a), Some(b), &mut Steps::new(u64::MAX));
    assert!(same(vec![entry("group", "1")], vec![entry("group", "1.0000000000000002")]), "a group's entry within rounding");
    assert!(!same(vec![entry("group", "1")], vec![entry("group", "1.5")]));
    assert!(!same(vec![entry("page", "1")], vec![entry("page", "1.0000000000000002")]), "any other entry exactly");
    assert!(!same(vec![entry("group", "1")], vec![entry("group", "1"), entry("group", "1")]), "the count");
    assert!(same_entries(None, None, &mut Steps::new(0)) && !same_entries(None, Some(Vec::new()), &mut Steps::new(0)));
}

/// An entry the file holds is the model's when its attributes are equal and its children are the same within rounding; the walk is charged, and an entry of the file that
/// differs in an attribute (the number of the group among the groups of its name) costs no step.
#[test]
fn the_file_holds_an_entry_when_its_numbers_are_the_models_within_rounding() {
    let entry = |nth: &str, v: &str| {
        let attrs = vec![("page".to_owned(), "P".to_owned()), ("nth".to_owned(), nth.to_owned())];
        el("group", attrs, vec![cell_el(v, Some("Width*0.5"))])
    };
    let (a, b, c) = (entry("1", "0.9842519685039369"), entry("1", "0.984251968503937"), entry("2", "0.984251968503937"));
    let mut steps = Steps::new(u64::MAX);
    assert!(holds(&[&b], &a, &mut steps) && steps.used() == 1, "rounding is the same entry, one step for its one node");
    assert!(holds(&[&c, &b], &a, &mut steps) && steps.used() == 2, "another number among the groups is another entry, which costs nothing");
    assert!(!holds(&[&c], &a, &mut steps) && steps.used() == 2);
    assert!(!holds(&[&b], &entry("1", "1.5"), &mut steps), "a number that is a change is not the same entry");
    assert!(!holds(&[], &a, &mut steps));
}
