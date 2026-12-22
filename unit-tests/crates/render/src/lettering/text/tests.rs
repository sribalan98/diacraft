use super::*;
use crate::cells::read::eval_ctx;
use diacraft_doc::Document;

fn build(parts: Vec<TextPart>, max_chars: usize) -> (Vec<Run>, Vec<usize>, bool) {
    let doc = Document::new_blank();
    let mut eval = eval_ctx();
    let cx = Cx::new(&doc, &mut eval);
    let text = Text { parts, ..Text::default() };
    let mut places = Vec::new();
    let (runs, _, cut) = build_runs(&cx, &SheetRef::Page(1), &text, None, &[], max_chars, Some(&mut places));
    (runs, places, cut)
}

#[test]
fn fragmented_text_builds_runs_only_for_the_visible_prefix() {
    let mut parts = vec![TextPart::Chars("é".into()), TextPart::Fld { ix: 0, text: "β".into() }, TextPart::Chars("🌲".into())];
    let (runs, places, cut) = build(parts.clone(), 3);
    assert_eq!(runs.iter().map(|r| r.text.as_str()).collect::<Vec<_>>(), ["é", "β", "🌲"]);
    assert_eq!(places, [0, 2, 3]);
    assert!(!cut);
    parts.extend([TextPart::Cp(7), TextPart::Chars("a".into()), TextPart::Chars("b".into())]);
    let (runs, _, cut) = build(parts, 3);
    assert_eq!(runs.len(), 3, "no empty runs for the parts beyond the limit");
    assert!(cut);
}

/// The sizes asked take their row's runs, the first entry of a row winning, as a scan of the list found it.
#[test]
fn a_size_asked_for_a_row_is_taken_by_its_runs_and_the_first_entry_of_a_row_wins() {
    let doc = Document::new_blank();
    let mut eval = eval_ctx();
    let cx = Cx::new(&doc, &mut eval);
    let parts = vec![TextPart::Chars("a".into()), TextPart::Cp(1), TextPart::Chars("b".into()), TextPart::Cp(2), TextPart::Chars("c".into())];
    let text = Text { parts, ..Text::default() };
    let size_of_runs = |sizes: &[(u32, f64)]| {
        let (runs, ..) = build_runs(&cx, &SheetRef::Page(1), &text, None, sizes, 100, None);
        runs.iter().map(|r| r.char.size).collect::<Vec<_>>()
    };
    let own = size_of_runs(&[]);
    assert_eq!(size_of_runs(&[(1, 0.5), (0, 0.25), (1, 0.75)]), [0.25, 0.5, own[2]]);
}

#[test]
fn markers_have_a_bound_even_when_they_add_no_characters() {
    let mut parts = vec![TextPart::Cp(0); 11];
    parts.push(TextPart::Chars("x".into()));
    let (runs, places, cut) = build(parts.clone(), 3);
    assert_eq!(runs.len(), 1);
    assert_eq!(places, [0, 1]);
    assert!(!cut);
    parts.insert(0, TextPart::Cp(0));
    let (runs, _, cut) = build(parts, 3);
    assert!(runs.is_empty(), "the thirteenth part is outside the inspection budget");
    assert!(cut, "the uninspected suffix cannot stand for a complete empty label");
}

#[test]
fn indentation_uses_input_room_without_adding_displayed_characters() {
    let indent = TextPart::Fld { ix: 0, text: "\n ".into() };
    let mut parts = vec![indent.clone(); 5];
    parts.push(TextPart::Chars("é".into()));
    let (runs, places, cut) = build(parts.clone(), 3);
    assert_eq!(runs.len(), 1);
    assert_eq!(places, [0, 1]);
    assert!(!cut);
    parts.insert(0, indent);
    let (runs, _, cut) = build(parts, 3);
    assert!(runs.is_empty(), "the six indents have spent the twelve input bytes");
    assert!(cut);
}

#[test]
fn editor_uses_the_empty_format_but_declines_an_incomplete_block() {
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
    let label = |parts, size| {
        let shape = ShapeBuilder::new(1).text_parts(parts).row_cell("Character", None, RowKey::Ix(1), "Size", size);
        DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build()
    };
    let mut renderer = crate::Renderer::new();
    let empty_height = |renderer: &mut crate::Renderer, size| {
        let empty = renderer.shape_text(&label(vec![TextPart::Cp(1)], size), 1, 1).unwrap();
        assert_eq!(empty.chars, [0]);
        assert_eq!(empty.laid.lines.len(), 1);
        empty.laid.lines[0].height
    };
    assert!(empty_height(&mut renderer, "0.5") > empty_height(&mut renderer, "0.1"));
    let beyond = label(vec![TextPart::Chars("x".repeat(MAX_BLOCK_CHARS + 1).into())], "0.1");
    let before = renderer.texts_laid_out();
    assert!(renderer.shape_text(&beyond, 1, 1).is_none());
    assert_eq!(renderer.texts_laid_out(), before);
}
