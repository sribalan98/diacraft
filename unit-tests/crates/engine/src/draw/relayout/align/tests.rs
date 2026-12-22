//! Unit tests of Auto Align: the rule of a pair, the order of the walk, the shapes that go along, the look for a covered shape, and what a hostile page costs (counted, not timed).

use diacraft_doc::{Connect, Document, Shape, splitmix64};

use super::super::hostile::{doc_of, glue, line, plain};
use super::super::scope::{Piece, read_alignment};
use super::super::turn::{Rect, overlap};
use super::Below;
use super::pair::{Lie, Link, far_of, lie_of, links_of};
use super::spots::{MAX_LOOKS, Spots};
use super::stack::{Along, stacks};
use super::walk::{Step, walk};
use crate::draw::move_lock::MoveLock;

/// A square of 1 with its middle at (`x`, `y`).
fn square(x: f64, y: f64) -> Rect {
    (x - 0.5, y - 0.5, x + 0.5, y + 0.5)
}

#[test]
fn a_pair_is_almost_aligned_when_its_boxes_are_apart_along_one_axis_and_overlap_along_the_other() {
    let parent = square(0.0, 0.0);
    for (x, y, want) in [
        (2.0, 0.0, Lie::Level),
        (2.0, 0.99, Lie::Level),
        (-2.0, -0.99, Lie::Level),
        (2.0, 1.0, Lie::Slanted),
        (2.0, 1.05, Lie::Slanted),
        (0.4, 3.0, Lie::Upright),
        (-0.99, -3.0, Lie::Upright),
        // Boxes that touch are apart.
        (1.0, 0.3, Lie::Level),
        (0.3, -1.0, Lie::Upright),
        (1.0, 1.0, Lie::Slanted),
        // One on the other: neither way.
        (0.5, 0.5, Lie::Slanted),
    ] {
        assert_eq!(lie_of(parent, square(x, y)), want, "at ({x}, {y})");
    }
}

#[test]
fn a_link_is_far_when_its_gap_is_more_than_four_spacings_along_the_link_and_a_gap_on_the_line_is_near() {
    // Spacing 0.375 across and 0.5 up and down: the line is 1.5 across and 2.0 up and down.
    let spacing = (0.375, 0.5);
    let parent = square(0.0, 0.0);
    for (x, y, lie, far) in [
        (2.5, 0.0, Lie::Level, false),
        (2.5 + 1.0e-10, 0.0, Lie::Level, false),
        (2.6, 0.3, Lie::Level, true),
        (-2.6, -0.3, Lie::Level, true),
        (0.3, 2.9, Lie::Upright, false),
        (0.3, 3.0, Lie::Upright, false),
        (0.3, -3.1, Lie::Upright, true),
        // A slanted link is never far: it keeps its offset anyway.
        (5.0, 5.0, Lie::Slanted, false),
    ] {
        assert_eq!(lie_of(parent, square(x, y)), lie, "at ({x}, {y})");
        assert_eq!(far_of(lie, parent, square(x, y), spacing), far, "at ({x}, {y})");
    }
}

/// Links between shapes, the boxes saying how each pair lies.
fn links(boxes: &[Rect], pairs: &[(usize, usize)]) -> Vec<Link> {
    pairs.iter().map(|&(from, to)| Link { from, to, lie: lie_of(boxes[from], boxes[to]), far: false }).collect()
}

fn order(steps: &[Step]) -> Vec<(usize, Option<usize>)> {
    steps.iter().map(|s| (s.shape, s.by)).collect()
}

#[test]
fn the_walk_follows_straight_links_first_the_nearest_to_the_start_first_and_a_slanted_one_last() {
    // 0 leads to 1 on a slant (drawn first) and to 2 straight; 2 leads straight to 3, and 3 straight to 1: the slant is not needed.
    let boxes = [square(0.0, 0.0), square(4.0, 3.0), square(2.0, 0.0), square(2.0, 3.0)];
    let k = links(&boxes, &[(0, 1), (0, 2), (2, 3), (3, 1)]);
    assert_eq!(order(&walk(boxes.len(), &k)), [(0, None), (2, Some(1)), (3, Some(2)), (1, Some(3))]);
    // Two straight ways to 3: the one through fewer links is taken though it is drawn last, and of two as near the first drawn.
    let boxes = [square(0.0, 0.0), square(2.0, 0.0), square(4.0, 0.0), square(6.0, 0.0)];
    let k = links(&boxes, &[(0, 1), (1, 2), (2, 3), (1, 3), (1, 3)]);
    assert_eq!(order(&walk(boxes.len(), &k)), [(0, None), (1, Some(0)), (2, Some(1)), (3, Some(3))]);
    // A shape only a slanted link leads to is reached by it, and the straight links below it go on from there.
    let boxes = [square(0.0, 0.0), square(4.0, 3.0), square(6.0, 3.0), square(0.0, -2.0)];
    let k = links(&boxes, &[(0, 1), (1, 2), (0, 3)]);
    assert_eq!(order(&walk(boxes.len(), &k)), [(0, None), (3, Some(2)), (1, Some(0)), (2, Some(1))]);
}

#[test]
fn a_loop_starts_where_its_last_drawn_connector_begins_and_a_tail_above_it_does_not_take_its_place() {
    // A loop of four, closed last from the second shape (the topmost, and the leftmost of the two highest): it starts at the second.
    let boxes = [square(0.0, 0.0), square(0.0, 2.0), square(2.0, 2.0), square(2.0, 0.0)];
    let k = links(&boxes, &[(0, 3), (3, 2), (2, 1), (1, 0)]);
    assert_eq!(walk(boxes.len(), &k)[0], Step { shape: 1, by: None });
    // Closed last from the third shape, as high as the second and to its right: it starts there, though the second is the leftmost of the two.
    let k = links(&boxes, &[(1, 0), (0, 3), (3, 2), (2, 1)]);
    assert_eq!(walk(boxes.len(), &k)[0], Step { shape: 2, by: None });
    // Closed last from the lowest shape: it starts there.
    let k = links(&boxes, &[(3, 2), (2, 1), (1, 0), (0, 3)]);
    assert_eq!(walk(boxes.len(), &k)[0], Step { shape: 0, by: None });
    // A shape the loop leads out to, over all of it, is below the loop; a shape that leads into a loop is its start.
    let boxes = [square(0.0, 5.0), square(0.0, 2.0), square(2.0, 2.0), square(2.0, 0.0)];
    let k = links(&boxes, &[(1, 2), (2, 3), (3, 1), (3, 0)]);
    let steps = walk(boxes.len(), &k);
    assert_eq!(steps.iter().filter(|s| s.by.is_none()).map(|s| s.shape).collect::<Vec<_>>(), [3]);
    let k = links(&boxes, &[(1, 2), (2, 3), (3, 1), (0, 3)]);
    let steps = walk(boxes.len(), &k);
    assert_eq!(steps.iter().filter(|s| s.by.is_none()).map(|s| s.shape).collect::<Vec<_>>(), [0]);
}

/// What the stacks of the page of `shapes`, joined by `pairs` (the numbers of the shapes), give each shape, by its number less one: the number of the leader, whether the stack is a column,
/// and the number of the child next to it on the way to the leader.
fn lines_of(shapes: Vec<Shape>, pairs: &[(u32, u32)]) -> Vec<Option<(u32, bool, u32)>> {
    let doc = joined(shapes, pairs.iter().copied());
    let read = read_alignment(&doc, 1, None).unwrap();
    let pieces: Vec<&Piece> = read.pieces().collect();
    let links = links_of(&read, None);
    let steps = walk(pieces.len(), &links);
    let lines = stacks(&pieces, &links, &steps);
    lines.into_iter().map(|line| line.map(|Along { leader, column, toward }| (pieces[leader].id, column, pieces[toward].id))).collect()
}

#[test]
fn the_children_of_one_parent_in_a_column_take_the_line_of_the_one_on_a_straight_link() {
    // The squares: the third is beside the parent and the others are on a slant, 2.4 and 2.5 away along the row and a little over a unit up and down.
    let at = [(2.0, 6.0), (4.4, 7.7), (4.6, 6.1), (4.5, 4.4)];
    let shapes = |at: &[(f64, f64)]| (1..).zip(at).map(|(id, &(x, y))| plain(id, x, y)).collect::<Vec<_>>();
    let want = [None, Some((3, true, 3)), None, Some((3, true, 3))];
    assert_eq!(lines_of(shapes(&at), &[(1, 2), (1, 3), (1, 4)]), want);
    // The same drawn in another order: the leader is the same.
    assert_eq!(lines_of(shapes(&at), &[(1, 4), (1, 3), (1, 2)]), want);
    // Three beside the parent, all on straight links: the one nearest its middle line leads.
    let at = [(2.0, 6.0), (4.4, 6.9), (4.6, 6.2), (4.5, 5.4)];
    assert_eq!(lines_of(shapes(&at), &[(1, 2), (1, 3), (1, 4)]), want);
    // With none beside the parent the child whose middle is nearest its middle line leads: the third here, 1.1 below it.
    let at = [(2.0, 6.0), (4.4, 7.6), (4.6, 4.9), (4.5, 8.0)];
    assert_eq!(lines_of(shapes(&at), &[(1, 2), (1, 3), (1, 4)]), [None, Some((3, true, 3)), None, Some((3, true, 2))]);
}

#[test]
fn each_child_of_a_stack_is_counted_from_the_one_between_it_and_the_leader() {
    // The leader in the middle of five: two above it and one below, each of the two above counted from the one before it.
    let at = [(0.5, 6.0), (4.6, 6.1), (4.5, 7.7), (4.4, 9.4), (4.5, 4.4)];
    let shapes: Vec<Shape> = (1..).zip(at).map(|(id, (x, y))| plain(id, x, y)).collect();
    let lines = lines_of(shapes, &[(1, 2), (1, 3), (1, 4), (1, 5)]);
    assert_eq!(lines, [None, None, Some((2, true, 2)), Some((2, true, 3)), Some((2, true, 2))]);
}

#[test]
fn a_row_over_the_parent_takes_the_height_of_its_straight_child() {
    let at = [(5.0, 2.0), (3.0, 4.4), (5.2, 4.3), (6.8, 4.1)];
    let shapes: Vec<Shape> = (1..).zip(at).map(|(id, (x, y))| plain(id, x, y)).collect();
    assert_eq!(lines_of(shapes, &[(1, 2), (1, 3), (1, 4)]), [None, Some((3, false, 3)), None, Some((3, false, 3))]);
}

#[test]
fn children_that_do_not_overlap_across_the_links_one_child_and_a_child_on_its_parent_make_no_stack() {
    let plain_all = |at: &[(f64, f64)]| (1..).zip(at).map(|(id, &(x, y))| plain(id, x, y)).collect::<Vec<_>>();
    // Side by side along the row: no column.
    assert_eq!(lines_of(plain_all(&[(2.0, 6.0), (4.0, 7.7), (6.0, 4.4)]), &[(1, 2), (1, 3)]), [None, None, None]);
    // One child only, and a child lying on its parent.
    assert_eq!(lines_of(plain_all(&[(2.0, 6.0), (4.0, 6.4)]), &[(1, 2)]), [None, None]);
    assert_eq!(lines_of(plain_all(&[(2.0, 6.0), (2.3, 6.4), (4.0, 7.7)]), &[(1, 2), (1, 3)]), [None, None, None]);
}

#[test]
fn each_side_of_a_parent_has_its_own_stack_and_only_the_children_the_walk_took_from_it_count() {
    let at = [(5.0, 5.0), (8.0, 5.3), (8.2, 3.0), (2.0, 5.1), (2.2, 7.0), (8.1, 8.0)];
    let shapes: Vec<Shape> = (1..).zip(at).map(|(id, (x, y))| plain(id, x, y)).collect();
    // Shape 6 is reached from shape 2 along a straight link before the slanted one from shape 1, so it is a child of 2 and not in a stack of 1.
    let lines = lines_of(shapes, &[(1, 2), (1, 3), (1, 4), (1, 5), (2, 6), (1, 6)]);
    assert_eq!(lines, [None, None, Some((2, true, 2)), None, Some((4, true, 4)), None]);
}

/// A stream of numbers below `n`, the same for the same seed.
fn stream(seed: u64) -> impl FnMut(usize) -> usize {
    let mut at = seed;
    move |n| {
        at = at.wrapping_add(1);
        usize::try_from(splitmix64(at) >> 33).unwrap() % n
    }
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the generator's small counts up to 200 are exact in f64")]
fn every_shape_is_walked_once_after_its_parent_and_the_starts_are_those_no_shape_outside_their_loop_leads_to() {
    // Against a table of what leads to what, on small random diagrams full of loops.
    for seed in 0..400_u64 {
        let mut pick = stream(seed * 1_000);
        let n = 1 + pick(7);
        let boxes: Vec<Rect> = (0..n).map(|_| square(pick(5) as f64 * 1.5, pick(5) as f64 * 1.5)).collect();
        let pairs: Vec<(usize, usize)> = (0..pick(10)).map(|_| (pick(n), pick(n))).filter(|(a, b)| a != b).collect();
        let k = links(&boxes, &pairs);
        let steps = walk(boxes.len(), &k);
        let mut leads = vec![vec![false; n]; n];
        (0..n).for_each(|i| leads[i][i] = true);
        pairs.iter().for_each(|&(a, b)| leads[a][b] = true);
        for m in 0..n {
            for a in 0..n {
                for b in 0..n {
                    leads[a][b] |= leads[a][m] && leads[m][b];
                }
            }
        }
        let mut walked: Vec<usize> = steps.iter().map(|s| s.shape).collect();
        for (i, step) in steps.iter().enumerate() {
            if let Some(by) = step.by {
                assert_eq!(k[by].to, step.shape, "seed {seed}");
                assert!(walked[..i].contains(&k[by].from), "seed {seed}: a shape is placed before its parent");
            }
        }
        walked.sort_unstable();
        assert_eq!(walked, (0..n).collect::<Vec<_>>(), "seed {seed}: each shape once");
        // A loop starts where the connector drawn last inside it begins; a shape that no loop holds, where it is.
        let first = |ring: &[usize]| match pairs.iter().rposition(|(a, b)| ring.contains(a) && ring.contains(b)) {
            Some(last) => pairs[last].0,
            None => ring[0],
        };
        let mut want: Vec<usize> = (0..n)
            .filter(|&i| (0..n).all(|j| !leads[j][i] || leads[i][j]))
            .map(|i| first(&(0..n).filter(|&j| leads[i][j] && leads[j][i]).collect::<Vec<_>>()))
            .collect();
        want.sort_unstable();
        want.dedup();
        let mut have: Vec<usize> = steps.iter().filter(|s| s.by.is_none()).map(|s| s.shape).collect();
        have.sort_unstable();
        assert_eq!(have, want, "seed {seed}: {pairs:?}");
        // What goes along with what, against the chain of parents.
        let stops: Vec<MoveLock> = (0..n).map(|_| MoveLock { x: pick(6) == 0, y: false }).collect();
        let below = Below::new(&steps, &k, &stops);
        for a in 0..n {
            for b in 0..n {
                let mut at = b;
                let mut goes = false;
                while !stops[at].any()
                    && let Some(by) = steps.iter().find(|s| s.shape == at).and_then(|s| s.by)
                {
                    at = k[by].from;
                    if at == a {
                        goes = true;
                        break;
                    }
                }
                assert_eq!(below.follows(a, b), goes, "seed {seed}: {b} with {a}");
            }
        }
    }
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the generator's small counts up to 200 are exact in f64")]
fn a_look_near_a_place_finds_what_a_look_at_every_box_finds() {
    for seed in 0..60_u64 {
        let mut pick = stream(7_000 + seed * 1_000);
        let mut some_box = || {
            let (x, y) = (pick(200) as f64 / 10.0 - 10.0, pick(200) as f64 / 10.0 - 10.0);
            // Now and then a box over the whole page, and one of no width.
            let (w, h) = if pick(9) == 0 { (30.0, 12.0) } else { (pick(20) as f64 / 10.0, pick(20) as f64 / 10.0) };
            (x, y, x + w, y + h)
        };
        let was: Vec<Rect> = (0..40).map(|_| some_box()).collect();
        let mut now = was.clone();
        let mut spots = Spots::new(was.clone());
        for i in 0..40 {
            let to = some_box();
            let with = |k: usize| k.is_multiple_of(5);
            let want = (0..40).any(|k| k != i && overlap(to, now[k]) && !overlap(was[i], was[k]) && !with(k));
            assert_eq!(spots.comes_to_lie(i, to, with), want, "seed {seed}, box {i} to {to:?}");
            spots.go(i, to);
            now[i] = to;
        }
    }
}

#[test]
fn a_pile_of_boxes_is_looked_at_no_further_than_the_limit() {
    // 3,000 boxes on one spot and a question about each: nine million pairs. The answers past the limit are no.
    let mut spots = Spots::new(vec![square(0.0, 0.0); 3_000]);
    for i in 0..3_000 {
        assert!(!spots.comes_to_lie(i, square(0.1, 0.0), |_| false), "they lay on one another before");
    }
    assert_eq!(spots.looks, MAX_LOOKS);
    // Boxes at places that are no squares of a grid are looked at one by one, within the same limit.
    let mut spots = Spots::new(vec![(1.0e300, 0.0, 2.0e300, 1.0e-300), square(0.0, 0.0), square(3.0, 0.0)]);
    assert!(spots.comes_to_lie(1, square(2.5, 0.0), |_| false));
    assert!(spots.comes_to_lie(1, (-1.0e300, -1.0, 1.0e300, 1.0), |_| false));
}

/// A page of `shapes` joined by `pairs` (the numbers of shapes), the connectors after them.
pub(super) fn joined(mut shapes: Vec<Shape>, pairs: impl IntoIterator<Item = (u32, u32)>) -> Document {
    let first = u32::try_from(shapes.len()).unwrap() + 1;
    let mut rows: Vec<Connect> = Vec::new();
    for (id, (from, to)) in (first..).zip(pairs) {
        shapes.push(line(id));
        rows.push(glue(id, "BeginX", from));
        rows.push(glue(id, "EndX", to));
    }
    doc_of(shapes, rows)
}
