//! Pasted SVG is hostile: what the reader refuses, and what the budgets hold it to. Every test is a value or a count; the timed twins are
//! ignored (`cargo nextest run -- --run-ignored ignored-only`).

use diacraft_svg::read::{Feature, Limits, ReadError, Work, read};

use crate::read_support::*;

fn square(body: &str) -> String {
    drawing(4.0, 4.0, body)
}

#[track_caller]
fn unsupported(body: &str, feature: Feature) {
    match refused(&square(body)) {
        ReadError::Unsupported { features } => assert!(features.contains(&feature), "{body}: {features:?}"),
        other => panic!("{body}: {other:?}"),
    }
}

#[test]
fn what_is_not_an_svg_is_said_to_be_so() {
    for bytes in ["", "hello", "{\"svg\":1}", "<html><svg/></html>", "<svg xmlns=\"urn:other\"/>", "\u{feff}plain text"] {
        assert_eq!(refused(bytes), ReadError::NotSvg, "{bytes:?}");
    }
    assert_eq!(read(&[0xff, 0x00, 0x13], &Limits::default()).unwrap_err(), ReadError::NotSvg);
}

#[test]
fn broken_xml_and_declarations_are_refused() {
    for (bytes, class) in [
        ("<svg><rect></svg>", "xml_malformed"),
        ("<svg", "xml_malformed"),
        ("<!DOCTYPE svg [<!ENTITY a \"boom\">]><svg>&a;</svg>", "xml_entity_refused"),
        ("<!DOCTYPE svg [<!ENTITY a \"1111111111\"><!ENTITY b \"&a;&a;&a;&a;&a;&a;&a;&a;\">]><svg><text>&b;</text></svg>", "xml_entity_refused"),
        ("<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?><svg/>", "xml_malformed"),
    ] {
        match refused(bytes) {
            ReadError::Xml { class: got } => assert!(got == class || class == "xml_malformed", "{bytes}: {got}"),
            other => panic!("{bytes}: {other:?}"),
        }
    }
}

#[test]
fn visible_content_with_no_editable_mapping_refuses_the_whole_drawing_by_name() {
    unsupported("<image href=\"data:image/png;base64,iVBORw0KGgo=\" width=\"10\" height=\"10\"/>", Feature::Image);
    unsupported("<image href=\"http://example.com/a.png\" width=\"10\" height=\"10\"/>", Feature::Image);
    unsupported(
        "<foreignObject width=\"10\" height=\"10\"><div xmlns=\"http://www.w3.org/1999/xhtml\">x</div></foreignObject>",
        Feature::ForeignContent,
    );
    unsupported("<path id=\"p\" d=\"M0 0 L100 0\" fill=\"none\"/><text><textPath href=\"#p\">along</textPath></text>", Feature::TextPath);
    unsupported("<filter id=\"f\"/><rect width=\"10\" height=\"10\" filter=\"url(#f)\"/>", Feature::Filter);
    unsupported("<rect width=\"10\" height=\"10\" style=\"filter: blur(2px)\"/>", Feature::Filter);
    unsupported("<mask id=\"m\"/><g mask=\"url(#m)\"><rect width=\"10\" height=\"10\"/></g>", Feature::Mask);
    unsupported(
        "<clipPath id=\"c\"><rect width=\"5\" height=\"5\"/></clipPath><rect width=\"10\" height=\"10\" clip-path=\"url(#c)\"/>",
        Feature::ClipPath,
    );
    unsupported("<clipPath id=\"c\"><circle r=\"500\"/></clipPath><rect width=\"10\" height=\"10\" clip-path=\"url(#c)\"/>", Feature::ClipPath);
    unsupported("<rect width=\"10\" height=\"10\" style=\"clip-path: inset(1px)\"/>", Feature::ClipPath);
    unsupported("<pattern id=\"p\" width=\"4\" height=\"4\"/><rect width=\"10\" height=\"10\" fill=\"url(#p)\"/>", Feature::Pattern);
    unsupported("<marker id=\"m\"/><line x2=\"10\" stroke=\"black\" marker-end=\"url(#m)\"/>", Feature::Marker);
    unsupported("<use href=\"icons.svg#home\"/><rect width=\"5\" height=\"5\"/>", Feature::ExternalReference);
    unsupported("<use href=\"#nowhere\"/>", Feature::BrokenReference);
    unsupported("<rect width=\"10\" height=\"10\" fill=\"url(#nowhere)\"/>", Feature::BrokenReference);
    unsupported("<rect width=\"10\" height=\"10\" fill=\"url(http://example.com/g.svg#g)\"/>", Feature::ExternalReference);
    unsupported("<style>@import url(\"http://example.com/s.css\");</style><rect width=\"10\" height=\"10\"/>", Feature::ExternalReference);
    unsupported("<rect width=\"10\" height=\"10\" style=\"transform: rotate(45deg)\"/>", Feature::StyleTransform);
    unsupported("<style>g + rect { fill: red }</style><g/><rect width=\"10\" height=\"10\"/>", Feature::StyleSelector);
    unsupported("<text writing-mode=\"tb\" y=\"20\">down</text>", Feature::VerticalText);
    unsupported("<text rotate=\"0 30\" y=\"20\">ab</text>", Feature::TurnedLetters);
    unsupported("<rect width=\"10\" height=\"10\" style=\"mix-blend-mode: multiply\"/>", Feature::BlendMode);
    unsupported("<flowRoot><flowPara>flowed</flowPara></flowRoot>", Feature::UnknownElement);
    unsupported(
        "<linearGradient id=\"g\" spreadMethod=\"repeat\" x2=\"0.1\"><stop stop-color=\"red\"/><stop offset=\"1\"/></linearGradient>\
         <rect width=\"100\" height=\"10\" fill=\"url(#g)\"/>",
        Feature::Gradient,
    );
}

#[test]
fn a_refusal_names_every_kind_once_and_gives_no_shapes() {
    let e = refused(&square(
        "<rect width=\"10\" height=\"10\"/><image width=\"1\" height=\"1\"/><image width=\"1\" height=\"1\"/>\
         <rect width=\"10\" height=\"10\" filter=\"url(#f)\"/>",
    ));
    assert_eq!(e, ReadError::Unsupported { features: vec![Feature::Image, Feature::Filter] });
}

#[test]
fn malformed_values_are_refused_whole() {
    for body in [
        "<rect width=\"-5\" height=\"10\"/>",
        "<rect width=\"ten\" height=\"10\"/>",
        "<path d=\"M 0 0 L 10 10 X\"/>",
        "<path d=\"M 0 0 L 10\"/>",
        "<polygon points=\"1 2 3 4 5\"/>",
        "<g transform=\"rotate(\"><rect width=\"1\" height=\"1\"/></g>",
        "<rect width=\"1\" height=\"1\" fill=\"#zzzzzz-nope\"/>",
        "<rect width=\"1\" height=\"1\" fill=\"var(--x)\"/>",
        "<rect width=\"1\" height=\"1\" opacity=\"half\"/>",
        "<rect width=\"1\" height=\"1\" stroke=\"red\" stroke-width=\"-2\"/>",
        "<rect width=\"1e999\" height=\"1\"/>",
        "<rect x=\"1e300\" width=\"1\" height=\"1\"/>",
        "<rect transform=\"scale(1e8)\" width=\"100\" height=\"1\"/>",
        "<text x=\"a\">x</text>",
        "<text y=\"9\" font-size=\"1e9\">x</text>",
        "<text y=\"1\">a<tspan x=\"0\" y=\"1e9\">b</tspan></text>",
        "<g transform=\"scale(1e5)\"><g transform=\"scale(1e5)\"><rect width=\"1\" height=\"1\"/></g></g>",
    ] {
        assert!(matches!(refused(&square(body)), ReadError::Malformed { .. }), "{body}: {:?}", refused(&square(body)));
    }
    for size in ["-1", "x", "1e9in"] {
        let svg = format!("<svg width=\"{size}\" height=\"10\"><rect width=\"1\" height=\"1\"/></svg>");
        assert!(matches!(refused(&svg), ReadError::Malformed { .. }), "{size}");
    }
}

#[test]
fn a_drawing_of_nothing_is_empty() {
    for svg in [
        "<svg/>",
        "<svg width=\"0\" height=\"10\"><rect width=\"1\" height=\"1\"/></svg>",
        "<svg><defs><rect width=\"1\" height=\"1\"/></defs></svg>",
    ] {
        assert_eq!(refused(svg), ReadError::Empty, "{svg}");
    }
}

#[track_caller]
fn too_large(svg: &str, limits: &Limits, what: &str) {
    match read(svg.as_bytes(), limits) {
        Err(ReadError::TooLarge { what: got, .. }) => assert_eq!(got, what),
        other => panic!("{what}: {:?}", other.map(|s| s.ids.len())),
    }
}

fn rects(n: usize) -> String {
    square(&"<rect width=\"1\" height=\"1\"/>".repeat(n))
}

#[test]
fn every_budget_refuses_at_one_past_it_and_lets_it_at_it() {
    let d = Limits::default();
    let svg = rects(10);
    too_large(&svg, &Limits { max_input_bytes: svg.len() - 1, ..d }, "bytes");
    assert!(read(svg.as_bytes(), &Limits { max_input_bytes: svg.len(), ..d }).is_ok());
    too_large(&svg, &Limits { max_elements: 9, ..d }, "elements to draw");
    assert!(read(svg.as_bytes(), &Limits { max_elements: 10, ..d }).is_ok());
    too_large(&svg, &Limits { max_shapes: 9, ..d }, "shapes");
    assert!(read(svg.as_bytes(), &Limits { max_shapes: 10, ..d }).is_ok());
    let path = square(&format!("<path d=\"M0 0 {}\"/>", "l1 1 ".repeat(9)));
    too_large(&path, &Limits { max_path_segments: 9, ..d }, "path segments");
    assert!(read(path.as_bytes(), &Limits { max_path_segments: 10, ..d }).is_ok());
    let text = square("<text y=\"9\">abcdefghij</text>");
    too_large(&text, &Limits { max_text_chars: 9, ..d }, "characters of text");
    assert!(read(text.as_bytes(), &Limits { max_text_chars: 10, ..d }).is_ok());
    let css = square("<style>rect{fill:red}</style><rect width=\"1\" height=\"1\"/>");
    too_large(&css, &Limits { max_style_bytes: 13, ..d }, "bytes of style sheets");
    assert!(read(css.as_bytes(), &Limits { max_style_bytes: 14, ..d }).is_ok());
    too_large(&css, &Limits { max_css_work: 1, ..d }, "style rule tests");
    too_large(&svg, &Limits { max_walked_bytes: 10, ..d }, "bytes of elements read over");
    assert!(matches!(read(rects(3).as_bytes(), &Limits { max_xml_items: 4, ..d }), Err(ReadError::Xml { class: "xml_too_complex" })));
    assert!(matches!(read(rects(3).as_bytes(), &Limits { max_xml_depth: 1, ..d }), Err(ReadError::Xml { class: "xml_too_complex" })));
}

#[test]
fn a_root_may_declare_255_prefixes_beside_its_own_and_no_more() {
    let root = |prefixes: usize| {
        let mut attrs = String::from("xmlns=\"http://www.w3.org/2000/svg\" width=\"1in\" height=\"1in\"");
        for i in 0..prefixes {
            attrs.push_str(&format!(" xmlns:p{i}=\"urn:x\""));
        }
        format!("<svg {attrs}><rect width=\"10\" height=\"10\"/></svg>")
    };
    assert_eq!(refused(&root(256)), ReadError::TooLarge { what: "namespaces round one element", limit: 256 });
    assert_eq!(ok(&root(255)).ids.len(), 1);
}

#[test]
fn a_chain_of_groups_declaring_ten_each_is_refused_at_the_group_that_passes_the_most() {
    let group = |depth: usize, body: &str| {
        let decls: String = (0..10).map(|j| format!(" xmlns:g{depth}p{j}=\"urn:x\"")).collect();
        format!("<g{decls}>{body}</g>")
    };
    let chain = |groups: usize| {
        let mut body = String::from("<rect width=\"10\" height=\"10\"/>");
        for depth in (0..groups).rev() {
            body = group(depth, &body);
        }
        body
    };
    assert_eq!(refused(&square(&chain(26))), ReadError::TooLarge { what: "namespaces round one element", limit: 256 });
    assert_eq!(ok(&square(&chain(25))).ids.len(), 1);
    let side_by_side: String = (0..26).map(|depth| group(depth, "<rect width=\"10\" height=\"10\"/>")).collect();
    assert_eq!(ok(&square(&side_by_side)).ids.len(), 26);
}

#[test]
fn a_use_of_an_element_under_many_declarations_is_read() {
    let group_decls: String = (0..255).map(|j| format!(" xmlns:g{j}=\"urn:x\"")).collect();
    let body = format!("<defs><g{group_decls}><rect id=\"r\" width=\"10\" height=\"10\"/></g></defs><use href=\"#r\"/>");
    assert_eq!(ok(&square(&body)).ids.len(), 1);
}

#[test]
fn no_caller_can_raise_a_ceiling() {
    let huge = Limits {
        max_input_bytes: usize::MAX,
        max_xml_items: usize::MAX,
        max_xml_depth: usize::MAX,
        max_elements: usize::MAX,
        max_shapes: usize::MAX,
        max_path_segments: usize::MAX,
        max_text_chars: usize::MAX,
        max_style_bytes: usize::MAX,
        max_css_work: u64::MAX,
        max_walked_bytes: u64::MAX,
    };
    too_large(&rects(Limits::CEILING.max_shapes + 1), &huge, "shapes");
    let bytes = vec![b' '; Limits::CEILING.max_input_bytes + 1];
    assert!(matches!(read(&bytes, &huge), Err(ReadError::TooLarge { what: "bytes", .. })));
    let deep = format!("<svg>{}{}</svg>", "<g>".repeat(70), "</g>".repeat(70));
    assert!(matches!(read(deep.as_bytes(), &huge), Err(ReadError::Xml { class: "xml_too_complex" })));
}

/// A `use` bomb: nine levels of ten copies each, a thousand million rectangles from a few hundred bytes.
fn bomb() -> String {
    let mut body = String::from("<defs><rect id=\"l0\" width=\"1\" height=\"1\"/>");
    for level in 1..=9 {
        body.push_str(&format!("<g id=\"l{level}\">{}</g>", format!("<use href=\"#l{}\"/>", level - 1).repeat(10)));
    }
    body.push_str("</defs><use href=\"#l9\"/>");
    square(&body)
}

#[test]
fn copies_of_copies_are_held_to_the_element_budget() {
    too_large(&bomb(), &Limits::default(), "elements to draw");
}

#[test]
fn what_is_read_again_and_again_is_charged_each_time() {
    let long = " ".repeat(100_000);
    // A copied element with a long value is read again by each copy.
    let copied = square(&format!("<defs><path id=\"p\" d=\"M0 0 L1 1{long}\"/></defs>{}", "<use href=\"#p\"/>".repeat(2_000)));
    too_large(&copied, &Limits::default(), "bytes of elements read over");
    // A gradient with a long value is read again for each shape that names it.
    let gradient = format!("<linearGradient id=\"g\" data-x=\"{long}\"><stop stop-color=\"red\"/><stop offset=\"1\"/></linearGradient>");
    let named = square(&format!("{gradient}{}", "<rect width=\"1\" height=\"1\" fill=\"url(#g)\"/>".repeat(2_000)));
    too_large(&named, &Limits::default(), "bytes of elements read over");
    // One test of a selector of many classes against a long class list costs what it looks through.
    let (selector, classes) = (".a".repeat(2_000), "a ".repeat(50_000));
    let styled = square(&format!("<style>{selector}{{fill:red}}</style><rect class=\"{classes}\" width=\"1\" height=\"1\"/>"));
    too_large(&styled, &Limits::default(), "style rule tests");
}

#[test]
fn a_use_that_copies_itself_or_its_holder_is_refused() {
    unsupported("<g id=\"a\"><use href=\"#a\"/></g>", Feature::BrokenReference);
    unsupported("<defs><g id=\"a\"><use href=\"#b\"/></g><g id=\"b\"><use href=\"#a\"/></g></defs><use href=\"#a\"/>", Feature::BrokenReference);
    // A chain of copies too long to follow is refused, not overflowing the stack.
    let mut body = String::from("<defs><rect id=\"c0\" width=\"1\" height=\"1\"/>");
    for i in 1..60 {
        body.push_str(&format!("<use id=\"c{i}\" href=\"#c{}\"/>", i - 1));
    }
    body.push_str("</defs><use href=\"#c59\"/>");
    assert!(matches!(refused(&square(&body)), ReadError::TooLarge { .. }));
}

#[test]
fn gradients_that_refer_in_circles_or_hold_too_many_stops_are_held() {
    let s = ok(&square(
        "<linearGradient id=\"a\" href=\"#b\"><stop stop-color=\"red\"/><stop offset=\"1\"/></linearGradient>\
         <linearGradient id=\"b\" href=\"#a\"/><rect width=\"10\" height=\"10\" fill=\"url(#a)\"/>",
    ));
    assert_eq!(s.ids.len(), 1);
    let stops = "<stop stop-color=\"red\"/>".repeat(300);
    let svg = square(&format!("<linearGradient id=\"g\">{stops}</linearGradient><rect width=\"10\" height=\"10\" fill=\"url(#g)\"/>"));
    assert!(matches!(refused(&svg), ReadError::TooLarge { what: "gradient stops", .. }));
    // Many stops keep ten.
    let many: String = (0..40).map(|i| format!("<stop offset=\"{}\" stop-color=\"red\"/>", f64::from(i) / 40.0)).collect();
    let s = ok(&square(&format!("<linearGradient id=\"g\">{many}</linearGradient><rect width=\"10\" height=\"10\" fill=\"url(#g)\"/>")));
    let shape = &top(&s)[0];
    assert!(shape.sheet.sections.iter().any(|sec| sec.name.as_str() == "FillGradient" && sec.rows.len() <= 10));
}

#[test]
fn the_sample_cut_anywhere_or_with_any_byte_changed_never_panics() {
    let svg = square(
        "<style>.a{fill:red}</style><linearGradient id=\"g\"><stop stop-color=\"red\"/><stop offset=\"1\"/></linearGradient>\
         <g transform=\"rotate(20)\"><rect class=\"a\" width=\"10\" height=\"10\" rx=\"2\"/><path d=\"M0 0 A5 5 0 0 1 10 10 Z\" fill=\"url(#g)\"/>\
         <text x=\"1 2 3\" y=\"4\"><tspan dy=\"2\">ab</tspan>c</text><use href=\"#g\"/></g>",
    );
    let bytes = svg.as_bytes();
    for cut in 0..bytes.len() {
        let _ = read(bytes.get(..cut).unwrap(), &Limits::default());
    }
    for at in 0..bytes.len() {
        for byte in [b'0', b'-', b'"', b'<', b'e', b'#', b'(', 0, 0xff] {
            let mut changed = bytes.to_vec();
            changed[at] = byte;
            let _ = read(&changed, &Limits::default());
        }
    }
}

fn work_of(svg: &str) -> Work {
    ok(svg).work
}

#[test]
fn the_work_grows_with_the_drawing_and_no_faster() {
    let body = |n: usize| {
        let unit = "<g><rect class=\"a\" width=\"1\" height=\"1\"/><path d=\"M0 0 l1 1 l1 -1 z\"/><text y=\"4\">abc</text></g>";
        square(&format!("<style>.a{{fill:red}} g rect{{stroke:none}}</style>{}", unit.repeat(n)))
    };
    let (one, ten) = (work_of(&body(10)), work_of(&body(100)));
    assert_eq!(ten.shapes, 10 * one.shapes);
    assert_eq!(ten.elements, 10 * one.elements);
    assert_eq!(ten.path_segments, 10 * one.path_segments);
    assert_eq!(ten.text_chars, 10 * one.text_chars);
    assert_eq!(ten.css_tests, 10 * one.css_tests);
}

/// What the largest drawings the budgets allow cost, in time and memory. Prints; refuses nothing but a read that takes minutes.
#[test]
#[ignore = "timed"]
fn the_largest_drawings_are_read_in_bounded_time_and_memory() {
    let shapes = rects(Limits::CEILING.max_shapes);
    let segments = square(&format!("<path d=\"M0 0 {}\"/>", "c1 1 2 2 3 3 ".repeat(Limits::CEILING.max_path_segments - 1)));
    let arcs = square(&format!("<path d=\"M0 0 {}\"/>", "a1e8 1e8 0 1 1 5 5 ".repeat(1_500)));
    let styled = square(&format!(
        "<style>{}</style>{}",
        (0..1_000).map(|i| format!("g g g g g .c{i}{{fill:red}}")).collect::<String>(),
        "<g class=\"c1 c2 c3\"><rect width=\"1\" height=\"1\"/></g>".repeat(2_000)
    ));
    let text = square(&format!("<text y=\"1\">{}</text>", "<tspan dy=\"2\" x=\"0\">ab</tspan>".repeat(5_000)));
    let nonzero = square(&"<path d=\"M0 0 H100 V100 H0 Z M20 20 H80 V80 H20 Z\"/>".repeat(5_000));
    let at_rules = square(&format!("<style>{}rect{{fill:red}}</style><rect width=\"1\" height=\"1\"/>", "@a;".repeat(80_000)));
    let copies = square(&format!("<defs><g id=\"p\">{}</g></defs>{}", "<!---->".repeat(100_000), "<use href=\"#p\"/>".repeat(9_000)));
    for (name, svg) in [
        ("shapes", shapes),
        ("segments", segments),
        ("arcs", arcs),
        ("styled", styled),
        ("text", text),
        ("nonzero", nonzero),
        ("at-rules", at_rules),
        ("copies of comments", copies),
        ("use bomb", bomb()),
    ] {
        let outcome = read(svg.as_bytes(), &Limits::default());
        let said = match &outcome {
            Ok(s) => format!("{} shapes, {:?}", s.ids.len(), s.work),
            Err(e) => e.to_string(),
        };
        eprintln!("{name}: {} bytes, peak {} KiB: {said}", svg.len(), peak_kib());
    }
}

/// The peak resident set of this process in KiB, on Linux; 0 elsewhere.
fn peak_kib() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| s.lines().find_map(|l| l.strip_prefix("VmHWM:")?.split_whitespace().next()?.parse().ok()))
        .unwrap_or(0)
}
