//! What `shape.bevel` writes.

use super::super::Rgb;

/// What `shape.bevel` writes. Widths, heights and sizes are points, the types, material and light are table numbers, the angle degrees.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct BevelFormat {
    pub top_type: Option<u8>,
    pub top_width: Option<f64>,
    pub top_height: Option<f64>,
    pub bottom_type: Option<u8>,
    pub bottom_width: Option<f64>,
    pub bottom_height: Option<f64>,
    pub depth_colour: Option<Rgb>,
    pub depth_size: Option<f64>,
    pub contour_colour: Option<Rgb>,
    pub contour_size: Option<f64>,
    pub material: Option<u8>,
    pub lighting: Option<u8>,
    pub lighting_angle: Option<f64>,
}

impl BevelFormat {
    /// 3-D Format's Reset: every cell of the section to 0, but the two colours, which go to the pane's own on a new shape (depth white, contour black).
    pub(crate) const RESET: BevelFormat = BevelFormat {
        top_type: Some(0),
        top_width: Some(0.0),
        top_height: Some(0.0),
        bottom_type: Some(0),
        bottom_width: Some(0.0),
        bottom_height: Some(0.0),
        depth_colour: Some(Rgb(255, 255, 255)),
        depth_size: Some(0.0),
        contour_colour: Some(Rgb(0, 0, 0)),
        contour_size: Some(0.0),
        material: Some(0),
        lighting: Some(0),
        lighting_angle: Some(0.0),
    };

    pub(crate) fn is_empty(&self) -> bool {
        *self == BevelFormat::default()
    }

    pub(crate) fn replaced_by(self, over: BevelFormat) -> BevelFormat {
        BevelFormat {
            top_type: over.top_type.or(self.top_type),
            top_width: over.top_width.or(self.top_width),
            top_height: over.top_height.or(self.top_height),
            bottom_type: over.bottom_type.or(self.bottom_type),
            bottom_width: over.bottom_width.or(self.bottom_width),
            bottom_height: over.bottom_height.or(self.bottom_height),
            depth_colour: over.depth_colour.or(self.depth_colour),
            depth_size: over.depth_size.or(self.depth_size),
            contour_colour: over.contour_colour.or(self.contour_colour),
            contour_size: over.contour_size.or(self.contour_size),
            material: over.material.or(self.material),
            lighting: over.lighting.or(self.lighting),
            lighting_angle: over.lighting_angle.or(self.lighting_angle),
        }
    }
}
