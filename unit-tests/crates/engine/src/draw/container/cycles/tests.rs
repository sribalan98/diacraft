use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Shape, ShapeType, Sheet, Value};
use diacraft_testkit::fixtures::blank_document;

use super::*;
use crate::draw::container::page::{EditWork, Work};
use crate::draw::page_mut;
use crate::draw::ties::Mark;

/// A small generator of numbers (xorshift), so that the drawings it makes are the same at each run.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x % n.max(1)
    }
}

/// A document whose first page holds a shape for each formula, `ID`s 1 up, side by side; an empty formula is no `Relationships` cell.
fn page_of(formulas: &[String]) -> Document {
    let mut doc = blank_document();
    let page = page_mut(&mut doc, 1).unwrap();
    for (k, formula) in formulas.iter().enumerate() {
        let id = u32::try_from(k + 1).unwrap();
        let mut shape = Shape::new(id);
        shape.kind = ShapeType::Shape;
        let mut sheet = Sheet::default();
        for (name, v) in [("PinX", f64::from(id)), ("PinY", 1.0), ("Width", 0.5), ("Height", 0.5), ("LocPinX", 0.25), ("LocPinY", 0.25)] {
            sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(&v.to_string())).with_unit("IN"));
        }
        if !formula.is_empty() {
            sheet.cells.insert(CellName::new("Relationships"), Cell::with_formula(formula, Some(Value::from_text("0"))));
        }
        shape.sheet = Arc::new(sheet);
        page.shapes.push(Arc::new(shape));
    }
    doc
}

fn ties_of(doc: &Document, id: u32) -> String {
    let at = doc.find_shape(diacraft_doc::Owner::Page(1), id).unwrap();
    doc.shape(&at).unwrap().sheet.cell("Relationships").and_then(|c| c.formula.text().map(str::to_owned)).unwrap_or_default()
}

/// A ring of `n` containers: each holds the next and names the one before.
fn ring(n: u32) -> Vec<String> {
    (1..=n)
        .map(|id| format!("SUM(DEPENDSON(1,Sheet.{}!SheetRef()),DEPENDSON(4,Sheet.{}!SheetRef()))", id % n + 1, if id == 1 { n } else { id - 1 }))
        .collect()
}

#[test]
fn of_two_containers_that_hold_each_other_the_one_drawn_first_keeps_the_other_and_every_other_call_stays() {
    let mut doc = page_of(&[
        "SUM(DEPENDSON(1,Sheet.2!SheetRef(),Sheet.3!SheetRef()),DEPENDSON(4,Sheet.2!SheetRef()),DEPENDSON(3,Sheet.9!SheetRef()))".into(),
        "SUM(DEPENDSON(1,Sheet.1!SheetRef()),DEPENDSON(4,Sheet.1!SheetRef()))".into(),
        "SUM(DEPENDSON(4,Sheet.1!SheetRef()))".into(),
    ]);
    let notes = untangle(&mut doc);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].contains("1 tie that closed it was taken out") && notes[0].contains("shape 1 is no longer a member of container 2"),
        "{}",
        notes[0]
    );
    assert_eq!(ties_of(&doc, 1), "SUM(DEPENDSON(1,Sheet.2!SheetRef(),Sheet.3!SheetRef()),DEPENDSON(3,Sheet.9!SheetRef()))");
    assert_eq!(ties_of(&doc, 2), "SUM(DEPENDSON(1),DEPENDSON(4,Sheet.1!SheetRef()))");
    assert_eq!(ties_of(&doc, 3), "SUM(DEPENDSON(4,Sheet.1!SheetRef()))", "a shape of no loop is not written");
    assert!(untangle(&mut doc).is_empty(), "a tree has nothing to break");
}

#[test]
fn a_loop_held_by_one_side_of_its_ties_a_tie_to_itself_and_a_loop_through_a_shape_with_no_ties_are_broken() {
    // 1 lists 2 and names 2 as its container: one side each way. 3 names itself. 4 lists 5, 6 names 5 as its container (5 has no cell), and 6 lists 4.
    let mut doc = page_of(&[
        "SUM(DEPENDSON(1,Sheet.2!SheetRef()),DEPENDSON(4,Sheet.2!SheetRef()))".into(),
        "SUM(DEPENDSON(1))".into(),
        "SUM(DEPENDSON(1,Sheet.3!SheetRef()))".into(),
        "SUM(DEPENDSON(1,Sheet.5!SheetRef()))".into(),
        String::new(),
        "SUM(DEPENDSON(1,Sheet.4!SheetRef()),DEPENDSON(4,Sheet.5!SheetRef()))".into(),
    ]);
    let broken = untangle_page(&mut doc, 1, None).unwrap();
    assert_eq!(broken.len(), 3, "{broken:?}");
    assert!(broken.contains(&Broken { container: 3, member: 3 }));
    assert_eq!(ties_of(&doc, 1), "SUM(DEPENDSON(1,Sheet.2!SheetRef()))");
    assert_eq!(ties_of(&doc, 3), "SUM(DEPENDSON(1))");
    // The walk goes 4, 5, 6 and back to 4: 6's list loses 4.
    assert!(broken.contains(&Broken { container: 6, member: 4 }), "{broken:?}");
    assert_eq!(ties_of(&doc, 6), "SUM(DEPENDSON(1),DEPENDSON(4,Sheet.5!SheetRef()))");
    assert_eq!(ties_of(&doc, 4), "SUM(DEPENDSON(1,Sheet.5!SheetRef()))");
    assert!(untangle_page(&mut doc, 1, None).unwrap().is_empty());
}

#[test]
fn a_list_that_holds_a_lane_that_holds_the_list_and_a_list_that_holds_itself_are_loops_and_are_broken_on_both_sides_of_their_ties() {
    // A list holds its members under 2 and each names its list under 5; a loop through them is a loop as one through containers is.
    let mut doc = page_of(&[
        "SUM(DEPENDSON(2,Sheet.2!SheetRef()))".into(),
        "SUM(DEPENDSON(5,Sheet.1!SheetRef()),DEPENDSON(1,Sheet.1!SheetRef()))".into(),
        "SUM(DEPENDSON(2,Sheet.3!SheetRef(),Sheet.4!SheetRef()))".into(),
        "SUM(DEPENDSON(5,Sheet.3!SheetRef()))".into(),
    ]);
    let broken = untangle_page(&mut doc, 1, None).unwrap();
    assert_eq!(broken.len(), 2, "{broken:?}");
    assert!(broken.contains(&Broken { container: 2, member: 1 }), "the lane gives up the list it holds: {broken:?}");
    assert!(broken.contains(&Broken { container: 3, member: 3 }), "the list gives up itself: {broken:?}");
    assert_eq!(ties_of(&doc, 1), "SUM(DEPENDSON(2,Sheet.2!SheetRef()))", "the list keeps its lane");
    assert_eq!(ties_of(&doc, 2), "SUM(DEPENDSON(5,Sheet.1!SheetRef()),DEPENDSON(1))", "the lane keeps its list and holds nothing");
    assert_eq!(ties_of(&doc, 3), "SUM(DEPENDSON(2,Sheet.4!SheetRef()))");
    assert_eq!(ties_of(&doc, 4), "SUM(DEPENDSON(5,Sheet.3!SheetRef()))", "a shape of no loop is not written");
    assert!(untangle_page(&mut doc, 1, None).unwrap().is_empty(), "a tree has nothing to break");
}

#[test]
fn a_loop_its_shapes_take_from_their_master_is_broken_by_cells_of_their_own() {
    // The master's shape names the shapes 1 and 2 as its members, so each of its two instances holds the other (and names itself, which is no member).
    let mut doc = page_of(&[String::new(), String::new()]);
    let mut shape = Shape::new(1);
    let mut sheet = Sheet::default();
    sheet.cells.insert(
        CellName::new("Relationships"),
        Cell::with_formula("SUM(DEPENDSON(1,Sheet.1!SheetRef(),Sheet.2!SheetRef()))", Some(Value::from_text("0"))),
    );
    shape.sheet = Arc::new(sheet);
    doc.add_master(diacraft_doc::Master {
        id: 7,
        shapes: diacraft_doc::ShapeList::from_vec(vec![Arc::new(shape)]),
        ..diacraft_doc::Master::default()
    })
    .unwrap();
    for at in 0..2 {
        let instance = Arc::make_mut(page_mut(&mut doc, 1).unwrap().shapes.get_mut(at).unwrap());
        instance.master = Some(7);
        instance.master_shape = Some(1);
    }
    assert!(!masters_with_ties(&doc).is_empty());
    let notes = untangle(&mut doc);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].contains("shape 1 is no longer a member of container 2"), "{}", notes[0]);
    assert_eq!(ties_of(&doc, 1), "SUM(DEPENDSON(1,Sheet.2!SheetRef()))", "the instance drawn first keeps the other, in a cell of its own");
    assert_eq!(ties_of(&doc, 2), "SUM(DEPENDSON(1))");
    assert!(untangle(&mut doc).is_empty());
}

#[test]
fn a_formula_that_is_no_list_of_ties_is_not_read_as_a_loop_and_not_written() {
    let odd = "IF(1,SUM(DEPENDSON(1,Sheet.2!SheetRef())),0)".to_owned();
    let mut doc = page_of(&[odd.clone(), "SUM(DEPENDSON(1,Sheet.1!SheetRef()))".into()]);
    assert!(untangle(&mut doc).is_empty());
    assert_eq!(ties_of(&doc, 1), odd);
}

#[test]
fn a_loop_of_ten_thousand_containers_loses_one_tie_in_one_walk_with_each_shapes_ties_read_once() {
    const N: u32 = 10_000;
    let mut doc = page_of(&ring(N));
    let _edit = EditWork::enter();
    crate::tally::draw::reset();
    let broken = untangle_page(&mut doc, 1, None).unwrap();
    let reads = crate::tally::draw::ties_read();
    let spent = super::super::MAX_WORK - Work::new().left();
    assert_eq!(broken, [Broken { container: N, member: 1 }]);
    assert!(reads <= 2 * N as usize + 2, "the ties of each shape read twice, by the page's read and to find the loop, whatever its length: {reads}");
    assert!(spent <= 24 * N as usize, "{spent} steps for {N} containers: a page read, a step a tie and one walk");
    assert_eq!(ties_of(&doc, N), format!("SUM(DEPENDSON(1),DEPENDSON(4,Sheet.{}!SheetRef()))", N - 1));
    assert_eq!(ties_of(&doc, 1), "SUM(DEPENDSON(1,Sheet.2!SheetRef()))");
    assert_eq!(ties_of(&doc, 2), "SUM(DEPENDSON(1,Sheet.3!SheetRef()),DEPENDSON(4,Sheet.1!SheetRef()))", "the rest is as it was");
}

#[test]
fn a_page_past_the_budget_is_left_as_it_was_and_said_so() {
    let mut doc = page_of(&ring(50));
    let before = doc.clone();
    let _edit = EditWork::enter_with(60);
    let notes = untangle(&mut doc);
    assert_eq!(doc, before);
    assert_eq!(notes.len(), 1);
    assert!(notes[0].contains("were not looked at for a loop") && notes[0].contains("steps of work"), "{}", notes[0]);
}

#[test]
fn only_the_shapes_named_are_looked_at() {
    let mut doc = page_of(&ring(3));
    let only: HashSet<u32> = [1, 2].into_iter().collect();
    assert!(untangle_page(&mut doc, 1, Some(&only)).unwrap().is_empty(), "the loop goes through 3, which is not among them");
    let all: HashSet<u32> = [1, 2, 3].into_iter().collect();
    assert_eq!(untangle_page(&mut doc, 1, Some(&all)).unwrap(), [Broken { container: 3, member: 1 }]);
}

/// The (code, shape) pairs each shape's own cell names, by its place: `None` for a formula that is no list of ties, with its text.
fn marks(doc: &Document) -> Vec<Result<HashSet<(u32, u32)>, String>> {
    doc.page(1)
        .unwrap()
        .shapes
        .iter()
        .map(|s| {
            let ties = Ties::of_cell(s.sheet.cell("Relationships"));
            if !ties.is_plain() {
                return Err(s.sheet.cell("Relationships").and_then(|c| c.formula.text()).unwrap_or_default().to_owned());
            }
            Ok(ties
                .calls
                .iter()
                .flat_map(|(code, list)| list.iter().filter_map(move |m| if let Mark::Sheet(id) = m { Some((*code, *id)) } else { None }))
                .collect())
        })
        .collect()
}

/// Whether the ties of shapes 1 to `n` make a loop, by either side: a shape holds what it lists under 1 and what names it under 4 or an edge.
fn has_loop(marks: &[Result<HashSet<(u32, u32)>, String>], n: u32) -> bool {
    let mut holds: HashMap<u32, Vec<u32>> = HashMap::new();
    for (k, m) in marks.iter().enumerate() {
        let me = u32::try_from(k + 1).unwrap();
        for (code, other) in m.iter().flatten() {
            if !(1..=n).contains(other) {
                continue;
            }
            match *code {
                MEMBERS => holds.entry(me).or_default().push(*other),
                c if c == IN_CONTAINER || ON_EDGE.contains(&c) => holds.entry(*other).or_default().push(me),
                _ => {}
            }
        }
    }
    (1..=n).any(|start| {
        let mut seen = HashSet::new();
        let mut stack = vec![start];
        while let Some(next) = stack.pop() {
            for m in holds.get(&next).into_iter().flatten() {
                if *m == start {
                    return true;
                }
                if seen.insert(*m) {
                    stack.push(*m);
                }
            }
        }
        false
    })
}

#[test]
fn drawings_of_random_ties_come_out_with_no_loop_having_lost_only_marks_and_a_tree_comes_out_as_it_went_in() {
    let mut rng = Rng(0x5eed_c0de_1234_5678);
    let mut loops = 0;
    for round in 0..600 {
        let n = 2 + u32::try_from(rng.below(12)).unwrap();
        let formulas: Vec<String> = (1..=n)
            .map(|_| match rng.below(8) {
                0 => String::new(),
                1 => "IF(1,SUM(DEPENDSON(1,Sheet.1!SheetRef(),Sheet.2!SheetRef())),0)".to_owned(),
                _ => {
                    let calls: Vec<String> = (0..1 + rng.below(3))
                        .map(|_| {
                            let code = [1, 1, 4, 4, 7, 10, 3][usize::try_from(rng.below(7)).unwrap()];
                            // A shape of the page, itself, or one the page does not have.
                            let names: String = (0..rng.below(4)).map(|_| format!(",Sheet.{}!SheetRef()", 1 + rng.below(u64::from(n) + 2))).collect();
                            format!("DEPENDSON({code}{names})")
                        })
                        .collect();
                    format!("SUM({})", calls.join(","))
                }
            })
            .collect();
        let mut doc = page_of(&formulas);
        let before = marks(&doc);
        let broken = untangle_page(&mut doc, 1, None).unwrap();
        let after = marks(&doc);
        for (k, (b, a)) in before.iter().zip(&after).enumerate() {
            match (b, a) {
                (Ok(b), Ok(a)) => assert!(a.is_subset(b), "round {round}, shape {}: a mark was made: {formulas:?}", k + 1),
                (b, a) => assert_eq!(b, a, "round {round}, shape {}: a formula that is no list is left as it was", k + 1),
            }
        }
        assert!(!has_loop(&after, n), "round {round}: a loop is left in {formulas:?}");
        assert!(untangle_page(&mut doc, 1, None).unwrap().is_empty(), "round {round}: a second pass breaks nothing");
        if broken.is_empty() {
            assert_eq!(before, after, "round {round}: a tree comes out as it went in");
            assert!(!has_loop(&before, n), "round {round}: a loop was missed in {formulas:?}");
        } else {
            loops += 1;
        }
    }
    assert!(loops > 50, "the drawings have loops to break: {loops}");
}

#[test]
fn a_note_names_five_ties_and_counts_the_rest() {
    let broken: Vec<Broken> = (1..=8).map(|k| Broken { container: k + 100, member: k }).collect();
    let words = loop_words(4, &broken);
    assert!(words.contains("8 ties that closed it were taken out") && words.contains("and 3 more") && !words.contains("shape 6 is"), "{words}");
}
