//! The styles of a copy: which of the source's a master reaches, and where each of them goes in the target. One [`Styles`] is kept for all the masters of
//! a copy, so a style that many masters reach is read, hashed and compared once.

use std::collections::hash_map::{Entry, RandomState};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::hash::{BuildHasher, Hash, Hasher};
use std::sync::Arc;

use diacraft_doc::{Document, Links, MAX_STYLES, SharedVec, Sheet, Style};

use super::fingerprint::Fingerprint;
use super::meter::Meter;
use super::print::Print;
use super::{Refusal, StyleMap, Survey, remap_sheet, without};

/// What the styles of one copy have cost already. Sources that hold one list of style sheets (a stencil read a master at a time gives each master with the styles of
/// its file) share what was read of it; a source with another list starts again. A refusal ends the copy: it is not asked again.
#[derive(Default)]
pub(super) struct Styles {
    /// The source's list of styles, and its styles by `ID` (the first of two with one `ID` is the one found, as everywhere), made when a master first reaches one.
    source: Option<SourceStyles>,
    /// The `ID` in the target of each style of the source brought or found so far.
    brought: HashMap<u32, u32>,
    /// The target's styles, made when a style is first looked for among them.
    target: Option<Target>,
}

/// The styles of the target.
struct Target {
    by_name: HashMap<StyleName, Vec<Arc<Style>>>,
    /// Of each name looked for, the styles of that name by definition.
    hashed: HashMap<StyleName, ByPrint>,
    random: RandomState,
    /// The `ID` the next style added gets.
    next: u32,
}

/// The styles one master's links reach.
#[derive(Default)]
pub(super) struct Reached {
    /// Those not brought yet, dependencies before the styles that are based on them.
    order: Vec<u32>,
    /// Those the copy brought before, where the walk ends.
    held: Vec<u32>,
}

/// A source's list of style sheets, and its styles by `ID`.
type SourceStyles = (SharedVec<Arc<Style>>, HashMap<u32, Arc<Style>>);

/// A style's names: what two styles must share to be the same one.
type StyleName = (Option<Arc<str>>, Option<Arc<str>>);

/// Styles by the hash of their definition.
type ByPrint = HashMap<u64, Vec<Arc<Style>>>;

impl Styles {
    /// The styles the survey's links reach in `from`. Iterative. A link to a style that is not there ends where it is; a cycle is cut where it closes; a style the
    /// copy has brought ends the walk, with all it is based on. The sheets of the styles are surveyed on the way (their colours and faces).
    pub(super) fn reach(&mut self, from: &Document, roots: &BTreeSet<u32>, sv: &mut Survey) -> Result<Reached, Refusal> {
        let mut reached = Reached::default();
        if roots.iter().all(|r| *r == 0) {
            return Ok(reached);
        }
        if !self.source.as_ref().is_some_and(|(list, _)| list.is_same_list_as(&from.styles)) {
            sv.meter.charge(from.styles.len())?;
            let mut by_id: HashMap<u32, Arc<Style>> = HashMap::with_capacity(from.styles.len());
            for style in from.styles.iter() {
                by_id.entry(style.id).or_insert_with(|| Arc::clone(style));
            }
            self.source = Some((from.styles.clone(), by_id));
            self.brought.clear();
        }
        let Some((_, by_id)) = self.source.as_ref() else { return Ok(reached) };
        let mut seen: HashSet<u32> = HashSet::new();
        for &root in roots {
            if root == 0 || !seen.insert(root) {
                continue;
            }
            if self.brought.contains_key(&root) {
                reached.held.push(root);
                continue;
            }
            let mut stack: Vec<(u32, u8)> = vec![(root, 0)];
            while let Some(&(id, step)) = stack.last() {
                let Some(style) = by_id.get(&id) else {
                    stack.pop();
                    continue;
                };
                if step == 0 {
                    sv.meter.charge(1)?;
                    sv.sheet(&style.sheet, &style.raw, false)?;
                    sv.kept_attrs(&style.raw)?;
                    sv.kept_parts(&style.passthrough, &[&style.raw])?;
                }
                if step < 3 {
                    if let Some(top) = stack.last_mut() {
                        top.1 = step + 1;
                    }
                    let links = style.sheet.links;
                    let dependency = match step {
                        0 => links.line,
                        1 => links.fill,
                        _ => links.text,
                    };
                    if let Some(d) = dependency
                        && d != 0
                        && seen.insert(d)
                    {
                        if self.brought.contains_key(&d) {
                            reached.held.push(d);
                        } else {
                            stack.push((d, 0));
                        }
                    }
                    continue;
                }
                stack.pop();
                reached.order.push(id);
            }
        }
        Ok(reached)
    }

    /// The styles of `reached`, as the source holds them.
    pub(super) fn sources(&self, reached: &Reached) -> Vec<Arc<Style>> {
        reached.order.iter().filter_map(|id| self.source.as_ref()?.1.get(id).map(Arc::clone)).collect()
    }

    /// Where the styles of `reached` go in the target: each found by name and definition, else added under the next free `ID`. A style's dependencies come first in
    /// `reached`, so its links are mapped when its turn comes. **The target's styles of a name are hashed by definition once, the first time a style of that name is
    /// looked for, and charged to the meter**, so each style is compared with the one or two of the target's that hash as it does and not with every style of its name
    /// (65,536 styles of one name against a chain of 20,000 would be a billion comparisons of sheets). → the map for the links of the master, and the styles to add,
    /// which the caller adds: the next master of the copy finds them in the target.
    pub(super) fn plan(
        &mut self,
        doc: &Document,
        reached: &Reached,
        roots: &BTreeSet<u32>,
        colours: &HashMap<u32, u32>,
        meter: &mut Meter,
    ) -> Result<(StyleMap, Vec<Style>), Refusal> {
        let mut map: StyleMap = HashMap::new();
        for root in roots {
            map.insert(*root, None);
        }
        for id in &reached.held {
            map.insert(*id, self.brought.get(id).copied());
        }
        let mut added: Vec<Style> = Vec::new();
        let Some((_, by_id)) = self.source.as_ref().filter(|_| !reached.order.is_empty()) else { return Ok((map, added)) };
        let target = match self.target.take() {
            Some(target) => target,
            None => target_of(doc, meter)?,
        };
        let target = self.target.insert(target);
        let recolours = colours.iter().any(|(a, b)| a != b);
        let mut fresh: Vec<(u64, Arc<Style>)> = Vec::new();
        for &id in &reached.order {
            let Some(style) = by_id.get(&id) else { continue };
            meter.charge(1)?;
            let links = Links {
                line: link_in(&map, style.sheet.links.line),
                fill: link_in(&map, style.sheet.links.fill),
                text: link_in(&map, style.sheet.links.text),
            };
            let sheet = remap_sheet(&style.sheet, links, recolours.then_some(colours), meter)?;
            let name: StyleName = (style.name_u.clone(), style.name.clone());
            if let Entry::Vacant(slot) = target.hashed.entry(name.clone()) {
                let mut group = ByPrint::new();
                for candidate in target.by_name.get(&name).into_iter().flatten() {
                    let print = fingerprint(&target.random, &candidate.sheet);
                    meter.charge(print.cost())?;
                    group.entry(print.hash).or_default().push(Arc::clone(candidate));
                }
                slot.insert(group);
            }
            let print = fingerprint(&target.random, &sheet);
            meter.charge(print.cost())?;
            // Each comparison is charged what it can cost, the nodes of the sheet compared and its text (a formula's source, a kept attribute's value) at a
            // unit for 32 bytes: a bucket of sheets that hash alike is told apart by `==`, which is a pass over both, so a bucket cannot be made large and
            // free, nor its sheets long and free.
            let mut found = None;
            for candidate in target.hashed.get(&name).and_then(|group| group.get(&print.hash)).into_iter().flatten() {
                meter.charge(print.cost())?;
                crate::tally::stencil::sheet_compared();
                if *candidate.sheet == *sheet {
                    found = Some(candidate.id);
                    break;
                }
            }
            let mapped = match found {
                Some(existing) => existing,
                None => {
                    if doc.styles.len().saturating_add(added.len()) >= MAX_STYLES {
                        return Err(Refusal::Limit("styles"));
                    }
                    let new_id = target.next;
                    target.next = target.next.checked_add(1).ok_or(Refusal::Limit("style ids"))?;
                    // The copy's `ID` is the one it is given: the text of the stencil's (`ID="03"`) is not kept, or a save would write it.
                    let copy = Style {
                        id: new_id,
                        name: style.name.clone(),
                        name_u: style.name_u.clone(),
                        sheet,
                        raw: without(&style.raw, &["ID"]),
                        passthrough: style.passthrough.clone(),
                        // A style's slot is left with the stencil: what its file held beside the style sheet is that file's. The master's own slot is brought in, and charged to
                        // the meter before it is kept (`Survey::master_slot`).
                        ext: Default::default(),
                    };
                    fresh.push((print.hash, Arc::new(copy.clone())));
                    added.push(copy);
                    new_id
                }
            };
            map.insert(id, Some(mapped));
            self.brought.insert(id, mapped);
        }
        // Two styles of one master that are alike are both added, as the stencil holds two; a later master's finds the first.
        for (hash, style) in fresh {
            let name: StyleName = (style.name_u.clone(), style.name.clone());
            if let Some(group) = target.hashed.get_mut(&name) {
                group.entry(hash).or_default().push(Arc::clone(&style));
            }
            target.by_name.entry(name).or_default().push(style);
        }
        Ok((map, added))
    }
}

/// The styles of `doc`, by name.
fn target_of(doc: &Document, meter: &mut Meter) -> Result<Target, Refusal> {
    meter.charge(doc.styles.len())?;
    let mut by_name: HashMap<StyleName, Vec<Arc<Style>>> = HashMap::new();
    for style in doc.styles.iter() {
        by_name.entry((style.name_u.clone(), style.name.clone())).or_default().push(Arc::clone(style));
    }
    let next = doc.styles.iter().map(|s| s.id).max().map_or(Some(1), |h| h.checked_add(1)).ok_or(Refusal::Limit("style ids"))?.max(1);
    Ok(Target { by_name, hashed: HashMap::new(), random: RandomState::new(), next })
}

fn link_in(map: &StyleMap, link: Option<u32>) -> Option<u32> {
    match link {
        None => None,
        Some(0) => Some(0),
        Some(id) => map.get(&id).copied().flatten(),
    }
}

/// A hash of **everything `Sheet == Sheet` compares**, and how many nodes it visited and bytes of text it hashed: the links, the sheet's kept attributes and elements, its cells
/// (each by formula, value, unit, error, kept attributes and kept content), its sections and rows with their keys, flags, names, kept attributes and
/// elements, and their cells. Two sheets that are equal hash alike, and two that differ in anything the comparison looks at land together only by
/// chance, so a bucket holds the one or two sheets that are the same and not every sheet of a name (a hash that left out the kept attributes put 45,000
/// styles that differed only there in one bucket, 9e8 comparisons).
fn fingerprint(random: &RandomState, sheet: &Sheet) -> Print {
    crate::tally::stencil::sheet_fingerprinted();
    let mut f = Fingerprint { h: random.build_hasher(), nodes: 1, bytes: 0 };
    (sheet.links.line, sheet.links.fill, sheet.links.text).hash(&mut f.h);
    f.attrs(&sheet.raw);
    f.kept(&sheet.passthrough);
    for (name, cell) in &sheet.cells {
        f.cell(name.as_str(), cell);
    }
    for section in &sheet.sections {
        f.text(section.name.as_str());
        (section.ix, section.del).hash(&mut f.h);
        f.attrs(&section.raw);
        f.kept(&section.passthrough);
        f.nodes += 1;
        for (name, cell) in &section.cells {
            f.cell(name.as_str(), cell);
        }
        for row in &section.rows {
            (row.ix, row.del).hash(&mut f.h);
            f.maybe(row.name.as_deref());
            f.maybe(row.local_name.as_deref());
            f.maybe(row.row_type.as_deref());
            f.attrs(&row.raw);
            f.kept(&row.passthrough);
            f.nodes += 1;
            for (name, cell) in &row.cells {
                f.cell(name.as_str(), cell);
            }
        }
    }
    Print { hash: f.h.finish(), nodes: f.nodes, bytes: f.bytes }
}
