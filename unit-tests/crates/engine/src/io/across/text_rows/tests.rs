use diacraft_doc::{Cell, CellName, OdfParagraph, OdfRun};

use super::*;

/// A row of one cell: its name and its value.
fn row_of(name: &str, value: &str) -> Row {
    let mut row = Row::default();
    row.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
    row
}

/// A drawing of one page and one shape, **an `.odg`'s text of `n` paragraphs**: each on a `Paragraph` row of its own (an indent alone) and holding a run on a `Character` row of its own (a size
/// alone), each paragraph and run with the held style stamped by its row, as the `.odg` reader makes them.
fn odg_text_of(n: u32) -> Document {
    let mut shape = Shape::new(1);
    let mut text = Text::default();
    let mut paragraphs = Vec::new();
    {
        let sheet = Arc::make_mut(&mut shape.sheet);
        for ix in 1..=n {
            let (size, indent) = (row_of("Size", &format!("0.{ix}")), row_of("IndLeft", &format!("0.{ix}")));
            sheet.set_cell(&CellAddr::in_row("Character", None, RowKey::Ix(ix), "Size"), size.cells.get("Size").unwrap().clone()).unwrap();
            sheet.set_cell(&CellAddr::in_row("Paragraph", None, RowKey::Ix(ix), "IndLeft"), indent.cells.get("IndLeft").unwrap().clone()).unwrap();
            let style = |row: &Row| diacraft_doc::OdfTextStyle { name: None, stamp: Some(stamp_text_row(row)), held: Vec::new() };
            paragraphs.push(OdfParagraph {
                style: style(&indent),
                runs: vec![OdfRun { from: 0, to: 1, style: style(&size), element: None }],
                ..OdfParagraph::default()
            });
        }
    }
    text.ext.make_mut().odf.paragraphs = paragraphs;
    shape.text = Some(Arc::new(text));
    let mut doc = Document::new_blank();
    let mut page = diacraft_doc::Page::clone(doc.pages.get(0).unwrap());
    page.shapes = ShapeList::from_vec(vec![Arc::new(shape)]);
    doc.pages.set(0, Arc::new(page)).unwrap();
    doc
}

/// **The work is counted in proportion to the rows** : the stamps of the rows are looked up by hash and not by a scan of the rows given cells, so the steps
/// charged double with the rows, and every paragraph and run is stamped again by the row it stands on.
#[test]
fn the_work_of_standing_the_held_styles_on_their_rows_is_counted_by_the_rows() {
    let mut spent = Vec::new();
    for n in [5_000u32, 10_000] {
        let doc = odg_text_of(n);
        let mut steps = 0u64;
        let (count, with) = fit(&doc, &mut steps).unwrap();
        assert_eq!(count, 1, "the shape is given the cells its rows lack");
        let with = with.unwrap();
        let shape = with.pages.get(0).unwrap().shapes.get(0).unwrap();
        let paragraphs = &shape.text.as_ref().unwrap().ext.get().unwrap().odf.paragraphs;
        // Each paragraph stands on its row as the row is now: the stamp of the row's cells, whole.
        let rows: Vec<&Arc<Row>> = shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Paragraph").flat_map(|s| s.rows.iter()).collect();
        assert_eq!(rows.len(), n as usize);
        for (row, paragraph) in rows.iter().zip(paragraphs) {
            assert_eq!(paragraph.style.stamp, Some(stamp_text_row(row)));
            assert!(!row_lacks("Paragraph", row), "the row is whole");
        }
        assert!(steps >= u64::from(n), "every row is a step: {steps}");
        spent.push(steps);
    }
    assert!(spent[1] <= spent[0] * 2 + 64, "the work doubles with the rows: {spent:?}");
}

/// **The budget is the walk's**: a drawing whose walk starts at the end of the budget is refused (`TOO_BIG`), and not walked.
#[test]
fn a_text_of_many_rows_is_refused_past_the_budget() {
    let doc = odg_text_of(100);
    let mut steps = MAX_STEPS.saturating_sub(5);
    assert_eq!(fit(&doc, &mut steps).err(), Some(TOO_BIG));
}

/// The most rows a section holds (320,000), each one given cells and each stood on by a held style, **in the time of a walk**: a scan of the rows given cells for each row of the shape is 10^11
/// comparisons here, and the lookup is 320,000. Real time, so it runs by hand (`cargo test -p diacraft-engine --lib -- --ignored the_most_rows`).
#[test]
#[ignore = "real time: run by hand"]
fn the_most_rows_a_section_holds_are_stood_on_in_a_walk() {
    let doc = odg_text_of(300_000);
    let began = std::time::Instant::now();
    let mut steps = 0u64;
    let (count, _) = fit(&doc, &mut steps).unwrap();
    assert_eq!(count, 1);
    assert!(began.elapsed().as_secs() < 60, "{:?} for {steps} steps", began.elapsed());
}
