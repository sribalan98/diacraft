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
            text_align: 0,
            pos: [0.0, 0.0],
            miter: 10.0,
            clip: clip::unbounded(),
            meta: clip::unbounded(),
            effective: clip::unbounded(),
        }
    }

    /// The value of `EMR_SETMITERLIMIT`: its 32 bits as a float that is finite and at least 1, else as an integer from 1 to 65,535,
    /// else none. No value fits both forms.
    pub fn miter_limit(bits: u32) -> Option<f64> {
        let float = f64::from(f32::from_bits(bits));
        if float.is_finite() && float >= 1.0 {
            return Some(float);
        }
        (1..=65_535).contains(&bits).then(|| f64::from(bits))
    }
}
