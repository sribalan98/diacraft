//! What an effect entry holds.

use diacraft_doc::{
    BevelEntry, CameraEntry, EffectEntry, GlowEntry, LightRigEntry, ReflectionEntry, Rotation3d, Scene3dEntry, ShadowEntry, Shape3dEntry,
};

use super::{Surface, Tone};

/// What an effect entry holds.
#[derive(Clone, Copy)]
pub(super) struct Fx {
    /// Radius and colour.
    pub(super) glow: Option<(i64, Tone)>,
    /// Blur, distance, direction and colour.
    pub(super) shadow: Option<(i64, i64, i64, Tone)>,
    /// Blur, start alpha, end position and distance.
    pub(super) reflection: Option<(i64, i64, i64, i64)>,
    /// Radius.
    pub(super) soft_edge: Option<i64>,
    /// Preset, width and height of the top bevel.
    pub(super) bevel: Option<(&'static str, i64, i64)>,
}

impl Fx {
    /// The entry the theme part writes. A bevel carries its scheme's `surface` in an `a:scene3d` and an `a:sp3d`.
    pub(super) fn entry(self, surface: Option<Surface>) -> EffectEntry {
        let bevel = self.bevel.zip(surface);
        EffectEntry {
            outer_shadow: self.shadow.map(|(blur_emu, dist_emu, dir, tone)| ShadowEntry {
                blur_emu,
                dist_emu,
                dir,
                scale_x: 1.0,
                scale_y: 1.0,
                skew_x: 0,
                skew_y: 0,
                colour: tone.colour(),
            }),
            has_inner_shadow: false,
            glow: self.glow.map(|(radius_emu, tone)| Box::new(GlowEntry { radius_emu, colour: tone.colour() })),
            soft_edge_emu: self.soft_edge,
            reflection: self.reflection.map(|(blur_emu, start_alpha, end_pos, dist_emu)| {
                // Every reflection is a mirror image below the shape, fading downwards.
                Box::new(ReflectionEntry {
                    blur_emu,
                    start_alpha,
                    start_pos: 0,
                    end_alpha: 0,
                    end_pos,
                    dist_emu,
                    dir: 5_400_000,
                    fade_dir: 5_400_000,
                    scale_x: 100_000,
                    scale_y: -100_000,
                    skew_x: 0,
                    skew_y: 0,
                    align: "bl".to_owned(),
                    rotate_with_shape: false,
                })
            }),
            scene3d: bevel.map(|(_, s)| {
                Box::new(Scene3dEntry {
                    camera: CameraEntry { preset: "orthographicFront".to_owned(), rotation: None },
                    light_rig: LightRigEntry { rig: s.rig.to_owned(), direction: s.direction.to_owned(), rotation: Some(Rotation3d::default()) },
                })
            }),
            sp3d: bevel.map(|((preset, width_emu, height_emu), s)| {
                Box::new(Shape3dEntry {
                    material: Some(s.material.to_owned()),
                    contour_width_emu: s.contour.map(|(width, _)| width),
                    bevel_top: Some(BevelEntry { width_emu, height_emu, preset: preset.to_owned() }),
                    contour_colour: s.contour.map(|(_, tone)| tone.colour()),
                    ..Shape3dEntry::default()
                })
            }),
        }
    }
}
