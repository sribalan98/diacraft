//! The reader: how a file is recognised, its pages decoded, its cells read into a graph, and a drawing found inside an image.

pub mod cells;
pub mod decode;
pub mod embed;
pub mod file;
pub mod geom;
pub mod sniff;
