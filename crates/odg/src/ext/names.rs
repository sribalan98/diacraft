//! The names of DiaCraft's extension in a drawing: each an `NCName` in the namespace [`URN`], on the `style:graphic-properties` of a shape's own
//! automatic style (`docs/diacraft-format.md` 7.3 lists them all).
//!
//! A cell's or a section's name in an attribute's name is escaped as an `NCName` ([`escape`]), and a `gone` token names what the reader would rebuild
//! and the model lacks ([`Gone`]). The writer owns the names [`owned`] lists. A name of the namespace this build does not know, an `fp-` name of a
//! newer build's included, is read as nothing and kept as it is.

use diacraft_doc::SectionKey;
use diacraft_sheetxml::passthrough::canonical_u32;

/// The namespace (`diacraft_doc::DIACRAFT_URN`).
pub(crate) const URN: &str = diacraft_doc::DIACRAFT_URN;

/// The prefix DiaCraft writes for the namespace.
pub(crate) const PREFIX: &str = "diacraft";

/// The version of the extension this build writes and reads: a reader that meets a higher one reads the names it knows, keeps the rest and warns
/// once.
pub(crate) const VERSION: &str = diacraft_doc::DIACRAFT_VERSION;

/// The attribute names of one tier-2 shape that are not sections.
pub(crate) const ID: &str = "id";
pub(crate) const NAME: &str = "name";
pub(crate) const NAME_U: &str = "name-u";
pub(crate) const MASTER: &str = "master";
pub(crate) const MASTER_SHAPE: &str = "master-shape";
/// The kind of shape a shape is when it is not what the reader gives (`Shape`): `Guide`, which no ODF element is.
pub(crate) const TYPE: &str = "type";
pub(crate) const CELLS: &str = "cells";
/// The glue of the ends of a segment written as a polyline or a path: the `Connect` rows the element has no place for.
pub(crate) const CONNECTS: &str = "connects";
pub(crate) const TEXT: &str = "text";
/// Where the words of a shape are, when they are not in a place of its element that every reader takes them from: [`WORDS_IMAGE`].
pub(crate) const WORDS: &str = "words";
/// The value of [`WORDS`] for a picture whose text is in the `draw:image` of its frame.
pub(crate) const WORDS_IMAGE: &str = "image";
/// Whether the shape's text ends in a line break that its markup has no paragraph for ([`super::last_break`]): [`TEXT_END_LF`].
pub(crate) const TEXT_END: &str = "text-end";
/// The one value of [`TEXT_END`].
pub(crate) const TEXT_END_LF: &str = "lf";
pub(crate) const GONE: &str = "gone";
/// The VSDX data of the shape that no ODF attribute says: its attributes and elements, `Data1` to `Data3`, its deleted flag, its kind and its slots, as one fragment of the
/// codec (a shape's shell, `shell.rs`).
pub(crate) const VSDX: &str = "vsdx";
/// The foreign data of the shape beyond its picture: one fragment of the codec, in the shell of a shape that holds nothing else.
pub(crate) const FOREIGN: &str = "foreign";
/// The markup of the element a stand-in custom shape was written for that the custom shape takes nowhere: one fragment of the codec, in the shell of a shape that holds nothing
/// else.
pub(crate) const MARKUP: &str = "markup";
/// The record of an extrusion made from inherited values (`shape-effects.md`).
pub(crate) const INHERITED_EXTRUSION: &str = "inherited-extrusion";
const SECTION: &str = "s-";

/// The attribute that says the version of the extension: owned by the writer, which sets it while any attribute of the extension is on the element and takes
/// it out with the last.
pub(crate) const VERSION_ATTR: &str = "version";

/// The attribute of DiaCraft's namespace on the `style:text-properties` of the automatic text style that says the size a text has when it states none: the size is
/// no row's, so the reader holds it as written and makes no cell of it. A style of another program has none.
pub(crate) const DEFAULT_SIZE_ATTR: &str = "default-size";

const HEX: &[u8; 16] = b"0123456789ABCDEF";

/// What one token of `gone` names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Gone {
    Cell(String),
    Section(SectionKey),
    Name,
    NameU,
    Text,
}

impl Gone {
    /// The token as it is written.
    pub(crate) fn token(&self) -> String {
        match self {
            Gone::Cell(name) => format!("c.{}", escape(name)),
            Gone::Section(key) => format!("s.{}.{}", escape(key.name.as_str()), key.ix.map_or_else(|| "_".to_owned(), |ix| ix.to_string())),
            Gone::Name => NAME.to_owned(),
            Gone::NameU => NAME_U.to_owned(),
            Gone::Text => TEXT.to_owned(),
        }
    }

    /// The thing a token names, or `None` for a token that names none (read as nothing).
    pub(crate) fn parse(token: &str) -> Option<Gone> {
        match token {
            NAME => return Some(Gone::Name),
            NAME_U => return Some(Gone::NameU),
            TEXT => return Some(Gone::Text),
            _ => {}
        }
        if let Some(name) = token.strip_prefix("c.") {
            return unescape(name).filter(|n| !n.is_empty()).map(Gone::Cell);
        }
        let rest = token.strip_prefix("s.")?;
        let (name, ix) = rest.split_once('.')?;
        let ix = if ix == "_" { None } else { Some(canonical_u32(ix)?) };
        let name = unescape(name).filter(|n| !n.is_empty())?;
        Some(Gone::Section(SectionKey::new(&name, ix)))
    }
}

/// Whether the attribute `local` of the extension is one the writer owns: it writes it, replaces it and takes it out as the cells it stands for
/// change (the last row of "Styles"). **The fingerprints of tier 3 are owned**: a save that rewrites an item writes its fingerprint
/// again or takes it out, since one left as the file had it would call the item stale on the next read. `links`, `filled`, `glue` and `face`, the
/// foreign names and an `fp-` name this build does not know are kept as the file has them.
pub(crate) fn owned(local: &str) -> bool {
    matches!(
        local,
        VERSION_ATTR
            | ID
            | NAME
            | NAME_U
            | MASTER
            | MASTER_SHAPE
            | TYPE
            | CELLS
            | CONNECTS
            | TEXT
            | WORDS
            | TEXT_END
            | GONE
            | VSDX
            | FOREIGN
            | MARKUP
            | INHERITED_EXTRUSION
    ) || local == super::member_positions::ATTR
        || local == super::line_place::ATTR
        || section_of_attr(local).is_some()
        || super::fingerprint::Key::parse(local).is_some()
}

/// A name escaped as an `NCName`: an ASCII letter or digit stands for itself, and any other byte of its UTF-8 is `_` and two
/// upper-case hexadecimal digits (`_` itself is `_5F`, a `.` is `_2E`). An escaped name is a run of letters, digits and `_`, which leaves `-` and `.`
/// free to separate.
pub(crate) fn escape(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for b in name.bytes() {
        if b.is_ascii_alphanumeric() {
            out.push(char::from(b));
        } else {
            out.push('_');
            out.push(char::from(HEX[usize::from(b >> 4)]));
            out.push(char::from(HEX[usize::from(b & 15)]));
        }
    }
    out
}

/// The name `escape` made `text` from, or `None` for text that is not an escaped name.
pub(crate) fn unescape(text: &str) -> Option<String> {
    let mut bytes: Vec<u8> = Vec::with_capacity(text.len());
    let mut it = text.bytes();
    while let Some(b) = it.next() {
        if b == b'_' {
            let hi = hex(it.next()?)?;
            let lo = hex(it.next()?)?;
            bytes.push(hi << 4 | lo);
        } else if b.is_ascii_alphanumeric() {
            bytes.push(b);
        } else {
            return None;
        }
    }
    String::from_utf8(bytes).ok()
}

fn hex(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// The attribute that holds the section `key`: `s-Geometry-0`, `s-User`.
pub(crate) fn section_attr(key: &SectionKey) -> String {
    match key.ix {
        Some(ix) => format!("{SECTION}{}-{ix}", escape(key.name.as_str())),
        None => format!("{SECTION}{}", escape(key.name.as_str())),
    }
}

/// The section an attribute holds, from its local name; `None` for a name that is not a section's.
pub(crate) fn section_of_attr(local: &str) -> Option<SectionKey> {
    let rest = local.strip_prefix(SECTION)?;
    let (name, ix) = match rest.split_once('-') {
        Some((name, ix)) => (name, Some(canonical_u32(ix)?)),
        None => (rest, None),
    };
    let name = unescape(name).filter(|n| !n.is_empty())?;
    Some(SectionKey::new(&name, ix))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/ext/names/tests.rs"]
mod tests;
