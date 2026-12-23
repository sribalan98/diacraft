//! What a read cost, in the units each loop walks: a test holds a read to these and not to a time.

/// What a read cost, in the units each loop walks: a test holds a read to these and not to a time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReadWork {
    /// The package's own read: the archive, the manifest and the two trees (the container's counts).
    pub package: diacraft_container::Work,
    /// Elements of the trees the reader visited.
    pub elements: u64,
    /// Attributes the reader resolved, each once.
    pub attributes: u64,
    /// Steps along `style:parent-style-name` links, and lookups of a property along a chain of styles.
    pub style_steps: u64,
    /// Path commands, coordinate pairs and transform terms parsed.
    pub path_units: u64,
    /// Pieces of text walked: text runs, spaces, tabs, line breaks and spans.
    pub text_units: u64,
    /// Items charged to [`crate::Limits::max_items`]: cells, rows, sections, shapes, text pieces, and the markup kept unmodelled.
    pub items: u64,
    /// Bytes of `meta.xml` and `settings.xml` parsed.
    pub small_part_bytes: u64,
    /// Bytes of text made for the shapes, charged to [`crate::Limits::max_text_bytes`] before it is made.
    pub text_bytes: u64,
    /// Names looked up in one step each: a shape's layer, a page's master page.
    pub name_lookups: u64,
    /// Bytes of names hashed to look a list style, a font face, a dash, a gradient, a marker or a linked style up by name: each name's
    /// length, for each lookup made. A list that names no style of its own reads its enclosing list's, a face name held in one place is
    /// looked up once, and the dash, gradient, marker and link names a style holds once when its part is read, however many lists, runs
    /// and shapes show them.
    pub name_bytes: u64,
    /// Style property values parsed: each value a style holds as a length, a percentage, a colour, a size and so on, once, when its style is
    /// read, whatever the number of runs, paragraphs, list items and shapes that show it. A value is read into its typed form then, and
    /// every use reads the typed form (`read/styling/typed.rs`).
    pub value_parses: u64,
    /// Levels of list styles visited to choose the one a list's depth names: the most a binary search of the style's levels can take, for
    /// each list that has a style.
    pub list_levels: u64,
    /// Bytes of texts compared one by one to tell whether two cells hold the same value or the same formula: the length of each pair of
    /// texts of one length, held in two places, that is no longer than a short text (64 bytes). A longer text is a style's text (a font's
    /// family, a bullet), one shared value for every cell that shows it, so two cells show the same one or two different ones and no byte
    /// is read. What the count holds is the short texts (colours, numbers), at most 64 bytes a comparison, and a style's long text does
    /// not add to it however many shape-style pairs show it.
    pub compared_bytes: u64,
    /// Tab stops walked to tell whether two lists of them are the same: the length of a style's list when the style is read, to share it
    /// with an equal list (and again for each equal-length list of the same hash it is compared with), and nothing for a shape-style pair,
    /// which compares the lists by identity.
    pub tab_stops_walked: u64,
    /// Entries of one conversion's cell list visited by the search for the cell of the same name in another's, for each cell of the
    /// first: bounded by the cells a conversion can give, and not by anything a style holds.
    pub cells_scanned: u64,
    /// Equations of enhanced geometries evaluated: each once, in dependency order, whatever number of equations and parameters read it.
    pub equations: u64,
    /// Steps of the walk over the equations' dependencies: each dependency looked at once and each equation once, however they refer to one
    /// another (cycles and back-edges included).
    pub equation_steps: u64,
    /// Operations run to evaluate equations and the parameters of paths, handles, glue points and text areas.
    pub equation_ops: u64,
    /// Steps of the search for rings among the connectors that name connectors: each such connector once, each edge from it to a connector it
    /// names once, and each connector taken off the search's stack once, however the connectors name one another (rings and back-edges included).
    pub ring_steps: u64,
    /// Bytes of expression text compiled for enhanced geometries: each equation's formula and each parameter of a path, a glue point or a
    /// text area that is not a plain number, once. A parameter's bytes are charged to the items (one for 64 bytes) when it is read, so an
    /// arc that makes no row still pays for its parameters.
    pub expression_bytes: u64,
    /// Nodes of the formula trees the reader parsed for cells, each tree once however many cells share it. Each node is charged to the items
    /// at the formula crate's bytes a node, so that a tree costs by its nodes and not by the length of its text.
    pub formula_nodes: u64,
    /// Bytes of pictures the model holds: each part once, however many frames name it, and each inline picture as decoded.
    pub media_bytes: u64,
    /// Connection records worked out from DiaCraft's glue formulas, each page's charged to [`crate::Limits::max_items`] before the next page's are made.
    pub glue_records: u64,
    /// The items of [`ReadWork::items`] that DiaCraft's document file cost: its bytes, the entries it holds for groups (read ahead of the pages) and the rest of it, read over the
    /// document. A save asks for it: what the rest of the file costs is `items` less this, and what is left of the reader's items for a document file the save writes.
    pub docfile_items: u64,
    /// The most shapes held at once, each group and each member counted: every shape of the pages and the master pages for a read that makes a model, and those of one top-level shape for a read of the
    /// package data alone ([`crate::read_package_data`]), which lets go of each once it is read.
    pub most_shapes_held: u64,
    /// The items of [`ReadWork::items`] that the children of the pages and of the master pages cost (shapes, kept markup and comments) and that go with them: not those that pay for what the read holds
    /// for the shapes to come (a style worked out once, a parsed formula, a shared list).
    pub shape_items: u64,
    /// The most of [`ReadWork::shape_items`] that one child of a page cost: a group with all its members.
    pub largest_shape_items: u64,
    /// What the model that those items were counted for holds ([`crate::ReadCost::shape_figures`]).
    pub shape_figures: crate::figures::Figures,
    /// Places of the document's user-defined properties looked at when the properties DiaCraft's data holds are put back over them: each
    /// property that matches takes one place.
    pub places_looked_at: u64,
    /// Bytes of the long texts (over 64 bytes, a style's text such as a font's family) of text rows that are hashed into stamps and
    /// fingerprints, or copied to spell them: a long text that many shapes show is one text, and the rows that hold it in the same way are
    /// worked out once.
    pub stamped_bytes: u64,
    /// Bytes looked at to tell the kind of a picture by its first bytes (at most 64 KiB of one): once for each picture part, however
    /// many frames name it, and for each inline picture.
    pub scanned_bytes: u64,
}

impl ReadWork {
    /// What the read cost, as a save's memory estimate counts it ([`crate::index::ReadCost`]): the tree is the larger of what the read
    /// counted (its elements and attributes, and the events it parsed), at most the reader's cap.
    pub(crate) fn cost(&self) -> crate::index::ReadCost {
        let nodes = self.elements.saturating_add(self.attributes).saturating_add(self.package.xml_events);
        crate::index::ReadCost {
            items: self.items,
            media_bytes: self.media_bytes,
            tree_nodes: nodes.min(crate::limits::MAX_READ_XML_NODES as u64),
            inflated_bytes: self.package.inflated,
            figures: crate::figures::Figures::default(),
            shape_items: self.shape_items,
            largest_shape_items: self.largest_shape_items,
            shape_figures: self.shape_figures,
        }
    }
}
