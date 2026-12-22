use super::*;

/// A page holding one group, `ID` 1, with `members` boxes in it, and a pin that is not at its local pin: every member is written when it is
/// taken apart.
fn document_with_a_group_of(members: u32) -> Document {
    let number = |text: &str| Cell::constant(diacraft_doc::Value::from_text(text));
    let boxed = |id: u32| {
        let mut shape = Shape::new(id);
        let mut sheet = Sheet::default();
        for (name, value) in [("PinX", "1"), ("PinY", "1"), ("Width", "1"), ("Height", "1"), ("LocPinX", "0.5"), ("LocPinY", "0.5")] {
            sheet.cells.insert(CellName::new(name), number(value));
        }
        shape.sheet = Arc::new(sheet);
        Arc::new(shape)
    };
    let mut group = Shape::new(1);
    let mut sheet = Sheet::default();
    for (name, value) in [("PinX", "50"), ("PinY", "50"), ("Width", "100"), ("Height", "100"), ("LocPinX", "0"), ("LocPinY", "0")] {
        sheet.cells.insert(CellName::new(name), number(value));
    }
    group.sheet = Arc::new(sheet);
    group.kind = ShapeType::Group;
    group.children = ShapeList::from_vec((0..members).map(|i| boxed(i + 2)).collect());
    let mut doc = Document::new_blank();
    if let Some(page) = super::super::page_mut(&mut doc, 1) {
        page.shapes = ShapeList::from_vec(vec![Arc::new(group)]);
    }
    doc
}

/// The count of work an ungroup of a group of `members` does in the steps that pair a member with the cells written under it.
fn work_of_ungrouping(members: u32) -> usize {
    let mut doc = document_with_a_group_of(members);
    crate::tally::draw::reset();
    let taken = ungroup_shapes(&mut doc, 1, &[1]).unwrap();
    assert_eq!(taken.members.len(), usize::try_from(members).unwrap());
    crate::tally::draw::group_steps()
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the work counts of 1,000 and 4,000 members are exact in f64")]
fn the_work_of_an_ungroup_grows_with_the_members_and_not_with_their_square() {
    // Each member is handled a fixed number of times (found, paired with its cells, named as changed): four times the members is about four
    // times the work. A search of the written cells for each member would make it sixteen.
    let (small, large) = (work_of_ungrouping(1_000), work_of_ungrouping(4_000));
    assert!(small >= 2_000, "the counter counts: {small}");
    let ratio = large as f64 / small as f64;
    assert!((3.5..4.5).contains(&ratio), "{small} for 1,000 members and {large} for 4,000: a ratio of {ratio}");
}

#[test]
fn the_cells_to_work_out_after_a_hundred_thousand_members_are_listed_in_one_pass() {
    // Three cells written under each of 100,000 members: a search of the written cells for each member is 3e10 steps, which takes minutes; the
    // pass takes a fraction of a second, and counts one step for each member and each cell.
    let members = 100_000_u32;
    let doc = document_with_a_group_of(members);
    let shapes: Vec<(u32, ShapeRef)> = (0..members).map(|k| (k + 2, ShapeRef { owner: Owner::Page(1), path: vec![0, k] })).collect();
    let written: Vec<Vec<&'static str>> = (0..members).map(|_| vec!["PinX", "PinY", "Angle"]).collect();
    crate::tally::draw::reset();
    let cells = reparent_changes(&doc, &shapes, &written);
    assert_eq!(crate::tally::draw::group_steps(), 4 * usize::try_from(members).unwrap());
    assert_eq!(cells.len(), (POSE_CELLS.len() + 3) * usize::try_from(members).unwrap());
}

#[test]
fn a_member_is_where_the_rebuild_put_it_whatever_was_ungrouped_before_it_in_its_list_and_in_the_lists_it_is_inside() {
    // Page list: groups at 1 (three members) and 4 (two); the shape at 5 holds a list whose group at 0 has two members.
    let rebuilt = Rebuilt::new(
        [
            (vec![], [(1, 3), (4, 2)].into_iter().collect::<BTreeMap<usize, usize>>()),
            (vec![5], [(0, 2)].into_iter().collect::<BTreeMap<usize, usize>>()),
        ]
        .into_iter()
        .collect(),
    );
    let member_path = |group: &[u32], k: usize| with_place_on(&rebuilt.first_member_path(group), k);
    // The first group's members fill its place: 1, 2, 3.
    assert_eq!((0..3).map(|k| member_path(&[1], k)).collect::<Vec<_>>(), [[1], [2], [3]]);
    // The second group was at 4: two places on for the first group's two extra members, then its own members.
    assert_eq!((0..2).map(|k| member_path(&[4], k)).collect::<Vec<_>>(), [[6], [7]]);
    // The shape at 5 is at 8 now (two before it moved it on, and one more for the second group's extra member): its group at 0 had two members.
    assert_eq!((0..2).map(|k| member_path(&[5, 0], k)).collect::<Vec<_>>(), [[8, 0], [8, 1]]);
    // A shape no group was before is only moved on.
    assert_eq!(rebuilt.shift(&[], 0), 0);
    assert_eq!(rebuilt.shift(&[], 3), 2);
    assert_eq!(rebuilt.shift(&[], 6), 3);
    assert_eq!(rebuilt.shift(&[9], 4), 0, "a list with no group in it");
}

#[test]
fn the_new_paths_of_the_members_cost_a_step_for_each_member_and_a_few_for_each_group_and_not_a_sum_over_the_groups_before_it() {
    // 4,096 groups in one list, one member each but the last, which holds 46,000: a path worked out again for each member from a sum over the
    // groups before it is about 1.9e8 steps; counted here, it is a step for each member and a few for each group.
    let small = 4_096_usize;
    let big = 46_000_usize;
    let by_list: BTreeMap<Vec<u32>, BTreeMap<usize, usize>> =
        [(vec![], (0..small).map(|place| (place, 1)).chain([(small, big)]).collect::<BTreeMap<usize, usize>>())].into_iter().collect();
    let rebuilt = Rebuilt::new(by_list);
    let groups: Vec<(u32, ShapeRef)> = (0..=small)
        .map(|place| (u32::try_from(place + 1).unwrap(), ShapeRef { owner: Owner::Page(1), path: vec![u32::try_from(place).unwrap()] }))
        .collect();
    let counts: Vec<usize> = (0..small).map(|_| 1).chain([big]).collect();
    crate::tally::draw::reset();
    let paths = member_paths(&rebuilt, &groups, &counts);
    let work = crate::tally::draw::group_steps();
    eprintln!("the paths of {} members of {} groups: {work} steps", paths.len(), groups.len());
    assert_eq!(paths.len(), small + big);
    // Where the groups before it put it: the last group's first member is where the group was, the groups before having one member each.
    assert_eq!(paths.get(small).map(|at| at.path.clone()), Some(vec![u32::try_from(small).unwrap()]));
    assert_eq!(paths.last().map(|at| at.path.clone()), Some(vec![u32::try_from(small + big - 1).unwrap()]));
    assert!(work < 10 * (small + big), "{work} steps for {} members and {} groups", small + big, small + 1);
}

#[test]
fn the_new_paths_of_the_members_of_one_group_a_hundred_levels_deep_cost_in_proportion_to_the_members() {
    // One group 97 levels down holding 50,000 members: the group's path is worked out once, for its levels, and not again for each member.
    let depth = 97_usize;
    let group: Vec<u32> = (0..depth).map(|_| 0).collect();
    let by_list: BTreeMap<Vec<u32>, BTreeMap<usize, usize>> =
        [(group[..depth - 1].to_vec(), [(0, 50_000)].into_iter().collect())].into_iter().collect();
    let rebuilt = Rebuilt::new(by_list);
    let groups = vec![(1_u32, ShapeRef { owner: Owner::Page(1), path: group })];
    crate::tally::draw::reset();
    let paths = member_paths(&rebuilt, &groups, &[50_000]);
    let work = crate::tally::draw::group_steps();
    assert_eq!(paths.len(), 50_000);
    assert_eq!(paths.last().map(|at| at.path.len()), Some(depth));
    assert_eq!(paths.last().and_then(|at| at.path.last().copied()), Some(49_999));
    assert!(work <= 50_000 + 8 * depth, "{work} steps for 50,000 members at {depth} levels");
}

#[test]
fn an_ungroup_past_the_cap_on_members_is_refused_in_words_before_any_is_handled() {
    let mut doc = document_with_a_group_of(u32::try_from(MAX_UNGROUP_MEMBERS).unwrap() + 1);
    let before = doc.clone();
    crate::tally::draw::reset();
    let problem = ungroup_shapes(&mut doc, 1, &[1]).unwrap_err();
    assert!(!problem.bad_params && problem.message.contains("at most 50000 members") && problem.message.contains("50001"), "{problem:?}");
    assert_eq!(doc, before);
    assert_eq!(crate::tally::draw::group_steps(), 0, "nothing was handled");
}
