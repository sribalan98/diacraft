use std::path::Path;

use diacraft_odg::SaveNote;
use diacraft_testkit::sources::module_text;

use super::*;

/// The modules that give warnings, from `crates/`, each with the fewest files it holds: each phrase of the table is in a source of one of them.
const PRODUCERS: [(&str, usize); 9] = [
    ("vsdx/src/write", 20),
    ("odg/src/write", 60),
    ("engine/src/io/formats/odgfile", 8),
    ("engine/src/io/across", 8),
    ("engine/src/draw/data/fields", 1),
    ("engine/src/draw/comments", 1),
    ("engine/src/view", 1),
    ("engine/src/io/formats/nativefile", 3),
    ("engine/src/cmd/file", 8),
];

/// The sources of the module at `module` (a path under `crates/`), joined.
fn producer(module: &str, at_least: usize) -> String {
    module_text(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates").join(module), at_least)
}

#[test]
fn every_phrase_the_warnings_are_known_by_is_in_the_source_of_a_producer() {
    let producers: Vec<String> = PRODUCERS.iter().map(|(module, at_least)| producer(module, *at_least)).collect();
    for (phrases, class, _) in ROWS {
        for phrase in phrases {
            assert!(
                producers.iter().any(|source| source.contains(phrase)),
                "`{phrase}` ({class}) is in no warning of the producers: was one reworded?"
            );
        }
        assert!(
            phrases.iter().any(|phrase| phrase.contains(' ')),
            "{class}: a phrase with no space could be spelled by a part's label, which holds none"
        );
    }
}

#[test]
fn a_class_is_one_word_that_is_not_other_and_has_the_same_words_wherever_it_is_given() {
    let mut seen: std::collections::BTreeMap<&str, Words> = std::collections::BTreeMap::new();
    for (_, class, words) in ROWS {
        assert_ne!(class, OTHER);
        assert!(class.chars().all(|c| c.is_ascii_lowercase() || c == '_'), "{class}");
        if let Some(earlier) = seen.insert(class, words) {
            assert_eq!(earlier, words, "{class} is told in two ways");
        }
        if let Words::Fixed(text) = words {
            assert!(!text.is_empty() && text.contains(' '), "{class}");
        }
    }
    // Two rows may share a class only because one class has two sentences (the signatures).
    assert!(seen.len() >= ROWS.len() - 1);
}

/// A note of every variant of the `.odg` writer's notes, as a value.
fn every_note() -> Vec<SaveNote> {
    vec![
        SaveNote::SignatureStale,
        SaveNote::ShearDropped { page: 1, shape: 2 },
        SaveNote::RouteNotWritten { page: 1, shape: 2 },
        SaveNote::RouteDroppedForVersion { page: 1, shape: 2 },
        SaveNote::PathNotWritten { page: 1, shape: 2 },
        SaveNote::MetaNotUpdated,
        SaveNote::NewShapeUnwritten { page: 1, shape: 2, attributes: 3, elements: 4, data: true, foreign: true },
        SaveNote::OutlineApproximated { page: 1, shape: 2 },
        SaveNote::OutlinesOverBudget { shapes: 3 },
        SaveNote::MemberPlacesNotRecorded,
        SaveNote::DuplicateIds { page: 1, shapes: vec![2, 3], count: 4 },
        SaveNote::FieldWritten { page: 1, shape: 2, element: "date" },
        SaveNote::GroupFrameNotKept { page: 1, shape: 2, glued: vec![3], glued_total: 2 },
        SaveNote::LineGroups { page: 1, groups: 2, glued: 3 },
        SaveNote::ObjectWords { page: 1, shape: 2 },
        SaveNote::GlueByData { page: 1, rows: 2 },
        SaveNote::GlueLeftOut { page: 1, rows: 1 },
        SaveNote::DocumentDataUnwritten { definitions: 1, layers: 2, styles: 3, containers: 4 },
        SaveNote::FieldAsText { page: 1, shape: 2, fields: 3 },
        SaveNote::TextElementsNotWritten { page: 1, shape: 2, elements: 3 },
        SaveNote::TextMarkupUnbound { page: 1, shape: 2, elements: 3 },
        SaveNote::StyleAttributesNotWritten { attributes: 3 },
        SaveNote::Carried { classes: vec!["shape data"], document_level: true, macros: true, objects: true },
        SaveNote::MacroProjectLeftOut { parts: 3 },
    ]
}

#[test]
fn every_note_of_the_odg_writer_has_a_class_of_its_own_and_is_told_in_its_own_words() {
    let mut classes = std::collections::BTreeSet::new();
    for note in every_note() {
        let text = note.to_string();
        let said = told(&text);
        assert_ne!(said.class, OTHER, "{text}");
        assert_eq!(said.class, note.class(), "{text}: the class is the writer's own word for the note");
        assert_eq!(said.words, text, "{text}: a note's sentence holds words and numbers only, and is told as it is");
        assert!(classes.insert(said.class), "{}: a class for two notes", said.class);
    }
    // The route of a connector the file holds no path of is the one note that shares its class with another, the route the file has its own path for.
    let no_path = SaveNote::RouteNotWrittenNoPath { page: 1, shape: 2 };
    let text = no_path.to_string();
    let said = told(&text);
    assert_eq!((said.class, &*said.words), (no_path.class(), text.as_str()));
}

#[test]
fn every_class_word_the_odg_writer_gives_its_notes_is_a_class_here() {
    // The writer's own `class()` is an exhaustive `match`, so a variant added there has a word; this holds that each word of it is a row of the table, whether or not a test here made a sample.
    let source = producer("odg/src/write", 60);
    let notes = source.find("impl SaveNote {").expect("the writer's notes");
    let start = notes + source[notes..].find("pub fn class(&self) -> &'static str").expect("the writer's `class`");
    let body = &source[start..source[start..].find("\n    }\n}").map_or(source.len(), |end| start + end)];
    let words: Vec<&str> = body.split("=> \"").skip(1).filter_map(|part| part.split('"').next()).collect();
    assert!(words.len() >= 18, "{words:?}");
    for word in words {
        assert!(
            ROWS.iter().any(|(_, class, _)| *class == word),
            "`{word}` is a note of the `.odg` writer and no row of the table gives it that class"
        );
    }
}

#[test]
fn the_engine_s_own_sentences_are_classified_and_a_sentence_that_no_row_knows_is_other_and_tells_nothing_of_it() {
    for (text, class) in [
        (
            "text formatting (the character and paragraph settings a style sheet gives the text) of 13 new shapes were not written to the file, which will be missing when it is opened again (the first is shape 1 on page 1): the .odg save has no attribute for it yet",
            "text_format_not_written",
        ),
        (
            "the link to the Theme style (the file says one parent) of 2 new shapes were not written to the file, which will be missing when it is opened again (the first is shape 1 on page 1): the .odg save has no attribute for it yet",
            "theme_link_not_written",
        ),
        (
            "13 shapes of the drawing follow the style sheets of the drawing: the .odg holds their own values and not the links, so they follow no style sheet when the file is opened again",
            "style_links_not_written",
        ),
        (
            "1 page of the drawing has no width or no height, which a page of an .odg file has: it is written on US Letter paper, 8.5 by 11 inches",
            "page_size_given",
        ),
        (
            "2 pages of the drawing name a background page that the drawing does not have: an .odg file has no place for such a name, so it is left out, and nothing is drawn behind them, as before",
            "background_page_missing",
        ),
        (
            "the drawing has no page that is not a background page, and an .odg file has one at least: the file holds one page more, Page-2, with nothing on it but the background page it shows",
            "page_added",
        ),
        ("2 embedded objects were left out of the file, as asked: each shape stays as the picture it showed", "objects_left_out"),
        (
            "the stencils open now were not recorded in the file: the file holds DiaCraft data of a version this build does not read, which it keeps as it is",
            "stencils_not_recorded",
        ),
    ] {
        assert_eq!(warning_class(text), class, "{text}");
        assert_eq!(told(text).words, text);
    }
    let secret = "Secret(story)~ was left out, and nobody knows why";
    let said = told(secret);
    assert_eq!((said.class, said.words.contains("Secret")), (OTHER, false), "{said:?}");
    assert_eq!(warning_class(""), OTHER);
    // A fixed sentence holds nothing of the warning, whatever the warning names.
    let named = told("/a~/b~ was kept as it was: it is not usable XML (syntax) Secret");
    assert_eq!((named.class, named.words.contains("Secret")), ("property_part_kept", false));
}

#[test]
fn a_long_sentence_is_cut_at_the_most_words_and_never_panics() {
    let long = format!("2 fields of shape 1 on page 0 have no element in an .odg that is read back as a field {}", "é".repeat(5_000));
    let said = told(&long);
    assert_eq!(said.class, "field_as_text");
    assert!(said.words.chars().count() <= MOST_WORDS + 3, "{}", said.words.chars().count());
}
#[test]
fn a_warning_of_the_vsdx_writer_is_told_by_its_class_whatever_part_it_names() {
    // The writer's warnings as it words them, with the labels it gives parts (`part_label`: structure by its name, anything else by its role).
    for (warning, class) in [
        (
            "saved as a stencil: the 2 pages with shapes stay in the file, but a stencil offers its masters to other drawings, not its pages",
            "stencil_keeps_pages",
        ),
        ("the stencil has no masters, so it offers no shapes to other drawings", "stencil_without_masters"),
        (
            "the macro project was left out of the new file, because a drawing cannot hold one: 2 parts removed (2 named by their owner)",
            "macro_project_dropped",
        ),
        (
            "the macro project was left out of the new file, because a drawing cannot hold one: 3 parts removed (/macros/project.bin and 2 more)",
            "macro_project_dropped",
        ),
        ("a data set holds a character a file cannot hold, which was written as a space", "data_set_character_replaced"),
        ("a Link Data rule that compares with the shape's name is not saved: the file has no place for it", "data_link_rule_not_saved"),
        ("the file was digitally signed, and the signature no longer holds", "signature_no_longer_holds"),
        ("2 digital signature(s) in this file no longer match it.", "signature_no_longer_holds"),
        ("the list of page names in docProps/app.xml was not found, and is left as it was", "page_name_list_not_found"),
        ("a property part was kept as it was: it is not usable XML (syntax)", "property_part_kept"),
        ("/docProps/app.xml was kept as it was: its root is not the one a property part has", "property_part_kept"),
        ("3 parts had no content type and were given application/octet-stream", "parts_without_content_type"),
        (
            "the window's settings (grid, rulers, guides, connection points) were not saved: the file's windows part is not XML",
            "window_settings_not_saved",
        ),
        ("a relationship of the package could not be given an id", "relationship_without_id"),
        ("a held part was left out: another part has its name, which differs from it at most in case", "held_part_left_out"),
        (
            "1 shape of the page \"Plan\" was saved without its embedded object: more than one object fits it, and the drawing does not say which is the right one",
            "object_unclear",
        ),
        (
            "2 shapes of the master \"Desk\" were saved without their embedded objects: more than one object fits each of them, and the drawing does not say which is the right one",
            "object_unclear",
        ),
    ] {
        assert_eq!(warning_class(warning), class, "{warning}");
    }
    // A text that is none of them, or that is a name only, or that holds the words of the table cut by a name, is `other`, and tells nothing.
    for text in ["", "Secret(story)~", "/a~/b~cd was left out", "saved as a", "a stencil parts had", "someone's words: was kept"] {
        assert_eq!(warning_class(text), OTHER, "{text}");
    }
}

#[test]
fn a_warning_that_names_a_page_is_told_by_its_class_and_without_the_name_whatever_the_name_spells() {
    for name in ["Secret plan", "was sheared or scaled by its transform", "left out of the file, as asked", "the stencil has no masters"] {
        let warning = format!(
            "1 shape of the page \"{name}\" was saved without its embedded object: more than one object fits it, and the drawing does not say which is the right one"
        );
        let said = told(&warning);
        assert_eq!((said.class, said.words.contains(name)), ("object_unclear", false), "{said:?}");
    }
}
