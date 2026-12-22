use diacraft_doc::{Cell, Shape, ShapeList, Value};

use super::*;
use crate::HeldMemory;
use crate::graphpage::cells::put;

fn drawn(text: &str) -> (Document, Imported) {
    read(text.as_bytes(), "graphs/Plan one.GV", 1 << 30).unwrap_or_else(|refusal| panic!("{refusal:?}"))
}

#[test]
fn a_graph_is_told_by_the_end_of_its_name() {
    for yes in ["a.dot", "a.gv", "/x/y.DOT", "C:\\a.b.Gv"] {
        assert!(is_named(yes), "{yes}");
        assert_eq!(crate::import::file_limit(yes, b""), Some(16 << 20));
    }
    for no in ["dot", ".gv", "a.dotx", "a.gv.txt", "", "a.drawio"] {
        assert!(!is_named(no), "{no}");
        assert_eq!(crate::import::file_limit(no, b""), None);
    }
}

#[test]
fn the_drawing_is_called_after_its_file_and_the_card_names_it() {
    let (doc, imported) = drawn("digraph { a }");
    assert_eq!((doc.title.as_ref(), imported.name.as_str()), ("Plan one", "Plan one.GV"));
}

#[test]
fn a_file_with_another_name_is_left_to_the_next_reader() {
    assert!(read_unattended(b"digraph { a }", "a.txt").unwrap().is_none());
    assert!(read_unattended(b"digraph { a }", "a.dot").unwrap().is_some());
    assert!(read_unattended(b"PK\x03\x04", "a.dot").unwrap().is_none());
    let refused = read_unattended(b"digraph {\n a -- b }", "a.dot").unwrap_err();
    assert!(refused.contains("(dot_syntax): line 2: this edge operator"), "{refused}");
}

/// What is charged for a drawing before it is made is at least what the model is counted to hold, for the nodes, the edges, their labels and their paths.
#[test]
#[expect(clippy::cast_precision_loss, reason = "the test drawing's charged and held byte counts are small, exact in f64")]
fn the_charge_is_at_least_what_the_drawing_holds() {
    let path = format!("1,1 2,2 3,3 4,4 5,5 6,6 7,7 {}", "8,8 9,9 1,2 ".repeat(200));
    let cases = [
        ("nodes", (0..200).map(|at| format!("n{at} [style=\"filled,rounded\", color=red, label=\"a\\lb\\rc\"];")).collect::<String>()),
        ("edges", (0..200).map(|at| format!("n{} -> n{} [label=\"one\\ltwo\", penwidth=2];", at % 9, at % 7)).collect()),
        ("turns", (0..20).map(|at| format!("t{at} [label=\"{}\"];", "a\\lb\\r".repeat(1_000))).collect()),
        (
            "paths",
            format!("graph [bb=\"0,0,9,9\"]; node [pos=\"5,5\"]; {}", (0..20).map(|_| format!("a -> b [pos=\"{path}\"];")).collect::<String>()),
        ),
    ];
    for (kind, body) in cases {
        let graph = diacraft_dot::read(format!("digraph {{ {body} }}").as_bytes(), 1 << 30).unwrap();
        let look = GraphLook::read(&graph, &mut Notes::default());
        let mut meter = Meter { left: u64::MAX };
        let mut nodes = nodes::make(&graph, &look, &mut meter, &mut Notes::default()).unwrap();
        let edges = edges::make(&graph, &look, &mut nodes, &mut meter, &mut Notes::default()).unwrap();
        let charged = u64::MAX - meter.left;
        let mut doc = Document::new_blank();
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        nodes.shapes.into_iter().chain(edges.shapes).for_each(|shape| page.push_shape(Arc::new(shape)));
        page.connects = Connects::from_vec(edges.glue);
        let held = diacraft_sheetxml::model::held_bytes_of([&doc], u64::MAX);
        println!("CHARGE {kind}: charged {charged}, held {held} ({:.2})", held as f64 / charged as f64);
        assert!(charged >= held, "{kind}: charged {charged}, and the model holds {held}");
    }
}

#[test]
fn a_graph_the_memory_left_cannot_hold_is_refused_in_words() {
    let text = format!("digraph {{ {} }}", (0..500).map(|at| format!("n{at};")).collect::<String>());
    let refusal = read(text.as_bytes(), "a.gv", 4 << 20).unwrap_err();
    assert_eq!(refusal.trouble, Trouble::Memory);
    let alone = refusal.said(&HeldMemory::default(), 0);
    assert!(alone.contains("too big to open safely (dot_out_of_memory)"), "{alone}");
    let beside = HeldMemory { drawing: 700, stencils: 30, process: 900 };
    assert!(refusal.said(&beside, 0).contains("not enough memory beside what is open (dot_out_of_memory)"));
    assert!(
        matches!(refusal.problem(&beside), crate::error::OpenProblem::OutOfMemory)
            && matches!(refusal.problem(&HeldMemory::default()), crate::error::OpenProblem::TooBig)
    );
}

/// A graph with more shapes than a fit carries is moved to its margins before it is laid out, so that its page is fitted round it although the layout was refused: the drawing stands half an inch
/// from the page's edge, which fitting it again would take away.
#[test]
fn a_graph_of_more_shapes_than_a_fit_carries_is_fitted() {
    let count = crate::draw::MAX_SHIFT_SHAPES + 1;
    // No DOT file may hold so many nodes: the drawing is the shape of one node many times over, away from where a fit wants it.
    let (mut doc, _) = drawn("digraph { a }");
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let node = page.shapes.iter().next().unwrap().clone();
    let copies = (1..=u32::try_from(count).unwrap()).map(|id| {
        let mut copy = Shape::clone(&node);
        copy.id = id;
        for name in ["PinX", "PinY"] {
            put(Arc::make_mut(&mut copy.sheet), name, Cell::constant(Value::from_text("20")));
        }
        Arc::new(copy)
    });
    page.shapes = ShapeList::from_vec(copies.collect());
    let graph = diacraft_dot::read(b"digraph { a }", 1 << 30).unwrap();
    let look = GraphLook::read(&graph, &mut Notes::default());
    let Ok(arranged) = arrange::arrange(&mut doc, &look, &Drawn::default(), 1 << 34) else { panic!("there is room to arrange the drawing") };
    assert_eq!(doc.page(1).unwrap().shapes.len(), count);
    // The page takes the drawing's size and the white space round it: it was fitted.
    let size = ["PageWidth", "PageHeight"].map(|name| {
        let cell = doc.page(1).and_then(|page| page.sheet.cell(name));
        cell.and_then(|cell| cell.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap()
    });
    let fitted = crate::draw::plan_fit(&doc, 1, None).unwrap().unwrap();
    let round = [(fitted.width - 2.0 * fitted.moved.0, size[0]), (fitted.height - 2.0 * fitted.moved.1, size[1])];
    assert!(round.iter().all(|(wanted, held)| (wanted - held).abs() < 1.0e-6), "{round:?}");

    // The layout is refused, being past the most it places, and the fit after it is not.
    assert!(arranged.refused.as_deref().is_some_and(|why| !why.contains("carried")), "{:?}", arranged.refused);
    let plan = crate::draw::plan_fit(&doc, 1, None).unwrap().unwrap();
    // Fit to Drawing keeps the page's quarter inch margins: it takes a quarter of an inch of the half inch of white space from each side.
    assert!((plan.moved.0 + 0.25).abs() < 1.0e-6 && (plan.moved.1 + 0.25).abs() < 1.0e-6, "{:?}", plan.moved);
}

/// A DOT file refused because another read holds the budget is refused in words that name what that read holds.
#[test]
fn a_refusal_beside_another_read_says_what_that_read_holds() {
    let budget = crate::memory::Budget::private();
    let _entered = budget.enter();
    let running = budget.reserve_read();
    let before = crate::memory::read_wait();
    crate::memory::seams::set_read_wait(std::time::Duration::ZERO);
    struct Restore(std::time::Duration);
    impl Drop for Restore {
        fn drop(&mut self) {
            crate::memory::seams::set_read_wait(self.0);
        }
    }
    let _restore = Restore(before);
    let refused = read_unattended(b"digraph { a }", "a.dot").unwrap_err();
    assert!(refused.contains("another file is being read"), "{refused}");
    assert!(refused.contains(&format!("holds {} of the", running.bytes())), "{refused}");
    drop(running);
}
