//! What the tier-2 data of a shape carried over the markup's turn: a cell that DiaCraft's data holds stays a cell of the model, whatever its value comes to in the frame it is taken into, and a route it holds is already in the shape's own axes.

/// What the tier-2 data of a shape carried over the markup's turn: a cell that DiaCraft's data holds stays a cell of the model, whatever its value comes to in the frame it is taken into, and a
/// route it holds is already in the shape's own axes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::read::elements::shapes) struct Carried {
    pub angle: bool,
    /// The carried angle is the turn the markup says, as DiaCraft wrote it, and not the markup's own number in its place: it may be a turn past a half turn, which stays one.
    pub angle_stands: bool,
    pub flip_x: bool,
    pub flip_y: bool,
    pub geometry: bool,
}

impl Carried {
    pub(in crate::read::elements::shapes) fn of(tier2: &crate::ext::payload::Tier2, geometry: bool) -> Carried {
        Carried {
            angle: tier2.cells.contains_key("Angle"),
            angle_stands: false,
            flip_x: tier2.cells.contains_key("FlipX"),
            flip_y: tier2.cells.contains_key("FlipY"),
            geometry,
        }
    }
}
