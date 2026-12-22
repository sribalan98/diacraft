//! Kani proof harnesses for a bevel: the type a cell's number is drawn as, the colour of a lit face (`Shading::colour`) and the light on
//! a face (`Shading::light`: its share, its gloss, and a normal that is no number). Each takes its rig and its material from the real tables,
//! `diacraft_doc::bevel::rig` and `material`, by a symbolic number.
//!
//! **The direction of a key** is a sine and a cosine, which Kani over-approximates by any number from −1 to 1, so the laws of `light` are proved for
//! a key from any direction, not only the one the rig and the angle give. The power and the root `light` takes are stubbed (below).
//!
//! **Not proved here:** `Shading::light` of a face whose normal is a number, for a rig of one key on a material with a specular share (400 s) and for
//! the rig of two keys, `BevelLightingType` 13 (260 to 270 s, too near the 300 s a harness is given); `diacraft_doc::bevel::profile` (sines and
//! cosines; the unit tests read every profile); `table_number` and `Light::mean` (one guard each). A normal that is no number is proved for every rig.
use super::shading::DARK_EDGE;
use super::*;

/// The `BevelLightingType` numbers of a rig of one key: 1 to 11, 14 and 15, and -1, 0 and 16, which take the stand-in rig (1).
const ONE_KEY: [i64; 16] = [-1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 14, 15, 16];
/// The rig of no key.
const NO_KEY: [i64; 1] = [12];
/// The rigs of two keys and of none.
const TWO_OR_NO_KEYS: [i64; 2] = [12, 13];
/// The `BevelMaterialType` numbers of a material with no specular share: 1, 2 and 5 to 8, and -1, 0 and 12, which take the stand-in material (1).
const MATTE: [i64; 9] = [-1, 0, 1, 2, 5, 6, 7, 8, 12];
/// Every `BevelMaterialType` number of the table, and -1, 0 and 12.
const EVERY_MATERIAL: [i64; 14] = [-1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];

/// A rig and a material picked from the real tables by a symbolic number each: every `BevelLightingType` (1 to 15) and `BevelMaterialType` (1 to 11) number they have,
/// and 0 and one past each end, which `Shading::of` gives the stand-in for.
fn any_shading(angle: f64) -> Shading {
    let (lighting, material): (i64, i64) = (kani::any(), kani::any());
    kani::assume((-1..=16).contains(&lighting) & (-1..=12).contains(&material));
    Shading::of(lighting, material, angle)
}

/// A component of a face's normal: any number from −1 to 1, or NaN.
fn any_component() -> f64 {
    let v: f64 = kani::any();
    kani::assume(v.is_nan() || (-1.0..=1.0).contains(&v));
    v
}

/// The whole share of the rig's keys: what a face struck square by every key takes of them.
fn keys_share(rig: &table::Rig) -> f64 {
    rig.key.map_or(0.0, |k| k.share) + rig.second.map_or(0.0, |k| k.share)
}

/// What `f64::powf` gives in the harnesses of `light`, for Kani's own model of a power gives any number at all: a number from 0 to 1, as every power of a base from 0 to 1
/// to an exponent from 0 up is. It asserts that each power `light` takes is of such a base and exponent, so it stands for every call it replaces.
fn a_power_from_0_to_1(base: f64, exponent: f64) -> f64 {
    assert!((0.0..=1.0).contains(&base) & (exponent >= 0.0) & exponent.is_finite());
    let power: f64 = kani::any();
    kani::assume((0.0..=1.0).contains(&power));
    power
}

/// `Shading::colour` for every rig and material of the tables, **every** colour, and every light whose share and gloss are each a number from 0 up or NaN (`light` gives
/// numbers from 0 up, see below): no channel is made of a NaN (Kani's NaN checks hold: no product or sum in it makes one), and a share or a gloss that is NaN makes the red,
/// green and blue 0, not a cast of a NaN; the alpha is the colour's own times the material's opacity, so never more than the colour's own, and the colour's own for an opaque
/// material; a share up to 1 with no gloss never brightens a channel; an unshaded material in the full light keeps the colour's red, green and blue.
#[kani::proof]
fn a_lit_faces_colour_is_never_clearer_than_its_own_and_a_dim_light_never_brightens_it() {
    let shading = any_shading(0.0);
    let base = Rgba { r: kani::any(), g: kani::any(), b: kani::any(), a: kani::any() };
    let light = Light { share: kani::any(), gloss: kani::any() };
    let from_0_up = |v: f64| v.is_nan() || (v >= 0.0 && v.is_finite());
    kani::assume(from_0_up(light.share) & from_0_up(light.gloss));
    let got = shading.colour(base, light);
    assert!(got.a <= base.a);
    if shading.opaque() {
        assert!(got.a == base.a);
    }
    let pairs = [(base.r, got.r), (base.g, got.g), (base.b, got.b)];
    if light.share.is_nan() || light.gloss.is_nan() {
        assert!((got.r == 0) & (got.g == 0) & (got.b == 0));
    }
    if light.share <= 1.0 && light.gloss == 0.0 {
        assert!((pairs[0].1 <= pairs[0].0) & (pairs[1].1 <= pairs[1].0) & (pairs[2].1 <= pairs[2].0));
    }
    if shading.material.surface == table::Surface::Unshaded && light == Light::FULL {
        assert!((got.r == base.r) & (got.g == base.g) & (got.b == base.b));
    }
    kani::cover!(light.share.is_nan(), "a share that is no number");
    kani::cover!((light.share > 1.0) & (light.gloss > 0.0) & (got.r == 255), "a bright, glossy face");
    kani::cover!((got.a < base.a) & (got.r > 0), "a clear material");
    kani::cover!(shading.material.metal & (light.gloss > 0.0) & (got.g > 0), "a metal's highlight");
}

/// One number of `list`, picked by a symbolic index.
fn pick(list: &[i64]) -> i64 {
    let i: usize = kani::any();
    kani::assume(i < list.len());
    list[i]
}

/// What `f64::sqrt` gives in the harnesses of `light`: any finite number from 0 up, as the root of a finite number from 0 up is. It asserts that each root `light` takes
/// is of such a number. (The laws of `light` hold for a half-way direction of any length, so the root's exact value is not needed, and its model is costly.)
fn a_root_from_0_up(square: f64) -> f64 {
    assert!((square >= 0.0) & square.is_finite());
    let root: f64 = kani::any();
    kani::assume((root >= 0.0) & root.is_finite());
    root
}

/// A face of the rigs `lightings` and the materials `materials`, turned by any angle (NaN and the infinities too), with a normal whose components are each from −1 to 1
/// or NaN and any `along`, and the light `light` gives it. The harnesses of `light` are split by the rig's keys (one, two, none) and by whether the material has a
/// specular share: every rig and material at once takes 400 to 500 s.
fn lit_face(lightings: &[i64], materials: &[i64]) -> (Shading, Light) {
    let shading = Shading::of(pick(lightings), pick(materials), kani::any());
    let normal = [any_component(), any_component(), any_component()];
    (shading, shading.light(normal, kani::any()))
}

/// The laws of the light `got` of `shading` on a face whose normal is no NaN or is: an unshaded material gives the full light; for any other, the share is at least the
/// rig's ambient one (half of it under dark edges), so never below 0, and at most the ambient one plus the material's diffuse share of the keys' whole share; the gloss is
/// from 0 up to the material's specular share of the keys' whole share, and none for a material with no specular share.
fn light_laws(shading: &Shading, got: Light) {
    let (rig, material) = (shading.rig, shading.material);
    if material.surface == table::Surface::Unshaded {
        assert!(got == Light::FULL);
        return;
    }
    let floor = if material.surface == table::Surface::DarkEdges { rig.ambient * (1.0 - DARK_EDGE) } else { rig.ambient };
    assert!(got.share >= floor);
    assert!(got.share >= 0.0);
    assert!(got.share <= rig.ambient + material.diffuse * keys_share(&rig));
    assert!(got.gloss >= 0.0);
    assert!(got.gloss <= material.specular * keys_share(&rig));
    if material.specular == 0.0 {
        assert!(got.gloss == 0.0);
    }
}

/// `Shading::light` (see `light_laws`) for every rig of one key and every material with no specular share, every angle, normal and `along`, with the key's direction
/// from any sine and cosine (see the module's note).
#[kani::proof]
#[kani::unwind(3)]
#[kani::stub(f64::powf, a_power_from_0_to_1)]
#[kani::stub(f64::sqrt, a_root_from_0_up)]
fn a_face_lit_by_one_key_on_a_matte_material_takes_its_ambient_light_up_to_the_keys() {
    let (shading, got) = lit_face(&ONE_KEY, &MATTE);
    light_laws(&shading, got);
    let ambient = shading.rig.ambient;
    kani::cover!(got.share > ambient + 0.1, "a face the key strikes");
    kani::cover!((shading.material.surface == table::Surface::DarkEdges) & (got.share < ambient), "a dark edge");
}

/// `Shading::light` (see `light_laws`) for the rig of no key and every material, every angle, normal and `along`: the share is the ambient one, darkened by at most half
/// under dark edges, and there is no gloss.
#[kani::proof]
#[kani::unwind(3)]
#[kani::stub(f64::powf, a_power_from_0_to_1)]
#[kani::stub(f64::sqrt, a_root_from_0_up)]
fn a_face_lit_by_no_key_takes_its_ambient_light_alone() {
    let (shading, got) = lit_face(&NO_KEY, &EVERY_MATERIAL);
    light_laws(&shading, got);
    if shading.material.surface != table::Surface::Unshaded {
        assert!((got.share <= shading.rig.ambient) & (got.gloss == 0.0));
    }
    kani::cover!((shading.material.surface == table::Surface::DarkEdges) & (got.share < shading.rig.ambient), "a dark edge");
}

/// `Shading::light` of a normal with a component that is no number, every other from −1 to 1 or NaN, for the rigs `lightings` and every material, angle and `along`: no
/// key strikes it, so it takes the ambient share alone (darkened by at most half under dark edges) and no gloss; an unshaded material gives the full light.
fn ambient_alone_for_a_nan_normal(lightings: &[i64]) -> (Shading, Light) {
    let shading = Shading::of(pick(lightings), pick(&EVERY_MATERIAL), kani::any());
    let mut normal = [any_component(), any_component(), any_component()];
    let nan: usize = kani::any();
    kani::assume(nan < 3);
    normal[nan] = f64::NAN;
    let got = shading.light(normal, kani::any());
    let (rig, material) = (shading.rig, shading.material);
    if material.surface == table::Surface::Unshaded {
        assert!(got == Light::FULL);
    } else {
        assert!(got.gloss == 0.0);
        if material.surface == table::Surface::DarkEdges {
            assert!((got.share >= rig.ambient * (1.0 - DARK_EDGE)) & (got.share <= rig.ambient));
        } else {
            assert!(got.share == rig.ambient);
        }
    }
    (shading, got)
}

/// `ambient_alone_for_a_nan_normal` for every rig of one key.
#[kani::proof]
#[kani::unwind(3)]
#[kani::stub(f64::powf, a_power_from_0_to_1)]
#[kani::stub(f64::sqrt, a_root_from_0_up)]
fn a_normal_that_is_no_number_takes_the_ambient_light_of_one_key_alone() {
    let (shading, got) = ambient_alone_for_a_nan_normal(&ONE_KEY);
    kani::cover!((shading.material.surface == table::Surface::Shaded) & (got.share < 0.5), "a dim rig");
}

/// `ambient_alone_for_a_nan_normal` for the rigs of two keys and of none.
#[kani::proof]
#[kani::unwind(3)]
#[kani::stub(f64::powf, a_power_from_0_to_1)]
#[kani::stub(f64::sqrt, a_root_from_0_up)]
fn a_normal_that_is_no_number_takes_the_ambient_light_of_two_keys_or_none_alone() {
    let (shading, got) = ambient_alone_for_a_nan_normal(&TWO_OR_NO_KEYS);
    kani::cover!((shading.rig.second.is_some()) & (got.share < 0.5), "the rig of two keys");
}

/// The bevel type for **every** number, NaN and both infinities included: 0 to 12; 0 for a number that is not one; a whole number from 0 to 12 is itself, and a number
/// past either end of the range is that end.
#[kani::proof]
fn a_bevel_type_cell_of_any_number_is_drawn_as_a_type_from_0_to_12() {
    let kind: f64 = kani::any();
    let got = bevel_type(kind);
    assert!((0..=table::PROFILES).contains(&got));
    if !kind.is_finite() {
        assert!(got == 0);
    } else if kind <= 0.0 {
        assert!(got == 0);
    } else if kind >= table::PROFILES as f64 {
        assert!(got == table::PROFILES);
    } else {
        assert!((got as f64 - kind).abs() <= 0.5);
    }
    if kind.is_finite() && kind.fract() == 0.0 && (0.0..=table::PROFILES as f64).contains(&kind) {
        assert!(got as f64 == kind);
    }
    kani::cover!(kind.is_nan(), "not a number");
    kani::cover!((kind > 0.0) & (kind < 1.0), "a number below 1");
    kani::cover!(kind > 12.5, "past the range");
    kani::cover!(got == 7, "a type inside the range");
}
