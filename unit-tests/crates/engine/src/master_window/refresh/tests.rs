use super::*;

/// A shape with the members `children`.
pub(super) fn parent(id: u32, children: Vec<Shape>) -> Shape {
    let mut shape = Shape::new(id);
    shape.kind = ShapeType::Group;
    shape.edit_members(|members| *members = ShapeList::from_vec(children.into_iter().map(Arc::new).collect()));
    shape
}

/// A member of an instance that stands for the master shape `stands_for`.
fn member(id: u32, stands_for: u32) -> Shape {
    Shape { master_shape: Some(stands_for), ..Shape::new(id) }
}

pub(super) fn list(shapes: Vec<Shape>) -> ShapeList {
    ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect())
}

fn ids(list: &ShapeList) -> Vec<(u32, Option<u32>)> {
    list.iter().map(|shape| (shape.id, shape.master_shape)).collect()
}

#[test]
fn members_that_already_follow_the_master_are_left_alone() {
    let old = list(vec![member(11, 2), member(12, 3)]);
    let new = list(vec![Shape::new(2), Shape::new(3)]);
    let mut next = 20;
    assert!(rebuild(&old, &new, &HashMap::new(), &mut next).unwrap().is_none());
    assert_eq!(next, 20, "no ID was taken");
}

#[test]
fn a_member_is_found_by_the_shape_it_stands_for_and_keeps_what_it_holds() {
    let mut held = member(11, 2);
    held.name = Some(Arc::from("mine"));
    let old = list(vec![held, member(12, 3)]);
    // The master lost shape 3 and gained 4, and shape 2 now follows shape 4.
    let new = list(vec![Shape::new(4), Shape::new(2)]);
    let mut next = 20;
    let rebuilt = rebuild(&old, &new, &HashMap::new(), &mut next).unwrap().unwrap();
    assert_eq!(ids(&rebuilt.list), [(20, Some(4)), (11, Some(2))]);
    assert_eq!((rebuilt.added, rebuilt.removed, next), (1, 1, 21));
    assert_eq!(rebuilt.list.get(1).and_then(|m| m.name.as_deref()), Some("mine"));
}

#[test]
fn a_shape_the_person_put_in_the_group_stays_after_the_members() {
    let own = Shape::new(15);
    let old = list(vec![member(11, 2), own]);
    let new = list(vec![Shape::new(2), Shape::new(3)]);
    let mut next = 20;
    let rebuilt = rebuild(&old, &new, &HashMap::new(), &mut next).unwrap().unwrap();
    assert_eq!(ids(&rebuilt.list), [(11, Some(2)), (20, Some(3)), (15, None)]);
}

#[test]
fn a_kind_follows_the_master_only_when_it_followed_it_before() {
    let mut followed = member(11, 2);
    followed.kind = ShapeType::Shape;
    let mut changed = member(12, 3);
    changed.kind = ShapeType::Foreign;
    let old = list(vec![followed, changed]);
    let new = list(vec![parent(2, vec![]), parent(3, vec![])]);
    let kinds = HashMap::from([(2, ShapeType::Shape), (3, ShapeType::Shape)]);
    let mut next = 20;
    let rebuilt = rebuild(&old, &new, &kinds, &mut next).unwrap().unwrap();
    let got: Vec<ShapeType> = rebuilt.list.iter().map(|m| m.kind.clone()).collect();
    assert_eq!(got, [ShapeType::Group, ShapeType::Foreign]);
}

#[test]
fn an_id_that_cannot_be_given_refuses_the_rebuild() {
    let old = list(vec![]);
    let new = list(vec![Shape::new(2)]);
    let mut next = u32::MAX;
    assert!(rebuild(&old, &new, &HashMap::new(), &mut next).is_err(), "the last ID is never given");
    let mut next = u32::MAX - 1;
    assert!(rebuild(&old, &new, &HashMap::new(), &mut next).unwrap().is_some());
    assert_eq!(next, u32::MAX);
}

/// An instance of another master (a shape with a `Master` of its own) holding `children`.
fn another_masters_instance(id: u32, children: Vec<Shape>) -> Shape {
    let mut shape = parent(id, children);
    shape.master = Some(9);
    shape
}

#[test]
fn a_member_with_a_master_of_its_own_stands_for_nothing_and_stays_as_it_was() {
    // Its member 31 stands for a shape 4 of the other master, and the master being updated has a shape 4 too.
    let old = list(vec![member(11, 2), another_masters_instance(30, vec![member(31, 4)])]);
    let new = list(vec![Shape::new(2), Shape::new(4)]);
    let mut next = 40;
    let rebuilt = rebuild(&old, &new, &HashMap::new(), &mut next).unwrap().unwrap();
    assert_eq!(
        ids(&rebuilt.list),
        [(11, Some(2)), (40, Some(4)), (30, None)],
        "shape 4 gets a member of its own, and the other master's instance stays at the end"
    );
    assert_eq!((rebuilt.added, rebuilt.removed), (1, 0), "nothing of the other master is counted as removed");
    assert!(rebuilt.leaving.paths.is_empty() && rebuilt.leaving.stays.is_empty());
    assert_eq!(ids(&rebuilt.list.get(2).unwrap().children), [(31, Some(4))], "what it holds is as it was");
}

#[test]
fn members_that_already_follow_the_master_are_left_alone_beside_a_shape_of_another_master() {
    let old = list(vec![member(11, 2), another_masters_instance(30, vec![member(31, 7)])]);
    let new = list(vec![Shape::new(2)]);
    let mut next = 40;
    assert!(rebuild(&old, &new, &HashMap::new(), &mut next).unwrap().is_none());
}

#[test]
fn the_first_live_member_is_the_one_and_a_deleted_marker_is_the_one_only_when_no_live_member_stands() {
    let marker = |id: u32, stands_for: u32| Shape { del: true, ..member(id, stands_for) };
    let old = list(vec![marker(11, 2), member(12, 2), marker(13, 3)]);
    let new = list(vec![Shape::new(2), Shape::new(3), Shape::new(4)]);
    let mut next = 20;
    let rebuilt = rebuild(&old, &new, &HashMap::new(), &mut next).unwrap().unwrap();
    assert_eq!(ids(&rebuilt.list), [(12, Some(2)), (13, Some(3)), (20, Some(4))]);
    assert_eq!(
        rebuilt.list.iter().map(|m| m.del).collect::<Vec<_>>(),
        [false, true, false],
        "the marker of shape 3 is kept, so the member stays deleted"
    );
    assert_eq!(rebuilt.leaving.paths, [vec![0]], "the marker that no member needs goes");
}

#[test]
fn the_outermost_members_that_go_are_listed_by_their_places_in_the_instance() {
    let mut outer = parent(11, vec![member(12, 3), member(13, 4)]);
    outer.master_shape = Some(2);
    let old = list(vec![outer, member(14, 5)]);
    // The master lost shapes 4 and 5, and kept 2 and 3.
    let new = list(vec![parent(2, vec![Shape::new(3)])]);
    let mut next = 20;
    let rebuilt = rebuild(&old, &new, &HashMap::new(), &mut next).unwrap().unwrap();
    assert_eq!(rebuilt.leaving.paths, [vec![0, 1], vec![1]], "member 13, inside member 11, and member 14");
    assert_eq!(rebuilt.removed, 2);
}

#[test]
fn a_member_inside_one_that_goes_and_is_still_in_the_list_stays_and_is_named_as_staying() {
    // Member 11 stands for shape 2 and holds 12 (shape 3) and 13 (shape 4). The master ungrouped shape 2: shapes 3 and 4 are at the top now.
    let mut outer = parent(11, vec![member(12, 3), member(13, 4)]);
    outer.master_shape = Some(2);
    let old = list(vec![outer, member(14, 5)]);
    let new = list(vec![Shape::new(3), Shape::new(4), Shape::new(5)]);
    let mut next = 20;
    let rebuilt = rebuild(&old, &new, &HashMap::new(), &mut next).unwrap().unwrap();
    assert_eq!(ids(&rebuilt.list), [(12, Some(3)), (13, Some(4)), (14, Some(5))], "the members that were inside member 11 are one level up");
    assert_eq!((rebuilt.added, rebuilt.removed), (0, 1), "only member 11 is taken away");
    assert_eq!(rebuilt.leaving.paths, [vec![0]]);
    assert_eq!(rebuilt.leaving.stays, [12, 13], "and the two that were inside it are named as staying");
}
