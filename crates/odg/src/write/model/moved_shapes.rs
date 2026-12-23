//! The styles of a shape that is on a page of the other part of the package than the one it was read from (`docs/diacraft-format.md` 3.15).
//!
//! A shape names automatic styles of the part it was read from ([`OdfShape::in_styles`](diacraft_doc::OdfShape::in_styles)), and each part of a package holds its own. A shape copied or moved between a page and a background page is
//! written in the other part, where those names find nothing, or a style that says something else. So **the drawing is settled before the parts are made** ([`settled`]): the styles that such a
//! shape names, and those that these name, are held for the part that holds it as well. Each keeps its name where that is free there, and else takes one that no style of the drawing has, which the
//! shape then names. The styles that were read from either part stay where they were.
//!
//! **Cost**: one look at each shape where none has moved. Otherwise a few at each shape and at each element and attribute it kept, and one or two at each style that a moved shape reaches.

mod of_part;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, KeptStyle, MAX_SHAPE_DEPTH, OdfDoc, RawAttrs, RawElement, Shape, ShapeList};

use super::element_total;
use super::style_refs::{NewName, References};
use crate::Limits;
use crate::read::kept::odfdoc::kind_of;
use crate::write::markup::kept::free_prefixes;
use crate::write::markup::scan::{Fam, PartKind};
use crate::write::styling::styles::Names;
use crate::write::{WriteError, WriteWork};
use of_part::{Key, OfPart, kind_in};

/// The styles of a drawing as each part holds them, and what the walks through its shapes need.
struct Drawing<'d> {
    doc: &'d Document,
    odf: &'d OdfDoc,
    content: OfPart<'d>,
    styles: OfPart<'d>,
    /// The prefixes that mean one thing in one part and another, or nothing, in the other.
    apart: HashSet<&'d str>,
    limits: &'d Limits,
}

/// A style that a shape which has moved names, or a style of its.
struct Reached<'d> {
    key: Key<'d>,
    /// The styles it names, by their places among those reached.
    names: Vec<usize>,
    /// Whether a shape that stands in the part it was read from names it: in the part that holds it, and in the one the moved shape is in.
    named_at_home: bool,
    named_there: bool,
    /// The part the moved shape is in has it as it is.
    held_there: bool,
    /// The name it takes there, when its own is another style's.
    renamed: Option<Arc<str>>,
}

/// What the part `part` takes for the shapes that have moved to it.
struct Change<'d> {
    part: PartKind,
    /// The styles to add.
    styles: Vec<KeptStyle>,
    renamed: HashMap<Key<'d>, Arc<str>>,
    /// The styles it has already, which the moved shapes name.
    held: HashSet<Key<'d>>,
    /// What the shapes of the other part kept of their own styles, where no shape that is still there names it.
    gone: Vec<(Key<'d>, &'d KeptStyle)>,
}

impl<'d> Drawing<'d> {
    fn part(&self, part: PartKind) -> &OfPart<'d> {
        match part {
            PartKind::Content => &self.content,
            PartKind::Styles => &self.styles,
        }
    }

    /// The walk through what names styles of `part`.
    fn references<'r>(&'r self, part: PartKind, each: &'r mut dyn FnMut(&'static str, &str) -> NewName, work: &'r mut WriteWork) -> References<'r> {
        References { bound: &self.part(part).bound, each, limits: self.limits, work }
    }

    /// Every shape that holds what a file said, with the part it was read from and the part it is in.
    fn shapes(&self) -> impl Iterator<Item = (&'d Shape, PartKind, PartKind)> {
        self.doc.pages.iter().flat_map(|page| {
            let part = part_of(page.background);
            page.shapes.walk().filter_map(move |(shape, _)| Some((&**shape, read_from(shape)?, part)))
        })
    }

    /// What `part` takes for the shapes that have moved to it. `names` is made when a style first takes a new name.
    fn change(&self, part: PartKind, names: &mut Option<Names>, work: &mut WriteWork) -> Result<Change<'d>, WriteError> {
        let from = other(part);
        let (home, there) = (self.part(from), self.part(part));
        let mut reached = self.reach(from, work)?;
        self.look_at_the_others(from, &mut reached, work)?;
        self.name_anew(from, &mut reached, names, work)?;
        let renamed: HashMap<_, _> = reached.iter().filter_map(|style| Some((style.key, Arc::clone(style.renamed.as_ref()?)))).collect();
        let mut change = Change { part, styles: Vec::new(), renamed, held: HashSet::new(), gone: Vec::new() };
        for style in &reached {
            if style.held_there {
                change.held.insert(style.key);
            }
            for kept in home.get(style.key).iter().copied() {
                let of_its_shapes = matches!(style.key.0, "graphic" | "paragraph" | "text") && kept.family.starts_with("auto");
                if of_its_shapes && !style.named_at_home {
                    change.gone.push((style.key, kept));
                }
                if !style.held_there {
                    change.styles.push(self.put_there(kept, style, (home, there), &change.renamed, work)?);
                }
            }
        }
        Ok(change)
    }

    /// The styles of the part `from` that the shapes which have left it name, and those that these name in turn.
    fn reach(&self, from: PartKind, work: &mut WriteWork) -> Result<Vec<Reached<'d>>, WriteError> {
        let home = self.part(from);
        let mut reached: Vec<Reached<'d>> = Vec::new();
        let mut places: HashMap<Key<'d>, usize> = HashMap::new();
        let mut meet = |reached: &mut Vec<Reached<'d>>, kind: &'static str, name: &str| {
            let style: &'d KeptStyle = home.get((kind, name)).first().copied()?;
            let key: Key<'d> = (kind, &*style.name);
            let place = *places.entry(key).or_insert(reached.len());
            if place == reached.len() {
                reached.push(Reached { key, names: Vec::new(), named_at_home: false, named_there: false, held_there: false, renamed: None });
            }
            Some(place)
        };
        let mut named = |kind: &'static str, name: &str| -> NewName {
            meet(&mut reached, kind, name);
            None
        };
        let mut references = self.references(from, &mut named, work);
        for (shape, _, _) in self.shapes().filter(|(_, read, part)| *read == from && part != read) {
            references.shape(shape)?;
        }
        let mut next = 0;
        while let Some(key) = reached.get(next).map(|style| style.key) {
            let mut names = Vec::new();
            for style in home.get(key) {
                let mut named = |kind: &'static str, name: &str| -> NewName {
                    names.extend(meet(&mut reached, kind, name));
                    None
                };
                self.references(from, &mut named, work).style(&style.element, key.0)?;
            }
            if let Some(style) = reached.get_mut(next) {
                style.names = names;
            }
            next += 1;
        }
        Ok(reached)
    }

    /// Notes which of `reached`, styles of the part `from`, have a name that the shapes give which stand in the part they were read from.
    fn look_at_the_others(&self, from: PartKind, reached: &mut [Reached<'d>], work: &mut WriteWork) -> Result<(), WriteError> {
        let places: HashMap<Key<'_>, usize> = reached.iter().enumerate().map(|(at, style)| (style.key, at)).collect();
        for (shape, read, _) in self.shapes().filter(|(_, read, part)| part == read) {
            let mut named = |kind: &'static str, name: &str| -> NewName {
                if let Some(style) = places.get(&(kind, name)).and_then(|at| reached.get_mut(*at)) {
                    let slot = if read == from { &mut style.named_at_home } else { &mut style.named_there };
                    *slot = true;
                }
                None
            };
            self.references(read, &mut named, work).shape(shape)?;
        }
        Ok(())
    }

    /// Finds which of `reached`, styles of the part `from`, the other part has, and gives a new name to each whose own is another style's there, and to each that names one of these.
    fn name_anew(&self, from: PartKind, reached: &mut [Reached<'d>], names: &mut Option<Names>, work: &mut WriteWork) -> Result<(), WriteError> {
        if reached.is_empty() {
            return Ok(());
        }
        let (home, there) = (self.part(from), self.part(other(from)));
        let held = self.odf.styles.iter().filter_map(|style| Some((style.family.strip_prefix("common:")?, &*style.name)));
        let sheets = self.doc.styles.iter().filter_map(|style| {
            let odf = &style.ext.get()?.odf;
            Some((odf.family.as_deref()?, odf.name.as_deref()?))
        });
        let common: HashSet<Key<'_>> = held.chain(sheets).map(|(kind, name)| (kind_of(kind), name)).collect();
        let mut waiting: Vec<usize> = Vec::new();
        let mut named_by: Vec<Vec<usize>> = vec![Vec::new(); reached.len()];
        for (at, style) in reached.iter_mut().enumerate() {
            let has = !there.get(style.key).is_empty();
            style.held_there = has && there.says(style.key, home.get(style.key));
            // What is there and names it means another style: the one it finds, a common one, or one it does not find.
            if !style.held_there && (has || style.named_there || common.contains(&style.key)) {
                waiting.push(at);
            }
            for inner in &style.names {
                if let Some(list) = named_by.get_mut(*inner) {
                    list.push(at);
                }
            }
        }
        while let Some(at) = waiting.pop() {
            let outer = named_by.get(at).map(Vec::as_slice).unwrap_or_default();
            work.charge_steps(outer.len().saturating_add(1))?;
            let Some(style) = reached.get_mut(at).filter(|style| style.renamed.is_none()) else { continue };
            style.held_there = false;
            let family = family_of(style.key.0);
            let names = match names {
                Some(names) => names,
                None => names.insert(self.names(work)?),
            };
            style.renamed = Some(Arc::from(names.next(family)));
            // A style that both parts have alike, and that names this one, says another thing there now.
            waiting.extend(outer.iter().filter(|outer| reached.get(**outer).is_some_and(|style| style.held_there)));
        }
        Ok(())
    }

    /// The names that the drawing has: of its styles, and those its shapes give.
    fn names(&self, work: &mut WriteWork) -> Result<Names, WriteError> {
        let mut names = Names::default();
        work.charge_steps(self.odf.styles.len())?;
        names.add_all(self.odf.styles.iter().map(|style| (family_of(kind_of(kind_in(style))), &*style.name)));
        let mut taken: Vec<String> = self.doc.styles.iter().filter_map(|style| Some(style.ext.get()?.odf.name.as_deref()?.to_owned())).collect();
        for (shape, read, _) in self.shapes() {
            let mut named = |_: &'static str, name: &str| -> NewName {
                taken.push(name.to_owned());
                None
            };
            self.references(read, &mut named, work).shape(shape)?;
        }
        names.avoid(&taken);
        Ok(names)
    }

    /// The style `kept` of the part `home` as the part `there` holds it: in its container there, by its name there, and naming the styles by the names they have there.
    fn put_there(
        &self,
        kept: &KeptStyle,
        style: &Reached<'d>,
        (home, there): (&OfPart<'d>, &OfPart<'d>),
        renamed: &HashMap<Key<'d>, Arc<str>>,
        work: &mut WriteWork,
    ) -> Result<KeptStyle, WriteError> {
        let mut named = |kind: &'static str, name: &str| renamed.get(&(kind, name)).cloned();
        let mut walk = References { bound: &home.bound, each: &mut named, limits: self.limits, work };
        let mut element = walk.style(&kept.element, style.key.0)?.map_or_else(|| Arc::clone(&kept.element), Arc::new);
        // The prefixes that mean another thing there are declared on the style.
        let free = if self.apart.is_empty() { None } else { free_prefixes(&element) }.unwrap_or_default();
        work.charge_steps(free.steps)?;
        let mut declared: Vec<(String, &str)> = Vec::new();
        let mut size = element_total(&element, usize::MAX).unwrap_or(usize::MAX);
        for prefix in free.prefixes.iter().filter(|prefix| self.apart.contains(prefix.as_str())) {
            let Some(uri) = home.bound.get(prefix.as_str()) else { continue };
            size = size.saturating_add(prefix.len()).saturating_add(uri.len());
            declared.push((if prefix.is_empty() { "xmlns".to_owned() } else { format!("xmlns:{prefix}") }, uri));
        }
        if style.renamed.is_some() || !declared.is_empty() {
            work.charge_copy(size, self.limits)?;
            element = Arc::new(with_head(&element, &declared, style.renamed.as_deref()));
        }
        let [named, whole] = there.containers;
        let container = if kept.family.starts_with("auto") { named } else { whole };
        let name = style.renamed.as_ref().unwrap_or(&kept.name);
        Ok(KeptStyle { family: Arc::from(format!("{container}:{}", kind_in(kept))), name: Arc::clone(name), element })
    }

    /// Gives the shapes that have moved the names of `change` for the styles they name: those of `shapes`, a page's or a group's, and of the groups in it down to `levels` levels.
    fn rename(&self, shapes: &mut ShapeList, change: &Change<'d>, levels: usize, work: &mut WriteWork) -> Result<(), WriteError> {
        let from = other(change.part);
        let mut named = |kind: &'static str, name: &str| change.renamed.get(&(kind, name)).cloned();
        work.charge_steps(shapes.len())?;
        for at in 0..shapes.len() {
            let Some(shape) = shapes.get(at) else { continue };
            let made = if read_from(shape) == Some(from) { self.references(from, &mut named, work).shape(shape)? } else { None };
            let group = levels > 0 && !shape.children.is_empty();
            if made.is_none() && !group {
                continue;
            }
            let Some(slot) = shapes.get_mut(at) else { continue };
            if let Some(made) = made {
                *slot = Arc::new(made);
            }
            if group {
                self.rename(&mut Arc::make_mut(slot).children, change, levels.saturating_sub(1), work)?;
            }
        }
        Ok(())
    }
}

/// `doc` with each shape naming styles that the part it is in has: `None` when that is so already.
pub(super) fn settled(doc: &Document, limits: &Limits, work: &mut WriteWork) -> Result<Option<Document>, WriteError> {
    let Some(odf) = doc.ext.get().map(|data| &data.odf).filter(|odf| !odf.styles.is_empty()) else { return Ok(None) };
    let mut moved_to = HashSet::new();
    for page in &doc.pages {
        let part = part_of(page.background);
        for (shape, _) in page.shapes.walk() {
            work.charge_steps(1)?;
            if read_from(shape).is_some_and(|from| from != part) {
                moved_to.insert(part);
            }
        }
    }
    if moved_to.is_empty() {
        return Ok(None);
    }
    work.charge_steps(odf.styles.len().saturating_mul(2))?;
    let (content, styles) = (OfPart::of(odf, PartKind::Content), OfPart::of(odf, PartKind::Styles));
    let bound = content.bound.keys().chain(styles.bound.keys()).copied();
    let apart = bound.filter(|prefix| content.bound.get(prefix) != styles.bound.get(prefix)).collect();
    let drawing = Drawing { doc, odf, content, styles, apart, limits };
    let mut names = None;
    let mut changes = Vec::new();
    for part in [PartKind::Content, PartKind::Styles] {
        if moved_to.contains(&part) {
            changes.push(drawing.change(part, &mut names, work)?);
        }
    }
    if changes.iter().all(|change| change.styles.is_empty() && change.gone.is_empty() && change.renamed.is_empty()) {
        return Ok(None);
    }
    let mut model = doc.clone();
    for change in changes.iter().filter(|change| !change.renamed.is_empty()) {
        for at in 0..model.pages.len() {
            if let Some(page) = model.pages.get_mut(at).filter(|page| part_of(page.background) == change.part) {
                drawing.rename(&mut Arc::make_mut(page).shapes, change, MAX_SHAPE_DEPTH, work)?;
            }
        }
    }
    let mut gone: HashSet<(&str, &str)> = HashSet::new();
    for change in &changes {
        // What a shape names that has moved the other way is not gone.
        let named = |key: &Key<'_>| changes.iter().any(|back| back.part != change.part && back.held.contains(key));
        gone.extend(change.gone.iter().filter(|(key, _)| !named(key)).map(|(_, style)| (&*style.family, &*style.name)));
    }
    let styles = &mut model.ext.make_mut().odf.styles;
    styles.retain(|style| !gone.contains(&(&*style.family, &*style.name)));
    styles.extend(changes.iter().flat_map(|change| change.styles.iter().cloned()));
    Ok(Some(model))
}

/// The part that the shapes of a page are written in.
fn part_of(background: bool) -> PartKind {
    if background { PartKind::Styles } else { PartKind::Content }
}

fn other(part: PartKind) -> PartKind {
    part_of(part == PartKind::Content)
}

/// The part that `shape` was read from: `None` for one that holds nothing a file said, which names no style.
fn read_from(shape: &Shape) -> Option<PartKind> {
    shape.holds_odf().then(|| part_of(shape.ext.get().is_some_and(|data| data.odf.in_styles)))
}

fn family_of(kind: &str) -> Fam {
    match kind {
        "graphic" => Fam::Graphic,
        "paragraph" => Fam::Paragraph,
        "text" => Fam::Text,
        "list-style" => Fam::List,
        "drawing-page" => Fam::DrawingPage,
        _ => Fam::Other,
    }
}

/// The style `el` with the declarations `declared`, and called `name` when it takes another name.
fn with_head(el: &RawElement, declared: &[(String, &str)], name: Option<&str>) -> RawElement {
    let is_name = |key: &str| key.split_once(':').is_some_and(|(prefix, local)| prefix != "xmlns" && local == "name");
    let own = el.attrs.iter().map(|(key, value)| (key, name.filter(|_| is_name(key)).unwrap_or(value)));
    let attrs = RawAttrs::from_pairs(declared.iter().map(|(key, uri)| (key.as_str(), *uri)).chain(own));
    RawElement { name: Arc::clone(&el.name), attrs, children: el.children.clone() }
}
