//! The scan of one part for [`super::flatten`]: the root's span, version and children, the namespaces in force, and the images and references each
//! tag holds.

use std::collections::HashMap;

use diacraft_container::xml_scan::{AttrSpan, Tag, TagKind};

use super::super::super::super::WriteError;
use super::{Held, Image, Look, MOST_PICTURES, XLINK, has_local, text_at};
use crate::ns::{DRAW, OFFICE};
use crate::package::unescape;

/// What one pass over a part holds between tags.
#[derive(Default)]
pub(super) struct Scan {
    pub(super) found: Look,
    bound: HashMap<String, Vec<String>>,
    made: Vec<Vec<String>>,
    spans: Vec<AttrSpan>,
    /// The images (by place in `found.images`) whose end tag is not read yet, with their depth: the ones an `office:binary-data` may be a child of.
    open_images: Vec<(usize, usize)>,
}

impl Scan {
    /// One tag of the part, by its kind.
    pub(super) fn tag(&mut self, bytes: &[u8], tag: &Tag<'_>) -> Result<(), WriteError> {
        match tag.kind {
            TagKind::Close => {
                self.close(tag);
                Ok(())
            }
            TagKind::Open => self.open(bytes, tag),
            TagKind::Empty => self.empty(bytes, tag),
        }
    }

    /// The end of an element: the bindings it opened go out of scope, and its child's span ends at its tag.
    fn close(&mut self, tag: &Tag<'_>) {
        for prefix in self.made.pop().unwrap_or_default() {
            if let Some(stack) = self.bound.get_mut(&prefix) {
                stack.pop();
            }
        }
        while self.open_images.last().is_some_and(|&(_, depth)| depth == tag.depth) {
            self.open_images.pop();
        }
        if tag.depth == 1
            && let Some(child) = self.found.children.last_mut()
            && child.end == child.open_end
            && !child.empty
        {
            (child.close_start, child.end) = (tag.start, tag.end);
        }
    }

    /// An element with content: its declarations stay in scope until its end tag.
    fn open(&mut self, bytes: &[u8], tag: &Tag<'_>) -> Result<(), WriteError> {
        let declared = self.start(bytes, tag)?;
        self.made.push(declared);
        Ok(())
    }

    /// An element with no content: its declarations go out of scope at once.
    fn empty(&mut self, bytes: &[u8], tag: &Tag<'_>) -> Result<(), WriteError> {
        let declared = self.start(bytes, tag)?;
        for prefix in declared {
            if let Some(stack) = self.bound.get_mut(&prefix) {
                stack.pop();
            }
        }
        Ok(())
    }

    /// A start tag: its bindings, its name and the children, images and references it holds.
    fn start(&mut self, bytes: &[u8], tag: &Tag<'_>) -> Result<Vec<String>, WriteError> {
        self.spans.clear();
        if super::tag_attributes(bytes, tag.start, tag.end, &mut self.spans).is_none() {
            return Err(WriteError::Mismatch("a start tag the conversion cannot read the attributes of"));
        }
        let declared = self.declare(bytes, tag)?;
        let (prefix, local) = tag.name.split_once(':').unwrap_or(("", tag.name));
        let uri = uri_of(&self.bound, prefix).unwrap_or_default().to_owned();
        if tag.depth == 0 {
            self.at_root(bytes, tag)?;
        } else if tag.depth == 1 {
            self.add_child(tag, &uri, local);
        }
        self.mark_data(tag, &uri, local);
        self.image(bytes, tag, &uri, local)?;
        self.hrefs(bytes)?;
        Ok(declared)
    }

    /// The namespace declarations of the tags, pushed onto the binding stacks.
    fn declare(&mut self, bytes: &[u8], tag: &Tag<'_>) -> Result<Vec<String>, WriteError> {
        let mut declared = Vec::new();
        for a in &self.spans {
            let name = text_at(bytes, a.name)?;
            let prefix = if name == "xmlns" { Some("") } else { name.strip_prefix("xmlns:") };
            if let Some(prefix) = prefix {
                let uri = unescape(bytes.get(a.value.0..a.value.1).unwrap_or_default());
                if tag.depth == 0 {
                    self.found.decls.push((prefix.to_owned(), uri.clone()));
                }
                self.bound.entry(prefix.to_owned()).or_default().push(uri);
                declared.push(prefix.to_owned());
            }
        }
        Ok(declared)
    }

    /// The root's start tag: its span, its version and any other attribute it has.
    fn at_root(&mut self, bytes: &[u8], tag: &Tag<'_>) -> Result<(), WriteError> {
        self.found.root = (tag.start, tag.end);
        for a in &self.spans {
            let name = text_at(bytes, a.name)?;
            if name.split_once(':').is_some_and(|(_, l)| l == "version") && attr_uri(name, &self.bound).as_deref() == Some(OFFICE) {
                self.found.version = Some(unescape(bytes.get(a.value.0..a.value.1).unwrap_or_default()));
            } else if !(name == "xmlns" || name.starts_with("xmlns:")) {
                self.found.root_attrs = self.found.root_attrs.saturating_add(1);
            }
        }
        Ok(())
    }

    /// A child of the root.
    fn add_child(&mut self, tag: &Tag<'_>, uri: &str, local: &str) {
        let empty = tag.kind == TagKind::Empty;
        self.found.children.push(Held {
            uri: uri.to_owned(),
            local: local.to_owned(),
            start: tag.start,
            open_end: tag.end,
            close_start: tag.end,
            end: tag.end,
            empty,
        });
    }

    /// An `office:binary-data` that is a child of the image whose start tag is the innermost one open: the image has data of its own.
    fn mark_data(&mut self, tag: &Tag<'_>, uri: &str, local: &str) {
        if uri == OFFICE
            && local == "binary-data"
            && let Some(&(at, depth)) = self.open_images.last()
            && depth.checked_add(1) == Some(tag.depth)
            && let Some(image) = self.found.images.get_mut(at)
        {
            image.has_data = true;
        }
    }

    /// A picture whose start tag names a file through an href.
    fn image(&mut self, bytes: &[u8], tag: &Tag<'_>, uri: &str, local: &str) -> Result<(), WriteError> {
        if uri == DRAW && matches!(local, "image" | "fill-image") {
            // An image that names no file is no picture to put inline: it is not kept.
            if has_local(bytes, &self.spans, "href")? {
                if self.found.images.len() >= MOST_PICTURES {
                    return Err(WriteError::Limit { what: "pictures a conversion to a flat document may write inline", max: MOST_PICTURES as u64 });
                }
                self.found
                    .images
                    .try_reserve(1)
                    .map_err(|_| WriteError::Limit { what: "memory for the pictures of a part", max: self.found.images.len() as u64 })?;
                let empty = tag.kind == TagKind::Empty;
                if !empty {
                    // One open image for each image kept at most, and no more than the depth the scan allows.
                    self.open_images
                        .try_reserve(1)
                        .map_err(|_| WriteError::Limit { what: "memory for the pictures of a part", max: self.found.images.len() as u64 })?;
                    self.open_images.push((self.found.images.len(), tag.depth));
                }
                self.found.images.push(Image {
                    end: tag.end,
                    empty,
                    qname: tag.name.to_owned(),
                    fill: local == "fill-image",
                    has_data: false,
                    attrs: self.spans.clone(),
                });
            }
        }
        Ok(())
    }

    /// Every `xlink:href` of the tag, as its text.
    fn hrefs(&mut self, bytes: &[u8]) -> Result<(), WriteError> {
        for a in &self.spans {
            let name = text_at(bytes, a.name)?;
            if name.split_once(':').is_some_and(|(_, l)| l == "href") && attr_uri(name, &self.bound).as_deref() == Some(XLINK) {
                if self.found.hrefs.len() >= 4_000_000 {
                    return Err(WriteError::Limit { what: "href attributes in a part", max: 4_000_000 });
                }
                self.found.hrefs.push(unescape(bytes.get(a.value.0..a.value.1).unwrap_or_default()));
            }
        }
        Ok(())
    }
}

/// The URI `prefix` is bound to in the stack of bindings.
fn uri_of<'a>(bound: &'a HashMap<String, Vec<String>>, prefix: &str) -> Option<&'a str> {
    bound.get(prefix).and_then(|stack| stack.last()).map(String::as_str)
}

/// The URI of the prefix of `name`, when `name` has one.
fn attr_uri(name: &str, bound: &HashMap<String, Vec<String>>) -> Option<String> {
    name.split_once(':').and_then(|(p, _)| uri_of(bound, p).map(str::to_owned))
}
