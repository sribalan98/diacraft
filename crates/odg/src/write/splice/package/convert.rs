//! A package written as a flat document: the parts become the children of one `office:document`, in the
//! order, and the pictures go inline.
//!
//! Nothing is written again from a model: each child is a span of its part, copied as it was, and the model's edits are then spliced in as into
//! any flat document ([`super::flat`]). `office:font-face-decls` and `office:automatic-styles` join both parts' contents, `styles.xml`'s first; the
//! root declares every namespace the parts' roots declare and keeps the first `office:version` and the package's `office:mimetype`. A
//! `draw:image` or `draw:fill-image` that names a picture of the package holds it as `office:binary-data`, base64 in lines of 72 characters.
//!
//! What a flat document has no place for is refused in words ([`flatten`]); the thumbnail, `Configurations2/`, `manifest.rdf`, the manifest and
//! `mimetype` are left out, and a signature is left out with a note.

mod flattening;
mod look;

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use diacraft_container::Work;
use diacraft_container::xml_scan::{AttrSpan, scan_tags, tag_attributes};

use super::super::super::markup::scan::{Ask, Fam, PartKind, scan_part_asking};
use super::super::super::{SaveNote, WriteError, WriteWork};
use super::super::escape_value;
use crate::Variant;
use crate::limits::Limits;
use crate::package::{DRAWING_MEDIA_TYPE, Opened, TEMPLATE_MEDIA_TYPE};

use crate::ns::DRAW;
use crate::ns::OFFICE;
const XLINK: &str = "http://www.w3.org/1999/xlink";

/// The most pictures one conversion writes inline: each is a copy of a picture where an image names it, and the edits and the lists that hold them are kept.
const MOST_PICTURES: usize = 200_000;

/// The bytes of memory one picture inline costs besides its data: its start tag, the attributes made, the element of its data, and the edits that make them.
const PER_PICTURE_BYTES: u64 = 512;

/// The words of a refusal of an image that holds data of its own beside an `xlink:href` that names a picture of the package: a package reader follows the href and a
/// flat reader takes the data, so the flat document would read as another picture where the two differ, and the element would hold two data children.
const WORDS_TWO_SOURCES: &str = "an image that holds inline data beside an href that names a picture of the package (a package reader follows the href and a flat reader takes the data, so the picture could change)";

/// The office children of each part's root that a flat document places: `content.xml`'s `office:scripts`, `office:font-face-decls`, `office:automatic-styles` and
/// `office:body`, `styles.xml`'s `office:font-face-decls`, `office:styles`, `office:automatic-styles` and `office:master-styles`, `meta.xml`'s `office:meta` and
/// `settings.xml`'s `office:settings`.
const CONTENT_CHILDREN: [&str; 4] = ["scripts", "font-face-decls", "automatic-styles", "body"];
const STYLES_CHILDREN: [&str; 4] = ["font-face-decls", "styles", "automatic-styles", "master-styles"];
const META_CHILDREN: [&str; 1] = ["meta"];
const SETTINGS_CHILDREN: [&str; 1] = ["settings"];

const WORDS_ROOT_ATTRIBUTE: &str = "a package part whose root element has an attribute that is neither a namespace declaration nor office:version (a flat document's one root has no place for it)";

const WORDS_ROOT_CHILD: &str =
    "a package part whose root has a child a flat document has no place for (a foreign element, or an office element that belongs to another part)";

const WORDS_ROOT_REPEAT: &str =
    "a package part whose root has two children of one name (a flat document holds one of each, and the second would be dropped)";

/// A child of a part's root.
#[derive(Debug, Clone)]
struct Held {
    /// The vocabulary and local name, resolved by namespace.
    uri: String,
    local: String,
    start: usize,
    open_end: usize,
    close_start: usize,
    end: usize,
    empty: bool,
}

/// A `draw:image` or `draw:fill-image`: where its start tag is and the attributes of it.
struct Image {
    end: usize,
    empty: bool,
    qname: String,
    /// A `draw:fill-image`, which gets no `draw:mime-type` (name that attribute for `draw:image` only).
    fill: bool,
    /// The image holds an `office:binary-data` child of its own already.
    has_data: bool,
    attrs: Vec<AttrSpan>,
}

/// What one pass over a part finds.
#[derive(Default)]
struct Look {
    root: (usize, usize),
    /// The root's declarations, in the order written.
    decls: Vec<(String, String)>,
    version: Option<String>,
    /// How many attributes the root has that are neither a namespace declaration nor the office namespace's `version`: a flat document's one root has no place for
    /// them.
    root_attrs: usize,
    children: Vec<Held>,
    images: Vec<Image>,
    /// Every `xlink:href` of the part, as its text: the pictures are among them.
    hrefs: Vec<String>,
}

/// The parts, after their pictures went inline.
struct ComposeInput<'a> {
    content: &'a [u8],
    styles: Option<&'a [u8]>,
    meta: Option<&'a [u8]>,
    settings: Option<&'a [u8]>,
}

/// The parts, looked through again as they are now.
struct PartsLook {
    content: Look,
    styles: Option<Look>,
    meta: Option<Look>,
    settings: Option<Look>,
}

/// The flat document's root: its declarations, its office prefix, its version and its media type.
struct Root {
    office: String,
    decls: Vec<(String, String)>,
    version: Option<String>,
    media: &'static str,
}

fn refuse<T>(words: &'static str) -> Result<T, WriteError> {
    Err(WriteError::Unsupported(words))
}

/// Base64, RFC 4648's alphabet and padding, in lines of 72 characters separated by line feeds. The memory for it is asked for first: an error and not an abort
/// when it is not had.
pub(crate) fn base64_lines(bytes: &[u8]) -> Result<String, WriteError> {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    // Four characters for three bytes, padded; a line feed between two lines of 72.
    let characters = bytes.len().div_ceil(3).saturating_mul(4);
    let wanted = characters.saturating_add(characters.saturating_sub(1) / 72);
    let mut out = String::new();
    out.try_reserve_exact(wanted).map_err(|_| WriteError::Limit { what: "memory for a picture written inline", max: wanted as u64 })?;
    let mut line = 0usize;
    for chunk in bytes.chunks(3) {
        let n = u32::from_be_bytes([0, chunk.first().copied().unwrap_or(0), chunk.get(1).copied().unwrap_or(0), chunk.get(2).copied().unwrap_or(0)]);
        for k in 0..4usize {
            if line == 72 {
                out.push('\n');
                line = 0;
            }
            out.push(if k <= chunk.len() { char::from(ALPHABET.get(((n >> (18 - 6 * k)) & 63) as usize).copied().unwrap_or(b'A')) } else { '=' });
            line += 1;
        }
    }
    Ok(out)
}

/// The text at `span` of a part the scan has read as UTF-8, or a fault of the conversion's own reading (`Mismatch`): an attribute name that cannot be read is never
/// taken for an empty one. The scan reads a part whole as UTF-8 and the spans end at ASCII delimiters, so this is not met; the
/// name is not guessed at if it is.
fn text_at(bytes: &[u8], span: (usize, usize)) -> Result<&str, WriteError> {
    bytes
        .get(span.0..span.1)
        .and_then(|b| std::str::from_utf8(b).ok())
        .ok_or(WriteError::Mismatch("an attribute of a part the conversion cannot read as text"))
}

/// Whether one of the attributes `attrs` of a tag is a prefixed name whose local part is `local`.
fn has_local(bytes: &[u8], attrs: &[AttrSpan], local: &str) -> Result<bool, WriteError> {
    for a in attrs {
        if text_at(bytes, a.name)?.split_once(':').is_some_and(|(_, l)| l == local) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Looks through the part `bytes` once: its root, its children, its pictures and its references.
fn look(bytes: &[u8], limits: &Limits, work: &mut WriteWork) -> Result<Look, WriteError> {
    work.charge_scan(bytes.len(), limits)?;
    let mut scan = look::Scan::default();
    let mut container = Work::default();
    let result = scan_tags::<WriteError>(bytes, &limits.container.xml, &mut container, |tag| scan.tag(bytes, tag));
    work.package.scan_events = work.package.scan_events.saturating_add(container.xml_events);
    work.elements_walked = work.elements_walked.saturating_add(container.xml_events);
    match result {
        Ok(()) => Ok(scan.found),
        Err(diacraft_container::xml_scan::ScanError::Visit(e)) => Err(e),
        Err(diacraft_container::xml_scan::ScanError::Xml(e)) => {
            Err(WriteError::Original(crate::OdgError::Xml { part: "a part of the package".to_owned(), error: e }))
        }
    }
}

/// The package files a flat document has no place for and leaves out: the thumbnail, a folder of the producer's settings, the manifest and
/// `mimetype`, `manifest.rdf`.
fn left_out(name: &str) -> bool {
    matches!(name, "mimetype" | "META-INF/manifest.xml" | "manifest.rdf" | "Thumbnails/thumbnail.png") || name.starts_with("Configurations2/")
}

/// The flat document of the package `opened`, and what the save says of it, as the module says.
///
/// A `draw:image` gains `draw:mime-type` (the manifest's media type, else the picture's own signature), and a `draw:fill-image` does not (
/// name it for `draw:image` only). Refused in words, as Q8 settles no rule for them: a part whose root holds what a flat document has no place for (a
/// second child of one name, a foreign child or one of another part's kind, an attribute that is neither a namespace declaration nor
/// `office:version`); an image with inline data beside an href that names a picture of the package; an automatic style name both parts use (the flat
/// document holds one container, and renaming would rewrite every reference); two parts that bind one prefix to two namespaces; an embedded object or
/// any other file a part's `xlink:href` names; `Basic/` or `Scripts/` (a flat document has no place for the code); a package part nothing here
/// places; and a package with no `content.xml`.
pub(crate) fn flatten(opened: &mut Opened<'_>, limits: &Limits, work: &mut WriteWork) -> Result<(Vec<u8>, Vec<SaveNote>), WriteError> {
    let names: Vec<(String, bool)> = opened.archive.entries().iter().map(|e| (e.name.clone(), e.folder)).collect();
    let index: HashMap<String, usize> = names.iter().enumerate().map(|(i, (n, _))| (n.clone(), i)).collect();
    let part = |opened: &mut Opened<'_>, name: &str, work: &mut WriteWork| -> Result<Option<Vec<u8>>, WriteError> {
        match opened.archive.position(name) {
            Some(at) => Ok(Some(opened.archive.inflate(at, &mut work.package).map_err(WriteError::Package)?)),
            None => Ok(None),
        }
    };
    let Some(content) = part(opened, "content.xml", work)? else { return refuse("a package with no content.xml") };
    let styles = part(opened, "styles.xml", work)?;
    let meta = part(opened, "meta.xml", work)?;
    let settings = part(opened, "settings.xml", work)?;
    for bytes in [Some(&content), styles.as_ref(), meta.as_ref(), settings.as_ref()].into_iter().flatten() {
        if diacraft_container::xml_scan::is_utf16(bytes) {
            return refuse("a package part written in UTF-16 saved as a flat document");
        }
    }
    let look_at =
        |bytes: Option<&Vec<u8>>, work: &mut WriteWork| -> Result<Option<Look>, WriteError> { bytes.map(|b| look(b, limits, work)).transpose() };
    let parts_bytes = [Some(&content), styles.as_ref(), meta.as_ref(), settings.as_ref()].into_iter().flatten().map(|b| b.len() as u64).sum::<u64>();
    let content_look = look_at(Some(&content), work)?.ok_or(WriteError::Mismatch("the content part is gone"))?;
    let styles_look = look_at(styles.as_ref(), work)?;
    let (mut pictures, mut notes, part_looks) = flattening::beyond_parts(&content, &content_look, styles.as_ref(), styles_look.as_ref(), parts_bytes);
    let made_parts = flattening::inline_pictures(opened, &index, &names, &part_looks, limits, work, &mut pictures)?;
    flattening::check_others(&names, &index, &pictures.inlined, &mut notes)?;
    notes.dedup();
    let part_of = |name: &str| made_parts.iter().find(|(n, _)| *n == name).map(|(_, b)| b.as_slice());
    let content_made = part_of("content.xml").unwrap_or(&content);
    let styles_made = part_of("styles.xml");
    compose(
        opened,
        ComposeInput { content: content_made, styles: styles_made, meta: meta.as_deref(), settings: settings.as_deref() },
        limits,
        work,
        notes,
    )
}

/// The media type a picture's own bytes say it is.
fn signature_media(bytes: &[u8]) -> &'static str {
    super::super::super::elements::picture::picture_type(bytes).map_or("application/octet-stream", |t| t.media)
}

/// Whether the root of the part `found` holds only what a flat document places: no attribute but namespace declarations and `office:version`, and each child an
/// office element of `placed` (by local name) once; the words of the refusal if not. The work is at most `placed.len()` children and one more.
fn root_is_placed(found: &Look, placed: &[&str]) -> Result<(), WriteError> {
    if found.root_attrs > 0 {
        return refuse(WORDS_ROOT_ATTRIBUTE);
    }
    let mut seen: Vec<&str> = Vec::new();
    for child in &found.children {
        if child.uri != OFFICE || !placed.contains(&child.local.as_str()) {
            return refuse(WORDS_ROOT_CHILD);
        }
        if seen.contains(&child.local.as_str()) {
            return refuse(WORDS_ROOT_REPEAT);
        }
        // At most `placed.len()` entries: a repeat is refused above.
        seen.push(child.local.as_str());
    }
    Ok(())
}

/// The children of a part by what they are, after the part was edited its places are looked for again.
fn children_of(bytes: &[u8], limits: &Limits, work: &mut WriteWork) -> Result<Look, WriteError> {
    look(bytes, limits, work)
}

/// One child's text: the element of the part as it is.
fn text_of<'a>(bytes: &'a [u8], child: &Held) -> &'a str {
    std::str::from_utf8(bytes.get(child.start..child.end).unwrap_or_default()).unwrap_or_default()
}

/// What is inside a child's element (nothing for an empty one).
fn inner_of<'a>(bytes: &'a [u8], child: &Held) -> &'a str {
    if child.empty { "" } else { std::str::from_utf8(bytes.get(child.open_end..child.close_start).unwrap_or_default()).unwrap_or_default() }
}

fn compose(
    opened: &Opened<'_>,
    input: ComposeInput<'_>,
    limits: &Limits,
    work: &mut WriteWork,
    notes: Vec<SaveNote>,
) -> Result<(Vec<u8>, Vec<SaveNote>), WriteError> {
    let parts = look_parts(&input, limits, work)?;
    check_roots(&parts)?;
    names_are_disjoint(input.content, input.styles, limits, work)?;
    let root = root_of(opened, &parts)?;
    let (head, mut pieces) = root_start(&root, &parts, &input);
    append_style_children(&mut pieces, &root, &parts, &input)?;
    document_bytes(&head, &pieces, &root.office, notes, limits, work)
}

/// The parts as they are now, looked through again: the pictures went inline, so the places moved.
fn look_parts(input: &ComposeInput<'_>, limits: &Limits, work: &mut WriteWork) -> Result<PartsLook, WriteError> {
    let content = children_of(input.content, limits, work)?;
    let styles = input.styles.map(|b| children_of(b, limits, work)).transpose()?;
    let meta = input.meta.map(|b| children_of(b, limits, work)).transpose()?;
    let settings = input.settings.map(|b| children_of(b, limits, work)).transpose()?;
    Ok(PartsLook { content, styles, meta, settings })
}

/// What each part's root holds must have a place in the flat document: a child is taken once, by name, from its own part, and a root attribute has no place at
/// all, so each is refused in words and not dropped.
fn check_roots(parts: &PartsLook) -> Result<(), WriteError> {
    for (found, placed) in [
        (Some(&parts.content), &CONTENT_CHILDREN[..]),
        (parts.styles.as_ref(), &STYLES_CHILDREN[..]),
        (parts.meta.as_ref(), &META_CHILDREN[..]),
        (parts.settings.as_ref(), &SETTINGS_CHILDREN[..]),
    ] {
        if let Some(found) = found {
            root_is_placed(found, placed)?;
        }
    }
    Ok(())
}

/// The root: the declarations of every part's root, in the order they first appear, and the kind and the version the package states.
fn root_of(opened: &Opened<'_>, parts: &PartsLook) -> Result<Root, WriteError> {
    let mut decls: Vec<(String, String)> = Vec::new();
    for found in [parts.styles.as_ref(), Some(&parts.content), parts.meta.as_ref(), parts.settings.as_ref()].into_iter().flatten() {
        for (prefix, uri) in &found.decls {
            match decls.iter().find(|(p, _)| p == prefix) {
                Some((_, held)) if held != uri => {
                    return refuse("two parts of the package bind one prefix to two namespaces (a flat document's root binds each prefix once)");
                }
                Some(_) => {}
                None => decls.push((prefix.clone(), uri.clone())),
            }
        }
    }
    let office = decls.iter().filter(|(p, u)| !p.is_empty() && u == OFFICE).map(|(p, _)| p.clone()).min();
    let Some(office) = office else { return refuse("a package whose parts bind no prefix to the office namespace") };
    let version = [Some(&parts.content), parts.styles.as_ref(), parts.meta.as_ref(), parts.settings.as_ref()]
        .into_iter()
        .flatten()
        .find_map(|l| l.version.clone());
    let variant = match opened.media_type.as_deref() {
        Some(TEMPLATE_MEDIA_TYPE) => Variant::Template,
        _ => Variant::Drawing,
    };
    let media = match variant {
        Variant::Drawing => DRAWING_MEDIA_TYPE,
        Variant::Template => TEMPLATE_MEDIA_TYPE,
    };
    Ok(Root { office, decls, version, media })
}

/// The root's start tag, then the children in the order, each on a line of its own: every piece is a span of a part (borrowed), or the join of two; the
/// document is made in one buffer whose memory is asked for first.
fn root_start<'a>(root: &Root, parts: &PartsLook, input: &ComposeInput<'a>) -> (String, Vec<Cow<'a, str>>) {
    let mut head = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    head.push_str(&format!("<{}:document", root.office));
    for (prefix, uri) in &root.decls {
        let name = if prefix.is_empty() { "xmlns".to_owned() } else { format!("xmlns:{prefix}") };
        head.push_str(&format!(" {name}=\"{}\"", escape_value(uri, b'"')));
    }
    if let Some(version) = &root.version {
        head.push_str(&format!(" {}:version=\"{}\"", root.office, escape_value(version, b'"')));
    }
    head.push_str(&format!(" {}:mimetype=\"{}\">", root.office, root.media));
    let mut pieces: Vec<Cow<'a, str>> = Vec::new();
    for (look, bytes, local) in [
        (parts.meta.as_ref(), input.meta, "meta"),
        (parts.settings.as_ref(), input.settings, "settings"),
        (Some(&parts.content), Some(input.content), "scripts"),
    ] {
        if let Some((bytes, child)) = child(look, bytes, local) {
            pieces.push(Cow::Borrowed(text_of(bytes, &child)));
        }
    }
    (head, pieces)
}

/// The faces and the automatic styles: the two parts' contents joined, `styles.xml`'s first, under the first start tag.
fn append_style_children<'a>(pieces: &mut Vec<Cow<'a, str>>, root: &Root, parts: &PartsLook, input: &ComposeInput<'a>) -> Result<(), WriteError> {
    let two = |local: &str| both(parts.styles.as_ref(), input.styles, &parts.content, input.content, local);
    if let Some(joined) = join(&two("font-face-decls"), &root.office, "font-face-decls")? {
        pieces.push(joined);
    }
    if let Some((bytes, child)) = child(parts.styles.as_ref(), input.styles, "styles") {
        pieces.push(Cow::Borrowed(text_of(bytes, &child)));
    }
    if let Some(joined) = join(&two("automatic-styles"), &root.office, "automatic-styles")? {
        pieces.push(joined);
    }
    if let Some((bytes, child)) = child(parts.styles.as_ref(), input.styles, "master-styles") {
        pieces.push(Cow::Borrowed(text_of(bytes, &child)));
    }
    let Some((bytes, child)) = child(Some(&parts.content), Some(input.content), "body") else {
        return refuse("a package whose content part has no office:body");
    };
    pieces.push(Cow::Borrowed(text_of(bytes, &child)));
    Ok(())
}

/// The estimate is the length made, to the byte (no growth, no waste).
fn document_bytes(
    head: &str,
    pieces: &[Cow<'_, str>],
    office: &str,
    notes: Vec<SaveNote>,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<(Vec<u8>, Vec<SaveNote>), WriteError> {
    let tail = format!("\n</{office}:document>\n");
    let total = pieces.iter().map(|p| p.len() + 2).fold(head.len() + tail.len(), usize::saturating_add);
    work.charge_copy(total, limits)?;
    let mut out = String::new();
    out.try_reserve_exact(total).map_err(|_| WriteError::Limit { what: "memory for the flat document", max: total as u64 })?;
    out.push_str(head);
    for piece in pieces {
        out.push_str("\n ");
        out.push_str(piece);
    }
    out.push_str(&tail);
    debug_assert_eq!(out.len(), total, "the memory asked for is the document's length");
    Ok((out.into_bytes(), notes))
}

/// The child of `local` of the part `bytes`, with the bytes it is in.
fn child<'a>(look: Option<&Look>, bytes: Option<&'a [u8]>, local: &str) -> Option<(&'a [u8], Held)> {
    let (look, bytes) = (look?, bytes?);
    look.children.iter().find(|c| c.uri == OFFICE && c.local == local).cloned().map(|c| (bytes, c))
}

/// The children of `local` that `styles.xml` and `content.xml` hold, in that order.
fn both<'a>(styles: Option<&Look>, styles_bytes: Option<&'a [u8]>, content: &Look, content_bytes: &'a [u8], local: &str) -> Vec<(&'a [u8], Held)> {
    [child(styles, styles_bytes, local), child(Some(content), Some(content_bytes), local)].into_iter().flatten().collect()
}

/// The children of one name that the parts hold, joined into one element: the first one's start tag, the contents of each in turn, and the first one's end tag.
/// `None` when no part holds it. A later one whose start tag has attributes of its own (a declaration of a prefix its contents use, for one) is refused: they
/// would be lost.
fn join<'a>(parts: &[(&'a [u8], Held)], office: &str, local: &str) -> Result<Option<Cow<'a, str>>, WriteError> {
    let Some((first_bytes, first)) = parts.first() else { return Ok(None) };
    if parts.len() == 1 {
        return Ok(Some(Cow::Borrowed(text_of(first_bytes, first))));
    }
    let tag_of = |bytes: &[u8], c: &Held| std::str::from_utf8(bytes.get(c.start..c.open_end).unwrap_or_default()).unwrap_or_default().to_owned();
    for (bytes, child) in parts.iter().skip(1) {
        let tag = tag_of(bytes, child);
        if tag.trim_end_matches('>').trim_end_matches('/').trim_end().contains(|c: char| c.is_whitespace()) {
            return refuse("a part whose automatic styles or font declarations element has attributes of its own, joined with another's");
        }
    }
    let open = tag_of(first_bytes, first);
    let open = if first.empty { format!("{}>", open.trim_end_matches('>').trim_end_matches('/').trim_end()) } else { open };
    let name = open
        .trim_start_matches('<')
        .split([' ', '\t', '\r', '\n', '>', '/'])
        .next()
        .filter(|n| !n.is_empty())
        .map_or_else(|| format!("{office}:{local}"), str::to_owned);
    let inner: usize = parts.iter().map(|(b, c)| inner_of(b, c).len()).sum();
    let wanted = open.len().saturating_add(inner).saturating_add(name.len()).saturating_add(3);
    let mut out = String::new();
    out.try_reserve_exact(wanted).map_err(|_| WriteError::Limit { what: "memory for the joined styles", max: wanted as u64 })?;
    out.push_str(&open);
    for (bytes, child) in parts {
        out.push_str(inner_of(bytes, child));
    }
    out.push_str(&format!("</{name}>"));
    Ok(Some(Cow::Owned(out)))
}

/// The two parts' automatic styles share no name (family and name), nor their page layouts: the flat document's one container would hold two of one name
/// (Q8 asks for a rule that renames; until it exists the save is refused).
fn names_are_disjoint(content: &[u8], styles: Option<&[u8]>, limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
    let Some(styles) = styles else { return Ok(()) };
    let ask = Ask { styles: true, ..Ask::default() };
    let a = scan_part_asking(content, PartKind::Content, &ask, limits, work)?;
    let b = scan_part_asking(styles, PartKind::Styles, &ask, limits, work)?;
    let mut seen: HashSet<(Fam, String)> = HashSet::new();
    seen.try_reserve(b.defs.len().saturating_add(b.layouts.len()))
        .map_err(|_| WriteError::Limit { what: "memory for the names of the automatic styles", max: 0 })?;
    seen.extend(b.defs.iter().map(|d| (d.family, d.name.clone())));
    seen.extend(b.layouts.iter().map(|l| (Fam::Layout, l.name.clone())));
    let steps = [a.defs.len(), a.layouts.len(), b.defs.len(), b.layouts.len()].iter().fold(0u64, |sum, n| sum.saturating_add(*n as u64));
    work.order_steps = work.order_steps.saturating_add(steps);
    let clash =
        a.defs.iter().any(|d| seen.contains(&(d.family, d.name.clone()))) || a.layouts.iter().any(|l| seen.contains(&(Fam::Layout, l.name.clone())));
    if clash {
        return refuse(
            "the package's two parts hold automatic styles of one name (a flat document has one container for them: no rule says how to rename)",
        );
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/splice/package/convert/tests.rs"]
mod tests;
