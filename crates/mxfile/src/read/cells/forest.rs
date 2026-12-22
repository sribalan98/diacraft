//! The forest of a page: who is whose parent after the ids are known, and what the walk found.

use super::{CYCLE, Cell, DEEP, NONE, NORMAL, at};

/// The forest of a page: who is whose parent after the ids are known, and what the walk found.
pub(super) struct Forest {
    /// The parent of each cell: its index, or [`NONE`] for the root, the orphans and the cells of cycles (cut).
    parent: Vec<u32>,
    /// How each cell came to be an orphan or moved ([`MISSING`](super::MISSING), [`CYCLE`], [`DEEP`]).
    pub(super) how: Vec<u8>,
    /// The first child of each cell and the next sibling of each cell, in document order, of the parents after the cuts.
    pub(super) first: Vec<u32>,
    next: Vec<u32>,
    /// The level of each cell below its layer (a layer 0), or [`NONE`] for a cell the walk did not reach.
    pub(super) level: Vec<u32>,
    /// The cells reached, each after its parent.
    pub(super) order: Vec<u32>,
}

impl Forest {
    pub(super) fn new(parent: Vec<u32>) -> Forest {
        let n = parent.len();
        Forest { parent, how: vec![NORMAL; n], first: vec![NONE; n], next: vec![NONE; n], level: vec![NONE; n], order: Vec::new() }
    }

    pub(super) fn parent_of(&self, i: usize) -> Option<usize> {
        self.parent.get(i).copied().filter(|p| *p != NONE).map(|p| p as usize)
    }

    /// Cuts every cycle of parents, once: each cell of a cycle loses its parent and is marked [`CYCLE`]. Each cell is on the path of one walk at most, so the work is `n`.
    pub(super) fn cut_cycles(&mut self) {
        let n = self.parent.len();
        let mut state = vec![0u8; n];
        let mut path: Vec<usize> = Vec::new();
        for start in 0..n {
            if state.get(start) != Some(&0) {
                continue;
            }
            path.clear();
            let mut cur = start;
            loop {
                match state.get(cur).copied() {
                    Some(0) => {
                        if let Some(s) = state.get_mut(cur) {
                            *s = 1;
                        }
                        path.push(cur);
                        match self.parent_of(cur) {
                            Some(p) => cur = p,
                            None => break,
                        }
                    }
                    Some(1) => {
                        let from = path.iter().rposition(|m| *m == cur).unwrap_or(0);
                        for &m in path.get(from..).unwrap_or(&[]) {
                            if let Some(p) = self.parent.get_mut(m) {
                                *p = NONE;
                            }
                            if let Some(h) = self.how.get_mut(m) {
                                *h = CYCLE;
                            }
                        }
                        break;
                    }
                    _ => break,
                }
            }
            for &m in &path {
                if let Some(s) = state.get_mut(m) {
                    *s = 2;
                }
            }
        }
    }

    /// The root: of the cells with no parent, the one whose id is `0`, else the first that is neither a vertex nor an edge, else the first.
    pub(super) fn pick_root(&self, cells: &[Cell]) -> Option<usize> {
        let (mut zero, mut plain, mut first) = (None, None, None);
        for (i, c) in cells.iter().enumerate() {
            if self.parent_of(i).is_some() {
                continue;
            }
            first.get_or_insert(i);
            if zero.is_none() && c.id == "0" && !c.renamed {
                zero = Some(i);
            }
            if plain.is_none() && !c.vertex && !c.edge {
                plain = Some(i);
            }
        }
        zero.or(plain).or(first)
    }

    /// The lists of first child and next sibling, in document order, of the parents as they are: one pass from the last cell to the first.
    pub(super) fn link_children(&mut self) {
        for i in (0..self.parent.len()).rev() {
            let Some(p) = self.parent_of(i) else { continue };
            let head = self.first.get(p).copied().unwrap_or(NONE);
            if let Some(n) = self.next.get_mut(i) {
                *n = head;
            }
            if let Some(f) = self.first.get_mut(p) {
                *f = at(i);
            }
        }
    }

    /// The walk from the root down, each cell once, by an explicit stack: the level of each cell below its layer, and the cells whose level passes `cap`, which begin again at level 1
    /// (they are moved to the first layer). The orphans, when there is a layer to take them, are walked from level 1. A cell never reached is left out.
    pub(super) fn walk(&mut self, root: usize, orphans: &[usize], cap: u32) {
        let mut stack: Vec<usize> = Vec::new();
        for &o in orphans {
            if let Some(l) = self.level.get_mut(o) {
                *l = 1;
            }
            stack.push(o);
        }
        if let Some(l) = self.level.get_mut(root) {
            *l = 0;
        }
        stack.push(root);
        while let Some(i) = stack.pop() {
            self.order.push(at(i));
            let level = self.level.get(i).copied().unwrap_or(NONE);
            let mut c = self.first.get(i).copied().unwrap_or(NONE);
            while c != NONE {
                let ci = c as usize;
                let mut l = if i == root { 0 } else { level.saturating_add(1) };
                if l > cap {
                    l = 1;
                    if let Some(h) = self.how.get_mut(ci) {
                        *h = DEEP;
                    }
                }
                if let Some(slot) = self.level.get_mut(ci) {
                    *slot = l;
                }
                stack.push(ci);
                c = self.next.get(ci).copied().unwrap_or(NONE);
            }
        }
    }

    /// Whether the walk reached the cell.
    pub(super) fn reached(&self, i: usize) -> bool {
        self.level.get(i).is_some_and(|l| *l != NONE)
    }

    /// Whether the cell was moved to the first layer: an orphan, a cell of a cycle, or a cell below the cap.
    pub(super) fn moved(&self, i: usize) -> bool {
        self.how.get(i).is_some_and(|h| *h != NORMAL)
    }

    /// The parent of a cell after the moves: the first layer for a moved cell, else the one it names.
    pub(super) fn final_parent(&self, i: usize, layer: Option<usize>) -> Option<usize> {
        if self.moved(i) { layer } else { self.parent_of(i) }
    }
}
