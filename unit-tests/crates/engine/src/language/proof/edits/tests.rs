//! The case a replacement takes and the one-pass rewrite of a text's parts.

use diacraft_doc::lang;
use diacraft_proof::Span;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;

fn chars(s: &str) -> TextPart {
    TextPart::Chars(Arc::from(s))
}

fn change(start: usize, end: usize, with: &str) -> Change {
    (start, end, Arc::from(with))
}

/// The characters of the parts, with `|` for a run marker and `[x]` for a field.
fn shown(parts: &[TextPart]) -> String {
    parts
        .iter()
        .map(|part| match part {
            TextPart::Chars(s) => s.to_string(),
            TextPart::Fld { text, .. } => format!("[{text}]"),
            _ => "|".to_owned(),
        })
        .collect()
}

#[test]
fn a_replacement_takes_the_case_of_what_it_replaces() {
    let cased = |like: &str, to: &str| Cases::new(to).of(like).to_string();
    assert_eq!(cased("Teh", "the"), "The");
    assert_eq!(cased("teh", "the"), "the");
    assert_eq!(cased("TEH", "the"), "THE");
    assert_eq!(cased("A", "an"), "An");
    assert_eq!(cased("123", "one"), "one");
    assert_eq!(cased("teh", "The"), "The", "otherwise as given");
    assert_eq!(cased("Teh", ""), "");
}

#[test]
fn a_text_that_would_grow_past_its_cap_is_refused_before_it_is_made() {
    let doc = drawing(1, "teh teh");
    let long = "x".repeat(60_000);
    let cases = Cases::new(&long);
    let found = plan(&doc, &lang::fallback_language(), Caps::default(), &|p| matches(p, "teh", &cases, None), &mut []);
    assert!(found.map(|(_, done)| format!("{done:?}")).unwrap_err().message.contains("more than 100000 characters"));
    let cases = Cases::new("the");
    let found = plan(&doc, &lang::fallback_language(), Caps { bytes: 1 << 20, ..Caps::default() }, &|p| matches(p, "teh", &cases, None), &mut []);
    assert!(found.is_ok());
}

#[test]
fn each_range_is_replaced_and_the_markers_stay() {
    let parts = vec![TextPart::Cp(0), chars("teh cat "), TextPart::Cp(1), chars("teh dog")];
    let out = replace_many(&parts, &[change(0, 3, "the"), change(8, 11, "The")]);
    assert_eq!(shown(&out), "|the cat |The dog");
}

#[test]
fn a_range_that_crosses_runs_takes_the_first_runs_and_a_field_is_not_a_character() {
    let field = TextPart::Fld { ix: 0, text: Arc::from("9") };
    let parts = vec![chars("ab"), field, TextPart::Cp(1), chars("cd ef")];
    // The editable text is "abcd ef": the range 1..3 is "bc", which crosses the field and the marker.
    let out = replace_many(&parts, &[change(1, 3, "X")]);
    assert_eq!(shown(&out), "aX[9]|d ef");
}

#[test]
fn a_part_left_empty_goes_and_its_markers_stay() {
    let parts = vec![TextPart::Cp(0), chars("the "), TextPart::Cp(1), chars("the")];
    let out = replace_many(&parts, &[change(3, 7, "")]);
    assert_eq!(shown(&out), "|the|");
}

#[test]
fn no_change_is_the_same_parts() {
    let parts = vec![chars("abc")];
    assert_eq!(shown(&replace_many(&parts, &[])), "abc");
}

/// A drawing of `shapes` shapes that each hold `text`.
fn drawing(shapes: u32, text: &str) -> Document {
    let mut page = PageBuilder::new();
    for id in 1..=shapes {
        page = page.shape(ShapeBuilder::new(id).text(text));
    }
    DocBuilder::new().page(1, page).build()
}

fn refused(doc: &Document, caps: Caps) -> String {
    let document = lang::fallback_language();
    let cases = Cases::new("the");
    let found = plan(doc, &document, caps, &|paragraph| matches(paragraph, "teh", &cases, None), &mut []);
    found.map(|(_, done)| format!("{done:?}")).unwrap_err().message
}

#[test]
fn a_change_all_past_a_cap_is_refused_whole() {
    let doc = drawing(3, "teh teh");
    assert!(refused(&doc, Caps { occurrences: 5, ..Caps::default() }).contains("more than 5 occurrences"));
    assert!(refused(&doc, Caps { shapes: 2, ..Caps::default() }).contains("more than 2 shapes"));
    assert!(refused(&doc, Caps { bytes: 10, ..Caps::default() }).contains("MiB of text"));
    let cases = Cases::new("the");
    let all = plan(&doc, &lang::fallback_language(), Caps::default(), &|p| matches(p, "teh", &cases, None), &mut []);
    assert!(all.is_ok_and(|(_, done)| done.occurrences == 6 && done.shapes == 3));
}

/// The words and the language runs of a paragraph are walked together: a run is looked at again for no word that lies past it.
#[test]
fn the_languages_of_words_are_read_in_one_walk_of_the_runs() {
    let spans: Vec<Span> = (0..1_000).map(|n| Span { range: n * 4..n * 4 + 4, language: Effective::None }).collect();
    let mut runs = Runs::of(&spans);
    for word in 0..1_000 {
        assert_eq!(runs.at(word * 4), Some(&Effective::None));
    }
    assert_eq!(runs.at(4_000), None);
    assert!(runs.looked <= 2 * spans.len(), "{} runs looked at", runs.looked);
}

#[test]
fn a_change_with_a_language_takes_the_words_of_the_runs_in_it() {
    let (english, french) = (lang::parse("en-US").unwrap(), lang::parse("fr-FR").unwrap());
    let span = |range, tag: &Tag| Span { range, language: Effective::Language(tag.clone()) };
    let text = shape_text::from_spans("teh teh teh teh", &[span(0..4, &english), span(4..8, &french), span(12..15, &english)]);
    let found = matches(&text.paragraphs[0], "teh", &Cases::new("the"), Some(&english));
    assert_eq!(found.iter().map(|(start, end, _)| (*start, *end)).collect::<Vec<_>>(), [(0, 3), (12, 15)]);
}
