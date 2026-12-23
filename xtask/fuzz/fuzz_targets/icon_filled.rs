//! `cargo fuzz run icon_filled`: any bytes read by the icon importer's reader of filled sets, as one icon file.
//!
//! Input that begins with `<` is the file as it is. Any other input is the data of one `path` of a well-formed icon, filled and stroked with dashes
//! (when it holds nothing that would change the XML around it), so that the path grammar, the stroke's outline, its dashes and the combining of the
//! paints are reached directly. The properties: nothing panics or hangs, a refusal is words, and an icon that is read keeps its caps: one area for each
//! paint, each at most 64 outlines and 400 rows, every outline closed, every point a finite number within half a box of the box, and at most four
//! labels of at most 32 characters.
//!
//! The recipe of a run by hand is in `docs/testing.md` ("How a target is run by hand"); no corpus is committed.
#![no_main]

use libfuzzer_sys::fuzz_target;
use xtask::generators::icons::filled::{self, MAX_CONTOURS, MAX_LABEL_CHARS, MAX_LABELS, MAX_LAYER_ROWS, Paints};
use xtask::generators::icons::svg::{MARGIN, Pt, Seg};

const HEAD: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 17.5"><path style="fill:#326ce5" d="M0 0H18V17.5H0Z"/><text x="9" y="15" style="fill:#ffffff;font-size:2.8px;text-anchor:middle">pod</text><path style="fill:#ffffff;fill-rule:evenodd;stroke:#326ce5;stroke-width:0.5;stroke-dasharray:1.5,0.5" d=""##;
const TAIL: &str = r#""/></svg>"#;

fn inside(p: Pt) -> bool {
    [p.x, p.y].iter().all(|v| v.is_finite() && (-MARGIN..=1.0 + MARGIN).contains(v))
}

fuzz_target!(|data: &[u8]| {
    let wrapped;
    let file: &[u8] = if data.first() == Some(&b'<') || data.iter().any(|b| matches!(b, b'<' | b'&' | b'"')) {
        data
    } else {
        wrapped = [HEAD.as_bytes(), data, TAIL.as_bytes()].concat();
        &wrapped
    };
    let paints = Paints { colours: vec![[0x32, 0x6c, 0xe5], [0xff, 0xff, 0xff]], alike: vec![([0xee, 0xee, 0xee], [0xff, 0xff, 0xff])] };
    let icon = match filled::parse(file, &paints) {
        Ok(icon) => icon,
        Err(words) => {
            assert!(!words.is_empty());
            return;
        }
    };
    assert_eq!(icon.layers.len(), 2);
    assert!(icon.width > 0.0 && icon.height > 0.0);
    for layer in &icon.layers {
        assert!(layer.runs.len() <= MAX_CONTOURS);
        assert!(layer.runs.iter().map(|r| r.segs.len() + 1).sum::<usize>() <= MAX_LAYER_ROWS);
        for run in &layer.runs {
            assert!(!run.segs.is_empty() && inside(run.start));
            let mut end = run.start;
            for seg in &run.segs {
                let points = match *seg {
                    Seg::Line(p) => vec![p],
                    Seg::Quad(a, p) => vec![a, p],
                    Seg::Cubic(a, b, p) => vec![a, b, p],
                };
                assert!(points.iter().all(|p| inside(*p)));
                end = *points.last().unwrap();
            }
            assert_eq!(end, run.start, "an outline ends where it starts");
        }
    }
    assert!(icon.labels.len() <= MAX_LABELS);
    assert!(icon.labels.iter().all(|l| !l.text.is_empty() && l.text.chars().count() <= MAX_LABEL_CHARS && inside(l.at) && l.size.is_finite()));
});
