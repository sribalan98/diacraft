//! The shape elements of a page as the reader reads them: each shape in document order with its frame and turn (`shapes.rs`), plain geometry
//! (`geometry.rs`), custom geometry with its equations and presets (`custom.rs`, `equations.rs`), connectors and their glue, to a shape or to another
//! connector (`connectors.rs`, `onto.rs`), a shape's text (`text.rs`), its title and description (`alt.rs`), and an extrusion (`extrude.rs`). Every
//! cap is checked before what it counts is stored, as everywhere in the reader (`read.rs`).

pub(super) mod alt;
pub(crate) mod connectors;
pub(super) mod custom;
pub(super) mod equations;
pub(super) mod extrude;
pub(crate) mod geometry;
pub(super) mod onto;
pub(crate) mod shapes;
pub(super) mod text;
