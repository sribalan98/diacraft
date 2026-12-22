//! An outline as an inline stencil (S-W3, vector V24). The value is decoded by the steps (forgiving Base64, raw
//! inflate, percent-decoding) and its XML compared; reading the stencil back as `Geometry` is the stencil reader's.

use std::io::Read as _;

use diacraft_mxfile::write::{Cell, Shape, style};
use diacraft_mxfile::write_file::{File, FileCell, FileLimits, Page, Wrapper, write_file};
use diacraft_mxfile::write_stencil::{Figure, Paint, Part, Segment, Stencil, StencilError, stencil_value, stencil_xml};
use diacraft_mxfile::{Limits, decode, read};

const V24_XML: &str = r#"<shape name="DiaCraft" w="100" h="50" aspect="variable" strokewidth="inherit"><background><path><move x="0" y="50"/><line x="50" y="0"/><curve x1="60" y1="0" x2="100" y2="20" x3="100" y3="50"/><close/></path></background><foreground><fillstroke/><path><move x="0" y="25"/><arc rx="50" ry="25" x-axis-rotation="0" large-arc-flag="0" sweep-flag="1" x="100" y="25"/></path><stroke/></foreground></shape>"#;

/// The inside of `stencil(…)`, as its XML and its compressed bytes.
fn unpack(value: &str) -> (Vec<u8>, String) {
    let text = value.strip_prefix("stencil(").and_then(|t| t.strip_suffix(')')).expect("stencil(…)");
    assert_eq!(text.len() % 4, 0, "padding kept");
    let bytes = decode::base64_forgiving(text).expect("Base64");
    let mut inflated = Vec::new();
    flate2::read::DeflateDecoder::new(&bytes[..]).read_to_end(&mut inflated).expect("raw DEFLATE");
    (bytes, decode::uri_decode(&inflated).expect("percent-encoded UTF-8"))
}

fn first_part() -> Part {
    Part {
        figure: Figure::Path(vec![
            Segment::Move { x: 0.0, y: 50.0 },
            Segment::Line { x: 50.0, y: 0.0 },
            Segment::Curve { x1: 60.0, y1: 0.0, x2: 100.0, y2: 20.0, x3: 100.0, y3: 50.0 },
            Segment::Close,
        ]),
        paint: Paint::FillStroke,
    }
}

fn second_part() -> Part {
    Part {
        figure: Figure::Path(vec![
            Segment::Move { x: 0.0, y: 25.0 },
            Segment::Arc { rx: 50.0, ry: 25.0, rotation: 0.0, large: false, sweep: true, x: 100.0, y: 25.0 },
        ]),
        paint: Paint::Stroke,
    }
}

fn v24() -> Stencil {
    Stencil { width: 100.0, height: 50.0, parts: vec![first_part(), second_part()] }
}

#[test]
fn v24_a_filled_path_and_a_lined_path_are_written_exactly() {
    assert_eq!(stencil_xml(&v24()).unwrap(), V24_XML);
    let value = stencil_value(&v24()).unwrap();
    assert_eq!(unpack(&value).1, V24_XML);
}

#[test]
fn v24_with_the_first_part_only_lined_there_is_no_background() {
    let mut s = v24();
    s.parts[0].paint = Paint::Stroke;
    let xml = stencil_xml(&s).unwrap();
    assert!(!xml.contains("<background>"), "{xml}");
    assert!(xml.contains(r#"strokewidth="inherit"><foreground><path><move x="0" y="50"/>"#), "{xml}");
    assert!(xml.contains("<close/></path><stroke/><path>"), "{xml}");
}

#[test]
fn s_w3_quads_ellipses_and_the_other_paints() {
    let s = Stencil {
        width: 10.004,
        height: 20.0,
        parts: vec![
            Part { figure: Figure::Ellipse { x: 0.0, y: 0.0, w: 10.0, h: 5.5 }, paint: Paint::Fill },
            Part {
                figure: Figure::Path(vec![Segment::Move { x: 0.0, y: 0.0 }, Segment::Quad { x1: 1.0, y1: 2.0, x2: 3.0, y2: f64::NAN }]),
                paint: Paint::Stroke,
            },
            Part { figure: Figure::Ellipse { x: 1.0, y: 1.0, w: 2.0, h: 2.0 }, paint: Paint::FillStroke },
        ],
    };
    assert_eq!(
        stencil_xml(&s).unwrap(),
        r#"<shape name="DiaCraft" w="10" h="20" aspect="variable" strokewidth="inherit"><background><ellipse x="0" y="0" w="10" h="5.5"/></background><foreground><fill/><path><move x="0" y="0"/><quad x1="1" y1="2" x2="3" y2="0"/></path><stroke/><ellipse x="1" y="1" w="2" h="2"/><fillstroke/></foreground></shape>"#
    );
}

#[test]
fn s_w3_parts_that_draw_nothing_are_left_out_and_a_stencil_of_none_is_empty() {
    let nothing = [
        Part { figure: Figure::Path(Vec::new()), paint: Paint::FillStroke },
        Part { figure: Figure::Path(vec![Segment::Move { x: 1.0, y: 1.0 }, Segment::Close]), paint: Paint::FillStroke },
        Part { figure: Figure::Ellipse { x: 0.0, y: 0.0, w: 0.0, h: 4.0 }, paint: Paint::FillStroke },
    ];
    let empty = Stencil { width: 10.0, height: 10.0, parts: nothing.to_vec() };
    assert_eq!(stencil_xml(&empty), Err(StencilError::Empty));
    assert_eq!(stencil_value(&empty), Err(StencilError::Empty));
    // The first figure that draws is the one that goes in the background.
    let mut s = empty;
    s.parts.push(second_part());
    s.parts.push(first_part());
    let xml = stencil_xml(&s).unwrap();
    assert!(!xml.contains("<background>"), "the first drawn part is only lined: {xml}");
    assert_eq!(xml.matches("<path>").count(), 2);
}

#[test]
fn s_w3_a_stencil_past_the_readers_budget_is_not_written() {
    let long = |n: usize| Stencil {
        width: 10.0,
        height: 10.0,
        parts: vec![Part {
            figure: Figure::Path(std::iter::once(Segment::Move { x: 0.0, y: 0.0 }).chain((0..n).map(|_| Segment::Line { x: 1.0, y: 1.0 })).collect()),
            paint: Paint::Stroke,
        }],
    };
    // 100,000 elements, S-R16: the shape, the foreground, the path, the move and the paint are five of them.
    assert!(stencil_xml(&long(99_995)).is_ok());
    assert_eq!(stencil_xml(&long(99_996)), Err(StencilError::TooLarge));
    // 4 MiB of XML.
    let wide = Stencil {
        width: 10.0,
        height: 10.0,
        parts: vec![Part {
            figure: Figure::Path(
                std::iter::once(Segment::Move { x: 0.0, y: 0.0 })
                    .chain((0..40_000).map(|_| Segment::Curve {
                        x1: -1_234_567.12,
                        y1: -1_234_567.12,
                        x2: -1_234_567.12,
                        y2: -1_234_567.12,
                        x3: -1_234_567.12,
                        y3: -1_234_567.12,
                    }))
                    .collect(),
            ),
            paint: Paint::Stroke,
        }],
    };
    assert_eq!(stencil_xml(&wide), Err(StencilError::TooLarge));
    assert_eq!(stencil_value(&wide), Err(StencilError::TooLarge));
}

#[test]
fn s_w3_a_large_repetitive_stencil_stays_within_the_ratio_a_reader_takes() {
    let s = Stencil {
        width: 10.0,
        height: 10.0,
        parts: vec![Part {
            figure: Figure::Path(
                std::iter::once(Segment::Move { x: 0.0, y: 0.0 }).chain((0..90_000).map(|_| Segment::Line { x: 1.0, y: 1.0 })).collect(),
            ),
            paint: Paint::Stroke,
        }],
    };
    let value = stencil_value(&s).unwrap();
    let (bytes, xml) = unpack(&value);
    assert!(xml.len() > 1 << 20);
    assert!(xml.len() <= bytes.len() * 200, "{} bytes in {}", xml.len(), bytes.len());
}

#[test]
fn v24_the_value_is_whole_in_a_style_and_the_reader_takes_the_file() {
    let value = stencil_value(&v24()).unwrap();
    let keys = [("shape", value.clone())];
    assert_eq!(style(&keys), format!("shape={value};"));
    let cell = FileCell {
        cell: Cell {
            id: "s1".to_owned(),
            parent: "1".to_owned(),
            label: String::new(),
            style: keys.to_vec(),
            link: None,
            shape: Shape::Vertex { x: 0.0, y: 0.0, width: 100.0, height: 50.0 },
        },
        wrapper: Wrapper::default(),
        label_place: None,
        visible: true,
    };
    let page = Page { id: "p0".to_owned(), name: "P".to_owned(), width: 850.0, height: 1100.0, scale: 1.0, cells: vec![cell], ..Page::default() };
    let file = File { pages: vec![page], ..File::default() };
    let bytes = write_file(&file, &FileLimits::default()).unwrap();
    assert!(String::from_utf8_lossy(&bytes).contains(&format!("style=\"shape={value};\"")));
    assert!(read(&bytes, &Limits::default()).is_ok());
}

#[test]
fn s_w3_lines_with_no_move_before_them_draw_nothing() {
    // The reader draws nothing of a `path` before its first `move`.
    let lines = vec![Segment::Line { x: 1.0, y: 1.0 }, Segment::Line { x: 2.0, y: 2.0 }];
    let part = |segments| Part { figure: Figure::Path(segments), paint: Paint::Stroke };
    let none = Stencil { width: 10.0, height: 10.0, parts: vec![part(lines.clone())] };
    assert_eq!(stencil_xml(&none), Err(StencilError::Empty));
    assert_eq!(stencil_value(&none), Err(StencilError::Empty));
    // A `move` that nothing follows draws nothing either, even with lines before it.
    let late = lines.iter().copied().chain([Segment::Move { x: 0.0, y: 0.0 }]).collect();
    assert_eq!(stencil_xml(&Stencil { width: 10.0, height: 10.0, parts: vec![part(late)] }), Err(StencilError::Empty));
    // Lines after a `move` are written.
    let drawn: Vec<Segment> = std::iter::once(Segment::Move { x: 0.0, y: 0.0 }).chain(lines).collect();
    assert!(stencil_xml(&Stencil { width: 10.0, height: 10.0, parts: vec![part(drawn)] }).is_ok());
}

#[test]
fn s_w3_a_box_whose_size_the_reader_would_refuse_is_not_written() {
    // The reader takes a `w` and an `h` of 0.000001 to 10,000,000; the writer keeps two decimals, so a box under 0.005 px is written as 0.
    let boxed = |width, height| Stencil { width, height, parts: vec![second_part()] };
    for (width, height) in [(0.004, 10.0), (10.0, 0.004), (0.0, 10.0), (10.0, -5.0), (f64::NAN, 10.0)] {
        assert_eq!(stencil_xml(&boxed(width, height)), Err(StencilError::Empty), "{width} by {height}");
    }
    for (width, height) in [(2.0e7, 10.0), (10.0, 2.0e7)] {
        assert_eq!(stencil_xml(&boxed(width, height)), Err(StencilError::TooLarge), "{width} by {height}");
    }
    for (width, height) in [(0.005, 10.0), (1.0e7, 10.0)] {
        let xml = stencil_xml(&boxed(width, height)).unwrap();
        assert!(!xml.contains(r#"w="0""#) && !xml.contains(r#"h="0""#), "{xml}");
    }
}

/// The read of a page holding one shape of the stencil `value`, held to `limits`.
fn read_value(value: &str, limits: &Limits) -> Result<diacraft_mxfile::Read, diacraft_mxfile::DrawioError> {
    let keys = [("shape", value.to_owned())];
    let cell = FileCell {
        cell: Cell {
            id: "s1".to_owned(),
            parent: "1".to_owned(),
            label: String::new(),
            style: keys.to_vec(),
            link: None,
            shape: Shape::Vertex { x: 0.0, y: 0.0, width: 100.0, height: 100.0 },
        },
        wrapper: Wrapper::default(),
        label_place: None,
        visible: true,
    };
    let page = Page { id: "p0".to_owned(), name: "P".to_owned(), width: 850.0, height: 1100.0, scale: 1.0, cells: vec![cell], ..Page::default() };
    let bytes = write_file(&File { pages: vec![page], ..File::default() }, &FileLimits::default()).expect("written");
    read(&bytes, limits)
}

/// One path of `curves` curves, `quads` quads, `arcs` arcs and `lines` lines after its move.
fn one_path(curves: usize, quads: usize, arcs: usize, lines: usize) -> Stencil {
    let curve = Segment::Curve { x1: 1.0, y1: 2.0, x2: 3.0, y2: 4.0, x3: 5.0, y3: 6.0 };
    let quad = Segment::Quad { x1: 1.0, y1: 2.0, x2: 3.0, y2: 4.0 };
    let arc = Segment::Arc { rx: 5.0, ry: 5.0, rotation: 0.0, large: false, sweep: true, x: 9.0, y: 9.0 };
    let segments = std::iter::once(Segment::Move { x: 0.0, y: 0.0 })
        .chain(std::iter::repeat_n(curve, curves))
        .chain(std::iter::repeat_n(quad, quads))
        .chain(std::iter::repeat_n(arc, arcs))
        .chain(std::iter::repeat_n(Segment::Line { x: 1.0, y: 1.0 }, lines))
        .collect();
    Stencil { width: 100.0, height: 100.0, parts: vec![Part { figure: Figure::Path(segments), paint: Paint::Stroke }] }
}

#[test]
fn s_w3_a_stencil_of_many_curves_is_a_row_a_curve_and_reads_as_a_stencil() {
    // The reader builds one row for a `quad` or a `curve`, so the 4 MiB and 100,000 elements of S-R16 bound a stencil before the 320,000 rows of a section do.
    let value = stencil_value(&one_path(20_000, 20_000, 0, 0)).expect("written");
    let read = read_value(&value, &Limits::default()).expect("read");
    assert!(!read.report.warnings.contains_key("drawio_stencil_too_large"), "{:?}", read.report.warnings);
    let page = read.doc.pages.get(0).expect("a page");
    let shape = page.shapes.iter().next().expect("a shape");
    let rows: usize = shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").map(|section| section.rows.len()).sum();
    assert_eq!(rows, 40_001, "the move and a row a curve");
}

#[test]
fn s_w3_a_stencil_of_more_figures_than_a_sheet_holds_is_not_written() {
    let ellipses = |n| Stencil {
        width: 100.0,
        height: 100.0,
        parts: vec![Part { figure: Figure::Ellipse { x: 1.0, y: 1.0, w: 5.0, h: 5.0 }, paint: Paint::Stroke }; n],
    };
    assert_eq!(stencil_xml(&ellipses(8_129)), Err(StencilError::TooLarge));
    let value = stencil_value(&ellipses(8_128)).expect("at the cap of figures");
    let read = read_value(&value, &Limits::default()).expect("read");
    assert!(!read.report.warnings.contains_key("drawio_stencil_too_large"), "{:?}", read.report.warnings);
    // A part that draws nothing is no figure.
    let mut with_nothing = ellipses(8_128);
    with_nothing.parts.push(Part { figure: Figure::Path(Vec::new()), paint: Paint::Stroke });
    assert!(stencil_xml(&with_nothing).is_ok());
}
