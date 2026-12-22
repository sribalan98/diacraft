//! A patch of the page.

use diacraft_render::{Renderer, View};
use egui::{Pos2, Rect, pos2};
use kurbo::{Affine, Rect as PaperRect};

use super::{Board, Drawn, Under, texture_pixels, upload};

/// How far past what it covers the page under the editor is drawn, in points.
const UNDER_MARGIN: f32 = 6.0;

/// A patch of the page. The open editor also needs the shapes in front of its text on a separate texture.
#[derive(Default)]
pub(super) struct PagePatch {
    under: Option<Drawn>,
    pub(super) foreground: Option<Drawn>,
}

impl PagePatch {
    /// Draws the page under `under` and paints paper, grid and that picture there.
    pub(super) fn paint(&mut self, board: &Board, under: &Under, renderer: &mut Renderer) {
        let Board { painter, t, cx, frame, grid } = board;
        let ctx = painter.ctx();
        let PaperRect { x0: l, y0: b, x1: r, y1: top } = under.covered;
        let rect = Rect::from_two_pos(cx.screen_at((l, b)), cx.screen_at((r, top))).expand(UNDER_MARGIN);
        let ppp = ctx.pixels_per_point();
        let Some((rect, px)) = texture_pixels(ctx, rect, cx.area) else {
            (self.under, self.foreground) = (None, None);
            return;
        };
        let page_rect = frame.rect;
        let scale = cx.view.scale() * f64::from(ppp);
        let to_px = Affine::new([
            scale,
            0.0,
            0.0,
            -scale,
            f64::from(page_rect.min.x * ppp - rect.min.x * ppp),
            f64::from(page_rect.max.y * ppp - rect.min.y * ppp),
        ]);
        let of = (under.key.clone(), px, rect, to_px, under.omit.is_some());
        if self.under.as_ref().is_none_or(|drawn| drawn.of != of) {
            renderer.set_paper(None);
            let view = View { to_px, width: px[2], height: px[3] };
            let (rendered, foreground) = match under.omit {
                Some(text) => renderer.render_around_text(under.doc, cx.page, text, &view),
                None => (renderer.render(under.doc, cx.page, &view), None),
            };
            if let Some(front) = foreground {
                upload(ctx, &mut self.foreground, "shape-text-foreground", of.clone(), rect, front);
            } else {
                self.foreground = None;
            }
            upload(ctx, &mut self.under, "shape-text-under", of, rect, rendered);
        }
        let clipped = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
        clipped.rect_filled(rect, 0.0, t.canvas_fill);
        clipped.rect_filled(page_rect.intersect(rect), 0.0, t.page_fill);
        grid(&clipped);
        if let Some(drawn) = &self.under {
            clipped.image(drawn.texture.id(), drawn.rect, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), t.picture_tint);
        }
    }
}
