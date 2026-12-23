//! The law of the fuzz target `mxfile_page` (`fuzz/src/page.rs`, included below), held to a seed corpus and to random bytes by the reader's own tests, so that every input the target
//! crashed on is replayed here through the very same code (add it to `CRASHES`, with the commit that fixed it), and so that the law is checked on every run of the suite and not only by
//! the fuzzer.

#[path = "../../../../../crates/mxfile/fuzz/src/page.rs"]
pub(crate) mod law;

use proptest::prelude::*;

/// Inputs the target crashed on, each with what it was.
const CRASHES: &[(&str, &[u8])] = &[];

/// The seeds: one of each mode, a page of a group of every kind of shape, and what a hostile one does.
fn seeds() -> Vec<Vec<u8>> {
    let with = |mode: u8, text: &str| -> Vec<u8> {
        let mut v = vec![mode];
        v.extend(text.bytes());
        v
    };
    // Six bytes a cell: a style, a parent, two numbers, flags and a label.
    let every_shape: Vec<u8> = (0..36u8).flat_map(|s| [s, 0, s, 3, 2, 1]).collect();
    let nested: Vec<u8> = (0..60u8).flat_map(|i| [i % 36, 4, i, 3, 2, 0]).collect();
    let hostile: Vec<u8> = (0..120u8).flat_map(|i| [i, i.wrapping_mul(7), i.wrapping_mul(13), 255 - i, i.wrapping_mul(31), i]).collect();
    let mut one = vec![1];
    one.extend(&every_shape);
    let mut two = vec![2, 7];
    two.extend(&nested);
    let mut three = vec![3, 200];
    three.extend(&hostile);
    vec![
        with(0, "<mxCell id=\"2\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"1\" y=\"2\" width=\"30\" height=\"40\" as=\"geometry\"/></mxCell>"),
        with(
            0,
            "<mxCell id=\"2\" vertex=\"1\" style=\"shape=hexagon;size=0.4\" parent=\"1\"><mxGeometry x=\"-9999\" y=\"1e9\" width=\"30\" height=\"-4\" as=\"geometry\"/></mxCell>",
        ),
        with(0, "<UserObject id=\"3\" label=\"x\"><mxCell vertex=\"1\" parent=\"1\"/></UserObject><mxCell id=\"e\" edge=\"1\" parent=\"1\"/>"),
        one,
        two,
        three,
        vec![1, 0, 0, 0, 0, 0, 0],
        vec![2],
        vec![3],
        vec![],
        vec![255; 64],
        vec![1; 1000],
        with(4, "\0<shape><foreground><rect x=\"0\" y=\"0\" w=\"10\" h=\"10\"/><fillstroke/></foreground></shape>"),
        stencil_seed(1),
        stencil_seed(2),
    ]
}

/// A seed of mode 4 that is a recipe of figures, paints and commands.
fn stencil_seed(s: u8) -> Vec<u8> {
    let mut v = vec![4, s.wrapping_mul(2).wrapping_add(1)];
    v.extend((0..=255u8).map(|i| i.wrapping_mul(s.wrapping_add(6))));
    v
}

#[test]
fn the_seeds_hold_the_law() {
    for seed in seeds() {
        law::check(&seed);
    }
}

/// A recipe that reaches nothing is a fuzz target that tests nothing: the recipe of every shape and of a nest of groups reads to a drawing with the shapes in it, the stand-ins counted, the
/// layers made and the effects dropped.
#[test]
fn the_recipe_reaches_the_mapping_and_not_only_the_file() {
    let every_shape: Vec<u8> = (0..36u8).flat_map(|s| [s, 0, s, 3, 2, 1]).collect();
    let read = diacraft_mxfile::read(law::recipe_page(&every_shape).as_bytes(), &diacraft_mxfile::Limits::default()).unwrap();
    let shapes: usize = read.doc.pages.get(0).map_or(0, |p| p.shapes.len());
    assert!(shapes >= 20, "{shapes} shapes");
    for class in ["drawio_shape_approximated", "drawio_effect_dropped", "drawio_style_keys_ignored", "drawio_style_bad_value"] {
        assert!(read.report.warnings.contains_key(class), "{class}: {:?}", read.report.warnings.keys().collect::<Vec<_>>());
    }
    assert!(read.doc.pages.get(0).is_some_and(|p| p.sheet.sections.iter().any(|s| s.name.as_str() == "Layer")), "the second layer's row");
    let nested: Vec<u8> = (0..60u8).flat_map(|i| [i % 36, 4, i, 3, 2, 0]).collect();
    let read = diacraft_mxfile::read(law::recipe_page(&nested).as_bytes(), &diacraft_mxfile::Limits::default()).unwrap();
    let mut deepest = 0;
    let mut stack: Vec<(std::sync::Arc<diacraft_doc::Shape>, usize)> = read.doc.pages.get(0).unwrap().shapes.iter().map(|s| (s.clone(), 1)).collect();
    while let Some((shape, depth)) = stack.pop() {
        deepest = deepest.max(depth);
        stack.extend(shape.children.iter().map(|c| (c.clone(), depth + 1)));
    }
    assert!(deepest >= 3, "groups nest: {deepest}");
}

/// The recipe produces both glued and unresolved connector ends.
#[test]
fn the_recipe_reaches_the_connectors_and_their_glue() {
    // Six bytes a cell: a style, a parent, two numbers, flags and a label. A flags byte that is a multiple of 7 is a connector; its source is the cell the label byte's high bits name
    // from its own place (here the next cell), and its target the one the second number's do (the cell after that). The cells between are shapes, and some are the children of a connector.
    let cells: Vec<u8> = (0..120u8)
        .flat_map(|i| if i % 3 == 0 { [28 + i % 8, 0, 4, 16, 0, 8] } else { [i % 28, if i % 5 == 0 { 4 } else { 0 }, 0, 3, 9, 0] })
        .collect();
    let read = diacraft_mxfile::read(law::recipe_page(&cells).as_bytes(), &diacraft_mxfile::Limits::default()).unwrap();
    let page = read.doc.pages.get(0).unwrap();
    let mut connectors = 0;
    let mut stack: Vec<std::sync::Arc<diacraft_doc::Shape>> = page.shapes.iter().cloned().collect();
    while let Some(shape) = stack.pop() {
        connectors += usize::from(shape.sheet.cells.contains_key("BeginX"));
        stack.extend(shape.children.iter().cloned());
    }
    assert!(connectors >= 20, "{connectors} connectors");
    assert!(page.connects.len() >= 10, "{} Connect rows", page.connects.len());
    assert!(read.report.warnings.contains_key("drawio_end_unresolved"), "{:?}", read.report.warnings.keys().collect::<Vec<_>>());
    law::check(&[vec![1, 0], cells].concat());
}

/// A right-angle connector with two placed ends keeps its label. With no waypoint the engine gets the connector and its label anchor to route.
#[test]
fn the_recipe_reaches_route_candidates_and_their_labels() {
    for (flags, should_route) in [(0, false), (14, true)] {
        // The connector's label byte selects "x" and the next cell as source; 16 selects the cell after that as target.
        let cells = [28, 0, 4, 16, flags, 11, 0, 0, 0, 3, 2, 0, 0, 0, 0, 3, 2, 0];
        let read = diacraft_mxfile::read(law::recipe_page(&cells).as_bytes(), &diacraft_mxfile::Limits::default()).unwrap();
        let page = read.doc.pages.get(0).unwrap();
        let edge = page.shapes.iter().find(|s| s.sheet.cells.contains_key("BeginX")).unwrap();
        let text = edge.text.as_ref().expect("the connector label");
        assert!(text.parts.iter().any(|p| matches!(p, diacraft_doc::TextPart::Chars(s) if s.as_ref() == "x")));
        assert_eq!(read.report.to_route.len(), usize::from(should_route), "flags {flags}");
        if should_route {
            let routed = &read.report.to_route[0];
            assert_eq!((routed.page, routed.id), (0, edge.id));
            assert!(routed.label.is_some(), "the route carries the connector label's anchor");
        }
    }
}

#[test]
fn every_input_that_crashed_the_target_holds_the_law() {
    for (what, input) in CRASHES {
        eprintln!("{what}");
        law::check(input);
    }
}

#[test]
fn every_byte_of_every_mode_and_a_sweep_of_recipes_hold_the_law() {
    for mode in 0..=255u8 {
        law::check(&[mode]);
    }
    for a in (0..=255u8).step_by(17) {
        for b in (0..=255u8).step_by(19) {
            for mode in 0..4u8 {
                law::check(&[mode, a, a, b, a ^ b, b.wrapping_add(a), a, 9, b, 3, a.wrapping_mul(3), b, 17, a, b ^ 0x55, 4, 9, 1, 2, 3, 4, 5, 6]);
            }
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 250, ..ProptestConfig::default() })]

    /// Any bytes, in any mode.
    #[test]
    fn any_bytes_hold_the_page_law(data in proptest::collection::vec(any::<u8>(), 0..2048)) {
        law::check(&data);
    }

    /// A recipe of cells, plain, compressed and with settings: any six bytes make a cell.
    #[test]
    fn a_recipe_of_cells_holds_the_page_law(mode in 1u8..4, s in any::<u8>(), data in proptest::collection::vec(any::<u8>(), 0..900)) {
        let mut input = vec![mode, s];
        input.extend(data);
        law::check(&input);
    }
}

/// The recipe of a stencil reaches the builder: paths of every row kind, not only refusals of its XML.
#[test]
fn the_stencil_recipe_reaches_the_builder() {
    let mut kinds = std::collections::BTreeSet::new();
    let mut drawn = 0;
    for s in 0..64u8 {
        let bytes: Vec<u8> = (0..=255u8).map(|i| i.wrapping_mul(s.wrapping_add(1)).wrapping_add(s)).collect();
        let page = law::stencil_page(&law::stencil_recipe(&bytes), s);
        let read = diacraft_mxfile::read(page.as_bytes(), &diacraft_mxfile::Limits::default()).unwrap();
        for shape in read.doc.pages.get(0).unwrap().shapes.iter() {
            for section in shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry") {
                kinds.extend(section.rows.iter().filter_map(|r| r.row_type.as_deref().map(str::to_owned)));
                drawn += 1;
            }
        }
    }
    assert!(drawn > 64, "{drawn} sections");
    for kind in ["MoveTo", "LineTo", "EllipticalArcTo", "Ellipse"] {
        assert!(kinds.contains(kind), "{kind}: {kinds:?}");
    }
}
