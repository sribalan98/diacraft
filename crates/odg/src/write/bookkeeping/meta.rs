//! What an edited save writes of the package's own bookkeeping: `meta:generator`, `dc:date`, the thumbnail and the `mimetype` entry.
//!
//! `meta.xml` gets DiaCraft's [`GENERATOR`] on any save that writes, and `dc:date`, the time of the save the caller gives (`WriteOptions::modified`),
//! each replaced where it is and added where it is not ([`with_generator`]). Nothing else of it is touched, and the editing cycles and the
//! duration are not renewed. An unedited save leaves `meta.xml` as it is but for a Save As, which writes `dc:date` alone, and a package with no
//! `meta.xml` gains a small one ([`new_meta`]). The model's package data follows the file where a model writer needs it (`package_data.rs`). The
//! thumbnail is the PNG the caller passes ([`check_thumbnail`]), at [`THUMBNAIL`] with a manifest row `image/png` where there is none; an
//! unedited save, and an edited one passed no picture, keep the old bytes, and the crate renders nothing. `mimetype` is written first, stored and
//! with no extra field, on an edited save of a package whose `mimetype` was not so.

use std::cell::Cell;
use std::collections::{HashMap, HashSet};

use diacraft_container::Work;
use diacraft_container::xml_scan::{Tag, TagKind, scan_tags, tag_attributes};

use crate::limits::Limits;
use crate::ns::{DC as DC_URI, META as META_URI, OFFICE as OFFICE_URI};
use crate::write::splice::count::{self, Counted};
use crate::write::splice::{Splicer, escape_value};
use crate::write::{WriteError, WriteWork};

/// The generator DiaCraft writes: the application and its version, in the form of a user-agent string.
pub(crate) const GENERATOR: &str = concat!("DiaCraft/", env!("CARGO_PKG_VERSION"));

/// The thumbnail's name in the package.
pub(crate) const THUMBNAIL: &str = "Thumbnails/thumbnail.png";

/// The PNG signature: the first eight bytes of every PNG.
const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

/// An element of `meta.xml` that the scan notes: where its tags are.
#[derive(Clone, Debug)]
struct Element {
    name: String,
    /// Where the element's unit starts: the white space before it when that is all that stands between it and what came before, else its own start.
    lead: usize,
    start: usize,
    open_end: usize,
    close_start: usize,
    end: usize,
    empty: bool,
    /// Its end tag has been seen (an empty element has none).
    closed: bool,
}

/// What `meta.xml` holds of what is looked for.
#[derive(Default)]
struct Found {
    /// The root, and the prefixes bound on its own tag: where a flat drawing without `office:meta` gets one.
    root: Option<Element>,
    root_bound: HashSet<Counted<String>>,
    root_meta_prefix: Option<String>,
    /// The prefix the root binds to Dublin Core.
    root_dc_prefix: Option<String>,
    /// The first child of the root in DiaCraft's namespace, and how many there are.
    extension: Option<Element>,
    meta: Option<Element>,
    generator: Option<Element>,
    date: Option<Element>,
    /// The prefixes that name the meta namespace and Dublin Core's where `office:meta` is, and the prefixes bound there (to choose a new one by).
    meta_prefix: Option<String>,
    dc_prefix: Option<String>,
    bound: HashSet<Counted<String>>,
}

struct Walker<'a> {
    bytes: &'a [u8],
    found: Found,
    /// Each prefix in force, to the URIs bound to it, the innermost last (one lookup of a prefix is one probe, however many are declared), and the
    /// prefixes each open element declared.
    bound: HashMap<Counted<String>, Vec<String>>,
    made: Vec<Vec<String>>,
    spans: Vec<diacraft_container::xml_scan::AttrSpan>,
    /// Looks in the prefixes in force: one for each prefix looked up, bound, unbound or collected (counted in [`WriteWork::meta_probes`]).
    probes: Cell<u64>,
}

/// One element an edited save writes in `office:meta`: its name and the namespace it is in, what was found of it, the prefix the file binds to the namespace there, and its text.
struct Stamp<'a> {
    local: &'static str,
    uri: &'static str,
    base: &'static str,
    found: Option<&'a Element>,
    prefix: Option<&'a String>,
    text: String,
}

/// Where the root of a flat drawing and its children of interest are, for the edits of a save that are not a shape's or a style's:
/// the root's start tag and end tag, the prefixes bound on it, and DiaCraft's extension.
pub(crate) struct FlatPlan<'a> {
    /// The edits made so far, against the document's bytes.
    pub splicer: Splicer<'a>,
    /// Where the root's start tag ends and where its end tag starts.
    pub root_open_end: usize,
    pub root_close_start: usize,
    /// The prefixes bound on the root's own tag, with their URIs where a caller asks (`bound_to`).
    pub root_bound: HashSet<String>,
    /// DiaCraft's extension: the first child in its namespace, as where its unit starts (the white space before it), where its element starts and where it ends.
    pub extension: Option<(usize, usize, usize)>,
}

impl Walker<'_> {
    /// The namespace URI of `prefix` here.
    fn uri(&self, prefix: &str) -> Option<&str> {
        self.probes.set(self.probes.get().saturating_add(1));
        self.bound.get(&Counted(prefix.to_owned())).and_then(|stack| stack.last()).map(String::as_str)
    }

    /// Whether the element `name` is `local` of the namespace `uri` here; an empty `local` is any element of the namespace.
    fn is(&self, name: &str, uri: &str, local: &str) -> bool {
        let (prefix, l) = name.split_once(':').unwrap_or(("", name));
        (local.is_empty() || l == local) && self.uri(prefix) == Some(uri)
    }

    /// Reads the tag's declarations into the prefixes in force, and gives the prefixes it declared.
    fn declare(&mut self, tag: &Tag<'_>) -> Vec<String> {
        self.spans.clear();
        let _readable = tag_attributes(self.bytes, tag.start, tag.end, &mut self.spans);
        let mut made = Vec::new();
        for a in &self.spans {
            let name = String::from_utf8_lossy(self.bytes.get(a.name.0..a.name.1).unwrap_or_default());
            let prefix = if name == "xmlns" { Some(String::new()) } else { name.strip_prefix("xmlns:").map(str::to_owned) };
            if let Some(prefix) = prefix {
                let uri = crate::package::unescape(self.bytes.get(a.value.0..a.value.1).unwrap_or_default());
                self.probes.set(self.probes.get().saturating_add(1));
                self.bound.entry(Counted(prefix.clone())).or_default().push(uri);
                made.push(prefix);
            }
        }
        made
    }

    /// Undoes the declarations an element made.
    fn undeclare(&mut self, made: Vec<String>) {
        for prefix in made {
            self.probes.set(self.probes.get().saturating_add(1));
            if let Some(stack) = self.bound.get_mut(&Counted(prefix)) {
                stack.pop();
            }
        }
    }

    fn visit(&mut self, tag: &Tag<'_>) {
        if tag.kind == TagKind::Close {
            let made = self.made.pop().unwrap_or_default();
            self.undeclare(made);
            self.closed(tag);
            return;
        }
        let made = self.declare(tag);
        let empty = tag.kind == TagKind::Empty;
        let lead = match tag.text_before {
            Some((from, to)) if diacraft_container::xml_scan::is_blank(self.bytes.get(from..to).unwrap_or_default()) => from,
            _ => tag.start,
        };
        let element = || Element {
            name: tag.name.to_owned(),
            lead,
            start: tag.start,
            open_end: tag.end,
            close_start: tag.end,
            end: tag.end,
            empty,
            closed: empty,
        };
        if tag.depth == 0 {
            self.found.root = Some(element());
            self.found.root_bound = self.bound.iter().filter(|(_, stack)| !stack.is_empty()).map(|(p, _)| p.clone()).collect();
            self.found.root_meta_prefix = self
                .bound
                .iter()
                .filter(|(p, stack)| !p.0.is_empty() && stack.last().map(String::as_str) == Some(META_URI))
                .map(|(p, _)| p.0.clone())
                .min();
            self.found.root_dc_prefix = self
                .bound
                .iter()
                .filter(|(p, stack)| !p.0.is_empty() && stack.last().map(String::as_str) == Some(DC_URI))
                .map(|(p, _)| p.0.clone())
                .min();
        }
        if tag.depth == 1 && self.found.extension.is_none() && self.is(tag.name, diacraft_doc::DIACRAFT_URN, "") {
            self.found.extension = Some(element());
        }
        if tag.depth == 1 && self.found.meta.is_none() && self.is(tag.name, OFFICE_URI, "meta") {
            self.found.meta = Some(element());
            // The prefixes in force are looked through twice, once for the set and once for the least: each prefix twice.
            self.probes.set(self.probes.get().saturating_add(2 * self.bound.len() as u64));
            self.found.bound = self.bound.iter().filter(|(_, stack)| !stack.is_empty()).map(|(p, _)| p.clone()).collect();
            // One pass finds the least prefix of each of the two namespaces.
            let (mut meta_least, mut dc_least): (Option<&String>, Option<&String>) = (None, None);
            for (p, stack) in self.bound.iter().filter(|(p, _)| !p.0.is_empty()) {
                let least = match stack.last().map(String::as_str) {
                    Some(META_URI) => &mut meta_least,
                    Some(DC_URI) => &mut dc_least,
                    _ => continue,
                };
                if least.is_none_or(|held| p.0 < *held) {
                    *least = Some(&p.0);
                }
            }
            (self.found.meta_prefix, self.found.dc_prefix) = (meta_least.cloned(), dc_least.cloned());
        } else if tag.depth == 2
            && self.found.meta.as_ref().is_some_and(|m| !m.closed)
            && self.found.generator.is_none()
            && self.is(tag.name, META_URI, "generator")
        {
            self.found.generator = Some(element());
        } else if tag.depth == 2
            && self.found.meta.as_ref().is_some_and(|m| !m.closed)
            && self.found.date.is_none()
            && self.is(tag.name, DC_URI, "date")
        {
            self.found.date = Some(element());
        }
        if empty {
            self.undeclare(made);
        } else {
            self.made.push(made);
        }
    }

    /// Notes where the end tag of a noted element is.
    fn closed(&mut self, tag: &Tag<'_>) {
        let note = |slot: &mut Option<Element>| {
            if let Some(e) = slot.as_mut().filter(|e| !e.closed) {
                e.close_start = tag.start;
                e.end = tag.end;
                e.closed = true;
            }
        };
        if tag.depth == 0 {
            note(&mut self.found.root);
        } else if tag.depth == 1 {
            note(&mut self.found.meta);
            note(&mut self.found.extension);
        } else if tag.depth == 2 {
            // One element of this depth is open at a time, so the one that ends is the open one of these.
            note(&mut self.found.generator);
            note(&mut self.found.date);
        }
    }
}

/// Whether `bytes` are a thumbnail the writer accepts: a PNG, and no larger than [`Limits::max_thumbnail_bytes`].
pub(crate) fn check_thumbnail(bytes: &[u8], limits: &Limits) -> Result<(), WriteError> {
    if bytes.len() > limits.max_thumbnail_bytes {
        return Err(WriteError::Limit { what: "bytes of the thumbnail", max: limits.max_thumbnail_bytes as u64 });
    }
    if !bytes.starts_with(&PNG_SIGNATURE) {
        return Err(WriteError::Thumbnail("the picture passed as the thumbnail is not a PNG"));
    }
    Ok(())
}

/// A start tag with the slash of an empty element taken out: the text of the tag up to the `>` that ends it.
fn opened(bytes: &[u8], e: &Element) -> String {
    let raw = String::from_utf8_lossy(bytes.get(e.start..e.open_end).unwrap_or_default());
    format!("{}>", raw.trim_end_matches('>').trim_end_matches('/').trim_end())
}

/// Walks `bytes` once for what is looked for. The scan is charged to the save's bytes before it starts; whether the part scanned is told apart from what was found.
fn look(bytes: &[u8], limits: &Limits, work: &mut WriteWork) -> Result<(Found, bool), WriteError> {
    work.charge_scan(bytes.len(), limits)?;
    let mut walker = Walker { bytes, found: Found::default(), bound: HashMap::new(), made: Vec::new(), spans: Vec::new(), probes: Cell::new(0) };
    let mut container = Work::default();
    let compared_before = count::compared();
    let scanned = scan_tags::<()>(bytes, &limits.container.xml, &mut container, |tag| {
        walker.visit(tag);
        Ok(())
    });
    work.package.scan_events = work.package.scan_events.saturating_add(container.xml_events);
    work.elements_walked = work.elements_walked.saturating_add(container.xml_events);
    work.meta_probes = work.meta_probes.saturating_add(walker.probes.get());
    work.meta_compares = work.meta_compares.saturating_add(count::compared().saturating_sub(compared_before));
    Ok((walker.found, scanned.is_ok()))
}

/// The edit that writes DiaCraft's generator (`generator`), and the time of the save (`modified`, `dc:date`) when there is one, into `office:meta` at `meta`: the text replaced where there is an
/// element, an element added where there is none. The elements added go in together, as one edit, since an empty `office:meta` is replaced whole.
fn put_stamps(bytes: &[u8], found: &Found, meta: &Element, generator: bool, modified: Option<&str>, splicer: &mut Splicer<'_>, work: &mut WriteWork) {
    let generator = generator.then(|| Stamp {
        local: "generator",
        uri: META_URI,
        base: "meta",
        found: found.generator.as_ref(),
        prefix: found.meta_prefix.as_ref(),
        text: escape_value(GENERATOR, b'"'),
    });
    let date = modified.map(|modified| Stamp {
        local: "date",
        uri: DC_URI,
        base: "dc",
        found: found.date.as_ref(),
        prefix: found.dc_prefix.as_ref(),
        text: escape_value(modified, b'"'),
    });
    let mut added = String::new();
    for stamp in generator.into_iter().chain(date) {
        let Stamp { local, uri, base, found: held, prefix: bound, text } = stamp;
        match held {
            Some(e) if !e.empty => splicer.replace(e.open_end, e.close_start, text),
            Some(e) => splicer.replace(e.start, e.end, format!("{}{text}</{}>", opened(bytes, e), e.name)),
            None => {
                // An element of our own, in the prefix the file binds to the namespace, or in one declared on it. **`dc:date` is declared on the root**: the reader takes it as the drawing's
                // time only from an element that holds no attribute, a namespace declaration included, so a declaration on it would keep the time out of the drawing it is read as.
                let (prefix, declare) = match bound {
                    Some(p) => (p.clone(), String::new()),
                    None => {
                        let free = fresh_prefix(base, &found.bound, work);
                        let declaration = format!(" xmlns:{free}=\"{uri}\"");
                        match &found.root {
                            Some(root) if uri == DC_URI => {
                                splicer.insert(root.open_end.saturating_sub(1), declaration);
                                (free, String::new())
                            }
                            _ => (free, declaration),
                        }
                    }
                };
                added.push_str(&format!("<{prefix}:{local}{declare}>{text}</{prefix}:{local}>"));
            }
        }
    }
    if !added.is_empty() {
        if meta.empty {
            splicer.replace(meta.start, meta.end, format!("{}{added}</{}>", opened(bytes, meta), meta.name));
        } else {
            splicer.insert(meta.open_end, added);
        }
    }
}

/// A prefix for a namespace that no element in scope binds: `base`, or `base` and the first number that is free. Each prefix looked at is a probe.
fn fresh_prefix(base: &str, bound: &HashSet<Counted<String>>, work: &mut WriteWork) -> String {
    (0usize..)
        .map(|n| if n == 0 { base.to_owned() } else { format!("{base}{n}") })
        .find(|c| {
            work.meta_probes = work.meta_probes.saturating_add(1);
            let before = count::compared();
            let taken = bound.contains(&Counted(c.clone()));
            work.meta_compares = work.meta_compares.saturating_add(count::compared().saturating_sub(before));
            !taken
        })
        .unwrap_or_else(|| base.to_owned())
}

/// `meta.xml` with the generator DiaCraft's and `dc:date` the time of the save `modified`, when it is given. `None` when the part cannot be edited (it is not scanned, or has no `office:meta`): the caller keeps
/// it as it is and says so. The part is edited whatever its size (the reader's cap on `meta.xml` is for what it reads, and a generator another
/// producer wrote must not stay in a file DiaCraft saved, ODF 1.3 section 4.3.2.1): the scan is linear and charged to the
/// save's bytes, so a part past what the save may scan is refused as `write_limit`.
pub(crate) fn with_generator(bytes: &[u8], modified: Option<&str>, limits: &Limits, work: &mut WriteWork) -> Result<Option<Vec<u8>>, WriteError> {
    let (found, scanned) = look(bytes, limits, work)?;
    let Some(meta) = found.meta.clone().filter(|_| scanned) else { return Ok(None) };
    let mut splicer = Splicer::new(bytes);
    put_stamps(bytes, &found, &meta, true, modified, &mut splicer, work);
    Ok(Some(splicer.apply(work, limits)?))
}

/// `meta.xml` with `dc:date` the time of the save and nothing else changed (an unedited Save As). `None` when the part cannot be edited, as for [`with_generator`].
pub(crate) fn with_date(bytes: &[u8], modified: &str, limits: &Limits, work: &mut WriteWork) -> Result<Option<Vec<u8>>, WriteError> {
    let (found, scanned) = look(bytes, limits, work)?;
    let Some(meta) = found.meta.clone().filter(|_| scanned) else { return Ok(None) };
    let mut splicer = Splicer::new(bytes);
    put_stamps(bytes, &found, &meta, false, Some(modified), &mut splicer, work);
    Ok(Some(splicer.apply(work, limits)?))
}

/// Plans the flat drawing `bytes`: with the generator written (`generator`) and `dc:date` the time of the save `modified` when given, either alone or both, `office:meta` made as the root's
/// first child when there is none (holding only what is written, with a namespace declared on it when the root does not declare it); and the places of the root and of the
/// extension. `None` when the document does not scan.
pub(crate) fn plan_flat<'a>(
    bytes: &'a [u8],
    generator: bool,
    modified: Option<&str>,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<Option<FlatPlan<'a>>, WriteError> {
    let (found, scanned) = look(bytes, limits, work)?;
    let Some(root) = found.root.clone().filter(|_| scanned) else { return Ok(None) };
    let mut splicer = Splicer::new(bytes);
    if generator || modified.is_some() {
        match &found.meta {
            Some(meta) => put_stamps(bytes, &found, meta, generator, modified, &mut splicer, work),
            None => {
                let office = root.name.split_once(':').map_or(String::new(), |(p, _)| format!("{p}:"));
                let mut made = String::new();
                let mut declare = String::new();
                if generator {
                    let prefix = match &found.root_meta_prefix {
                        Some(p) => p.clone(),
                        None => {
                            let free = fresh_prefix("meta", &found.root_bound, work);
                            declare = format!(" xmlns:{free}=\"{META_URI}\"");
                            free
                        }
                    };
                    made = format!("<{prefix}:generator>{}</{prefix}:generator>", escape_value(GENERATOR, b'"'));
                }
                if let Some(modified) = modified {
                    let prefix = match &found.root_dc_prefix {
                        Some(p) => p.clone(),
                        None => {
                            let free = fresh_prefix("dc", &found.root_bound, work);
                            declare.push_str(&format!(" xmlns:{free}=\"{DC_URI}\""));
                            free
                        }
                    };
                    made.push_str(&format!("<{prefix}:date>{}</{prefix}:date>", escape_value(modified, b'"')));
                    // With the time written, what is declared goes on the root: the reader takes the fields of an `office:meta` that holds no attribute.
                    splicer.insert(root.open_end.saturating_sub(1), std::mem::take(&mut declare));
                }
                splicer.insert(root.open_end, format!("<{office}meta{declare}>{made}</{office}meta>"));
            }
        }
    }
    let root_bound = found.root_bound.iter().map(|c| c.0.clone()).collect();
    let extension = found.extension.as_ref().map(|e| (e.lead, e.start, e.end));
    Ok(Some(FlatPlan { splicer, root_open_end: root.open_end, root_close_start: root.close_start, root_bound, extension }))
}

/// A `meta.xml` made for a package that has none, with the `office:version` of the drawing, and none when the drawing declares none (a save never raises the
/// version a package declares).
pub(crate) fn new_meta(version: Option<&str>, modified: Option<&str>) -> String {
    let version = version.map_or_else(String::new, |v| format!(" office:version=\"{}\"", escape_value(v, b'"')));
    // (Dublin Core is declared on the root, as [`put_stamps`] does, so that the date reads back as the drawing's time.)
    let dc = modified.map_or_else(String::new, |_| format!(" xmlns:dc=\"{DC_URI}\""));
    let date = modified.map_or_else(String::new, |m| format!("<dc:date>{}</dc:date>", escape_value(m, b'"')));
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<office:document-meta xmlns:office=\"{OFFICE_URI}\" xmlns:meta=\"{META_URI}\"{dc}{version}><office:meta><meta:generator>{}</meta:generator>{date}</office:meta></office:document-meta>\n",
        escape_value(GENERATOR, b'"')
    )
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/bookkeeping/meta/tests.rs"]
mod tests;
