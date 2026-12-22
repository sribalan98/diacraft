//! How the faces of a solid are lit: the rig, the material and the angle the rig is turned by, in degrees.

use diacraft_color::Rgba;
use diacraft_doc::bevel as table;
use diacraft_doc::{CellAddr, SheetRef};

use crate::cells::read::Cx;
use crate::cells::style::{FillLook, GradientSpec, Stop};

use super::{Light, table_number};

/// What a warm and a cool light multiply the red, green and blue of a face by: DiaCraft's own.
const WARM: [f64; 3] = [1.0, 0.94, 0.84];
const COOL: [f64; 3] = [0.86, 0.93, 1.0];

/// How much the dark edge material takes from a face turned a right angle from the front, a wall: a face between is darkened by as much as it is turned.
pub(super) const DARK_EDGE: f64 = 0.5;

/// How much of a wall shows under the soft edge material.
const SOFT_WALL: f64 = 0.5;

/// A rig with no key and a material that changes nothing, for the tables to fall back on; they hold both.
const NO_RIG: table::Rig = table::Rig { key: None, second: None, ambient: 1.0, tint: table::Tint::None };

const NO_MATERIAL: table::Material =
    table::Material { diffuse: 1.0, specular: 0.0, shininess: 0.0, opacity: 1.0, warm: false, metal: false, surface: table::Surface::Shaded };

/// How the faces of a solid are lit: the rig, the material and the angle the rig is turned by, in degrees.
///
/// The light is the rig of `BevelLightingType`, its key lights turned clockwise about the view axis by `BevelLightingAngle`, on the material
/// of `BevelMaterialType`, both from `diacraft_doc::bevel`'s tables. A face shows its colour by the rig's ambient share and the material's
/// diffuse share of each key by how square the key strikes it, tinted warm or cool. A highlight adds the material's specular share of each
/// key, sharpened by its shininess about the direction half way between the light and the viewer, in white, or in the face's colour for
/// metal. The light is fixed to the viewer, so a turned face is lit by where it then faces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Shading {
    pub(super) rig: table::Rig,
    pub(super) material: table::Material,
    angle: f64,
}

impl Shading {
    /// The Three Point rig on Matte at angle 0 (**ours**): what a bevel whose cells are 0 is lit with, and a flat shape with no bevel type.
    pub(crate) fn stand_in() -> Shading {
        Shading::of(0, 0, 0.0)
    }

    /// The rig of `BevelLightingType` `lighting` and the material of `BevelMaterialType` `material`, each the stand-in where the tables have no such number, with the rig turned by
    /// `angle` degrees.
    pub(super) fn of(lighting: i64, material: i64, angle: f64) -> Shading {
        let rig = table::rig(lighting).or_else(|| table::rig(1)).unwrap_or(NO_RIG);
        let material = table::material(material).or_else(|| table::material(1)).unwrap_or(NO_MATERIAL);
        Shading { rig, material, angle }
    }

    /// The light the cells of the shape at `at` give a bevel.
    pub(crate) fn read(cx: &Cx<'_, '_>, at: &SheetRef) -> Shading {
        let number = |name: &str| table_number(cx.num(at, name));
        Shading::of(number("BevelLightingType"), number("BevelMaterialType"), lighting_angle(cx, at))
    }

    /// The light on a face whose unit `normal` is in view space (x right, y down, z toward the viewer). `along` is how much of the normal lies along the depth of the solid: 1 on the
    /// front or the back face, 0 on a wall.
    pub(crate) fn light(&self, normal: [f64; 3], along: f64) -> Light {
        if self.material.surface == table::Surface::Unshaded {
            return Light::FULL;
        }
        let (mut struck, mut gloss) = (0.0, 0.0);
        for key in self.rig.key.iter().chain(self.rig.second.iter()) {
            let toward = table::direction(key.azimuth + self.angle);
            let strike = dot(normal, toward);
            // A face turned from a key takes nothing of it, and one whose normal is no number takes the ambient share alone.
            if strike.is_nan() || strike <= 0.0 {
                continue;
            }
            struck += key.share * strike.min(1.0);
            if self.material.specular > 0.0 {
                // Half way between the light and the viewer, who is along z.
                let half = [toward[0], toward[1], toward[2] + 1.0];
                let length = dot(half, half).sqrt();
                if length > 0.0 {
                    gloss += self.material.specular * key.share * (dot(normal, half) / length).clamp(0.0, 1.0).powf(self.material.shininess);
                }
            }
        }
        let mut share = self.rig.ambient + self.material.diffuse * struck;
        if self.material.surface == table::Surface::DarkEdges {
            share *= 1.0 - DARK_EDGE * (1.0 - along.abs().min(1.0));
        }
        Light { share, gloss }
    }

    /// What the light multiplies the red, green and blue by: the rig's tint, and the warm of warm matte. An unshaded face keeps its colour.
    fn tint(&self) -> [f64; 3] {
        if self.material.surface == table::Surface::Unshaded {
            return [1.0; 3];
        }
        let rig = match self.rig.tint {
            table::Tint::None => [1.0; 3],
            table::Tint::Warm => WARM,
            table::Tint::Cool => COOL,
        };
        if self.material.warm { [rig[0] * WARM[0], rig[1] * WARM[1], rig[2] * WARM[2]] } else { rig }
    }

    /// The colour a face of `base` shows in the light `light`, as clear as the material is.
    pub(crate) fn colour(&self, base: Rgba, light: Light) -> Rgba {
        let held = |v: f64| if v.is_nan() { 0 } else { v.round().clamp(0.0, 255.0) as u8 };
        let [r, g, b] = self.tint();
        let channel = |value: u8, tint: f64| {
            let value = f64::from(value);
            // Metal's highlight is its own colour; any other material's is the light's.
            let shine = if self.material.metal { value } else { 255.0 };
            held((value * light.share + shine * light.gloss) * tint)
        };
        Rgba { r: channel(base.r, r), g: channel(base.g, g), b: channel(base.b, b), a: held(f64::from(base.a) * self.material.opacity) }
    }

    /// The colour of a wall of `base`: fainter where the material's edges are soft.
    pub(crate) fn wall(&self, base: Rgba, light: Light) -> Rgba {
        let colour = self.colour(base, light);
        if self.soft_walls() { Rgba { a: (f64::from(colour.a) * SOFT_WALL).round() as u8, ..colour } } else { colour }
    }

    /// The fill as the light shows it, every colour of it lit. A master's fill pattern keeps the colours of its own shapes.
    pub(crate) fn fill(&self, fill: &FillLook, light: Light) -> FillLook {
        let lit = |colour: Rgba| self.colour(colour, light);
        match fill {
            FillLook::None => FillLook::None,
            FillLook::Solid(colour) => FillLook::Solid(lit(*colour)),
            FillLook::Gradient(spec) => {
                let stops = spec.stops.iter().map(|stop| Stop { color: lit(stop.color), ..*stop }).collect();
                FillLook::Gradient(GradientSpec { stops, ..spec.clone() })
            }
            FillLook::Pattern { number, fore, back } => FillLook::Pattern { number: *number, fore: lit(*fore), back: lit(*back) },
            FillLook::Custom { used, fore } => FillLook::Custom { used: used.clone(), fore: lit(*fore) },
        }
    }

    /// Whether the faces hide what is behind them.
    pub(crate) fn opaque(&self) -> bool {
        self.material.opacity >= 1.0
    }

    /// Whether the walls fade (soft edges).
    pub(crate) fn soft_walls(&self) -> bool {
        self.material.surface == table::Surface::SoftEdges
    }

    /// Whether only the edges of the faces are drawn.
    pub(crate) fn wireframe(&self) -> bool {
        self.material.surface == table::Surface::Wireframe
    }
}

/// `BevelLightingAngle` in degrees. The cell holds degrees with no unit, and radians where its unit says degrees; a theme answers in degrees whatever the unit
/// of the cell that asks it.
fn lighting_angle(cx: &Cx<'_, '_>, at: &SheetRef) -> f64 {
    let addr = CellAddr::direct("BevelLightingAngle");
    let held = cx.num_at(at, &addr, 0.0);
    let radians = cx.res.resolve(at, &addr).is_some_and(|found| {
        !found.reads_theme() && found.value.cell.and_then(|cell| cell.unit.as_deref()).is_some_and(|unit| unit.eq_ignore_ascii_case("DEG"))
    });
    if radians { held.to_degrees() } else { held }
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/painting/effects/bevel/shading/tests.rs"]
mod tests;
