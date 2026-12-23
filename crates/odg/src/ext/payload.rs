//! What a shape's own automatic style carries of tier 2, as a value ([`Tier2`]): the cells, sections and text the reader would not rebuild from the
//! shape's native markup, and the few fields of the shape that are no cell, with their encoding in the attributes of [`super::names`] ([`encode`])
//! and the inverse ([`decode`], [`apply`]).
//!
//! **The fragments** are XML text: a `Sheet` of `Cell` elements (`cells`), a `Sheet` of one `Section` (`s-...`) or a `Text`, in no namespace, written
//! and read by the ShapeSheet codec (`diacraft-sheetxml`), so that whatever a sheet keeps of a cell, a row and a section rides. LibreOffice
//! keeps the escaped value exactly.
//!
//! **Costs.** A fragment is charged by its bytes before it is parsed, parsed within the container's caps for a tree, read by a sheet reader whose
//! budgets are the document's own, and never kept longer than the shape that holds it.
mod bare;
mod glue;
mod read_state;
mod tier2;

use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{CellName, Cells, RawNode, Section, ShapeType, Sheet, Text, TextPart};
use diacraft_sheetxml::passthrough::{canonical_u32, raw_element};
use diacraft_sheetxml::{Cx, Scope};

use super::names::{self, Gone};
use crate::error::OdgError;
use crate::ext::fingerprint::DIGITS;
use crate::read::{ITEM_BYTES, Reader};
pub(crate) use bare::Bare;
pub(crate) use glue::Glue;
pub(crate) use read_state::ReadState;
pub(crate) use tier2::Tier2;

/// The most one attribute of the extension may hold, in bytes: a section is refused past it by the writer (the reader reads what a file holds up to
/// the container's cap for an attribute, a megabyte).
pub(crate) const MOST_ITEM_BYTES: usize = 512 * 1024;

/// The most attributes of the extension one style is read with: a section each, a fingerprint for each section (tier 3 fingerprints the `Geometry` sections, a
/// subset of them), and the fixed names (sixteen, and the text's, the names', the master link's and the eleven cells' fingerprints).
pub(crate) const MOST_ATTRIBUTES: usize = 2 * diacraft_doc::MAX_SECTIONS_PER_SHEET + 32;

/// The most glue a segment has: one for each end.
const MOST_GLUE: usize = 2;

/// The state the attribute families of [`decode`] read into.
struct Decode<'a, 'r> {
    r: &'a mut Reader<'r>,
    t: Tier2,
}

// ------------------------------------------------------------------------------------------------------------------ writing

/// The text of `el`, or `None` when it holds a character XML cannot hold.
pub(crate) fn text_of(el: &El) -> Option<String> {
    let mut out = Vec::new();
    diacraft_container::xml::write_element(&mut out, el).ok()?;
    String::from_utf8(out).ok()
}

/// The `Sheet` fragment holding `cells` and `sections`.
pub(crate) fn sheet_fragment(cells: &Cells, sections: &[Arc<Section>]) -> Option<String> {
    let sheet = Sheet { cells: cells.clone(), sections: sections.to_vec(), ..Sheet::default() };
    text_of(&diacraft_sheetxml::build::sheet_only_el("Sheet", &sheet))
}

/// The fragment of a shape's shell: the codec's `shape` element (it declares DiaCraft's namespace itself), as XML text. `None` when it holds a character XML cannot hold.
pub(crate) fn shell_fragment(shell: &diacraft_doc::Shape) -> Option<String> {
    let el = diacraft_sheetxml::model::encode_shape(shell, &mut super::body::NoBlobs).ok()?;
    text_of(&el)
}

/// The `Text` fragment of a text.
pub(crate) fn text_fragment(text: &Text) -> Option<String> {
    let mut children: Vec<Node> = Vec::with_capacity(text.parts.len());
    for part in &text.parts {
        children.push(match part {
            TextPart::Chars(c) => Node::Text(c.to_string()),
            TextPart::OdfRaw(_) | TextPart::NativeRaw(_) => continue, // Not written into a tier-2 text yet
            TextPart::Raw(raw) => diacraft_sheetxml::passthrough::node_to_tree(raw),
            TextPart::Cp(ix) => Node::El(marker("cp", *ix, Vec::new())),
            TextPart::Pp(ix) => Node::El(marker("pp", *ix, Vec::new())),
            TextPart::Tp(ix) => Node::El(marker("tp", *ix, Vec::new())),
            TextPart::Fld { ix, text } => Node::El(marker("fld", *ix, vec![Node::Text(text.to_string())])),
        });
    }
    text_of(&El { name: "Text".to_owned(), attrs: Vec::new(), children })
}

fn marker(name: &str, ix: u32, children: Vec<Node>) -> El {
    El { name: name.to_owned(), attrs: vec![("IX".to_owned(), ix.to_string())], children }
}

/// The attributes of the extension that carry `t`, in the order written (`id`, `name`, `name-u`, `master`, `master-shape`, `type`, `cells`, the sections, `text`, `vsdx`, `foreign`, `markup`,
/// `gone`, the fingerprints), each as its local name and its value, with no `version`. `None` when something in it cannot be written as text (a character XML cannot hold),
/// and `Err` with the name of an attribute whose value is past [`MOST_ITEM_BYTES`].
pub(crate) fn encode(t: &Tier2) -> Result<Option<Vec<(String, String)>>, &'static str> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut put = |local: String, value: String| -> Result<(), &'static str> {
        if value.len() > MOST_ITEM_BYTES {
            return Err("a shape's data past what one attribute of the file holds");
        }
        out.push((local, value));
        Ok(())
    };
    if let Some(id) = t.id {
        put(names::ID.to_owned(), id.to_string())?;
    }
    if let Some(v) = &t.name {
        put(names::NAME.to_owned(), v.clone())?;
    }
    if let Some(v) = &t.name_u {
        put(names::NAME_U.to_owned(), v.clone())?;
    }
    if let Some(v) = t.master {
        put(names::MASTER.to_owned(), v.to_string())?;
    }
    if let Some(v) = t.master_shape {
        put(names::MASTER_SHAPE.to_owned(), v.to_string())?;
    }
    if let Some(kind) = &t.kind {
        put(names::TYPE.to_owned(), kind.text().unwrap_or_default().to_owned())?;
    }
    if let Some(value) = &t.member_positions {
        put(super::member_positions::ATTR.to_owned(), value.clone())?;
    }
    if let Some(place) = &t.line_place {
        put(super::line_place::ATTR.to_owned(), place.text())?;
    }
    if t.image_words {
        put(names::WORDS.to_owned(), names::WORDS_IMAGE.to_owned())?;
    }
    if t.text_end {
        put(names::TEXT_END.to_owned(), names::TEXT_END_LF.to_owned())?;
    }
    if !t.cells.is_empty() {
        let Some(text) = sheet_fragment(&t.cells, &[]) else { return Ok(None) };
        put(names::CELLS.to_owned(), text)?;
    }
    for (key, held) in super::section_twins::by_key(&t.sections) {
        let Some(text) = sheet_fragment(&Cells::new(), &held) else { return Ok(None) };
        put(names::section_attr(&key), text)?;
    }
    if let Some(text) = &t.text {
        let Some(text) = text_fragment(text) else { return Ok(None) };
        put(names::TEXT.to_owned(), text)?;
    }
    if let Some(shell) = &t.vsdx {
        let Some(text) = shell_fragment(shell) else { return Ok(None) };
        put(names::VSDX.to_owned(), text)?;
    }
    if let Some(foreign) = &t.foreign {
        let holder = diacraft_doc::Shape { foreign: Some(Arc::new(foreign.clone())), ..diacraft_doc::Shape::default() };
        let Some(text) = shell_fragment(&holder) else { return Ok(None) };
        put(names::FOREIGN.to_owned(), text)?;
    }
    if let Some(markup) = &t.markup {
        let Some(text) = shell_fragment(&super::shell::markup_shell(markup)) else { return Ok(None) };
        put(names::MARKUP.to_owned(), text)?;
    }
    if !t.connects.is_empty() {
        put(names::CONNECTS.to_owned(), t.connects.iter().map(Glue::token).collect::<Vec<_>>().join(" "))?;
    }
    if !t.gone.is_empty() {
        put(names::GONE.to_owned(), t.gone.iter().map(Gone::token).collect::<Vec<_>>().join(" "))?;
    }
    if let Some(record) = &t.inherited_extrusion {
        put(names::INHERITED_EXTRUSION.to_owned(), record.clone())?;
    }
    for (local, value) in &t.fps {
        put(local.clone(), value.clone())?;
    }
    Ok(Some(out))
}

// ------------------------------------------------------------------------------------------------------------------ reading

/// The tree of a fragment, parsed within the caps, its bytes charged first.
fn parse_fragment(r: &mut Reader<'_>, text: &str) -> Result<Option<El>, OdgError> {
    r.take_bytes(text.len())?;
    let mut limits = r.limits.container.xml.clone();
    limits.max_nodes = limits.max_nodes.min(r.limits.max_read_xml_nodes);
    let mut work = diacraft_container::Work::default();
    let parsed = diacraft_container::xml::parse_counted(text.as_bytes(), &limits, &mut work);
    r.report.work.package.xml_events = r.report.work.package.xml_events.saturating_add(work.xml_events);
    Ok(parsed.ok())
}

/// Reads a `Sheet` fragment through the document's sheet reader and charges the reader's totals for what it spent: its cells, its items, and **the bytes it priced the
/// model it made at** beyond what the fragment's text paid. The text alone was the charge before, and a cell's formula is not its text: counted, a cell of a
/// formula of 5,000 arguments kept 280 KB for the 10 KB of its text, and was charged a ninth of what the law of the memory tests asks
/// (`integration-tests/crates/odg/it/read/memory_counted.rs`). The sheet reader prices what it makes as the VSDX reader does (the strings, the nodes of a formula's tree, with its margin).
fn read_sheet_fragment(r: &mut Reader<'_>, text: &str) -> Result<Option<Sheet>, OdgError> {
    let Some(el) = parse_fragment(r, text)? else { return Ok(None) };
    if el.name != "Sheet" {
        return Ok(None);
    }
    let before = r.ext.sheets.stats();
    let sc = Scope::<Bare>::empty().enter(&el);
    let read = {
        let state = &mut r.ext;
        let mut cx = Cx::new(&mut state.notes, "the extension");
        state.sheets.read_sheet_only(&mut cx, &el, &sc)
    };
    let sheet = read.map_err(sheet_limit)?;
    let after = r.ext.sheets.stats();
    r.take_cells(after.cells.saturating_sub(before.cells))?;
    r.take_items(after.items.saturating_sub(before.items))?;
    let made = usize::try_from(after.bytes.saturating_sub(before.bytes)).unwrap_or(usize::MAX);
    r.take_model_bytes(made.saturating_sub(crate::read::cost::text(text.len())))?;
    Ok(Some(sheet))
}

/// Reads a shape's shell from its fragment through the codec, within the room the reader has left (it spends the reader's items and bytes), and **its depth the codec's own** (a kept element a
/// shape's data holds is as deep as the codec writes one). `None` for a fragment that does not read, with a note.
fn read_shell_fragment(r: &mut Reader<'_>, text: &str, what: &str) -> Result<Option<diacraft_doc::Shape>, OdgError> {
    r.take_bytes(text.len())?;
    let mut limits = super::docfile::parse_limits(r.limits);
    limits.max_nodes = limits.max_nodes.min(r.limits.max_read_xml_nodes);
    let mut work = diacraft_container::Work::default();
    let parsed = diacraft_container::xml::parse_counted(text.as_bytes(), &limits, &mut work);
    r.report.work.package.xml_events = r.report.work.package.xml_events.saturating_add(work.xml_events);
    let Ok(el) = parsed else {
        r.warn("diacraft_tier2_unreadable", || format!("a shape's DiaCraft {what} does not read, and is left out"));
        return Ok(None);
    };
    let shape = super::body::decode_in_at(r, &format!("a shape's DiaCraft {what}"), |budget, notes| {
        diacraft_sheetxml::model::decode_shape(&el, &super::body::NoBlobs, budget, notes)
    })?;
    Ok(shape)
}

fn sheet_limit(e: diacraft_sheetxml::LimitError) -> OdgError {
    OdgError::TooComplex { what: e.kind.what(), max: e.max }
}

/// A `Text` fragment as a text: characters, comments, instructions and unknown elements kept, the four markers read.
fn read_text_fragment(r: &mut Reader<'_>, text: &str) -> Result<Option<Text>, OdgError> {
    let Some(el) = parse_fragment(r, text)? else { return Ok(None) };
    if el.name != "Text" {
        return Ok(None);
    }
    let mut parts: Vec<TextPart> = Vec::new();
    for node in &el.children {
        r.take_items(1)?;
        parts.push(match node {
            Node::Text(t) | Node::CData(t) => TextPart::Chars(Arc::from(t.as_str())),
            Node::Comment(c) => TextPart::Raw(RawNode::Comment(Arc::from(c.as_str()))),
            Node::Pi { target, data } => TextPart::Raw(RawNode::Pi { target: Arc::from(target.as_str()), data: Arc::from(data.as_str()) }),
            Node::El(child) => match marker_of(child) {
                Some(part) => part,
                None => {
                    r.take_items(crate::read::elements::shapes::element_cost(child).saturating_sub(1))?;
                    TextPart::Raw(RawNode::Element(raw_element(child)))
                }
            },
        });
    }
    Ok(Some(Text { parts, ..Default::default() }))
}

fn marker_of(el: &El) -> Option<TextPart> {
    let ix = match el.attrs.as_slice() {
        [(k, v)] if k == "IX" => canonical_u32(v)?,
        _ => return None,
    };
    let plain = el.children.iter().all(|n| matches!(n, Node::Text(_) | Node::CData(_)));
    match el.name.as_str() {
        "cp" if el.children.is_empty() => Some(TextPart::Cp(ix)),
        "pp" if el.children.is_empty() => Some(TextPart::Pp(ix)),
        "tp" if el.children.is_empty() => Some(TextPart::Tp(ix)),
        "fld" if plain => Some(TextPart::Fld { ix, text: Arc::from(el.text()) }),
        _ => None,
    }
}

/// The record of an inherited extrusion as the attribute has it; a longer value is no record of this build's.
fn read_record(r: &mut Reader<'_>, value: &str) -> Result<Option<String>, OdgError> {
    if value.len() > crate::extrusion::MOST_RECORD_BYTES {
        return Ok(None);
    }
    charged_copy(r, value).map(Some)
}

/// A copy of an attribute's value, its bytes charged first: a style's attributes are copied for each shape that takes them.
fn charged_copy(r: &mut Reader<'_>, value: &str) -> Result<String, OdgError> {
    r.take_bytes(value.len())?;
    Ok(value.to_owned())
}

/// Charges an attribute's name that is about to be copied: the item an attribute costs covers a short one.
fn charge_name(r: &mut Reader<'_>, name: &str) -> Result<(), OdgError> {
    r.take_bytes(name.len().saturating_sub(ITEM_BYTES / 2))
}

/// The first `most` tokens of a list, each an item of the read's budget, and the bytes walked to them that those items do not cover: a list of white space alone is
/// walked to its end by each shape that takes the style that holds it.
fn charged_tokens<'v>(r: &mut Reader<'_>, value: &'v str, most: usize) -> Result<std::iter::Take<std::str::SplitAsciiWhitespace<'v>>, OdgError> {
    let tokens = value.split_ascii_whitespace().take(most);
    let (mut count, mut walked) = (0usize, 0usize);
    for token in tokens.clone() {
        count += 1;
        walked = token.as_ptr().addr() - value.as_ptr().addr() + token.len();
    }
    if count < most {
        walked = value.len();
    }
    r.take_items(count)?;
    r.take_bytes(walked.saturating_sub(count.saturating_mul(ITEM_BYTES / 2)))?;
    Ok(tokens)
}

/// The lists of `pairs` that say a flip, `FlipX` or `FlipY` as a cell or as gone, copied for a decode of those alone. Every element that asks walks each list for the
/// word and copies the ones that hold it, so both are charged first.
pub(crate) fn flip_lists(r: &mut Reader<'_>, pairs: &[(String, String)]) -> Result<Vec<(String, String)>, OdgError> {
    let lists = || pairs.iter().filter(|(local, _)| local == names::CELLS || local == names::GONE);
    r.take_model_bytes(lists().map(|(_, value)| value.len()).sum())?;
    let says = || lists().filter(|(_, value)| value.contains("Flip"));
    r.take_bytes(says().map(|(local, value)| local.len() + value.len()).sum())?;
    Ok(says().cloned().collect())
}

/// What a style's attributes of the extension say, read: the pairs are the local names and values of the owned attributes ([`names::owned`]). A value
/// that does not read is a warning and is left out, never an error (a file that was edited by hand, or by a newer DiaCraft, is read as far as it
/// can be). An error is only a cap passed.
pub(crate) fn decode(r: &mut Reader<'_>, pairs: &[(String, String)]) -> Result<Tier2, OdgError> {
    let mut state = Decode { r, t: Tier2::default() };
    for (local, value) in pairs {
        if identity(&mut state, local, value)? {
            continue;
        }
        if fragments(&mut state, local, value)? {
            continue;
        }
        if glue_and_gone(&mut state, local, value)? {
            continue;
        }
        if fingerprints(&mut state, local, value)? {
            continue;
        }
        if sections(&mut state, local, value)? {
            continue;
        }
        state.r.keep("diacraft_attribute");
    }
    Ok(state.t)
}

/// Identity and the shape's own fields: `id`, `name`, `name-u`, `master`, `master-shape`, `type`, the member positions, the place of a line in a group, the place of the words, the line break that ends them and the inherited extrusion.
fn identity(state: &mut Decode<'_, '_>, local: &str, value: &str) -> Result<bool, OdgError> {
    let Decode { r, t } = state;
    match local {
        names::ID => t.id = canonical_u32(value),
        names::NAME => t.name = Some(charged_copy(r, value)?),
        names::NAME_U => t.name_u = Some(charged_copy(r, value)?),
        names::MASTER => t.master = canonical_u32(value),
        names::MASTER_SHAPE => t.master_shape = canonical_u32(value),
        // Only a guide is carried: any other kind is a kind the reader gives from the markup, and is left out with a warning.
        names::TYPE => match value {
            "Guide" => t.kind = Some(ShapeType::Guide),
            _ => r.warn("diacraft_tier2_unreadable", || "a shape's DiaCraft type is not one this build reads, and is left out".to_owned()),
        },
        super::member_positions::ATTR => {
            // The recognised encoding is bounded. A malformed or newer record supplies no position evidence.
            if value.len() <= 256 {
                t.member_positions = Some(charged_copy(r, value)?);
            }
        }
        // A record of another version, or none at all, is left out: the ends say the place then.
        super::line_place::ATTR => t.line_place = super::line_place::LinePlace::parse(value),
        names::WORDS => t.image_words = value == names::WORDS_IMAGE,
        names::TEXT_END => t.text_end = value == names::TEXT_END_LF,
        // Read as it is, and judged by the reader of the shape (`read::elements::extrude`).
        names::INHERITED_EXTRUSION => t.inherited_extrusion = read_record(r, value)?,
        _ => return Ok(false),
    }
    Ok(true)
}

/// The fragments: the cells, the text, the VSDX data, the foreign data and the kept markup.
fn fragments(state: &mut Decode<'_, '_>, local: &str, value: &str) -> Result<bool, OdgError> {
    let Decode { r, t } = state;
    match local {
        names::CELLS => match read_sheet_fragment(r, value)? {
            Some(sheet) => {
                for (name, cell) in sheet.cells {
                    t.cells.entry(name).or_insert(cell);
                }
            }
            None => r.warn("diacraft_tier2_unreadable", || "a shape's DiaCraft cells do not read, and are left out".to_owned()),
        },
        names::TEXT => match read_text_fragment(r, value)? {
            Some(text) => t.text = Some(text),
            None => r.warn("diacraft_tier2_unreadable", || "a shape's DiaCraft text does not read, and is left out".to_owned()),
        },
        names::VSDX => {
            if let Some(shell) = read_shell_fragment(r, value, "data")? {
                t.vsdx = Some(Arc::new(shell));
            }
        }
        names::FOREIGN => {
            if let Some(shell) = read_shell_fragment(r, value, "foreign data")? {
                match shell.foreign {
                    Some(foreign) => t.foreign = Some(Arc::unwrap_or_clone(foreign)),
                    None => r.warn("diacraft_tier2_unreadable", || "a shape's DiaCraft foreign data holds none, and is left out".to_owned()),
                }
            }
        }
        names::MARKUP => {
            if let Some(shell) = read_shell_fragment(r, value, "markup")? {
                match super::shell::markup_of(&shell) {
                    Some(markup) => t.markup = Some(markup),
                    None => r.warn("diacraft_tier2_unreadable", || "a shape's DiaCraft markup holds none, and is left out".to_owned()),
                }
            }
        }
        _ => return Ok(false),
    }
    Ok(true)
}

/// The glue and the gone tokens: the ends the element cannot say, and what the reader rebuilt and the model does not have.
fn glue_and_gone(state: &mut Decode<'_, '_>, local: &str, value: &str) -> Result<bool, OdgError> {
    let Decode { r, t } = state;
    match local {
        // The glue of an end the element cannot say: at most one for each end, and a token that reads as none is left out with a warning.
        names::CONNECTS => {
            for token in charged_tokens(r, value, MOST_GLUE)? {
                match Glue::parse(token) {
                    Some(glue) if !t.connects.iter().any(|g| g.begin == glue.begin) => t.connects.push(glue),
                    _ => r.warn("diacraft_tier2_unreadable", || {
                        "a token of a shape's DiaCraft glue names none, or a second end, and is left out".to_owned()
                    }),
                }
            }
        }
        names::GONE => {
            for token in charged_tokens(r, value, MOST_ATTRIBUTES * 4)? {
                match Gone::parse(token) {
                    Some(g) => t.gone.push(g),
                    None => {
                        r.warn("diacraft_tier2_unreadable", || "a token of a shape's DiaCraft removals names nothing, and is left out".to_owned())
                    }
                }
            }
        }
        _ => return Ok(false),
    }
    Ok(true)
}

/// The fingerprints of tier 3: read as they are, and judged by the reader of the shape (`tier3::judge`): decoding says nothing of them.
fn fingerprints(state: &mut Decode<'_, '_>, local: &str, value: &str) -> Result<bool, OdgError> {
    if super::fingerprint::Key::parse(local).is_none() {
        return Ok(false);
    }
    state.r.take_items(1)?;
    charge_name(state.r, local)?;
    // A fingerprint is [`DIGITS`] digits: a longer value reads as none whatever it says, and is not copied.
    let value = if value.len() > DIGITS { "?" } else { value };
    state.t.fps.insert(local.to_owned(), value.to_owned());
    Ok(true)
}

/// The sections, each key named by its attribute's local name and holding the sections of the key its name says.
fn sections(state: &mut Decode<'_, '_>, local: &str, value: &str) -> Result<bool, OdgError> {
    let Decode { r, t } = state;
    charge_name(r, local)?;
    let Some(key) = names::section_of_attr(local) else { return Ok(false) };
    match read_sheet_fragment(r, value)? {
        Some(sheet) => {
            let before = t.sections.len();
            t.sections.extend(sheet.sections.into_iter().filter(|s| s.name == key.name && s.ix == key.ix));
            if t.sections.len() == before {
                r.warn("diacraft_tier2_unreadable", || "a shape's DiaCraft section holds another section than its name says".to_owned());
            }
        }
        None => r.warn("diacraft_tier2_unreadable", || "a shape's DiaCraft section does not read, and is left out".to_owned()),
    }
    Ok(true)
}

// ------------------------------------------------------------------------------------------------------------------ applying

/// [`decode`] for a caller that has no read in hand (the writer, which reads what a style carries to edit it): a read of its own, under `limits` but for the
/// items, of which it has `room` at most, which is what the save has left of the budget of all its decodes (a read of each style
/// with a budget of its own would let a save of many styles pass any cap). Gives what it read and the items the read took.
pub(crate) fn decode_free(limits: &crate::limits::Limits, room: u64, pairs: &[(String, String)]) -> Result<(Tier2, u64), OdgError> {
    let mut own = limits.clone();
    own.max_items = usize::try_from(room).unwrap_or(usize::MAX).min(limits.max_items);
    let mut r = Reader::new(&own);
    let tier2 = decode(&mut r, pairs)?;
    Ok((tier2, r.report.work.items))
}

/// Puts cells, sections and removals over a sheet: the removals first, then the cells, then the sections (those of a key replace the sections of the key, or are put
/// last: [`super::section_twins::put_over`]). `Err` for more sections than a sheet may hold.
///
/// The work is linear in the sections of the sheet and of what is put over it: the sections that are gone are taken out in one pass over a set of their keys, and
/// the sections put are found by an index of the keys that follows the list as it grows, so that none is searched for among the others. **A walk of the sheet's
/// sections is what the caller charges** (`docfile::charge_overlay`: one item for each section of each pass), so each is made cheap: the keys are hashed, and a
/// section's name is a shared one that a key holds by a count and does not copy (the index of owned strings cost several times what a
/// pass over a list of sections does).
pub(crate) fn overlay(sheet: &mut Sheet, cells: Cells, sections: Vec<Arc<Section>>, gone: &[Gone]) -> Result<(), OdgError> {
    use std::collections::HashSet;
    let mut gone_sections: HashSet<(&str, Option<u32>)> = HashSet::new();
    for g in gone {
        match g {
            Gone::Cell(name) => {
                sheet.cells.remove(&CellName::new(name));
            }
            Gone::Section(key) => {
                gone_sections.insert((key.name.as_str(), key.ix));
            }
            Gone::Name | Gone::NameU | Gone::Text => {}
        }
    }
    if !gone_sections.is_empty() {
        sheet.sections.retain(|s| !gone_sections.contains(&(s.name.as_str(), s.ix)));
    }
    for (name, cell) in cells {
        sheet.cells.insert(name, cell);
    }
    super::section_twins::put_over(&mut sheet.sections, sections);
    if sheet.sections.len() > diacraft_doc::MAX_SECTIONS_PER_SHEET {
        return Err(OdgError::TooComplex { what: "sections in one sheet", max: diacraft_doc::MAX_SECTIONS_PER_SHEET as u64 });
    }
    Ok(())
}

/// Puts a tier 2 over what the reader rebuilt: the removals first, then the cells, the sections, and the names, links to a master and the text.
pub(crate) fn apply(t: Tier2, shape: &mut diacraft_doc::Shape, sheet: &mut Sheet) -> Result<(), OdgError> {
    for gone in &t.gone {
        match gone {
            Gone::Name => shape.name = None,
            Gone::NameU => shape.name_u = None,
            Gone::Text => shape.text = None,
            Gone::Cell(_) | Gone::Section(_) => {}
        }
    }
    overlay(sheet, t.cells, t.sections, &t.gone)?;
    if let Some(v) = t.name {
        shape.name = Some(Arc::from(v));
    }
    if let Some(v) = t.name_u {
        shape.name_u = Some(Arc::from(v));
    }
    if t.master.is_some() {
        shape.master = t.master;
    }
    if t.master_shape.is_some() {
        shape.master_shape = t.master_shape;
    }
    if let Some(text) = t.text {
        shape.text = Some(Arc::new(text));
    }
    // The VSDX data: the shell's, over what the markup and the rest of the extension gave (the text first, since the shell puts the text's slot).
    if let Some(shell) = &t.vsdx {
        super::shell::apply(shape, sheet, shell);
    }
    if let Some(foreign) = &t.foreign {
        super::shell::apply_foreign(shape, foreign);
    }
    if let Some(kind) = t.kind {
        shape.kind = kind;
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/ext/payload/tests.rs"]
mod tests;
