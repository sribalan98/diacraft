use super::*;

fn drawn(text: &str) -> (Document, Imported) {
    read(text.as_bytes(), "charts/Plan one.MMD", 1 << 30).unwrap_or_else(|refusal| panic!("{refusal:?}"))
}

#[test]
fn a_flowchart_is_told_by_the_end_of_its_name() {
    for yes in ["a.mmd", "/x/y.MERMAID", "C:\\a.b.Mmd"] {
        assert!(is_named(yes) && is_ours(yes, b"graph") && !is_ours(yes, b"PK\x03\x04"), "{yes}");
        assert_eq!(crate::import::file_limit(yes, b"graph"), Some(diacraft_mermaid::MAX_FILE_BYTES as u64));
    }
    for no in ["mmd", ".mmd", "a.mmdx", "a.mmd.txt", "a.md", ""] {
        assert!(!is_named(no), "{no}");
    }
}

#[test]
fn the_drawing_is_called_after_its_file_and_the_card_names_it() {
    let (doc, imported) = drawn("graph\nA");
    assert_eq!((doc.title.as_ref(), imported.name.as_str()), ("Plan one", "Plan one.MMD"));
}

/// A label of several lines stays inside the line of each of the three outlines that come to a point or round.
#[test]
fn a_label_of_several_lines_is_inside_a_decision_a_circle_and_a_triangle() {
    let label = "Does the order hold\nmore than one line\nand a total above\nthe limit of today";
    let html = label.replace('\n', "<br>");
    let (doc, _) = drawn(&format!("graph\nA{{{html}}}\nB(({html}))\nC@{{ shape: tri, label: \"{html}\" }}"));
    let resolver = diacraft_doc::Resolver::new(&doc);
    let page = doc.pages.get(0).unwrap();
    for (name, points, holds) in [("A", 8.0, 1.0), ("B", 10.0, 0.0), ("C", 10.0, 2.0)] {
        let shape = page.shapes.iter().find(|shape| shape.name.as_deref() == Some(name)).unwrap();
        let at = diacraft_doc::SheetRef::Shape(doc.find_shape(diacraft_doc::Owner::Page(page.id), shape.id).unwrap());
        let number = |cell: &str| {
            let found = resolver.resolve(&at, &diacraft_doc::CellAddr::direct(cell)).unwrap();
            found.value.cell.and_then(|cell| cell.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap()
        };
        let letters = crate::graphpage::lettering::Letters { size: points, ..crate::graphpage::lettering::Letters::USUAL };
        let size = crate::graphpage::lettering::Ruler::new().size(&crate::graphpage::lettering::paragraphs(label), &letters);
        let (x, y) = (size.0 / number("Width"), size.1 / number("Height"));
        let reach = if holds == 0.0 { x.hypot(y) } else { holds * x + y };
        assert!((0.6..=1.0 + 1e-6).contains(&reach), "{name}: {reach}, {size:?}");
    }
}

#[test]
fn a_file_with_another_name_is_left_to_the_next_reader() {
    assert!(read_unattended(b"graph\nA", "a.txt").unwrap().is_none());
    assert!(read_unattended(b"PK\x03\x04", "a.mmd").unwrap().is_none());
    assert!(read_unattended(b"graph\nA", "a.mmd").unwrap().is_some());
    assert!(read_unattended(b"pie\n\"a\": 1", "a.mmd").unwrap_err().contains("Mermaid pie diagram"));
}

#[test]
fn a_drawing_there_is_no_memory_for_is_refused_in_words() {
    let text = format!("graph\n{}", (0..200).map(|at| format!("n{at}\n")).collect::<String>());
    let refused = read(text.as_bytes(), "a.mmd", 1 << 20).unwrap_err();
    assert!(matches!(refused, Refusal::NoMemory), "{refused:?}");
    let said = refused.said("a.mmd", &HeldMemory::default(), 0);
    assert_eq!(said, "a.mmd is a Mermaid flowchart DiaCraft cannot read: the drawing needs more memory than is left.");
    assert!(is_refusal("a.mmd", &said) && !is_refusal("a.txt", &said) && !is_refusal("a.mmd", "the part a.mmd is a Mermaid file"));
    assert!(refused.said_of_a_paste().contains("so nothing was pasted"));
}
