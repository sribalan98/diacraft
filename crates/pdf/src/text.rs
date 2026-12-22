//! Letters as PDF text, in an embedded subset of the face they were laid out in.
//!
//! **Where the font allows**: a run is text when its face may be embedded (`Face::may_embed`), the writer can read it and every letter has a glyph in it. The
//! glyphs are placed one by one where the layout put them, so that ligatures, joined and right-to-left scripts and marks come out as laid out, each carrying its
//! characters so that the text can be selected, searched and copied. A run whose glyphs leave one baseline (raised marks) is outlines, as is one whose face may
//! not or cannot be embedded: the walk draws them when this answers `false`, and counts them as `TextAsOutlines`.
//! **A made-up bold or slant** stays text in the embedded regular face: the bold is fill-then-stroke as wide as the renderer's, with round
//! joins, and the slant a shear of the text's matrix about the baseline. A bold run that is not opaque is filled as text and its stroke drawn as outlines, as
//! the renderer composes the two; Krilla would stroke it apart and fill the letters a second time.
//! **Where it sits**: as in `diacraft-svg`, the text's frame is the block's turned to run along x with y down, in points; `FontScale` stretches it across.

use craft_pdf::write::backend as krilla;
use diacraft_render::TextRun;
use krilla::color::rgb;
use krilla::geom::Point;
use krilla::paint::{Fill, FillRule, LineCap, LineJoin, Stroke};
use krilla::surface::Surface;
use krilla::text::{GlyphId, KrillaGlyph};
use kurbo::Affine;

use crate::target::PdfTarget;

/// The most glyphs one run may hold to be written as text; the walk budgets glyphs far lower, so this is a second wall.
const MAX_RUN_GLYPHS: usize = 100_000;

/// The largest font size in points a run is written at (Krilla's sizes are 32-bit, and a page is 14,400 points in most readers).
const MAX_FONT_SIZE: f64 = 100_000.0;

/// What the stroke of a made-up bold costs a glyph when it is drawn as the glyph's outline (a run that is not opaque), in bytes: an outline of
/// about 32 path elements.
const BYTES_PER_STROKED_OUTLINE: u64 = 1_024;

/// What `draw` writes: the glyphs at their start, in their face, with the fill and stroke of the run.
struct Drawn<'a> {
    start: Point,
    glyphs: &'a [KrillaGlyph],
    font: krilla::text::Font,
    text: &'a str,
    font_size: f32,
    paint: krilla::paint::Paint,
    opacity: krilla::num::NormalizedF32,
    stroke: Option<Stroke>,
    stroke_as_outlines: bool,
}

/// Writes `run` as text; `false` and nothing written when it cannot be.
pub(crate) fn write_run(target: &mut PdfTarget<'_>, run: &TextRun<'_>) -> bool {
    if run.glyphs.is_empty() || run.glyphs.len() > MAX_RUN_GLYPHS {
        return false;
    }
    if !(run.embolden.is_finite() && run.embolden >= 0.0 && run.slant.is_finite()) {
        return false;
    }
    if !target.visible() || run.color.a == 0 {
        // Nothing can be seen, so nothing is written, and nothing is left to draw.
        return true;
    }
    let bold = run.embolden > 0.0;
    // A bold run that is not opaque has its stroke drawn as outlines (see the module's documentation).
    let stroke_as_outlines = bold && run.color.a != 255;
    let per_glyph = crate::target::BYTES_PER_GLYPH + if stroke_as_outlines { BYTES_PER_STROKED_OUTLINE } else { 0 };
    if !target.charge(per_glyph.saturating_mul(run.glyphs.len() as u64)) {
        return true;
    }
    let k = target.scale();
    let font_size = run.size * k;
    let stroke_width = run.embolden * k;
    if !(k.is_finite()
        && k > 0.0
        && run.x_scale.is_finite()
        && run.x_scale > 0.0
        && font_size.is_finite()
        && font_size > 0.0
        && font_size <= MAX_FONT_SIZE
        && stroke_width.is_finite()
        && stroke_width <= MAX_FONT_SIZE)
    {
        return false;
    }
    let first_y = run.glyphs.first().map_or(0.0, |g| g.y);
    let mut xs = Vec::with_capacity(run.glyphs.len());
    for g in run.glyphs.iter() {
        let on_baseline = (g.y - first_y).abs() < 1.0e-9;
        if g.gid == 0 || !on_baseline || !g.x.is_finite() || !g.advance.is_finite() || run.source.bytes(&g.chars).is_none() {
            return false;
        }
        xs.push(g.x * k / run.x_scale);
    }
    let Some(m) = text_transform(target, run, k) else { return false };
    if !xs.iter().all(|x| x.abs() < 1.0e9) {
        return false;
    }
    let Some(font) = target.font_of(run.face) else { return false };
    let Some(glyphs) = krilla_glyphs(run, &xs, font_size, k) else { return false };
    let start = Point::from_xy(xs.first().copied().unwrap_or(0.0) as f32, (-first_y * k) as f32);
    let color = run.color;
    let opacity = krilla::num::NormalizedF32::new(f32::from(color.a) / 255.0).unwrap_or(krilla::num::NormalizedF32::ONE);
    let paint: krilla::paint::Paint = rgb::Color::new(color.r, color.g, color.b).into();
    // The made-up bold's stroke, in the text's frame (points), with the renderer's round joins and caps.
    let stroke = bold.then(|| Stroke {
        paint: paint.clone(),
        width: stroke_width as f32,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        opacity,
        ..Stroke::default()
    });
    draw(
        target.surface(),
        m,
        Drawn { start, glyphs: &glyphs, font, text: run.source.text, font_size: font_size as f32, paint, opacity, stroke, stroke_as_outlines },
    );
    true
}

/// The matrix of the run's text frame, or `None` when its entries are not finite or too large for a content stream.
fn text_transform(target: &PdfTarget<'_>, run: &TextRun<'_>, k: f64) -> Option<Affine> {
    let first_y = run.glyphs.first().map_or(0.0, |g| g.y);
    // The element's frame: x right in points over the stretch, y down in points; the block's frame is x right and y up in inches. `lean`
    // shears the block's frame about the run's one baseline by the made-up slant: a point `y` above it moves right by `slant * y`.
    let to_local = Affine::new([run.x_scale / k, 0.0, 0.0, -1.0 / k, 0.0, 0.0]);
    let lean = Affine::new([1.0, 0.0, run.slant, 1.0, -run.slant * first_y, 0.0]);
    let m = target.to_px_matrix() * run.to_paper * lean * to_local;
    let [a, b, c, d, e, f] = m.as_coeffs();
    [a, b, c, d, e, f].iter().all(|v| v.is_finite() && v.abs() < 1.0e9).then_some(m)
}

/// The writer's glyphs of `run` at `xs`, each with its advance to the next, or `None` when a glyph's characters have no bytes.
fn krilla_glyphs(run: &TextRun<'_>, xs: &[f64], font_size: f64, k: f64) -> Option<Vec<KrillaGlyph>> {
    // Each glyph's advance is the distance to the next one's origin, in ems, so the writer's pen stands exactly where the layout put each.
    let mut glyphs = Vec::with_capacity(run.glyphs.len());
    for (i, g) in run.glyphs.iter().enumerate() {
        let next = xs.get(i + 1).copied().unwrap_or(xs.get(i).copied().unwrap_or(0.0) + g.advance * k / run.x_scale);
        let advance = ((next - xs.get(i).copied().unwrap_or(0.0)) / font_size) as f32;
        let range = run.source.bytes(&g.chars)?;
        glyphs.push(KrillaGlyph::new(GlyphId::new(g.gid), advance, 0.0, 0.0, 0.0, range, None));
    }
    Some(glyphs)
}

/// Writes the run's glyphs to `surface` with its transform, fill and stroke.
fn draw(surface: &mut Surface<'_>, m: Affine, drawn: Drawn<'_>) {
    let [a, b, c, d, e, f] = m.as_coeffs();
    surface.push_transform(&krilla::geom::Transform::from_row(a as f32, b as f32, c as f32, d as f32, e as f32, f as f32));
    surface.set_fill(Some(Fill { paint: drawn.paint, opacity: drawn.opacity, rule: FillRule::NonZero }));
    match drawn.stroke {
        Some(stroke) if drawn.stroke_as_outlines => {
            // Filled as text, then the outlines stroked with no fill.
            surface.set_stroke(None);
            surface.draw_glyphs(drawn.start, drawn.glyphs, drawn.font.clone(), drawn.text, drawn.font_size, false);
            surface.set_fill(None);
            surface.set_stroke(Some(stroke));
            surface.draw_glyphs(drawn.start, drawn.glyphs, drawn.font, drawn.text, drawn.font_size, true);
        }
        stroke => {
            // With a stroke, one text object in the render mode fill-then-stroke.
            surface.set_stroke(stroke);
            surface.draw_glyphs(drawn.start, drawn.glyphs, drawn.font, drawn.text, drawn.font_size, false);
        }
    }
    surface.set_stroke(None);
    surface.pop();
}
