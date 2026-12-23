//! Rendering a window of a BPMN test's page and comparing the pixels of two such pictures.

use super::*;

pub(super) fn around_centre(half: f64) -> Box4 {
    (CENTRE.0 - half, CENTRE.1 - half, CENTRE.0 + half, CENTRE.1 + half)
}

/// The shape alone, drawn round its centre.
pub(super) fn picture(s: &Session) -> Rendered {
    render_window(s.document().unwrap(), first_page(s), around_centre(HALF))
}

/// The page's `window` (left, bottom, right, top, in inches) drawn on white paper at 200 pixels to the inch.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the test window's pixel size is positive and small, within u32")]
pub(super) fn render_window(doc: &Document, page: u32, window: Box4) -> Rendered {
    let (x0, _, x1, y1) = window;
    let mut view = View::fit_page(doc, page, PPI).unwrap();
    view.to_px = kurbo::Affine::new([PPI, 0.0, 0.0, -PPI, -x0 * PPI, y1 * PPI]);
    view.width = ((x1 - x0) * PPI).ceil() as u32;
    view.height = ((window.3 - window.1) * PPI).ceil() as u32;
    let mut renderer = Renderer::new();
    renderer.set_paper(Some(diacraft_color::Rgba::WHITE));
    let frame = renderer.render(doc, page, &view);
    assert!(frame.skipped.is_empty(), "everything was drawn: {:?}", frame.skipped);
    frame
}

/// The pixel at an offset (`dx`, `dy` inches, y up) from the centre of the shape.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "pixel coordinates are clamped to the frame just after")]
pub(super) fn pixel(r: &Rendered, (dx, dy): (f64, f64)) -> [u8; 4] {
    let (col, row) = (((HALF + dx) * PPI) as usize, ((HALF - dy) * PPI) as usize);
    let at = (row.min(r.height as usize - 1) * r.width as usize + col.min(r.width as usize - 1)) * 4;
    let p = &r.rgba_premul[at..at + 4];
    [p[0], p[1], p[2], p[3]]
}

/// Ink: a pixel clearly darker than white.
pub(super) fn is_dark(p: [u8; 4]) -> bool {
    u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2]) < 300
}

/// Paper: a pixel clearly lighter than a line is.
pub(super) fn is_light(p: [u8; 4]) -> bool {
    u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2]) > 600
}

/// The box, in offsets from the centre, of the pixels that differ between two pictures of the same window: `None` when they are the same.
#[expect(clippy::cast_precision_loss, reason = "pixel indices lie within the frame's width, exact in f64")]
pub(super) fn difference(a: &Rendered, b: &Rendered) -> Option<Box4> {
    assert_eq!((a.width, a.height), (b.width, b.height), "the same window");
    let (mut left, mut right, mut top, mut bottom) = (usize::MAX, 0, usize::MAX, 0);
    let width = a.width as usize;
    for (at, (p, q)) in a.rgba_premul.as_chunks::<4>().0.iter().zip(b.rgba_premul.as_chunks::<4>().0.iter()).enumerate() {
        if p.iter().zip(q).any(|(x, y)| (i32::from(*x) - i32::from(*y)).abs() > 8) {
            let (col, row) = (at % width, at / width);
            left = left.min(col);
            right = right.max(col);
            top = top.min(row);
            bottom = bottom.max(row);
        }
    }
    (right >= left && bottom >= top)
        .then(|| (left as f64 / PPI - HALF, HALF - (bottom as f64 + 1.0) / PPI, (right as f64 + 1.0) / PPI - HALF, HALF - top as f64 / PPI))
}

/// Whether `inner` is within `outer` grown by `slack` inches.
pub(super) fn within(inner: Box4, outer: Box4, slack: f64) -> bool {
    inner.0 >= outer.0 - slack && inner.1 >= outer.1 - slack && inner.2 <= outer.2 + slack && inner.3 <= outer.3 + slack
}

/// A square of `size` inches round the offset (`x`, `y`).
pub(super) fn square(x: f64, y: f64, size: f64) -> Box4 {
    (x - size / 2.0, y - size / 2.0, x + size / 2.0, y + size / 2.0)
}
