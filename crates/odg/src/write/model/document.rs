//! The document's own data written into `content.xml` and `styles.xml` of the package made, so that the splice sees a file that has it.
//!
//! The named definitions (markers, gradients, hatches, dashes, fill images) go in `office:styles` as read, each fill image's picture as the package
//! entry its `xlink:href` names ([`fill_image`], [`FillNames`]). The layer set is the model's list of layers. The other style families the reader
//! kept whole go in the container their family names ([`kept_container`]), in ODF 1.4's form ([`super::forms`]); the shapes' automatic styles go with
//! the shapes, but for those nothing names. The pages the `.odg` reader made are written as the elements they were, their master pages in place of
//! the package's own. Each piece is taken from the cap of a kept part ([`super::containers`]) and charged by its size before it is made; a piece
//! whose prefix nothing binds where it goes is left out and counted.
mod args;
mod fill_names;
mod left;
mod put_phases;

use std::collections::HashSet;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{Definition, Document, Kept, KeptStyle, OdfDoc, Page, RawElement, RawNode, Shape};
use diacraft_sheetxml::passthrough::{node_to_tree, to_tree};

use super::{WORDS_KEPT, WORDS_NAMES, element_total, head_total, node_total};
use crate::limits::Limits;
/// The office namespace, of an inline picture's `office:binary-data`.
use crate::ns::OFFICE as OFFICE_URI;
use crate::write::markup::kept::{Bindings, binds, declaration_ok, declared_by, free_of, free_prefixes, is_qname};
use crate::write::markup::scan::{Fam, PartKind};
use crate::write::{WriteError, WriteWork};
use args::PutMasterPages;
pub(crate) use fill_names::FillNames;
pub(crate) use left::Left;

/// The most the model's definitions, styles and pages come to in one part, in bytes of markup (a part the reader reads is no larger).
const MOST: usize = 16 * 1024 * 1024;

/// The family of a master page the reader kept whole (`read/document/pages.rs`).
const MASTER_FAMILY: &str = "master:master-page";

/// The XLink namespace, of a fill image's `xlink:href`.
const XLINK_URI: &str = "http://www.w3.org/1999/xlink";

/// The URI `prefix` is bound to on `el` (its own declarations first) or where `bindings` are in force.
fn uri_on<'a>(el: &'a El, bindings: &'a Bindings, prefix: &str) -> Option<&'a str> {
    let own = el.attrs.iter().rev().find(|(k, _)| k.strip_prefix("xmlns:") == Some(prefix)).map(|(_, v)| v.as_str());
    own.or_else(|| bindings.get(prefix).map(String::as_str))
}

/// Whether `name`, on `el` where `bindings` are in force, is `local` of the namespace `uri`.
fn named(el: &El, bindings: &Bindings, name: &str, uri: &str, local_name: &str) -> bool {
    name.split_once(':').is_some_and(|(p, l)| l == local_name && uri_on(el, bindings, p) == Some(uri))
}

/// The media type of the manifest's row for the fill picture read from `name`: the row the model holds for it, else the type the picture's bytes say, else the one its name says.
fn fill_media(doc: &Document, name: &str, bytes: &[u8]) -> String {
    let held = doc.ext.get().and_then(|d| d.odf.manifest_rows.iter().find(|(n, _)| &**n == name).map(|(_, a)| a));
    if let Some(media) = held.and_then(|attrs| attrs.iter().find(|(k, _)| local(k) == "media-type").map(|(_, v)| v)).filter(|m| !m.is_empty()) {
        return media.to_owned();
    }
    match crate::package::picturetype::picture_kind(bytes) {
        Some(kind) => kind.media.to_owned(),
        None => crate::write::media_for(name).to_owned(),
    }
}

/// A fill image definition as the package made holds it, bounded and charged as [`tree`] makes a kept element (`None`: a prefix it uses is bound nowhere where it goes, left out and counted by
/// the caller), and whether a picture's entry goes with it: **its `xlink:href` names the entry the bytes are written as** (the href as read when it names that entry, set to it when it does not,
/// and put in with the attributes the schema asks for when the definition held its picture inline), and inline data is taken out, since the entry holds the bytes.
///
/// A definition whose bytes the model does not hold (an address outside the package, a picture past the media budget) is written as it was read.
fn fill_image(
    definition: &Definition,
    doc: &Document,
    bindings: &Bindings,
    names: &mut FillNames,
    work: &mut WriteWork,
    limits: &Limits,
    left: &mut usize,
) -> Result<Option<El>, WriteError> {
    let Some(mut made) = tree(&definition.element, bindings, work, limits, left)? else { return Ok(None) };
    let Some(bytes) = definition.bytes.as_ref() else { return Ok(Some(made)) };
    let href_at = made.attrs.iter().position(|(k, _)| named(&made, bindings, k, XLINK_URI, "href"));
    let wanted = href_at.and_then(|at| made.attrs.get(at)).map(|(_, href)| {
        let decoded = crate::package::percent_decode(href);
        decoded.strip_prefix("./").unwrap_or(&decoded).to_owned()
    });
    let media = fill_media(doc, wanted.as_deref().unwrap_or_default(), bytes);
    let name = names.name_for(bytes, wanted.as_deref(), media, limits, work)?;
    // The inline data of a flat file: in a package the entry holds the bytes (ODF 1.4 Part 3 §16.42.6).
    let outer = made.attrs.clone();
    let holder = El { name: String::new(), attrs: outer, children: Vec::new() };
    made.children.retain(|n| !matches!(n, Node::El(e) if named(&holder, bindings, &e.name, OFFICE_URI, "binary-data")));
    match href_at {
        Some(_) if wanted.as_deref() == Some(name.as_str()) => {}
        Some(at) => {
            if let Some(slot) = made.attrs.get_mut(at) {
                slot.1.clone_from(&name);
            }
        }
        None => {
            let bound = bindings.iter().find(|(_, uri)| uri.as_str() == XLINK_URI).map(|(p, _)| p.clone());
            let prefix = match bound {
                Some(p) => p,
                None => {
                    made.attrs.push(("xmlns:xlink".to_owned(), XLINK_URI.to_owned()));
                    "xlink".to_owned()
                }
            };
            for (attr, value) in [("type", "simple"), ("href", name.as_str()), ("show", "embed"), ("actuate", "onLoad")] {
                let key = format!("{prefix}:{attr}");
                if !made.attrs.iter().any(|(k, _)| *k == key) {
                    made.attrs.push((key, value.to_owned()));
                }
            }
        }
    }
    work.charge_steps(made.attrs.len())?;
    Ok(Some(made))
}

/// The local name of an element or attribute name as written.
fn local(name: &str) -> &str {
    name.split_once(':').map_or(name, |(_, l)| l)
}

/// The pages the `.odg` reader made, in the model's order: a page that is not a background and names the master page it was on.
pub(crate) fn slot_pages(doc: &Document) -> Vec<&Page> {
    doc.pages.iter().filter(|p| !p.background && p.ext.get().is_some_and(|d| d.odf.master_page.is_some())).map(|p| &**p).collect()
}

/// The font faces the `.odg` reader made: what each declaration held, its attributes and its children, as the file had them (borrowed: a face is copied only once it is bounded).
fn faces(doc: &Document) -> impl Iterator<Item = &Kept> {
    doc.fonts.iter().filter_map(|face| face.ext.get().map(|d| &d.odf)).filter(|kept| !(kept.raw.is_empty() && kept.kept.is_empty()))
}

/// Whether the model holds anything for `part` that this step writes.
pub(super) fn wants(part: &str, doc: &Document) -> bool {
    let Some(held) = doc.ext.get().map(|d| &d.odf) else { return false };
    let layers = !held.layers.is_empty();
    let styles = held.styles.iter().any(|s| container_of(part, &s.family).is_some() || (part == "styles.xml" && &*s.family == MASTER_FAMILY));
    let definitions = part == "styles.xml" && !held.definitions.is_empty();
    let sheets = part == "styles.xml" && super::sheets::count(doc) > 0;
    styles || definitions || sheets || (part == "styles.xml" && layers) || !slot_pages(doc).is_empty() || faces(doc).next().is_some()
}

/// What the model holds that this step does not write: the kept styles of the shapes' own families that no shape wrote (a shape's automatic style is written with the shape:
/// **a paragraph or run style is, under the name the file gave it, while the row it rests on is as it was**, and `work` names those). The fill images are written
/// and one that is not (a prefix nothing binds) is counted where it is left out: the first count is 0, kept for the note's form.
pub(super) fn unwritten(doc: &Document, work: &mut WriteWork) -> Result<(usize, usize), WriteError> {
    let Some(held) = doc.ext.get().map(|d| &d.odf) else { return Ok((0, 0)) };
    let images = 0;
    // What a master page names is found among the styles of `content.xml` when `styles.xml` has none of the name (`kept_styles.rs`).
    let of_styles: HashSet<(&str, &str)> = held.styles.iter().filter_map(|s| Some((s.family.strip_prefix("auto-styles:")?, &*s.name))).collect();
    // A style that markup kept as it was names is held whole beside what the shapes of its name kept of it, and is written whole in its part.
    let whole: HashSet<(&str, &str, &str)> = held
        .styles
        .iter()
        .filter_map(|s| match s.family.split_once(':')? {
            ("unused", kind) => Some(("auto", kind, &*s.name)),
            ("unused-styles", kind) => Some(("auto-styles", kind, &*s.name)),
            _ => None,
        })
        .collect();
    let written = &work.written_styles;
    // An automatic style that nothing names (the one a save made, which the next has no use for) says nothing of the drawing.
    let by_name = |s: &KeptStyle| matches!(s.family.split_once(':'), Some(("auto" | "auto-styles", "graphic" | "paragraph" | "text")));
    let left: Vec<&KeptStyle> = held
        .styles
        .iter()
        .filter(|s| {
            container_of("content.xml", &s.family).is_none() && container_of("styles.xml", &s.family).is_none() && &*s.family != MASTER_FAMILY
        })
        .filter(|s| {
            let Some((container, kind)) = s.family.split_once(':') else { return true };
            let parts: &[PartKind] = match container {
                "auto-styles" => &[PartKind::Styles],
                "auto" if of_styles.contains(&(kind, &*s.name)) => &[PartKind::Content],
                "auto" => &[PartKind::Content, PartKind::Styles],
                _ => return true,
            };
            // A graphic style's kept attributes written with the style are no loss, and one held by its names alone has nothing to lose.
            !parts.iter().any(|part| match kind {
                "graphic" => written.graphics.contains(&(*part, s.name.to_string())),
                "paragraph" => written.texts.contains(&(*part, false, s.name.to_string())),
                "text" => written.texts.contains(&(*part, true, s.name.to_string())),
                _ => false,
            }) && !is_names_alone(&s.element)
        })
        .filter(|s| !s.family.split_once(':').is_some_and(|(container, kind)| whole.contains(&(container, kind, &*s.name))))
        .collect();
    // The names are looked for only where such a style is left: the walk goes through every shape, paragraph and run.
    let named = if left.iter().any(|s| by_name(s)) { named_styles(doc, work)? } else { HashSet::new() };
    let styles = left.iter().filter(|s| !by_name(s) || named.contains(&*s.name)).count();
    Ok((images, styles))
}

/// The names of the styles that the shapes of the pages and masters name: themselves, their paragraphs and runs and the elements they kept whole. Each shape, run and element is a step.
fn named_styles<'a>(doc: &'a Document, work: &mut WriteWork) -> Result<HashSet<&'a str>, WriteError> {
    let mut named = HashSet::new();
    let mut elements: Vec<&'a RawElement> = Vec::new();
    let of_masters = doc.masters.iter().flat_map(|master| master.shapes.iter());
    let mut shapes: Vec<&'a Shape> = doc.pages.iter().flat_map(|page| page.shapes.iter()).chain(of_masters).map(|shape| &**shape).collect();
    while let Some(shape) = shapes.pop() {
        work.charge_steps(1)?;
        shapes.extend(shape.children.iter().map(|member| &**member));
        if let Some(data) = shape.ext.get() {
            named.extend(data.odf.style_name.as_deref());
            named.extend(data.odf.kept.raw.get("draw:text-style-name"));
            elements.extend(data.odf.kept.kept.iter().filter_map(|placed| element_of(&placed.node)));
        }
        if let Some(data) = shape.text.as_deref().and_then(|text| text.ext.get()) {
            for paragraph in &data.odf.paragraphs {
                work.charge_steps(paragraph.runs.len())?;
                named.extend(paragraph.style.name.as_deref());
                named.extend(paragraph.runs.iter().filter_map(|run| run.style.name.as_deref()));
            }
        }
    }
    while let Some(el) = elements.pop() {
        work.charge_steps(1)?;
        named.extend(el.attrs.iter().filter(|(name, _)| name.ends_with("style-name")).map(|(_, value)| value));
        elements.extend(el.children.iter().filter_map(element_of));
    }
    Ok(named)
}

fn element_of(node: &RawNode) -> Option<&RawElement> {
    match node {
        RawNode::Element(el) => Some(el),
        _ => None,
    }
}

/// Whether a kept style's element holds its names and nothing else: it stands so that its name does not find a style of the other part.
fn is_names_alone(el: &RawElement) -> bool {
    el.children.is_empty() && el.attrs.iter().all(|(key, _)| matches!(local(key), "name" | "family"))
}

/// Where a kept style stands: the container of `part` its family names, or `None` when it stands in the other part or is a shape's own.
fn container_of(part: &str, family: &str) -> Option<&'static str> {
    let (container, kind) = family.split_once(':')?;
    match (part, container, kind) {
        // A master page kept whole is written with the master pages, and not among the styles.
        ("styles.xml", "master", _) => None,
        // A shape's own style (graphic, paragraph, text): written with the shape.
        (_, "auto" | "auto-styles", "graphic" | "paragraph" | "text") => None,
        // An automatic style of those families that nothing names, or that kept markup names, is kept whole, in the part it came from.
        ("content.xml", "unused", "graphic" | "paragraph" | "text") | ("styles.xml", "unused-styles", "graphic" | "paragraph" | "text") => {
            Some("automatic-styles")
        }
        // One that repeats the name of a style before it, in the part it came from too, after every other style ([`repeated_family`]).
        ("content.xml", "repeat", "graphic" | "paragraph" | "text") | ("styles.xml", "repeat-styles", "graphic" | "paragraph" | "text") => {
            Some("automatic-styles")
        }
        ("styles.xml", "common", _) => Some("styles"),
        // A page layout is the styles part's own.
        ("styles.xml", "auto", "page-layout") => Some("automatic-styles"),
        ("content.xml", "auto", "page-layout") => None,
        // Any other automatic style, in the part it came from: **a list style, a data style or a drawing page's style that a master page names is `styles.xml`'s**, where the master page finds it.
        ("content.xml", "auto", _) | ("styles.xml", "auto-styles", _) => Some("automatic-styles"),
        _ => None,
    }
}

/// The family of the automatic style a kept style of `family` is when it repeats the name of another before it in its part; `None` for any other kept style.
fn repeated_family(family: &str) -> Option<Fam> {
    match family.strip_prefix("repeat:").or_else(|| family.strip_prefix("repeat-styles:"))? {
        "graphic" => Some(Fam::Graphic),
        "paragraph" => Some(Fam::Paragraph),
        "text" => Some(Fam::Text),
        _ => None,
    }
}

/// The container of the part `part` a kept style of `family` is written in, by [`container_of`], but for an automatic drawing-page style of the container `auto`, which goes in the part of what
/// names it, `named` (whether a master page names it, whether a page does): a master page's in `styles.xml`, and a page's, or one nothing names, in `content.xml`; one both name goes in both.
/// DiaCraft 0.2 held both parts' styles under that word, so the names tell the part.
pub(crate) fn kept_container(part: &str, family: &str, (by_master, by_page): (bool, bool)) -> Option<&'static str> {
    if family != "auto:drawing-page" {
        return container_of(part, family);
    }
    match part {
        "styles.xml" if by_master => Some("automatic-styles"),
        "content.xml" if by_page || !by_master => Some("automatic-styles"),
        _ => None,
    }
}

/// The child of `root` whose local name is `name`.
fn child_mut<'a>(root: &'a mut El, name: &str) -> Option<&'a mut El> {
    root.children.iter_mut().find_map(|n| match n {
        Node::El(el) if local(&el.name) == name => Some(el),
        _ => None,
    })
}

/// Whether `prefix` is bound where an element's own declarations `own` are in force over `outer`: as [`binds`] says of the two together.
fn binds_over(own: &Bindings, outer: &Bindings, prefix: &str) -> bool {
    if prefix.is_empty() || prefix == "xml" {
        return true;
    }
    match own.get(prefix) {
        Some(uri) => !uri.is_empty(),
        None => binds(outer, prefix),
    }
}

/// The tree of a kept element, bounded and charged first, or `None` when a prefix it uses is bound nowhere where `bindings` are in force (it is left out, and counted by the caller): the
/// budget `left` goes down by what it comes to, and the copy is charged that, before it is made.
fn tree(el: &RawElement, bindings: &Bindings, work: &mut WriteWork, limits: &Limits, left: &mut usize) -> Result<Option<El>, WriteError> {
    work.charge_steps(1)?;
    let Some(bytes) = element_total(el, *left) else { return Err(WriteError::Unsupported(WORDS_KEPT)) };
    let free = free_prefixes(el).ok_or(WriteError::Unsupported(WORDS_NAMES))?;
    work.charge_steps(free.steps)?;
    if !free.prefixes.iter().all(|p| binds(bindings, p)) {
        return Ok(None);
    }
    *left = left.saturating_sub(bytes);
    work.charge_copy(bytes, limits)?;
    Ok(Some(to_tree(el)))
}

/// A `style:font-face` made of what the reader kept of the declaration, as [`tree`] makes a kept element: bounded, checked and charged before it is copied.
fn face_tree(kept: &Kept, bindings: &Bindings, work: &mut WriteWork, limits: &Limits, left: &mut usize) -> Result<Option<El>, WriteError> {
    const NAME: &str = "style:font-face";
    work.charge_steps(1)?;
    let mut total = head_total(NAME, kept.raw.iter(), *left).ok_or(WriteError::Unsupported(WORDS_KEPT))?;
    for placed in kept.kept.iter() {
        let node = node_total(&placed.node, left.saturating_sub(total)).ok_or(WriteError::Unsupported(WORDS_KEPT))?;
        total = total.saturating_add(node);
    }
    let free = free_of(NAME, &kept.raw, kept.kept.iter().map(|p| &p.node)).ok_or(WriteError::Unsupported(WORDS_NAMES))?;
    work.charge_steps(free.steps)?;
    if !free.prefixes.iter().all(|p| binds(bindings, p)) {
        return Ok(None);
    }
    *left = left.saturating_sub(total);
    work.charge_copy(total, limits)?;
    Ok(Some(El {
        name: NAME.to_owned(),
        attrs: kept.raw.iter().map(|(k, v)| (k.to_owned(), v.to_owned())).collect(),
        children: kept.kept.iter().map(|p| node_to_tree(&p.node)).collect(),
    }))
}

/// The attributes the model holds for an element this step makes (a page's, a master page's), checked, and the declarations among them: a name that is no qualified name, or a
/// declaration XML Namespaces does not allow, is refused in words; an attribute whose prefix neither the element's own declarations nor `outer` bind is left out and counted in `out`.
fn kept_attrs(attrs: &[(&str, &str)], outer: &Bindings, out: &mut usize) -> Result<(Vec<(String, String)>, Bindings), WriteError> {
    let mut own = Bindings::new();
    for (k, v) in attrs {
        if !is_qname(k) {
            return Err(WriteError::Unsupported(WORDS_NAMES));
        }
        if let Some(prefix) = declared_by(k) {
            if !declaration_ok(prefix, v) {
                return Err(WriteError::Unsupported(WORDS_NAMES));
            }
            own.insert(prefix.to_owned(), (*v).to_owned());
        }
    }
    let mut kept = Vec::with_capacity(attrs.len());
    for (k, v) in attrs {
        let bound = declared_by(k).is_some() || k.split_once(':').is_none_or(|(p, _)| binds_over(&own, outer, p));
        if bound {
            kept.push(((*k).to_owned(), (*v).to_owned()));
        } else {
            *out = out.saturating_add(1);
        }
    }
    Ok((kept, own))
}

/// A new `style:master-page` for the page `page` names: the attributes the master page had when it was read, or its name and its layout. The attributes are taken from what is left, and
/// charged, before they are copied; one whose prefix nothing binds there is left out ([`kept_attrs`]).
fn master_page(
    page: &Page,
    name: &str,
    outer: &Bindings,
    work: &mut WriteWork,
    limits: &Limits,
    left: &mut usize,
    out: &mut Left,
) -> Result<El, WriteError> {
    let odf = page.ext.get().map(|d| &d.odf);
    let held = odf.map(|o| &o.master_page_attrs);
    let head = head_total("style:master-page", held.into_iter().flat_map(|a| a.iter()), *left).ok_or(WriteError::Unsupported(WORDS_KEPT))?;
    *left = left.saturating_sub(head);
    work.charge_copy(head, limits)?;
    let pairs: Vec<(&str, &str)> = held.map(|a| a.iter().collect()).unwrap_or_default();
    let (mut attrs, _) = kept_attrs(&pairs, outer, &mut out.containers)?;
    // A master page the file wrote with no name is written with none, and the page that names it by `draw:master-page-name=""` still does: a name is made only for a page
    // that holds none of the master page's attributes and names a master page of a name.
    if !name.is_empty() && !attrs.iter().any(|(k, _)| local(k) == "name") {
        attrs.insert(0, ("style:name".to_owned(), name.to_owned()));
    }
    if !attrs.iter().any(|(k, _)| local(k) == "page-layout-name")
        && let Some(layout) = odf.and_then(|o| o.layout.as_ref())
    {
        attrs.push(("style:page-layout-name".to_owned(), layout.to_string()));
    }
    Ok(El { name: "style:master-page".to_owned(), attrs, children: Vec::new() })
}

/// The master pages of `styles.xml` (`masters`, the master styles of the part made) for a model whose `.odg` pages are `slots`: the one the package was made with goes when there are such
/// pages, and **the master pages the reader kept whole** are written where the file held them. The first kept master page of a name a page names gives its children to a master
/// page made from the page's attributes; a kept master page no page names, and a later one of a name a page names, is written whole where it stood; and a name a page names that the file kept
/// no master page of is added after them, once, in the order the pages first name it. A piece whose prefix nothing binds there is left out and counted in `out`.
fn put_master_pages(args: PutMasterPages<'_>) -> Result<(), WriteError> {
    let PutMasterPages { masters, held, slots, masters_at, work, limits, left, out } = args;
    // The master pages the reader kept whole, in the order the file held them. A page's master page takes the children of the first kept master page of its name, found by one
    // lookup (a map made once, a step for each name a page first gives).
    let kept_masters: Vec<&RawElement> = held.styles.iter().filter(|s| &*s.family == MASTER_FAMILY).map(|s| &*s.element).collect();
    work.charge_steps(kept_masters.len())?;
    let mut first_page: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    let mut first_use: Vec<(&str, &Page)> = Vec::new();
    for page in slots {
        // A step for each page looked at, before the look, whether it is the first to name its master page or not.
        work.charge_steps(1)?;
        let Some(name) = page.ext.get().and_then(|d| d.odf.master_page.as_deref()) else { continue };
        if first_page.contains_key(name) {
            continue;
        }
        work.charge_steps(1)?;
        first_page.insert(name, first_use.len());
        first_use.push((name, page));
    }
    if !slots.is_empty() {
        // The master page the package was made with goes; the file's own are written where they stood.
        masters.children.retain(|n| !matches!(n, Node::El(el) if local(&el.name) == "master-page"));
        let mut used = vec![false; first_use.len()];
        for el in &kept_masters {
            let name = el.attrs.get("style:name").unwrap_or_default();
            let first = first_page.get(name).copied().filter(|at| !used[*at]);
            if let Some(at) = first {
                used[at] = true;
                let (name, page) = first_use[at];
                let mut made = master_page(page, name, masters_at, work, limits, left, out)?;
                made.children = kept_children(el, &made, masters_at, work, limits, left, out)?;
                masters.children.push(Node::El(made));
                continue;
            }
            match tree(el, masters_at, work, limits, left)? {
                Some(made) => masters.children.push(Node::El(made)),
                None => out.containers = out.containers.saturating_add(1),
            }
        }
        for (at, (name, page)) in first_use.iter().enumerate() {
            if used[at] {
                continue;
            }
            let made = master_page(page, name, masters_at, work, limits, left, out)?;
            masters.children.push(Node::El(made));
        }
    } else {
        for el in &kept_masters {
            match tree(el, masters_at, work, limits, left)? {
                Some(made) => masters.children.push(Node::El(made)),
                None => out.containers = out.containers.saturating_add(1),
            }
        }
    }
    Ok(())
}

/// The children of a master page the reader kept whole (`kept`), for the master page `made` of its name that the model writes from a page's data: each taken from what is left of the budget by
/// its size, and its copy charged that size, before it is made; one whose prefix nothing binds there is left out and counted (as a page's kept children are, [`draw_page`]).
fn kept_children(
    kept: &RawElement,
    made: &El,
    outer: &Bindings,
    work: &mut WriteWork,
    limits: &Limits,
    left: &mut usize,
    out: &mut Left,
) -> Result<Vec<Node>, WriteError> {
    let mut own = Bindings::new();
    for (k, v) in &made.attrs {
        if let Some(prefix) = declared_by(k) {
            own.insert(prefix.to_owned(), v.clone());
        }
    }
    let mut children = Vec::with_capacity(kept.children.len());
    for node in &kept.children {
        work.charge_steps(1)?;
        let Some(bytes) = node_total(node, *left) else { return Err(WriteError::Unsupported(WORDS_KEPT)) };
        if let RawNode::Element(el) = node {
            let free = free_prefixes(el).ok_or(WriteError::Unsupported(WORDS_NAMES))?;
            work.charge_steps(free.steps)?;
            if !free.prefixes.iter().all(|p| binds_over(&own, outer, p)) {
                out.containers = out.containers.saturating_add(1);
                continue;
            }
        }
        *left = left.saturating_sub(bytes);
        work.charge_copy(bytes, limits)?;
        children.push(node_to_tree(node));
    }
    Ok(children)
}

/// A new `draw:page` for a page the `.odg` reader made: `draw:name`, the name of its master page, the attributes it kept and the children it kept whole. A page that
/// kept no `draw:master-page-name` (a copy of a page, whose kept markup names the page it was copied from) writes its own master page's. **The element, then each
/// child, is taken from what is left of the budget by its size, and its copy charged that size, before it is made**; a child or an attribute whose prefix nothing binds
/// where it goes is left out and counted.
fn draw_page(page: &Page, outer: &Bindings, work: &mut WriteWork, limits: &Limits, left: &mut usize, out: &mut Left) -> Result<El, WriteError> {
    let odf = page.ext.get().map(|d| &d.odf);
    let raw = odf.map(|o| &o.kept.raw);
    let pairs: Vec<(&str, &str)> = raw.map(|r| r.iter().collect()).unwrap_or_default();
    let own_master = odf.and_then(|o| o.master_page.as_deref()).filter(|_| !pairs.iter().any(|(k, _)| local(k) == "master-page-name"));
    let head = std::iter::once(("draw:name", &*page.name)).chain(own_master.map(|m| ("draw:master-page-name", m))).chain(pairs.iter().copied());
    let head = head_total("draw:page", head, *left).ok_or(WriteError::Unsupported(WORDS_KEPT))?;
    *left = left.saturating_sub(head);
    work.charge_copy(head, limits)?;
    let (kept, own) = kept_attrs(&pairs, outer, &mut out.containers)?;
    let mut attrs: Vec<(String, String)> = vec![("draw:name".to_owned(), page.name.to_string())];
    attrs.extend(own_master.map(|m| ("draw:master-page-name".to_owned(), m.to_owned())));
    attrs.extend(kept);
    let mut children: Vec<Node> = Vec::new();
    for placed in odf.map(|o| o.kept.kept.iter()).into_iter().flatten() {
        work.charge_steps(1)?;
        let Some(bytes) = node_total(&placed.node, *left) else { return Err(WriteError::Unsupported(WORDS_KEPT)) };
        if let RawNode::Element(el) = &placed.node {
            let free = free_prefixes(el).ok_or(WriteError::Unsupported(WORDS_NAMES))?;
            work.charge_steps(free.steps)?;
            if !free.prefixes.iter().all(|p| binds_over(&own, outer, p)) {
                out.containers = out.containers.saturating_add(1);
                continue;
            }
        }
        *left = left.saturating_sub(bytes);
        work.charge_copy(bytes, limits)?;
        children.push(node_to_tree(&placed.node));
    }
    Ok(El { name: "draw:page".to_owned(), attrs, children })
}

/// Puts the model's document data into the part `part` (`content.xml` or `styles.xml`) whose tree is `root`. Gives what was left out, by kind: pieces with no place, and pieces whose
/// prefixes nothing binds where they would go.
pub(super) fn put(
    part: &str,
    root: &mut El,
    doc: &Document,
    limits: &Limits,
    work: &mut WriteWork,
    pictures: &mut FillNames,
) -> Result<Left, WriteError> {
    let Some(held): Option<&OdfDoc> = doc.ext.get().map(|d| &d.odf) else { return Ok(Left::default()) };
    let mut state = put_phases::State {
        part,
        root,
        doc,
        held,
        limits,
        pictures,
        slots: slot_pages(doc),
        repeats: Vec::new(),
        work,
        left: MOST,
        out: Left::default(),
    };
    let bindings = put_phases::container_bindings(&mut state)?;
    put_phases::write_font_faces(&mut state, &bindings.faces_at)?;
    put_phases::write_definitions(&mut state, &bindings.styles_at)?;
    let sheets = put_phases::common_style_sheets(&mut state, &bindings.styles_at)?;
    put_phases::write_kept_styles(&mut state, &bindings.styles_at, &bindings.auto_at)?;
    let sheets_written = put_phases::write_style_sheets(&mut state, sheets);
    put_phases::write_style_dashes(&mut state, &sheets_written.dashes)?;
    put_phases::write_styles_part(&mut state, &bindings.masters_at)?;
    put_phases::write_content_pages(&mut state, &bindings.drawing_at)?;
    put_phases::write_repeats(&mut state, &bindings.auto_at)?;
    Ok(state.out)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/model/document/tests.rs"]
mod tests;
