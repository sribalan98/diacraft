use diacraft_engine::sheetview::Counts;

use super::*;

impl View {
    /// Resolves the cells of the engine lines `from` up to `to` that are not held, and lets go of the lines far from them. → what was read. (The window reads by visual lines,
    /// `read_visual`; this is the same one run by engine line, which the tests of the cache use.)
    pub fn read(&mut self, doc: &Document, from: u64, to: u64) -> Work {
        self.evict(from, to);
        self.read_run(doc, from, to)
    }
}

/// An outline of sections with `lines` lines each, named `A`, `B` and so on.
fn outline(lines: &[u64]) -> Outline {
    let mut sections = Vec::new();
    let mut next = 0;
    for (i, n) in lines.iter().enumerate() {
        let name = ((b'A' + i as u8) as char).to_string();
        sections.push(SectionInfo {
            name: name.clone(),
            label: name,
            ix: None,
            display: None,
            key: None,
            cells: (1..*n).map(|c| format!("c{c}")).collect(),
            rows: Vec::new(),
            rows_total: 0,
            unlisted: 0,
            columns: Vec::new(),
            flags: Vec::new(),
            first_line: next,
            lines: *n,
            can_add_rows: false,
            can_delete: false,
        });
        next += n;
    }
    let firsts = sections.iter().map(|s| s.first_line).collect();
    Outline { sections, firsts, total_lines: next, counts: Counts::default() }
}

fn set(names: &[&str]) -> HashSet<String> {
    names.iter().map(|n| (*n).to_owned()).collect()
}

#[test]
fn a_hidden_section_is_left_out_and_a_folded_one_is_its_header_and_the_lines_are_numbered_again() {
    let base = outline(&[4, 3, 5]);
    let both = arranged(&base, &set(&["B"]), &set(&["C"]));
    let names: Vec<&str> = both.sections.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["A", "C"]);
    assert_eq!((both.sections[0].first_line, both.sections[0].lines), (0, 4));
    assert_eq!((both.sections[1].first_line, both.sections[1].lines), (4, 1), "a folded section is its header");
    assert_eq!(both.firsts, [0, 4]);
    assert_eq!(both.total_lines, 5);
    // A folded section reads only its header, wherever it is.
    assert_eq!(both.at(4), Some((1, 0)));
    assert_eq!(both.at(5), None);
    // Nothing hidden or folded is the base's own numbering.
    let same = arranged(&base, &HashSet::new(), &HashSet::new());
    assert_eq!((same.firsts.clone(), same.total_lines), (vec![0, 4, 7], 12));
    // Every section hidden leaves nothing.
    let none = arranged(&base, &set(&["A", "B", "C"]), &HashSet::new());
    assert_eq!((none.sections.len(), none.total_lines), (0, 0));
}

#[test]
fn a_selection_is_on_the_line_of_its_cell_and_nowhere_when_its_section_is_hidden_or_folded() {
    let doc = Document::new_blank();
    let mut view = View::build(&doc, &Place::Document, 1, 1);
    assert!(!view.is_gone());
    view.base = outline(&[4, 3, 5]);
    view.arrange(0, &HashSet::new(), &HashSet::new(), 1, 0);
    let cell = |section: &str, cell: &str| Sel::Cell { section: section.to_owned(), row: None, cell: cell.to_owned() };
    assert_eq!(view.engine_line_of(&cell("A", "c1")), Some(1));
    assert_eq!(view.engine_line_of(&cell("C", "c3")), Some(7 + 3));
    assert_eq!(view.engine_line_of(&cell("C", "nothing")), None);
    assert_eq!(view.engine_line_of(&cell("Z", "c1")), None);
    assert_eq!(view.engine_line_of(&Sel::Header { section: "B".to_owned() }), Some(4), "a header is the first line of its section");
    view.arrange(1, &set(&["A"]), &set(&["C"]), 1, 0);
    assert_eq!(view.engine_line_of(&cell("A", "c1")), None, "a hidden section has no line");
    assert_eq!(view.engine_line_of(&cell("C", "c3")), None, "a folded section shows only its header");
    assert_eq!(view.outline().total_lines, 3 + 1);
}

#[test]
fn the_visual_lines_share_a_groups_cells_in_columns_and_follow_the_arrangement() {
    let doc = Document::new_blank();
    let mut view = View::build(&doc, &Place::Document, 1, 1);
    // A: a header and 3 cells; B: a header and 2; C: a header and 4.
    view.base = outline(&[4, 3, 5]);
    view.arrange(0, &HashSet::new(), &HashSet::new(), 1, 0);
    assert_eq!(view.visual().total, 12, "one column: a line a cell, as the engine numbers them");
    view.arrange(1, &HashSet::new(), &HashSet::new(), 3, 0);
    // Three columns: A has 3 cells in one line each column, B 2 cells in one line, C 4 cells in two lines.
    assert_eq!(view.visual().secs.iter().map(|s| s.lines).collect::<Vec<_>>(), [2, 2, 3]);
    assert_eq!(view.visual().total, 7);
    let cell = |section: &str, cell: &str| Sel::Cell { section: section.to_owned(), row: None, cell: cell.to_owned() };
    assert_eq!(view.vline_of(&cell("A", "c3")), Some(1), "the three cells of A share its one line of pairs");
    assert_eq!(view.vline_of(&cell("A", "c1")), Some(1));
    assert_eq!(view.vline_of(&cell("C", "c4")), Some(6));
    assert_eq!(view.vline_of(&Sel::Header { section: "C".to_owned() }), Some(4));
    let (si, slot, engine) = view.engine_lines_of(6).unwrap();
    assert_eq!((si, slot), (2, VSlot::Pairs(1)));
    assert_eq!(
        engine,
        vec![(Some(0), 7 + 2), (Some(1), 7 + 4)],
        "C's second line holds its third cell and its fourth, which are down the first and second columns"
    );
    // A fold and Show Sections number the lines again.
    view.arrange(2, &set(&["B"]), &set(&["C"]), 3, 0);
    assert_eq!(view.visual().total, 2 + 1);
}

#[test]
fn a_view_of_an_object_that_is_gone_has_no_sheet_and_reads_nothing() {
    let doc = Document::new_blank();
    let mut gone = View::build(&doc, &Place::Page(99), 1, 1);
    assert!(gone.is_gone());
    assert_eq!(gone.read(&doc, 0, 50), Work::default());
    assert_eq!(gone.outline().total_lines, 0);
    assert!(gone.line(0).is_none());
}

#[test]
fn the_lines_far_from_the_view_are_let_go_when_too_many_are_held() {
    let doc = Document::new_blank();
    let mut view = View::build(&doc, &Place::Document, 1, 1);
    let total = view.outline().total_lines;
    assert!(total > 3, "the document's sheet has lines: {total}");
    let first = view.read(&doc, 0, 3);
    assert_eq!(first.lines, 3);
    // A second read of the same lines reads none.
    assert_eq!(view.read(&doc, 0, 3), Work::default());
    assert!(view.line(0).is_some() && view.line(2).is_some());
}

#[test]
fn the_cells_of_the_lines_on_view_are_the_only_ones_read_whatever_the_columns() {
    let doc = Document::new_blank();
    let mut view = View::build(&doc, &Place::Document, 1, 1);
    view.arrange(0, &HashSet::new(), &HashSet::new(), 3, 0);
    let total = view.visual().total;
    assert!(total > 3);
    let first = view.read_visual(&doc, 0, 2);
    assert!(first.lines >= 2 && first.lines <= 4, "two visual lines stand for at most four engine lines: {}", first.lines);
    assert_eq!(view.read_visual(&doc, 0, 2), Work::default(), "the same lines are read once");
}
