//! The spelling check's part of a session.

use super::super::cache::Cache;
use super::super::passed::PassedPlaces;
use super::super::shape_text::ShapeText;
use super::super::visit::Visit;
use super::{Notes, ProofingSetup};
use diacraft_doc::lang::Tag;
use diacraft_prefs::{ProfileChange, ProofingPrefs, WordFile};
use diacraft_proof::dicts::{CustomDictionaries, IgnoreList};
use diacraft_proof::{Finding, Load, Options, Sources, Words, Work, check_paragraph};
use std::collections::BTreeMap;
use std::sync::Arc;

/// The most findings one shape gives.
pub(crate) const MAX_FINDINGS_PER_SHAPE: usize = 1_000;

/// The most changes that wait to be saved.
const MAX_WAITING: usize = 4_096;

/// What the checks of a session have done.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// Shapes the walks and the checks visited.
    pub shapes: u64,
    /// Bytes of text the spelling engine read.
    pub bytes: u64,
    /// Paragraphs answered from what was kept.
    pub cache_hits: u64,
}

/// A finding of one shape, with where it stands in its paragraph.
pub(in crate::language::proof) struct Located {
    /// Counted in the characters of the shape, as `shape.set_text` counts them.
    pub finding: Finding,
    /// Which paragraph of the shape's text, and the finding as the paragraph counts it.
    pub paragraph: usize,
    pub raw: Finding,
}

/// The spelling check's part of a session.
pub struct Proofing {
    pub(in crate::language::proof) options: ProofingPrefs,
    /// The word lists by file name, as the person's folder has them with what the commands changed.
    pub(in crate::language::proof) files: BTreeMap<String, WordFile>,
    pub(in crate::language::proof) custom: Option<CustomDictionaries>,
    pub(in crate::language::proof) ignored: IgnoreList,
    /// The words of the Ignore All list as given, in the order given.
    pub(in crate::language::proof) ignored_words: Vec<String>,
    pub(in crate::language::proof) sources: Sources,
    pub(in crate::language::proof) cache: Cache,
    /// Moved by a change of the person's words and of the Ignore All list.
    pub(in crate::language::proof) custom_generation: u64,
    pub(in crate::language::proof) ignored_generation: u64,
    notes: Notes,
    pub(in crate::language::proof) counts: Counts,
    /// The places Ignore passed over in the open drawing.
    pub(in crate::language::proof) passed: PassedPlaces,
    waiting: Vec<ProfileChange>,
    sink: Option<ProfileSink>,
    /// Which drawing the Ignore All list and the count of languages are of.
    drawing: Option<u64>,
    /// Whether the dictionaries a person adds last the visit (the browser), and what was added.
    pub(in crate::language::proof) visit: Visit,
}

/// Saves one change of the settings as a command made it: what could not be saved, in words.
pub type ProfileSink = Arc<dyn Fn(&ProfileChange) -> Result<(), String> + Send + Sync>;

impl Proofing {
    /// Takes the person's settings. A folder named is where craft-proof looks first, for the whole process.
    pub(crate) fn set_up(&mut self, setup: ProofingSetup) {
        self.options = setup.options;
        self.files = setup.files.into_iter().filter_map(|(file, bytes)| diacraft_proof::dicts::read(&bytes).ok().map(|list| (file, list))).collect();
        self.custom = None;
        self.custom_generation = self.custom_generation.wrapping_add(1);
        if setup.person_dictionaries.is_some() || setup.shipped_dictionaries.is_some() {
            self.sources.set_folders(setup.person_dictionaries, setup.shipped_dictionaries);
            self.cache.clear();
        }
    }

    /// Makes the Ignore All list and the count of languages those of the drawing `drawing` (a new or an opened one starts them again).
    pub(crate) fn of_drawing(&mut self, drawing: u64) {
        if self.drawing.replace(drawing).is_some_and(|before| before != drawing) {
            self.ignored.clear();
            self.ignored_words.clear();
            self.passed.clear();
            self.ignored_generation = self.ignored_generation.wrapping_add(1);
            self.sources.new_drawing();
            self.notes = Notes::default();
        }
    }

    /// Makes the places Ignore passed over, and passes over, those of the document `document`.
    pub(crate) fn of_document(&mut self, document: String) {
        self.passed.of_document(document);
    }

    /// Where each change of the settings is told as a command makes it.
    pub(crate) fn set_sink(&mut self, sink: ProfileSink) {
        self.sink = Some(sink);
    }

    /// Records a change of the settings: told to the sink at once, or kept for the host.
    pub(in crate::language::proof) fn record(&mut self, change: ProfileChange) -> Result<(), String> {
        match &self.sink {
            Some(sink) => sink(&change),
            None if self.waiting.len() >= MAX_WAITING => Err("too many changes of the settings wait to be saved".to_owned()),
            None => {
                self.waiting.push(change);
                Ok(())
            }
        }
    }

    /// The changes waiting to be saved, in the order made.
    pub(crate) fn take_changes(&mut self) -> Vec<ProfileChange> {
        std::mem::take(&mut self.waiting)
    }

    /// The options of a check; grammar is not offered.
    pub(in crate::language::proof) fn check_options(&self) -> Options {
        Options { grammar: false, ..Options::from(&self.options) }
    }

    pub(in crate::language::proof) fn custom(&mut self) -> &CustomDictionaries {
        if self.custom.is_none() {
            let mut custom = CustomDictionaries::default();
            for entry in &self.options.dictionaries {
                let empty = WordFile::default();
                custom.add(entry.clone(), self.files.get(&entry.file).unwrap_or(&empty));
            }
            self.custom = Some(custom);
        }
        self.custom.get_or_insert_with(CustomDictionaries::default)
    }

    /// The findings of one shape's text, counted in the characters of the shape: what was kept, or a check of each paragraph. A place Ignore passed over is no finding.
    pub(crate) fn check_shape(&mut self, text: &ShapeText) -> Vec<Finding> {
        self.locate(text, true).into_iter().map(|located| located.finding).collect()
    }

    /// The findings of one shape's text with where each stands in its paragraph. `hide_passed` leaves out the places Ignore passed over.
    pub(in crate::language::proof) fn locate(&mut self, text: &ShapeText, hide_passed: bool) -> Vec<Located> {
        let options = self.check_options();
        self.custom();
        let Proofing { custom: Some(custom), ignored, sources, cache, counts, notes, custom_generation, ignored_generation, passed, .. } = self
        else {
            return Vec::new();
        };
        let generations = [*custom_generation, *ignored_generation, diacraft_proof::dictionary_generation()];
        notes.cut |= text.cut;
        let mut out: Vec<Located> = Vec::new();
        for (n, paragraph) in text.paragraphs.iter().enumerate() {
            if out.len() >= MAX_FINDINGS_PER_SHAPE {
                break;
            }
            let key = cache.key(&paragraph.text, &paragraph.spans, &options, generations);
            let found = match cache.get(key) {
                Some(found) => {
                    counts.cache_hits = counts.cache_hits.saturating_add(1);
                    found
                }
                None => {
                    let mut work = Work::default();
                    let words = Words { custom, ignored };
                    let checked = check_paragraph(&paragraph.text, &paragraph.spans, &options, &words, sources, &mut work);
                    counts.bytes = counts.bytes.saturating_add(work.bytes);
                    notes.cut |= checked.truncated;
                    let found: Arc<[Finding]> = Arc::from(checked.findings);
                    // A language not ready may become ready: what was found without it is not kept.
                    if checked.unchecked.is_empty() {
                        cache.put(key, Arc::clone(&found), paragraph.text.len());
                    } else {
                        notes.unchecked(checked.unchecked);
                    }
                    found
                }
            };
            // The characters of the paragraph are read once, and only when something was passed over in this shape's drawing.
            let chars: Option<Vec<char>> = (hide_passed && !passed.is_empty() && text.place.is_some()).then(|| paragraph.text.chars().collect());
            let hidden = |finding: &Finding| match (&chars, text.place) {
                (Some(chars), Some(place)) => passed.passes(place, chars, finding.start, finding.end),
                _ => false,
            };
            let room = MAX_FINDINGS_PER_SHAPE - out.len();
            out.extend(found.iter().filter(|finding| !hidden(finding)).take(room).map(|finding| Located {
                finding: Finding { start: paragraph.editable(finding.start), end: paragraph.editable(finding.end), ..finding.clone() },
                paragraph: n,
                raw: finding.clone(),
            }));
        }
        out
    }

    /// How many places Ignore passed over in the open drawing.
    pub(crate) fn passed_places(&self) -> usize {
        self.passed.len()
    }

    /// The dictionary folders changed on disk: they are read again, and nothing kept from them is used.
    pub(crate) fn reread_dictionaries(&mut self) {
        let (person, shipped) = self.sources.folders();
        self.sources.set_folders(person, shipped);
        self.cache.clear();
    }

    pub(crate) fn count_shape(&mut self) {
        self.counts.shapes = self.counts.shapes.saturating_add(1);
    }

    pub(crate) fn counts(&self) -> Counts {
        self.counts
    }

    /// What the walk has met so far.
    pub(crate) fn notes(&self) -> &Notes {
        &self.notes
    }

    /// Starts the notes of a new walk or check.
    pub(crate) fn start_notes(&mut self) {
        self.notes = Notes::default();
    }

    /// The Hunspell dictionary for `tag`, read now.
    pub(crate) fn dictionary_of(&self, tag: &Tag) -> diacraft_proof::State {
        self.sources.load_now(tag)
    }

    pub(crate) fn sources(&self) -> &Sources {
        &self.sources
    }
}

impl Default for Proofing {
    fn default() -> Proofing {
        Proofing {
            options: ProofingPrefs::default(),
            files: BTreeMap::new(),
            custom: None,
            ignored: IgnoreList::default(),
            ignored_words: Vec::new(),
            sources: Sources::new(Load::Now),
            cache: Cache::default(),
            custom_generation: 0,
            ignored_generation: 0,
            notes: Notes::default(),
            counts: Counts::default(),
            passed: PassedPlaces::default(),
            waiting: Vec::new(),
            sink: None,
            drawing: None,
            visit: Visit::default(),
        }
    }
}
