//! The stamp of the rows that DiaCraft's data carries for a connector's route (`fp-s-Geometry`): a fingerprint of the route written in `svg:d`, so
//! that a route another program made anew is told.
//!
//! **A connector's element has no outline kind** (its outline is its path, which the save writes from the route), so tier 3's judge does not judge these stamps: the reader
//! takes them out and judges them against the path before it judges the rest.

use diacraft_doc::SectionKey;
use diacraft_doc::stamp::Digest;

use super::OUTLINE_SECTION;
use crate::ext::fingerprint::{Fp, Key};
use crate::ext::payload::Tier2;
use crate::read::elements::geometry::Tokens;

/// The pen's way over a path, which the digest is fed with.
struct Walk {
    digest: Digest,
    first: Option<(f64, f64)>,
    at: (f64, f64),
    start: (f64, f64),
}

impl Walk {
    /// One command and its arguments: the digest is fed the command's letter (in capitals; a horizontal and a vertical line are lines) and each point, from the first.
    fn step(&mut self, letter: u8, tokens: &mut Tokens<'_>) -> Option<()> {
        let kind = letter.to_ascii_uppercase();
        if self.first.is_none() && kind != b'M' {
            return None;
        }
        let from = if letter.is_ascii_lowercase() { self.at } else { (0.0, 0.0) };
        let point = |tokens: &mut Tokens<'_>| -> Option<(f64, f64)> { Some((from.0 + tokens.number().ok()?, from.1 + tokens.number().ok()?)) };
        let (fed, points) = match kind {
            b'M' | b'L' | b'T' => (kind, vec![point(tokens)?]),
            b'H' => (b'L', vec![(from.0 + tokens.number().ok()?, self.at.1)]),
            b'V' => (b'L', vec![(self.at.0, from.1 + tokens.number().ok()?)]),
            b'C' => (kind, vec![point(tokens)?, point(tokens)?, point(tokens)?]),
            b'S' | b'Q' => (kind, vec![point(tokens)?, point(tokens)?]),
            b'A' => {
                let (rx, ry, turn) = (tokens.number().ok()?, tokens.number().ok()?, tokens.number().ok()?);
                let flags = [u8::from(tokens.flag().ok()?), u8::from(tokens.flag().ok()?)];
                self.digest.bytes(&flags);
                for n in [rx, ry, turn] {
                    self.number(n)?;
                }
                (kind, vec![point(tokens)?])
            }
            b'Z' => (kind, vec![self.start]),
            _ => return None,
        };
        let end = *points.last()?;
        if fed == b'M' {
            self.start = end;
        }
        let first = *self.first.get_or_insert(end);
        self.digest.bytes(&[fed]);
        for (x, y) in points {
            self.number(x - first.0)?;
            self.number(y - first.1)?;
        }
        self.at = end;
        Some(())
    }

    /// A number as a whole one of the path's units (LibreOffice keeps lengths on a grid of one of them), `-0` as `0`.
    fn number(&mut self, n: f64) -> Option<()> {
        let whole = n.round() + 0.0;
        if !whole.is_finite() {
            return None;
        }
        self.digest.bytes(&whole.to_bits().to_le_bytes());
        Some(())
    }
}

/// The fingerprint of the route that path data says: each command, and each point as its distance from the first point of the path. A move of the whole route, as a page that
/// grows makes, changes nothing, and the absolute and relative spellings of one route say the same. `None` for data that is no path.
pub(crate) fn route_fp(d: &str) -> Option<Fp> {
    let mut walk = Walk { digest: Digest::new("route"), first: None, at: (0.0, 0.0), start: (0.0, 0.0) };
    let mut tokens = Tokens::new(d);
    let mut command = None;
    loop {
        tokens.skip();
        if tokens.at >= d.len() {
            return walk.first.map(|_| walk.digest.finish());
        }
        if let Some(letter) = tokens.command() {
            command = Some(letter);
        } else if matches!(command, Some(b'z' | b'Z')) {
            // A closed path takes no number: what follows is no path, and nothing would consume it.
            return None;
        }
        let letter = command?;
        walk.step(letter, &mut tokens)?;
        // The pairs that follow a move are lines.
        command = match letter {
            b'M' => Some(b'L'),
            b'm' => Some(b'l'),
            other => Some(other),
        };
    }
}

/// Stamps every `Geometry` section a tier 2 carries with the fingerprint of the route written, or takes the stamps out when the save writes no path.
pub(crate) fn stamp_route(t: &mut Tier2, route: Option<Fp>) {
    for section in t.sections.iter().filter(|s| s.name.as_str() == OUTLINE_SECTION) {
        let attr = Key::Section(SectionKey::new(OUTLINE_SECTION, section.ix)).attr();
        match route {
            Some(fp) => {
                t.fps.insert(attr, fp.text());
            }
            None => {
                t.fps.remove(&attr);
            }
        }
    }
}

/// [`stamp_route`] of a new shape's data that is already encoded: the attributes of the stamps are added to `attrs`.
pub(crate) fn stamp_encoded(t: &mut Tier2, attrs: &mut Vec<(String, String)>, route: Fp) {
    stamp_route(t, Some(route));
    for section in t.sections.iter().filter(|s| s.name.as_str() == OUTLINE_SECTION) {
        attrs.push((Key::Section(SectionKey::new(OUTLINE_SECTION, section.ix)).attr(), route.text()));
    }
}

/// Takes the stamps of the `Geometry` sections out of a tier 2 (tier 3's judge would take a section with no outline for stale) and says whether every one of them is the
/// fingerprint of `path`, the route the file holds: `None` when none of them has a stamp. A value that is no fingerprint stays, for the judge to count.
pub(crate) fn take_route_stamps(t: &mut Tier2, path: Option<Fp>) -> Option<bool> {
    let mut held = None;
    for section in t.sections.iter().filter(|s| s.name.as_str() == OUTLINE_SECTION) {
        let attr = Key::Section(SectionKey::new(OUTLINE_SECTION, section.ix)).attr();
        if let Some(stamp) = t.fps.get(&attr).and_then(|raw| Fp::parse(raw)) {
            held = Some(held.unwrap_or(true) && Some(stamp) == path);
            t.fps.remove(&attr);
        }
    }
    held
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/tier3/route/tests.rs"]
mod tests;
