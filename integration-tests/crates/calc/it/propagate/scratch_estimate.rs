//! What a commit of a page holds in its memo is found from the page's formulas before the commit is made, and is not over what the commit holds.

use diacraft_calc::rules::{CHARACTER_ROW_MEMO_ENTRIES, KEY_BYTES, MEASURE_MEMO_ENTRIES, MEMO_ENTRY_BYTES, PARAGRAPH_ROW_MEMO_ENTRIES};
use diacraft_calc::{Budget, EvalOptions, Scope, commit_in, commit_scratch_estimate};
use diacraft_doc::{Cell, CellAddr, Document, RowKey, TextPart, Value as DocValue};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

const ENTRY: u64 = KEY_BYTES + MEMO_ENTRY_BYTES;

fn user(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

fn formula(source: &str, shown: &str) -> Cell {
    Cell::with_formula(source, Some(DocValue::from_text(shown)))
}

/// A page of `shapes` shapes that hold `each` formula cells of `source` and one constant.
fn page_of(shapes: u32, each: u32, source: &str) -> Document {
    let mut page = PageBuilder::new();
    for id in 1..=shapes {
        let mut shape = ShapeBuilder::new(id).set(user("Constant"), Cell::constant(DocValue::from_text("1")));
        for k in 0..each {
            shape = shape.set(user(&format!("F{k}")), formula(source, "2"));
        }
        page = page.shape(shape);
    }
    DocBuilder::new().page(1, page).build()
}

#[test]
fn a_page_is_an_entry_for_each_formula_cell_and_a_page_that_is_not_there_is_nothing() {
    // What a page holds with no formula of the test's own: what the builders put in it, if they put anything.
    let none = commit_scratch_estimate(&page_of(7, 0, "1+1"), Scope::Page(1));
    let doc = page_of(7, 5, "1+1");
    assert_eq!(commit_scratch_estimate(&doc, Scope::Page(1)) - none, 7 * 5 * ENTRY, "a constant holds no formula and is no entry");
    assert_eq!(commit_scratch_estimate(&doc, Scope::Page(2)), 0, "a page that is not there is nothing");
    assert_eq!(commit_scratch_estimate(&Document::empty(), Scope::Page(1)), 0);
}

#[test]
fn a_text_measure_holds_the_cells_of_its_formats_too_in_any_case() {
    let none = commit_scratch_estimate(&page_of(2, 0, "1+1"), Scope::Page(1));
    for source in ["TEXTWIDTH(TheText)", "textheight(TheText,1)", "MAX(Width,TextWidth(TheText))"] {
        // One formula that measures: its own cell, and the cells of the formats it reads.
        let doc = page_of(2, 1, source);
        assert_eq!(commit_scratch_estimate(&doc, Scope::Page(1)) - none, 2 * (1 + MEASURE_MEMO_ENTRIES) * ENTRY, "{source}");
    }
}

/// The formats of a text are cells of the shape's sheet, and the memo holds a cell once: three formulas of one shape that measure its text read the
/// same cells, and the estimate holds them once (held for each formula, they would be over what the commit holds for a master's shape that measures
/// its text in three cells).
#[test]
fn the_formats_of_a_text_are_held_once_however_many_formulas_measure_it() {
    let none = commit_scratch_estimate(&page_of(2, 0, "1+1"), Scope::Page(1));
    let doc = page_of(2, 3, "TEXTWIDTH(TheText)");
    assert_eq!(commit_scratch_estimate(&doc, Scope::Page(1)) - none, 2 * (3 + MEASURE_MEMO_ENTRIES) * ENTRY);
}

/// A page of `shapes` shapes, each with a text of `runs` runs, a `Character` row for each, in `paragraphs` paragraphs, a `Paragraph` row for each, and one cell that measures it.
fn text_page(shapes: u32, runs: u32, paragraphs: u32) -> Document {
    let mut page = PageBuilder::new();
    for id in 1..=shapes {
        let mut parts = Vec::new();
        for r in 0..runs.max(paragraphs) {
            parts.push(TextPart::Cp(r % runs.max(1)));
            parts.push(TextPart::Pp(r % paragraphs.max(1)));
            parts.push(TextPart::Chars(format!("run {r} ").into()));
        }
        let mut shape = ShapeBuilder::new(id).text_parts(parts).row_formula("User", None, RowKey::name("W"), "Value", "TEXTWIDTH(TheText)", "9");
        for r in 0..runs {
            shape = shape.row_cell("Character", None, RowKey::Ix(r), "Size", &format!("{}", 10 + r));
        }
        for p in 0..paragraphs {
            shape = shape.row_cell("Paragraph", None, RowKey::Ix(p), "HorzAlign", "1");
        }
        page = page.shape(shape);
    }
    DocBuilder::new().page(1, page).build()
}

/// A text of several runs reads the cells of each `Character` row it uses and each `Paragraph` row, and the commit holds each in its memo: a text of five runs held 54 more
/// than a text of one in the finish of a drawing of html labels, so that the estimate covered 0.39 of what the finish held for them and the room refused it half way.
#[test]
fn a_text_of_several_runs_holds_the_cells_of_each_row_it_uses() {
    let one = commit_scratch_estimate(&text_page(3, 1, 1), Scope::Page(1));
    let runs = commit_scratch_estimate(&text_page(3, 5, 1), Scope::Page(1));
    assert_eq!(runs - one, 3 * 4 * CHARACTER_ROW_MEMO_ENTRIES * ENTRY, "four more character rows");
    let paragraphs = commit_scratch_estimate(&text_page(3, 1, 4), Scope::Page(1));
    assert_eq!(paragraphs - one, 3 * 3 * PARAGRAPH_ROW_MEMO_ENTRIES * ENTRY, "three more paragraph rows");
}

/// A row the text names twice is read once, a row named and followed by no characters is not read, and a stretch of the file's own indentation draws nothing, so its
/// row is not read either: the estimate counts the rows the measure reads and no more.
#[test]
fn a_row_is_counted_when_characters_use_it_and_once() {
    let chars = |s: &str| TextPart::Chars(s.into());
    let doc = |parts: Vec<TextPart>| {
        let shape = ShapeBuilder::new(1).text_parts(parts).row_formula("User", None, RowKey::name("W"), "Value", "TEXTWIDTH(TheText)", "9");
        DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build()
    };
    let one = commit_scratch_estimate(&doc(vec![TextPart::Cp(0), chars("a")]), Scope::Page(1));
    let named_twice = vec![TextPart::Cp(0), chars("a"), TextPart::Cp(0), chars("b")];
    assert_eq!(commit_scratch_estimate(&doc(named_twice), Scope::Page(1)), one, "one row, however many runs use it");
    let unused = vec![TextPart::Cp(0), chars("a"), TextPart::Cp(7)];
    assert_eq!(commit_scratch_estimate(&doc(unused), Scope::Page(1)), one, "a row no characters follow is not read");
    let indentation = vec![TextPart::Cp(0), chars("a"), TextPart::Cp(3), chars("\n   ")];
    assert_eq!(commit_scratch_estimate(&doc(indentation), Scope::Page(1)), one, "indentation draws nothing, and names no row");
    let two = vec![TextPart::Cp(0), chars("a"), TextPart::Cp(3), chars("b")];
    assert_eq!(commit_scratch_estimate(&doc(two), Scope::Page(1)) - one, CHARACTER_ROW_MEMO_ENTRIES * ENTRY, "a second row with characters in it");
}

/// The estimate of a text of several runs is under what the commit holds for it, at one, five and twenty runs and one, three and eight paragraphs, as the estimate of
/// a text of one run is (`the_estimate_is_not_over_what_the_commit_holds`).
#[test]
fn the_estimate_of_a_text_of_several_runs_is_not_over_what_the_commit_holds() {
    for (runs, paragraphs) in [(1, 1), (5, 1), (5, 3), (20, 1), (20, 8)] {
        let doc = text_page(4, runs, paragraphs);
        let estimate = commit_scratch_estimate(&doc, Scope::Page(1));
        let mut worked = doc.clone();
        let report = commit_in(&mut worked, &Budget::default(), EvalOptions::default(), Scope::Page(1));
        assert!(!report.budget_exhausted);
        println!("RUNS {runs:2} runs {paragraphs} paragraphs: estimate {estimate}, the commit held {}", report.stats.bytes_peak);
        assert!(
            estimate <= report.stats.bytes_peak,
            "{runs} runs in {paragraphs} paragraphs: estimate {estimate}, the commit held {}",
            report.stats.bytes_peak
        );
    }
}

#[test]
fn the_estimate_is_not_over_what_the_commit_holds() {
    for (shapes, each) in [(1, 1), (4, 6), (40, 13)] {
        let doc = page_of(shapes, each, "1+1");
        let estimate = commit_scratch_estimate(&doc, Scope::Page(1));
        let mut worked = doc.clone();
        let report = commit_in(&mut worked, &Budget::default(), EvalOptions::default(), Scope::Page(1));
        assert!(!report.budget_exhausted);
        assert!(
            estimate > 0 && estimate <= report.stats.bytes_peak,
            "{shapes} shapes of {each}: estimate {estimate}, the commit held {}",
            report.stats.bytes_peak
        );
    }
}

#[test]
fn the_estimate_walks_what_it_counts_and_works_nothing_out() {
    let none = commit_scratch_estimate(&page_of(50, 0, "1+1"), Scope::Page(1));
    let doc = page_of(50, 8, "1+1");
    let before = diacraft_calc::work::steps();
    let estimate = commit_scratch_estimate(&doc, Scope::Page(1));
    assert_eq!(diacraft_calc::work::steps(), before, "no cell was worked out");
    assert_eq!(estimate - none, 50 * 8 * ENTRY);
}
