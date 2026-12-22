use super::*;
use diacraft_doc::{MAX_CELLS_PER_CONTAINER, MAX_SECTIONS_PER_SHEET};

fn sections(prefix: &str, n: usize) -> Vec<Arc<Section>> {
    (0..n).map(|i| Arc::new(Section::new(&format!("{prefix}{i}"), None))).collect()
}

fn cells(prefix: &str, n: usize) -> diacraft_doc::Cells {
    (0..n).map(|i| (CellName::new(&format!("{prefix}{i}")), Cell::constant(Value::from_text("1")))).collect()
}

fn old_with(sheet: Sheet) -> Old {
    Old {
        shape: Arc::new(Shape { sheet: Arc::new(sheet), ..Shape::new(1) }),
        one_d: false,
        centre: (0.0, 0.0),
        frozen: Vec::new(),
        data: Vec::new(),
        auto_name: false,
        removed: Vec::new(),
        nested: false,
        by_master: None,
        stem: None,
    }
}

fn merge(old: &Old, base: &Sheet) -> Result<Sheet, Problem> {
    merged_sheet(old, Some(base), &HashMap::new(), Locks::default(), (false, false))
}

/// A shape and a new instance that hold more sections together than a sheet may are refused in words, and at the limit they are not.
#[test]
fn sections_of_both_sheets_past_the_limit_are_refused_in_words() {
    let old = old_with(Sheet { sections: sections("Old", MAX_SECTIONS_PER_SHEET / 2 + 1), ..Sheet::default() });
    let base = Sheet { sections: sections("New", MAX_SECTIONS_PER_SHEET / 2), ..Sheet::default() };
    let why = merge(&old, &base).expect_err("one section too many");
    assert!(why.message.contains("sections") && why.message.contains(&MAX_SECTIONS_PER_SHEET.to_string()), "{}", why.message);
    let old = old_with(Sheet { sections: sections("Old", MAX_SECTIONS_PER_SHEET / 2), ..Sheet::default() });
    let merged = merge(&old, &base).expect("exactly at the limit");
    assert_eq!(merged.sections.len(), MAX_SECTIONS_PER_SHEET);
}

/// The cells of a shape and of a new instance that are more together than a sheet may hold are refused in words; names both have are one cell.
#[test]
fn cells_of_both_sheets_past_the_limit_are_refused_in_words() {
    let old = old_with(Sheet { cells: cells("Old", MAX_CELLS_PER_CONTAINER / 2 + 1), ..Sheet::default() });
    let base = Sheet { cells: cells("New", MAX_CELLS_PER_CONTAINER / 2), ..Sheet::default() };
    let why = merge(&old, &base).expect_err("one cell too many");
    assert!(why.message.contains("cells") && why.message.contains(&MAX_CELLS_PER_CONTAINER.to_string()), "{}", why.message);
    let old = old_with(Sheet { cells: cells("Old", MAX_CELLS_PER_CONTAINER / 2), ..Sheet::default() });
    assert_eq!(merge(&old, &base).expect("exactly at the limit").cells.len(), MAX_CELLS_PER_CONTAINER);
    // The same names on both sides are one cell each: a shape that holds the cells of the new instance does not count them twice.
    let same = Sheet { cells: cells("Old", MAX_CELLS_PER_CONTAINER), ..Sheet::default() };
    assert_eq!(merge(&old_with(same.clone()), &same).expect("the same names").cells.len(), MAX_CELLS_PER_CONTAINER);
}

/// Merging the sections of two sheets looks at each section a few times at most: counted, for sheets of 1,000 and 4,000 sections each side, half of the new
/// instance's sections being ones the shape holds too. A search of the whole list for each section of the other would count the square.
#[test]
fn merging_the_sections_of_two_sheets_costs_a_few_steps_for_each_section() {
    for n in [1_000_usize, 4_000] {
        let old = old_with(Sheet { sections: sections("S", n), ..Sheet::default() });
        let mut taken = sections("S", n / 2);
        taken.extend(sections("B", n / 2));
        let base = Sheet { sections: taken, ..Sheet::default() };
        crate::tally::draw::reset();
        let merged = merge(&old, &base).expect("within the limit");
        let steps = crate::tally::draw::merge_steps();
        assert_eq!(merged.sections.len(), n + n / 2);
        assert!(steps <= 4 * (n + n), "{n} sections each side: {steps} steps");
    }
}
