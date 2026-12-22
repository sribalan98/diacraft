//! What the cells of a turn or a bevel draw.

use craft_effects::Bevel;
use diacraft_color::Rgba;
use kurbo::{Affine, Point};

use crate::painting::effects::bevel::Shading;

use super::{End, POINTS, Part, Placement, Site, perspective};

/// What the cells of a turn or a bevel draw.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SolidLook {
    /// The turn, then the view: a point (x, y, z) of the solid (paper inches, from the pin, y up and z toward the viewer) is seen at
    /// `m * (x, y, z)` in a parallel or oblique view.
    pub(super) m: [[f64; 3]; 2],
    /// The turn alone, and how far an oblique view moves a point across and up for each inch it stands toward the viewer (0 and 0 in a parallel
    /// view).
    pub(super) turn: [[f64; 3]; 3],
    pub(super) shear: (f64, f64),
    /// The heights of the front and back faces above the ground plane that the pin is on, in paper inches, the lift (`DistanceFromGround`)
    /// included: `front` is at least `back`.
    pub(super) front: f64,
    pub(super) back: f64,
    /// The lift, which is in `front` and `back`.
    pub(super) lift: f64,
    /// The colour of the walls and the back (`BevelDepthColor`).
    pub color: Rgba,
    /// Half the field of view, in radians, of a view in perspective; `None` for a parallel or oblique one.
    pub(super) eye: Option<f64>,
    /// `KeepTextFlat`: the text is not turned.
    pub keep_text_flat: bool,
    /// The bevels to draw on the front and the back face.
    pub(super) top: Option<Bevel>,
    pub(super) bottom: Option<Bevel>,
    /// How the faces are lit.
    pub(super) shading: Shading,
    /// Whether the front face is lit: where a top bevel is drawn or the shape is turned. Seen face on with neither, it is the flat shape's.
    pub(super) lit_face: bool,
    /// The colour and size, in paper inches, of the band round the outline (`BevelContourColor`, `BevelContourSize`).
    pub(super) contour: Option<(Rgba, f64)>,
    /// A 3-D turn, as against a bevel on a shape with none.
    pub turned: bool,
}

impl SolidLook {
    /// Where the front face of this solid goes, for a shape at `site`; `Err` with why when it cannot be seen.
    pub(crate) fn place(&self, site: &Site) -> Result<Placement, String> {
        match self.eye {
            Some(half) => perspective::place(self, half, site),
            None => self.place_straight(site.pin),
        }
    }

    /// The face in a parallel or oblique view: one straight map, exact.
    fn place_straight(&self, pin: Point) -> Result<Placement, String> {
        let seen = |z: f64| (self.m[0][2] * z, self.m[1][2] * z);
        let (fx, fy) = seen(self.front);
        let linear = Affine::new([self.m[0][0], self.m[1][0], self.m[0][1], self.m[1][1], 0.0, 0.0]);
        let affine = Affine::translate((pin.x + fx, pin.y + fy)) * linear * Affine::translate((-pin.x, -pin.y));
        if !affine.as_coeffs().iter().all(|c| c.is_finite()) {
            return Err("its turn is not one DiaCraft can build".to_owned());
        }
        // The front face is seen when the viewer is on its outer side: the viewer's direction, in the shape's own axes, has a positive z.
        let facing = self.shear.0 * self.turn[0][2] + self.shear.1 * self.turn[1][2] + self.turn[2][2];
        let thick = self.front - self.back > 0.0;
        let shown = affine.determinant().abs() > 1.0e-6 && (!thick || facing > 1.0e-9);
        Ok(Placement { affine, warp: None, shown })
    }
}

impl SolidLook {
    /// The solids to build, the nearer end's first. A shape with a bevel behind and none in front is built upside down.
    pub(super) fn parts(&self) -> Vec<Part> {
        match (self.top, self.bottom) {
            (top, None) => vec![Part { bevel: top, flipped: false, from: self.front, to: self.back, near: End::Cap, far: End::Back }],
            (None, Some(bottom)) => {
                vec![Part { bevel: Some(bottom), flipped: true, from: self.front, to: self.back, near: End::Cap, far: End::Back }]
            }
            (Some(top), Some(bottom)) => {
                // Where the walls end and the bottom bevel begins.
                let seam = self.back + bottom.height / POINTS;
                vec![
                    Part { bevel: Some(top), flipped: false, from: self.front, to: seam, near: End::Cap, far: End::Joined },
                    Part { bevel: Some(bottom), flipped: true, from: seam, to: self.back, near: End::Joined, far: End::Back },
                ]
            }
        }
    }
}
