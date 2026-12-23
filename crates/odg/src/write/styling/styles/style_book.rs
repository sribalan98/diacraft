//! The automatic styles of the part being edited, who names each, and what the save has done to them.

use crate::write::markup::scan::{AutoStyles, Fam, StyleDef};

use super::super::stylemap::Op;

use crate::write::{WriteError, WriteWork, markup};

use crate::limits::Limits;

use crate::read::values::names::Ns;

use crate::write::styling::styles::HeldDia;

use crate::write::styling::styles::KeptRest;

use crate::write::styling::styles::Names;

use crate::write::styling::styles::Written;

use crate::write::styling::styles::split_number;

use crate::write::styling::styles::starved;

use crate::write::elements::shapes::Parents;

use crate::write::paragraphs::runs::Props;

use diacraft_container::Work;

use diacraft_container::xml_scan::{AttrSpan, TagKind, scan_tags, tag_attributes};

use std::collections::{BTreeMap, HashMap, HashSet};

use std::sync::Arc;

/// The most references to automatic styles a pass keeps.
const MOST_REFERENCES: usize = 8_000_000;

/// The automatic styles of the part being edited, who names each, and what the save has done to them.
pub(crate) struct StyleBook {
    pub defs: Vec<StyleDef>,
    pub auto: Option<AutoStyles>,
    /// A style was put in `office:automatic-styles` that the part did not have: its start tag is written, and its end tag is written by `Editor::finish_styles`.
    pub(super) opened: bool,
    pub(super) by_name: HashMap<String, Vec<usize>>,
    /// What named each style in the part as it was, and what names it now (a delete takes references with it, a restyle moves one).
    pub(super) total: Vec<u32>,
    pub(super) live: Vec<i64>,
    /// The references by place: where a delete finds those inside the unit it removes.
    pub(super) refs: Vec<(usize, u32)>,
    pub(super) removed: Vec<bool>,
    pub names: Names,
    /// The styles the save made.
    pub written: Vec<Written>,
    /// The automatic graphic styles the model writer wrote under the names the file's shapes held: each name with the text of the style written under it, so that
    /// a second shape that names it and has the same style names the one style, and one whose style differs takes a name of its own.
    pub held_styles: HashMap<String, String>,
    /// The paragraph styles the file's shapes named for their text (`draw:text-style-name`): each is written once, at the end of the part, unless the text writer
    /// wrote one of that name (`WrittenStyles::texts`), which says more.
    pub held_paragraphs: HeldParagraphs,
    /// The kept styles of the model's automatic graphic family by name (their place in `OdfDoc::styles`), made when a shape of the file first asks for what its style kept: the attributes of the
    /// graphic properties no cell reads.
    pub remainders: Option<HashMap<String, usize>>,
    /// The namespaces the root of the part and the container of its automatic styles bound as read, made with [`StyleBook::remainders`]: where a prefix of what a style
    /// kept is bound when the style does not declare it.
    pub remainder_bound: Option<markup::kept::Bindings>,
    /// What each such style kept, made once for a name and shared by every shape that names it.
    pub remainder_cache: HashMap<String, std::sync::Arc<KeptAttrs>>,
    /// The paragraph and text properties elements written for shapes.
    pub said_elements: SaidElements,
    /// The kept styles of the model's automatic paragraph and text families by family (`true` for text) and name (their place in `OdfDoc::styles`), and the namespaces the root of
    /// the part bound as read: made when the first such style written under its own name asks for what it kept that no cell reads, charged once.
    pub text_remainders: Option<TextRemainders>,
    /// The inputs the automatic graphic style written under each name the file's shapes held was made from (its parent, the attributes its cells write and DiaCraft's own): a shape that names
    /// it with the same inputs names the style made, and no byte is copied for it.
    pub held_inputs: HashMap<String, StyleInputs>,
    /// What the extension attributes of an automatic style carry, decoded when a shape that names it was first edited, by the style's index: the next shape that
    /// names it takes a copy and does not read the file's attributes and decode them again.
    pub(super) tier2: HashMap<usize, std::sync::Arc<HeldDia>>,
}

/// The paragraph styles the shapes of a file name for their text, as they are to be written.
#[derive(Default)]
pub(crate) struct HeldParagraphs {
    /// By the name written: the name the file gave the style, what the paragraph rows of the shapes that take it say, and the parents of their links.
    pub styles: BTreeMap<String, (String, Arc<Props>, Parents)>,
    /// The name written for a name of the file, what a shape's row says (its key) and the parents of its links.
    pub names: HashMap<(String, String, Parents), String>,
}

/// The attributes of the graphic properties of a style that no cell reads (namespace, local name, value), and whether that is all the model's kept style of the name holds.
/// **The rest of what the style kept is in [`KeptRest`]**: the caller that knows the style's name finds it and hands it to `Editor::new_style_with` with the rest.
#[derive(Debug, Default)]
pub(crate) struct KeptAttrs {
    pub attrs: Vec<(Ns, String, String)>,
    pub complete: bool,
    pub rest: KeptRest,
}

/// What an attribute the cells read is written as for a shape.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Said {
    /// As the style had it, in the form the version written takes.
    Stated,
    /// With the value the shape's cells say.
    Cells(String),
    /// Not at all.
    Left,
}

/// The references of a part to its automatic styles: how many name each, and where, by place.
type Refs = (Vec<u32>, Vec<(usize, u32)>, HashSet<String>);

/// The properties elements written for shapes so far: by the style's name, whether it is the text properties, and what each attribute the cells read is written as.
pub(crate) type SaidElements = HashMap<(String, bool, Vec<Said>), Arc<str>>;

/// What an automatic graphic style written under a held name was made from: the parent, the attributes the cells write, the attributes of DiaCraft's extension and its paragraph and text
/// properties elements as written (shared, so that two alike are told by their addresses).
pub(crate) type StyleInputs = (Option<String>, Vec<Op>, Vec<(String, String)>, Vec<Arc<str>>);

/// The kept text styles by family (`true` for text) and name (the place of each among the kept styles, and whether what it took from its parent is lost), and the namespaces the root of the part bound as read ([`StyleBook::text_remainders`]).
pub(crate) type TextRemainders = (HashMap<(bool, String), (usize, bool)>, Arc<markup::kept::Bindings>);

impl StyleBook {
    /// The book of a part: its styles, the references found in `bytes`, and the names of the automatic styles of the other part.
    pub(crate) fn build(
        bytes: &[u8],
        defs: Vec<StyleDef>,
        auto: Option<AutoStyles>,
        (others, common): (&[(Fam, String)], &[String]),
        limits: &Limits,
        work: &mut WriteWork,
    ) -> Result<StyleBook, WriteError> {
        let mut names = Names::default();
        names.add_all(defs.iter().map(|d| (d.family, d.name.as_str())).chain(others.iter().map(|(f, n)| (*f, n.as_str()))));
        // The names of the common styles are taken, and count for no series: a new automatic style never has the name of a common one.
        names.avoid(common);
        let (total, refs, dangling) = count_refs(bytes, &defs, &names.prefixes(), limits, work)?;
        names.taken.extend(dangling);
        let mut by_name: HashMap<String, Vec<usize>> = HashMap::new();
        by_name.try_reserve(defs.len()).map_err(|_| starved("the automatic styles of a part", defs.len()))?;
        for (i, d) in defs.iter().enumerate() {
            by_name.entry(d.name.clone()).or_default().push(i);
        }
        let live = total.iter().map(|n| i64::from(*n)).collect();
        let removed = vec![false; defs.len()];
        Ok(StyleBook {
            defs,
            auto,
            opened: false,
            by_name,
            total,
            live,
            refs,
            removed,
            names,
            written: Vec::new(),
            held_styles: HashMap::new(),
            held_paragraphs: HeldParagraphs::default(),
            remainders: None,
            remainder_bound: None,
            remainder_cache: HashMap::new(),
            text_remainders: None,
            held_inputs: HashMap::new(),
            said_elements: HashMap::new(),
            tier2: HashMap::new(),
        })
    }

    /// The automatic graphic style called `name`, when there is exactly one style of that name (a name two families share is no style to edit).
    pub(super) fn graphic(&self, name: &str) -> Option<usize> {
        match self.by_name.get(name).map(Vec::as_slice) {
            Some([only]) if self.defs.get(*only).is_some_and(|d| d.family == Fam::Graphic) => Some(*only),
            _ => None,
        }
    }

    /// The automatic style of `family` called `name`, by its place among the definitions.
    pub(crate) fn find_def(&self, name: &str, family: Fam) -> Option<usize> {
        self.by_name.get(name)?.iter().copied().find(|i| self.defs.get(*i).is_some_and(|d| d.family == family))
    }

    /// How many things name the style at `i` now: those of the file as it was, less what an edit took out, plus what it put in.
    pub(crate) fn live_refs(&self, i: usize) -> i64 {
        self.live.get(i).copied().unwrap_or(0)
    }

    /// Something names the style at `i` that did not: a style the save found for a paragraph or a run is named once more.
    pub(crate) fn add_reference(&mut self, i: usize) {
        if let Some(slot) = self.live.get_mut(i) {
            *slot += 1;
        }
    }

    /// Something that named the style at `i` does not now.
    pub(crate) fn drop_reference(&mut self, i: usize) {
        if let Some(slot) = self.live.get_mut(i) {
            *slot -= 1;
        }
    }

    /// Whether `name` is the name of some automatic style, of any family.
    pub(super) fn is_automatic(&self, name: &str) -> bool {
        self.by_name.contains_key(name)
    }

    /// A unit from `from` to `to` is taken out of the part: the references inside it go, and a style nothing then names is an orphan.
    pub(crate) fn unit_removed(&mut self, from: usize, to: usize, work: &mut WriteWork) {
        let _ = self.unit_removed_orphans(from, to, work);
    }

    /// [`StyleBook::unit_removed`], giving the styles that the references inside the unit named and that nothing names now, which something named
    /// in the file as it was and which are not taken out yet: what the unit was the last to name.
    pub(crate) fn unit_removed_orphans(&mut self, from: usize, to: usize, work: &mut WriteWork) -> Result<Vec<usize>, WriteError> {
        let lo = self.refs.partition_point(|(at, _)| *at < from);
        let hi = self.refs.partition_point(|(at, _)| *at < to);
        work.order_steps = work.order_steps.saturating_add(2);
        let mut last: Vec<usize> = Vec::new();
        for &(_, def) in self.refs.get(lo..hi).unwrap_or_default() {
            work.order_steps = work.order_steps.saturating_add(1);
            let i = def as usize;
            let Some(slot) = self.live.get_mut(i) else { continue };
            *slot -= 1;
            if *slot <= 0 && self.total.get(i).is_some_and(|t| *t > 0) && !self.removed.get(i).copied().unwrap_or(true) {
                last.try_reserve(1).map_err(|_| starved("the styles a unit taken out named", last.len()))?;
                last.push(i);
            }
        }
        Ok(last)
    }

    /// The styles to take out: each that something named in the file as it was and nothing names now, not yet removed.
    pub(crate) fn orphans(&self) -> Vec<usize> {
        (0..self.defs.len())
            .filter(|i| {
                self.total.get(*i).is_some_and(|t| *t > 0)
                    && self.live.get(*i).is_some_and(|l| *l <= 0)
                    && !self.removed.get(*i).copied().unwrap_or(true)
            })
            .collect()
    }

    pub(crate) fn mark_removed(&mut self, i: usize) {
        if let Some(slot) = self.removed.get_mut(i) {
            *slot = true;
        }
    }
}

/// The references to automatic styles in a part: how many names each of `defs`, and where, sorted by place (the offset of the value). A reference is
/// every attribute whose value is the name of an automatic style, but the `style:name` of its own definition: every attribute of every vocabulary
/// that could name a style (`draw:style-name`, `draw:text-style-name`, `text:style-name`, `style:parent-style-name`, `presentation:style-name`, ...).
/// A coincidence of values counts too: a style that a stray value keeps is kept, and a style that a stray value makes look shared is cloned, which
/// are the safe errors.
pub(crate) fn count_refs(
    bytes: &[u8],
    defs: &[StyleDef],
    prefixes: &HashSet<String>,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<Refs, WriteError> {
    work.charge_scan(bytes.len(), limits)?;
    let mut by_name: HashMap<&str, Vec<u32>> = HashMap::new();
    by_name.try_reserve(defs.len()).map_err(|_| starved("the automatic styles of a part", defs.len()))?;
    for (i, d) in defs.iter().enumerate() {
        by_name.entry(d.name.as_str()).or_default().push(u32::try_from(i).unwrap_or(u32::MAX));
    }
    let longest = defs.iter().map(|d| d.name.len()).max().unwrap_or(0);
    // Names of the form a new style's name takes (a prefix of a series and a number) that some attribute holds, whatever style it names or none: a
    // new name is never one of them, or the elements that name it, a style the file lacks, would come to name the new style (the fuzz target's second
    // finding: two shapes on a style `gr4` the file did not define, and a new style given that name).
    let mut dangling: HashSet<String> = HashSet::new();
    let mut total = vec![0u32; defs.len()];
    let mut refs: Vec<(usize, u32)> = Vec::new();
    let mut spans: Vec<AttrSpan> = Vec::new();
    let mut container = Work::default();
    let result = scan_tags(bytes, &limits.container.xml, &mut container, |tag| -> Result<(), WriteError> {
        if tag.kind == TagKind::Close {
            return Ok(());
        }
        spans.clear();
        work.charge_attribute_bytes(tag.end - tag.start)?;
        if tag_attributes(bytes, tag.start, tag.end, &mut spans).is_none() {
            return Err(WriteError::Mismatch("a start tag the writer cannot read the attributes of"));
        }
        for a in &spans {
            let Some(raw) = bytes.get(a.value.0..a.value.1) else { continue };
            if bytes.get(a.name.0..a.name.1).is_some_and(|n| n == b"xmlns" || n.starts_with(b"xmlns:")) {
                continue;
            }
            // One rule for every value, whatever its length: a value is looked up as it reads (references resolved), and one longer than any
            // style's name, as written and with no reference in it, cannot be a name and costs nothing but its look. A name over any cap is
            // counted like any other (a cap here counted a long name's references as none, and the style was edited in place while shared or
            // taken out while named).
            let has_reference = raw.contains(&b'&');
            if !has_reference
                && raw.len() <= 64
                && raw.last().is_some_and(u8::is_ascii_digit)
                && let Some((prefix, _)) = std::str::from_utf8(raw).ok().and_then(split_number)
                && prefixes.contains(prefix)
            {
                dangling.try_reserve(1).map_err(|_| starved("the names the part holds", dangling.len()))?;
                dangling.insert(String::from_utf8_lossy(raw).into_owned());
            }
            if !has_reference && raw.len() > longest {
                continue;
            }
            let text = if has_reference { crate::package::unescape(raw) } else { String::from_utf8_lossy(raw).into_owned() };
            let Some(hits) = by_name.get(text.as_str()) else { continue };
            for &i in hits {
                // The `style:name` of the definition is no reference to it.
                if defs.get(i as usize).is_some_and(|d| d.name_value == a.value) {
                    continue;
                }
                if refs.len() >= MOST_REFERENCES {
                    return Err(WriteError::Limit { what: "references to automatic styles in a part", max: MOST_REFERENCES as u64 });
                }
                refs.try_reserve(1).map_err(|_| starved("the references to the automatic styles of a part", refs.len()))?;
                refs.push((a.value.0, i));
                if let Some(slot) = total.get_mut(i as usize) {
                    *slot = slot.saturating_add(1);
                }
            }
        }
        Ok(())
    });
    work.package.scan_events = work.package.scan_events.saturating_add(container.xml_events);
    match result {
        Ok(()) => {}
        Err(diacraft_container::xml_scan::ScanError::Visit(e)) => return Err(e),
        Err(diacraft_container::xml_scan::ScanError::Xml(e)) => {
            return Err(WriteError::Original(crate::OdgError::Xml { part: "content.xml".to_owned(), error: e }));
        }
    }
    refs.sort_unstable();
    Ok((total, refs, dangling))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/styling/styles/style_book/tests.rs"]
mod tests;
