//! The parent of each style, its resolution and its link target, each worked out once (`Resolver::prepare`).

use super::super::typed::{Size, Typed};
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::styling::styles::Found;
use crate::read::styling::styles::Key;
use crate::read::styling::styles::Kind;
use crate::read::styling::styles::MAX_CHAIN;
use crate::read::styling::styles::P;
use crate::read::styling::styles::Resolved;
use crate::read::styling::styles::StyleSet;
use diacraft_sort::SharedSort as _;
use std::collections::{HashMap, HashSet};

/// The parent of each style, its resolution and its link target, each worked out once (`Resolver::prepare`).
#[derive(Default)]
pub(crate) struct Resolver {
    parents: Vec<Option<usize>>,
    resolved: Vec<Option<std::rc::Rc<Resolved>>>,
    /// The first common style along each style's chain: the target of its links.
    links: Vec<Option<Option<usize>>>,
    /// Each style's font size, in inches, once worked out (`font_size`).
    sizes: HashMap<usize, f64>,
}

impl Resolver {
    /// Finds the parent of every style added since the last call, each once.
    pub(crate) fn prepare(&mut self, r: &mut Reader, set: &StyleSet) {
        while self.parents.len() < set.list.len() {
            let at = self.parents.len();
            let parent = set.parent(r, at);
            r.style_step();
            self.parents.push(parent);
            self.resolved.push(None);
            self.links.push(None);
        }
    }

    /// The parent of the style at `at`, as [`Resolver::prepare`] found it.
    pub(crate) fn parent_of(&self, at: usize) -> Option<usize> {
        self.parent(at)
    }

    fn parent(&self, at: usize) -> Option<usize> {
        self.parents.get(at).copied().flatten()
    }

    /// What the chain of the style at `at` gives each property. Each style's is built once, from its own properties and its parent's, so a
    /// long chain costs its length once and not once for each style in it; a value further than [`MAX_CHAIN`] - 1 steps away is dropped.
    /// A cycle ends at the style where the walk would come round again, with a warning.
    pub(crate) fn resolved(&mut self, r: &mut Reader, set: &StyleSet, at: usize) -> Result<std::rc::Rc<Resolved>, OdgError> {
        if let Some(Some(done)) = self.resolved.get(at) {
            return Ok(std::rc::Rc::clone(done));
        }
        // The styles up the chain whose resolution is not yet known, nearest first.
        let mut todo = vec![at];
        let mut seen: HashSet<usize> = HashSet::from([at]);
        let mut base: Option<std::rc::Rc<Resolved>> = None;
        let mut here = at;
        // A walk visits each style once at most: the seen set ends it at a cycle, and this bound ends it whatever the set says.
        let mut steps = 0usize;
        while let Some(parent) = self.parent(here) {
            r.style_step();
            steps += 1;
            if steps > self.parents.len() {
                break;
            }
            if let Some(Some(done)) = self.resolved.get(parent) {
                base = Some(std::rc::Rc::clone(done));
                break;
            }
            if !seen.insert(parent) {
                r.warn("style_cycle", || "the parents of some styles go round in a circle; the chain ends where it would repeat".to_owned());
                break;
            }
            todo.push(parent);
            here = parent;
        }
        let mut made = base;
        for &style in todo.iter().rev() {
            let resolution = build(set, style, made.as_deref());
            r.take_items(resolution.len())?;
            r.holds_for_later(resolution.len());
            let rc = std::rc::Rc::new(resolution);
            if let Some(slot) = self.resolved.get_mut(style) {
                *slot = Some(std::rc::Rc::clone(&rc));
            }
            made = Some(rc);
        }
        // `todo` holds `at`, so the loop made its resolution.
        Ok(made.unwrap_or_default())
    }

    /// The first common style along the chain of the style at `at` (itself when it is common), within [`MAX_CHAIN`] steps: the target of
    /// a shape's links. `None` when the chain holds none, and the links then name the root.
    pub(crate) fn link(&mut self, r: &mut Reader, set: &StyleSet, at: usize) -> Option<usize> {
        if let Some(Some(done)) = self.links.get(at) {
            return *done;
        }
        let mut here = at;
        let mut seen: HashSet<usize> = HashSet::new();
        let mut found = None;
        for _ in 0..MAX_CHAIN {
            r.style_step();
            if !seen.insert(here) {
                break;
            }
            if set.get(here).is_some_and(|s| s.common) {
                found = Some(here);
                break;
            }
            match self.parent(here) {
                Some(next) => here = next,
                None => break,
            }
        }
        if let Some(slot) = self.links.get_mut(at) {
            *slot = Some(found);
        }
        found
    }

    /// The font size the style at `at` gives its text, in inches: its own `fo:font-size` as a length, or a percentage of its
    /// parent's size, or its parent's when it sets none, within [`MAX_CHAIN`] steps; past the chain, `base`.
    pub(crate) fn font_size(&mut self, r: &mut Reader, set: &StyleSet, at: usize, base: f64) -> f64 {
        if let Some(size) = self.sizes.get(&at) {
            return *size;
        }
        // Walk up to the first style that sets a length, or to the end, then come back multiplying.
        let mut factors = Vec::new();
        let mut size = base;
        let mut here = Some(at);
        let mut seen: HashSet<usize> = HashSet::new();
        while let Some(style) = here {
            r.style_step();
            if factors.len() >= MAX_CHAIN || !seen.insert(style) {
                break;
            }
            if let Some(known) = self.sizes.get(&style) {
                size = *known;
                break;
            }
            match set.get(style).and_then(|s| s.own_prop(Kind::Text, P::FontSize)).map(|prop| prop.typed) {
                Some(Typed::Size(Size::Length(l))) => {
                    size = l.inches;
                    break;
                }
                Some(Typed::Size(Size::Percent(p))) => factors.push(p / 100.0),
                _ => factors.push(1.0),
            }
            here = self.parent(style);
        }
        for factor in factors.iter().rev() {
            size *= factor;
        }
        if size.is_finite() {
            self.sizes.insert(at, size);
            size
        } else {
            base
        }
    }
}

/// The resolution of `style` from its own properties and its parent's resolution `base`.
fn build(set: &StyleSet, style: usize, base: Option<&Resolved>) -> Resolved {
    let mut entries: Vec<(Key, Found)> = Vec::new();
    let mut tabs = None;
    if let Some(s) = set.get(style) {
        for kind in [Kind::Graphic, Kind::Paragraph, Kind::Text] {
            for (p, _) in s.props(kind) {
                entries.push(((kind, *p), Found { style, depth: 0 }));
            }
        }
        if s.tabs.is_some() {
            tabs = Some(Found { style, depth: 0 });
        }
    }
    entries.shared_sort_by_key(|e| e.0);
    entries.dedup_by(|a, b| a.0 == b.0);
    if let Some(base) = base {
        let deeper = |f: Found| (f.depth + 1 < MAX_CHAIN).then_some(Found { style: f.style, depth: f.depth + 1 });
        let own = entries.len();
        for (key, found) in &base.entries {
            if let Some(found) = deeper(*found)
                && entries.get(..own).is_some_and(|mine| mine.binary_search_by(|(k, _)| k.cmp(key)).is_err())
            {
                entries.push((*key, found));
            }
        }
        entries.shared_sort_by_key(|e| e.0);
        if tabs.is_none() {
            tabs = base.tabs.and_then(deeper);
        }
    }
    Resolved { entries, tabs }
}
