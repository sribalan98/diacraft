//! `cargo fuzz run icon_svg`: any bytes read by the icon importer's reader, as one icon file.
//!
//! Input that begins with `<` is the file as it is. Any other input is the data of the one `path` of a well-formed icon (when it holds nothing that
//! would change the XML around it), so that the path grammar and the arc arithmetic are reached directly. The properties: nothing panics or hangs, a
//! refusal is words, and an outline that is read keeps the caps of one master (at most 64 runs and 1,024 rows, each run drawing something), with every
//! point a finite number within half a box of the box.
//!
//! The recipe of a run by hand is in `docs/testing.md` ("How a target is run by hand"); no corpus is committed.
#![no_main]

use libfuzzer_sys::fuzz_target;
use xtask::generators::icons::svg::{self, MARGIN, MAX_ROWS, MAX_RUNS, Pt, Seg};

const HEAD: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d=""#;
const TAIL: &str = r#""/></svg>"#;

fn inside(p: Pt) -> bool {
    [p.x, p.y].iter().all(|v| (-MARGIN..=1.0 + MARGIN).contains(v))
}

fuzz_target!(|data: &[u8]| {
    let wrapped;
    let file: &[u8] = if data.first() == Some(&b'<') || data.iter().any(|b| matches!(b, b'<' | b'&' | b'"')) {
        data
    } else {
        wrapped = [HEAD.as_bytes(), data, TAIL.as_bytes()].concat();
        &wrapped
    };
    let Ok(outline) = svg::parse(file) else { return };
    assert!(!outline.runs.is_empty() && outline.runs.len() <= MAX_RUNS);
    let rows: usize = outline.runs.iter().map(|r| r.segs.len() + 1).sum();
    assert!(rows <= MAX_ROWS);
    assert!(outline.width > 0.0 && outline.height > 0.0 && outline.stroke > 0.0);
    for run in &outline.runs {
        assert!(!run.segs.is_empty() && inside(run.start));
        for seg in &run.segs {
            let points = match *seg {
                Seg::Line(p) => vec![p],
                Seg::Quad(a, p) => vec![a, p],
                Seg::Cubic(a, b, p) => vec![a, b, p],
            };
            assert!(points.into_iter().all(inside));
        }
    }
});
