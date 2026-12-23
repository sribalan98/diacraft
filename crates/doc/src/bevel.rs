//! The profiles, the light rigs and the materials of a bevel and a 3-D solid: DiaCraft's own tables, with no claim about how the
//! reference application looks. The `.odg` writer says them as ODF's extrusion attributes and the 3-D drawing shades with them.
//!
//! **Directions** are in the face's own axes as the viewer sees it: x to the right, y down, z towards the viewer. A light's *azimuth* is measured clockwise from the top of the face.

/// How high every key light is above the face, in degrees.
pub(crate) const KEY_ELEVATION: f64 = 45.0;
/// The azimuth of a key light from the upper left.
const UPPER_LEFT: f64 = -45.0;
/// The azimuth of the second key of the two-point rig, from the upper right.
const UPPER_RIGHT: f64 = 45.0;

/// How many bevel types have a profile: 1 to 12 (`BevelTopType`, `BevelBottomType`).
pub const PROFILES: i64 = 12;

/// How many straight pieces a quarter round and the S curve are drawn as.
const PIECES: usize = 8;

/// One key light: where it comes from (its azimuth, degrees) and its share of the light.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyLight {
    pub azimuth: f64,
    pub share: f64,
}

/// The tint of a rig's light: the warm and the cool rigs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tint {
    None,
    Warm,
    Cool,
}

/// A light rig (`BevelLightingType` 1 to 15): its key light, a second key for the two-point rig, the ambient share and the tint.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rig {
    pub key: Option<KeyLight>,
    pub second: Option<KeyLight>,
    pub ambient: f64,
    pub tint: Tint,
}

/// What a material does to the faces beyond its three numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    /// Shaded by the light.
    Shaded,
    /// The faces darkened towards the outline.
    DarkEdges,
    /// The walls fading.
    SoftEdges,
    /// No shading.
    Unshaded,
    /// The faces' edges stroked, no faces filled.
    Wireframe,
}

/// A material (`BevelMaterialType` 1 to 11): the diffuse and specular shares, the shininess exponent, the opacity, and what it does besides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    pub diffuse: f64,
    pub specular: f64,
    pub shininess: f64,
    pub opacity: f64,
    /// The material tints towards warm (warm matte).
    pub warm: bool,
    /// The highlight takes the base colour (metal).
    pub metal: bool,
    pub surface: Surface,
}

/// A profile's points: (*a*, *u*) from the outer edge, (0, 0), to the flat face, (1, 1), the share of the bevel's width counted inward and the share
/// of its height counted from the foot of the edge toward the face (the Profiles).
pub type Profile = Vec<(f64, f64)>;

/// R(P, Q): a quarter round that leaves `p` upright and meets `q` level, as `PIECES` pieces at equal steps of the angle, with both ends.
fn round_from_upright(p: (f64, f64), q: (f64, f64)) -> Profile {
    (0..=PIECES)
        .map(|i| {
            let (sin, cos) = (std::f64::consts::FRAC_PI_2 * i as f64 / PIECES as f64).sin_cos();
            (p.0 + (q.0 - p.0) * (1.0 - cos), p.1 + (q.1 - p.1) * sin)
        })
        .collect()
}

/// C(P, Q): a quarter round that leaves `p` level and meets `q` upright, as `PIECES` pieces at equal steps of the angle, with both ends.
fn round_from_level(p: (f64, f64), q: (f64, f64)) -> Profile {
    (0..=PIECES)
        .map(|i| {
            let (sin, cos) = (std::f64::consts::FRAC_PI_2 * i as f64 / PIECES as f64).sin_cos();
            (p.0 + (q.0 - p.0) * sin, p.1 + (q.1 - p.1) * (1.0 - cos))
        })
        .collect()
}

/// The profile of the bevel type `n` (1 to 12): one cross-section for each type, DiaCraft's own and no claim about how the reference looks.
/// `None` for 0 (no bevel) and for a number the table has not. The top and the bottom bevel
/// use the same table.
#[must_use]
pub fn profile(n: i64) -> Option<Profile> {
    let third = 1.0 / 3.0;
    let two_thirds = 2.0 / 3.0;
    Some(match n {
        // circle: a convex quarter round.
        1 => round_from_upright((0.0, 0.0), (1.0, 1.0)),
        // relaxedInset: a rounded shoulder, then a concave rise into the face.
        2 => {
            let mut points = round_from_upright((0.0, 0.0), (0.6, 0.75));
            points.extend(round_from_level((0.6, 0.75), (1.0, 1.0)).into_iter().skip(1));
            points
        }
        // cross: two steps with sloped risers.
        3 => vec![(0.0, 0.0), (0.1, 0.5), (0.5, 0.5), (0.6, 1.0), (1.0, 1.0)],
        // coolSlant: a steep foot, then a long shallow slope.
        4 => vec![(0.0, 0.0), (0.25, 0.75), (1.0, 1.0)],
        // angle: one straight slope.
        5 => vec![(0.0, 0.0), (1.0, 1.0)],
        // softRound: an S curve, level at both ends.
        6 => (0..=PIECES)
            .map(|i| {
                let a = i as f64 / PIECES as f64;
                (a, (1.0 - (std::f64::consts::PI * a).cos()) / 2.0)
            })
            .collect(),
        // convex: a rounded rim, then a steep step up to the face.
        7 => {
            let mut points = round_from_upright((0.0, 0.0), (0.5, 0.6));
            points.extend([(0.6, 1.0), (1.0, 1.0)]);
            points
        }
        // slope: a concave quarter round.
        8 => round_from_level((0.0, 0.0), (1.0, 1.0)),
        // divot: a rounded rim, then a V groove before the face.
        9 => {
            let mut points = round_from_upright((0.0, 0.0), (0.4, 1.0));
            points.extend([(0.7, 0.7), (1.0, 1.0)]);
            points
        }
        // riblet: a straight slope, then two small V grooves.
        10 => vec![(0.0, 0.0), (0.5, 1.0), (0.6, 0.9), (0.7, 1.0), (0.8, 0.9), (0.9, 1.0), (1.0, 1.0)],
        // hardEdge: a long shallow slope, then a steep edge at the face.
        11 => vec![(0.0, 0.0), (0.75, 0.25), (1.0, 1.0)],
        // artDeco: three steps with sloped risers.
        12 => vec![(0.0, 0.0), (0.08, third), (third, third), (0.42, two_thirds), (two_thirds, two_thirds), (0.75, 1.0), (1.0, 1.0)],
        _ => return None,
    })
}

/// The rig of `BevelLightingType` `n`; `None` for 0 (no choice) and for a number the table has not.
#[must_use]
pub fn rig(n: i64) -> Option<Rig> {
    let one = |azimuth: f64, share: f64| Some(KeyLight { azimuth, share });
    let lit = |share: f64, ambient: f64, tint: Tint| Rig { key: one(UPPER_LEFT, share), second: None, ambient, tint };
    Some(match n {
        1 => lit(0.75, 0.35, Tint::None),
        2 => lit(0.6, 0.45, Tint::None),
        3 => lit(0.5, 0.55, Tint::None),
        4 => lit(0.9, 0.15, Tint::None),
        5 => lit(0.8, 0.3, Tint::None),
        6 => lit(0.85, 0.2, Tint::None),
        7..=9 => lit(0.7, 0.35, Tint::Warm),
        10 | 11 => lit(0.7, 0.35, Tint::Cool),
        12 => Rig { key: None, second: None, ambient: 1.0, tint: Tint::None },
        13 => Rig { key: one(UPPER_LEFT, 0.5), second: one(UPPER_RIGHT, 0.5), ambient: 0.3, tint: Tint::None },
        14 => lit(0.3, 0.8, Tint::None),
        15 => lit(0.4, 0.7, Tint::None),
        _ => return None,
    })
}

/// The material of `BevelMaterialType` `n`; `None` for 0 (no choice) and for a number the table has not.
#[must_use]
pub fn material(n: i64) -> Option<Material> {
    let plain = |diffuse: f64, specular: f64, shininess: f64| Material {
        diffuse,
        specular,
        shininess,
        opacity: 1.0,
        warm: false,
        metal: false,
        surface: Surface::Shaded,
    };
    let matte = plain(1.0, 0.0, 0.0);
    let powder = plain(0.95, 0.1, 5.0);
    Some(match n {
        1 => matte,
        2 => Material { warm: true, ..matte },
        3 => plain(0.9, 0.4, 20.0),
        4 => Material { metal: true, ..plain(0.7, 0.8, 40.0) },
        5 => Material { surface: Surface::DarkEdges, ..matte },
        6 => Material { surface: Surface::SoftEdges, ..matte },
        7 => Material { surface: Surface::Unshaded, ..matte },
        8 => Material { surface: Surface::Wireframe, ..matte },
        9 => powder,
        10 => Material { opacity: 0.7, ..powder },
        11 => Material { opacity: 0.4, ..plain(0.5, 0.9, 60.0) },
        _ => return None,
    })
}

/// The unit vector **towards** a light of azimuth `azimuth` (degrees, clockwise from the top) at `KEY_ELEVATION`, in the axes of the module. `BevelLightingAngle` turns a rig's keys clockwise
/// about the view axis, so it is added to the azimuth. A number that is not finite counts as 0.
#[must_use]
pub fn direction(azimuth: f64) -> [f64; 3] {
    let azimuth = if azimuth.is_finite() { azimuth % 360.0 } else { 0.0 };
    let (sin, cos) = azimuth.to_radians().sin_cos();
    let (up, across) = KEY_ELEVATION.to_radians().sin_cos();
    [across * sin, -across * cos, up]
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/doc/src/bevel/tests.rs"]
mod tests;
