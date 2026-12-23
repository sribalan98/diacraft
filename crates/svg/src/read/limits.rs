//! The budgets of a read. Every one is a ceiling the caller may lower and never raise: [`Limits::held`] takes the smaller of each value and
//! its ceiling before the read starts, so that a drawing that comes through the clipboard can never cost more than this.

/// The budgets of [`crate::read::read`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Bytes of the SVG.
    pub max_input_bytes: usize,
    /// Items in the XML tree: elements, attributes, runs of text, comments.
    pub max_xml_items: usize,
    /// Nesting of the XML elements.
    pub max_xml_depth: usize,
    /// Elements drawn, those a `use` copies counted again each time.
    pub max_elements: usize,
    /// Shapes made, groups and their members counted.
    pub max_shapes: usize,
    /// Path segments, after arcs become curves.
    pub max_path_segments: usize,
    /// Characters of text.
    pub max_text_chars: usize,
    /// Bytes of style sheet text, all `style` elements together.
    pub max_style_bytes: usize,
    /// Tests of a selector against an element, each counted by what it looks through.
    pub max_css_work: u64,
    /// Bytes of the elements read as they are drawn: an element's attributes, text and children each time it is read, so that what a
    /// `use` copies and a gradient many shapes name are counted each time.
    pub max_walked_bytes: u64,
}

/// What a read cost, in the units its loops walk.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Work {
    /// Elements drawn, copies of a `use` counted.
    pub elements: u64,
    /// Shapes made, members counted.
    pub shapes: u64,
    /// Path segments after arcs become curves.
    pub path_segments: u64,
    /// Characters of text.
    pub text_chars: u64,
    /// The cost of the tests of selectors' compounds against elements.
    pub css_tests: u64,
    /// Bytes of elements read as they were drawn.
    pub walked_bytes: u64,
    /// Children looked at for the title and the description of an element.
    pub alt_children: u64,
}

impl Limits {
    /// The ceilings, which are also the defaults.
    pub const CEILING: Limits = Limits {
        max_input_bytes: 16 * 1024 * 1024,
        max_xml_items: 400_000,
        max_xml_depth: 64,
        max_elements: 20_000,
        max_shapes: 10_000,
        max_path_segments: 100_000,
        max_text_chars: 100_000,
        max_style_bytes: 256 * 1024,
        max_css_work: 2_000_000,
        max_walked_bytes: 64 * 1024 * 1024,
    };

    /// These limits, each no more than its ceiling.
    pub(crate) fn held(&self) -> Limits {
        let c = Limits::CEILING;
        Limits {
            max_input_bytes: self.max_input_bytes.min(c.max_input_bytes),
            max_xml_items: self.max_xml_items.min(c.max_xml_items),
            max_xml_depth: self.max_xml_depth.min(c.max_xml_depth),
            max_elements: self.max_elements.min(c.max_elements),
            max_shapes: self.max_shapes.min(c.max_shapes),
            max_path_segments: self.max_path_segments.min(c.max_path_segments),
            max_text_chars: self.max_text_chars.min(c.max_text_chars),
            max_style_bytes: self.max_style_bytes.min(c.max_style_bytes),
            max_css_work: self.max_css_work.min(c.max_css_work),
            max_walked_bytes: self.max_walked_bytes.min(c.max_walked_bytes),
        }
    }
}

impl Default for Limits {
    fn default() -> Limits {
        Limits::CEILING
    }
}
