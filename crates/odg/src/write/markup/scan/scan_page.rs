//! A page of the part: a `draw:page` of `content.xml`, or a `style:master-page` of `styles.xml`.

use crate::write::markup::scan::LayerTag;
use crate::write::markup::scan::ScanLink;
use crate::write::markup::scan::ScanShape;

/// A page of the part: a `draw:page` of `content.xml`, or a `style:master-page` of `styles.xml`.
#[derive(Debug, Default)]
pub(crate) struct ScanPage {
    /// The page's start tag, the white space before it, and the namespace scope it sees.
    pub open: (usize, usize),
    pub lead: usize,
    pub scope: u32,
    /// The page's `draw:name` or `style:name`, its master page (`draw:master-page-name`) or, for a master page, its layout
    /// (`style:page-layout-name`) and display name.
    pub name: Option<String>,
    pub master: Option<String>,
    pub layout: Option<String>,
    pub display: Option<String>,
    pub close_start: usize,
    pub end: usize,
    /// The page is written as an empty element (`<draw:page .../>`, which LibreOffice writes for a page that holds no shape): its end is its start tag's,
    /// and what a save puts in it needs the element opened first. `qname` is its qualified name as written, which its end tag is made under.
    pub empty: bool,
    pub qname: String,
    /// The page's shape elements in document order: the one numbered `n` is `shapes[n - 1]`.
    pub shapes: Vec<ScanShape>,
    /// The page's hyperlinks in document order, those round no shape among them.
    pub links: Vec<ScanLink>,
    /// Where the page's leading children end that the ODF 1.4 schema puts before its shapes (`svg:title`, `svg:desc`, `draw:layer-set`, `office:forms`), when it has any before its
    /// first shape: a shape put first on the page goes after them, as the schema asks.
    pub first_place: Option<usize>,
    /// The declarations the page's own start tag makes (prefix and URI, in order), when the page is a child of the element whose bindings `Scopes::holder_binding` gives: what is
    /// bound where a new shape is put in it is these over those. `None` for a page of any other holder.
    pub ns: Option<Vec<(String, String)>>,
    /// The `draw:layer` elements of the page's own layer set (its first `draw:layer-set`, the one the reader makes its `Layer` rows of) that the reader makes rows of, in order,
    /// when the scan was asked for them (`Ask::page_layers`): what a save that changes a flag of one writes on.
    pub layers: Vec<LayerTag>,
    /// Where the scan is in the page's layer sets: 0 before the first, 1 inside it, 2 after it.
    pub layer_sets: u8,
    /// The page's annotation children (`office:annotation`, or LibreOffice's `officeooo:annotation`), each as where its unit starts (the white space before it) and where it ends, in
    /// order, when the scan was asked for them (`Ask::annotation_pages`): what a save that rewrites the page's comments takes out.
    pub annotations: Vec<(usize, usize)>,
    /// The prefixes the page's own start tag declares: an annotation written in the page is not written under one of them for a namespace it does not name.
    pub declared: Vec<String>,
}

impl ScanPage {
    /// The shape element numbered `ordinal`.
    pub(crate) fn shape(&self, ordinal: u32) -> Option<&ScanShape> {
        self.shapes.get((ordinal as usize).checked_sub(1)?)
    }

    /// The hyperlink at `at` among the page's.
    pub(crate) fn link(&self, at: Option<u32>) -> Option<&ScanLink> {
        self.links.get(at? as usize)
    }

    /// The hyperlinks round `shape` that no shape stands between, the innermost first.
    pub(crate) fn links_round(&self, shape: &ScanShape) -> impl Iterator<Item = &ScanLink> {
        std::iter::successors(self.link(shape.link), move |link| self.link(link.outer))
    }

    /// Where the unit of `shape` starts and ends: the shape with the hyperlinks round it, which go where it goes. **A save that takes a unit out, moves it or puts something beside it
    /// has one shape in each hyperlink it does so in** ([`super::super::links::divide`]).
    pub(crate) fn unit(&self, shape: &ScanShape) -> (usize, usize) {
        let outermost = self.link(shape.link).and_then(|link| self.link(Some(link.outermost)));
        (shape.lead, outermost.map_or(shape.end, |link| link.end))
    }
}
