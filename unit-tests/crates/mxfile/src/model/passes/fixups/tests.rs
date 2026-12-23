use std::time::Instant;

use diacraft_doc::{Shape, ShapeList};

use super::*;
use crate::limits::Limits;

/// The CPU time this thread has used, in ms, where the system says it (Linux).
fn cpu_ms() -> Option<u128> {
    let text = std::fs::read_to_string("/proc/thread-self/schedstat").ok()?;
    text.split_whitespace().next()?.parse::<u128>().ok().map(|ns| ns / 1_000_000)
}

/// A drawing of one page holding `n` shapes with the `ID`s 1 to `n`, the first of every ten a group of the next nine.
fn drawing(n: u32) -> Document {
    let mut doc = Document::empty();
    let id = doc.add_page(Some("P")).unwrap();
    let mut top = Vec::new();
    let mut next = 1;
    while next <= n {
        let mut group = Shape::new(next);
        let last = (next + 9).min(n);
        group.children = ShapeList::from_vec((next + 1..=last).map(|i| Arc::new(Shape::new(i))).collect());
        top.push(Arc::new(group));
        next = last + 1;
    }
    let at = doc.pages.iter().position(|p| p.id == id).unwrap();
    Arc::make_mut(doc.pages.get_mut(at).unwrap()).shapes = ShapeList::from_vec(top);
    doc
}

fn wanted_all(n: u32) -> HashMap<u32, Vec<usize>> {
    (1..=n).map(|i| (i, vec![i as usize])).collect()
}

/// The walk as the fixups make it: each wanted `ID` of the first page is taken once, and the walk ends when all are found.
fn found_of(doc: &Document, wanted: &HashMap<u32, Vec<usize>>, reading: &mut Reading<'_>) -> Vec<(u32, Vec<usize>)> {
    let mut left: HashSet<u32> = wanted.keys().copied().collect();
    let most = left.len();
    paths(doc.pages.iter().next().unwrap(), reading, most, |shape| left.remove(&shape.id)).unwrap()
}

#[test]
fn every_wanted_shape_is_found_once_with_the_places_that_lead_to_it_and_the_walk_visits_each_shape_once() {
    let (doc, limits) = (drawing(95), Limits::default());
    let mut reading = Reading::new(&limits);
    let found = found_of(&doc, &wanted_all(95), &mut reading);
    assert_eq!(found.len(), 95);
    let by: HashMap<u32, Vec<usize>> = found.into_iter().collect();
    assert_eq!(by[&1], [0], "the first group");
    assert_eq!(by[&2], [0, 0], "its first member");
    assert_eq!(by[&10], [0, 8]);
    assert_eq!(by[&11], [1]);
    assert_eq!(by[&95], [9, 3], "the tenth group's fourth");
    assert_eq!(reading.report.work.model_cells, 95, "a shape is visited once");
    // Only some are wanted, and one the page does not have: the walk goes to the end looking for it.
    let some: HashMap<u32, Vec<usize>> = [(3, vec![0]), (12, vec![1]), (999, vec![2])].into_iter().collect();
    let mut reading = Reading::new(&limits);
    let found = found_of(&doc, &some, &mut reading);
    assert_eq!(found.len(), 2, "a shape the page does not have is not found");
    assert_eq!(reading.report.work.model_cells, 95);
}

#[test]
#[ignore = "timed: beside a yardstick, by hand, on a quiet machine"]
fn timed_a_hundred_thousand_wanted_shapes_are_found_in_one_walk() {
    let (doc, limits) = (drawing(100_000), Limits::default());
    let mut reading = Reading::new(&limits);
    let wanted = wanted_all(100_000);
    let (start, cpu) = (Instant::now(), cpu_ms());
    let found = found_of(&doc, &wanted, &mut reading);
    eprintln!(
        "paths of 100,000 wanted shapes: {} ms, {:?} ms cpu, {} found",
        start.elapsed().as_millis(),
        cpu.zip(cpu_ms()).map(|(a, b)| b - a),
        found.len()
    );
}

#[test]
fn the_fields_that_read_the_page_count_are_given_it_in_text_and_value_and_no_other_field_is() {
    let mut shape = Shape::new(1);
    let mut parts = Vec::new();
    for ix in 0..6u32 {
        parts.push(TextPart::Fld { ix, text: Arc::from("1") });
        parts.push(TextPart::Chars(Arc::from(" ")));
    }
    shape.text = Some(Arc::new(diacraft_doc::Text { parts, ..diacraft_doc::Text::default() }));
    let sheet = Arc::make_mut(&mut shape.sheet);
    let mut section = diacraft_doc::Section::new("Field", None);
    for ix in 0..6u32 {
        section.rows.push(diacraft_doc::Row::indexed(ix, None, vec![("Value", diacraft_doc::Cell::number(1.0))]));
    }
    sheet.sections.push(Arc::new(section));
    let (limits, ixs) = (Limits::default(), HashSet::from([1u32, 4]));
    let mut reading = Reading::new(&limits);
    set_count(&mut shape, &ixs, 7, &mut reading).unwrap();
    let shown: Vec<String> = shape
        .text
        .iter()
        .flat_map(|t| t.parts.iter())
        .filter_map(|p| if let TextPart::Fld { text, .. } = p { Some(text.to_string()) } else { None })
        .collect();
    assert_eq!(shown, ["1", "7", "1", "1", "7", "1"]);
    let value = |r: &Arc<diacraft_doc::Row>| r.cells.get("Value").and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap();
    let values: Vec<f64> = shape.sheet.sections[0].rows.iter().map(value).collect();
    assert_eq!(values, [1.0, 7.0, 1.0, 1.0, 7.0, 1.0]);
    assert_eq!(reading.report.work.model_items, 12 + 6, "the parts and the rows are each walked once");
}

#[test]
#[ignore = "timed: beside a yardstick, by hand, on a quiet machine"]
fn timed_a_thousand_fields_in_each_of_a_thousand_shapes_are_given_the_count_in_one_pass_each() {
    let limits = Limits::default();
    let mut reading = Reading::new(&limits);
    let ixs: HashSet<u32> = (0..1_000).collect();
    let (start, cpu) = (Instant::now(), cpu_ms());
    for _ in 0..1_000 {
        let mut shape = Shape::new(1);
        let parts: Vec<TextPart> = (0..1_000u32).map(|ix| TextPart::Fld { ix, text: Arc::from("1") }).collect();
        shape.text = Some(Arc::new(diacraft_doc::Text { parts, ..diacraft_doc::Text::default() }));
        set_count(&mut shape, &ixs, 9, &mut reading).unwrap();
    }
    eprintln!("set_count of 1,000 fields in 1,000 shapes: {} ms, {:?} ms cpu", start.elapsed().as_millis(), cpu.zip(cpu_ms()).map(|(a, b)| b - a));
}
