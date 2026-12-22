//! The columns of a pool DiaCraft lays out: how far each step is from where its process starts.

/// How a step stands in the walk.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Seen {
    Not,
    /// On the way from where the walk started to where it is.
    Open,
    Done,
}

/// For `count` steps and the `flows` between them, the length of the longest chain of flows that reaches each from a step that no flow enters.
///
/// A flow that closes a cycle is left out of the count. Which one does is found by a depth-first walk from the steps no flow enters, in their order, and then from any not yet reached. The
/// walk looks at each step and each flow once.
pub(crate) fn ranks(count: usize, flows: &[(usize, usize)]) -> Vec<usize> {
    let mut leaving: Vec<Vec<usize>> = vec![Vec::new(); count];
    let mut is_entered = vec![false; count];
    for (from, to) in flows {
        if let (Some(leaving), Some(entered)) = (leaving.get_mut(*from), is_entered.get_mut(*to)) {
            leaving.push(*to);
            *entered = true;
        }
    }
    let mut seen = vec![Seen::Not; count];
    // The steps in the order the walk leaves them, each after every step it leads to, and the flows that close no cycle.
    let mut left: Vec<usize> = Vec::with_capacity(count);
    let mut kept: Vec<Vec<usize>> = vec![Vec::new(); count];
    let starts = (0..count).filter(|at| is_entered.get(*at) == Some(&false)).chain(0..count);
    for start in starts {
        if seen.get(start) != Some(&Seen::Not) {
            continue;
        }
        set(&mut seen, start, Seen::Open);
        let mut way = vec![(start, 0_usize)];
        while let Some((at, next)) = way.last_mut() {
            let here = *at;
            let Some(to) = leaving.get(here).and_then(|leaving| leaving.get(*next)).copied() else {
                set(&mut seen, here, Seen::Done);
                left.push(here);
                way.pop();
                continue;
            };
            *next = next.saturating_add(1);
            let state = seen.get(to).copied();
            if state == Some(Seen::Open) {
                continue;
            }
            if let Some(kept) = kept.get_mut(here) {
                kept.push(to);
            }
            if state == Some(Seen::Not) {
                set(&mut seen, to, Seen::Open);
                way.push((to, 0));
            }
        }
    }
    let mut ranks = vec![0_usize; count];
    for here in left.into_iter().rev() {
        let next = ranks.get(here).map_or(0, |rank| rank.saturating_add(1));
        for to in kept.get(here).into_iter().flatten() {
            if let Some(rank) = ranks.get_mut(*to) {
                *rank = next.max(*rank);
            }
        }
    }
    ranks
}

fn set(seen: &mut [Seen], at: usize, state: Seen) {
    if let Some(slot) = seen.get_mut(at) {
        *slot = state;
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/bpmn/src/rank/tests.rs"]
mod tests;
