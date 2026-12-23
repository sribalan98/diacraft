//! Crafted inputs for the reader's loops: equations, handles and glue, groups, paths, and what many
//! shapes read of one thing. Each is built and held to the units its loop walks (`ReadWork`); the counts are the tests, and what they cost
//! is printed (`--nocapture`) for the report.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, CustomProp, Format, Row, Section, Text, TextPart, Value};
use diacraft_odg::{Limits, ReadReport, WriteOptions, read_partial, write_with};

use crate::ext::docfile_cost::{file_of, items};
use crate::package::flat::Flat;
use crate::support::build::{DRAWING, package, write};
use crate::support::drawing::{Drawing, cell, close, only, page, row_cell, shape};

/// The bytes of a long font family: over the length at which the reader shares a text.
const LONG: usize = 10_000;

/// A custom shape of 4 cm by 2 cm whose enhanced geometry is `attrs` (with its `>`) and `inner`.
fn custom(attrs: &str, inner: &str) -> String {
    format!(
        r#"<draw:custom-shape svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" {attrs}>{inner}</draw:enhanced-geometry></draw:custom-shape>"#
    )
}

fn equations(n: usize, formula: impl Fn(usize) -> String) -> String {
    (0..n).map(|i| format!(r#"<draw:equation draw:name="f{i}" draw:formula="{}"/>"#, formula(i))).collect()
}

/// Reads `shapes` and gives what it read and what it counted.
fn read_shapes(shapes: &str, limits: &Limits) -> (Result<diacraft_doc::Document, diacraft_odg::OdgError>, ReadReport) {
    let bytes = Drawing::a4().page(shapes).bytes();
    read_partial(&bytes, limits)
}

#[test]
fn equation_chain_cost_is_linear() {
    // 10,000 equations each naming the one before: each is evaluated once, whatever the length of the chain.
    let run = |n: usize| {
        let (result, report) = read_shapes(
            &custom(r#"draw:enhanced-path="M 0 0 L ?f0 0">"#, &equations(n, |i| if i == 0 { "1".to_owned() } else { format!("?f{}+1", i - 1) })),
            &Limits::default(),
        );
        let doc = result.expect("reads");
        eprintln!("equation chain of {n}: equations {}, ops {}, steps {}", report.work.equations, report.work.equation_ops, report.work.path_units);
        let s = only(&doc);
        let last = crate::support::drawing::cell_at(
            &s.sheet,
            &diacraft_doc::CellAddr::in_row("User", None, diacraft_doc::RowKey::name(&format!("ODFEq{}", n - 1)), "Value"),
        );
        close(crate::support::drawing::num(last), n as f64);
        (report.work.equations, report.work.equation_ops)
    };
    let (small, large) = (run(1_000), run(10_000));
    assert_eq!((small.0, large.0), (1_000, 10_000), "each equation evaluated once");
    assert!(large.1 <= 10 * small.1 + 100, "operations {} then {}", small.1, large.1);
}

#[test]
fn equation_cycle_is_an_error_not_a_hang() {
    let n = 10_000;
    // A ring: each names the next, the last the first; and a tail that reads the ring.
    let ring = equations(n, |i| format!("?f{}+1", (i + 1) % n));
    let (result, report) = read_shapes(&custom(r#"draw:enhanced-path="M 0 0 L ?f0 0">"#, &ring), &Limits::default());
    eprintln!("equation ring of {n}: equations {}", report.work.equations);
    let doc = result.expect("reads");
    assert_eq!(report.work.equations, n as u64);
    assert!(report.work.equation_steps <= 4 * n as u64, "a ring is looked at once: {}", report.work.equation_steps);
    let s = only(&doc);
    let err = |i: usize| {
        crate::support::drawing::cell_at(
            &s.sheet,
            &diacraft_doc::CellAddr::in_row("User", None, diacraft_doc::RowKey::name(&format!("ODFEq{i}")), "Value"),
        )
        .and_then(|c| c.error.clone())
    };
    assert!(err(0).as_deref() == Some("#REF!") && err(n - 1).as_deref() == Some("#REF!") && err(n / 2).as_deref() == Some("#REF!"));
    assert_eq!(row_cell(s, "Geometry", Some(0), 2, "X").and_then(|c| c.error.as_deref()), Some("#REF!"));
}

#[test]
fn a_diamond_of_equations_is_linear_and_not_two_to_the_n() {
    let n = 6_000;
    let (result, report) = read_shapes(
        &custom(
            r#"draw:enhanced-path="M 0 0 L ?f0 0">"#,
            &equations(n, |i| if i < 2 { "1".to_owned() } else { format!("(?f{}+?f{})*0.5", i - 1, i - 2) }),
        ),
        &Limits::default(),
    );
    eprintln!("diamond of {n}: equations {}, ops {}", report.work.equations, report.work.equation_ops);
    result.expect("reads");
    assert_eq!(report.work.equations, n as u64);
    assert!(report.work.equation_ops <= 12 * n as u64, "{}", report.work.equation_ops);
}

#[test]
fn one_equation_of_a_million_characters_is_read_once_in_linear_time() {
    let long = "1+".repeat(500_000) + "1";
    let (result, report) = read_shapes(&custom(r#"draw:enhanced-path="M 0 0 L ?f0 0">"#, &equations(1, |_| long.clone())), &Limits::default());
    eprintln!("an equation of {} characters: ops {}, items {}", long.len(), report.work.equation_ops, report.work.items);
    let doc = result.expect("reads");
    assert_eq!(report.work.equations, 1);
    assert!(report.work.equation_ops < 2_000_000, "{}", report.work.equation_ops);
    let s = only(&doc);
    let v = crate::support::drawing::cell_at(&s.sheet, &diacraft_doc::CellAddr::in_row("User", None, diacraft_doc::RowKey::name("ODFEq0"), "Value"));
    close(crate::support::drawing::num(v), 500_001.0);
    // Its text is kept and charged by its bytes: at least one item for each 64 of them.
    assert!(report.work.items >= 1_000_001 / 64, "{}", report.work.items);
}

#[test]
fn equations_past_ten_thousand_in_a_shape_are_too_complex() {
    let (result, _) = read_shapes(&custom(r#"draw:enhanced-path="M 0 0 L 1 1">"#, &equations(10_001, |_| "1".to_owned())), &Limits::default());
    assert_eq!(result.err().map(|e| e.class()), Some("xml_too_complex"));
    let (result, _) = read_shapes(&custom(r#"draw:enhanced-path="M 0 0 L 1 1">"#, &equations(10_000, |_| "1".to_owned())), &Limits::default());
    assert!(result.is_ok());
}

#[test]
fn many_shapes_sharing_one_long_equation_list_cost_the_list_once_for_each() {
    let list = equations(1_000, |i| if i == 0 { "logwidth".to_owned() } else { format!("?f{}*1", i - 1) });
    let run = |shapes: usize| {
        let body: String = (0..shapes).map(|_| custom(r#"draw:enhanced-path="M 0 0 L ?f999 0">"#, &list)).collect();
        let (result, report) = read_shapes(&body, &Limits::default());
        result.expect("reads");
        eprintln!("{shapes} shapes of a 1,000-equation list: equations {}, ops {}", report.work.equations, report.work.equation_ops);
        (report.work.equations, report.work.equation_ops)
    };
    let (small, large) = (run(50), run(200));
    assert_eq!((small.0, large.0), (50_000, 200_000));
    assert!(large.1 <= 4 * small.1 + 100, "ops {} then {}", small.1, large.1);
}

#[test]
fn handles_and_glue_points_that_read_equations_cost_their_own_parameters_only() {
    let n = 20_000;
    let points: String = (0..n).map(|i| format!("?f{} ?f{}", i % 50, (i + 1) % 50)).collect::<Vec<_>>().join(" ");
    let handles: String =
        (0..2_000).map(|i| format!(r#"<draw:handle draw:handle-position-x="${}" draw:handle-position-y="?f{}"/>"#, i % 10, i % 50)).collect();
    let inner = equations(50, |i| format!("$0+{i}")) + &handles;
    let (result, report) = read_shapes(
        &custom(&format!(r#"draw:modifiers="1 2 3" draw:glue-points="{points}" draw:enhanced-path="M 0 0 L ?f3 0">"#), &inner),
        &Limits::default(),
    );
    eprintln!("{n} glue points and 2,000 handles on 50 equations: equations {}, ops {}", report.work.equations, report.work.equation_ops);
    let doc = result.expect("reads");
    assert_eq!(report.work.equations, 50, "the equations are evaluated once, not for each parameter that names one");
    assert!(report.work.equation_ops < 40 * n as u64, "{}", report.work.equation_ops);
    assert_eq!(report.kept("handle"), 2_000, "a handle at a formula is kept and makes no row");
    assert!(row_cell(only(&doc), "Connection", None, 4 + n as u32 - 1, "X").is_some());
}

#[test]
fn a_million_glue_points_on_one_shape_are_refused_before_their_rows_are_made() {
    let n = 1_000_000;
    let points: String = (0..n).map(|i| format!(r#"<draw:glue-point draw:id="{}" svg:x="0cm" svg:y="0cm"/>"#, i + 4)).collect();
    let (result, report) = read_shapes(&format!(r#"<draw:rect svg:width="1cm" svg:height="1cm">{points}</draw:rect>"#), &Limits::default());
    eprintln!("a million glue points: class {:?}, items {}", result.as_ref().err().map(|e| e.class()), report.work.items);
    assert_eq!(result.err().map(|e| e.class()), Some("xml_too_complex"));
    // The listed form: a million pairs in one attribute is past the attribute cap or the section's rows, and either way a refusal.
    let attr: String = (0..n).map(|_| "1 1").collect::<Vec<_>>().join(" ");
    let (result, _) = read_shapes(&custom(&format!(r#"draw:glue-points="{attr}" draw:enhanced-path="M 0 0 L 1 1">"#), ""), &Limits::default());
    assert_eq!(result.err().map(|e| e.class()), Some("xml_too_complex"));
}

#[test]
fn many_connectors_glued_to_one_glue_point_are_one_lookup_each() {
    let n = 50_000;
    let connectors: String = (0..n)
        .map(|_| r#"<draw:connector svg:x1="0cm" svg:y1="0cm" svg:x2="1cm" svg:y2="1cm" draw:start-shape="a" draw:start-glue-point="2" draw:end-shape="a" draw:end-glue-point="5"/>"#)
        .collect();
    let shapes = format!(r#"<draw:rect xml:id="a" svg:width="1cm" svg:height="1cm"/>{connectors}"#);
    let (result, report) = read_shapes(&shapes, &Limits::default());
    eprintln!("{n} connectors on one glue point: lookups {}", report.work.name_lookups);
    let doc = result.expect("reads");
    assert_eq!(page(&doc, 0).connects.len(), 2 * n);
    // Two ends each, one lookup in the page's map for each, and nothing else looked up by name (no layers, no master pages named but one).
    assert!(report.work.name_lookups <= 2 * n as u64 + 10, "{}", report.work.name_lookups);
}

#[test]
fn connectors_glued_to_connectors_are_glued_to_shapes_and_nothing_follows_the_chain() {
    let n = 10_000;
    let mut shapes = String::from(r#"<draw:connector xml:id="c0" svg:x1="0cm" svg:y1="0cm" svg:x2="1cm" svg:y2="1cm"/>"#);
    for i in 1..n {
        shapes.push_str(&format!(
            r#"<draw:connector xml:id="c{i}" svg:x1="0cm" svg:y1="0cm" svg:x2="1cm" svg:y2="1cm" draw:start-shape="c{}" draw:start-glue-point="2"/>"#,
            i - 1
        ));
    }
    // And a ring: the first names the last.
    shapes.push_str(
        r#"<draw:connector xml:id="ring" svg:x1="0cm" svg:y1="0cm" svg:x2="1cm" svg:y2="1cm" draw:end-shape="ring" draw:end-glue-point="1"/>"#,
    );
    let (result, report) = read_shapes(&shapes, &Limits::default());
    eprintln!("{n} connectors in a chain: lookups {}", report.work.name_lookups);
    let doc = result.expect("reads");
    assert_eq!(page(&doc, 0).connects.len(), n);
    assert_eq!(report.work.name_lookups, n as u64 + 1, "one lookup for each named end: the chain's, and the ring's");
}

#[test]
fn glue_to_a_missing_shape_or_point_is_a_free_end_and_counted() {
    let n = 10_000;
    let shapes: String = (0..n)
        .map(|i| format!(r#"<draw:connector svg:x1="0cm" svg:y1="0cm" svg:x2="1cm" svg:y2="1cm" draw:start-shape="nope{i}" draw:start-glue-point="9" draw:end-shape="" draw:end-glue-point="x"/>"#))
        .collect();
    let (result, report) = read_shapes(&shapes, &Limits::default());
    let doc = result.expect("reads");
    assert!(page(&doc, 0).connects.is_empty());
    assert_eq!(report.warned("glue_target_missing"), n as u64);
    assert!(report.warnings.len() <= Limits::default().max_report_entries);
}

#[test]
fn a_group_of_a_million_shapes_is_refused_by_a_cap_in_bounded_time() {
    let shapes = format!("<draw:g>{}</draw:g>", "<draw:rect/>".repeat(1_000_000));
    let (result, report) = read_shapes(&shapes, &Limits::default());
    eprintln!("a group of a million rectangles: class {:?}, items {}", result.as_ref().err().map(|e| e.class()), report.work.items);
    assert!(result.is_err(), "past the caps");
    // Under the page's cap of shapes, the item cap ends it, a few hundred thousand shapes in.
    let shapes = format!("<draw:g>{}</draw:g>", "<draw:rect/>".repeat(900_000));
    let (result, report) = read_shapes(&shapes, &Limits::default());
    eprintln!("a group of 900,000 rectangles: class {:?}, items {}", result.as_ref().err().map(|e| e.class()), report.work.items);
    assert_eq!(result.err().map(|e| e.class()), Some("too_many_items"));
    // 50,000 read, and the group's frame is the box of its members.
    let shapes = format!(r#"<draw:g>{}</draw:g>"#, r#"<draw:rect svg:x="1cm" svg:y="1cm" svg:width="1cm" svg:height="1cm"/>"#.repeat(50_000));
    let (result, report) = read_shapes(&shapes, &Limits::default());
    let doc = result.expect("reads");
    eprintln!("a group of 50,000 rectangles: items {}", report.work.items);
    assert_eq!(only(&doc).children.len(), 50_000);
    close(crate::support::drawing::num(cell(only(&doc), "Width")), 1.0 / 2.54);
}

#[test]
fn groups_whose_members_carry_transforms_do_not_compound_them() {
    // 150 groups each carrying a transform (a group has none, R43: it is kept and read as nothing), and a turned, scaled rectangle inside.
    let depth = 150;
    let shapes = format!(
        r#"{}<draw:rect svg:width="2cm" svg:height="1cm" draw:transform="rotate (0.5235987755982988) translate (5cm 10cm)"/>{}"#,
        r#"<draw:g draw:transform="scale (2 2) translate (1cm 1cm)">"#.repeat(depth),
        "</draw:g>".repeat(depth)
    );
    let (result, report) = read_shapes(&shapes, &Limits::default());
    let doc = result.expect("reads");
    eprintln!("{depth} groups with transforms: elements {}", report.work.elements);
    let mut at = only(&doc);
    for _ in 1..depth {
        at = at.children.get(0).expect("a group inside");
    }
    let inner = at.children.get(0).expect("the rectangle");
    // The rectangle's own turn and size, whatever the groups say: the group's frame is its box, so the member is in it by its centre.
    close(crate::support::drawing::num(cell(inner, "Width")), 2.0 / 2.54);
    close(crate::support::drawing::num(cell(inner, "Angle")), 0.5235987755982988);
    assert!(report.work.elements < 20 * depth as u64 + 100, "{}", report.work.elements);
}

#[test]
fn many_subpaths_and_the_page_s_path_cap_hold_for_custom_paths() {
    // 8,188 subpaths are read and 8,189 refused.
    let path = |n: usize| format!(r#"draw:enhanced-path="{}">"#, "M 0 0 L 1 1 ".repeat(n));
    let (ok, _) = read_shapes(&custom(&path(8_188), ""), &Limits::default());
    assert!(ok.is_ok());
    let (refused, _) = read_shapes(&custom(&path(8_189), ""), &Limits::default());
    assert_eq!(refused.err().map(|e| e.class()), Some("xml_too_complex"));
    // The page's budget of path commands: two shapes of 100 commands each fit 200 and not 199; commands are the groups of parameters.
    let hundred = custom(&format!(r#"draw:enhanced-path="M 0 0 {}">"#, "L 1 1 ".repeat(99)), "");
    let limits = Limits { max_path_commands_per_page: 200, ..Limits::default() };
    let (ok, report) = read_shapes(&format!("{hundred}{hundred}"), &limits);
    assert!(ok.is_ok());
    assert_eq!(report.work.path_units, 200);
    let limits = Limits { max_path_commands_per_page: 199, ..Limits::default() };
    let (refused, _) = read_shapes(&format!("{hundred}{hundred}"), &limits);
    assert_eq!(refused.err().map(|e| e.class()), Some("xml_too_complex"));
}

#[test]
fn arcs_that_read_equations_make_a_constant_number_of_cells_each_and_are_bounded() {
    // The costliest cells a path makes: arcs whose parameters are all formulas (the end and middle points are expressions of COS, SIN and
    // SQRT). Each is charged by its text, so the item cap, and not the clock, ends a file of them.
    let n = 5_000;
    let arcs = "T ?f0 ?f1 ?f2 ?f3 0 90 ".repeat(n);
    let inner = equations(4, |i| format!("{}", 5_000 + i * 100));
    let (result, report) = read_shapes(&custom(&format!(r#"draw:enhanced-path="M 0 0 {arcs}">"#), &inner), &Limits::default());
    eprintln!("{n} arcs of formula parameters: items {}, cells {}", report.work.items, report.stats.cells);
    result.expect("reads");
    // The arcs' rows are charged: more than the plain rows alone would be.
    assert!(report.work.items > (n as u64) * 40, "{}", report.work.items);
}

#[test]
fn a_custom_shape_with_text_and_a_style_reads_its_text_block_once() {
    let (doc, _) = Drawing::a4()
        .page(
            r#"<draw:custom-shape svg:width="4cm" svg:height="2cm"><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:text-areas="0 0 21600 10800" draw:enhanced-path="M 0 0 L 1 1"/><text:p>Hi</text:p></draw:custom-shape>"#,
        )
        .read();
    let s = shape(&doc, 0, 0);
    assert!(s.text.is_some());
    close(crate::support::drawing::num(cell(s, "TxtHeight")), 1.0 / 2.54);
}

#[test]
fn a_custom_shape_reads_its_patterns_once_for_its_style_whatever_the_chain_above_it() {
    // A chain of 5,000 common styles, each the parent of the next, and 5,000 custom shapes that read `hasfill` on the deepest: the walk up
    // the chain is made for the style, once, and is at most the resolver's own depth.
    let n = 5_000;
    let chain: String = (0..n)
        .map(|i| {
            let parent = if i == 0 { String::new() } else { format!(r#" style:parent-style-name="S{}""#, i - 1) };
            format!(r#"<style:style style:name="S{i}" style:family="graphic"{parent}><style:graphic-properties draw:stroke="solid"/></style:style>"#)
        })
        .collect();
    let eq = r#"<draw:equation draw:name="f0" draw:formula="hasfill"/>"#;
    let shape = format!(
        r#"<draw:custom-shape draw:style-name="S{}" svg:width="1cm" svg:height="1cm"><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:enhanced-path="M 0 0 L ?f0 0">{eq}</draw:enhanced-geometry></draw:custom-shape>"#,
        n - 1
    );
    let run = |shapes: usize| {
        let bytes = Drawing::a4().common(&chain).page(&shape.repeat(shapes)).bytes();
        let (result, report) = read_partial(&bytes, &Limits::default());
        result.expect("reads");
        eprintln!("{shapes} custom shapes on a style {n} deep: style steps {}", report.work.style_steps);
        report.work.style_steps
    };
    let (few, many) = (run(10), run(5_000));
    assert_eq!(few, many, "no style step is made for a shape past the first on its style");
}

#[test]
fn many_shapes_of_the_costliest_presets_are_ended_by_the_item_cap_in_bounded_time() {
    // `ooxml-cloud` is the gallery's costliest outline (eleven arcs cut into cubic pieces): a preset is built once for each shape, in a box of
    // a fixed size, so a page of them costs the shape's own rows, and the item cap ends it.
    let shape = r#"<draw:custom-shape svg:width="4cm" svg:height="2cm"><draw:enhanced-geometry draw:type="ooxml-cloud" draw:modifiers="1e300"/></draw:custom-shape>"#;
    let run = |n: usize| {
        let (result, report) = read_shapes(&shape.repeat(n), &Limits::default());
        eprintln!("{n} clouds: class {:?}, items {}", result.as_ref().err().map(|e| e.class()), report.work.items);
        (result.is_ok(), report.work.items)
    };
    let (ok, items) = run(2_000);
    assert!(ok);
    // About 2,400 items a cloud, so 20,000 of them are past the 20,000,000 cap, which refuses them.
    let (ok, more) = run(20_000);
    assert!(!ok && more > 19_999_000, "{items} then {more}");
}

/// The items a row costs, from the sizes of the model's types (the reader's rule): the row behind an `Arc`, and the node of eleven cells.
fn row_items() -> u64 {
    use std::mem::size_of;
    ((16 + size_of::<diacraft_doc::Row>() + 16 + 11 * (size_of::<diacraft_doc::CellName>() + size_of::<diacraft_doc::Cell>())) as u64).div_ceil(64)
}

/// The items a section costs, from the size of its type.
fn section_items() -> u64 {
    ((16 + std::mem::size_of::<diacraft_doc::Section>() + 8) as u64).div_ceil(64)
}

/// The items the route marker costs beside its cell, from the sizes of the model's types: the section and its row behind their `Arc`s, the list of its rows
/// (room for four), the row's node of cells, its name and its place in the sheet's list of sections, by the law of the memory tests a quarter above.
fn route_marker_items() -> u64 {
    use std::mem::size_of;

    use crate::read::read_costs::{held, priced, slot};
    let node = 16 + 11 * (size_of::<diacraft_doc::CellName>() + size_of::<diacraft_doc::Cell>());
    priced(
        held(16 + size_of::<diacraft_doc::Section>())
            + held(4 * size_of::<std::sync::Arc<diacraft_doc::Row>>())
            + held(16 + size_of::<diacraft_doc::Row>())
            + held(node)
            + held(16 + "DiaCraftRoute".len())
            + slot(size_of::<std::sync::Arc<diacraft_doc::Section>>()),
    )
}

#[test]
fn a_connector_is_charged_its_route_marker_as_a_section_of_one_row() {
    // A connector with no path is a line with two route cells and `User.DiaCraftRoute`: beside four items for each cell, the marker costs a
    // section and a row, by what they keep (a section and a row by the reader's rule before, `section_items` and `row_items`).
    let read_one = |shape: &str| read_partial(&Drawing::a4().page(shape).bytes(), &Limits::default()).1;
    let line = read_one(r#"<draw:line svg:x1="1cm" svg:y1="1cm" svg:x2="3cm" svg:y2="2cm"/>"#);
    let connector = read_one(r#"<draw:connector svg:x1="1cm" svg:y1="1cm" svg:x2="3cm" svg:y2="2cm"/>"#);
    let cells = (connector.stats.cells - line.stats.cells) as u64;
    assert_eq!(cells, 3, "ShapeRouteStyle, ConLineRouteExt and the marker's value");
    // And its `.odg` data: the value that says it wrote no `draw:type` (one); the slot of the shape, the ends and the element are the line's too.
    assert_eq!(connector.work.items - line.work.items - 4 * cells, route_marker_items() + 1);
    assert!(route_marker_items() > section_items() + row_items(), "what the marker keeps is more than the reader's rule said");
}

#[test]
fn a_shape_with_a_glue_point_of_its_own_is_charged_a_connection_section_it_does_not_share() {
    // Two rectangles of one size share one section of four connection rows. A second that has a glue point cannot share it: it builds its
    // own, twenty cells and a section and four rows, in place of one item, and its glue point's row, and the glue point's element kept.
    let rect = r#"<draw:rect svg:width="1cm" svg:height="1cm"/>"#;
    let with = r#"<draw:rect svg:width="1cm" svg:height="1cm"><draw:glue-point draw:id="4" svg:x="0cm" svg:y="0cm"/></draw:rect>"#;
    let read_two = |second: &str| read_partial(&Drawing::a4().page(&format!("{rect}{second}")).bytes(), &Limits::default()).1;
    let (alone, glued) = (read_two(rect), read_two(with));
    let cells = (glued.stats.cells - alone.stats.cells) as u64;
    assert_eq!(cells, 20 + 2, "the section's twenty and the glue row's two");
    // The glue-point element kept: three items for itself, two for each of its three attributes, and its bytes at one item for 64.
    let bytes = "draw:glue-point".len() + ["draw:id", "4", "svg:x", "0cm", "svg:y", "0cm"].iter().map(|s| s.len()).sum::<usize>();
    let element = 3 + 3 * 2 + (bytes as u64).div_ceil(64);
    let own = section_items() + 4 * row_items() - 1;
    // And the two formulas of the glue point's cells (`Width*(0.5+0/10000)`), parsed for their cells and charged by their nodes, two items a node,
    // and their text.
    let parsed = glued.work.formula_nodes - alone.work.formula_nodes;
    // The glue point is also held beside its row: the slot of the row, two items for each attribute and its bytes.
    let slot = (16 + std::mem::size_of::<diacraft_doc::ExtData<diacraft_doc::OdfRow>>()).div_ceil(64) as u64;
    let held = slot + 3 * 2 + (bytes as u64 - "draw:glue-point".len() as u64).div_ceil(64);
    let extra = glued.work.items - alone.work.items - 4 * cells - (own + row_items() + element + held);
    assert!(parsed > 0 && (2 * parsed..=2 * parsed + 8).contains(&extra), "{parsed} nodes, {extra} items");
}

/// What reading `bytes` counted; the drawing must read.
fn work_of(bytes: &[u8]) -> ReadReport {
    let (result, report) = read_partial(bytes, &Limits::default());
    result.expect("reads");
    report
}

#[test]
fn putting_back_user_properties_of_one_name_and_value_looks_at_one_place_for_each() {
    // DiaCraft's data holds each property of a VSDX file as that file said it, and a save writes each into `meta.xml` too. A read puts
    // each back over one `meta.xml` property of its name and value: with many of one name and value, one place for each.
    let looked = |n: usize| {
        let mut doc = crate::write::model::document::model_write::blank(1);
        let props = Arc::make_mut(&mut doc.props);
        for _ in 0..n {
            props.custom.push(CustomProp {
                format: Format::Vsdx,
                name: Arc::from("Part"),
                value_type: Arc::from("Text"),
                value: Arc::from("same"),
                raw: diacraft_doc::RawAttrs::new(),
            });
        }
        let bytes = write_with(&doc, None, &WriteOptions::default()).expect("writes").bytes;
        let (result, report) = read_partial(&bytes, &Limits::default());
        let back = result.expect("reads");
        assert_eq!(back.props.custom.iter().filter(|c| c.format == Format::Vsdx).count(), n, "each is put back");
        assert_eq!(report.carry.gone, 0, "{:?}", report.warnings);
        report.work.places_looked_at
    };
    assert_eq!((looked(500), looked(1_000)), (500, 1_000));
}

/// A drawing of `n` rectangles that each hold a run (`span`) or a paragraph of the automatic style `style` that names a family of [`LONG`] bytes.
fn long_family(n: usize, family: &str, span: bool) -> Drawing {
    let (kind, inner) = if span {
        ("text", r#"<text:p><text:span text:style-name="T1">x</text:span></text:p>"#)
    } else {
        ("paragraph", r#"<text:p text:style-name="T1">x</text:p>"#)
    };
    let rect = format!(r#"<draw:rect svg:width="1cm" svg:height="1cm">{inner}</draw:rect>"#);
    Drawing::a4()
        .auto(&format!(
            r#"<style:style style:name="T1" style:family="{kind}"><style:text-properties fo:font-family="{}"/></style:style>"#,
            family.repeat(LONG)
        ))
        .page(&rect.repeat(n))
}

#[test]
fn a_long_font_family_is_stamped_once_however_many_shapes_show_it() {
    for span in [true, false] {
        let stamped = |n: usize| work_of(&long_family(n, "f", span).bytes()).work.stamped_bytes;
        let (some, twice) = (stamped(50), stamped(100));
        assert!(some >= LONG as u64, "run {span}: the long family is stamped: {some}");
        assert!(some <= 8 * LONG as u64, "run {span}: once, not once a shape: {some}");
        assert_eq!(twice, some, "run {span}: more shapes of the one style stamp no more");
    }
}

#[test]
fn the_read_is_charged_the_bytes_of_each_row_of_a_long_text_that_it_stamps() {
    // Two runs of two styles that name one family and differ in size: two rows, and each row's long family is stamped and charged.
    let family = "f".repeat(LONG);
    let style = |name: &str, size: u32| {
        format!(
            r#"<style:style style:name="{name}" style:family="text"><style:text-properties fo:font-family="{family}" fo:font-size="{size}pt"/></style:style>"#
        )
    };
    let runs = |names: &[&str]| -> Drawing {
        let spans: String = names.iter().map(|name| format!(r#"<text:span text:style-name="{name}">x</text:span>"#)).collect();
        Drawing::a4()
            .auto(&format!("{}{}", style("T1", 10), style("T2", 11)))
            .page(&format!(r#"<draw:rect svg:width="1cm" svg:height="1cm"><text:p>{spans}</text:p></draw:rect>"#))
    };
    let items = |names: &[&str]| work_of(&runs(names).bytes()).work.items;
    let (one, both) = (items(&["T1", "T1"]), items(&["T1", "T2"]));
    assert!(both - one >= LONG as u64 / 64, "a second row that holds the family costs its bytes: {one} then {both}");
}

/// `n` frames that each show the one SVG part `Pictures/p.svg`, whose root stands after a comment of `comment` bytes; and the part's length.
fn frames_of_one_svg(n: usize, comment: usize) -> (Vec<u8>, u64) {
    let svg = format!(r#"<!--{}--><svg xmlns="http://www.w3.org/2000/svg"/>"#, "c".repeat(comment));
    let frames: String = (0..n)
        .map(|k| format!(r#"<draw:frame draw:id="f{k}" svg:width="1cm" svg:height="1cm"><draw:image xlink:href="Pictures/p.svg"/></draw:frame>"#))
        .collect();
    let mut files = Drawing::a4().page(&frames).files();
    let length = svg.len() as u64;
    files.push(("Pictures/p.svg".to_owned(), svg.into_bytes()));
    (package(DRAWING, files), length)
}

#[test]
fn the_kind_of_a_picture_part_is_told_once_however_many_frames_show_it() {
    let scanned = |n: usize| {
        let (bytes, length) = frames_of_one_svg(n, 30_000);
        (work_of(&bytes).work.scanned_bytes, length)
    };
    let ((some, length), (twice, _)) = (scanned(100), scanned(200));
    assert_eq!((some, twice), (length, length), "the part is looked at once for all its frames");
}

/// A save of `n` rectangles that each hold a run of the font family `family`, as DiaCraft made it: the text is carried in DiaCraft's
/// data with a stamp of its formatting, which a read makes again from the rows of the markup.
fn carried_text_of_a_long_family(n: u32, family: &str) -> Vec<u8> {
    let mut doc = crate::write::model::document::model_write::blank(0);
    let mut row = Row { ix: Some(0), ..Row::default() };
    row.cells.insert(CellName::new("Font"), Cell::constant(Value::from_text(family)));
    let mut characters = Section::new("Character", None);
    characters.rows = vec![Arc::new(row)].into_iter().collect();
    for k in 0..n {
        let mut s = crate::write::shapes::write_new::rectangle(k + 1, &format!("S{k}"), (1.0 + f64::from(k % 20), 1.0, 0.5, 0.5));
        s.text = Some(Arc::new(Text { parts: vec![TextPart::Cp(0), TextPart::Chars(Arc::from("it"))], ..Text::default() }));
        Arc::make_mut(&mut s.sheet).sections.push(Arc::new(characters.clone()));
        crate::write::shapes::write_new::push_shape(&mut doc, s);
    }
    write_with(&doc, None, &WriteOptions::default()).expect("writes").bytes
}

#[test]
fn a_long_font_family_is_stamped_once_for_the_formatting_of_carried_texts() {
    let stamped = |n: u32| {
        let bytes = carried_text_of_a_long_family(n, &"f".repeat(LONG));
        let package = diacraft_odg::package::Package::read(&bytes, &Limits::default()).expect("a package");
        let content = String::from_utf8_lossy(package.part("content.xml").expect("content")).into_owned();
        assert_eq!(content.matches("diacraft:fp-format=").count(), n as usize, "each text is carried with its stamp");
        let report = work_of(&bytes);
        assert_eq!(report.warned("diacraft_stale"), 0, "{:?}", report.warnings);
        report.work.stamped_bytes
    };
    let (some, twice) = (stamped(20), stamped(40));
    assert!(some >= LONG as u64, "the long family is stamped: {some}");
    assert!(some <= 8 * LONG as u64, "once, not once a shape: {some}");
    assert_eq!(twice, some, "more shapes of the one text stamp no more");
}

/// The parts of a drawing that DiaCraft 0.2.8 saved: two rectangles whose texts name a family of more than 64 bytes, with a run in italics,
/// carried in DiaCraft's data with stamps of their formatting.
fn saved_by_0_2_8() -> Vec<u8> {
    let part = |name: &str, bytes: &str| (name.to_owned(), bytes.as_bytes().to_vec());
    write(
        Some(DRAWING),
        &[
            part("content.xml", include_str!("saved_by_0_2_8/content.xml")),
            part("styles.xml", include_str!("saved_by_0_2_8/styles.xml")),
            part("DiaCraft/document.xml", include_str!("saved_by_0_2_8/document.xml")),
            part("META-INF/manifest.xml", include_str!("saved_by_0_2_8/manifest.xml")),
        ],
    )
}

#[test]
fn a_file_saved_by_0_2_8_reads_with_its_carried_text_and_nothing_stale() {
    // The stamps a file holds are what a read makes again from the markup: the same stamps, or every such file opens as one that another
    // program changed and DiaCraft's data is left out.
    let (result, report) = read_partial(&saved_by_0_2_8(), &Limits::default());
    let doc = result.expect("reads");
    assert_eq!(report.warned("diacraft_stale"), 0, "{:?}", report.warnings);
    assert!(report.work.stamped_bytes > 0, "the carried texts are judged by their stamps");
    let page = doc.pages.get(0).expect("a page");
    assert_eq!(page.shapes.len(), 2);
    for shape in page.shapes.iter() {
        let family = row_cell(shape, "Character", None, 0, "Font").and_then(|c| c.value.as_ref()).map(Value::text);
        assert_eq!(family.map(str::len), Some(102), "the family: {family:?}");
    }
}

/// An element kept whole costs the same wherever it is kept: at least three items for each element in it, in DiaCraft's document file, in a
/// flat drawing's extension and in the text a style carries.
#[test]
fn an_element_kept_whole_costs_the_same_price_wherever_it_is_kept() {
    const N: usize = 400;
    let file = |child: &str, n: usize| file_of(&format!("<diacraft:{child}><x>{}</x></diacraft:{child}>", "<y/>".repeat(n)));
    let flat = |n: usize| {
        let mut flat = Flat::of(&Drawing::a4().page(""));
        flat.tail = format!(r#"<diacraft:Data diacraft:version="1">{}</diacraft:Data>"#, "<y/>".repeat(n));
        flat.read().1.work.items
    };
    let carried = |n: usize| {
        let text = format!("&lt;Text&gt;{}&lt;/Text&gt;", "&lt;y/&gt;".repeat(n));
        let style = format!(
            r#"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties diacraft:version="1" diacraft:id="4" diacraft:text="{text}"/></style:style>"#
        );
        let shape = r#"<draw:rect draw:style-name="gr1" svg:x="1cm" svg:y="1cm" svg:width="2cm" svg:height="1cm"/>"#;
        Drawing::a4().auto(&style).page(shape).read().1.work.items
    };
    for (what, grown) in [
        ("the document's data", items(&file("data", N)) - items(&file("data", 0))),
        ("the window settings", items(&file("windows", N)) - items(&file("windows", 0))),
        ("a flat drawing's extension", flat(N) - flat(0)),
        ("the text a style carries", carried(N) - carried(0)),
    ] {
        assert!(grown >= 3 * N as u64, "{what}: {N} elements cost {grown} items, fewer than three each");
    }
}

/// A long list in a style's data is walked by each caption that takes the style, and copied and walked once more for the flips it may say of a caption a connector
/// can name, one with an id.
#[test]
fn a_long_list_in_the_data_of_a_style_is_charged_for_each_caption_that_reads_it() {
    const SPACES: usize = 64_000;
    let style = format!(
        r#"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:fill="none" diacraft:version="1" diacraft:gone="c.FlipX{}"/></style:style>"#,
        " ".repeat(SPACES)
    );
    let caption = |n: usize| {
        format!(
            r#"<draw:caption xml:id="c{n}" draw:style-name="gr1" svg:x="1cm" svg:y="1cm" svg:width="2cm" svg:height="1cm"><text:p/></draw:caption>"#
        )
    };
    let items = |captions: usize| Drawing::a4().auto(&style).page(&(0..captions).map(caption).collect::<String>()).read().1.work.items;
    let each = items(2) - items(1);
    // The list walked for the shape and again for its flips, searched for the word, and copied: four times its bytes in lines of 64.
    assert!(each >= 4 * (SPACES as u64 / 64), "a caption costs {each} items");
}
