use super::*;
use crate::{MAX_SHAPE_DEPTH, splitmix64};

fn shape(id: u32, members: Vec<Shape>) -> Shape {
    let mut shape = Shape::new(id);
    for member in members {
        shape.children.push(Arc::new(member));
    }
    shape
}

fn list(shapes: Vec<Shape>) -> ShapeList {
    ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect())
}

/// `1(2(3), 4)`, `5(6)`, `7`.
fn tree() -> ShapeList {
    list(vec![shape(1, vec![shape(2, vec![shape(3, vec![])]), shape(4, vec![])]), shape(5, vec![shape(6, vec![])]), shape(7, vec![])])
}

fn seen(walk: ShapeWalk<'_>) -> Vec<(u32, usize)> {
    walk.map(|(shape, depth)| (shape.id, depth)).collect()
}

/// A tree of `count` shapes whose nesting a seed decides: each shape is a member of one made before it, or of the list.
fn random_tree(seed: u64, count: u32) -> ShapeList {
    let parents: Vec<Option<u32>> = (0..count)
        .map(|id| {
            let roll = splitmix64(seed.wrapping_add(u64::from(id)));
            (id > 0 && !roll.is_multiple_of(3)).then(|| u32::try_from((roll >> 8) % u64::from(id)).unwrap())
        })
        .collect();
    let mut made: Vec<Shape> = (0..count).map(Shape::new).collect();
    let mut top = Vec::new();
    for id in (0..count).rev() {
        let mut child = made.pop().unwrap();
        child.children = ShapeList::from_vec(child.children.iter().rev().cloned().collect());
        match parents[usize::try_from(id).unwrap()] {
            Some(parent) => made[usize::try_from(parent).unwrap()].children.push(Arc::new(child)),
            None => top.push(Arc::new(child)),
        }
    }
    top.reverse();
    ShapeList::from_vec(top)
}

/// Document order, by recursion.
fn in_order(shapes: &ShapeList, depth: usize, out: &mut Vec<(u32, usize)>) {
    for shape in shapes.iter() {
        out.push((shape.id, depth));
        in_order(&shape.children, depth + 1, out);
    }
}

/// The order of the walks that hold lists: each list popped last first, read whole.
fn by_held_lists(shapes: &ShapeList) -> Vec<(u32, usize)> {
    let mut out = Vec::new();
    let mut stack: Vec<(&ShapeList, usize)> = vec![(shapes, 0)];
    while let Some((shapes, depth)) = stack.pop() {
        for shape in shapes.iter() {
            out.push((shape.id, depth));
            if !shape.children.is_empty() {
                stack.push((&shape.children, depth + 1));
            }
        }
    }
    out
}

#[test]
fn a_walk_gives_a_shape_then_its_members_then_the_next_shape() {
    assert_eq!(seen(tree().walk()), [(1, 0), (2, 1), (3, 2), (4, 1), (5, 0), (6, 1), (7, 0)]);
}

#[test]
fn a_walk_list_by_list_gives_a_list_whole_then_the_members_of_its_shapes_the_last_first() {
    assert_eq!(seen(tree().walk().list_by_list()), [(1, 0), (5, 0), (7, 0), (6, 1), (2, 1), (4, 1), (3, 2)]);
}

#[test]
fn a_walk_of_an_empty_list_gives_nothing() {
    assert_eq!(seen(ShapeList::default().walk()), []);
    assert_eq!(seen(ShapeList::default().walk().list_by_list()), []);
}

#[test]
fn a_walk_visits_the_levels_it_is_given_and_every_level_without_a_bound() {
    let mut chain = shape(300, vec![]);
    for id in (1..300).rev() {
        chain = shape(id, vec![chain]);
    }
    let chain = list(vec![chain]);
    assert_eq!(chain.walk().count(), 300);
    assert_eq!(chain.walk().to_depth(MAX_SHAPE_DEPTH).count(), MAX_SHAPE_DEPTH);
    assert_eq!(seen(chain.walk().to_depth(2)), [(1, 0), (2, 1)]);
    assert_eq!(seen(chain.walk().list_by_list().to_depth(2)), [(1, 0), (2, 1)]);
    assert_eq!(chain.walk().to_depth(0).count(), 0);
}

#[test]
fn both_orders_are_those_of_a_walk_with_a_stack_of_its_own_over_many_trees() {
    for seed in 0..40 {
        let shapes = random_tree(seed * 1_000, 200);
        let mut expected = Vec::new();
        in_order(&shapes, 0, &mut expected);
        assert_eq!(expected.len(), 200, "seed {seed}");
        assert_eq!(seen(shapes.walk()), expected, "seed {seed}");
        assert_eq!(seen(shapes.walk().list_by_list()), by_held_lists(&shapes), "seed {seed}");
        let deepest = expected.iter().map(|(_, depth)| *depth).max().unwrap();
        for levels in 1..=deepest + 1 {
            let held: Vec<(u32, usize)> = expected.iter().copied().filter(|(_, depth)| *depth < levels).collect();
            assert_eq!(seen(shapes.walk().to_depth(levels)), held, "seed {seed}, {levels} levels");
        }
    }
}
