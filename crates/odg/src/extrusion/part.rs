//! **The six parts of an extrusion that are judged and read each on its own**.

use crate::extrusion::COLOUR;
use crate::extrusion::DEPTH;
use crate::extrusion::LIGHT;
use crate::extrusion::MATERIAL;
use crate::extrusion::Name;
use crate::extrusion::ON;
use crate::extrusion::PARTS;
use crate::extrusion::TURN;

/// **The six parts of an extrusion that are judged and read each on its own**.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    /// Whether there is a solid at all.
    On,
    Depth,
    Turn,
    Colour,
    Light,
    Material,
}

impl Part {
    /// The attributes of the part.
    pub(crate) fn names(self) -> &'static [Name] {
        match self {
            Part::On => &ON,
            Part::Depth => &DEPTH,
            Part::Turn => &TURN,
            Part::Colour => &COLOUR,
            Part::Light => &LIGHT,
            Part::Material => &MATERIAL,
        }
    }

    /// The cells DiaCraft's data judges by the part's attributes.
    pub(crate) fn cells(self) -> &'static [&'static str] {
        match self {
            Part::On => &["BevelTopType", "BevelBottomType"],
            Part::Depth => &["BevelDepthSize"],
            Part::Turn => &["RotationType", "RotationXAngle", "RotationYAngle", "Perspective"],
            Part::Colour => &["BevelDepthColor"],
            Part::Light => &["BevelLightingType", "BevelLightingAngle"],
            Part::Material => &["BevelMaterialType"],
        }
    }

    /// The part the attribute `name` is of.
    pub(crate) fn of(name: Name) -> Option<Part> {
        PARTS.into_iter().find(|part| part.names().contains(&name))
    }

    pub(super) fn at(self) -> usize {
        match self {
            Part::On => 0,
            Part::Depth => 1,
            Part::Turn => 2,
            Part::Colour => 3,
            Part::Light => 4,
            Part::Material => 5,
        }
    }
}
