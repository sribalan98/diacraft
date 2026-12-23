use super::*;
use diacraft_doc::Owner;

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
