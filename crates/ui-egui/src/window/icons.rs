//! Icons, drawn in code.
//!
//! Every icon is DiaCraft's own: a handful of strokes and fills on a unit square, in the theme's icon colours. There is
//! no icon file, no icon font and no copy of another product's artwork (`AGENTS.md`, Assets). A control that has no
//! drawing of its own yet shows a base drawing with a small round badge (a plus, a check, an arrow...) that tells it from
//! the others: plain and consistent, and a place to put a specific drawing later without touching the callers.
//!
//! An [`Icon`] is a [`Base`] drawing and a [`Badge`]. [`paint`] draws it into a rectangle.

mod drawings;
mod pen;

use pen::Pen;

use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, pos2};

use crate::window::theme::Tokens;

/// Stencil contours stay 1.35 logical points at every display scale.
pub(crate) const STENCIL_STROKE_WIDTH: f32 = 1.35;

/// The corner a badge sits in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Badge {
    None,
    Plus,
    Minus,
    Check,
    Cross,
    Arrow,
    Dot,
    Question,
}

/// The drawings an icon starts from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Base {
    Page,
    Pages,
    Clipboard,
    Scissors,
    Brush,
    Pointer,
    Connector,
    TextA,
    TextBlock,
    Rect,
    Ellipse,
    Line,
    Freeform,
    Arc,
    Pencil,
    Dot,
    Swatches,
    Bucket,
    PenLine,
    Shadow,
    Align,
    Move,
    Front,
    Back,
    Group,
    Swap,
    Magnifier,
    Layers,
    Select,
    Picture,
    Star,
    Chart,
    Container,
    Callout,
    Link,
    Symbol,
    Palette,
    Resize,
    Gear,
    Window,
    Eye,
    Fit,
    Spelling,
    Book,
    Globe,
    Bubble,
    Ruler,
    Grid,
    Magnet,
    Database,
    Refresh,
    Table,
    Play,
    Help,
    Person,
    Bold,
    Italic,
    Underline,
    Strike,
    FontUp,
    FontDown,
    CaseAa,
    FontColor,
    Bullets,
    TextLeft,
    TextCenter,
    TextRight,
    TextJustify,
    TextTop,
    TextMiddle,
    TextBottom,
    IndentLess,
    IndentMore,
    TextTurn,
    ArrowLeft,
    ArrowRight,
    Undo,
    Redo,
    Save,
    FolderOpen,
    Collapse,
    Triangle,
    Diamond,
    Pentagon,
    Hexagon,
    Octagon,
    RightTriangle,
    Parallelogram,
    Trapezoid,
    Cross,
    Arrow,
    Cylinder,
    Square,
    Circle,
    Plus,
    Minus,
    Mark,
    /// A shape turned a quarter to the left or to the right (Rotate Left, Rotate Right).
    TurnLeft,
    TurnRight,
    /// A shape and its mirror image across a vertical or a horizontal line (Flip Horizontal, Flip Vertical).
    FlipH,
    FlipV,
    /// Two bars lined up on a line, on the centre, the right, the top, the middle or the bottom (the left is [`Base::Align`]).
    AlignCenter,
    AlignRight,
    AlignTop,
    AlignMiddle,
    AlignBottom,
    /// A printer: a body with a tray of paper over it and a sheet coming out (Print).
    Printer,
    /// A sheet held upright and a sheet held on its side (Page Setup's Orientation).
    PagePortrait,
    PageLandscape,
}

/// A drawing: a base and a badge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Icon {
    pub base: Base,
    pub badge: Badge,
}

type P = (f32, f32);

impl Icon {
    /// The base drawing alone.
    pub const fn of(base: Base) -> Icon {
        Icon { base, badge: Badge::None }
    }

    /// The same drawing with `badge` in its corner.
    pub const fn with(self, badge: Badge) -> Icon {
        Icon { base: self.base, badge }
    }
}

/// Paints `icon` into `rect`. `enabled` false draws it quiet, from the disabled colours.
pub fn paint(painter: &Painter, rect: Rect, icon: Icon, t: &Tokens, enabled: bool) {
    let (ink, acc, fill) =
        if enabled { (t.icon_ink, t.icon_accent, t.icon_fill) } else { (t.icon_ink_disabled, t.icon_ink_disabled, t.icon_fill_disabled) };
    // The drawing sits in the middle of the box, a little in from its edge.
    let side = rect.width().min(rect.height());
    let square = Rect::from_center_size(rect.center(), egui::vec2(side, side)).shrink(side * 0.06);
    let w = (side / 16.0).clamp(1.0, 1.5);
    let pen = Pen { p: painter, r: square, ink, acc, fill, on_acc: t.accent_text, w };
    draw_base(&pen, icon.base);
    draw_badge(&pen, icon.badge);
}

/// Original stencil-only geometry, optically balanced within a 34-point tile figure.
/// The ribbon keeps its own geometry, colours, fills and stroke weight in [`paint`].
pub(crate) fn paint_stencil(painter: &Painter, rect: Rect, base: Base, t: &Tokens, enabled: bool) {
    let ink = if enabled { t.stencil_ink } else { t.stencil_ink_disabled };
    let stroke = Stroke::new(STENCIL_STROKE_WIDTH, ink);
    let scale = rect.width().min(rect.height()) / 34.0;
    let at = |(x, y): P| rect.center() + egui::vec2(x, y) * scale;
    let polygon = |points: &[P]| {
        painter.add(Shape::closed_line(points.iter().copied().map(at).collect(), stroke));
    };
    match base {
        Base::Rect | Base::Square => {
            let (w, h) = if base == Base::Square { (21.0, 21.0) } else { (26.0, 18.0) };
            painter.rect(Rect::from_center_size(rect.center(), egui::vec2(w, h) * scale), 0.5, t.stencil_fill, stroke, StrokeKind::Middle);
        }
        Base::Circle => {
            painter.circle(rect.center(), 11.5 * scale, t.stencil_fill, stroke);
        }
        Base::Ellipse => {
            painter.add(Shape::ellipse_stroke(rect.center(), egui::vec2(13.0, 9.0) * scale, stroke));
        }
        Base::Triangle => polygon(&[(0.0, -13.0), (13.0, 10.0), (-13.0, 10.0)]),
        Base::RightTriangle => polygon(&[(-11.0, -12.0), (-11.0, 11.0), (12.0, 11.0)]),
        Base::Diamond => polygon(&[(0.0, -14.0), (13.0, 0.0), (0.0, 14.0), (-13.0, 0.0)]),
        Base::Pentagon => polygon(&[(0.0, -13.0), (12.36, -4.02), (7.64, 10.52), (-7.64, 10.52), (-12.36, -4.02)]),
        Base::Hexagon => polygon(&[(-6.5, -11.25), (6.5, -11.25), (13.0, 0.0), (6.5, 11.25), (-6.5, 11.25), (-13.0, 0.0)]),
        Base::Octagon => {
            polygon(&[(-4.76, -11.5), (4.76, -11.5), (11.5, -4.76), (11.5, 4.76), (4.76, 11.5), (-4.76, 11.5), (-11.5, 4.76), (-11.5, -4.76)])
        }
        Base::Parallelogram => polygon(&[(-7.5, -9.0), (13.0, -9.0), (7.5, 9.0), (-13.0, 9.0)]),
        Base::Trapezoid => polygon(&[(-7.5, -9.0), (7.5, -9.0), (13.0, 9.0), (-13.0, 9.0)]),
        Base::Cylinder => {
            painter.add(Shape::ellipse_stroke(at((0.0, -8.0)), egui::vec2(11.5, 4.0) * scale, stroke));
            painter.line_segment([at((-11.5, -8.0)), at((-11.5, 8.0))], stroke);
            painter.line_segment([at((11.5, -8.0)), at((11.5, 8.0))], stroke);
            let bottom = (0..=32)
                .map(|i| {
                    let angle = i as f32 * std::f32::consts::PI / 32.0;
                    at((11.5 * angle.cos(), 8.0 + 4.0 * angle.sin()))
                })
                .collect();
            painter.add(Shape::line(bottom, stroke));
        }
        _ => {
            let side = rect.width().min(rect.height());
            let pen = Pen {
                p: painter,
                r: Rect::from_center_size(rect.center(), egui::vec2(side, side)).shrink(side * 0.06),
                ink,
                acc: ink,
                fill: t.stencil_fill,
                on_acc: ink,
                w: STENCIL_STROKE_WIDTH,
            };
            draw_shapes(&pen, base);
        }
    }
}

fn draw_badge(pen: &Pen<'_>, badge: Badge) {
    if badge == Badge::None {
        return;
    }
    let c = (0.76, 0.76);
    pen.acc_circle(c, 0.2);
    let k = 0.09;
    let w = Stroke::new((pen.w * 0.9).max(1.0), pen.on_acc);
    let seg = |a: P, b: P| {
        pen.p.line_segment([pen.pt(a), pen.pt(b)], w);
    };
    match badge {
        Badge::Plus => {
            seg((c.0 - k, c.1), (c.0 + k, c.1));
            seg((c.0, c.1 - k), (c.0, c.1 + k));
        }
        Badge::Minus => seg((c.0 - k, c.1), (c.0 + k, c.1)),
        Badge::Check => {
            seg((c.0 - k, c.1), (c.0 - k * 0.3, c.1 + k * 0.8));
            seg((c.0 - k * 0.3, c.1 + k * 0.8), (c.0 + k, c.1 - k * 0.8));
        }
        Badge::Cross => {
            seg((c.0 - k * 0.8, c.1 - k * 0.8), (c.0 + k * 0.8, c.1 + k * 0.8));
            seg((c.0 - k * 0.8, c.1 + k * 0.8), (c.0 + k * 0.8, c.1 - k * 0.8));
        }
        Badge::Arrow => {
            seg((c.0 - k, c.1), (c.0 + k, c.1));
            seg((c.0 + k * 0.2, c.1 - k * 0.8), (c.0 + k, c.1));
            seg((c.0 + k * 0.2, c.1 + k * 0.8), (c.0 + k, c.1));
        }
        Badge::Dot => {
            pen.p.circle_filled(pen.pt(c), pen.r.width() * 0.05, pen.on_acc);
        }
        Badge::Question => pen.text(c, "?", 0.3, pen.on_acc),
        Badge::None => {}
    }
}

fn draw_base(pen: &Pen<'_>, base: Base) {
    match base {
        Base::Page | Base::Pages | Base::Clipboard | Base::Scissors | Base::Brush | Base::Pointer | Base::Connector => draw_basic(pen, base),
        Base::TextA
        | Base::TextBlock
        | Base::Bold
        | Base::Italic
        | Base::Underline
        | Base::Strike
        | Base::FontUp
        | Base::FontDown
        | Base::CaseAa
        | Base::FontColor
        | Base::Symbol
        | Base::Mark => draw_type(pen, base),
        Base::Bullets
        | Base::TextLeft
        | Base::TextCenter
        | Base::TextRight
        | Base::TextJustify
        | Base::TextTop
        | Base::TextMiddle
        | Base::TextBottom
        | Base::IndentLess
        | Base::IndentMore
        | Base::TextTurn
        | Base::ArrowLeft
        | Base::ArrowRight => draw_lines(pen, base),
        Base::Rect
        | Base::Ellipse
        | Base::Line
        | Base::Freeform
        | Base::Arc
        | Base::Pencil
        | Base::Dot
        | Base::Triangle
        | Base::Diamond
        | Base::Pentagon
        | Base::Hexagon
        | Base::Octagon
        | Base::RightTriangle
        | Base::Parallelogram
        | Base::Trapezoid
        | Base::Cross
        | Base::Arrow
        | Base::Cylinder
        | Base::Star
        | Base::Square
        | Base::Circle => draw_shapes(pen, base),
        Base::Undo
        | Base::Redo
        | Base::Save
        | Base::FolderOpen
        | Base::Collapse
        | Base::Refresh
        | Base::Play
        | Base::Help
        | Base::Person
        | Base::Plus
        | Base::Minus => draw_app(pen, base),
        _ => draw_misc(pen, base),
    }
}

fn draw_basic(pen: &Pen<'_>, base: Base) {
    match base {
        Base::Page => {
            pen.poly(&[(0.22, 0.08), (0.62, 0.08), (0.8, 0.26), (0.8, 0.92), (0.22, 0.92)], pen.fill);
            pen.path(&[(0.62, 0.08), (0.62, 0.26), (0.8, 0.26)]);
            pen.line((0.32, 0.5), (0.7, 0.5));
            pen.line((0.32, 0.66), (0.7, 0.66));
        }
        Base::Pages => {
            pen.rect((0.12, 0.22), (0.58, 0.92), pen.fill);
            pen.rect((0.38, 0.08), (0.88, 0.78), pen.fill);
            pen.line((0.5, 0.28), (0.78, 0.28));
            pen.line((0.5, 0.42), (0.78, 0.42));
        }
        Base::Clipboard => {
            pen.rect((0.2, 0.14), (0.8, 0.92), pen.fill);
            pen.acc_rect((0.36, 0.06), (0.64, 0.26));
            pen.line((0.32, 0.5), (0.68, 0.5));
            pen.line((0.32, 0.66), (0.68, 0.66));
        }
        Base::Scissors => {
            pen.line((0.3, 0.08), (0.64, 0.66));
            pen.line((0.7, 0.08), (0.36, 0.66));
            pen.circle((0.3, 0.8), 0.1, pen.fill);
            pen.circle((0.7, 0.8), 0.1, pen.fill);
        }
        Base::Brush => {
            pen.acc_rect((0.14, 0.1), (0.7, 0.34));
            pen.line((0.7, 0.22), (0.86, 0.22));
            pen.path(&[(0.86, 0.22), (0.86, 0.5), (0.5, 0.5), (0.5, 0.62)]);
            pen.rect((0.42, 0.62), (0.58, 0.92), pen.fill);
        }
        Base::Pointer => {
            pen.poly(&[(0.26, 0.08), (0.26, 0.82), (0.44, 0.65), (0.57, 0.92), (0.68, 0.86), (0.55, 0.6), (0.78, 0.6)], pen.fill);
        }
        _ => {
            pen.rect((0.08, 0.12), (0.38, 0.4), pen.fill);
            pen.rect((0.62, 0.6), (0.92, 0.88), pen.fill);
            pen.acc_path(&[(0.38, 0.26), (0.77, 0.26), (0.77, 0.6)]);
        }
    }
}

fn draw_type(pen: &Pen<'_>, base: Base) {
    let c = (0.5, 0.5);
    match base {
        Base::TextA => pen.text(c, "A", 0.86, pen.ink),
        Base::TextBlock => {
            pen.dashed((0.08, 0.22), (0.92, 0.78));
            pen.text(c, "A", 0.5, pen.ink);
        }
        Base::Bold => {
            pen.text((0.5, 0.5), "B", 0.9, pen.ink);
            pen.text((0.54, 0.5), "B", 0.9, pen.ink);
        }
        Base::Italic => {
            pen.line((0.4, 0.88), (0.64, 0.12));
            pen.line((0.32, 0.88), (0.48, 0.88));
            pen.line((0.56, 0.12), (0.72, 0.12));
        }
        Base::Underline => {
            pen.text((0.5, 0.42), "U", 0.78, pen.ink);
            pen.line((0.2, 0.88), (0.8, 0.88));
        }
        Base::Strike => {
            pen.text((0.5, 0.5), "S", 0.8, pen.ink);
            pen.line((0.16, 0.52), (0.84, 0.52));
        }
        Base::FontUp => {
            pen.text((0.4, 0.58), "A", 0.78, pen.ink);
            pen.acc_path(&[(0.72, 0.4), (0.84, 0.24), (0.96, 0.4)]);
        }
        Base::FontDown => {
            pen.text((0.4, 0.5), "A", 0.62, pen.ink);
            pen.acc_path(&[(0.72, 0.64), (0.84, 0.8), (0.96, 0.64)]);
        }
        Base::CaseAa => {
            pen.text((0.34, 0.5), "A", 0.78, pen.ink);
            pen.text((0.74, 0.58), "a", 0.58, pen.ink);
        }
        Base::FontColor => {
            pen.text((0.5, 0.42), "A", 0.78, pen.ink);
            pen.acc_rect((0.16, 0.8), (0.84, 0.94));
        }
        Base::Symbol => pen.text(c, "\u{03a9}", 0.86, pen.ink),
        _ => {
            pen.text(c, "#", 0.86, pen.ink);
        }
    }
}

fn draw_lines(pen: &Pen<'_>, base: Base) {
    let bars = |xs: [(f32, f32); 4]| {
        for (i, (a, b)) in xs.iter().enumerate() {
            let y = 0.22 + 0.19 * i as f32;
            pen.line((*a, y), (*b, y));
        }
    };
    match base {
        Base::TextLeft => bars([(0.14, 0.86), (0.14, 0.62), (0.14, 0.86), (0.14, 0.5)]),
        Base::TextCenter => bars([(0.14, 0.86), (0.26, 0.74), (0.14, 0.86), (0.3, 0.7)]),
        Base::TextRight => bars([(0.14, 0.86), (0.38, 0.86), (0.14, 0.86), (0.5, 0.86)]),
        Base::TextJustify => bars([(0.14, 0.86), (0.14, 0.86), (0.14, 0.86), (0.14, 0.86)]),
        Base::TextTop | Base::TextMiddle | Base::TextBottom => {
            let y = match base {
                Base::TextTop => 0.18,
                Base::TextMiddle => 0.5,
                _ => 0.82,
            };
            pen.rect((0.12, 0.08), (0.88, 0.92), pen.fill);
            pen.acc_line((0.26, y), (0.74, y));
            pen.acc_line((0.3, y + if y < 0.5 { 0.14 } else { -0.14 }), (0.7, y + if y < 0.5 { 0.14 } else { -0.14 }));
        }
        Base::Bullets => {
            for i in 0..3 {
                let y = 0.22 + 0.28 * i as f32;
                pen.acc_circle((0.18, y), 0.06);
                pen.line((0.36, y), (0.88, y));
            }
        }
        Base::IndentLess | Base::IndentMore => {
            let a = if base == Base::IndentLess { 0.32 } else { 0.12 };
            pen.line((0.5, 0.18), (0.9, 0.18));
            pen.line((0.5, 0.5), (0.9, 0.5));
            pen.line((0.5, 0.82), (0.9, 0.82));
            pen.acc_line((a, 0.5), (a + 0.2, 0.5));
            pen.acc_path(&[
                (a + if base == Base::IndentLess { 0.06 } else { 0.14 }, 0.4),
                (if base == Base::IndentLess { a } else { a + 0.2 }, 0.5),
                (a + if base == Base::IndentLess { 0.06 } else { 0.14 }, 0.6),
            ]);
        }
        Base::TextTurn => {
            pen.text((0.4, 0.5), "A", 0.7, pen.ink);
            pen.acc_path(&[(0.78, 0.2), (0.9, 0.5), (0.78, 0.8)]);
        }
        Base::ArrowLeft | Base::ArrowRight => {
            let (a, b) = if base == Base::ArrowLeft { (0.84, 0.16) } else { (0.16, 0.84) };
            pen.line((a, 0.5), (b, 0.5));
            let d = if base == Base::ArrowLeft { 0.16 } else { -0.16 };
            pen.path(&[(b + d, 0.32), (b, 0.5), (b + d, 0.68)]);
        }
        _ => {}
    }
}

fn draw_shapes(pen: &Pen<'_>, base: Base) {
    match base {
        Base::Rect => pen.rect((0.1, 0.2), (0.9, 0.8), pen.fill),
        Base::Square => pen.rect((0.2, 0.2), (0.8, 0.8), pen.fill),
        Base::Circle => {
            let pts = pen.ellipse_pts((0.5, 0.5), 0.36, 0.36, 0.0, std::f32::consts::TAU);
            pen.poly(&pts, pen.fill);
        }
        Base::Ellipse => {
            let pts = pen.ellipse_pts((0.5, 0.5), 0.4, 0.3, 0.0, std::f32::consts::TAU);
            pen.poly(&pts, pen.fill);
        }
        Base::Line => pen.line((0.12, 0.88), (0.88, 0.12)),
        Base::Freeform => pen.path(&[(0.1, 0.7), (0.26, 0.3), (0.42, 0.7), (0.58, 0.3), (0.74, 0.7), (0.9, 0.3)]),
        Base::Arc => {
            let pts = pen.ellipse_pts((0.12, 0.88), 0.76, 0.76, -std::f32::consts::FRAC_PI_2, 0.0);
            pen.path(&pts);
        }
        Base::Pencil => {
            pen.poly(&[(0.7, 0.08), (0.92, 0.3), (0.34, 0.88), (0.1, 0.9), (0.12, 0.66)], pen.fill);
            pen.acc_line((0.58, 0.2), (0.8, 0.42));
        }
        Base::Dot => {
            pen.line((0.5, 0.1), (0.5, 0.9));
            pen.line((0.1, 0.5), (0.9, 0.5));
            pen.acc_circle((0.5, 0.5), 0.1);
        }
        Base::Triangle => pen.poly(&[(0.5, 0.1), (0.92, 0.86), (0.08, 0.86)], pen.fill),
        Base::RightTriangle => pen.poly(&[(0.14, 0.12), (0.14, 0.86), (0.88, 0.86)], pen.fill),
        Base::Diamond => pen.poly(&[(0.5, 0.06), (0.92, 0.5), (0.5, 0.94), (0.08, 0.5)], pen.fill),
        Base::Pentagon => pen.poly(&[(0.5, 0.08), (0.92, 0.4), (0.76, 0.88), (0.24, 0.88), (0.08, 0.4)], pen.fill),
        Base::Hexagon => pen.poly(&[(0.26, 0.14), (0.74, 0.14), (0.94, 0.5), (0.74, 0.86), (0.26, 0.86), (0.06, 0.5)], pen.fill),
        Base::Octagon => {
            pen.poly(&[(0.32, 0.08), (0.68, 0.08), (0.92, 0.32), (0.92, 0.68), (0.68, 0.92), (0.32, 0.92), (0.08, 0.68), (0.08, 0.32)], pen.fill)
        }
        Base::Parallelogram => pen.poly(&[(0.3, 0.2), (0.94, 0.2), (0.7, 0.8), (0.06, 0.8)], pen.fill),
        Base::Trapezoid => pen.poly(&[(0.28, 0.2), (0.72, 0.2), (0.94, 0.8), (0.06, 0.8)], pen.fill),
        Base::Cross => pen.poly(
            &[
                (0.34, 0.08),
                (0.66, 0.08),
                (0.66, 0.34),
                (0.92, 0.34),
                (0.92, 0.66),
                (0.66, 0.66),
                (0.66, 0.92),
                (0.34, 0.92),
                (0.34, 0.66),
                (0.08, 0.66),
                (0.08, 0.34),
                (0.34, 0.34),
            ],
            pen.fill,
        ),
        Base::Arrow => pen.poly(&[(0.08, 0.36), (0.56, 0.36), (0.56, 0.14), (0.94, 0.5), (0.56, 0.86), (0.56, 0.64), (0.08, 0.64)], pen.fill),
        Base::Cylinder => {
            let top = pen.ellipse_pts((0.5, 0.22), 0.38, 0.13, 0.0, std::f32::consts::TAU);
            pen.poly(&top, pen.fill);
            pen.line((0.12, 0.22), (0.12, 0.78));
            pen.line((0.88, 0.22), (0.88, 0.78));
            let bottom = pen.ellipse_pts((0.5, 0.78), 0.38, 0.13, 0.0, std::f32::consts::PI);
            pen.path(&bottom);
        }
        Base::Star => {
            let mut v = Vec::new();
            for i in 0..10 {
                let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                let r = if i % 2 == 0 { 0.42 } else { 0.18 };
                v.push((0.5 + r * a.cos(), 0.52 + r * a.sin()));
            }
            pen.poly(&v, pen.fill);
        }
        _ => {}
    }
}

fn draw_app(pen: &Pen<'_>, base: Base) {
    match base {
        Base::Undo | Base::Redo => {
            let flip = base == Base::Redo;
            let x = |v: f32| if flip { 1.0 - v } else { v };
            let arc: Vec<P> = pen
                .ellipse_pts((0.5, 0.62), 0.32, 0.3, std::f32::consts::PI, std::f32::consts::TAU * 0.95)
                .into_iter()
                .map(|(a, b)| (x(a), b))
                .collect();
            pen.path(&arc);
            pen.path(&[(x(0.18), 0.4), (x(0.18), 0.64), (x(0.42), 0.64)]);
        }
        Base::Save => {
            pen.poly(&[(0.12, 0.12), (0.76, 0.12), (0.88, 0.24), (0.88, 0.88), (0.12, 0.88)], pen.fill);
            pen.rect((0.3, 0.12), (0.64, 0.38), pen.fill);
            pen.acc_rect((0.28, 0.58), (0.72, 0.88));
        }
        Base::FolderOpen => {
            pen.poly(&[(0.08, 0.2), (0.38, 0.2), (0.46, 0.3), (0.86, 0.3), (0.86, 0.84), (0.08, 0.84)], pen.fill);
            pen.line((0.08, 0.5), (0.86, 0.5));
        }
        Base::Collapse => pen.path(&[(0.2, 0.62), (0.5, 0.34), (0.8, 0.62)]),
        Base::Plus | Base::Minus => {
            pen.circle((0.5, 0.5), 0.4, pen.fill);
            pen.line((0.28, 0.5), (0.72, 0.5));
            if base == Base::Plus {
                pen.line((0.5, 0.28), (0.5, 0.72));
            }
        }
        Base::Refresh => {
            let arc = pen.ellipse_pts((0.5, 0.5), 0.34, 0.34, 0.3, std::f32::consts::TAU - 0.5);
            pen.path(&arc);
            pen.acc_path(&[(0.74, 0.1), (0.8, 0.34), (0.56, 0.34)]);
        }
        Base::Play => pen.poly(&[(0.28, 0.14), (0.28, 0.86), (0.84, 0.5)], pen.fill),
        Base::Help => {
            pen.circle((0.5, 0.5), 0.4, pen.fill);
            pen.text((0.5, 0.52), "?", 0.7, pen.ink);
        }
        _ => {
            pen.circle((0.5, 0.32), 0.18, pen.fill);
            let body = pen.ellipse_pts((0.5, 0.98), 0.36, 0.4, std::f32::consts::PI, std::f32::consts::TAU);
            pen.path(&body);
        }
    }
}

fn draw_misc(pen: &Pen<'_>, base: Base) {
    match base {
        Base::PagePortrait => drawings::page_portrait(pen),
        Base::PageLandscape => drawings::page_landscape(pen),
        Base::Printer => drawings::printer(pen),
        Base::Swatches => drawings::swatches(pen),
        Base::Bucket => drawings::bucket(pen),
        Base::PenLine => drawings::pen_line(pen),
        Base::Shadow => drawings::shadow(pen),
        Base::Align => drawings::align(pen),
        Base::Move => drawings::move_arrows(pen),
        Base::Front | Base::Back => drawings::front_back(pen, base),
        Base::Group => drawings::group(pen),
        Base::Swap => drawings::swap(pen),
        Base::Magnifier => drawings::magnifier(pen),
        Base::Layers => drawings::layers(pen),
        Base::Select => drawings::select(pen),
        Base::Picture => drawings::picture(pen),
        Base::Chart => drawings::chart(pen),
        Base::Container => drawings::container(pen),
        Base::Callout | Base::Bubble => drawings::callout_bubble(pen),
        Base::Link => drawings::link(pen),
        Base::Palette => drawings::palette(pen),
        Base::Resize => drawings::resize(pen),
        _ => draw_misc_more(pen, base),
    }
}

fn draw_misc_more(pen: &Pen<'_>, base: Base) {
    match base {
        Base::Gear => drawings::gear(pen),
        Base::Window => drawings::window(pen),
        Base::Eye => drawings::eye(pen),
        Base::Fit => drawings::fit(pen),
        Base::Spelling => drawings::spelling(pen),
        Base::Book => drawings::book(pen),
        Base::Globe => drawings::globe(pen),
        Base::Ruler => drawings::ruler(pen),
        Base::Grid => drawings::grid(pen),
        Base::Magnet => drawings::magnet(pen),
        Base::Database => drawings::database(pen),
        Base::Table => drawings::table(pen),
        Base::TurnLeft | Base::TurnRight => drawings::turn_left_right(pen, base),
        Base::AlignCenter => drawings::align_center(pen),
        Base::AlignRight => drawings::align_right(pen),
        Base::AlignTop => drawings::align_top(pen),
        Base::AlignMiddle => drawings::align_middle(pen),
        Base::AlignBottom => drawings::align_bottom(pen),
        Base::FlipH => drawings::flip_h(pen),
        Base::FlipV => drawings::flip_v(pen),
        _ => {
            // A plain rounded tile for a control with no drawing of its own.
            pen.rect((0.14, 0.14), (0.86, 0.86), pen.fill);
            pen.acc_circle((0.5, 0.5), 0.1);
        }
    }
}

/// Paints a chevron pointing down, centred at `c`, `s` points across.
pub fn chevron(painter: &Painter, c: Pos2, s: f32, colour: Color32) {
    painter.line_segment([pos2(c.x - s, c.y - s * 0.5), pos2(c.x, c.y + s * 0.5)], Stroke::new(1.2, colour));
    painter.line_segment([pos2(c.x, c.y + s * 0.5), pos2(c.x + s, c.y - s * 0.5)], Stroke::new(1.2, colour));
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/window/icons/tests.rs"]
mod tests;
