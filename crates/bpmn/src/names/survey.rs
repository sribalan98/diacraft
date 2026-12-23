//! The walk of a whole tree before anything of it is read: every prefix has to stand for something, and the foreign namespaces that are used are collected.

use std::collections::BTreeSet;

use diacraft_container::xml::El;

use super::{Names, Space, declared};
use crate::error::{Error, ErrorKind};
use crate::limits::{MAX_DECLARATIONS, MAX_DECLARATIONS_EACH};

/// The namespace of `xsi:type` and `xsi:schemaLocation`, which every schema's file may use.
pub(super) const INSTANCE: &str = "http://www.w3.org/2001/XMLSchema-instance";

/// The walk of a whole tree before anything of it is read: every prefix has to stand for something, and the foreign namespaces that are used are collected.
#[derive(Default)]
pub(crate) struct Survey<'a> {
    pub(crate) names: Names<'a>,
    declarations: usize,
    /// The namespaces of other programs, in the order they are met, each once.
    pub(crate) foreign: Vec<&'a str>,
    seen: BTreeSet<&'a str>,
}

impl<'a> Survey<'a> {
    /// Walks `el` and what is in it. The tree is no deeper than the XML reader's limit.
    pub(crate) fn walk(&mut self, el: &'a El) -> Result<(), Error> {
        let own = self.names.enter(el);
        self.declarations = self.declarations.saturating_add(own);
        if own > MAX_DECLARATIONS_EACH {
            return Err(Error::too_large(format!("an element declares more than {MAX_DECLARATIONS_EACH} namespaces")));
        }
        if self.declarations > MAX_DECLARATIONS {
            return Err(Error::too_large(format!("the file declares more than {MAX_DECLARATIONS} namespaces")));
        }
        let uri = self.resolve(el.prefix())?;
        self.meet(uri);
        for (name, _) in el.attrs.iter().filter(|(name, _)| declared(name).is_none()) {
            if let Some((prefix, _)) = name.split_once(':') {
                let uri = self.resolve(prefix)?;
                self.meet(uri);
            }
        }
        for child in el.elements() {
            self.walk(child)?;
        }
        self.names.leave(el);
        Ok(())
    }

    /// What `prefix` stands for, or a refusal: XML with a prefix that stands for nothing is malformed. No prefix and no default namespace is no namespace.
    fn resolve(&mut self, prefix: &str) -> Result<&'a str, Error> {
        if prefix == "xml" {
            return Ok(INSTANCE);
        }
        match self.names.binding(prefix) {
            Some(uri) => Ok(uri),
            None if prefix.is_empty() => Ok(""),
            None => {
                let shown: String = prefix.chars().take(40).flat_map(char::escape_debug).collect();
                Err(Error::new(ErrorKind::NotXml, format!("the namespace prefix `{shown}` is declared nowhere")))
            }
        }
    }

    fn meet(&mut self, uri: &'a str) {
        if Space::of(uri) == Space::Foreign && uri != INSTANCE && self.seen.insert(uri) {
            self.foreign.push(uri);
        }
    }
}
