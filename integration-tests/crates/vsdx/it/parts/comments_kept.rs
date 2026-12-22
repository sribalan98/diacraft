//! The rewritten comments part, second round: a value that is no flag, an element of another namespace, the attributes of the two
//! lists, and a prefix nothing declares. What a rewrite writes is well-formed XML, keeps what it can, and says what it leaves out.

use std::sync::Arc;

use diacraft_doc::{Comment, CommentAuthor, Comments, Document, RawAttrs};
use diacraft_opc::xml::{El, XmlLimits, parse_with};
use diacraft_testkit::package::{NS_2012, NS_R};
use diacraft_vsdx::{OriginalBytes, WriteOptions, write_with};

use crate::parts::comments::{comments_part, comments_xml, new_comment, package, rewritten_bound, unbound_prefixes, written_part};
use crate::read_ok;

const DATE: &str = "2031-03-07T20:05:09Z";

// ------------------------------------------------------------------------------------------------------------------------ an element of another namespace is not the format's

const OTHER: &str = r#"xmlns:x="urn:example:x""#;

// ------------------------------------------------------------------------------------------------------------------------ the attributes of the two lists

const LISTED: &str = r#"<AuthorList xmlns:x="urn:example:x" x:mark="a" Kind="people"><AuthorEntry ID="1" Name="Ada" Initials="A"/></AuthorList><CommentList xmlns:y="urn:example:y" y:mark="b" xml:lang="de"><CommentEntry AuthorID="1" PageID="1" Date="2031-03-07T20:05:09Z" CommentID="1">Hallo</CommentEntry></CommentList>"#;

/// The part as an XML tree: a part that is not well-formed (an attribute written twice, say) fails the test with the text it was.
fn tree(bytes: &[u8]) -> El {
    parse_with(bytes, &XmlLimits::default()).unwrap_or_else(|e| panic!("the part is not well-formed XML: {e}\n{}", String::from_utf8_lossy(bytes)))
}

/// What a save of `doc` over `original` (read as `base`) wrote: the comments part, and the save's warnings.
fn saved(doc: &Document, original: &[u8], base: &Document) -> (Vec<u8>, Vec<String>) {
    let written =
        write_with(doc, Some(&OriginalBytes { bytes: original, baseline: Some(base) }), &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"));
    (comments_part(&written.bytes).expect("a comments part"), written.warnings)
}

/// The text of a comments part with one author and one comment, the comment's start tag ending with `more` (more attributes).
fn one_comment(more: &str) -> String {
    comments_xml(&format!(
        r#"<AuthorList><AuthorEntry ID="1" Name="Ada" Initials="A"/></AuthorList><CommentList><CommentEntry AuthorID="1" PageID="1" Date="{DATE}" CommentID="1"{more}>Hallo</CommentEntry></CommentList>"#
    ))
}

fn entry_of(root: &El) -> &El {
    root.child("CommentList").and_then(|l| l.child("CommentEntry")).expect("a comment entry")
}

// ------------------------------------------------------------------------------------------------------------------------ a value the model cannot read, then an edit of that field

/// A `Done` that is no flag is kept beside the known attributes; marking the comment done writes the model's value in its place, and the part stays well-formed.
#[test]
fn a_done_value_that_is_no_flag_is_replaced_when_the_comment_is_marked_done() {
    let original = package(Some(&one_comment(r#" Done="maybe""#)));
    let (base, _) = read_ok(&original);
    assert_eq!(base.comments.get(1).unwrap().raw.get("Done"), Some("maybe"), "the read keeps what it cannot read");
    let mut doc = base.clone();
    doc.comments.set_done(1, true, Arc::from("2031-04-01T00:00:00Z")).unwrap();
    let (bytes, _) = saved(&doc, &original, &base);
    let root = tree(&bytes);
    let entry = entry_of(&root);
    assert_eq!(entry.attrs.iter().filter(|(k, _)| k == "Done").count(), 1, "Done is written once");
    assert_eq!(entry.attr("Done"), Some("1"));
    // The model writer writes the same.
    let whole = written_part(&doc);
    assert_eq!(entry_of(&tree(whole.as_bytes())).attrs.iter().filter(|(k, _)| k == "Done").count(), 1, "{whole}");
    // And it reads back as done.
    let (back, _) = read_ok(&package(Some(&String::from_utf8(bytes).unwrap())));
    assert!(back.comments.get(1).unwrap().done);
}

/// A comment not marked done keeps the `Done` it had, as the other attributes the model has no field for.
#[test]
fn a_done_value_that_is_no_flag_stays_while_the_comment_is_not_marked() {
    let original = package(Some(&one_comment(r#" Done="maybe""#)));
    let (base, _) = read_ok(&original);
    let mut doc = base.clone();
    doc.comments.add(new_comment(&doc, "one more")).unwrap();
    let (bytes, _) = saved(&doc, &original, &base);
    assert_eq!(entry_of(&tree(&bytes)).attr("Done"), Some("maybe"));
}

/// The root's `ShowCommentTags` is the same case: a value that is no flag is kept, and the model's setting replaces it once there is one.
#[test]
fn a_comments_setting_that_is_no_flag_stays_and_the_models_setting_replaces_it() {
    let xml = format!(
        r#"<Comments xmlns="{NS_2012}" xmlns:r="{NS_R}" ShowCommentTags="maybe"><AuthorList><AuthorEntry ID="1" Name="Ada" Initials="A"/></AuthorList><CommentList><CommentEntry AuthorID="1" PageID="1" Date="{DATE}" CommentID="1">Hallo</CommentEntry></CommentList></Comments>"#
    );
    let original = package(Some(&xml));
    let (base, _) = read_ok(&original);
    assert_eq!(base.comments.show_tags, None);
    let mut doc = base.clone();
    doc.comments.add(new_comment(&doc, "one more")).unwrap();
    let (bytes, _) = saved(&doc, &original, &base);
    assert_eq!(tree(&bytes).attr("ShowCommentTags"), Some("maybe"), "a setting the model cannot read is kept");
    doc.comments.show_tags = Some(false);
    let (bytes, _) = saved(&doc, &original, &base);
    let root = tree(&bytes);
    assert_eq!(root.attrs.iter().filter(|(k, _)| k == "ShowCommentTags").count(), 1);
    assert_eq!(root.attr("ShowCommentTags"), Some("0"));
}

/// An attribute the part writes is never written a second time, whatever the model's kept attributes hold (a `.diacraft` file can hold any).
#[test]
fn a_kept_attribute_never_repeats_one_the_part_writes() {
    let mut raw = RawAttrs::new();
    raw.push("Date", "2000-01-01T00:00:00Z");
    raw.push("ID", "9");
    let author = CommentAuthor { id: 1, name: Arc::from("Ada"), initials: Arc::from("A"), raw: raw.clone() };
    let comment = Comment {
        id: 1,
        parent: None,
        page: 1,
        shape: None,
        author: 1,
        text: Arc::from("x"),
        date: Arc::from(DATE),
        edit_date: None,
        done: false,
        raw,
    };
    let mut doc = Document::new_blank();
    doc.comments = Comments::from_parts(None, RawAttrs::new(), vec![author], vec![comment]).unwrap();
    let text = written_part(&doc);
    let root = tree(text.as_bytes());
    assert_eq!(entry_of(&root).attr("Date"), Some(DATE), "the model's date, not the kept one");
}

/// A part with, beside one author and one comment, three elements of another namespace that carry the format's local names.
fn foreign_elements() -> String {
    comments_xml(&format!(
        r#"<AuthorList><AuthorEntry ID="1" Name="Ada" Initials="A"/><x:AuthorEntry {OTHER} ID="2" Name="Zed" Initials="Z"/></AuthorList><CommentList><CommentEntry AuthorID="1" PageID="1" Date="{DATE}" CommentID="1">Hallo</CommentEntry><x:CommentEntry {OTHER} AuthorID="1" PageID="1" Date="{DATE}" CommentID="2">Not ours</x:CommentEntry></CommentList><x:CommentList {OTHER}><x:CommentEntry AuthorID="1" PageID="1" Date="{DATE}" CommentID="3">Neither</x:CommentEntry></x:CommentList>"#
    ))
}

/// `x:CommentList`, `x:CommentEntry` and `x:AuthorEntry` of another namespace are not a list, a comment or an author: the read counts them, names them, and a save that rewrites the part
/// says so again and does not write them as the format's own.
#[test]
fn an_element_of_another_namespace_is_not_read_as_a_list_a_comment_or_an_author() {
    let original = package(Some(&foreign_elements()));
    let (base, report) = read_ok(&original);
    assert_eq!((base.comments.authors().count(), base.comments.len()), (1, 1), "only the format's own");
    assert_eq!(report.warning_count("comments_unread_elements"), 1);
    assert!(report.warnings.iter().any(|w| w.starts_with("3 elements of the comments part")), "{:?}", report.warnings);
    let mut doc = base.clone();
    doc.comments.add(new_comment(&doc, "one more")).unwrap();
    let (bytes, warnings) = saved(&doc, &original, &base);
    let text = String::from_utf8(bytes).unwrap();
    for gone in ["Not ours", "Neither", "Zed"] {
        assert!(!text.contains(gone), "{gone} was written as the format's: {text}");
    }
    tree(text.as_bytes());
    assert!(warnings.iter().any(|w| w.starts_with("3 elements of the comments part")), "{warnings:?}");
}

/// An element in the format's namespace is read whatever prefix binds it, and one in no namespace is read as before.
#[test]
fn an_element_of_the_formats_namespace_is_read_with_any_prefix_and_with_none() {
    let xml = format!(
        r#"<v:Comments xmlns:v="{NS_2012}"><v:AuthorList><v:AuthorEntry ID="1" Name="Ada" Initials="A"/></v:AuthorList><v:CommentList><v:CommentEntry AuthorID="1" PageID="1" Date="{DATE}" CommentID="1">Prefixed</v:CommentEntry></v:CommentList><CommentList xmlns=""><CommentEntry AuthorID="1" PageID="1" Date="{DATE}" CommentID="2">Bare</CommentEntry></CommentList></v:Comments>"#
    );
    let (doc, report) = read_ok(&package(Some(&xml)));
    assert_eq!(doc.comments.len(), 2);
    assert_eq!(report.warning_count("comments_unread_elements") + report.warning_count("comments_unreadable"), 0);
}

/// What the part's two lists hold of attributes, as a rewrite writes them.
fn check_list_attributes(root: &El) {
    let (authors, comments) = (root.child("AuthorList").expect("an author list"), root.child("CommentList").expect("a comment list"));
    let got = |list: &El, names: [&str; 3]| names.map(|n| list.attr(n).map(str::to_owned));
    assert_eq!(got(authors, ["x:mark", "Kind", "xmlns:x"]), [Some("a".into()), Some("people".into()), Some("urn:example:x".into())]);
    assert_eq!(got(comments, ["y:mark", "xml:lang", "xmlns:y"]), [Some("b".into()), Some("de".into()), Some("urn:example:y".into())]);
}

/// The attributes of `AuthorList` and `CommentList`, and the declarations on them, stay on the list they were on when the part is rewritten.
#[test]
fn the_attributes_of_a_list_stay_on_the_list_when_the_part_is_rewritten() {
    let (text, root) = rewritten_bound(&comments_xml(LISTED));
    check_list_attributes(&root);
    // What was written reads back as the model it was written from, and the model writer writes the same lists.
    let (back, _) = read_ok(&package(Some(&text)));
    let (first, _) = read_ok(&package(Some(&comments_xml(LISTED))));
    assert_eq!(back.comments.authors().next(), first.comments.authors().next());
    let whole = written_part(&first);
    check_list_attributes(&tree(whole.as_bytes()));
    let (again, _) = read_ok(&package(Some(&whole)));
    assert_eq!(again.comments, first.comments, "a second round writes nothing new");
}

/// A prefix that only a list's attribute uses is bound where it is written.
#[test]
fn the_prefix_of_a_list_attribute_is_bound_where_it_is_written() {
    let xml =
        comments_xml(r#"<AuthorList xmlns:x="urn:example:x" x:mark="a"><AuthorEntry ID="1" Name="Ada" Initials="A"/></AuthorList><CommentList/>"#);
    let original = package(Some(&xml));
    let (base, _) = read_ok(&original);
    let mut doc = base.clone();
    doc.comments.add(new_comment(&doc, "one more")).unwrap();
    let (bytes, _) = saved(&doc, &original, &base);
    let root = tree(&bytes);
    let mut unbound = Vec::new();
    unbound_prefixes(&root, &[], &mut unbound);
    assert!(unbound.is_empty(), "{unbound:?}");
    assert_eq!(root.child("AuthorList").and_then(|l| l.attr("x:mark")), Some("a"));
}

/// A second list of one kind with attributes of its own is a part the model cannot hold exactly (the model has one place for a kind's attributes), so it stays as bytes; a second list that
/// only declares prefixes is read.
#[test]
fn a_second_list_with_attributes_of_its_own_leaves_the_part_as_bytes() {
    let two = |second: &str| {
        comments_xml(&format!(
            r#"<AuthorList><AuthorEntry ID="1" Name="Ada" Initials="A"/></AuthorList><AuthorList{second}><AuthorEntry ID="2" Name="Bob" Initials="B"/></AuthorList><CommentList/>"#
        ))
    };
    let (doc, report) = read_ok(&package(Some(&two(r#" Kind="more""#))));
    assert!(doc.comments.is_empty(), "the part is held as bytes");
    assert_eq!(report.warning_count("comments_unreadable"), 1);
    let (doc, report) = read_ok(&package(Some(&two(r#" xmlns:z="urn:example:z""#))));
    assert_eq!(doc.comments.authors().count(), 2);
    assert_eq!(report.warning_count("comments_unreadable"), 0);
}

// ------------------------------------------------------------------------------------------------------------------------ a prefix nothing declares

/// An attribute whose prefix the file never declared cannot be written back (the part would not be well-formed for a reader that resolves namespaces), and the save says it left it out.
#[test]
fn an_attribute_whose_prefix_nothing_declares_is_said_to_be_left_out() {
    let xml = comments_xml(&format!(
        r#"<AuthorList><AuthorEntry ID="1" Name="Ada" Initials="A" x:who="a"/></AuthorList><CommentList><CommentEntry AuthorID="1" PageID="1" Date="{DATE}" CommentID="1" x:mark="m" y:mark="n">Hallo</CommentEntry></CommentList>"#
    ));
    let original = package(Some(&xml));
    let (base, report) = read_ok(&original);
    assert_eq!(base.comments.get(1).unwrap().raw.get("x:mark"), Some("m"), "the read keeps what it was given");
    assert_eq!(report.warning_count("comments_unreadable"), 0);
    let mut doc = base.clone();
    doc.comments.add(new_comment(&doc, "one more")).unwrap();
    let (bytes, warnings) = saved(&doc, &original, &base);
    let text = String::from_utf8(bytes).unwrap();
    assert!(!text.contains("x:mark") && !text.contains("y:mark") && !text.contains("x:who"), "{text}");
    assert!(
        warnings.iter().any(|w| w.starts_with("3 attributes of the comments part name a prefix that nothing in the part declares")),
        "the save says nothing of the attributes it left out: {warnings:?}"
    );
}

/// The model writer says the same of the attributes its model holds under a prefix nothing declares (an `.odg`'s `svg:x`).
#[test]
fn the_model_writer_says_what_it_leaves_out_of_the_comments_part() {
    let mut raw = RawAttrs::new();
    raw.push("svg:x", "1in");
    let author = CommentAuthor { id: 1, name: Arc::from("Ada"), initials: Arc::from("A"), raw: RawAttrs::new() };
    let comment = Comment {
        id: 1,
        parent: None,
        page: 1,
        shape: None,
        author: 1,
        text: Arc::from("x"),
        date: Arc::from(DATE),
        edit_date: None,
        done: false,
        raw,
    };
    let mut doc = Document::new_blank();
    doc.comments = Comments::from_parts(None, RawAttrs::new(), vec![author], vec![comment]).unwrap();
    let written = write_with(&doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        written.warnings.iter().any(|w| w.starts_with("1 attribute of the comments part names a prefix that nothing in the part declares")),
        "{:?}",
        written.warnings
    );
}

/// A rewrite that has every prefix bound says nothing of attributes.
#[test]
fn a_rewrite_with_every_prefix_bound_says_nothing_of_attributes() {
    let xml = comments_xml(&format!(
        r#"<AuthorList><AuthorEntry ID="1" Name="Ada" Initials="A" xml:lang="en"/></AuthorList><CommentList><CommentEntry AuthorID="1" PageID="1" Date="{DATE}" CommentID="1" xml:lang="de">Hallo</CommentEntry></CommentList>"#
    ));
    let original = package(Some(&xml));
    let (base, _) = read_ok(&original);
    let mut doc = base.clone();
    doc.comments.add(new_comment(&doc, "one more")).unwrap();
    let (_, warnings) = saved(&doc, &original, &base);
    assert!(!warnings.iter().any(|w| w.contains("attribute")), "{warnings:?}");
}

/// A list's declaration that an entry's attribute needs is copied onto the entry (the writer's lists hold none of their own). The copies cost no more than the part holds, so that a long
/// namespace name and many entries cannot make a read hold many times the part.
#[test]
fn the_declarations_a_list_gives_its_entries_cost_no_more_than_the_part_holds() {
    let uri = format!("urn:example:{}", "x".repeat(32 * 1024));
    let entries: String =
        (1..=256).map(|id| format!(r#"<CommentEntry AuthorID="1" PageID="1" Date="{DATE}" CommentID="{id}" x:mark="1">c</CommentEntry>"#)).collect();
    let xml = comments_xml(&format!(
        r#"<AuthorList><AuthorEntry ID="1" Name="Ada" Initials="A"/></AuthorList><CommentList xmlns:x="{uri}">{entries}</CommentList>"#
    ));
    let (doc, _) = read_ok(&package(Some(&xml)));
    let copied: usize = doc.comments.iter().flat_map(|c| c.raw.iter()).map(|(k, v)| k.len() + v.len()).sum();
    assert!(copied <= xml.len(), "the entries hold {copied} bytes of attributes, from a part of {} bytes", xml.len());
}
