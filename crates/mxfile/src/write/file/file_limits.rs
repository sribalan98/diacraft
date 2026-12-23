//! The caps (W-R12).

/// The caps (W-R12). `Default` is the reader's own (`crate::Limits::default()`): 1,000 pages, the model's shape cap,
/// 32 MiB an attribute, 64 MiB a page, 256 MiB all pages and the file, 2,000,000 elements and 6,000,000 XML items a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileLimits {
    pub max_pages: usize,
    /// The root and the layers counted.
    pub max_cells_per_page: usize,
    /// As written, escapes included.
    pub max_attr_bytes: usize,
    pub max_page_bytes: usize,
    pub max_file_bytes: usize,
    /// The elements of a page's model, which the reader counts and refuses past.
    pub max_page_elements: usize,
    /// The items of a page's XML tree: elements and attributes.
    pub max_page_items: usize,
    /// The steps of work a read of the file may take: the reader's own budget.
    pub max_read_work: u64,
    /// The bytes the model a read of the file builds may hold: the reader's own budget of memory.
    pub max_model_bytes: u64,
    /// The bytes of the file an SVG picture holds in its `content` (W-R14).
    pub max_svg_content: usize,
}

impl Default for FileLimits {
    fn default() -> Self {
        let limits = crate::Limits::default();
        let size = |bytes: u64| usize::try_from(bytes).unwrap_or(usize::MAX);
        FileLimits {
            max_pages: limits.max_pages,
            max_cells_per_page: limits.max_shapes_per_page,
            max_attr_bytes: limits.max_attr_bytes,
            max_page_bytes: size(limits.max_page_text),
            max_file_bytes: size(limits.max_file_text.min(limits.max_file_bytes)),
            max_page_elements: limits.max_page_elements,
            max_page_items: limits.max_page_items,
            max_read_work: limits.max_read_work,
            max_model_bytes: limits.max_model_bytes,
            max_svg_content: limits.max_svg_content,
        }
    }
}
