use diacraft_doc::{Connect, Connects, Document, Owner, SheetRef};
use diacraft_testkit::build::{DocBuilder, PageBuilder};

use super::tests::{group, leaf, refit_in, refit_n, wire};
use super::*;
use crate::draw::page_mut;

/// The most steps of the evaluator a group may cost besides the page's own (measured: 138 on this page; one commit of the page costs 27,000 before any
/// group is written, which the yardstick holds).
const STEPS_FOR_A_GROUP: u64 = 200;

/// The deepest group the reader of a file makes: a file may hold this and the commands may not (`MAX_GROUP_DEPTH`).
const DEEPEST: usize = 190;

/// The `ID`s the page is built from: the chain's leaf, and for sibling group `j` its leaf.
const CHAIN_LEAF: u32 = 10;

/// What one call of the refit counted: the work, the `Connect` rows passed over, the commits, the evaluator's steps, and the groups written.
#[derive(Debug, PartialEq, Eq)]
struct Counted {
    work: usize,
    connects: usize,
    commits: usize,
    steps: u64,
    written: usize,
}

pub(super) fn sibling_leaf(j: u32) -> u32 {
    100_000 + j * 10 + 2
}

/// A page of a chain of `levels` groups, one in the other, whose innermost holds two leaves, of `siblings` groups of two leaves each, and of `wires`
/// connectors, each glued at both ends to leaves of sibling groups (two `Connect` rows each).
pub(super) fn crowded(levels: usize, siblings: u32, wires: u32) -> Document {
    let mut held = group(11, "2", "1").child(leaf(CHAIN_LEAF, "1")).child(leaf(12, "3"));
    for level in 1..levels {
        let pin = if level + 1 == levels { ("10", "10") } else { ("2", "1") };
        held = group(100 + u32::try_from(level).unwrap(), pin.0, pin.1).child(held);
    }
    let mut page = PageBuilder::new().shape(held);
    for j in 0..siblings {
        let (x, y) = (2 + (j % 40) * 5, 20 + (j / 40) * 3);
        let base = 100_000 + j * 10;
        page = page.shape(group(base, &x.to_string(), &y.to_string()).child(leaf(base + 2, "1")).child(leaf(base + 3, "3")));
    }
    for w in 0..wires {
        page = page.shape(wire(900_000 + w));
    }
    let mut doc = DocBuilder::new().page(1, page).build();
    if siblings > 0 {
        let row = |from: u32, cell: &str, to: u32| Connect {
            from_sheet: from,
            from_cell: Some(Arc::from(cell)),
            to_sheet: to,
            to_cell: Some(Arc::from("Connections.X1")),
            ..Connect::default()
        };
        let rows: Vec<Connect> = (0..wires)
            .flat_map(|w| {
                let (a, b) = (w % siblings, (w + 1) % siblings);
                [row(900_000 + w, "BeginX", sibling_leaf(a)), row(900_000 + w, "EndX", sibling_leaf(b))]
            })
            .collect();
        page_mut(&mut doc, 1).unwrap().connects = Connects::from_vec(rows);
    }
    doc
}

/// `doc` with `PinX` of each leaf in `ids` made -1: it goes out of its group on the left.
pub(super) fn leaves_moved_out(doc: &Document, ids: &[u32]) -> Document {
    let mut after = doc.clone();
    // Where each shape of page 1 is, from one walk of the page (a search for each of ten thousand would be ten thousand walks).
    let mut places: std::collections::HashMap<u32, ShapeRef> = std::collections::HashMap::new();
    let mut stack: Vec<(ShapeRef, Arc<Shape>)> = doc
        .page(1)
        .unwrap()
        .shapes
        .iter()
        .enumerate()
        .map(|(k, s)| (ShapeRef::top(Owner::Page(1), u32::try_from(k).unwrap()), Arc::clone(s)))
        .collect();
    while let Some((at, shape)) = stack.pop() {
        stack.extend(shape.children.iter().enumerate().map(|(k, c)| (at.child(u32::try_from(k).unwrap()), Arc::clone(c))));
        places.entry(shape.id).or_insert(at);
    }
    for id in ids {
        let at = places.get(id).unwrap().clone();
        write_length(&mut after, &SheetRef::Shape(at), "PinX", -1.0).unwrap();
    }
    after
}

fn refitted(before: &Document, after: &mut Document) -> Counted {
    crate::tally::draw::reset();
    let written = refit_n(before, after);
    Counted {
        work: crate::tally::draw::refit_steps(),
        connects: crate::tally::draw::refit_connects_read(),
        commits: crate::tally::draw::refit_commits(),
        steps: crate::tally::draw::refit_commit_steps(),
        written,
    }
}

/// The worst case, and its yardstick: the same page with one sibling's leaf moved out.
fn worst_and_yardstick(siblings: u32, wires: u32) -> (Counted, Counted) {
    let before = crowded(DEEPEST, siblings, wires);
    let everything: Vec<u32> = std::iter::once(CHAIN_LEAF).chain((0..siblings).map(sibling_leaf)).collect();
    let mut all = leaves_moved_out(&before, &everything);
    let mut one = leaves_moved_out(&before, &[sibling_leaf(0)]);
    (refitted(&before, &mut all), refitted(&before, &mut one))
}

#[test]
fn a_member_in_a_chain_of_190_groups_and_a_thousand_sibling_groups_does_work_linear_in_the_groups_and_one_pass_over_the_connects() {
    let (siblings, wires) = (1_000_u32, 1_500_u32);
    let (worst, yardstick) = worst_and_yardstick(siblings, wires);
    let groups = DEEPEST + siblings as usize;
    assert_eq!(worst.written, groups, "the 190 of the chain and the thousand beside it");
    assert_eq!(yardstick.written, 1);
    // One step for the group, and a pass over its members for the box it had and another for the box it has: 5 for two members, 3 for one.
    assert_eq!(worst.work, 5 + (DEEPEST - 1) * 3 + siblings as usize * 5);
    assert_eq!(yardstick.work, 5);
    // The glued ends are found once for the page: each `Connect` row is passed over once, whatever the number of groups.
    let rows = 2 * wires as usize;
    assert_eq!((worst.connects, yardstick.connects), (rows, rows), "not once for each group");
    // One commit for the page, and the evaluator's steps are within the budget of one commit, however many groups were written.
    assert_eq!((worst.commits, yardstick.commits), (1, 1));
    assert!(worst.steps <= Budget::DEFAULT_STEPS, "{} steps of {}", worst.steps, Budget::DEFAULT_STEPS);
    // And linear: no more than a fixed number of steps for each group written (with the one commit's own steps for the page), by the yardstick's measure.
    assert!(
        worst.steps <= yardstick.steps + STEPS_FOR_A_GROUP * u64::try_from(groups).unwrap(),
        "{} steps for {} groups, {} for one",
        worst.steps,
        groups,
        yardstick.steps
    );
}

#[test]
fn the_work_grows_with_the_groups_and_not_with_the_groups_times_the_connects() {
    // The same groups with more connectors: the work and the steps stay, and only the rows passed over grow, once each.
    let (few, _) = worst_and_yardstick(200, 100);
    let (many, _) = worst_and_yardstick(200, 3_000);
    assert_eq!((few.work, few.written, few.commits), (many.work, many.written, many.commits));
    assert_eq!((few.connects, many.connects), (200, 6_000));
    // Twice the groups, twice the work (the chain being the same).
    let (double, _) = worst_and_yardstick(400, 100);
    assert_eq!(double.work - few.work, 200 * 5);
    assert!(double.steps - few.steps <= 200 * STEPS_FOR_A_GROUP, "{} steps more for 200 groups more", double.steps - few.steps);
}

/// The input for the cap: `chains` chains of three groups, one in the other, round two leaves each (the leaves are `10_000 + 10 * k` and `+ 1`).
fn chains_of_three(chains: u32) -> Document {
    let mut page = PageBuilder::new();
    for k in 0..chains {
        let base = 10_000 + 10 * k;
        let inner = group(base + 2, "2", "1").child(leaf(base, "1")).child(leaf(base + 1, "3"));
        let middle = group(base + 3, "2", "1").child(inner);
        let (x, y) = (2 + (k % 60) * 5, 2 + (k / 60) * 3);
        page = page.shape(group(base + 4, &x.to_string(), &y.to_string()).child(middle));
    }
    DocBuilder::new().page(1, page).build()
}

#[test]
fn a_move_of_4096_members_each_in_three_groups_writes_what_the_allowance_reads_and_says_the_rest() {
    let chains = 4_096_u32;
    let before = chains_of_three(chains);
    let ids: Vec<u32> = (0..chains).map(|k| 10_000 + 10 * k).collect();
    let mut after = leaves_moved_out(&before, &ids);
    let kept = after.clone();
    crate::tally::draw::reset();
    let report = refit_groups(&before, &mut after).unwrap();
    // A chain reads 2, 1 and 1 members: 2,500 chains take the 10,000 of the allowance, and the other 1,596 chains' groups are left as they were, and said.
    assert_eq!(report.written, 2_500 * 3);
    let left = chains as usize * 3 - report.written;
    assert_eq!(report.left.len() + report.unlisted, left, "every group left is listed or counted");
    assert_eq!((report.left.len(), report.unlisted), (MAX_LEFT_LISTED, left - MAX_LEFT_LISTED));
    assert!(report.left.iter().all(|l| l.page == 1 && l.why.contains("members and an edit may read 10000")), "{:?}", report.left.first());
    assert_eq!(crate::tally::draw::refit_commits(), 1);
    assert!(after != kept, "the groups that fit were written");
}

#[test]
fn a_budget_that_the_commit_does_not_fit_in_leaves_the_groups_as_they_were_and_the_edit_stands() {
    let before = crowded(5, 20, 10);
    let all: Vec<u32> = std::iter::once(CHAIN_LEAF).chain((0..20).map(sibling_leaf)).collect();
    // The whole of the evaluator's steps is enough for a call; one step is not.
    let mut enough = leaves_moved_out(&before, &all);
    assert_eq!(refit_in(&before, &mut enough, Budget::DEFAULT_STEPS), 25);
    let mut starved = leaves_moved_out(&before, &all);
    let kept = starved.clone();
    crate::tally::draw::reset();
    let report = refit_within(&before, &mut starved, 1);
    assert_eq!(report.written, 0, "no group is written, and no error is the edit's");
    assert!(starved == kept, "the document is as the edit left it, every group whole");
    assert_eq!(crate::tally::draw::refit_commits(), 0);
    // Every group the refits had written is said, with the reason.
    assert_eq!(report.left.len(), 25);
    assert!(report.left.iter().all(|l| l.why.starts_with("what reads its cells could not be worked out")), "{:?}", report.left.first());
}

/// Whether the group `11` of page `number` is the box of its members in `doc`.
fn framed_on(doc: &Document, number: u32) -> bool {
    let at = doc.find_shape(Owner::Page(number), 11).unwrap();
    let reader = Reader::new(doc);
    let count = doc.shape(&at).unwrap().children.len();
    let rect = members_box(&reader, &at, count).unwrap();
    Frame::of(&reader, &SheetRef::Shape(at)).is_the_box(&rect)
}

#[test]
fn the_budget_is_one_for_all_the_pages_of_an_edit_and_not_one_for_each() {
    let page = || PageBuilder::new().shape(group(11, "2", "1").child(leaf(10, "1")).child(leaf(12, "3")));
    let before = DocBuilder::new().page(1, page()).page(2, page()).build();
    let made = || {
        let mut after = before.clone();
        for number in [1, 2] {
            let at = after.find_shape(Owner::Page(number), 10).unwrap();
            write_length(&mut after, &SheetRef::Shape(at), "PinX", -1.0).unwrap();
        }
        after
    };
    crate::tally::draw::reset();
    let mut full = made();
    assert_eq!(refit_n(&before, &mut full), 2, "a group on each page");
    assert!(framed_on(&full, 1) && framed_on(&full, 2));
    let both = crate::tally::draw::refit_commit_steps();
    let one = both / 2;
    // Enough for the first page and half of the second: the second page's commit finds the budget the first left it, and its group is left as it was.
    let mut short = made();
    assert_eq!(refit_in(&before, &mut short, one + one / 2), 1, "{both} steps for two pages");
    assert!(framed_on(&short, 1) && !framed_on(&short, 2), "the first page is whole and the second as the edit left it");
    assert_eq!(refit_in(&before, &mut made(), both + 1), 2);
}

#[test]
fn a_commit_the_budget_does_not_cover_spends_it_and_the_pages_after_it_are_left_too() {
    // Page 1 holds a group of 3,000 leaves, whose commit is far more than the budget given; page 2 a group of two, whose own commit is not.
    let mut big = group(11, "2", "2").cell_u("Width", "2", "IN").formula("LocPinX", "Width*0.5", "1").formula("LocPinY", "Height*0.5", "1");
    for k in 0..3_000_u32 {
        big = big.child(leaf(1_000 + k, "1"));
    }
    let small = group(11, "2", "1").child(leaf(10, "1")).child(leaf(12, "3"));
    let before = DocBuilder::new().page(1, PageBuilder::new().shape(big)).page(2, PageBuilder::new().shape(small)).build();
    let moved_out = |pages: &[(u32, u32)]| {
        let mut after = before.clone();
        for (number, id) in pages {
            let at = after.find_shape(Owner::Page(*number), *id).unwrap();
            write_length(&mut after, &SheetRef::Shape(at), "PinX", -1.0).unwrap();
        }
        after
    };
    // What the small page costs alone.
    crate::tally::draw::reset();
    assert_eq!(refit_n(&before, &mut moved_out(&[(2, 10)])), 1);
    let small_alone = crate::tally::draw::refit_commit_steps();
    // A budget of three times that: the small page would fit in it, and the big page does not.
    let mut after = moved_out(&[(1, 1_000), (2, 10)]);
    assert_eq!(refit_in(&before, &mut after, small_alone * 3), 0, "the big page is left, and the budget is spent for the page after it");
    assert!(!framed_on(&after, 2), "the second page was left as the edit made it");
    // The same budget with the big page not edited: the small page is refitted in it.
    assert_eq!(refit_in(&before, &mut moved_out(&[(2, 10)]), small_alone * 3), 1);
}

/// A group 2 by 2 inches of `n` leaves that all fill it, on page 1: any of them moved out makes the group another box.
fn crowd_in_one_group(n: u32) -> Document {
    let mut group = group(11, "2", "2").cell_u("Width", "2", "IN").formula("LocPinX", "Width*0.5", "1").formula("LocPinY", "Height*0.5", "1");
    for k in 0..n {
        group = group.child(leaf(1_000 + k, "1"));
    }
    DocBuilder::new().page(1, PageBuilder::new().shape(group)).build()
}

#[test]
fn a_group_of_more_members_than_an_edit_may_read_is_left_as_it_was_and_one_of_just_that_many_is_refitted_within_the_budget() {
    let limit = u32::try_from(MAX_REFIT_MEMBERS).unwrap();
    // Just that many: refitted, in one commit that the budget covers.
    let before = crowd_in_one_group(limit);
    let mut after = leaves_moved_out(&before, &[1_000]);
    let counted = refitted(&before, &mut after);
    assert_eq!((counted.written, counted.commits), (1, 1));
    assert!(counted.steps <= Budget::DEFAULT_STEPS, "{} steps for {} members", counted.steps, limit);
    // One more: left, the edit made, nothing committed, no error.
    let before = crowd_in_one_group(limit + 1);
    let mut after = leaves_moved_out(&before, &[1_000]);
    let kept = after.clone();
    let counted = refitted(&before, &mut after);
    assert_eq!((counted.written, counted.commits), (0, 0));
    assert!(after == kept, "the document is as the edit left it");
    // It is said, with the group's `ID` and why.
    let mut again = leaves_moved_out(&before, &[1_000]);
    let report = refit_groups(&before, &mut again).unwrap();
    assert_eq!((report.written, report.unlisted), (0, 0));
    assert_eq!(
        report.left,
        [Left {
            page: 1,
            id: 11,
            kind: "group",
            why: format!("it has {} members and an edit may read {MAX_REFIT_MEMBERS} in all, of which {MAX_REFIT_MEMBERS} are left", limit + 1)
        }]
    );
}

#[test]
fn the_members_an_edit_may_read_are_shared_by_its_groups_and_a_group_that_does_not_fit_is_left_alone() {
    // Two groups of 6,000 on one page: the first takes 6,000 of the 10,000, and the second does not fit in what is left.
    let each = 6_000_u32;
    let mut page = PageBuilder::new();
    for g in 0..2_u32 {
        let mut group = group(11 + g * 100_000, &(2 + g * 5).to_string(), "2");
        for k in 0..each {
            group = group.child(leaf(1_000 + g * 100_000 + k, "1"));
        }
        page = page.shape(group.cell_u("Width", "2", "IN").formula("LocPinX", "Width*0.5", "1").formula("LocPinY", "Height*0.5", "1"));
    }
    let before = DocBuilder::new().page(1, page).build();
    let mut after = leaves_moved_out(&before, &[1_000, 101_000]);
    let report = refit_groups(&before, &mut after).unwrap();
    assert_eq!(report.written, 1, "the first group is refitted and the second left");
    assert_eq!(report.left.len(), 1);
    assert_eq!(report.left.first().map(|l| l.id), Some(100_011), "the second, by its `ID`");
}

/// The counted steps of the worst case beside the yardstick's, for a person to read: run by hand with `--ignored --nocapture`.
#[test]
#[ignore = "counts the worst case beside the yardstick; run by hand with --ignored --nocapture"]
fn the_worst_case_takes_no_more_than_a_few_times_the_yardstick_for_each_group() {
    let (worst, yardstick) = worst_and_yardstick(1_000, 1_500);
    let groups = u64::try_from(DEEPEST + 1_000).unwrap();
    eprintln!(
        "one group {} steps, {groups} groups {} steps: {} for each group beside {}",
        yardstick.steps,
        worst.steps,
        worst.steps / groups,
        yardstick.steps
    );
    assert!(
        worst.steps <= yardstick.steps * groups * 3 + 10_000,
        "the worst case is not linear in the groups: {} steps against {}",
        worst.steps,
        yardstick.steps
    );
}
