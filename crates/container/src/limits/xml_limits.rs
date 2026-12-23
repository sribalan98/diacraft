//! What an XML tree may be.

/// Element depth of an XML part (maximum seen 26). The depth of nested `Shape` elements (maximum seen 11, cap 200) is
/// inside this one: an element in a `Shape` is deeper than the shape.
pub const MAX_XML_DEPTH: usize = 200;

/// Labelled choice: the most items in one XML tree, counting each element, text run, comment, processing instruction and
/// attribute as one. The spec states none. **The most the sample-file run found in one part is 1,481,648** (a master part of 17 MB), so
/// this is four times that (real files first; 8 million was a choice before any file had been read, and a
/// tree costs about 150 bytes per item, see the OPC crate's documentation).
pub const MAX_XML_NODES: usize = 6_000_000;

/// Labelled choice: the longest single attribute value or name, in bytes as written. The spec states none. **The longest the sample-file run
/// found is 43,350 bytes**, so this is twenty-four times that (it was 16 MiB). Formulas and values are a few hundred
/// bytes; the part's own cap is what bounds the rest, and this keeps one value from being the whole part.
pub const MAX_XML_ATTR_BYTES: usize = 1024 * 1024;

/// What an XML tree may be. [`XmlLimits::default`] holds the constants above.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XmlLimits {
    /// Deepest element nesting: [`MAX_XML_DEPTH`], and never more than [`XML_DEPTH_CEILING`](crate::limits::XML_DEPTH_CEILING) whatever this says.
    pub max_depth: usize,
    /// Most items in the tree: [`MAX_XML_NODES`] (labelled choice).
    pub max_nodes: usize,
    /// Longest attribute name or value in bytes: [`MAX_XML_ATTR_BYTES`] (labelled choice).
    pub max_attr_bytes: usize,
}

impl Default for XmlLimits {
    fn default() -> Self {
        XmlLimits { max_depth: MAX_XML_DEPTH, max_nodes: MAX_XML_NODES, max_attr_bytes: MAX_XML_ATTR_BYTES }
    }
}
