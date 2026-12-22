//! The comments part (`visio/comments.xml`): read into [`Document::comments`], and written from it by every writer.
//!
//! The part is found by the document's relationship of the type `comments` (never by name), and its `AuthorList` of `AuthorEntry` and `CommentList` of
//! `CommentEntry` in the part's own namespace are read (any prefix bound to it, or none). A part the model cannot hold exactly stays a part held as bytes, and
//! the read says why. [`root`] writes the part from the model. The part has no thread: a reply is written as a comment on the anchor of its thread's first
//! comment, and which comment answers which stays in DiaCraft's own record (`docs/diacraft-format.md` 7.2, the item `comments`). A read with no record
//! that fits makes each page-and-shape anchor one thread, in the order of the dates. The tree is held in the pool and its items are charged before a
//! comment is made, and every count is checked against the caps before a list is built ([`Comments::from_parts`] checks them all again).

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{
    Comment, CommentAuthor, Comments, Document, MAX_COMMENT_AUTHORS, MAX_COMMENT_TEXT_BYTES, MAX_COMMENTS, MAX_COMMENTS_TEXT_BYTES, RawAttrs, digits,
};
use diacraft_opc::xml::{El, Node};
use diacraft_sheetxml::price::{arc_str, raw_attr_bytes};
use diacraft_sort::SharedSort as _;
use jiff::Timestamp;
use jiff::civil::DateTime;
use jiff::tz::Offset;

use crate::error::VsdxError;
use crate::ns::{NS_2012, NS_REL, Scope, ScopeExt};
use crate::read::reader::Reader;
use crate::work;

const VIS: &str = "http://schemas.microsoft.com/visio/2010/relationships/"; // brand-ok: a URI the format defines

/// Most attributes the model keeps beside the fields of one entry or of the root (`ResolutionID`, `SMTP`, `AutoCommentType` and their like are a handful): a part with more is not read.
const MAX_RAW_ATTRS: usize = 32;

/// How many relationships of the type `comments` the reader tries before it gives up (a file can name any number, each at a part of its choosing).
const MAX_CANDIDATES: usize = 4;

/// What a comment costs the model beside its strings: the entry, its place in a chunk of the list and the `Arc` it is behind, at the codec's price for it.
const COMMENT_BYTES: u64 = 352;
const AUTHOR_BYTES: u64 = 256;

/// The longest text read as a date: a date and time with a fraction and an offset is about 35 bytes, and a longer text is not looked into.
const MAX_DATE_BYTES: usize = 64;

/// Why a comments part is not read into the model.
enum Why {
    /// What is wrong, in the words of the warning.
    Shape(&'static str),
    /// A cap of the model.
    Cap(&'static str),
}

/// Which of the part's two lists an element is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Authors,
    Comments,
}

impl Kind {
    const BOTH: [Kind; 2] = [Kind::Authors, Kind::Comments];

    /// The name of the list element.
    fn list(self) -> &'static str {
        match self {
            Kind::Authors => "AuthorList",
            Kind::Comments => "CommentList",
        }
    }

    /// The name of the entries of the list.
    fn entry(self) -> &'static str {
        match self {
            Kind::Authors => "AuthorEntry",
            Kind::Comments => "CommentEntry",
        }
    }

    /// The name the model keeps one attribute of the list under, in the root's `raw`: the list's name, a slash (no XML name holds one) and the attribute's name.
    fn key(self, name: &str) -> String {
        format!("{}/{name}", self.list())
    }
}

impl<'p> Reader<'p> {
    /// The comments part, found by the document's relationships of the type `comments`, into [`Document::comments`]. **A relationship of the type leads wherever a
    /// file says**, so the first [`MAX_CANDIDATES`] of them (their targets once each) are tried in order, and the first whose part is a `Comments` of the format's namespace the model can hold is
    /// the comments part. A part the model cannot hold exactly stays a part held as bytes.
    ///
    /// **What the model cannot hold exactly**, and the read says so: a root that is not `Comments`, more than [`MAX_COMMENTS`] comments or [`MAX_COMMENT_AUTHORS`]
    /// authors, a comment of more than [`MAX_COMMENT_TEXT_BYTES`] bytes of text or all of them more than [`MAX_COMMENTS_TEXT_BYTES`], a number that is not a number,
    /// an `AuthorID`, `PageID`, `CommentID` or `Date` missing, an id used twice, a comment with an element inside it, a second list of one kind with attributes of
    /// its own, and a part over the small-part size ([`crate::limits::Limits::max_small_part_bytes`]). The attributes the model has no field for (`ResolutionID`,
    /// `SMTP`, `SIP`, `AutoCommentType`, the root's others, and those of other namespaces such as `xml:lang` or `mc:`) are kept in the entry's `raw`, with the
    /// namespace declarations they need: the root's own on the root, and a list's on each entry that uses it. The attributes of the first list of each kind are
    /// kept in the root's `raw` (`AuthorList/x:mark`). A list or an entry of another namespace is not one. An element of the part that is neither list, or a
    /// list's child that is neither entry, is not kept (`comments_unread_elements`, with the count), and a save that rewrites the part says so again; so does an
    /// attribute whose prefix nothing in the part declares, which cannot be written back ([`left_out_words`]).
    pub(crate) fn read_comments(&mut self, doc_rels: &diacraft_opc::Rels, doc: &mut Document) -> Result<(), VsdxError> {
        let ty = comments_type();
        let mut tried: Vec<String> = Vec::new();
        for target in doc_rels.items.iter().filter(|r| r.ty == ty).filter_map(|r| r.target.as_ref()) {
            let key = diacraft_opc::name::fold(target);
            if tried.contains(&key) {
                continue;
            }
            if tried.len() >= MAX_CANDIDATES {
                break;
            }
            tried.push(key);
            if self.read_comments_part(target, doc)? {
                break;
            }
        }
        Ok(())
    }

    /// One candidate: whether it was taken into the model as the comments part.
    fn read_comments_part(&mut self, part: &str, doc: &mut Document) -> Result<bool, VsdxError> {
        let Some(bytes) = self.bytes_of(part) else { return Ok(false) };
        let part_bytes = bytes.len() as u64;
        let kept = |what: &str| format!("the comments part is {what}, and is held as the bytes it is");
        let Ok((root, tree)) = self.parse_held(part, bytes) else {
            self.notes.warn("comments_unreadable", || kept("not read as XML or past the size of a small part"));
            return Ok(false);
        };
        // A root in another namespace is some other writer's part: it stays as the bytes it is, with no word (it is not this reader's to judge).
        if !root.is("Comments") || !Scope::empty().enter(&root).ns_of(&root).is_ours() {
            self.give_bytes(tree);
            return Ok(false);
        }
        let unread = unread_elements(&root);
        let read = parse(&root, part_bytes);
        let comments = match read {
            Ok(c) => c,
            Err(why) => {
                self.give_bytes(tree);
                let text = match why {
                    Why::Shape(w) | Why::Cap(w) => w,
                };
                self.notes.warn("comments_unreadable", || kept(&format!("one the model cannot hold exactly ({text})")));
                return Ok(false);
            }
        };
        // What the model keeps of the comments, charged now that the count is known (the tree they were read from is held in the pool beside it).
        let strings = comments.iter().fold(0_u64, |sum, c| {
            sum.saturating_add(arc_str(c.text.len()))
                .saturating_add(arc_str(c.date.len()))
                .saturating_add(c.edit_date.as_ref().map_or(0, |d| arc_str(d.len())))
        });
        let authors = comments
            .authors()
            .fold(0_u64, |sum, a| sum.saturating_add(AUTHOR_BYTES).saturating_add(arc_str(a.name.len())).saturating_add(arc_str(a.initials.len())));
        // The attributes kept beside the fields: each pair of every entry and of the root, as the model's list of them costs.
        let kept = |raw: &RawAttrs| raw.iter().enumerate().fold(0_u64, |sum, (at, (k, v))| sum.saturating_add(raw_attr_bytes(at, k.len(), v.len())));
        let raws = comments
            .iter()
            .map(|c| kept(&c.raw))
            .chain(comments.authors().map(|a| kept(&a.raw)))
            .chain(std::iter::once(kept(&comments.raw)))
            .fold(0_u64, u64::saturating_add);
        let price = strings.saturating_add((comments.len() as u64).saturating_mul(COMMENT_BYTES)).saturating_add(authors).saturating_add(raws);
        if self.take_bytes(price).is_err() {
            self.give_bytes(tree);
            self.notes.warn("comments_unreadable", || "the memory is spent: the comments part is held as the bytes it is".to_owned());
            return Ok(false);
        }
        self.give_bytes(tree);
        if unread > 0 {
            self.notes.warn("comments_unread_elements", || unread_words(unread));
        }
        let mut comments = comments;
        // The part this read took: the one part a save rewrites (a relationship alone leads wherever a file says).
        comments.part = Some(Arc::from(part));
        doc.comments = comments;
        self.rebuild(part)?;
        Ok(true)
    }
}

/// The instant a comment's `Date` says: with a `Z` or an offset that instant, with neither the digits taken as UTC, as the digits of DiaCraft's own dates are
/// (the reference application's dates have neither). `None` for any other text.
fn instant(date: &str) -> Option<Timestamp> {
    let date = date.trim();
    if date.len() > MAX_DATE_BYTES {
        return None;
    }
    date.parse::<Timestamp>().ok().or_else(|| Offset::UTC.to_timestamp(date.parse::<DateTime>().ok()?).ok())
}

/// The first whole second, in seconds since 1970 (UTC), that is at least a second after the date `date`: the earliest date of a reply to the comment dated so (R62 rule 4), or of an
/// edit of it. `None` for text that says no date and time.
#[must_use]
pub fn second_after(date: &str) -> Option<i64> {
    let at = instant(date)?;
    // `as_second` cuts a fraction toward zero: a fraction after 1970 makes the next whole second the first that is not before the date.
    at.as_second().checked_add(i64::from(at.subsec_nanosecond() > 0))?.checked_add(1)
}

/// The order of the comments of a thread (the ruling on Q7): by the instant of the date, one that says none last, then by `CommentID`.
fn date_order(c: &Comment) -> (bool, Option<Timestamp>, u32) {
    let at = instant(&c.date);
    (at.is_none(), at, c.id)
}

/// The threads a comments part says by itself (the ruling on Q7): one for each page-and-shape anchor, its first comment the first in [`date_order`] and every other a reply to it.
/// `(reply, first comment)` pairs. One sort of the list.
fn anchor_links(comments: &Comments) -> Vec<(u32, u32)> {
    let mut list: Vec<_> = comments.iter().map(|c| ((c.page, c.shape), date_order(c))).collect();
    list.sort_unstable();
    let mut links = Vec::new();
    let mut thread = None;
    for (anchor, (_, _, id)) in list {
        match thread {
            Some((of, first)) if of == anchor => links.push((id, first)),
            _ => thread = Some((anchor, id)),
        }
    }
    links
}

/// The threads of comments just read, once DiaCraft's record has been judged: with no record that fits the part, each page-and-shape anchor is a thread, the earliest
/// `Date` first and the others replies to it, ties in `CommentID` order, as the reference application shows a file; then each thread's comments are in the
/// order of their dates, in the places the thread has.
pub(crate) fn finish_threads(comments: &mut Comments) {
    if !comments.threads_recorded {
        let links = anchor_links(comments);
        comments.apply_threads(&links);
    }
    comments.order_threads(date_order);
}

/// Whether a save writes DiaCraft's record of the threads: when the threads are DiaCraft's own ([`Comments::threads_recorded`]), or when the comments part alone would be read as other
/// threads than the drawing's (two threads on one anchor, a thread whose first comment is not its earliest). Threads read from the anchors alone, and still what the anchors say,
/// are another program's and need none.
pub(crate) fn needs_record(comments: &Comments) -> bool {
    if comments.threads_recorded && comments.iter().any(|c| c.parent.is_some()) {
        return true;
    }
    let read: HashMap<u32, u32> = anchor_links(comments).into_iter().collect();
    comments.iter().any(|c| c.parent != read.get(&c.id).copied())
}

/// The comments as the part says them (R62 rules 1 and 3), each with its page and shape there: in `CommentID` order, and a reply on the anchor of its thread's first comment.
pub(crate) fn written(comments: &Comments) -> Vec<(&Comment, u32, Option<u32>)> {
    let firsts: HashMap<u32, (u32, Option<u32>)> = comments.iter().filter(|c| c.parent.is_none()).map(|c| (c.id, (c.page, c.shape))).collect();
    let mut out: Vec<(&Comment, u32, Option<u32>)> = comments
        .iter()
        .map(|c| {
            let (page, shape) = c.parent.and_then(|first| firsts.get(&first).copied()).unwrap_or((c.page, c.shape));
            (&**c, page, shape)
        })
        .collect();
    out.shared_sort_by_key(|(c, _, _)| c.id);
    out
}

/// The relationship type of the comments part.
#[must_use]
pub(crate) fn comments_type() -> String {
    format!("{VIS}comments")
}

/// A whole number written as digits and nothing else.
pub(crate) fn number(text: &str) -> Option<u32> {
    digits(text)
}

pub(crate) fn flag(text: &str) -> Option<bool> {
    match text {
        "1" | "true" => Some(true),
        "0" | "false" => Some(false),
        _ => None,
    }
}

/// Keeps one more attribute of an entry the model has no field for, within [`MAX_RAW_ATTRS`] (checked before the pair is made).
fn keep(raw: &mut RawAttrs, name: &str, value: &str) -> Result<(), Why> {
    if raw.len() >= MAX_RAW_ATTRS {
        return Err(Why::Cap("an entry with more unknown attributes than the model keeps"));
    }
    raw.push(name, value);
    Ok(())
}

fn declaration(name: &str) -> bool {
    name == "xmlns" || name.starts_with("xmlns:")
}

/// The prefix that the attribute `name` declares, `xml` aside (XML binds it itself).
fn declared_prefix(name: &str) -> Option<&str> {
    name.strip_prefix("xmlns:").filter(|p| *p != "xml")
}

/// Whether the root's declaration `name="value"` is kept: every prefix but `r` bound to the relationships namespace, which the writer declares itself.
fn kept_at_root(name: &str, value: &str) -> bool {
    declared_prefix(name).is_some_and(|p| !(p == "r" && value == NS_REL))
}

/// Whether an attribute of `raw` needs `prefix`: its own name has it, or it is a markup compatibility list of prefixes (`mc:Ignorable`) that names it.
fn needs_prefix(raw: &RawAttrs, prefix: &str) -> bool {
    raw.iter().any(|(name, value)| {
        name.split_once(':').is_some_and(|(p, local)| {
            p == prefix || (matches!(local, "Ignorable" | "MustUnderstand") && value.split_ascii_whitespace().any(|w| w == prefix))
        })
    })
}

/// The prefix declarations of a list element, at most [`MAX_RAW_ATTRS`] (every entry of the list is looked up in them).
fn list_declarations(list: &El) -> Result<Vec<(&str, &str)>, Why> {
    let mut out = Vec::new();
    for (name, value) in &list.attrs {
        if declared_prefix(name).is_some() {
            if out.len() >= MAX_RAW_ATTRS {
                return Err(Why::Cap("a list with more declarations than the model keeps"));
            }
            out.push((name.as_str(), value.as_str()));
        }
    }
    Ok(out)
}

/// Keeps on an entry the declarations of its list that its attributes need: the writer's lists have no attributes, so a prefix only the list bound would be bound nowhere. Each copy is
/// taken from `left`, the bytes all the copies of the part may take, before it is made.
fn inherit(raw: &mut RawAttrs, declared: &[(&str, &str)], left: &mut u64) -> Result<(), Why> {
    for &(name, value) in declared {
        if raw.get(name).is_none() && declared_prefix(name).is_some_and(|p| needs_prefix(raw, p)) {
            let cost = (name.len() as u64).saturating_add(value.len() as u64);
            *left = left.checked_sub(cost).ok_or(Why::Cap("more declarations copied onto entries than the part holds"))?;
            keep(raw, name, value)?;
        }
    }
    Ok(())
}

/// The list `el` is, in the format's own namespace (`scope` is the scope inside `el`): its local name is a list's and any prefix bound to the namespace, or none, will do.
fn list_kind(scope: &Scope, el: &El) -> Option<Kind> {
    Kind::BOTH.into_iter().find(|kind| scope.is(el, kind.list()))
}

/// Whether `name` is the key of an attribute of a list in the root's `raw` ([`Kind::key`]).
fn list_key(name: &str) -> bool {
    Kind::BOTH.iter().any(|kind| name.strip_prefix(kind.list()).is_some_and(|rest| rest.starts_with('/')))
}

/// How many elements of a `Comments` root the model does not hold: what is neither list, and a list's child that is neither entry. An element of another namespace is neither, whatever
/// its name.
pub(crate) fn unread_elements(root: &El) -> usize {
    let top = Scope::empty().enter(root);
    root.elements().fold(0, |sum, list| {
        let inside = top.enter(list);
        let Some(kind) = list_kind(&inside, list) else { return sum.saturating_add(1) };
        sum.saturating_add(list.elements().filter(|e| !inside.enter(e).is(e, kind.entry())).count())
    })
}

/// What a read, and a save that rewrites the part, say of the `unread` elements left out.
pub(crate) fn unread_words(unread: usize) -> String {
    format!(
        "{unread} elements of the comments part are neither an author nor a comment and are not kept; a save that rewrites the part leaves them out"
    )
}

/// What a save that rewrites the part says of the `left` attributes it cannot write: each names a prefix that nothing in the part declares, and a part that used it would not be
/// well-formed for a program that resolves namespaces.
pub(crate) fn left_out_words(left: usize) -> String {
    if left == 1 {
        return "1 attribute of the comments part names a prefix that nothing in the part declares, and is left out of the part a save writes"
            .to_owned();
    }
    format!("{left} attributes of the comments part name a prefix that nothing in the part declares, and are left out of the part a save writes")
}

/// Keeps the attributes of a list element in the root's `raw`, under the keys of [`Kind::key`], those of the first list of its kind only (the model has one place for them): the default
/// namespace and `xml` are the writer's, as for an entry. A later list of the kind keeps no attribute but a declaration (the entries that use it keep it), and one with another is a part
/// the model cannot hold exactly.
fn keep_list_attrs(raw: &mut RawAttrs, kind: Kind, list: &El, first: bool) -> Result<(), Why> {
    for (name, value) in &list.attrs {
        if name == "xmlns" || name == "xmlns:xml" {
            continue;
        }
        if first {
            keep(raw, &kind.key(name), value)?;
        } else if !declaration(name) {
            return Err(Why::Shape("a second list of one kind with attributes of its own"));
        }
    }
    Ok(())
}

/// The setting of a `Comments` root and the attributes it keeps beside it: every declaration but the writer's own, and `ShowCommentTags` only where it says a flag.
fn root_settings(root: &El) -> Result<(Option<bool>, RawAttrs), Why> {
    let mut show_tags = None;
    let mut raw = RawAttrs::new();
    for (name, value) in &root.attrs {
        // The default namespace and `r` are the writer's; every other declaration is kept. `xml:space` is kept where the file had it (in the root's `raw`), so that the part is written with
        // it only then, or where a text needs it.
        if declaration(name) {
            if kept_at_root(name, value) {
                keep(&mut raw, name, value)?;
            }
            continue;
        }
        if name == "ShowCommentTags" {
            match flag(value) {
                Some(on) => show_tags = Some(on),
                None => keep(&mut raw, name, value)?,
            }
        } else {
            keep(&mut raw, name, value)?;
        }
    }
    Ok((show_tags, raw))
}

/// The authors the entries of one list say, added to `authors`: each counted against the cap before it is made.
fn authors_of<'a>(
    entries: impl Iterator<Item = &'a El>,
    declared: &[(&str, &str)],
    authors: &mut Vec<CommentAuthor>,
    left: &mut u64,
) -> Result<(), Why> {
    for entry in entries {
        if authors.len() >= MAX_COMMENT_AUTHORS {
            return Err(Why::Cap("more authors than the model holds"));
        }
        work::comment_entry();
        let mut a = author(entry)?;
        inherit(&mut a.raw, declared, left)?;
        authors.push(a);
    }
    Ok(())
}

/// The comments the entries of one list say, added to `comments`: each counted against the caps before it is made, `text_bytes` the bytes of text of all so far.
fn comments_of<'a>(
    entries: impl Iterator<Item = &'a El>,
    declared: &[(&str, &str)],
    comments: &mut Vec<Comment>,
    text_bytes: &mut usize,
    left: &mut u64,
) -> Result<(), Why> {
    for entry in entries {
        if comments.len() >= MAX_COMMENTS {
            return Err(Why::Cap("more comments than the model holds"));
        }
        work::comment_entry();
        let mut c = comment(entry)?;
        inherit(&mut c.raw, declared, left)?;
        if c.text.len() > MAX_COMMENT_TEXT_BYTES {
            return Err(Why::Cap("a comment longer than the model holds"));
        }
        *text_bytes = text_bytes.saturating_add(c.text.len());
        if *text_bytes > MAX_COMMENTS_TEXT_BYTES {
            return Err(Why::Cap("more text of comments than the model holds"));
        }
        comments.push(c);
    }
    Ok(())
}

/// The comments of a `Comments` element, or why it is not one the model holds exactly. Only the elements of the part's own namespace are lists and entries. The declarations a list
/// gives its entries take no more than `part_bytes`, the size of the part they were read from.
fn parse(root: &El, part_bytes: u64) -> Result<Comments, Why> {
    let (show_tags, mut raw) = root_settings(root)?;
    let (mut authors, mut comments): (Vec<CommentAuthor>, Vec<Comment>) = (Vec::new(), Vec::new());
    let mut text_bytes: usize = 0;
    let mut left = part_bytes;
    let top = Scope::empty().enter(root);
    let (mut authors_seen, mut comments_seen) = (false, false);
    for list in root.elements() {
        let inside = top.enter(list);
        let Some(kind) = list_kind(&inside, list) else {
            continue;
        };
        let seen = if kind == Kind::Authors { &mut authors_seen } else { &mut comments_seen };
        keep_list_attrs(&mut raw, kind, list, !std::mem::replace(seen, true))?;
        let declared = list_declarations(list)?;
        let entries = list.elements().filter(|e| inside.enter(e).is(e, kind.entry()));
        match kind {
            Kind::Authors => authors_of(entries, &declared, &mut authors, &mut left)?,
            Kind::Comments => comments_of(entries, &declared, &mut comments, &mut text_bytes, &mut left)?,
        }
    }
    Comments::from_parts(show_tags, raw, authors, comments).map_err(|_| Why::Shape("an id used twice"))
}

fn author(e: &El) -> Result<CommentAuthor, Why> {
    let mut id = None;
    let (mut name, mut initials) = (Arc::<str>::from(""), Arc::<str>::from(""));
    let mut raw = RawAttrs::new();
    for (k, v) in &e.attrs {
        match k.as_str() {
            "ID" => id = Some(number(v).ok_or(Why::Shape("an author id that is not a number"))?),
            // An attribute the file had and left empty is kept in `raw`: the part is written with one only where the file had one.
            "Name" => {
                name = Arc::from(v.as_str());
                if v.is_empty() {
                    keep(&mut raw, k, v)?;
                }
            }
            "Initials" => {
                initials = Arc::from(v.as_str());
                if v.is_empty() {
                    keep(&mut raw, k, v)?;
                }
            }
            // The default namespace and `xml` are the writer's; a prefix the entry declares is kept with the attributes that use it.
            "xmlns" | "xmlns:xml" => {}
            _ => keep(&mut raw, k, v)?,
        }
    }
    if e.elements().next().is_some() {
        return Err(Why::Shape("an author with an element inside it"));
    }
    Ok(CommentAuthor { id: id.ok_or(Why::Shape("an author with no ID"))?, name, initials, raw })
}

fn comment(e: &El) -> Result<Comment, Why> {
    let (mut id, mut page, mut author, mut date) = (None, None, None, None);
    let (mut shape, mut edit_date, mut done) = (None, None, false);
    let mut raw = RawAttrs::new();
    for (k, v) in &e.attrs {
        match k.as_str() {
            "CommentID" => id = Some(number(v).ok_or(Why::Shape("a comment id that is not a number"))?),
            "PageID" => page = Some(number(v).ok_or(Why::Shape("a page id that is not a number"))?),
            "AuthorID" => author = Some(number(v).ok_or(Why::Shape("an author id that is not a number"))?),
            "ShapeID" => shape = Some(number(v).ok_or(Why::Shape("a shape id that is not a number"))?),
            "Date" => date = Some(Arc::<str>::from(v.as_str())),
            "EditDate" => edit_date = Some(Arc::<str>::from(v.as_str())),
            "Done" => match flag(v) {
                Some(on) => done = on,
                None => keep(&mut raw, k, v)?,
            },
            "xmlns" | "xmlns:xml" => {}
            _ => keep(&mut raw, k, v)?,
        }
    }
    if e.elements().next().is_some() {
        return Err(Why::Shape("a comment with an element inside it"));
    }
    Ok(Comment {
        id: id.ok_or(Why::Shape("a comment with no CommentID"))?,
        parent: None,
        page: page.ok_or(Why::Shape("a comment with no PageID"))?,
        shape,
        author: author.ok_or(Why::Shape("a comment with no AuthorID"))?,
        text: Arc::from(e.text().as_str()),
        date: date.ok_or(Why::Shape("a comment with no Date"))?,
        edit_date,
        done,
        raw,
    })
}

/// Whether `text` has white space a reader may collapse: a line break, a tab, two blanks in a row, or a blank at either end (`xml:space="preserve"` keeps it).
fn text_needs_space(text: &str) -> bool {
    text.starts_with(char::is_whitespace) || text.ends_with(char::is_whitespace) || text.contains(['\n', '\r', '\t']) || text.contains("  ")
}

/// Whether the attribute `name` is already in `attrs`.
fn attr_written(attrs: &[(String, String)], name: &str) -> bool {
    attrs.iter().any(|(k, _)| k == name)
}

/// Whether the part written binds the prefix of the attribute `name` of an element: one with no prefix, `xml:`, a declaration, `r` (the root declares it), or a prefix the element or the root declares.
fn bound(name: &str, own: &RawAttrs, root: &RawAttrs) -> bool {
    let Some((prefix, _)) = name.split_once(':') else { return true };
    matches!(prefix, "xml" | "xmlns" | "r") || own.iter().chain(root.iter()).any(|(k, _)| declared_prefix(k) == Some(prefix))
}

/// Writes a kept attribute when the part binds its prefix, and counts it in `left` when it does not (see [`left_out_words`]).
fn push_kept(attrs: &mut Vec<(String, String)>, (name, value): (&str, &str), own: &RawAttrs, root: &RawAttrs, left: &mut usize) {
    if bound(name, own, root) {
        attrs.push((name.to_owned(), value.to_owned()));
    } else {
        *left = left.saturating_add(1);
    }
}

/// The attributes of the `Comments` element: the declarations first, then what the model holds of the root.
fn root_attrs(c: &Comments, left: &mut usize) -> Vec<(String, String)> {
    // `xml:space` is written where the file had it (its own value, kept in `raw`); a part **made new** (comments that no package part was read into) gets it only where a text needs it:
    // a line break, a tab, a run of blanks or a blank at an end, which a reader that collapses white space would not give back. **A part read from a file that had none is written with
    // none, whatever its texts say**: the file's own comments, line breaks included, were written that way (it was written on every part, and the file had none).
    let relationships = c.raw.get("xmlns:r").unwrap_or(NS_REL);
    let mut attrs = vec![("xmlns".to_owned(), NS_2012.to_owned()), ("xmlns:r".to_owned(), relationships.to_owned())];
    attrs.extend(c.raw.iter().filter(|(k, _)| declared_prefix(k).is_some_and(|p| p != "r")).map(|(k, v)| (k.to_owned(), v.to_owned())));
    if let Some(value) = c.raw.get("xml:space") {
        attrs.push(("xml:space".to_owned(), value.to_owned()));
    } else if c.part.is_none() && c.iter().any(|m| text_needs_space(&m.text)) {
        attrs.push(("xml:space".to_owned(), "preserve".to_owned()));
    }
    if let Some(on) = c.show_tags {
        attrs.push(("ShowCommentTags".to_owned(), if on { "1" } else { "0" }.to_owned()));
    }
    for pair in c.raw.iter() {
        // The model's setting replaces a `ShowCommentTags` it could not read; the lists' attributes are written on their lists.
        let replaced = pair.0 == "xml:space" || (pair.0 == "ShowCommentTags" && c.show_tags.is_some());
        if !replaced && !declaration(pair.0) && !list_key(pair.0) {
            push_kept(&mut attrs, pair, &c.raw, &c.raw, left);
        }
    }
    attrs
}

/// An `AuthorEntry`: the fields the model has, then the attributes it kept.
fn author_entry(a: &CommentAuthor, root: &RawAttrs, left: &mut usize) -> Node {
    // `Name` and `Initials` are written where they say something, or where the file had them (empty, kept in `raw`): never an attribute the file lacked.
    let mut attrs = vec![("ID".to_owned(), a.id.to_string())];
    if !a.name.is_empty() {
        attrs.push(("Name".to_owned(), a.name.to_string()));
    }
    if !a.initials.is_empty() {
        attrs.push(("Initials".to_owned(), a.initials.to_string()));
    }
    for pair in a.raw.iter() {
        let stale = matches!(pair.0, "Name" | "Initials") && !pair.1.is_empty();
        if !stale && !attr_written(&attrs, pair.0) {
            push_kept(&mut attrs, pair, &a.raw, root, left);
        }
    }
    Node::El(El { name: "AuthorEntry".to_owned(), attrs, children: Vec::new() })
}

/// A `CommentEntry` on the page `page` and the shape `shape` (a reply is written where its thread's first comment is): the fields the model has, then the attributes it kept.
fn comment_entry(m: &Comment, (page, shape): (u32, Option<u32>), root: &RawAttrs, left: &mut usize) -> Node {
    let mut attrs = vec![("AuthorID".to_owned(), m.author.to_string()), ("PageID".to_owned(), page.to_string())];
    if let Some(shape) = shape {
        attrs.push(("ShapeID".to_owned(), shape.to_string()));
    }
    attrs.push(("Date".to_owned(), m.date.to_string()));
    if let Some(edit) = &m.edit_date {
        attrs.push(("EditDate".to_owned(), edit.to_string()));
    }
    attrs.push(("CommentID".to_owned(), m.id.to_string()));
    if m.done {
        attrs.push(("Done".to_owned(), "1".to_owned()));
    }
    // What the model writes from a field replaces a kept value of the attribute (a `Done` that is no flag); a prefix nothing in the part declares (`svg:x` of an `.odg`) is not written.
    for pair in m.raw.iter() {
        if !attr_written(&attrs, pair.0) {
            push_kept(&mut attrs, pair, &m.raw, root, left);
        }
    }
    Node::El(El { name: "CommentEntry".to_owned(), attrs, children: vec![Node::Text(m.text.to_string())] })
}

/// A list element with the attributes the model kept for it (`kind`'s keys in the root's `raw`) and `children`.
fn list_element(kind: Kind, c: &Comments, children: Vec<Node>, left: &mut usize) -> Node {
    let prefix = format!("{}/", kind.list());
    let own = RawAttrs::from_pairs(c.raw.iter().filter_map(|(k, v)| k.strip_prefix(prefix.as_str()).map(|name| (name, v))));
    let mut attrs = Vec::new();
    for pair in own.iter() {
        push_kept(&mut attrs, pair, &own, &c.raw, left);
    }
    Node::El(El { name: kind.list().to_owned(), attrs, children })
}

/// The `Comments` element the model's comments are written as: `Comments` in the VSDX namespace, with the `ShowCommentTags` the model holds, then both lists,
/// always, the comments in `CommentID` order. A value the model could not read (`Done="maybe"`, a `ShowCommentTags` that is no flag) is written as it was until
/// the model has a value of its own for the attribute, which replaces it. A reply is written as a comment on the page and shape of its thread's first comment,
/// with nothing that links the two, as the reference application writes one in a local file; `needs_record` says when DiaCraft's record of the
/// threads is written beside the part.
#[must_use]
pub fn root(c: &Comments) -> El {
    root_counted(c).0
}

/// [`root`], and how many attributes the model holds that the part cannot write, for the save's warning ([`left_out_words`]).
pub(crate) fn root_counted(c: &Comments) -> (El, usize) {
    let mut left = 0;
    let authors: Vec<Node> = c.authors().map(|a| author_entry(a, &c.raw, &mut left)).collect();
    let entries: Vec<Node> = written(c).into_iter().map(|(m, page, shape)| comment_entry(m, (page, shape), &c.raw, &mut left)).collect();
    let children = vec![list_element(Kind::Authors, c, authors, &mut left), list_element(Kind::Comments, c, entries, &mut left)];
    let attrs = root_attrs(c, &mut left);
    (El { name: "Comments".to_owned(), attrs, children }, left)
}
