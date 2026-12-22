//! The findings of paragraphs checked before, so that a second walk and an edit elsewhere read them again.
//!
//! A paragraph is keyed by a hash of its text, its spans, the options and the generations of the dictionaries, of the person's words and of the Ignore All list, so that a
//! change of any of them changes every key and nothing is cleared by hand. At most [`CACHE_PARAGRAPHS`] paragraphs and about [`CACHE_BYTES`] bytes are kept, the least
//! recently used going first.

use std::collections::{BTreeMap, HashMap};
use std::hash::{BuildHasher, Hash, Hasher, RandomState};
use std::sync::Arc;

use diacraft_doc::lang::Effective;
use diacraft_proof::{Finding, Options, Span};

/// The most paragraphs kept.
pub(crate) const CACHE_PARAGRAPHS: usize = 65_536;
/// The most bytes of text and findings kept, estimated.
pub(crate) const CACHE_BYTES: usize = 32 << 20;
/// What a finding takes beside its word, estimated.
const FINDING_BYTES: usize = 96;

struct Entry {
    findings: Findings,
    used: u64,
    bytes: usize,
}

/// The kept findings.
pub(crate) struct Cache {
    hasher: RandomState,
    entries: HashMap<u64, Entry>,
    /// The key used longest ago, first.
    order: BTreeMap<u64, u64>,
    tick: u64,
    bytes: usize,
    most_entries: usize,
    most_bytes: usize,
}

/// The findings of one paragraph, in its characters.
pub(crate) type Findings = Arc<[Finding]>;

impl Cache {
    /// A cache of at most `entries` paragraphs and about `bytes` bytes.
    pub(crate) fn bounded(entries: usize, bytes: usize) -> Cache {
        Cache {
            hasher: RandomState::new(),
            entries: HashMap::new(),
            order: BTreeMap::new(),
            tick: 0,
            bytes: 0,
            most_entries: entries,
            most_bytes: bytes,
        }
    }

    /// The key of a paragraph checked with `options` under the generations `generations`.
    pub(crate) fn key(&self, text: &str, spans: &[Span], options: &Options, generations: [u64; 3]) -> u64 {
        let mut hasher = self.hasher.build_hasher();
        text.hash(&mut hasher);
        for span in spans {
            (span.range.start, span.range.end).hash(&mut hasher);
            match &span.language {
                Effective::Language(tag) => tag.as_str().hash(&mut hasher),
                Effective::None => 0_u8.hash(&mut hasher),
            }
        }
        options.hash(&mut hasher);
        generations.hash(&mut hasher);
        hasher.finish()
    }

    /// The findings kept for `key`, used now.
    pub(crate) fn get(&mut self, key: u64) -> Option<Findings> {
        let tick = self.tick.wrapping_add(1);
        let entry = self.entries.get_mut(&key)?;
        self.tick = tick;
        self.order.remove(&entry.used);
        entry.used = tick;
        self.order.insert(tick, key);
        Some(Arc::clone(&entry.findings))
    }

    /// Keeps `findings` for `key`, of a paragraph of `text_bytes` bytes, letting go of what was used longest ago.
    pub(crate) fn put(&mut self, key: u64, findings: Findings, text_bytes: usize) {
        let bytes = findings.iter().fold(text_bytes, |sum, f| sum.saturating_add(FINDING_BYTES).saturating_add(f.word.len()));
        if bytes > self.most_bytes || self.most_entries == 0 {
            return;
        }
        self.remove(key);
        while self.entries.len() >= self.most_entries || self.bytes.saturating_add(bytes) > self.most_bytes {
            let Some((_, oldest)) = self.order.pop_first() else { break };
            if let Some(entry) = self.entries.remove(&oldest) {
                self.bytes = self.bytes.saturating_sub(entry.bytes);
            }
        }
        self.tick = self.tick.wrapping_add(1);
        self.order.insert(self.tick, key);
        self.bytes = self.bytes.saturating_add(bytes);
        self.entries.insert(key, Entry { findings, used: self.tick, bytes });
    }

    fn remove(&mut self, key: u64) {
        if let Some(entry) = self.entries.remove(&key) {
            self.order.remove(&entry.used);
            self.bytes = self.bytes.saturating_sub(entry.bytes);
        }
    }

    /// Forgets every paragraph.
    pub(crate) fn clear(&mut self) {
        self.entries.clear();
        self.order.clear();
        self.bytes = 0;
    }
}

impl Default for Cache {
    fn default() -> Cache {
        Cache::bounded(CACHE_PARAGRAPHS, CACHE_BYTES)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/language/proof/cache/tests.rs"]
mod tests;
