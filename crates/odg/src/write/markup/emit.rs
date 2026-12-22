//! The text of an element the writer makes new (a new style, a new shape): written under the prefixes the
//! place it goes in binds to ODF's own namespaces, and under a prefix of its own, declared on the new element, for one it does not bind (a name is
//! never written under a prefix the file binds to another URI, so a file that binds `svg` to the W3C's has its new `svg:` names
//! under `svg1`).

use super::scan::{DRAW_URI, FO_URI, STYLE_URI, SVG_URI, Scopes, TEXT_URI};
use crate::read::values::names::Ns;
use crate::write::splice::escape_value;
use crate::write::{WriteWork, splice};

/// The prefixes a new element is written under, and the declarations its root tag carries for those the place does not bind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Pfx {
    pub draw: String,
    pub svg: String,
    pub fo: String,
    pub style: String,
    pub text: String,
    /// ` xmlns:svg1="..."` for each prefix of the five that is new, to put on the first tag of the new element.
    pub declare: String,
}

impl Pfx {
    /// The prefixes for an element put where the namespaces in `scope` are in force.
    pub(crate) fn of(scopes: &mut Scopes, scope: u32, work: &mut WriteWork) -> Pfx {
        let mut declare = String::new();
        let mut one = |scopes: &mut Scopes, uri: &str, base: &str| -> String {
            match scopes.prefix_for(scope, uri, work) {
                Some(p) => p,
                None => {
                    let fresh = scopes.fresh_prefix(base, work);
                    declare.push_str(&format!(" xmlns:{fresh}=\"{uri}\""));
                    fresh
                }
            }
        };
        let draw = one(scopes, DRAW_URI, "draw");
        let svg = one(scopes, SVG_URI, "svg");
        let fo = one(scopes, FO_URI, "fo");
        let style = one(scopes, STYLE_URI, "style");
        let text = one(scopes, TEXT_URI, "text");
        Pfx { draw, svg, fo, style, text, declare }
    }

    /// The prefix of the namespace `ns` of an attribute the writer writes.
    pub(crate) fn of_ns(&self, ns: Ns) -> &str {
        match ns {
            Ns::Svg => &self.svg,
            Ns::Fo => &self.fo,
            Ns::Style => &self.style,
            Ns::Text => &self.text,
            // LibreOffice's extension (`loext:shadow-blur`), declared on the element that holds it (`crate::write::styling::fx::LOEXT_URI`); no other name is written under it.
            Ns::Other => "loext",
            _ => &self.draw,
        }
    }

    /// ` prefix:local="value"`, the value escaped. **A `local` that is no NCName writes nothing**: it is never written into the markup, whatever the caller meant (an attribute name with a
    /// quote, a space or a `>` in it would put markup of its own into the part); a caller whose names come from a file uses [`Pfx::attr_checked`] and refuses in words.
    pub(crate) fn attr(&self, ns: Ns, local: &str, value: &str) -> String {
        if !super::kept::is_ncname(local) {
            return String::new();
        }
        format!(" {}:{local}=\"{}\"", self.of_ns(ns), escape_value(value, b'"'))
    }

    /// [`Pfx::attr`] for a name and a value that come from a file: refused in words when the name is no NCName or the value holds a character XML 1.0 does not allow.
    pub(crate) fn attr_checked(&self, ns: Ns, local: &str, value: &str) -> Result<String, crate::write::WriteError> {
        if !super::kept::is_ncname(local) || splice::has_bad_char(value) {
            return Err(crate::write::WriteError::Unsupported(splice::WORDS_XML_CHAR));
        }
        Ok(self.attr(ns, local, value))
    }

    /// The same declarations, kept for the first tag only: later tags of one new element write none.
    pub(crate) fn without_declarations(&self) -> Pfx {
        Pfx { declare: String::new(), ..self.clone() }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/markup/emit/tests.rs"]
mod tests;
