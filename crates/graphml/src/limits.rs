//! The limits of a read, each inside the range the specification gives it.
//!
//! A file past a limit is refused in words that name the limit, unless the row says that something is cut or left out and counted. No limit is a time.

/// Most bytes of a file, checked before it is read whole.
pub const MAX_FILE_BYTES: usize = 16 << 20;

/// Most elements inside elements.
pub(crate) const MAX_XML_DEPTH: usize = 128;

/// Most elements, attributes and runs of text.
pub(crate) const MAX_XML_ITEMS: usize = 4_000_000;

/// Most bytes of one attribute's value.
pub(crate) const MAX_ATTRIBUTE_BYTES: usize = 1 << 20;

/// Most steps of the look-ups that find the namespace of each name. A real file takes a few for an element. A name is looked for among the open elements
/// that declare its prefix, and only those held open beside it count toward this: the reader lets go of each element before it goes on to the next, so that
/// no file comes near it, and one that did would be refused and not cost the square of its size.
pub(crate) const MAX_NAMESPACE_STEPS: usize = 64_000_000;

/// Most graphs at the top, each of which is a page.
pub const MAX_GRAPHS: usize = 128;

/// Most levels of graphs inside nodes.
pub(crate) const MAX_NESTING: usize = 32;

/// Most nodes, every level counted.
pub const MAX_NODES: usize = 8_192;

/// Most edges and hyperedges.
pub const MAX_EDGES: usize = 16_384;

/// Most keys.
pub(crate) const MAX_KEYS: usize = 2_048;

/// Most data values held, each node and edge counted with its own and the defaults it takes.
pub(crate) const MAX_VALUES: usize = 262_144;

/// Most control points of one edge. The path of an edge with more is left out and counted, and the edge is routed.
pub const MAX_POINTS_EACH: usize = 16_384;

/// Most control points of all the edges.
pub const MAX_POINTS: usize = 1_000_000;

/// Most bytes of one data value. A longer one is cut and counted.
pub const MAX_VALUE_BYTES: usize = 128 << 10;

/// Most data values one shape holds. The rest are left out and counted.
pub const MAX_ROWS: usize = 512;

/// Most characters of a label. A longer one is cut and counted.
pub const MAX_LABEL_CHARS: usize = 8_192;

/// Most bytes of text held, a value counted once for each element that holds it.
pub(crate) const MAX_HELD_TEXT: usize = 128 << 20;

/// Furthest a coordinate is from 0, and the largest width and height, in the file's units.
pub(crate) const MAX_COORDINATE: f64 = 720_000.0;

/// Least width and height of a node, in the file's units: a drawing keeps no smaller length apart from 0.
pub(crate) const MIN_SIDE: f64 = 0.001;

/// Largest font size and line width, in the file's units.
pub(crate) const MAX_SIZE: f64 = 1_000.0;

/// What one item of the parsed tree may cost at the worst, its strings counted apart: the figure the other readers of this parser's trees have.
pub(crate) const TREE_ITEM_BYTES: u64 = 368;
