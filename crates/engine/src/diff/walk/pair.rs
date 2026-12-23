//! The phases in which the shapes of two lists are paired for a comparison.

use std::collections::{HashMap, VecDeque};

use diacraft_doc::ShapeList;

use super::{Node, PageCx, longest_increasing, unique_of};
use crate::check::meter::Stop;
use crate::diff::Walk;

impl<'d> Walk<'d> {
    /// This drawing's list, in its order; then the shapes only the other drawing holds, in its order.
    pub(super) fn ordered_nodes(
        &self,
        olds: &[usize],
        news: &[usize],
        o2n: &[Option<usize>],
        n2o: &[Option<usize>],
        cx: &mut PageCx<'d>,
        mut node_of: impl FnMut(Option<usize>, Option<usize>, &mut PageCx<'d>) -> Result<Node<'d>, Stop>,
    ) -> Result<Vec<Node<'d>>, Stop> {
        let mut nodes = Vec::new();
        let (this_live, other_live, this_to_other, other_to_this) =
            if self.req.this_is_newer { (news, olds, n2o, o2n) } else { (olds, news, o2n, n2o) };
        for t in this_live {
            let partner = this_to_other.get(*t).copied().flatten();
            let (o, n) = if self.req.this_is_newer { (partner, Some(*t)) } else { (Some(*t), partner) };
            nodes.push(node_of(o, n, cx)?);
        }
        for x in other_live {
            if other_to_this.get(*x).copied().flatten().is_none() {
                let (o, n) = if self.req.this_is_newer { (Some(*x), None) } else { (None, Some(*x)) };
                nodes.push(node_of(o, n, cx)?);
            }
        }
        Ok(nodes)
    }
}

/// Gives one shape of each list the other as its partner.
fn link(o: usize, n: usize, o2n: &mut [Option<usize>], n2o: &mut [Option<usize>]) {
    if let Some(slot) = o2n.get_mut(o) {
        *slot = Some(n);
    }
    if let Some(slot) = n2o.get_mut(n) {
        *slot = Some(o);
    }
}

/// By `ID`: the n-th shape of one `ID` against the n-th of the other; two shapes that carry different `UniqueID`s are two shapes that were given one number.
pub(super) fn pair_by_id(old: &ShapeList, new: &ShapeList, olds: &[usize], news: &[usize], o2n: &mut [Option<usize>], n2o: &mut [Option<usize>]) {
    let mut by_id: HashMap<u32, VecDeque<usize>> = HashMap::new();
    for n in news {
        if let Some(shape) = new.get(*n) {
            by_id.entry(shape.id).or_default().push_back(*n);
        }
    }
    for o in olds {
        let Some(shape) = old.get(*o) else { continue };
        let Some(queue) = by_id.get_mut(&shape.id) else { continue };
        let Some(front) = queue.front().copied() else { continue };
        let conflict = match (unique_of(shape), new.get(front).and_then(|s| unique_of(s))) {
            (Some(a), Some(b)) => a != b,
            _ => false,
        };
        if !conflict {
            queue.pop_front();
            link(*o, front, o2n, n2o);
        }
    }
}

/// By `UniqueID`.
pub(super) fn pair_by_unique<'d>(
    old: &'d ShapeList,
    new: &'d ShapeList,
    olds: &[usize],
    news: &[usize],
    o2n: &mut [Option<usize>],
    n2o: &mut [Option<usize>],
) {
    let mut by_unique: HashMap<&'d str, VecDeque<usize>> = HashMap::new();
    let left_new: Vec<usize> = news.iter().copied().filter(|n| n2o.get(*n).copied().flatten().is_none()).collect();
    for n in left_new {
        if let Some(unique) = new.get(n).and_then(|s| unique_of(s)) {
            by_unique.entry(unique).or_default().push_back(n);
        }
    }
    let left_old: Vec<usize> = olds.iter().copied().filter(|o| o2n.get(*o).copied().flatten().is_none()).collect();
    for o in left_old {
        if let Some(n) = old.get(o).and_then(|s| unique_of(s)).and_then(|u| by_unique.get_mut(u)).and_then(VecDeque::pop_front) {
            link(o, n, o2n, n2o);
        }
    }
}

/// The order of the paired: the shapes that are not in the longest run that keeps the order were put elsewhere in the stack.
pub(super) fn moved_pairs(olds: &[usize], o2n: &[Option<usize>]) -> HashMap<usize, (usize, usize)> {
    let paired: Vec<(usize, usize)> = olds.iter().filter_map(|o| o2n.get(*o).copied().flatten().map(|n| (*o, n))).collect();
    let mut by_new: Vec<usize> = paired.iter().map(|(_, n)| *n).collect();
    by_new.sort_unstable();
    let ranks: Vec<usize> = paired.iter().map(|(_, n)| by_new.partition_point(|x| x < n)).collect();
    let keep = longest_increasing(&ranks);
    let mut moved: HashMap<usize, (usize, usize)> = HashMap::new();
    for (rank_old, (((o, _), kept), rank_new)) in paired.iter().zip(keep).zip(ranks.iter()).enumerate() {
        if !kept {
            moved.insert(*o, (rank_old, *rank_new));
        }
    }
    moved
}
