//! A selector, the compound on the right first; each flag says whether the compound before it must be the child (true) or a descendant of the next one.

use std::collections::HashMap;

use diacraft_container::xml::El;

use crate::read::css::{Budget, Compound, is_ident};
use crate::read::error::ReadError;

/// The most compounds of one selector.
const MAX_COMPOUNDS: usize = 16;

/// A selector, the compound on the right first; each flag says whether the compound before it must be the child (true) or a descendant of
/// the next one.
#[derive(Debug)]
pub(super) struct Selector {
    pub(super) parts: Vec<(Compound, bool)>,
    /// (ids, classes and attributes and states, types).
    pub(super) specificity: (u32, u32, u32),
}

type Chars<'a> = std::iter::Peekable<std::str::Chars<'a>>;

impl Selector {
    /// `None` for a selector this cascade does not support.
    pub(super) fn parse(s: &str) -> Option<Selector> {
        // Compounds left to right; `links[i]` joins compounds i and i + 1 (true = child).
        let mut comps: Vec<Compound> = Vec::new();
        let mut links: Vec<bool> = Vec::new();
        let mut current: Option<Compound> = None;
        let mut link: Option<bool> = None;
        let mut chars = s.trim().chars().peekable();
        while let Some(&c) = chars.peek() {
            if c.is_whitespace() || c == '>' {
                chars.next();
                comps.extend(current.take());
                if comps.is_empty() || comps.len() >= MAX_COMPOUNDS {
                    return None;
                }
                link = Some(c == '>' || link == Some(true));
                continue;
            }
            let compound = match &mut current {
                Some(compound) => compound,
                None => {
                    if !comps.is_empty() {
                        links.push(link.take()?);
                    }
                    current.insert(Compound::default())
                }
            };
            simple(&mut chars, c, compound)?;
        }
        // A trailing `>` has nothing to apply to.
        if current.is_none() && link == Some(true) {
            return None;
        }
        comps.extend(current);
        if comps.is_empty() || comps.len() > MAX_COMPOUNDS {
            return None;
        }
        let mut specificity = (0u32, 0u32, 0u32);
        for c in &comps {
            specificity.0 += u32::try_from(c.ids.len()).unwrap_or(u32::MAX);
            specificity.1 += u32::try_from(c.classes.len() + c.attrs.len() + usize::from(c.root || c.never)).unwrap_or(u32::MAX);
            specificity.2 += u32::from(c.tag.is_some());
        }
        // The right one first, each with its link to the compound on its left.
        let parts = comps.into_iter().enumerate().rev().map(|(i, c)| (c, i.checked_sub(1).and_then(|k| links.get(k)).is_some_and(|l| *l))).collect();
        Some(Selector { parts, specificity })
    }

    /// Whether the selector picks the last element of `path` (the outermost first). Each compound tried is charged to `work`, by its cost.
    pub(super) fn matches(&self, path: &[&El], work: &mut Budget) -> Result<bool, ReadError> {
        let mut memo = HashMap::new();
        self.go(0, path.len(), path, work, &mut memo)
    }

    /// Whether the compounds from `part` on match the element at `at - 1` of `path` and those above it.
    fn go(&self, part: usize, at: usize, path: &[&El], work: &mut Budget, memo: &mut HashMap<(usize, usize), bool>) -> Result<bool, ReadError> {
        let Some((compound, child)) = self.parts.get(part) else { return Ok(true) };
        let Some(el) = at.checked_sub(1).and_then(|i| path.get(i)) else { return Ok(false) };
        work.take(compound.cost(el))?;
        if !compound.matches(el, at == 1) {
            return Ok(false);
        }
        if part + 1 >= self.parts.len() {
            return Ok(true);
        }
        if let Some(&found) = memo.get(&(part, at)) {
            return Ok(found);
        }
        let mut found = false;
        // A child selector tries the parent only; a descendant one each ancestor.
        let lowest = if *child { at.saturating_sub(1) } else { 1 };
        let mut above = at.saturating_sub(1);
        while above >= lowest && above > 0 {
            if self.go(part + 1, above, path, work, memo)? {
                found = true;
                break;
            }
            above -= 1;
        }
        memo.insert((part, at), found);
        Ok(found)
    }
}

fn ident(chars: &mut Chars<'_>) -> Option<String> {
    let mut out = String::new();
    while let Some(&c) = chars.peek().filter(|c| is_ident(**c)) {
        out.push(c);
        chars.next();
    }
    (!out.is_empty()).then_some(out)
}

/// Reads one simple selector, `c` first, into `compound`. `None` for one this cascade does not support.
fn simple(chars: &mut Chars<'_>, c: char, compound: &mut Compound) -> Option<()> {
    match c {
        '*' => {
            chars.next();
        }
        '#' => {
            chars.next();
            compound.ids.push(ident(chars)?);
        }
        '.' => {
            chars.next();
            compound.classes.push(ident(chars)?);
        }
        '[' => {
            chars.next();
            let body: String = chars.by_ref().take_while(|c| *c != ']').collect();
            let (name, value) = match body.split_once('=') {
                Some((n, v)) => (n.trim(), Some(v.trim().trim_matches(|c| c == '"' || c == '\'').to_owned())),
                None => (body.trim(), None),
            };
            if name.is_empty() || !name.chars().all(is_ident) {
                return None;
            }
            compound.attrs.push((name.to_owned(), value));
        }
        ':' => {
            chars.next();
            match ident(chars)?.to_ascii_lowercase().as_str() {
                "root" => compound.root = true,
                "hover" | "active" | "focus" | "focus-visible" | "focus-within" | "visited" | "link" => compound.never = true,
                _ => return None,
            }
            // A state with arguments is one this cascade does not know.
            if chars.peek() == Some(&'(') {
                return None;
            }
        }
        c if is_ident(c) => compound.tag = Some(ident(chars)?),
        _ => return None,
    }
    Some(())
}
