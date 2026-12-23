//! The attributes of one start tag, found and changed in place: a value is replaced between its quotes, an attribute
//! taken out goes with the white space before it, and one added follows the tag's last attribute; nothing else of the tag moves.
//!
//! Names are found by namespace and not by prefix, as the reader finds them (`read/values/names/attrs.rs`), so a file that binds `svg` to the W3C URI
//! has its `svg:x` found under the name it has. A name the writer adds is never written under a prefix the file binds to
//! another URI: it takes the least prefix bound in scope to ODF's namespace, or declares that namespace once on the tag under a prefix of its own,
//! `svg1`, `svg2`, ... ([`Splicer::declare`]). Only attributes the ownership table owns are written ([`owns`]).

use diacraft_container::xml_scan::{AttrSpan, TagParts, tag_attributes};

use super::super::markup::scan::{DRAW_URI, SVG_URI, Scopes};
use super::super::{WriteError, WriteWork};
use super::{Splicer, escape_value, escaped_len};
use crate::read::values::names::Ns;
use crate::write::elements::own::owns;

/// The attributes of a start tag.
pub(crate) struct TagEdit<'a> {
    bytes: &'a [u8],
    /// Where the start tag begins in the part.
    open_at: usize,
    scope: u32,
    spans: Vec<AttrSpan>,
    parts: TagParts,
    /// The prefixes this tag has been given for namespaces it did not bind: the URI and the prefix.
    declared: Vec<(&'static str, String)>,
    /// Whether the attributes written are noted for the check of the bytes made as written on a shape element (the default): the tag of a style
    /// or a page layout is not a shape element, and is checked by what it names ([`TagEdit::untracked`]).
    track: bool,
    /// The namespace each attribute that [`TagEdit::find`] found was found in: what the ownership of an attribute is judged by.
    found: std::cell::RefCell<Vec<(usize, Ns)>>,
}

impl<'a> TagEdit<'a> {
    /// The attributes of the start tag at `open` of `bytes`, in the scope `scope`. Charged to the work as bytes of attributes looked at.
    pub(crate) fn new(bytes: &'a [u8], open: (usize, usize), scope: u32, work: &mut WriteWork) -> Result<TagEdit<'a>, WriteError> {
        work.charge_attribute_bytes(open.1 - open.0)?;
        let mut spans = Vec::new();
        let parts =
            tag_attributes(bytes, open.0, open.1, &mut spans).ok_or(WriteError::Mismatch("a start tag the writer cannot read the attributes of"))?;
        Ok(TagEdit { bytes, open_at: open.0, scope, spans, parts, declared: Vec::new(), track: true, found: std::cell::RefCell::new(Vec::new()) })
    }

    /// [`TagEdit::new`] for a tag that is not a shape element: what is written on it is not noted as written on a shape.
    pub(crate) fn untracked(bytes: &'a [u8], open: (usize, usize), scope: u32, work: &mut WriteWork) -> Result<TagEdit<'a>, WriteError> {
        let mut tag = TagEdit::new(bytes, open, scope, work)?;
        tag.track = false;
        Ok(tag)
    }

    fn name(&self, a: &AttrSpan) -> &str {
        std::str::from_utf8(self.bytes.get(a.name.0..a.name.1).unwrap_or_default()).unwrap_or_default()
    }

    /// The index of the first attribute that is `local` in `ns`.
    pub(crate) fn find(&self, scopes: &mut Scopes, ns: Ns, local: &str, work: &mut WriteWork) -> Option<usize> {
        let at = self.spans.iter().position(|a| {
            let name = self.name(a);
            if name == "xmlns" || name.starts_with("xmlns:") {
                return false;
            }
            match name.split_once(':') {
                Some((prefix, l)) => l == local && scopes.ns_of_prefix(self.scope, prefix, work) == ns,
                None => ns == Ns::None && name == local,
            }
        })?;
        self.found.borrow_mut().push((at, ns));
        Some(at)
    }

    /// The attributes of the tag that are in `ns`, as their places and local names, in the order written. (Each is noted as found in `ns`, so that the editor's
    /// ownership check judges it by that namespace.)
    pub(crate) fn in_namespace(&self, scopes: &mut Scopes, ns: Ns, work: &mut WriteWork) -> Vec<(usize, String)> {
        let mut out = Vec::new();
        for (i, a) in self.spans.iter().enumerate() {
            let name = self.name(a);
            if name == "xmlns" || name.starts_with("xmlns:") {
                continue;
            }
            if let Some((prefix, local)) = name.split_once(':')
                && scopes.ns_of_prefix(self.scope, prefix, work) == ns
            {
                self.found.borrow_mut().push((i, ns));
                out.push((i, local.to_owned()));
            }
        }
        out
    }

    /// The text of the attribute at `at`, as the file writes it between its quotes, references resolved.
    pub(crate) fn text(&self, at: usize) -> String {
        self.spans.get(at).map_or_else(String::new, |a| crate::package::unescape(self.bytes.get(a.value.0..a.value.1).unwrap_or_default()))
    }

    /// The value of the attribute at `at` **as the reader reads it** (XML 1.0 section 3.3.3, `diacraft_container::xml`): each literal tab, line feed and carriage return
    /// (a `CR LF` is one) is a space, and the references are then resolved, so a tab written as `&#9;` stays one. [`TagEdit::text`] keeps a literal tab a tab, which is
    /// the text of the bytes and not the name the reader gives the shape: an id written with a tab was `&#9;`, which the reader keeps, and
    /// the shape's own `id<TAB>9` was `id 9` to it. The work is the value's length, which the tag's scan counted.
    pub(crate) fn read_text(&self, at: usize) -> String {
        let raw = self.spans.get(at).and_then(|a| self.bytes.get(a.value.0..a.value.1)).unwrap_or_default();
        let mut spaced: Vec<u8> = Vec::with_capacity(raw.len());
        let mut bytes = raw.iter().copied().peekable();
        while let Some(b) = bytes.next() {
            match b {
                b'\r' if bytes.peek() == Some(&b'\n') => {
                    bytes.next();
                    spaced.push(b' ');
                }
                b'\t' | b'\n' | b'\r' => spaced.push(b' '),
                _ => spaced.push(b),
            }
        }
        crate::package::unescape(&spaced)
    }

    /// Replaces the value of the attribute at `at`, in its own quotes. The attribute is the file's own, and keeps the name and the binding it has:
    /// where the file binds `svg` to the W3C namespace, a `svg:width` is replaced under that binding (this edits what the file already says; the rule
    /// that a name stands under ODF's own namespace governs only the attributes the writer adds, [`TagEdit::add`]).
    pub(crate) fn set(&self, splicer: &mut Splicer<'_>, at: usize, text: &str) -> Result<(), WriteError> {
        let a = self.spans.get(at).ok_or(WriteError::Mismatch("an attribute that is not on the tag"))?;
        self.check_owned(at, a)?;
        let text = crate::fault::text(text);
        splicer.replace(a.value.0, a.value.1, escape_value(&text, a.quote));
        if crate::fault::repeated() {
            splicer.insert(self.parts.attrs_end, format!(" {}=\"1cm\"", self.name(a)));
        }
        let local = self.name(a).rsplit(':').next().unwrap_or_default();
        if self.track {
            // (`dr3d:transform` shares its local name with `draw:transform`: the namespace the attribute was found in says which it is.)
            let found = self.found.borrow().iter().any(|(i, ns)| *i == at && *ns == Ns::Dr3d);
            splicer.note_written(self.open_at, if found { Ns::Dr3d } else { owned_ns(local) }, local);
        }
        Ok(())
    }

    /// The bytes [`TagEdit::set`] writes for `text` as the value of the attribute at `at`, in the quotes the attribute has: its escaped length, which the splicer keeps
    /// until the part is written. 0 for an attribute that is not on the tag (`set` refuses it).
    pub(crate) fn written_len(&self, at: usize, text: &str) -> u64 {
        self.spans.get(at).map_or(0, |a| escaped_len(text, a.quote))
    }

    /// Takes the attribute at `at` out, with the white space before it.
    pub(crate) fn remove(&self, splicer: &mut Splicer<'_>, at: usize) -> Result<(), WriteError> {
        let a = self.spans.get(at).ok_or(WriteError::Mismatch("an attribute that is not on the tag"))?;
        self.check_owned(at, a)?;
        splicer.remove(a.lead, a.end);
        Ok(())
    }

    /// The tag as the file writes it, but for the attributes at `gone`, each taken out with the white space before it: `None` for a tag that is not text.
    pub(crate) fn without(&self, gone: &[usize]) -> Option<String> {
        let mut spans: Vec<&AttrSpan> = gone.iter().filter_map(|at| self.spans.get(*at)).collect();
        spans.sort_unstable_by_key(|a| a.lead);
        let mut out = String::new();
        let mut from = self.open_at;
        for a in spans {
            out.push_str(std::str::from_utf8(self.bytes.get(from..a.lead)?).ok()?);
            from = a.end;
        }
        // (The tag ends at its `>`, which the attributes' end is the last place before that a quote may hide.)
        let rest = self.bytes.get(from..)?;
        let past = self.parts.attrs_end.checked_sub(from)?;
        let end = rest.iter().skip(past).position(|b| *b == b'>')?.checked_add(past)?.checked_add(1)?;
        out.push_str(std::str::from_utf8(rest.get(..end)?).ok()?);
        Some(out)
    }

    /// Refuses an attribute the table does not own: the name written as the table spells it, by ODF's conventional prefix.
    fn check_owned(&self, at: usize, a: &AttrSpan) -> Result<(), WriteError> {
        let name = self.name(a);
        let local = name.rsplit(':').next().unwrap_or_default();
        // By the namespace the attribute was found in, and, for one that was not looked for, by the conventional prefix it is written under.
        let found = self.found.borrow().iter().find(|(i, _)| *i == at).map(|(_, ns)| *ns);
        let prefix = match found {
            Some(ns) => conventional(ns).map(|(p, _)| p),
            None => name.split_once(':').map(|(p, _)| p).filter(|p| ["svg", "draw", "fo", "style", "text", "dr3d"].contains(p)),
        };
        let owned = match found {
            // DiaCraft's own attributes: the writer owns the names `ext::names::owned` lists, and keeps every other (the last row of "Styles").
            Some(Ns::Diacraft) => crate::ext::names::owned(local),
            _ => prefix.is_some_and(|p| owns(&format!("{p}:{local}")).is_some()),
        };
        if owned { Ok(()) } else { Err(WriteError::Mismatch("an attribute the ownership table does not own")) }
    }

    /// Adds `xml:id` valued `text` after the tag's last attribute (the prefix `xml` is bound without a declaration), unless the tag has one.
    pub(crate) fn add_xml_id(&self, splicer: &mut Splicer<'_>, text: &str) -> Result<(), WriteError> {
        let spans = &self.spans;
        let has = spans.iter().any(|a| self.bytes.get(a.name.0..a.name.1) == Some(b"xml:id".as_slice()));
        if has {
            return Err(WriteError::Mismatch("an attribute the tag already has is not added again"));
        }
        splicer.insert(self.parts.attrs_end, format!(" xml:id=\"{}\"", escape_value(text, b'"')));
        Ok(())
    }

    /// Adds the attribute `local` of the namespace `ns` (the drawing's or the SVG one), valued `text`, after the tag's last attribute, under the
    /// least prefix the scope binds to ODF's own namespace, or under a prefix declared on the tag for it when there is none.
    pub(crate) fn add(
        &mut self,
        splicer: &mut Splicer<'_>,
        scopes: &mut Scopes,
        work: &mut WriteWork,
        ns: Ns,
        local: &str,
        text: &str,
    ) -> Result<(), WriteError> {
        let (conventional_prefix, uri) = conventional(ns).ok_or(WriteError::Mismatch("a namespace the writer does not write attributes of"))?;
        let table_owns = if ns == Ns::Diacraft { crate::ext::names::owned(local) } else { owns(&format!("{conventional_prefix}:{local}")).is_some() };
        if !table_owns {
            return Err(WriteError::Mismatch("an attribute the ownership table does not own"));
        }
        // An attribute the tag already has, whatever its value, is replaced and never added again: a tag that names one twice is not XML.
        if self.find(scopes, ns, local, work).is_some() {
            return Err(WriteError::Mismatch("an attribute the tag already has is not added again"));
        }
        let prefix = match self.declared.iter().find(|(u, _)| *u == uri) {
            Some((_, p)) => p.clone(),
            None => match scopes.prefix_for(self.scope, uri, work) {
                Some(p) => p,
                None => {
                    let fresh = scopes.fresh_prefix(conventional_prefix, work);
                    // **Once for the tag**: the editor makes one `TagEdit` for each edit of a shape, and the splicer knows what the edits before this one declared on the tag.
                    if splicer.declare(self.open_at, self.parts.attrs_end, &fresh, uri) {
                        work.attributes_written = work.attributes_written.saturating_add(1);
                        if crate::fault::declared_twice() {
                            splicer.insert(self.parts.attrs_end, format!(" xmlns:{fresh}=\"{uri}\""));
                        }
                    }
                    self.declared.push((uri, fresh.clone()));
                    fresh
                }
            },
        };
        let text = crate::fault::text(text);
        splicer.insert(self.parts.attrs_end, format!(" {prefix}:{local}=\"{}\"", escape_value(&text, b'"')));
        if crate::fault::repeated() {
            splicer.insert(self.parts.attrs_end, format!(" {prefix}:{local}=\"1cm\""));
        }
        if self.track {
            splicer.note_written(self.open_at, ns, local);
        }
        Ok(())
    }
}

/// The namespace of an attribute the writer owns, from its local name: the SVG namespace's when the table owns `svg:` of it, else the drawing's.
fn owned_ns(local: &str) -> Ns {
    if owns(&format!("svg:{local}")).is_some() {
        Ns::Svg
    } else if owns(&format!("fo:{local}")).is_some() {
        Ns::Fo
    } else if owns(&format!("draw:{local}")).is_some() {
        Ns::Draw
    } else if owns(&format!("text:{local}")).is_some() {
        Ns::Text
    } else {
        Ns::Style
    }
}

/// The conventional prefix and the URI of a namespace the writer writes attributes of.
fn conventional(ns: Ns) -> Option<(&'static str, &'static str)> {
    match ns {
        Ns::Draw => Some(("draw", DRAW_URI)),
        Ns::Svg => Some(("svg", SVG_URI)),
        Ns::Fo => Some(("fo", super::super::markup::scan::FO_URI)),
        Ns::Style => Some(("style", super::super::markup::scan::STYLE_URI)),
        Ns::Text => Some(("text", super::super::markup::scan::TEXT_URI)),
        Ns::Dr3d => Some(("dr3d", super::super::markup::scan::DR3D_URI)),
        Ns::Diacraft => Some((crate::ext::names::PREFIX, super::super::markup::scan::DIACRAFT_URI)),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/splice/attrs/tests.rs"]
mod tests;
