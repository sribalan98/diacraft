//! Zero-width elements and kept fields in a paragraph written whole: the part of R10 that needs no bytes of the part.
//!
//! A bookmark, a reference mark (a point or a range's two ends), a soft page break and a field the model holds as plain text keep their bytes in the
//! model, and when their paragraph is written whole the writer puts each back where R10 says. [`mark_name`] and [`field_name`] name the elements it
//! places (a paragraph that holds any other, such as a change mark, an index mark or a link, is refused in words where the writer cannot keep it);
//! [`land`] and [`Mapping`] carry each over by the block's common prefix and suffix (items 3 and 4); [`Spaces`] writes the characters round them
//! (item 6).
//!
//! The work is linear: each block's text is compared once, front and back, and each element is mapped and placed once.
mod mapping;
mod spaces;

use std::collections::HashMap;

use diacraft_sort::SharedSort as _;
pub(crate) use mapping::Mapping;
pub(crate) use spaces::Spaces;

/// The words of a refusal for the memory the elements of a retext would hold.
pub(crate) const MEMORY_WORDS: &str = "memory for the zero-width elements of a retext";

/// The bytes of memory counted for each element a retext holds (the element, where it lands, and the note of what it is): charged to the memory a save may hold
/// before the elements are listed.
pub(crate) const ELEMENT_BYTES: u64 = 96;

/// The local names of the text fields a retext keeps whole (the fields of the standard that show their characters only: the model holds the shown text among the paragraph's characters, and
/// for the page number, the page count and the file name, which the reader maps to a `Field` row, also the `Fld` part and its row), in order.
const FIELDS: [&str; 45] = [
    "author-initials",
    "author-name",
    "chapter",
    "character-count",
    "creation-date",
    "creation-time",
    "date",
    "description",
    "editing-cycles",
    "editing-duration",
    "file-name",
    "image-count",
    "initial-creator",
    "keywords",
    "modification-date",
    "modification-time",
    "object-count",
    "page-count",
    "page-number",
    "paragraph-count",
    "print-date",
    "print-time",
    "printed-by",
    "sender-city",
    "sender-company",
    "sender-country",
    "sender-email",
    "sender-fax",
    "sender-firstname",
    "sender-initials",
    "sender-lastname",
    "sender-phone-private",
    "sender-phone-work",
    "sender-position",
    "sender-postal-code",
    "sender-state-or-province",
    "sender-street",
    "sender-title",
    "subject",
    "table-count",
    "template-name",
    "time",
    "title",
    "user-defined",
    "word-count",
];

/// The fields of the standard that the reader maps to a field of the model (a page number, a page count, a file name, and a date or a time
/// that is not fixed): only these can be the file's element of a field the model holds.
const MODEL_FIELDS: [&str; 5] = ["date", "file-name", "page-count", "page-number", "time"];

/// The words of a block whose new side holds no paragraph and with no paragraph the plan keeps to take its elements.
const WORDS_NOWHERE: &str = "a text edit that takes every paragraph out and keeps none, with a zero-width element in one of them";

/// A zero-width element or a kept field of the file: where its element is, where it stood in its paragraph, and what it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Zero {
    /// The whole element, from its `<` to after its `>` (or its end tag): copied byte for byte wherever it is put.
    pub bytes: (usize, usize),
    /// The offset of the character it stands before, in the paragraph's characters as the reader counts them (a mark between two spaces that collapse is
    /// after the space; one after the last character is at the paragraph's length). After a land: the offset in the paragraph it lands in.
    pub at: usize,
    /// For a field: how many characters it shows (what the model holds of it); 0 for a mark and for a field that shows none.
    pub len: usize,
    /// The local name of a field, as the note names it; `None` for a mark.
    pub field: Option<&'static str>,
    /// The namespace scope of the paragraph the element stood in: what a prefix in its bytes is bound to.
    pub scope: u32,
    /// The order of the element in the text of the shape (by paragraph, then by place): elements at one offset are written in this order.
    pub seq: usize,
    /// A soft page break that stood **between paragraphs** (R10 item 1: an anchor at the start of the paragraph after it): its `bytes` begin where the white space
    /// before it does, and when it lands on a paragraph's start it is written between the paragraphs, or at the start of the paragraph's list item (item 5); where it
    /// lands inside a paragraph, or at the end of one, it is written there as a mark is, from the element's own start.
    pub between: bool,
    /// For a field the model holds as a field (a `fld` and its row) whose characters a refresh changed: the characters it shows now. Its element is written again
    /// around them, its start and end tags as the file had them, and `len` is their count (a field never loses its element in a save). `None` for
    /// every other element, which is written as its bytes.
    pub shown: Option<String>,
}

/// Where an element goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum Target {
    /// The paragraph of the model with this number, at the element's `at`.
    New(usize),
    /// The start of the paragraph of the file with this number, which the plan keeps (or edits in place): the paragraph's own bytes stay, and the element is put
    /// in at the start.
    Start(usize),
    /// The end of the paragraph of the file with this number.
    End(usize),
}

/// An element and where it lands.
#[derive(Clone, Debug)]
pub(crate) struct Landed {
    pub target: Target,
    pub zero: Zero,
}

/// What the check of the bytes made expects of the zero-width elements and fields of a paragraph a retext wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Expect {
    /// A paragraph written whole or put in, by its number in the model: the elements it holds are these, each as the offset it stands at and its bytes, in
    /// order, and no other (an empty list is a paragraph that holds none).
    Exact { index: usize, items: Vec<(usize, String)> },
    /// A paragraph kept or edited in place: the elements put in at its start and at its end (the bytes of each, in order). Its own stay where they are.
    Edges { index: usize, start: Vec<String>, end: Vec<String> },
}

/// What a block of the plan is, as texts: the paragraphs of the file it takes out or rewrites, and those of the model it puts in or rewrites, each with its
/// number and its characters, and the paragraphs the plan keeps just before and just after it (by the file's number).
pub(crate) struct Block<'a> {
    pub old: &'a [(usize, &'a str)],
    pub new: &'a [(usize, &'a str)],
    /// The fields the model holds in each paragraph of `new`, in the same order (a paragraph past the end of the list holds none): see [`FieldAt`].
    pub new_fields: &'a [&'a [FieldAt]],
    pub before: Option<usize>,
    pub after: Option<usize>,
}

/// A field the model holds in a paragraph (a `fld`, whose shown characters are among the paragraph's): its first character's offset and how many characters it
/// shows, as the reader counts them, and the bytes of those characters in the paragraph's text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FieldAt {
    pub at: usize,
    pub len: usize,
    pub bytes: (usize, usize),
}

/// Where a paragraph of a block starts in the block's text, and how many characters it has.
type Start = (usize, usize);

/// The local name of a zero-width element R10 places (a point or the two ends of a range of bookmarks and of reference marks, and a soft page break), as the
/// writer knows it: `None` for any other.
pub(crate) fn mark_name(local: &str) -> Option<&'static str> {
    Some(match local {
        "bookmark" => "bookmark",
        "bookmark-start" => "bookmark-start",
        "bookmark-end" => "bookmark-end",
        "reference-mark" => "reference-mark",
        "reference-mark-start" => "reference-mark-start",
        "reference-mark-end" => "reference-mark-end",
        "soft-page-break" => "soft-page-break",
        _ => return None,
    })
}

/// The local name of a text field the model holds as plain text, as the writer knows it: `None` for any other element.
pub(crate) fn field_name(local: &str) -> Option<&'static str> {
    FIELDS.binary_search(&local).ok().and_then(|at| FIELDS.get(at)).copied()
}

/// Whether characters a field shows can be written inside its element as plain text and read back as themselves: no white space that the collapsing of a
/// paragraph would change (a tab, a line feed, a space at either end or two in a row) and no character a part cannot hold.
fn plain_field_text(shown: &str) -> bool {
    !shown.is_empty()
        && !shown.starts_with(' ')
        && !shown.ends_with(' ')
        && !shown.contains("  ")
        && !shown.chars().any(|c| c.is_control() || c == '\u{2028}' || c == '\u{2029}')
}

/// Carries the elements of the old paragraphs of one block over to where the new text has them (R10 item 3 and 4), adding them to `landed` in the
/// order they stood in, and the names of the fields whose characters changed (written as the new characters, without the element) to `plain`. `steps`
/// counts the characters compared. `Err` in words for what is not placed.
///
/// An element's offset in the model's text (as the reader counts) goes to the paragraph the new text has there, or, when the new side holds no
/// paragraph, to the start of the next paragraph the plan keeps, or the end of the last; a field is kept when its characters lie wholly in the prefix
/// or the suffix. **A field the model holds as a field** (a `fld`: a page number, a page count, a file name, a date or a time that is not fixed)
/// whose characters a refresh changed keeps its element, written again around the new characters: the changed fields of a block and the model's
/// fields no kept field lands on are paired in order when there are as many of each, and anything else is R10 item 4's plain text and note.
pub(crate) fn land(
    block: &Block<'_>,
    anchors: &HashMap<usize, Vec<Zero>>,
    steps: &mut u64,
    landed: &mut Vec<Landed>,
    plain: &mut Vec<&'static str>,
) -> Result<(), &'static str> {
    let old: Vec<&str> = block.old.iter().map(|(_, s)| *s).collect();
    let new: Vec<&str> = block.new.iter().map(|(_, s)| *s).collect();
    let map = Mapping::of(&old, &new);
    *steps = steps.saturating_add(map.old_len as u64).saturating_add(map.new_len as u64);
    let starts = |parts: &[&str]| -> Result<Vec<(usize, usize)>, &'static str> {
        let mut out: Vec<(usize, usize)> = Vec::new();
        out.try_reserve(parts.len()).map_err(|_| MEMORY_WORDS)?;
        let mut at = 0usize;
        for s in parts {
            let len = s.chars().count();
            out.push((at, len));
            at = at.saturating_add(len).saturating_add(1);
        }
        Ok(out)
    };
    let (old_at, new_at) = (starts(&old)?, starts(&new)?);
    let paired = pair_refreshed(block, anchors, &map, (&old_at, &new_at), steps)?;
    land_block(block, anchors, &map, (&old_at, &new_at), &paired, steps, (landed, plain))
}

/// Carries the elements of one block's old paragraphs over to the new side, in the order they stood in.
fn land_block(
    block: &Block<'_>,
    anchors: &HashMap<usize, Vec<Zero>>,
    map: &Mapping,
    (old_at, new_at): (&[Start], &[Start]),
    paired: &Option<Vec<(usize, FieldAt)>>,
    steps: &mut u64,
    (landed, plain): (&mut Vec<Landed>, &mut Vec<&'static str>),
) -> Result<(), &'static str> {
    let mut changed = 0usize;
    for ((index, _), (start, len)) in block.old.iter().zip(old_at) {
        let Some(zeros) = anchors.get(index) else { continue };
        for z in zeros {
            *steps = steps.saturating_add(1);
            let x = start.saturating_add(z.at.min(*len));
            let y = if z.field.is_some() && z.len > 0 {
                match map.kept(x, z.len) {
                    Some(y) => y,
                    None => {
                        let mine = changed;
                        changed = changed.saturating_add(1);
                        // A field the model holds still, whose characters a refresh changed: its element is written again around the new characters, where the
                        // model has them.
                        if let Some(Some((paragraph, field))) = paired.as_ref().map(|p| p.get(mine).copied())
                            && let (Some((target, _)), Some(text)) =
                                (block.new.get(paragraph), block.new.get(paragraph).and_then(|(_, t)| t.get(field.bytes.0..field.bytes.1)))
                        {
                            landed.try_reserve(1).map_err(|_| MEMORY_WORDS)?;
                            let mut zero = z.clone();
                            zero.at = field.at;
                            zero.len = field.len;
                            zero.shown = Some(text.to_owned());
                            landed.push(Landed { target: Target::New(*target), zero });
                            continue;
                        }
                        // The characters changed: they stay as the new characters and the element goes, with a note (unless the text went with its paragraph).
                        if let Some(name) = z.field.filter(|_| !block.new.is_empty()) {
                            plain.try_reserve(1).map_err(|_| MEMORY_WORDS)?;
                            plain.push(name);
                        }
                        continue;
                    }
                }
            } else {
                map.map(x)
            };
            landed.try_reserve(1).map_err(|_| MEMORY_WORDS)?;
            let mut zero = z.clone();
            if block.new.is_empty() {
                let target = match (block.after, block.before) {
                    (Some(after), _) => Target::Start(after),
                    (None, Some(before)) => Target::End(before),
                    (None, None) => return Err(WORDS_NOWHERE),
                };
                zero.at = 0;
                landed.push(Landed { target, zero });
            } else {
                let at = new_at.partition_point(|(s, _)| *s <= y).saturating_sub(1);
                let ((index, _), (s, _)) = block.new.get(at).zip(new_at.get(at)).ok_or(WORDS_NOWHERE)?;
                zero.at = y.saturating_sub(*s);
                landed.push(Landed { target: Target::New(*index), zero });
            }
        }
    }
    Ok(())
}

/// The fields of the file whose characters the block changed, each with the field of the model it is (the paragraph's place in `block.new` and the field), or
/// `None` when they are not the model's fields one for one. The model's fields of the new side that a field the mapping keeps lands on are that field's; the others
/// are taken by the changed fields in order, and only when there are as many of each and every changed field is of a kind the model holds as a field
/// ([`MODEL_FIELDS`]) and shows characters a field can hold as text ([`plain_field_text`]): that is a refresh, which changes a field's characters and nothing
/// around it. Anything else (a field taken out, another put in, a retyped fixed field) is written as R10 item 4 says.
fn pair_refreshed(
    block: &Block<'_>,
    anchors: &HashMap<usize, Vec<Zero>>,
    map: &Mapping,
    (old_at, new_at): (&[Start], &[Start]),
    steps: &mut u64,
) -> Result<Option<Vec<(usize, FieldAt)>>, &'static str> {
    if block.new_fields.iter().all(|f| f.is_empty()) {
        return Ok(None);
    }
    // Where each kept field lands in the new text, and whether every changed field is of a kind the model holds.
    let mut kept_at: Vec<usize> = Vec::new();
    let mut changed = 0usize;
    for ((index, _), (start, len)) in block.old.iter().zip(old_at) {
        let Some(zeros) = anchors.get(index) else { continue };
        for z in zeros.iter().filter(|z| z.field.is_some() && z.len > 0) {
            *steps = steps.saturating_add(1);
            let x = start.saturating_add(z.at.min(*len));
            match map.kept(x, z.len) {
                Some(y) => {
                    kept_at.try_reserve(1).map_err(|_| MEMORY_WORDS)?;
                    kept_at.push(y);
                }
                None if z.field.is_some_and(|name| MODEL_FIELDS.contains(&name)) => changed = changed.saturating_add(1),
                None => return Ok(None),
            }
        }
    }
    if changed == 0 {
        return Ok(None);
    }
    kept_at.sort_unstable();
    let mut free: Vec<(usize, FieldAt)> = Vec::new();
    for (k, ((_, text), (start, _))) in block.new.iter().zip(new_at).enumerate() {
        for field in block.new_fields.get(k).copied().unwrap_or_default() {
            *steps = steps.saturating_add(1);
            if kept_at.binary_search(&start.saturating_add(field.at)).is_ok() {
                continue;
            }
            if !text.get(field.bytes.0..field.bytes.1).is_some_and(plain_field_text) {
                return Ok(None);
            }
            free.try_reserve(1).map_err(|_| MEMORY_WORDS)?;
            free.push((k, *field));
        }
    }
    Ok((free.len() == changed).then_some(free))
}

/// Puts the elements that land in one paragraph in order and apart from what they cover (R10 item 4 and 5): by offset, in the order they stood in where they are at
/// one, and none inside the characters of a field before it (an element that maps inside a field's characters goes to the field's end). Returns the first offset
/// that does not lie within the paragraph (`total`), if there is one.
pub(crate) fn arrange(zeros: &mut [Zero], total: usize) -> Option<usize> {
    zeros.shared_sort_by_key(|z| (z.at, z.seq));
    let mut floor = 0usize;
    let mut past = None;
    for z in zeros.iter_mut() {
        z.at = z.at.max(floor);
        if z.at.saturating_add(z.len) > total {
            past = Some(z.at);
        }
        floor = z.at.saturating_add(z.len);
    }
    past
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/paragraphs/zero/tests.rs"]
mod tests;
