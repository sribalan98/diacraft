//! The elements this reader follows.

use crate::html::{RunFmt, Script};

/// The elements this reader follows. A kind that is not here is not followed (its tags are skipped and its text is read).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum El {
    B,
    Strong,
    I,
    Em,
    U,
    Ins,
    S,
    Strike,
    Del,
    Sub,
    Sup,
    Font,
    Span,
    A,
    Div,
    P,
    Heading,
    Blockquote,
    Pre,
    Ul,
    Ol,
    Li,
    Table,
    Section,
    Tr,
    Cell,
}

impl El {
    /// A block ends the paragraph before it and after it.
    pub(super) fn is_block(self) -> bool {
        matches!(self, El::Div | El::P | El::Heading | El::Blockquote | El::Pre | El::Ul | El::Ol | El::Li | El::Table | El::Section | El::Tr)
    }

    /// What the element gives the format of its text before its own `style` is read.
    pub(super) fn give(self, fmt: &mut RunFmt) {
        match self {
            El::B | El::Strong | El::Heading => fmt.bold = Some(true),
            El::I | El::Em => fmt.italic = Some(true),
            El::U | El::Ins => fmt.underline = Some(true),
            El::S | El::Strike | El::Del => fmt.strike = Some(true),
            El::Sub => fmt.script = Script::Sub,
            El::Sup => fmt.script = Script::Super,
            _ => {}
        }
    }
}
