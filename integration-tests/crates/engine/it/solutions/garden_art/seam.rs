//! The seam check (the plan's): each crop drawn on white by the program's own renderer at 192 pixels to the inch, the generated master against the downloaded one.
//!
//! A pixel is **light** when its darkest channel is at least 245. **Seams** are the pixels that are light in the new picture while they and their eight neighbours are not light in
//! the reference: none may be. **Change** is the share of the reference's inked (not light) pixels that differ by more than 48 in any channel: at most 1.0%.
#![deny(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]

use std::fmt::Write as _;
use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_doc::{Cell, CellName, Document, Shape, SharedVec, Value};
use diacraft_render::{Renderer, View};

/// Pixels to the inch.
pub const PIXELS_PER_INCH: f64 = 192.0;
/// A pixel whose darkest channel is at least this is light.
const LIGHT: u8 = 245;
/// A difference of more than this in any channel counts.
const APART: u8 = 48;
/// The most change: the share of the reference's inked pixels that may differ.
pub const MOST_CHANGE: f64 = 0.01;

/// A picture on white: its pixels as red, green, blue, row by row from the top.
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<[u8; 3]>,
}

/// What a picture of ours differs from the reference by.
#[derive(Clone, Copy, Debug, Default)]
pub struct Difference {
    /// Light pixels of ours deep in the reference's ink.
    pub seams: usize,
    /// The inked pixels of the reference.
    pub inked: usize,
    /// The inked pixels of the reference that differ by more than 48 in a channel.
    pub changed: usize,
    /// The light pixels of the reference that differ by more than 48 in a channel: ink where the reference has none (reported, not held).
    pub grown: usize,
    /// The greatest difference of a channel of a pixel.
    pub greatest: u8,
}

impl Difference {
    #[expect(clippy::cast_precision_loss, reason = "a picture's pixel counts are small, exact in f64")]
    pub fn change(&self) -> f64 {
        if self.inked == 0 { 0.0 } else { self.changed as f64 / self.inked as f64 }
    }

    /// Whether the two limits hold.
    pub fn holds(&self) -> bool {
        self.seams == 0 && self.change() <= MOST_CHANGE
    }
}

/// `shape`, a plant's or a downloaded crop's group, alone on a page of one inch, centred.
pub fn draw(shape: &Shape) -> Result<Picture, String> {
    let mut doc = Document::new_blank();
    let mut page = (**doc.pages.iter().next().ok_or("no page")?).clone();
    for (name, value) in [("PageWidth", "1"), ("PageHeight", "1"), ("PageScale", "1"), ("DrawingScale", "1")] {
        Arc::make_mut(&mut page.sheet).cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)).with_unit("IN"));
    }
    let mut placed = shape.clone();
    for name in ["PinX", "PinY"] {
        Arc::make_mut(&mut placed.sheet).cells.insert(CellName::new(name), Cell::constant(Value::from_text("0.5")));
    }
    let id = page.id;
    page.shapes.push(Arc::new(placed));
    doc.pages = SharedVec::from_vec(vec![Arc::new(page)]);
    let mut renderer = Renderer::new();
    renderer.set_paper(Some(Rgba::rgb(255, 255, 255)));
    let view = View::fit_page(&doc, id, PIXELS_PER_INCH).ok_or("the page has no size")?;
    let rendered = renderer.render(&doc, id, &view);
    if let Some(skip) = rendered.skipped.first() {
        return Err(format!("something was not drawn: {:?}: {}", skip.kind, skip.first));
    }
    let (width, height) = (rendered.width as usize, rendered.height as usize);
    let pixels: Vec<[u8; 3]> = rendered.rgba_premul.as_chunks::<4>().0.iter().map(|p| [p[0], p[1], p[2]]).collect();
    if pixels.len() != width * height || width != 192 || height != 192 {
        return Err(format!("a picture of {width} x {height} with {} pixels", pixels.len()));
    }
    Ok(Picture { width, height, pixels })
}

fn light(pixel: [u8; 3]) -> bool {
    pixel.into_iter().min().is_some_and(|darkest| darkest >= LIGHT)
}

fn apart(a: [u8; 3], b: [u8; 3]) -> u8 {
    a.into_iter().zip(b).map(|(x, y)| x.abs_diff(y)).max().unwrap_or(0)
}

/// The two limits of `ours` against `reference`.
pub fn compare(reference: &Picture, ours: &Picture) -> Result<Difference, String> {
    if (reference.width, reference.height) != (ours.width, ours.height) {
        return Err("the pictures are not of one size".to_owned());
    }
    let (width, height) = (reference.width, reference.height);
    let at = |x: usize, y: usize| y * width + x;
    let mut out = Difference::default();
    for y in 0..height {
        for x in 0..width {
            let (old, new) = (reference.pixels[at(x, y)], ours.pixels[at(x, y)]);
            let difference = apart(old, new);
            out.greatest = out.greatest.max(difference);
            if light(old) {
                if difference > APART {
                    out.grown += 1;
                }
            } else {
                out.inked += 1;
                if difference > APART {
                    out.changed += 1;
                }
            }
            if light(new) {
                // A pixel of the picture's edge has fewer neighbours: only those it has are asked.
                let deep = (y.saturating_sub(1)..=(y + 1).min(height - 1))
                    .all(|j| (x.saturating_sub(1)..=(x + 1).min(width - 1)).all(|i| !light(reference.pixels[at(i, j)])));
                if deep {
                    out.seams += 1;
                }
            }
        }
    }
    Ok(out)
}

/// The words of a whole run: how many failed, the sums, and the worst ten.
pub fn report(results: &[(String, Difference)]) -> String {
    let mut worst: Vec<&(String, Difference)> = results.iter().collect();
    worst.sort_by(|a, b| b.1.seams.cmp(&a.1.seams).then(b.1.change().total_cmp(&a.1.change())));
    let mut out = String::new();
    let seams: usize = results.iter().map(|r| r.1.seams).sum();
    let with_seams = results.iter().filter(|r| r.1.seams > 0).count();
    let over = results.iter().filter(|r| r.1.change() > MOST_CHANGE).count();
    let most = results.iter().map(|r| r.1.change()).fold(0.0, f64::max);
    let grown: usize = results.iter().map(|r| r.1.grown).sum();
    let greatest = results.iter().map(|r| r.1.greatest).max().unwrap_or(0);
    let _ = writeln!(
        out,
        "{} pictures; seam pixels {seams} in {with_seams} crops; change over 1% in {over} crops; most change {:.3}%; grown pixels {grown}; greatest channel difference {greatest}",
        results.len(),
        most * 100.0
    );
    let _ = writeln!(out, "worst ten (seams, changed/inked, change, grown, greatest):");
    for (name, d) in worst.iter().take(10) {
        let _ = writeln!(out, "  {name}: {} {}/{} {:.3}% {} {}", d.seams, d.changed, d.inked, d.change() * 100.0, d.grown, d.greatest);
    }
    out
}

/// Pairs of a reference and ours on one picture, with a third column that marks in red where they differ by more than 48: `columns` triples to a row.
#[expect(clippy::cast_possible_truncation, reason = "a contact sheet of a few crops fits u32")]
pub fn contact_sheet(triples: &[(Picture, Picture)], columns: usize) -> Result<Vec<u8>, String> {
    let (side, gap) = (192_usize, 6_usize);
    let cell_width = side * 3 + gap;
    let rows = triples.len().div_ceil(columns);
    let (width, height) = (columns * cell_width, rows * (side + gap));
    let mut rgba = vec![255_u8; width * height * 4];
    let mut put = |x: usize, y: usize, p: [u8; 3]| {
        let at = (y * width + x) * 4;
        rgba[at..at + 3].copy_from_slice(&p);
    };
    for (index, (reference, ours)) in triples.iter().enumerate() {
        let (x0, y0) = ((index % columns) * cell_width, (index / columns) * (side + gap));
        for y in 0..side {
            for x in 0..side {
                let (old, new) = (reference.pixels[y * side + x], ours.pixels[y * side + x]);
                put(x0 + x, y0 + y, old);
                put(x0 + side + x, y0 + y, new);
                let mark = if apart(old, new) > APART {
                    [255, 0, 0]
                } else if light(new) {
                    [255, 255, 255]
                } else {
                    [200, 200, 200]
                };
                put(x0 + 2 * side + x, y0 + y, mark);
            }
        }
        for y in 0..side + gap {
            put(x0 + cell_width - 3, y0 + y, [128, 128, 128]);
        }
        for x in 0..cell_width {
            put(x0 + x, y0 + side + 2, [128, 128, 128]);
        }
    }
    diacraft_render::export::encode_png(width as u32, height as u32, &rgba, None).map_err(|e| format!("the sheet: {e}"))
}
