//! The state a device context saves.

use std::rc::Rc;

use crate::clip::{self, Clip};
use crate::geom::P;
use crate::xf::Xf;

use super::{BLACK, Brush, FontObj, Pen, WHITE, default_font, default_pen};

/// `MM_*` map modes.
pub(crate) const MM_TEXT: u32 = 1;

/// The state a device context saves.
#[derive(Clone)]
pub(crate) struct Dc {
    pub map_mode: u32,
    pub win_org: P,
    pub win_ext: P,
    pub vp_org: P,
    pub vp_ext: P,
    pub world: Xf,
    pub pen: Rc<Pen>,
    pub brush: Rc<Brush>,
    pub font: Rc<FontObj>,
    pub text_color: [u8; 4],
    pub bk_color: [u8; 4],
    /// 1 transparent, 2 opaque.
    pub bk_mode: u32,
    /// 1 alternate (even-odd), 2 winding.
    pub poly_fill: u32,
    pub rop2: u32,
    pub text_align: u32,
    pub pos: P,
    pub miter: f64,
    pub clip: Clip,
    pub meta: Clip,
    /// The clip and the meta region together; kept so that the clips named in the output stay the same objects.
    pub effective: Clip,
}

impl Dc {
    /// The starting state.
    pub fn start() -> Dc {
        Dc {
            map_mode: MM_TEXT,
            win_org: [0.0, 0.0],
            win_ext: [1.0, 1.0],
            vp_org: [0.0, 0.0],
            vp_ext: [1.0, 1.0],
            world: Xf::IDENTITY,
            pen: default_pen(),
            brush: Rc::new(Brush::Solid(WHITE)),
            font: default_font(),
            text_color: BLACK,
            bk_color: WHITE,
            bk_mode: 2,
            poly_fill: 1,
            rop2: 13,
            text_align: 0,
            pos: [0.0, 0.0],
            miter: 10.0,
            clip: clip::unbounded(),
            meta: clip::unbounded(),
            effective: clip::unbounded(),
        }
    }
}
