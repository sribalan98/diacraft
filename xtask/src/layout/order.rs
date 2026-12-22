//! The order of the items of a file: the section each belongs to, the items out of place, and the order the fixer gives them.

use std::ops::Range;

use crate::layout::items::{Item, Kind, Refusal, Scan};

/// Whether `mod` declarations come before `use` lines: they do, as the table of contents of a file.
pub const MOD_BEFORE_USE: bool = true;

/// Where an item sorts: its section, its group inside the section, then the place of the type an `impl` is for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Key {
    pub section: u8,
    pub group: u8,
    pub type_at: usize,
}

/// An item that comes after one that section 3 puts later.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Break {
    /// The item out of place.
    pub item: usize,
    /// The item before it that belongs after it.
    pub after: usize,
}

/// Items that move together: a ranked item with the macro calls that follow it.
struct Unit {
    key: Key,
    members: Vec<usize>,
}

/// The section of an item. A macro call, an extern block and an inline module (but a test one) keep their place and have none.
pub fn section(item: &Item) -> Option<u8> {
    let (mods, uses) = if MOD_BEFORE_USE { (1, 2) } else { (2, 1) };
    match item.kind {
        Kind::Preamble => Some(0),
        Kind::Mod => Some(mods),
        Kind::Use => Some(uses),
        Kind::MacroRules => Some(3),
        Kind::Const => Some(4),
        Kind::Type => Some(5),
        Kind::Alias => Some(6),
        Kind::Impl => Some(7),
        Kind::Fn => Some(8),
        Kind::TestMod => Some(9),
        Kind::InlineMod if item.test => Some(9),
        Kind::InlineMod | Kind::Foreign | Kind::MacroCall => None,
    }
}

/// The sort key of each item, `None` for one that keeps its place. In a section, `pub mod` and `pub use` come first, then inherent
/// `impl`s before trait ones, each in the order of the types of the file.
pub fn keys(items: &[Item]) -> Vec<Option<Key>> {
    let types: Vec<&str> = items.iter().filter(|i| i.kind == Kind::Type).map(|i| i.name.as_str()).collect();
    items
        .iter()
        .map(|item| {
            let section = section(item)?;
            let group = match item.kind {
                Kind::Mod | Kind::Use => u8::from(!item.public),
                Kind::Impl => u8::from(item.trait_impl),
                _ => 0,
            };
            let type_at = match item.kind {
                Kind::Impl => item.self_type.as_deref().and_then(|name| types.iter().position(|t| *t == name)).unwrap_or(usize::MAX),
                _ => 0,
            };
            Some(Key { section, group, type_at })
        })
        .collect()
}

/// Keys that tell the sections apart and nothing else (a type alias with the types, no `pub` or `impl` groups), to count what is out
/// of place by section alone.
pub fn section_keys(items: &[Item]) -> Vec<Option<Key>> {
    items
        .iter()
        .map(|item| {
            let section = match item.kind {
                Kind::Alias => Some(5),
                Kind::InlineMod => None,
                _ => section(item),
            };
            section.map(|section| Key { section, group: 0, type_at: 0 })
        })
        .collect()
}

/// The items out of place, in the order of `keys`.
pub fn breaks(keys: &[Option<Key>]) -> Vec<Break> {
    let mut found = Vec::new();
    let mut latest: Option<(Key, usize)> = None;
    for (item, key) in keys.iter().enumerate() {
        let Some(key) = key else { continue };
        match latest {
            Some((max, after)) if *key < max => found.push(Break { item, after }),
            _ => latest = Some((*key, item)),
        }
    }
    found
}

fn in_word(b: &u8) -> bool {
    b.is_ascii_alphanumeric() || *b == b'_' || *b >= 0x80
}

/// The words of the code of `item` in `mask`, each with the byte that follows it past white space.
fn words<'a>(mask: &'a [u8], item: &Item) -> impl Iterator<Item = (&'a [u8], u8)> {
    let code = mask.get(item.code.clone()).unwrap_or_default();
    let mut at = 0;
    std::iter::from_fn(move || {
        let start = at + code.get(at..)?.iter().position(in_word)?;
        let end = start + code.get(start..)?.iter().take_while(|b| in_word(b)).count();
        at = end;
        let follows = code.get(end..).and_then(|rest| rest.iter().find(|b| !b.is_ascii_whitespace())).copied().unwrap_or(0);
        Some((code.get(start..end)?, follows))
    })
}

/// Whether `item` may call the macro `name`: a module under it sees every macro before it, a `use` may import one by name.
fn may_call(mask: &[u8], item: &Item, name: &str) -> bool {
    match item.kind {
        Kind::Mod | Kind::TestMod | Kind::InlineMod => true,
        Kind::Use => words(mask, item).any(|(word, _)| word == name.as_bytes()),
        _ => words(mask, item).any(|(word, follows)| word == name.as_bytes() && follows == b'!'),
    }
}

/// Refuses what no order keeps: two macros of one name, and a macro called before its definition, whose move would change what it
/// calls.
fn hazards(scan: &Scan) -> Result<(), Refusal> {
    let macros: Vec<(usize, &Item)> = scan.items.iter().enumerate().filter(|(_, i)| i.kind == Kind::MacroRules).collect();
    for (n, &(at, this)) in macros.iter().enumerate() {
        if let Some(&(_, other)) = macros.iter().skip(n + 1).find(|(_, i)| i.name == this.name && !(i.gated && this.gated)) {
            return Err(Refusal { line: other.line, why: format!("`macro_rules! {}` is defined twice", this.name) });
        }
        let earlier = scan.items.iter().take(at).filter(|i| !matches!(i.kind, Kind::Mod | Kind::TestMod | Kind::InlineMod | Kind::Use));
        if let Some(user) =
            earlier.filter(|i| section(i).is_none_or(|s| s > 3)).find(|i| i.kind != Kind::MacroRules && may_call(&scan.mask, i, &this.name))
        {
            return Err(Refusal { line: user.line, why: format!("`{}!` is used before its `macro_rules!` at line {}", this.name, this.line) });
        }
    }
    Ok(())
}

/// Whether the unit `later`, which follows `earlier` in the source, must stay after it.
fn must_follow(scan: &Scan, earlier: &Unit, later: &Unit) -> bool {
    let item = |i: &usize| scan.items.get(*i);
    earlier.members.iter().filter_map(item).any(|first| {
        first.macro_use
            || (first.kind == Kind::MacroRules && later.members.iter().filter_map(item).any(|second| may_call(&scan.mask, second, &first.name)))
    })
}

/// The units of the items of `range`: each ranked item with the unranked ones that follow it; unranked items at the start stay first.
fn units(keys: &[Option<Key>], range: Range<usize>) -> Vec<Unit> {
    let mut units: Vec<Unit> = Vec::new();
    for i in range {
        match (keys.get(i).copied().flatten(), units.last_mut()) {
            (Some(key), _) => units.push(Unit { key, members: vec![i] }),
            (None, Some(unit)) => unit.members.push(i),
            (None, None) => units.push(Unit { key: Key::default(), members: vec![i] }),
        }
    }
    units
}

/// Appends to `order` the items of `range` in the order of their keys, as far as the macros allow.
fn arrange(scan: &Scan, keys: &[Option<Key>], range: Range<usize>, order: &mut Vec<usize>) {
    let units = units(keys, range);
    let waits: Vec<Vec<usize>> = (0..units.len())
        .map(|later| {
            let Some(unit) = units.get(later) else { return Vec::new() };
            units.iter().take(later).enumerate().filter(|(_, earlier)| must_follow(scan, earlier, unit)).map(|(n, _)| n).collect()
        })
        .collect();
    let mut placed = vec![false; units.len()];
    let done = |placed: &[bool], n: &usize| placed.get(*n).copied().unwrap_or(true);
    for _ in 0..units.len() {
        let next = units
            .iter()
            .enumerate()
            .filter(|&(n, _)| !done(&placed, &n) && waits.get(n).is_none_or(|w| w.iter().all(|p| done(&placed, p))))
            .min_by_key(|&(n, unit)| (unit.key, n));
        let Some((n, unit)) = next else { break };
        order.extend_from_slice(&unit.members);
        if let Some(flag) = placed.get_mut(n) {
            *flag = true;
        }
    }
}

/// The order the fixer gives the items: the order of section 3, but no `macro_rules!` after an item that may call it, nothing moved
/// across an inline module or an extern block, and nothing before a `#[macro_use]` item that it followed.
pub fn plan(scan: &Scan) -> Result<Vec<usize>, Refusal> {
    hazards(scan)?;
    let keys = keys(&scan.items);
    let mut order = Vec::with_capacity(scan.items.len());
    let mut segment = 0;
    if scan.items.first().is_some_and(|i| i.kind == Kind::Preamble) {
        order.push(0);
        segment = 1;
    }
    let barriers = scan.items.iter().enumerate().filter(|(_, item)| matches!(item.kind, Kind::InlineMod | Kind::Foreign));
    for (barrier, _) in barriers {
        arrange(scan, &keys, segment..barrier, &mut order);
        order.push(barrier);
        segment = barrier + 1;
    }
    arrange(scan, &keys, segment..scan.items.len(), &mut order);
    Ok(order)
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/layout/order/tests.rs"]
mod tests;
