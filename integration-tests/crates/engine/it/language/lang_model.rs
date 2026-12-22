//! The language of a run, of a shape and of a drawing, as commands.
//!
//! **Every file is made by code**: a VSDX package by the testkit's builder, the shapes' XML written by hand from the specifications.

use diacraft_doc::{Document, Shape, TextPart};
use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape_with};
use serde_json::{Value, json};

use crate::run;
use crate::stencil::store::stencil_open::box_cells;
use crate::support::native_common::Dir;

/// A core part and a document sheet that say the drawing is in German (Germany).
const GERMAN_CORE: &str = concat!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\" ",
    "xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:dcterms=\"http://purl.org/dc/terms/\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">",
    "<dc:language>de-DE</dc:language></cp:coreProperties>"
);
const PAGE_SHEET: &str = r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#;

/// A shape of one box with `sections` beside its cells and `text` inside its `Text`.
fn shape(id: u32, sections: &str, text: &str) -> String {
    let text = if text.is_empty() { String::new() } else { format!("<Text>{text}</Text>") };
    shape_with(id, r#" Type="Shape""#, &format!("{}{sections}{text}", box_cells(2.0, 1.0)))
}

/// A `Character` section of rows that each hold a language.
fn languages(tags: &[&str]) -> String {
    let rows: String = tags.iter().enumerate().map(|(ix, tag)| format!(r#"<Row IX="{ix}"><Cell N="LangID" V="{tag}"/></Row>"#)).collect();
    format!(r#"<Section N="Character">{rows}</Section>"#)
}

/// A session on a new VSDX drawing with these shapes on its page, and the folder that holds the file.
fn opened(shapes: &str) -> (Session, Dir) {
    open(VsdxBuilder::new().page(PageSpec::new(1, "Page-1").sheet(PAGE_SHEET).shapes(shapes)).build())
}

/// [`opened`], of a drawing whose language is German (Germany).
fn opened_german(shapes: &str) -> (Session, Dir) {
    open(
        VsdxBuilder::new()
            .core(GERMAN_CORE)
            .document_sheet(r#"<Cell N="DocLangID" V="de-DE"/>"#)
            .page(PageSpec::new(1, "Page-1").sheet(PAGE_SHEET).shapes(shapes))
            .build(),
    )
}

fn open(bytes: Vec<u8>) -> (Session, Dir) {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.write("a.vsdx", &bytes) }));
    (s, dir)
}

fn doc(s: &Session) -> &Document {
    s.document().unwrap()
}

fn nth_shape(doc: &Document, n: usize) -> &Shape {
    doc.pages.get(0).unwrap().shapes.get(n).unwrap()
}

/// The text of a shape as its runs: the characters and the `Character` row each is in.
fn runs(shape: &Shape) -> Vec<(String, u32)> {
    let (mut out, mut row) = (Vec::new(), 0);
    for part in shape.text.iter().flat_map(|t| t.parts.iter()) {
        match part {
            TextPart::Cp(ix) => row = *ix,
            TextPart::Chars(c) => out.push((c.to_string(), row)),
            _ => {}
        }
    }
    out
}

/// What the shape's own `Character` row `ix` holds in the cell `name`.
fn local(shape: &Shape, ix: u32, name: &str) -> Option<String> {
    let section = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Character")?;
    let row = section.rows.iter().find(|r| r.ix == Some(ix))?;
    row.cells.get(name)?.value.as_ref().map(|v| v.text().to_owned())
}

/// What the shape's own cell `name` holds.
fn direct(shape: &Shape, name: &str) -> Option<String> {
    shape.sheet.cell(name)?.value.as_ref().map(|v| v.text().to_owned())
}

fn steps(s: &Session) -> usize {
    s.history().unwrap().undo_len()
}

fn refused(s: &mut Session, id: &str, params: Value) -> String {
    s.execute(id, &params).err().unwrap_or_else(|| panic!("{id} {params} was not refused")).to_string()
}

/// The selection is split out of its run, each new row keeps the other cells of the row it came from, and it is one undo step.
#[test]
fn setting_the_language_of_a_selection_splits_the_run_and_keeps_the_other_cells() {
    let rows =
        r##"<Section N="Character"><Row IX="0"><Cell N="LangID" V="en-US"/><Cell N="Size" V="0.2"/><Cell N="Color" V="#112233"/></Row></Section>"##;
    let (mut s, _dir) = opened(&shape(5, rows, r#"<cp IX="0"/>one two three"#));
    let before = steps(&s);
    let out = run(&mut s, "text.format", json!({ "ids": [5], "start": 4, "end": 7, "language": "de-de" }));
    assert_eq!(out["formatted"], 1);
    assert_eq!(steps(&s), before + 1, "one undo step");
    let shape = nth_shape(doc(&s), 0);
    let split = runs(shape);
    assert_eq!(split.iter().map(|(text, _)| text.as_str()).collect::<Vec<_>>(), ["one ", "two", " three"]);
    let tags: Vec<Option<String>> = split.iter().map(|(_, row)| local(shape, *row, "LangID")).collect();
    assert_eq!(tags, [Some("en-US".to_owned()), Some("de-DE".to_owned()), Some("en-US".to_owned())]);
    for (_, row) in &split {
        assert_eq!(local(shape, *row, "Size").as_deref(), Some("0.2"), "row {row}");
        assert_eq!(local(shape, *row, "Color").as_deref(), Some("#112233"), "row {row}");
    }
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(runs(nth_shape(doc(&s), 0)).len(), 1);
}

/// Do not check spelling writes `NoProofing` on each shape as a cell of its own and changes no language.
#[test]
fn do_not_check_spelling_writes_each_shapes_cell_and_no_language() {
    let shapes = format!("{}{}", shape(5, &languages(&["en-US"]), r#"<cp IX="0"/>a"#), shape(6, &languages(&["en-US"]), r#"<cp IX="0"/>b"#));
    let (mut s, _dir) = opened(&shapes);
    let before = steps(&s);
    run(&mut s, "text.format", json!({ "ids": [5, 6], "no_proofing": true }));
    assert_eq!(steps(&s), before + 1, "one undo step");
    for n in 0..2 {
        let shape = nth_shape(doc(&s), n);
        assert_eq!(direct(shape, "NoProofing").as_deref(), Some("1"), "shape {n}");
        assert_eq!(local(shape, 0, "LangID").as_deref(), Some("en-US"), "shape {n}: the language is not changed");
    }
    assert_eq!(run(&mut s, "language.at", json!({ "ids": [5, 6] }))["no_proofing"], true);
    run(&mut s, "text.format", json!({ "ids": [5, 6], "no_proofing": true }));
    assert_eq!(steps(&s), before + 1, "a call that changes nothing is no undo step");
    run(&mut s, "text.format", json!({ "ids": [6], "no_proofing": false }));
    assert_eq!(direct(nth_shape(doc(&s), 1), "NoProofing").as_deref(), Some("0"));
    assert_eq!(run(&mut s, "language.at", json!({ "ids": [5, 6] }))["no_proofing"], "mixed");
    assert_eq!(run(&mut s, "language.at", json!({ "ids": [6] }))["no_proofing"], false);
}

/// The language and Do not check spelling of one dialog's OK are one undo step.
#[test]
fn a_language_and_no_proofing_in_one_call_are_one_undo_step() {
    let (mut s, _dir) = opened(&shape(5, &languages(&["en-US"]), r#"<cp IX="0"/>a"#));
    let before = steps(&s);
    run(&mut s, "text.format", json!({ "ids": [5], "language": "fr-FR", "no_proofing": true }));
    assert_eq!(steps(&s), before + 1);
    let shape = nth_shape(doc(&s), 0);
    assert_eq!((local(shape, 0, "LangID").as_deref(), direct(shape, "NoProofing").as_deref()), (Some("fr-FR"), Some("1")));
}

/// A whole shape writes every run's row, and a row a master gives becomes the shape's own.
#[test]
fn every_run_of_a_shape_takes_the_language_and_rows_a_master_gives_become_the_shapes_own() {
    let master_shape = shape(1, &languages(&["en-US", "fr-FR"]), r#"<cp IX="0"/>ab<cp IX="1"/>cd"#);
    let instance = shape_with(5, r#" Type="Shape" Master="2""#, &box_cells(2.0, 1.0));
    let (mut s, _dir) = open(
        VsdxBuilder::new()
            .master(MasterSpec::new(2, "Two").shapes(&master_shape))
            .page(PageSpec::new(1, "Page-1").sheet(PAGE_SHEET).shapes(&instance))
            .build(),
    );
    assert!(nth_shape(doc(&s), 0).sheet.sections.iter().all(|section| section.name.as_str() != "Character"), "the instance holds no row of its own");
    run(&mut s, "text.format", json!({ "ids": [5], "language": "de-DE" }));
    let shape = nth_shape(doc(&s), 0);
    assert_eq!(local(shape, 0, "LangID").as_deref(), Some("de-DE"));
    assert_eq!(local(shape, 1, "LangID").as_deref(), Some("de-DE"));
    let master = doc(&s).masters.get(0).unwrap().shapes.get(0).unwrap();
    assert_eq!(local(master, 1, "LangID").as_deref(), Some("fr-FR"), "the master is not changed");
}

/// A shape with no text is given the language on row 0, so that text typed into it is in it.
#[test]
fn a_shape_with_no_text_takes_the_language_on_row_0_and_typed_text_is_in_it() {
    let (mut s, _dir) = opened(&shape(5, "", ""));
    run(&mut s, "text.format", json!({ "ids": [5], "language": "fr-fr" }));
    assert_eq!(local(nth_shape(doc(&s), 0), 0, "LangID").as_deref(), Some("fr-FR"));
    run(&mut s, "shape.set_text", json!({ "id": 5, "text": "bonjour" }));
    assert_eq!(run(&mut s, "language.at", json!({ "ids": [5] }))["language"], "fr-FR");
}

/// A program may write no language on runs; a language that is no tag is refused in words.
#[test]
fn a_program_may_write_no_language_and_a_word_that_is_no_tag_is_refused() {
    let (mut s, _dir) = opened(&shape(5, &languages(&["en-US"]), r#"<cp IX="0"/>a"#));
    run(&mut s, "text.format", json!({ "ids": [5], "language": "x-none" }));
    assert_eq!(local(nth_shape(doc(&s), 0), 0, "LangID").as_deref(), Some("x-none"));
    let at = run(&mut s, "language.at", json!({ "ids": [5] }));
    assert_eq!((at["language"].clone(), at["name"].clone()), (json!("x-none"), Value::Null));
    let why = refused(&mut s, "text.format", json!({ "ids": [5], "language": "not a tag" }));
    assert!(why.contains("`language` must be a language tag"), "{why}");
}

/// The language cells of a new drawing: `DocLangID`, the core language, and the root style's shape and `Character` `LangID`.
fn new_drawing_languages(doc: &Document) -> [Option<String>; 4] {
    let doc_lang_id = doc.sheet.cell("DocLangID").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned());
    let root = doc.styles.iter().find(|s| s.id == 0).unwrap();
    let shape_cell = root.sheet.cell("LangID").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned());
    let run = root
        .sheet
        .sections
        .iter()
        .find(|s| s.name.as_str() == "Character")
        .and_then(|s| s.rows.iter().find(|r| r.ix == Some(0)))
        .and_then(|r| r.cells.get("LangID"))
        .and_then(|c| c.value.as_ref())
        .map(|v| v.text().to_owned());
    [doc_lang_id, doc.props.language.as_deref().map(str::to_owned), shape_cell, run]
}

/// A new drawing takes the preferred editing language, a template of DiaCraft's too, and a session with none takes en-US.
#[test]
fn a_new_drawing_takes_the_preferred_editing_language() {
    let mut s = Session::isolated();
    s.set_editing_languages(&["".to_owned(), "x-none".to_owned(), "not a tag".to_owned(), "fr-fr".to_owned(), "en-GB".to_owned()]);
    assert_eq!(s.preferred_language().map(|tag| tag.as_str()), Some("fr-FR"), "what says no language or is no tag is left out");
    let expected = |tag: &str| [(); 4].map(|()| Some(tag.to_owned()));
    run(&mut s, "file.new", json!({}));
    assert_eq!(new_drawing_languages(doc(&s)), expected("fr-FR"), "the blank drawing");
    run(&mut s, "file.new", json!({ "template": "basic_diagram" }));
    assert_eq!(new_drawing_languages(doc(&s)), expected("fr-FR"), "a built-in template");
    let mut none = Session::isolated();
    run(&mut none, "file.new", json!({}));
    assert_eq!(new_drawing_languages(doc(&none)), expected("en-US"), "a session with no editing language");
}

/// A template that states a language keeps it, whatever the person prefers.
#[test]
fn a_template_that_states_a_language_keeps_it() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    run(&mut s, "document.language", json!({ "language": "de-DE" }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("t.vstx") }));
    let mut other = Session::isolated();
    other.set_editing_languages(&["fr-FR".to_owned()]);
    run(&mut other, "file.new", json!({ "template": dir.path("t.vstx") }));
    assert_eq!(new_drawing_languages(doc(&other))[..2], [Some("de-DE".to_owned()), Some("de-DE".to_owned())]);
}

/// The drawing's language is changed in both places, no run and no style is rewritten, and it is one undo step.
#[test]
fn changing_the_drawings_language_writes_both_places_and_rewrites_nothing_else() {
    let (mut s, _dir) = opened_german(&shape(5, &languages(&["en-US"]), r#"<cp IX="0"/>a"#));
    let before = doc(&s).clone();
    let undo = steps(&s);
    let out = run(&mut s, "document.language", json!({ "language": "nl-nl" }));
    assert_eq!((out["language"].clone(), out["core"].clone(), out["name"].clone()), (json!("nl-NL"), json!("nl-NL"), json!("Dutch (Netherlands)")));
    assert_eq!(new_drawing_languages(doc(&s))[..2], [Some("nl-NL".to_owned()), Some("nl-NL".to_owned())]);
    assert!(doc(&s).styles == before.styles, "no style is rewritten");
    assert!(doc(&s).pages == before.pages, "no run is rewritten");
    assert_eq!(steps(&s), undo + 1);
    run(&mut s, "document.language", json!({ "language": "nl-NL" }));
    assert_eq!(steps(&s), undo + 1, "the language it is in already is no undo step");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(new_drawing_languages(doc(&s))[..2], [Some("de-DE".to_owned()), Some("de-DE".to_owned())]);
}

/// Each refusal says what is wrong.
#[test]
fn the_language_commands_refuse_in_words() {
    let mut s = Session::isolated();
    let why = refused(&mut s, "document.language", json!({ "language": "fr-FR" }));
    assert!(why.contains("no document open"), "{why}");
    run(&mut s, "file.new", json!({}));
    for (params, words) in [
        (json!({}), "missing `language`"),
        (json!({ "language": "x-none" }), "not in no language"),
        (json!({ "language": "zxx" }), "not in no language"),
        (json!({ "language": "en_US" }), "`language` must be a language tag"),
    ] {
        let why = refused(&mut s, "document.language", params.clone());
        assert!(why.contains(words), "{params}: {why}");
    }
    for (params, words) in [(json!({ "start": 0, "end": 1 }), "name it in `ids`"), (json!({ "ids": [] }), "between 1 and")] {
        let why = refused(&mut s, "language.at", params.clone());
        assert!(why.contains(words), "{params}: {why}");
    }
    let why = refused(&mut s, "language.list", json!({ "filter": "a".repeat(257) }));
    assert!(why.contains("at most 256"), "{why}");
}

/// `language.list` puts the editing languages first, in the person's order, and holds the drawing's own tags.
#[test]
fn language_list_puts_the_editing_languages_first_and_holds_the_drawings_own() {
    let (mut s, _dir) = opened(&shape(5, &languages(&["en-FI", "tlh"]), r#"<cp IX="0"/>a<cp IX="1"/>b"#));
    s.set_editing_languages(&["de-CH".to_owned(), "en-GB".to_owned()]);
    let out = run(&mut s, "language.list", json!({}));
    assert_eq!(out["preferred"], "de-CH");
    let list = out["languages"].as_array().unwrap();
    let tag = |n: usize| list[n]["tag"].as_str().unwrap();
    assert_eq!((tag(0), tag(1)), ("de-CH", "en-GB"));
    assert_eq!((list[0]["editing"].clone(), list[2]["editing"].clone()), (json!(true), json!(false)));
    assert!(list.len() > 400, "every language of the table: {}", list.len());
    let entry = |wanted: &str| list.iter().find(|e| e["tag"] == wanted).unwrap_or_else(|| panic!("{wanted} is not listed"));
    assert_eq!(entry("en-FI")["in_document"], true, "a tag of the drawing the table does not list");
    assert_eq!(entry("tlh")["in_document"], true);
    assert_eq!(entry("fr-FR")["in_document"], false);

    let own = run(&mut s, "language.list", json!({ "in_document": true }));
    let own: Vec<&str> = own["languages"].as_array().unwrap().iter().filter_map(|e| e["tag"].as_str()).collect();
    assert!(own.contains(&"en-FI") && own.contains(&"tlh") && !own.contains(&"fr-FR"), "{own:?}");

    let swiss = run(&mut s, "language.list", json!({ "filter": "SWITZERLAND" }));
    assert!(swiss["languages"].as_array().unwrap().iter().any(|e| e["tag"] == "de-CH"));
    let by_tag = run(&mut s, "language.list", json!({ "filter": "en-gb" }));
    assert_eq!(by_tag["languages"][0]["tag"], "en-GB");
}

/// The query of the caret, the selection, the shapes and the drawing.
#[test]
fn language_at_names_the_caret_the_selection_the_shapes_and_the_drawing() {
    let shapes = format!(
        "{}{}",
        shape(5, &languages(&["en-US", "de-DE"]), r#"<cp IX="0"/>abc<cp IX="1"/>def"#),
        shape(6, &languages(&["en-US"]), r#"<cp IX="0"/>x"#)
    );
    let (mut s, _dir) = opened_german(&shapes);
    let at = |s: &mut Session, params: Value| run(s, "language.at", params);
    let drawing = at(&mut s, json!({}));
    assert_eq!((drawing["scope"].clone(), drawing["language"].clone()), (json!("drawing"), json!("de-DE")));
    assert_eq!((drawing["name"].clone(), drawing["no_proofing"].clone()), (json!("German (Germany)"), Value::Null));

    let caret = at(&mut s, json!({ "ids": [5], "start": 3, "end": 3 }));
    assert_eq!((caret["scope"].clone(), caret["language"].clone()), (json!("caret"), json!("en-US")), "the run before the point");
    assert_eq!(caret["name"], "English (United States)");

    let range = at(&mut s, json!({ "ids": [5], "start": 3, "end": 6 }));
    assert_eq!((range["scope"].clone(), range["language"].clone()), (json!("range"), json!("de-DE")));
    assert_eq!(range["document"]["language"], "de-DE");

    let both = at(&mut s, json!({ "ids": [5], "start": 0, "end": 6 }));
    assert_eq!((both["language"].clone(), both["name"].clone(), both["mixed"].clone()), (json!("mixed"), Value::Null, json!(true)));
    assert_eq!(both["first"]["language"], "en-US");

    let shapes = at(&mut s, json!({ "ids": [5, 6] }));
    assert_eq!((shapes["scope"].clone(), shapes["language"].clone()), (json!("shapes"), json!("mixed")));
    assert_eq!(at(&mut s, json!({ "ids": [6] }))["language"], "en-US");

    let why = refused(&mut s, "language.at", json!({ "ids": [5], "start": 0, "end": 99 }));
    assert!(why.contains("the range 0 to 99"), "{why}");
    let why = refused(&mut s, "language.at", json!({ "ids": [5, 6], "start": 0, "end": 1 }));
    assert!(why.contains("name one shape"), "{why}");
}

/// The kinds come from the text's scripts and from the cells away from their default.
#[test]
fn language_kinds_reads_the_text_and_the_cells() {
    let kinds = |shapes: &str| {
        let (mut s, _dir) = opened(shapes);
        run(&mut s, "language.kinds", json!({}))
    };
    let of = |asian: bool, complex: bool, rtl: bool| json!({ "asian": asian, "complex": complex, "rtl": rtl });
    assert_eq!(kinds(&shape(5, "", "plain words 123")), of(false, false, false));
    assert_eq!(kinds(&shape(5, "", "\u{65E5}\u{672C}")), of(true, false, false), "Japanese");
    assert_eq!(kinds(&shape(5, "", "\u{05D0}\u{05D1}")), of(false, true, true), "Hebrew");
    assert_eq!(kinds(&shape(5, "", "\u{0E01}\u{0E02}")), of(false, true, false), "Thai is complex and left to right");
    let flags = r#"<Section N="Paragraph"><Row IX="0"><Cell N="Flags" V="1"/></Row></Section>"#;
    assert_eq!(kinds(&shape(5, flags, "a")), of(false, false, true), "a right-to-left paragraph");
    assert_eq!(kinds(&shape(5, r#"<Cell N="TextDirection" V="1"/>"#, "a")), of(true, false, false), "vertical text");
    let face = |cells: &str| format!(r#"<Section N="Character"><Row IX="0">{cells}</Row></Section>"#);
    assert_eq!(kinds(&shape(5, &face(r#"<Cell N="AsianFont" V="MS Gothic"/>"#), "a")), of(true, false, false));
    assert_eq!(kinds(&shape(5, &face(r#"<Cell N="ComplexScriptFont" V="Arial"/>"#), "a")), of(false, true, false));
    let theme = face(r#"<Cell N="ComplexScriptFont" V="Arial" F="THEMEVAL()"/><Cell N="AsianFont" V="0"/>"#);
    assert_eq!(kinds(&shape(5, &theme, "a")), of(false, false, false), "the theme's face and no face are the default");
}

/// The kinds are read again after an edit, and a reading past the budget of characters says it was cut.
#[test]
fn the_kinds_follow_the_drawing_and_a_reading_past_the_budget_says_so() {
    let (mut s, _dir) = opened(&shape(5, "", "plain"));
    assert_eq!(run(&mut s, "language.kinds", json!({}))["rtl"], false);
    run(&mut s, "shape.set_text", json!({ "id": 5, "text": "\u{05D0}" }));
    assert_eq!(run(&mut s, "language.kinds", json!({}))["rtl"], true, "read again after the edit");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(run(&mut s, "language.kinds", json!({}))["rtl"], false, "and after the undo");

    let long = format!("{}\u{05D0}", "a".repeat(1_000_000));
    let (mut s, _dir) = opened(&shape(5, "", &long));
    let kinds = run(&mut s, "language.kinds", json!({}));
    assert_eq!((kinds["rtl"].clone(), kinds["cut"].clone()), (json!(false), json!(true)), "the letter past the budget is not read");
}

/// A language set by command is in the file in all three formats, and `NoProofing` with it. A run with no language of its own reads the root style's, which changing the drawing's
/// language leaves alone, in the `.odg` too.
#[test]
fn a_language_set_by_command_is_in_vsdx_odg_and_diacraft_when_opened_again() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    s.set_editing_languages(&["fr-FR".to_owned()]);
    run(&mut s, "file.new", json!({}));
    let one = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 3.0, "y": 3.0 }))["id"].as_u64().unwrap();
    let two = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 3.0, "y": 6.0 }))["id"].as_u64().unwrap();
    run(&mut s, "shape.set_text", json!({ "id": one, "text": "abc def" }));
    run(&mut s, "shape.set_text", json!({ "id": two, "text": "ghi" }));
    run(&mut s, "text.format", json!({ "ids": [one], "start": 0, "end": 3, "language": "de-DE" }));
    run(&mut s, "text.format", json!({ "ids": [one], "no_proofing": true }));
    run(&mut s, "document.language", json!({ "language": "nl-NL" }));
    for name in ["a.vsdx", "a.odg", "a.diacraft"] {
        run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": dir.path(name) }));
        assert_eq!(new_drawing_languages(doc(&back))[..2], [Some("nl-NL".to_owned()), Some("nl-NL".to_owned())], "{name}: the drawing's language");
        let (first, second) = (nth_shape(doc(&back), 0).id, nth_shape(doc(&back), 1).id);
        let at = |back: &mut Session, params: Value| run(back, "language.at", params);
        assert_eq!(at(&mut back, json!({ "ids": [first], "start": 0, "end": 3 }))["language"], "de-DE", "{name}: the run set");
        assert_eq!(at(&mut back, json!({ "ids": [first], "start": 4, "end": 7 }))["language"], "fr-FR", "{name}: the run beside it");
        assert_eq!(at(&mut back, json!({ "ids": [second] }))["language"], "fr-FR", "{name}: a run with no language of its own");
        assert_eq!(at(&mut back, json!({ "ids": [first] }))["no_proofing"], true, "{name}: do not check spelling");
        assert_eq!(at(&mut back, json!({ "ids": [second] }))["no_proofing"], false, "{name}");
    }
}
