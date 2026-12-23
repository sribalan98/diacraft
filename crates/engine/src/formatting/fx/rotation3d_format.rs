//! What `shape.rotation_3d` writes.

/// What `shape.rotation_3d` writes. `rotation_type` is the file's number (0 none, 1 parallel, 2 perspective, 3 to 6 oblique), the angles and the perspective degrees, the
/// distance from the ground points. Only a tile, "No Rotation" and Reset give a type; a perspective gives one by the coupling.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rotation3dFormat {
    pub rotation_type: Option<u8>,
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub z: Option<f64>,
    pub perspective: Option<f64>,
    pub keep_text_flat: Option<bool>,
    pub distance_from_ground: Option<f64>,
}

impl Rotation3dFormat {
    /// "No Rotation": the type, the three angles and the perspective.
    pub const NONE: Rotation3dFormat = Rotation3dFormat {
        rotation_type: Some(0),
        x: Some(0.0),
        y: Some(0.0),
        z: Some(0.0),
        perspective: Some(0.0),
        keep_text_flat: None,
        distance_from_ground: None,
    };
    /// 3-D Rotation's Reset: the seven cells of the section.
    pub const RESET: Rotation3dFormat = Rotation3dFormat { keep_text_flat: Some(false), distance_from_ground: Some(0.0), ..Rotation3dFormat::NONE };

    pub fn is_empty(&self) -> bool {
        *self == Rotation3dFormat::default()
    }

    /// `self` (a preset or a Reset) with every field `over` gives in place of its own. A perspective above 0 in `over` takes the type away from `self`: the coupling gives it one.
    pub fn replaced_by(self, over: Rotation3dFormat) -> Rotation3dFormat {
        let takes_type = over.perspective.is_some_and(|p| p > 0.0);
        Rotation3dFormat {
            rotation_type: over.rotation_type.or(if takes_type { None } else { self.rotation_type }),
            x: over.x.or(self.x),
            y: over.y.or(self.y),
            z: over.z.or(self.z),
            perspective: over.perspective.or(self.perspective),
            keep_text_flat: over.keep_text_flat.or(self.keep_text_flat),
            distance_from_ground: over.distance_from_ground.or(self.distance_from_ground),
        }
    }
}
