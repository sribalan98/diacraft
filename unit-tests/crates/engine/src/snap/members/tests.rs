use serde_json::json;

use super::super::index::{MAX_INDEXED, ShapeIndex};
use crate::Session;

/// A drawing with a group of `n` rectangles, 0.2 inches apart: the session, the page, the group and its members.
fn drawing(n: u32) -> (Session, u32, u32, Vec<u32>) {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    let page = s.document().unwrap().first_foreground_page().unwrap().id;
    let ids: Vec<u32> = (0..n)
        .map(|i| {
            let made = s.execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 2.0 + 0.2 * f64::from(i), "y": 3.0})).unwrap();
            u32::try_from(made["id"].as_u64().unwrap()).unwrap()
        })
        .collect();
    let group = s.execute("shape.group", &json!({"ids": ids, "page": page})).unwrap();
    (s, page, u32::try_from(group["id"].as_u64().unwrap()).unwrap(), ids)
}

fn index(s: &Session, page: u32, limit: usize) -> ShapeIndex {
    ShapeIndex::build(s.document().unwrap(), page, 1.0, limit)
}

/// A group whose `IsSnapTarget` reads 1, as a cell nothing holds does, has its members in the index with the group's box; one that reads 0 is one box.
#[test]
fn the_members_of_a_group_are_targets_unless_it_reads_zero() {
    let (mut s, page, group, members) = drawing(3);
    let with = index(&s, page, MAX_INDEXED);
    assert_eq!((with.members, with.len()), (3, 4), "the group and its three members");
    assert!(with.find(group).is_some() && members.iter().all(|id| with.find(*id).is_some()));
    assert!(with.skipped(members[1], &|id| id == group), "a member moves with its group");
    assert!(!with.skipped(group, &|id| id == members[1]) && !with.skipped(members[0], &|id| id == members[1]));
    assert_eq!(with.groups_of(&[members[2]]), std::collections::HashSet::from([group]));
    s.execute("sheet.set_cell", &json!({"id": group, "page": page, "cell": "IsSnapTarget", "formula": "0"})).unwrap();
    let without = index(&s, page, MAX_INDEXED);
    assert_eq!((without.members, without.len()), (0, 1), "the group alone is one box");
    assert!(members.iter().all(|id| without.find(*id).is_none()));
    s.execute("sheet.set_cell", &json!({"id": group, "page": page, "cell": "IsSnapTarget", "formula": "1"})).unwrap();
    assert_eq!(index(&s, page, MAX_INDEXED).members, 3);
}

/// The members are read within the index's cap, the top level first: a group of many members costs no more than that many shapes, and the cut is said.
#[test]
fn the_members_are_read_within_the_cap_and_the_cut_is_said() {
    let (s, page, group, _) = drawing(20);
    let full = index(&s, page, MAX_INDEXED);
    assert_eq!((full.members, full.truncated), (20, false));
    let cut = index(&s, page, 6);
    assert_eq!(cut.len(), 6, "the cap holds the group and five of its members");
    assert_eq!((cut.members, cut.truncated), (5, true));
    assert!(cut.find(group).is_some(), "the top level is read first");
    // A cap the top level fills leaves no room for a member.
    let tight = index(&s, page, 1);
    assert_eq!((tight.len(), tight.members), (1, 0));
}

/// Every member looked at counts against the cap, a connector among them, which is no target: a group of many lines is cut as a group of as many boxes is.
#[test]
fn a_group_of_lines_is_cut_by_the_cap_as_a_group_of_boxes_is() {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    let page = s.document().unwrap().first_foreground_page().unwrap().id;
    let lines: Vec<u32> = (0..12)
        .map(|i| {
            let y = 1.0 + 0.3 * f64::from(i);
            let made = s.execute("connector.add", &json!({"from": {"x": 1.0, "y": y}, "to": {"x": 3.0, "y": y}, "page": page})).unwrap();
            u32::try_from(made["id"].as_u64().unwrap()).unwrap()
        })
        .collect();
    s.execute("shape.group", &json!({"ids": lines, "page": page})).unwrap();
    let cut = index(&s, page, 5);
    assert_eq!((cut.len(), cut.members, cut.truncated), (1, 0, true), "the group alone: its lines are no targets, and the cap ran out on them");
    let full = index(&s, page, MAX_INDEXED);
    assert_eq!((full.len(), full.members, full.truncated), (1, 0, false), "with room the lines are looked at and left out");
}

/// A member is found by walking its path, so reading groups nested deep costs by the square of the depth: a chain of groups is cut by that work before the cap of shapes is reached,
/// and the cut is said.
#[test]
fn groups_nested_deep_are_cut_by_the_work_of_the_walk_before_the_cap_of_shapes() {
    let (mut s, page, mut group, _) = drawing(2);
    for i in 0..30 {
        let made = s.execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 2.0, "y": 6.0 + 0.1 * f64::from(i)})).unwrap();
        let one = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
        let grouped = s.execute("shape.group", &json!({"ids": [group, one], "page": page})).unwrap();
        group = u32::try_from(grouped["id"].as_u64().unwrap()).unwrap();
    }
    let whole = index(&s, page, MAX_INDEXED);
    assert_eq!((whole.members + 1, whole.truncated), (whole.len(), false), "with room every member is read");
    let cut = index(&s, page, 100);
    assert!(cut.truncated && cut.len() < 100, "the work ran out before the count of shapes did: {} shapes", cut.len());
    assert!(cut.members > 0 && cut.members < whole.members, "{} of {}", cut.members, whole.members);
}
