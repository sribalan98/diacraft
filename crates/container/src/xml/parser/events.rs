//! The event arms of the XML parser: declarations, doctypes, character data, comments and instructions.

use quick_xml::events::{BytesDecl, BytesText, Event};

use crate::xml::{DoctypeRefusal, Node, XmlError, doctype_accepted, malformed};

use super::{Parser, check_chars, encoding_matches, is_name, line_ends, resolve_reference};

impl<'t> Parser<'t> {
    /// An XML declaration: only before anything else, version 1.0, and an encoding the bytes are.
    pub(super) fn declaration(&mut self, decl: BytesDecl<'_>, offset: usize, in_prolog: bool) -> Result<(), XmlError> {
        if !in_prolog || self.prolog_content {
            return Err(malformed(offset, "an XML declaration that is not at the start"));
        }
        self.prolog_content = true;
        match decl.version() {
            Ok(v) if v == "1.0" => {}
            _ => return Err(malformed(offset, "an XML version other than 1.0")),
        }
        if let Some(declared) = decl.encoding() {
            let declared = declared.map_err(|e| malformed(offset, e.to_string()))?.into_owned();
            if !encoding_matches(&declared, self.encoding) && !self.read_as_us_ascii(&declared) {
                return Err(malformed(
                    offset,
                    format!("the declared encoding {declared:?} is not the encoding of the bytes, or is not UTF-8 or UTF-16"),
                ));
            }
        }
        Ok(())
    }

    /// A DOCTYPE: accepted only as the shared rule says, its characters checked, and after it no second one.
    pub(super) fn doctype(&mut self, doctype: BytesText<'_>, offset: usize, in_prolog: bool) -> Result<(), XmlError> {
        let spelled =
            self.text.get(offset..).and_then(|at| at.strip_prefix("<!DOCTYPE")).is_some_and(|after| after.starts_with([' ', '\t', '\r', '\n']));
        let content = doctype.into_inner();
        match doctype_accepted(self.options.allow_external_doctype, spelled, in_prolog, self.doctype_seen, &content) {
            Ok(()) => {}
            Err(DoctypeRefusal::Spelling) => return Err(malformed(offset, "a DOCTYPE not written `<!DOCTYPE` and a space")),
            Err(DoctypeRefusal::Dtd) => return Err(XmlError::EntityRefused { offset, what: "a DTD".to_owned() }),
        }
        check_chars(&content, offset)?;
        self.doctype_seen = true;
        self.prolog_content = true;
        Ok(())
    }

    /// Text, a reference's text or a CDATA section, kept as the tree reads it.
    pub(super) fn character_data(&mut self, event: Event<'_>, offset: usize) -> Result<(), XmlError> {
        match event {
            Event::Text(t) => {
                // The text as written: no line-end normalisation here, `line_ends` below is the one place that does it.
                let s = t.into_inner();
                check_chars(&s, offset)?;
                // XML 1.0 section 2.4: `]]>` may not appear in character data (`]]&gt;` may).
                if s.contains("]]>") {
                    return Err(malformed(offset, "`]]>` in character data"));
                }
                self.text(line_ends(&s), offset, false)?;
            }
            Event::GeneralRef(r) => {
                let body = r.into_inner();
                let s = resolve_reference(&body, offset)?;
                // A reference is not a literal line break: no `line_ends`, a `&#13;` stays a CR.
                self.text(s, offset, true)?;
            }
            Event::CData(c) => {
                let s = c.into_inner();
                check_chars(&s, offset)?;
                self.leaf(Node::CData(line_ends(&s).into_owned()), offset)?;
            }
            _ => {}
        }
        Ok(())
    }

    /// A comment or a processing instruction: outside the root it only marks that the prolog has content; inside it is a leaf.
    pub(super) fn comment_or_instruction(&mut self, event: Event<'_>, offset: usize, in_prolog: bool) -> Result<(), XmlError> {
        match event {
            Event::Comment(c) => {
                self.prolog_content |= in_prolog;
                let s = c.into_inner();
                check_chars(&s, offset)?;
                if !self.stack.is_empty() {
                    self.leaf(Node::Comment(line_ends(&s).into_owned()), offset)?;
                }
            }
            Event::PI(pi) => {
                self.prolog_content |= in_prolog;
                let target = pi.target().to_owned();
                if target.eq_ignore_ascii_case("xml") {
                    return Err(malformed(offset, "`xml` is not a processing instruction target"));
                }
                if !is_name(&target) {
                    return Err(malformed(offset, "a processing instruction whose target is not an XML name"));
                }
                let data = pi.content();
                check_chars(data, offset)?;
                if !self.stack.is_empty() {
                    self.leaf(Node::Pi { target, data: line_ends(data.trim_start()).into_owned() }, offset)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
}
