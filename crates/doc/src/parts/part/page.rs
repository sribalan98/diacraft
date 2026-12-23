//! One page of a document: a row of the pages index with its sheet and, when it has a part, its shapes.

use super::{Connects, leave_package_ext};
use crate::held::odf::OdfPage;
use crate::parts::package::Ext;
use crate::parts::shape::{ShapeList, with_rel_source};
use crate::sheet::Sheet;
use crate::sheet::raw::{Passthrough, RawAttrs};
use std::sync::Arc;

/// One page of a document: a row of the pages index with its sheet and, when it has a part, its shapes.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    /// `ID`: an opaque unsigned 32-bit key; 0 is usual in files. Unique within the document.
    pub id: u32,
    /// `Name`: what a person typed, and what the tabs show.
    pub name: Arc<str>,
    /// `NameU`: the universal name. Opening a file reads it; renaming a page leaves it, and a new page gets the name.
    pub name_u: Option<Arc<str>>,
    /// `Background`: this page is a background page. Absent means foreground.
    pub background: bool,
    /// `BackPage`: the `ID` of this page's background page. A hostile file can make these a cycle: see
    /// [`crate::Document::background_chain`].
    pub back_page: Option<u32>,
    /// The `r:id` of the `Rel` naming the page's part, kept so a writer gives the relationship back under the same id. `None`
    /// for a page with no part: such a page has a sheet and no shapes.
    pub rel_id: Option<Arc<str>>,
    /// The `PageSheet`: `PageWidth`, `PageHeight` and the rest.
    pub sheet: Arc<Sheet>,
    /// The shapes of the page part, in file order.
    pub shapes: ShapeList,
    pub connects: Connects,
    /// `ViewScale`, `ViewCenterX`, `ViewCenterY`, `IsCustomName`, `ReviewerID`, `AssociatedPage`, and any other attribute.
    pub raw: RawAttrs,
    pub passthrough: Passthrough,
    /// The page's ODF data (master page and layout names and properties, units, the stamp of its cells) and the VSDX elements and unknown `.diacraft`
    /// content it had no slot for. Filled by the `.odg`, VSDX and `.diacraft` readers.
    pub ext: Ext<OdfPage>,
    /// The name of the page's part in the package it came from, beside [`Page::rel_id`]: a writer gives the part back under it, so relationships from
    /// held parts point at the right part. `None` for a page that came from no package. Filled by the VSDX reader.
    pub part_name: Option<Arc<str>>,
}

impl Page {
    /// A page with this `ID` and name, an empty sheet and no shapes.
    pub fn new(id: u32, name: &str) -> Page {
        Page {
            id,
            name: Arc::from(name),
            name_u: Some(Arc::from(name)),
            background: false,
            back_page: None,
            rel_id: None,
            sheet: Arc::new(Sheet::default()),
            shapes: ShapeList::new(),
            connects: Connects::default(),
            raw: RawAttrs::new(),
            passthrough: Passthrough::new(),
            ext: Ext::default(),
            part_name: None,
        }
    }

    /// The page as the page of a copy: it names no part and no relationship of the package it was read from (`part_name`, `rel_id`, what the `Rel` of its row held, and what the
    /// root of its part held: the spelling of the package it came from), and the package it is written into gives it a part of its own, so that two pages never name one part.
    /// What is the page's own stays, as for [`Master::leave_package`](crate::parts::part::Master::leave_package): the nodes its `Shapes` and its `Connects` hold beside the shapes, its ODF and unknown `.diacraft`
    /// content, and the prefixes the root of its part declared (an attribute or an element kept below the root may be in one of them). **The relationship ids of its shapes name rows of the
    /// part it left**, so each shape that relies on one says so ([`Shape::rel_source`](crate::Shape::rel_source)). A copy of a copy left no part, and its shapes keep what the first copy's say.
    pub fn leave_package(&mut self) {
        if let Some(named) = self.part_name.as_deref().and_then(|part| with_rel_source(&self.shapes, part)) {
            self.shapes = named;
        }
        self.rel_id = None;
        self.part_name = None;
        leave_package_ext(&mut self.ext, "PageContents");
    }
}
