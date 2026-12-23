//! What an application did.

/// What an application did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Applied {
    /// The pages that were worked on, in the order given.
    pub pages: Vec<u32>,
    /// The pages whose cells or shapes changed.
    pub changed_pages: Vec<u32>,
    /// How many times a shape now follows the `Theme` style for a family it did not.
    pub links_made: usize,
    /// How many scheme cells local to a shape were given the page's numbers.
    pub cells_rewritten: usize,
    /// Whether the theme's part was added to the drawing.
    pub part_added: bool,
    /// Whether the `Theme` style was made, or filled in (a style of that name with no cell, which another program's save leaves).
    pub style_added: bool,
    /// How many shapes on a locked layer were passed over: a link or a cell would have been written into them.
    pub locked: usize,
    /// How many shapes that are not on a locked layer hold a number of their own that a theme lock kept (`Lock...Theme...`, `LockVariation`), whole or in part.
    pub theme_locked: usize,
}

impl Applied {
    /// Whether anything changed.
    pub fn changed(&self) -> bool {
        !self.changed_pages.is_empty() || self.part_added || self.style_added
    }
}
