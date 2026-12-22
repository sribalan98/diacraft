//! One part of a graphic: the member it becomes, drawn in a box of the field from its left and top.

use std::sync::Arc;

use diacraft_doc::{Cell, Shape, ShapeType, Value};

use super::{At, Co, Letters, Mark, Seg, Span, UNITS_PER_INCH, add_section, constant, formula, geometry, ink_cell, plain, put};
use crate::draw::decor::Ink;
use crate::stencil::number_text;

/// The share a design that follows a number draws, and the cell the geometry reads it from; whether a design that follows text shows it.
pub(in crate::draw::data_graphic) struct Share {
    /// The reference to the graphic's `User.DataFraction`, as a member writes it.
    pub reference: String,
    /// What the share is now, from 0 to 1.
    pub value: f64,
    /// Whether the graphic shows the text of a field.
    pub words: bool,
}

/// One part of a graphic: the member it becomes, drawn in a box of the field from its left and top.
#[derive(Clone, Debug)]
pub(in crate::draw::data_graphic) struct Part {
    /// What the part is (`bar`, `bead-3`): its `User.DiaCraftPart`.
    pub name: String,
    /// The box: left, top, width and height in the units of the field.
    pub frame: (f64, f64, f64, f64),
    pub(super) path: Vec<Seg>,
    /// The formula under which the geometry is not drawn, and whether it holds now.
    pub(super) hidden: Option<(String, bool)>,
    pub fill: Option<Ink>,
    pub stroke: Option<(Ink, f64)>,
    /// Flat ends and sharp corners (`LineCap` 1) in place of round ones.
    pub(super) flat: bool,
    /// The share of the width a text block takes, for the member that shows text.
    pub words: Option<f64>,
    /// How its words are written.
    pub(super) letters: Letters,
    /// Where its words stand, where they follow a value instead of taking a share of the width.
    pub(super) span: Option<Span>,
}

impl Part {
    pub(crate) fn new(name: impl Into<String>, frame: (f64, f64, f64, f64)) -> Part {
        Part {
            name: name.into(),
            frame,
            path: Vec::new(),
            hidden: None,
            fill: None,
            stroke: None,
            flat: false,
            words: None,
            letters: Letters::default(),
            span: None,
        }
    }

    pub(crate) fn fill(mut self, ink: Ink) -> Part {
        self.fill = Some(ink);
        self
    }

    /// A stroke of `width` units.
    pub(crate) fn stroke(mut self, ink: Ink, width: f64) -> Part {
        self.stroke = Some((ink, width));
        self
    }

    pub(crate) fn flat(mut self) -> Part {
        self.flat = true;
        self
    }

    /// The share of the width the text takes.
    pub(crate) fn words(mut self, share: f64) -> Part {
        self.words = Some(share);
        self
    }

    /// Words that take the whole part, written as `letters` says.
    pub(crate) fn text(mut self, letters: Letters) -> Part {
        self.letters = letters;
        self.words(1.0)
    }

    /// The part's words in `ink`.
    pub(crate) fn inked(mut self, ink: Ink) -> Part {
        self.letters.ink = ink;
        self
    }

    /// The part's words standing `align` (0 left, 1 centre, 2 right).
    pub(crate) fn aligned(mut self, align: u8) -> Part {
        self.letters.align = align;
        self
    }

    /// A point given in units of the part, from its left and top.
    fn at(&self, (u, v): (f64, f64)) -> At {
        let (_, _, w, h) = self.frame;
        At { x: Co::fixed(u / w), y: Co::fixed(1.0 - v / h) }
    }

    pub(crate) fn start(mut self, p: (f64, f64)) -> Part {
        let at = self.at(p);
        self.path.push(Seg::Move(at));
        self
    }

    pub(crate) fn to(mut self, p: (f64, f64)) -> Part {
        let at = self.at(p);
        self.path.push(Seg::Line(at));
        self
    }

    pub(crate) fn arc(mut self, to: (f64, f64), via: (f64, f64)) -> Part {
        let (to, via) = (self.at(to), self.at(via));
        self.path.push(Seg::Arc { to, via });
        self
    }

    pub(crate) fn line(self, a: (f64, f64), b: (f64, f64)) -> Part {
        self.start(a).to(b)
    }

    /// A path through `points`, left open.
    pub(crate) fn open(mut self, points: &[(f64, f64)]) -> Part {
        for (n, p) in points.iter().enumerate() {
            self = if n == 0 { self.start(*p) } else { self.to(*p) };
        }
        self
    }

    /// A path through `points` that comes back to the first.
    pub(crate) fn closed(self, points: &[(f64, f64)]) -> Part {
        let first = points.first().copied();
        let path = self.open(points);
        match first {
            Some(first) => path.to(first),
            None => path,
        }
    }

    /// The whole box.
    pub(crate) fn rectangle(self) -> Part {
        let (_, _, w, h) = self.frame;
        self.closed(&[(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)])
    }

    /// A circle that fills the box.
    pub(crate) fn circle(mut self) -> Part {
        self.path.push(Seg::Ellipse);
        self
    }

    /// A bar from the left edge to the share of the width.
    pub(crate) fn bar_from_left(mut self, share: &Share) -> Part {
        let end = Co { share: share.reference.clone(), value: share.value };
        let (left, foot, top) = (Co::fixed(0.0), Co::fixed(0.0), Co::fixed(1.0));
        let corner = |x: &Co, y: &Co| At { x: x.clone(), y: y.clone() };
        self.path = vec![
            Seg::Move(corner(&left, &foot)),
            Seg::Line(corner(&end, &foot)),
            Seg::Line(corner(&end, &top)),
            Seg::Line(corner(&left, &top)),
            Seg::Line(corner(&left, &foot)),
        ];
        self
    }

    /// A column that stands on the foot of the box (and `under` of its height below it) to the share of the height. At a share of nothing it is not drawn.
    pub(crate) fn bar_from_foot(mut self, share: &Share, under: f64) -> Part {
        let top = Co { share: share.reference.clone(), value: share.value };
        let (left, right, low) = (Co::fixed(0.0), Co::fixed(1.0), Co::fixed(-under));
        let corner = |x: &Co, y: &Co| At { x: x.clone(), y: y.clone() };
        self.path = vec![
            Seg::Move(corner(&left, &low)),
            Seg::Line(corner(&right, &low)),
            Seg::Line(corner(&right, &top)),
            Seg::Line(corner(&left, &top)),
            Seg::Line(corner(&left, &low)),
        ];
        self.hidden = Some((format!("{}<=0", share.reference), share.value <= 0.0));
        self
    }

    /// The part of a ring from the top clockwise over the share of it, between the radii `outer` and `inner` (shares of the box). Two arcs each way, so that a whole turn draws. At a share of
    /// nothing it is not drawn.
    pub(crate) fn ring_arc(mut self, share: &Share, outer: f64, inner: f64) -> Part {
        let point = |radius: f64, part: f64| -> At {
            // The angle from the right, counterclockwise, of the place `part` of the way round the share, which runs clockwise from the top.
            let angle = format!("PI()*0.5-PI()*2*{}*{}", number_text(part), share.reference);
            let turned = std::f64::consts::FRAC_PI_2 - std::f64::consts::TAU * part * share.value;
            let (r, x, y) = (number_text(radius), 0.5 + radius * turned.cos(), 0.5 + radius * turned.sin());
            At { x: Co { share: format!("0.5+{r}*COS({angle})"), value: x }, y: Co { share: format!("0.5+{r}*SIN({angle})"), value: y } }
        };
        self.path = vec![
            Seg::Move(point(outer, 0.0)),
            Seg::Arc { to: point(outer, 0.5), via: point(outer, 0.25) },
            Seg::Arc { to: point(outer, 1.0), via: point(outer, 0.75) },
            Seg::Line(point(inner, 1.0)),
            Seg::Arc { to: point(inner, 0.5), via: point(inner, 0.75) },
            Seg::Arc { to: point(inner, 0.0), via: point(inner, 0.25) },
            Seg::Line(point(outer, 0.0)),
        ];
        self.hidden = Some((format!("{}<=0", share.reference), share.value <= 0.0));
        self
    }

    /// A line from a fixed point (shares from the left and the foot) to one that formulas give.
    pub(crate) fn segment(mut self, from: (f64, f64), to: ((String, f64), (String, f64))) -> Part {
        let (x, y) = to;
        self.path = vec![
            Seg::Move(At { x: Co::fixed(from.0), y: Co::fixed(from.1) }),
            Seg::Line(At { x: Co { share: x.0, value: x.1 }, y: Co { share: y.0, value: y.1 } }),
        ];
        self
    }

    /// A path through points that formulas give, as shares of the box from its left and foot.
    pub(crate) fn through(mut self, points: &[(Mark, Mark)]) -> Part {
        let co = |m: &Mark| Co { share: m.0.clone(), value: m.1 };
        self.path = points
            .iter()
            .enumerate()
            .map(|(n, (x, y))| {
                let at = At { x: co(x), y: co(y) };
                if n == 0 { Seg::Move(at) } else { Seg::Line(at) }
            })
            .collect();
        self
    }

    /// The part is not drawn where `formula` holds, and it holds now where `now` says.
    pub(crate) fn hidden_when(mut self, formula: String, now: bool) -> Part {
        self.hidden = Some((formula, now));
        self
    }

    /// The part is drawn only where the share is at least `from`.
    pub(crate) fn shown_from(mut self, share: &Share, from: f64) -> Part {
        self.hidden = Some((format!("{}<{}", share.reference, number_text(from)), share.value < from));
        self
    }

    /// The part is drawn only where the share is more than nothing.
    pub(crate) fn shown_above_nothing(mut self, share: &Share) -> Part {
        self.hidden = Some((format!("{}<=0", share.reference), share.value <= 0.0));
        self
    }

    /// The band of a dial between the radii `outer` and `inner` about `centre` (shares of the box from its left and foot; a radius as a share of the width and of the height), from the
    /// angle `from` clockwise over the share of `sweep`, both in radians. Two arcs each way. At a share of nothing it is not drawn.
    pub(crate) fn arc_band(mut self, share: &Share, centre: (f64, f64), outer: (f64, f64), inner: (f64, f64), (from, sweep): (f64, f64)) -> Part {
        let point = |(rx, ry): (f64, f64), part: f64| -> At {
            let angle = format!("{}-{}*{}*{}", number_text(from), number_text(sweep), number_text(part), share.reference);
            let now = from - sweep * part * share.value;
            At {
                x: Co { share: format!("{}+{}*COS({angle})", number_text(centre.0), number_text(rx)), value: centre.0 + rx * now.cos() },
                y: Co { share: format!("{}+{}*SIN({angle})", number_text(centre.1), number_text(ry)), value: centre.1 + ry * now.sin() },
            }
        };
        self.path = vec![
            Seg::Move(point(outer, 0.0)),
            Seg::Arc { to: point(outer, 0.5), via: point(outer, 0.25) },
            Seg::Arc { to: point(outer, 1.0), via: point(outer, 0.75) },
            Seg::Line(point(inner, 1.0)),
            Seg::Arc { to: point(inner, 0.5), via: point(inner, 0.75) },
            Seg::Arc { to: point(inner, 0.0), via: point(inner, 0.25) },
            Seg::Line(point(outer, 0.0)),
        ];
        self.shown_above_nothing(share)
    }

    /// Words in the rectangle `span` of the part, written as `letters` says.
    pub(crate) fn text_in(mut self, span: Span, letters: Letters) -> Part {
        self.span = Some(span);
        self.text(letters)
    }

    /// The part with the placeholder of each value ([`slot`]) in its formulas replaced by the cell that holds the value's share: `(value, cell)`.
    pub(crate) fn bound(mut self, cells: &[(usize, String)]) -> Part {
        let bind = |text: &mut String| {
            if text.contains('@') {
                for (n, cell) in cells {
                    *text = text.replace(&slot(*n), cell);
                }
            }
        };
        for seg in &mut self.path {
            match seg {
                Seg::Move(at) | Seg::Line(at) => {
                    bind(&mut at.x.share);
                    bind(&mut at.y.share);
                }
                Seg::Arc { to, via } => {
                    for at in [to, via] {
                        bind(&mut at.x.share);
                        bind(&mut at.y.share);
                    }
                }
                Seg::Ellipse => {}
            }
        }
        if let Some((formula, _)) = &mut self.hidden {
            bind(formula);
        }
        if let Some(span) = &mut self.span {
            for edge in [&mut span.left, &mut span.right, &mut span.foot, &mut span.top] {
                bind(&mut edge.0);
            }
        }
        self
    }
}

/// The reference a member's formula reads the share by.
pub(in crate::draw::data_graphic) fn share_ref(share: &Share) -> &str {
    &share.reference
}

/// What stands in a formula for the share of value `n` (counted from 1) of an item until the group that draws it has an `ID` ([`Part::bound`]).
pub(in crate::draw::data_graphic) fn slot(n: usize) -> String {
    format!("@{n}@")
}

/// The border round the items of a data graphic: a rectangle with no fill and a thin line, whose pins and size are the formulas given, each with what it gives now: `[PinX, PinY, Width, Height]`.
pub(in crate::draw::data_graphic) fn frame(id: u32, [x, y, width, height]: [(String, f64); 4]) -> Shape {
    let mut shape = plain(id, ShapeType::Shape);
    let sheet = Arc::make_mut(&mut shape.sheet);
    let (w, h) = (width.1, height.1);
    put(sheet, "PinX", formula(x.0, x.1, "IN"));
    put(sheet, "PinY", formula(y.0, y.1, "IN"));
    put(sheet, "Width", formula(width.0, w, "IN"));
    put(sheet, "Height", formula(height.0, h, "IN"));
    put(sheet, "LocPinX", formula("Width*0.5".to_owned(), w * 0.5, "IN"));
    put(sheet, "LocPinY", formula("Height*0.5".to_owned(), h * 0.5, "IN"));
    put(sheet, "LinePattern", constant(1.0));
    put(sheet, "LineColor", ink_cell(Ink::Black));
    put(sheet, "LineWeight", Cell::constant(Value::from_text(&number_text(1.0 / UNITS_PER_INCH))).with_unit("PT"));
    put(sheet, "LineColorTrans", constant(0.0));
    let outline = Part::new("border", (0.0, 0.0, 1.0, 1.0)).stroke(Ink::Black, 1.0).rectangle();
    add_section(sheet, geometry(&outline, (w, h)));
    shape
}
