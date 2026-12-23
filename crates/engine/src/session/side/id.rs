//! The text that names a document of a session: `drawing`, `stencil:<id>` or `master:<n>`.
//!
//! An id is at most 64 bytes of ASCII. A stencil's id is the one `stencil.list` gives the stencil, and a master window's number counts from 1 in the session and is never given
//! twice. The parser never panics on any text and gives words for what it refuses.

mod doc_kind;

pub(crate) use doc_kind::DocKind;

use std::fmt;

use crate::error::shown;

/// The most bytes of an id.
pub(crate) const MAX_ID_BYTES: usize = 64;

/// What a stencil's id follows in the id of its document.
const STENCIL_PREFIX: &str = "stencil:";

/// What a master window's number follows in its id.
const MASTER_PREFIX: &str = "master:";

/// The name of a document of a session.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum DocId {
    /// `drawing`.
    #[default]
    Drawing,
    /// `stencil:<id>`: the stencil with this id in `stencil.list`.
    Stencil(String),
    /// `master:<n>`.
    Master(u32),
}

impl DocId {
    /// The kind of document this names.
    pub(crate) fn kind(&self) -> DocKind {
        match self {
            DocId::Drawing => DocKind::Drawing,
            DocId::Stencil(_) => DocKind::Stencil,
            DocId::Master(_) => DocKind::Master,
        }
    }

    /// The document `text` names, or the words that say why it names none.
    pub(crate) fn parse(text: &str) -> Result<DocId, String> {
        if text.len() > MAX_ID_BYTES {
            return Err(format!("A document id is at most {MAX_ID_BYTES} bytes: use drawing, stencil:ID or master:N, as document.list gives them."));
        }
        if text == "drawing" {
            return Ok(DocId::Drawing);
        }
        if let Some(rest) = text.strip_prefix(STENCIL_PREFIX) {
            return stencil_id(rest).map(|id| DocId::Stencil(id.to_owned())).ok_or_else(|| {
                format!(
                    "`{}` names no stencil: a stencil's document id is stencil: and the id stencil.list gives it, such as stencil:file-1.",
                    shown(text)
                )
            });
        }
        if let Some(rest) = text.strip_prefix(MASTER_PREFIX) {
            return master_number(rest)
                .map(DocId::Master)
                .ok_or_else(|| format!("`{}` names no master window: it is master: and a whole number from 1, such as master:1.", shown(text)));
        }
        Err(format!("`{}` is no document id: use drawing, stencil:ID or master:N, as document.list gives them.", shown(text)))
    }

    /// Whether `id` is a stencil id a document id may hold: 1 to 56 bytes of letters, digits, `-`, `_` and `.`.
    pub(crate) fn is_stencil_id(id: &str) -> bool {
        stencil_id(id).is_some()
    }
}

impl fmt::Display for DocId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DocId::Drawing => f.write_str("drawing"),
            DocId::Stencil(id) => write!(f, "{STENCIL_PREFIX}{id}"),
            DocId::Master(n) => write!(f, "{MASTER_PREFIX}{n}"),
        }
    }
}

/// `rest` when it is a stencil id: it and its prefix are within [`MAX_ID_BYTES`], and it is made of letters, digits, `-`, `_` and `.`.
fn stencil_id(rest: &str) -> Option<&str> {
    let room = MAX_ID_BYTES - STENCIL_PREFIX.len();
    let plain = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.');
    (!rest.is_empty() && rest.len() <= room && rest.bytes().all(plain)).then_some(rest)
}

/// The number `rest` writes, when it is whole digits with no leading zero and fits a `u32`: a master window's number, from 1.
fn master_number(rest: &str) -> Option<u32> {
    if rest.is_empty() || rest.len() > 10 || rest.starts_with('0') || !rest.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    rest.parse().ok()
}
