//! The law of the fuzz target `svg_read`: bytes become an SVG document, the body of one, or a recipe of elements, and the
//! reader of pasted SVG is held to its contract on them, with the real limits and with small ones that reach each cap.
//!
//! **The input.** The first byte picks what the rest is: 0, the bytes as a document; 1, the bytes as what stands inside an `svg` element;
//! otherwise a recipe, two bytes an element, drawn from a small set of elements, ids (so that copies, gradients and clips collide, cycle
//! and dangle) and numbers (the bad ones among them).
//!
//! **The properties.** The reader never panics and never hangs; the work it counts never passes a budget; what it gives is the same the
//! second time; and a drawing it gives has one page, unique shape ids in the order it says, and no number that is not finite.

use std::collections::HashSet;

use diacraft_doc::{Shape, Sheet};
use diacraft_svg::read::{Limits, Selection, read};

/// The numbers of the recipe, the bad ones among them.
const NUMBERS: [&str; 16] = ["0", "1", "-1", "10", "100", "50%", "2in", "1e9", "1e300", "-0", "0.000001", "9.9e8", "NaN", "", "5em", "3 4 5"];
/// Path data of the recipe.
const PATHS: [&str; 10] = [
    "M0 0 L10 0 10 10 Z",
    "M0 0 A5 5 0 0 1 10 0",
    "M0 0 A1e9 1e-4 45 1 1 1e8 1",
    "m1 1 c1 1 2 2 3 3 s1 1 2 2 q1 1 2 2 t3 3",
    "M0 0 H10 V10 H0 Z M2 2 H8 V8 H2 Z",
    "M 0 0 L",
    "M1e300 0 L0 0",
    "z",
    "M0 0 a0 0 0 0 0 0 0",
    "M5 5 A1e-300 1e-300 0 0 0 5.0000000001 5",
];
/// Paints of the recipe.
const PAINTS: [&str; 8] = ["none", "red", "#12345680", "currentColor", "url(#g0)", "url(#g1) blue", "url(#e0)", "url(x.svg#a)"];
/// Transforms of the recipe.
const TRANSFORMS: [&str; 8] = ["", "rotate(30)", "scale(-1 1)", "skewX(45)", "scale(1e9)", "matrix(0 0 0 0 0 0)", "translate(1e8)", "rotate("];

fn pick<'a>(list: &[&'a str], byte: u8) -> &'a str {
    list.get(usize::from(byte) % list.len()).copied().unwrap_or("")
}

/// The elements of a recipe, each of two bytes; groups nest and close.
pub(crate) fn recipe(data: &[u8]) -> String {
    let mut out = String::new();
    let mut open: Vec<&'static str> = Vec::new();
    for (i, pair) in data.chunks(2).enumerate().take(600) {
        let (kind, arg) = (pair.first().copied().unwrap_or(0), pair.get(1).copied().unwrap_or(0));
        let kind = kind % 20;
        match kind {
            0 | 1 => containers(kind, arg, &mut out, &mut open),
            2..=6 => shapes(kind, arg, &mut out),
            7..=9 => references(kind, arg, &mut out, &mut open),
            10 | 11 => paint_servers(kind, arg, &mut out),
            12..=14 => text_items(kind, arg, i, &mut out, &mut open),
            _ => nested_and_others(kind, arg, pair, &mut out, &mut open),
        }
    }
    while let Some(e) = open.pop() {
        out.push_str(&format!("</{e}>"));
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"200\" height=\"200\">{out}</svg>")
}

/// A recipe's number at `k` from its element argument.
fn num(arg: u8, k: u8) -> &'static str {
    pick(&NUMBERS, arg.wrapping_mul(7).wrapping_add(k))
}

/// A recipe's element id from its element argument.
fn id_of(arg: u8) -> String {
    format!("e{}", usize::from(arg) % 4)
}

/// A recipe's transform from its element argument.
fn t_of(arg: u8) -> &'static str {
    pick(&TRANSFORMS, arg / 8)
}

/// A recipe's paint from its element argument.
fn paint_of(arg: u8) -> &'static str {
    pick(&PAINTS, arg)
}

/// A group opened and its close, or the latest open element closed.
fn containers(kind: u8, arg: u8, out: &mut String, open: &mut Vec<&'static str>) {
    if kind == 0 {
        out.push_str(&format!("<g id=\"{}\" transform=\"{}\" opacity=\"{}\">", id_of(arg), t_of(arg), num(arg, 1)));
        open.push("g");
    } else {
        out.push_str(&open.pop().map_or(String::new(), |e| format!("</{e}>")));
    }
}

/// A rectangle, circle, ellipse, path or polygon.
fn shapes(kind: u8, arg: u8, out: &mut String) {
    let (id, t, paint) = (id_of(arg), t_of(arg), paint_of(arg));
    match kind {
        2 => out.push_str(&format!(
            "<rect id=\"{id}\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"{paint}\" stroke=\"{}\" transform=\"{t}\"/>",
            num(arg, 0),
            num(arg, 1),
            num(arg, 2),
            num(arg, 3),
            num(arg, 4),
            pick(&PAINTS, arg / 3)
        )),
        3 => {
            out.push_str(&format!("<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{paint}\" transform=\"{t}\"/>", num(arg, 0), num(arg, 1), num(arg, 2)))
        }
        4 => out.push_str(&format!("<ellipse rx=\"{}\" ry=\"{}\" stroke=\"{paint}\" transform=\"{t}\"/>", num(arg, 0), num(arg, 1))),
        5 => out.push_str(&format!(
            "<path d=\"{}\" fill=\"{paint}\" stroke=\"{}\" stroke-width=\"{}\" stroke-dasharray=\"{}\" transform=\"{t}\"/>",
            pick(&PATHS, arg),
            pick(&PAINTS, arg / 5),
            num(arg, 1),
            num(arg, 2)
        )),
        _ => out.push_str(&format!("<polygon points=\"{} {} {} {} {}\"/>", num(arg, 0), num(arg, 1), num(arg, 2), num(arg, 3), num(arg, 4))),
    }
}

/// A use, a symbol or a defs block.
fn references(kind: u8, arg: u8, out: &mut String, open: &mut Vec<&'static str>) {
    match kind {
        7 => out.push_str(&format!(
            "<use href=\"#{}\" x=\"{}\" y=\"{}\" width=\"{}\"/>",
            pick(&["e0", "e1", "e2", "e3", "g0", "missing"], arg),
            num(arg, 0),
            num(arg, 1),
            num(arg, 2)
        )),
        8 => {
            out.push_str(&format!("<symbol id=\"{}\" viewBox=\"{} {} {} {}\">", id_of(arg), num(arg, 0), num(arg, 1), num(arg, 2), num(arg, 3)));
            open.push("symbol");
        }
        _ => {
            out.push_str("<defs>");
            open.push("defs");
        }
    }
}

/// A linear gradient or a clip path.
fn paint_servers(kind: u8, arg: u8, out: &mut String) {
    let (t, paint) = (t_of(arg), paint_of(arg));
    if kind == 10 {
        out.push_str(&format!(
            "<linearGradient id=\"g{}\" href=\"#g{}\" x1=\"{}\" x2=\"{}\" gradientTransform=\"{t}\"><stop offset=\"{}\" stop-color=\"{paint}\"/>\
             <stop offset=\"{}\" stop-opacity=\"{}\"/></linearGradient>",
            arg % 2,
            arg / 2 % 2,
            num(arg, 0),
            num(arg, 1),
            num(arg, 2),
            num(arg, 3),
            num(arg, 4)
        ));
    } else {
        out.push_str(&format!(
            "<clipPath id=\"g{}\"><rect width=\"{}\" height=\"{}\"/></clipPath><rect width=\"9\" height=\"9\" clip-path=\"url(#g{})\"/>",
            arg % 2,
            num(arg, 0),
            num(arg, 1),
            arg % 2
        ));
    }
}

/// A text block, a tspan or a style element.
fn text_items(kind: u8, arg: u8, i: usize, out: &mut String, open: &mut Vec<&'static str>) {
    let paint = paint_of(arg);
    match kind {
        12 => {
            out.push_str(&format!(
                "<text x=\"{} {}\" y=\"{}\" font-size=\"{}\" text-anchor=\"middle\">a{i} ",
                num(arg, 0),
                num(arg, 1),
                num(arg, 2),
                num(arg, 3)
            ));
            open.push("text");
        }
        13 => {
            out.push_str(&format!("<tspan x=\"{}\" dy=\"{}\" dominant-baseline=\"central\">b ", num(arg, 0), num(arg, 1)));
            open.push("tspan");
        }
        _ => out.push_str(&format!(
            "<style>g .c{} > rect, #e{} {{ fill: {paint}; stroke-width: {} }} @media x {{ a {{ b: c }} }}</style>",
            arg % 3,
            arg % 4,
            num(arg, 0)
        )),
    }
}

/// A nested svg, a line, a switch, a title and description, or raw bytes.
fn nested_and_others(kind: u8, arg: u8, pair: &[u8], out: &mut String, open: &mut Vec<&'static str>) {
    let paint = paint_of(arg);
    match kind {
        15 => {
            out.push_str(&format!(
                "<svg x=\"{}\" width=\"{}\" viewBox=\"0 0 {} {}\" preserveAspectRatio=\"xMaxYMin slice\">",
                num(arg, 0),
                num(arg, 1),
                num(arg, 2),
                num(arg, 3)
            ));
            open.push("svg");
        }
        16 => out.push_str(&format!(
            "<line class=\"c{}\" x2=\"{}\" y2=\"{}\" stroke=\"{paint}\" stroke-linecap=\"round\"/>",
            arg % 3,
            num(arg, 0),
            num(arg, 1)
        )),
        17 => {
            out.push_str("<switch>");
            open.push("switch");
        }
        18 => out.push_str("<title>t</title><desc>d</desc>"),
        _ => out.push_str(&String::from_utf8_lossy(pair)),
    }
}

/// Whether every number the sheet holds is finite.
fn finite(sheet: &Sheet) -> bool {
    let ok = |c: &diacraft_doc::Cell| c.value.as_ref().is_none_or(|v| v.text().parse::<f64>().map_or(true, f64::is_finite));
    sheet.cells.iter().all(|(_, c)| ok(c))
        && sheet.sections.iter().all(|s| s.cells.iter().all(|(_, c)| ok(c)) && s.rows.iter().all(|r| r.cells.iter().all(|(_, c)| ok(c))))
}

fn walk<'a>(shape: &'a Shape, out: &mut Vec<&'a Shape>) {
    out.push(shape);
    for child in shape.children.iter() {
        walk(child, out);
    }
}

/// The properties of a drawing that was read.
fn holds(s: &Selection, limits: &Limits) {
    assert_eq!(s.document.pages.len(), 1);
    let page = s.document.page(s.page).expect("the page it names");
    assert_eq!(page.shapes.iter().map(|sh| sh.id).collect::<Vec<_>>(), s.ids);
    let mut shapes = Vec::new();
    for sh in page.shapes.iter() {
        walk(sh, &mut shapes);
    }
    let ids: HashSet<u32> = shapes.iter().map(|sh| sh.id).collect();
    assert_eq!(ids.len(), shapes.len(), "unique ids");
    assert!(shapes.len() <= limits.max_shapes, "{} shapes", shapes.len());
    assert!(finite(&page.sheet) && shapes.iter().all(|sh| finite(&sh.sheet)), "a number that is not finite");
    assert!(s.size.0 > 0.0 && s.size.1 > 0.0 && s.size.0.is_finite() && s.size.1.is_finite());
    let w = s.work;
    assert!(w.elements <= limits.max_elements as u64, "{w:?}");
    assert!(w.path_segments <= limits.max_path_segments as u64, "{w:?}");
    assert!(w.text_chars <= limits.max_text_chars as u64, "{w:?}");
    assert!(w.css_tests <= limits.max_css_work, "{w:?}");
    assert!(w.walked_bytes <= limits.max_walked_bytes, "{w:?}");
}

fn run(svg: &[u8], limits: &Limits) {
    let first = read(svg, limits);
    let second = read(svg, limits);
    match (first, second) {
        (Ok(a), Ok(b)) => {
            holds(&a, limits);
            assert_eq!(a.ids, b.ids);
            assert_eq!(a.work, b.work);
            assert_eq!(a.document, b.document);
        }
        (Err(a), Err(b)) => assert_eq!(a, b),
        (a, b) => panic!("two answers: {:?} and {:?}", a.map(|s| s.ids), b.map(|s| s.ids)),
    }
}

/// Reads the input as the first byte says and holds the reader to its properties.
pub fn check(data: &[u8]) {
    let Some((&mode, rest)) = data.split_first() else { return };
    let svg = match mode % 4 {
        0 => rest.to_vec(),
        1 => {
            let mut out = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100\" height=\"100\">".to_vec();
            out.extend_from_slice(rest);
            out.extend_from_slice(b"</svg>");
            out
        }
        _ => recipe(rest).into_bytes(),
    };
    run(&svg, &Limits::default());
    let small = Limits {
        max_input_bytes: 4_000,
        max_xml_items: 200,
        max_xml_depth: 8,
        max_elements: 20,
        max_shapes: 8,
        max_path_segments: 30,
        max_text_chars: 20,
        max_style_bytes: 200,
        max_css_work: 200,
        max_walked_bytes: 2_000,
    };
    run(&svg, &small);
}
