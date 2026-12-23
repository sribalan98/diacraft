//! What the tests of the spelling check share: synthetic dictionaries registered as bytes, so that no test reads the system's or the build's, and drawings made by code.
#![deny(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]

use diacraft_doc::lang::{self, Tag};
use diacraft_engine::Session;
use diacraft_proof::{Load, Sources};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape_with};
use serde_json::{Value, json};

use crate::run;
use crate::stencil::store::stencil_open::box_cells;
use crate::support::native_common::Dir;

pub const PAGE_SHEET: &str = r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#;

/// The words of the English of the tests.
pub const ENGLISH: &[&str] = &["the", "cat", "dog", "a", "this", "is", "colour", "color", "and", "one", "two", "of", "receive", "wrong"];

pub fn tag(text: &str) -> Tag {
    lang::parse(text).unwrap()
}

/// Registers a dictionary of `words` for `language`, for the whole process (each test has its own under nextest).
pub fn dictionary(language: &str, words: &[&str]) {
    let dic = format!("{}\n{}\n", words.len(), words.join("\n"));
    Sources::new(Load::Now).register(&tag(language), b"SET UTF-8\n", dic.as_bytes()).unwrap();
}

/// A session and the English dictionary of the tests.
pub fn english() {
    dictionary("en-US", ENGLISH);
}

/// One box of a page with `extra` cells and sections, and `text` as the content of its `Text`.
pub fn shape(id: u32, extra: &str, text: &str) -> String {
    let text = if text.is_empty() { String::new() } else { format!("<Text>{text}</Text>") };
    shape_with(id, r#" Type="Shape""#, &format!("{}{extra}{text}", box_cells(2.0, 1.0)))
}

/// A foreground page of `shapes`.
pub fn page(id: u32, shapes: &str) -> PageSpec {
    PageSpec::new(id, &format!("Page-{id}")).sheet(PAGE_SHEET).shapes(shapes)
}

/// A background page of `shapes`.
pub fn background(id: u32, shapes: &str) -> PageSpec {
    page(id, shapes).attrs(r#" Background="1""#)
}

/// A session on the package `builder` makes, and the folder that holds the file.
pub fn open(builder: VsdxBuilder) -> (Session, Dir) {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.write("a.vsdx", &builder.build()) }));
    (s, dir)
}

/// A session on one page of `shapes`.
pub fn drawing(shapes: &str) -> (Session, Dir) {
    open(VsdxBuilder::new().page(page(1, shapes)))
}

/// The shapes `texts`, numbered from 1.
#[expect(clippy::cast_possible_truncation, reason = "the test's shape lists are small")]
pub fn texts(texts: &[&str]) -> String {
    texts.iter().enumerate().map(|(i, text)| shape(i as u32 + 1, "", text)).collect()
}

/// The words the walk stops at, from the first call to the end, with their places, and how many calls it took.
#[expect(clippy::cast_possible_truncation, reason = "a page id and a shape id are whole numbers within u32")]
pub fn walk(s: &mut Session, start: Value) -> Vec<(u32, u32, String)> {
    let mut found = Vec::new();
    let mut from = start;
    let mut until = Value::Null;
    for _ in 0..1000 {
        let answer = run(s, "spelling.next", json!({ "from": from, "until": until }));
        if let Some(f) = answer["found"].as_object() {
            found.push((f["page"].as_u64().unwrap() as u32, f["id"].as_u64().unwrap() as u32, f["word"].as_str().unwrap().to_owned()));
        } else if answer["done"] == json!(true) {
            return found;
        }
        from = answer["resume"].clone();
        until = answer["until"].clone();
    }
    panic!("the walk did not end: {found:?}");
}

/// The words of [`walk`].
pub fn words(found: &[(u32, u32, String)]) -> Vec<&str> {
    found.iter().map(|(_, _, word)| word.as_str()).collect()
}

/// The text of the shape `id` of page `page`, as an editor shows it.
pub fn text_of(s: &Session, page: u32, id: u32) -> String {
    diacraft_engine::draw::shown_text_view(s.document().unwrap(), page, id).unwrap().chars
}

/// A command that must be refused, with its words.
pub fn refused(s: &mut Session, id: &str, params: Value) -> String {
    s.execute(id, &params).err().unwrap_or_else(|| panic!("{id} {params} was not refused")).to_string()
}
