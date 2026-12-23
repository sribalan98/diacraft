//! The styles of a read, each distinct text of each [`CellKind`] parsed once.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use diacraft_sort::SharedSort as _;

use super::{CellKind, Ignored, Key, Resolver, Span, Style, Val, defaults, grammar, named, warn};
use crate::error::{DrawioError, shown};
use crate::report::{Reading, Unit};

/// How many ignored key names the report names (S-R6).
pub const TOP_IGNORED: usize = 20;

/// The longest an ignored key's name is in a case of the report, in characters, escaped and cut.
const CASE_NAME_CHARS: usize = 120;

/// One distinct style text of one kind: its style, the unknown keys it names and how many cells use it.
#[derive(Debug)]
struct Entry {
    pub(super) style: Arc<Style>,
    /// The ignored key names of the text, each with how many times the text names it, by name; the names past [`MAX_IGNORED_NAMES`](crate::style::MAX_IGNORED_NAMES) are in `other_ignored`.
    ignored: Box<[(Box<str>, u32)]>,
    other_ignored: u32,
    /// How many times the cache gave this style out.
    uses: u64,
}

/// The styles of a read, each distinct text of each [`CellKind`] parsed once. Keep one for the whole read, and call [`StyleCache::finish`] when the last cell has been resolved.
#[derive(Debug, Default)]
pub struct StyleCache {
    maps: [HashMap<Arc<str>, usize>; 2],
    entries: Vec<Entry>,
    /// The keys a bad value has been noted for.
    noted_bad: Vec<Key>,
}

/// What reading one style text gave.
struct Parsed {
    vals: Vec<(Key, Val)>,
    /// The keys that had a bad value, each once.
    bad: Vec<Key>,
    ignored: Box<[(Box<str>, u32)]>,
    other_ignored: u32,
}

impl StyleCache {
    /// An empty cache.
    pub fn new() -> StyleCache {
        StyleCache::default()
    }

    /// How many distinct styles the cache has parsed.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the cache has parsed none.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The style of a cell of `kind` whose `style` attribute is `text` (`None` and an empty text are the kind's defaults alone, S-R2).
    ///
    /// A text the cache has parsed is found by hashing it (its bytes are charged as [`Unit::StyleBytes`]) and costs nothing more; a new one is walked once (its bytes again, and each
    /// piece and each key of a named style as [`Unit::StylePieces`]). A charge past the read's budget is refused as `drawio_too_complex` and nothing is kept.
    pub fn resolve(&mut self, text: Option<&str>, kind: CellKind, reading: &mut Reading<'_>) -> Result<Arc<Style>, DrawioError> {
        let text = text.unwrap_or("");
        let bytes = u64::try_from(text.len()).unwrap_or(u64::MAX);
        reading.charge(Unit::StyleBytes, bytes)?;
        if let Some(&i) = self.maps.get(kind.slot()).and_then(|map| map.get(text))
            && let Some(entry) = self.entries.get_mut(i)
        {
            entry.uses = entry.uses.saturating_add(1);
            return Ok(entry.style.clone());
        }
        if u32::try_from(text.len()).is_err() {
            return Err(DrawioError::too_large("A style is longer than 4 GiB."));
        }
        reading.charge(Unit::StyleBytes, bytes)?;
        let source: Arc<str> = Arc::from(text);
        let parsed = parse_style(&source, kind, reading)?;
        for key in &parsed.bad {
            if !self.noted_bad.contains(key) {
                self.noted_bad.push(*key);
                let known = reading.report.warnings.get(warn::STYLE_BAD_VALUE).is_some_and(|noted| noted.cases.iter().any(|case| case == key.name()));
                if !known {
                    reading.note(warn::STYLE_BAD_VALUE, key.name());
                }
            }
        }
        let style = Arc::new(Style { source: source.clone(), vals: parsed.vals.into_boxed_slice() });
        let entry = Entry { style: style.clone(), ignored: parsed.ignored, other_ignored: parsed.other_ignored, uses: 1 };
        if let Some(map) = self.maps.get_mut(kind.slot()) {
            map.insert(source, self.entries.len());
            self.entries.push(entry);
        }
        Ok(style)
    }

    /// Notes the keys the importer does not read: `drawio_style_keys_ignored` with the number of times they were named (once for each cell that has them) and the
    /// [`TOP_IGNORED`] most frequent as its cases, each "name count" (S-R6). Call it once, after the last cell.
    pub fn finish(self, reading: &mut Reading<'_>) -> Result<(), DrawioError> {
        // The names each style kept are visited once, which is charged before they are.
        let visited: u64 = self.entries.iter().map(|entry| entry.ignored.len() as u64).sum();
        reading.charge(Unit::StylePieces, visited)?;
        let mut totals: BTreeMap<&str, u64> = BTreeMap::new();
        let mut count = 0u64;
        for entry in &self.entries {
            for (name, n) in entry.ignored.iter() {
                let uses = u64::from(*n).saturating_mul(entry.uses);
                let total = totals.entry(name).or_insert(0);
                *total = total.saturating_add(uses);
                count = count.saturating_add(uses);
            }
            count = count.saturating_add(u64::from(entry.other_ignored).saturating_mul(entry.uses));
        }
        if count == 0 {
            return Ok(());
        }
        let mut ranked: Vec<(&str, u64)> = totals.into_iter().collect();
        ranked.shared_sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
        let room = TOP_IGNORED.min(reading.limits.max_cases);
        let max_cases = reading.limits.max_cases;
        let noted = reading.report.warnings.entry(warn::STYLE_KEYS_IGNORED).or_default();
        noted.count = noted.count.saturating_add(count);
        for (name, n) in ranked.into_iter().take(room) {
            if noted.cases.len() < max_cases {
                noted.cases.push(format!("{} {n}", shown(name, CASE_NAME_CHARS)));
            }
        }
        Ok(())
    }
}

/// Reads the style text `source` of a cell of `kind`: the defaults of the kind unless it starts with `;`, then its pieces in order (S-R1, S-R2). Each piece is charged to the read
/// before it is applied, and a named style's keys before they are.
fn parse_style(source: &str, kind: CellKind, reading: &mut Reading<'_>) -> Result<Parsed, DrawioError> {
    let mut resolver = Resolver { vals: Vec::new(), bad: Vec::new(), seen_bad: [false; Key::COUNT], max_number: reading.limits.max_coord_px };
    let mut ignored = Ignored::default();
    if !source.starts_with(';') {
        let defaults = defaults::pairs(kind);
        reading.charge(Unit::StylePieces, defaults.len() as u64)?;
        for (key, value) in defaults {
            resolver.set_static(key, value);
        }
    }
    for piece in grammar::pieces(source) {
        reading.charge(Unit::StylePieces, 1)?;
        if piece.text.is_empty() {
            continue;
        }
        match piece.pair() {
            Some((name, value)) => match Key::from_name(name) {
                Some(key) => {
                    // The value is the rest of the piece after the first `=`: a place in the text, not a copy.
                    let end = piece.offset.saturating_add(piece.text.len());
                    let start = end.saturating_sub(value.len());
                    resolver.set(key, value, Val::Text(Span { start: as_u32(start), end: as_u32(end) }));
                }
                None => ignored.add(name),
            },
            None => {
                if let Some(style) = named::find(piece.text) {
                    reading.charge(Unit::StylePieces, style.len() as u64)?;
                    resolver.apply_named(style);
                }
            }
        }
    }
    let other_ignored = ignored.other;
    Ok(Parsed { vals: resolver.vals, bad: resolver.bad, ignored: ignored.into_sorted(), other_ignored })
}

/// A place in a text as a `u32`: a text that has one longer than that is refused before it is read, so that this never saturates.
fn as_u32(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}
