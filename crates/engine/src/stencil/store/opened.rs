//! Stencils opened from files: what a session keeps of one, and what it answers about it (`docs/commands/stencils.md`, "Stencil files").
//!
//! An opened stencil is a list of its masters worked out once, when it is opened (names, size, one-dimensional or not, connection points, and an icon
//! looked at and not decoded: `icon.rs`), and what the masters are had from, never changed: a `.vssx` or `.vssm` as the document it reads as
//! (`diacraft_vsdx::read`), kept whole behind an `Arc`; a `.diacraft-stencil` as the file's own bytes ([`diacraft_native::LazyPackage`]), a master's
//! part inflated when a drop, a tile or its icon asks for it, the last used kept. Nothing in a stencil runs: a macro-enabled stencil's project is not
//! read. Opening costs the reader's bounded work and one pass over the masters, and a listing holds at most [`MAX_LISTED_MASTERS`].

mod awaited;
mod carried;
mod master_entry;
mod model_cost;
mod opened_stencil;
mod opened_stencils;

pub use awaited::Awaited;
pub use model_cost::ModelCost;
pub use opened_stencil::OpenedStencil;
pub use opened_stencils::{AddError, MAX_OPEN_ITEMS, MAX_OPEN_MEDIA_BYTES, MAX_OPEN_STENCILS, MAX_OPEN_XML_BYTES, OpenedStencils};

pub(crate) use master_entry::MasterEntry;
pub(crate) use opened_stencil::IconError;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use diacraft_doc::{CellAddr, Document, Master, Owner, Resolver, ShapeRef, SharedVec, SheetRef};

use crate::draw::worked::Worked;
use crate::stencil::bring::guid_key;
use crate::stencil::icon::{self, IconInfo, IconProblem};
use crate::stencil::search;
use crate::text::shown;
pub(crate) use opened_stencil::Remade;

/// How many stencil models this process has read and parsed (a stencil file, or the bytes of a bundled one): counted where a read begins, whether or not it ends in a stencil.
static MODELS_PARSED: AtomicU64 = AtomicU64::new(0);

/// The most masters of one stencil a listing holds. The answer of a stencil of 65,536 masters would be several megabytes of text that no
/// window shows; `masters_total` says how many there are.
pub(crate) const MAX_LISTED_MASTERS: usize = 2_048;

/// The shapes of one master whose size a listing reads, and the most shapes it reads over a whole stencil.
const SIZED_PER_MASTER: usize = 8;
const MAX_SIZED_SHAPES: usize = 10_000;

/// The most characters of a master's or a stencil's name an answer holds.
const NAME_CHARS: usize = 128;

/// The farthest a size an answer gives may be from 0, in inches: the editing commands' own bound (`draw::MAX_COORD`).
const MAX_SIZE: f64 = 1.0e6;

/// The longest name a lookup looks at, in bytes: a stencil of thousands of masters with names of megabytes costs a search for a master nothing.
const MAX_KEY_NAME: usize = 1_024;

/// The most characters of a master's prompt that are kept: what the window takes of one.
const PROMPT_CHARS: usize = 512;

/// What a master's icon is, as far as a listing can tell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum IconState {
    /// The master has none.
    None,
    /// It has one, and it is within the caps.
    Listed(IconInfo),
    /// It has text that is not an icon we list.
    Refused(IconProblem),
}

/// What is kept of a master whose part is read only when it is asked for: what a lookup, a search, the matching of masters and the window say of it.
#[derive(Debug, Default)]
struct Facts {
    name: Option<Box<str>>,
    name_u: Option<Box<str>>,
    unique_id: Option<Box<str>>,
    base_id: Option<Box<str>>,
    /// The words of a search ([`search::keyword_texts`]), each cut where a search stops reading it.
    keywords: Vec<Box<str>>,
    prompt: Option<Box<str>>,
}

/// A listing made a master at a time: the entries, which master each `ID` is, how many of the file's masters have each identity, and what is left of
/// what a listing reads over the whole stencil.
pub(crate) struct Listing {
    entries: Vec<MasterEntry>,
    by_id: HashMap<u32, usize>,
    ignored: usize,
    unique_counts: HashMap<String, u32>,
    base_counts: HashMap<String, u32>,
    /// What is left of the icon text a listing reads (`icon::MAX_ICON_SCAN`).
    icon_text_left: usize,
    sized_left: usize,
    /// What is kept of each entry of a stencil that keeps no model of its masters.
    facts: Vec<Facts>,
    /// The bytes of names and search words a search would read of the entries so far, and the bytes the facts hold.
    searched: usize,
    facts_bytes: u64,
    /// The maps by `ID` of the skeleton's styles and pages, built once for the listing and shared by each master's reads.
    maps: Option<StylePageMaps>,
}

/// A map of the positions of a list by `ID`.
type IdMap = Rc<HashMap<u32, usize>>;

/// The maps by `ID` of a skeleton's styles and pages, shared by each master's reads.
type StylePageMaps = (IdMap, IdMap);

impl Listing {
    /// Takes the master at `position` of its file, read against `res` and `worked`: counted, and listed unless an earlier master has its `ID`.
    /// → whether it is listed.
    fn take(&mut self, res: &Resolver<'_>, worked: &Worked<'_>, position: usize, master: &Master) -> bool {
        if let Some(u) = master.unique_id.as_deref() {
            *self.unique_counts.entry(guid_key(u)).or_insert(0) += 1;
        }
        if let Some(b) = master.raw.get("BaseID") {
            *self.base_counts.entry(guid_key(b)).or_insert(0) += 1;
        }
        if self.by_id.contains_key(&master.id) {
            self.ignored += 1;
            return false;
        }
        self.by_id.insert(master.id, self.entries.len());
        self.entries.push(entry_of(res, worked, position, master, &mut self.icon_text_left, &mut self.sized_left));
        true
    }

    /// [`Listing::take`] for a master that is read alone, against the document part of its file, and what is kept of it besides its entry: the model
    /// is the caller's to let go.
    pub(crate) fn take_alone(&mut self, skeleton: &Document, position: usize, master: &Arc<Master>) {
        let one = alone(skeleton, master);
        let maps = self.maps.get_or_insert_with(|| Resolver::style_page_maps(skeleton));
        let res = Resolver::sharing(&one, maps);
        let worked = Worked::new(&one);
        if !self.take(&res, &worked, position, master) {
            return;
        }
        let Some(entry) = self.entries.last() else { return };
        let short = |text: Option<&str>| text.filter(|t| t.len() <= MAX_KEY_NAME).map(Box::<str>::from);
        // A search reads a master that is shown, in the order of the entries, and stops for good once it has read `MAX_SEARCHED_BYTES`: the words
        // of the masters past that are never read.
        let keywords: Vec<Box<str>> = if entry.hidden || self.searched > search::MAX_SEARCHED_BYTES {
            Vec::new()
        } else {
            let texts = search::keyword_texts(master);
            self.searched = self.searched.saturating_add(entry.name.len());
            self.searched = texts.iter().fold(self.searched, |sum, t| sum.saturating_add(t.len().min(search::MAX_KEYWORD_BYTES)));
            // Four bytes past the most a search reads, so that it still knows the words were longer.
            texts.iter().map(|t| search::cut(t, search::MAX_KEYWORD_BYTES + 4).into()).collect()
        };
        let facts = Facts {
            name: short(master.name.as_deref()),
            name_u: short(master.name_u.as_deref()),
            unique_id: short(master.unique_id.as_deref()),
            base_id: short(master.raw.get("BaseID")),
            keywords,
            prompt: (self.facts.len() < MAX_LISTED_MASTERS)
                .then(|| master.raw.get("Prompt"))
                .flatten()
                .map(|p| p.chars().take(PROMPT_CHARS).collect::<String>().into_boxed_str()),
        };
        let texts = [&facts.name, &facts.name_u, &facts.unique_id, &facts.base_id, &facts.prompt];
        let held = texts.iter().filter_map(|t| t.as_deref()).map(str::len).chain(facts.keywords.iter().map(|k| k.len()));
        let own = std::mem::size_of::<Facts>() + std::mem::size_of::<MasterEntry>() + entry.name.len();
        self.facts_bytes = self.facts_bytes.saturating_add(u64::try_from(held.fold(own, usize::saturating_add)).unwrap_or(u64::MAX));
        self.facts.push(facts);
    }

    /// What the listing holds of the masters, in bytes.
    pub(crate) fn bytes(&self) -> u64 {
        self.facts_bytes
    }
}

impl Default for Listing {
    fn default() -> Listing {
        Listing {
            entries: Vec::new(),
            by_id: HashMap::new(),
            ignored: 0,
            unique_counts: HashMap::new(),
            base_counts: HashMap::new(),
            icon_text_left: icon::MAX_ICON_SCAN,
            sized_left: MAX_SIZED_SHAPES,
            facts: Vec::new(),
            searched: 0,
            facts_bytes: 0,
            maps: None,
        }
    }
}

/// How many times this process has read and parsed a stencil's bytes into a model (`stencil.open` of a file, or of a bundled stencil that no session holds): the work that a stencil
/// opened once must not repeat for a preview. A count of work, for a test and for a measure; a stencil a session takes from another is not one.
pub fn models_parsed() -> u64 {
    MODELS_PARSED.load(Ordering::Relaxed)
}

/// Notes that a stencil's bytes are about to be read and parsed.
pub(crate) fn note_model_parse() {
    MODELS_PARSED.fetch_add(1, Ordering::Relaxed);
}

/// The document that holds `master` and nothing else of the file but its document part.
fn alone(skeleton: &Document, master: &Arc<Master>) -> Document {
    let mut one = skeleton.clone();
    one.masters = SharedVec::from_vec(vec![Arc::clone(master)]);
    one
}

/// A master's entry: read from the master shape's cells by inheritance (a size may come from a style).
fn entry_of(
    res: &Resolver<'_>,
    worked: &Worked<'_>,
    position: usize,
    master: &Master,
    icon_text_left: &mut usize,
    sized_left: &mut usize,
) -> MasterEntry {
    // The shapes a master holds at its top level that are not deleted (`Del`): the count the resolver gives a master, and what an instance
    // of it is made of. Positions of the first few are kept, for the size.
    let top_shapes = master.shapes.iter().filter(|s| !s.del).count();
    let live: Vec<usize> = master.shapes.iter().enumerate().filter(|(_, s)| !s.del).map(|(at, _)| at).take(SIZED_PER_MASTER).collect();
    // Sizing a master is a few cell reads for each shape it looks at, and the whole stencil's share is bounded: a stencil of two million shapes
    // in masters of sixty-four would otherwise cost twelve million reads on opening. A master past the share is listed with no size.
    let sized = live.len() <= *sized_left;
    if sized {
        *sized_left -= live.len();
    }
    let first_live = live.first().copied();
    let live = if sized { live } else { Vec::new() };
    let number = |sheet: &SheetRef, name: &str| -> Option<f64> { worked.number_named(sheet, name).filter(|n| n.is_finite()) };
    let is_set = |sheet: &SheetRef, name: &str| {
        res.resolve(sheet, &CellAddr::direct(name)).is_some_and(|f| f.formula.cell.is_some() || f.value.cell.is_some())
    };
    let at = |k: usize| SheetRef::Shape(ShapeRef::top(Owner::Master(master.id), u32::try_from(k).unwrap_or(u32::MAX)));
    let (mut width, mut height, mut one_d, mut part) = (0.0, 0.0, false, false);
    if top_shapes == 1 {
        let first = first_live.unwrap_or(0);
        let sheet = at(first);
        if !live.is_empty() {
            width = number(&sheet, "Width").unwrap_or(0.0);
            height = number(&sheet, "Height").unwrap_or(0.0);
        }
        one_d = ["BeginX", "BeginY", "EndX", "EndY"].iter().all(|name| is_set(&sheet, name));
        let typed = CellAddr::in_row("User", None, diacraft_doc::RowKey::name("msvStructureType"), "Value");
        part = res
            .resolve(&sheet, &typed)
            .and_then(|f| worked.text_of(&sheet, &typed, &f).map(|text| matches!(text.trim(), "Container" | "List")))
            .unwrap_or(false);
    } else if top_shapes > 1 && !live.is_empty() {
        // The box that holds the shapes, from their pins and sizes (turns are not followed: this is for a tile's proportions). Only the first
        // few are looked at, so a master of thousands costs what they do.
        let (mut left, mut bottom, mut right, mut top) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        for k in live.iter().copied() {
            let sheet = at(k);
            let (w, h) = (number(&sheet, "Width").unwrap_or(0.0), number(&sheet, "Height").unwrap_or(0.0));
            let (px, py) = (number(&sheet, "PinX").unwrap_or(0.0), number(&sheet, "PinY").unwrap_or(0.0));
            let (lx, ly) = (number(&sheet, "LocPinX").unwrap_or(w / 2.0), number(&sheet, "LocPinY").unwrap_or(h / 2.0));
            left = left.min(px - lx);
            bottom = bottom.min(py - ly);
            right = right.max(px - lx + w);
            top = top.max(py - ly + h);
        }
        width = (right - left).max(0.0);
        height = (top - bottom).max(0.0);
    }
    // The places a connector can join: the rows of the `Connection` section of each shape the master holds at its top level (of a master of several,
    // which drops as a group, those of all of them: a connector glues to a member). Counted whether or not the master was sized.
    let connection_points: usize = master
        .shapes
        .iter()
        .filter(|s| !s.del)
        .map(|s| {
            s.sheet
                .sections
                .iter()
                .find(|sec| sec.name.as_str() == "Connection" && !sec.del)
                .map_or(0, |sec| sec.rows.iter().filter(|r| !r.del).count())
        })
        .fold(0_usize, usize::saturating_add);
    let size = |n: f64| if n.is_finite() && n.abs() <= MAX_SIZE { n } else { 0.0 };
    let name = [master.name.as_deref(), master.name_u.as_deref()]
        .into_iter()
        .flatten()
        .map(str::trim)
        .find(|n| !n.is_empty())
        .map_or_else(|| format!("Master {}", master.id), |n| shown(n, NAME_CHARS));
    let icon = match master.icon.as_deref() {
        None => IconState::None,
        // A text past the cap is refused without a pass over it; one within it is charged for the pass.
        Some(text) if text.len() <= icon::MAX_ICON_TEXT && text.len() > *icon_text_left => IconState::Refused(IconProblem::Skipped),
        Some(text) => {
            if text.len() <= icon::MAX_ICON_TEXT {
                *icon_text_left -= text.len();
            }
            match icon::inspect(text) {
                Ok(info) => IconState::Listed(info),
                Err(problem) => IconState::Refused(problem),
            }
        }
    };
    let hidden = matches!(master.raw.get("Hidden"), Some("1" | "true"));
    MasterEntry { position, id: master.id, name, width: size(width), height: size(height), connection_points, one_d, hidden, top_shapes, icon, part }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/store/opened/tests.rs"]
mod tests;
