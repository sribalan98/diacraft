//! What a VSDX package holds at the document level that the model has no other field for.

use super::{Kept, Rel};
use crate::sheet::raw::{RawElement, RawNode, local_name};
use std::sync::Arc;

/// The name DiaCraft states as the application that wrote a file (`docProps/app.xml`, `Application`): the writers of the VSDX format set it, and
/// `VsdxHeld::names_diacraft` reads it back.
pub const DIACRAFT_APPLICATION: &str = "DiaCraft";

/// One row of `[Content_Types].xml`. Filled by the VSDX reader, written back by the VSDX writer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContentTypeRow {
    /// A default for an extension.
    Default {
        /// The extension, without its dot.
        extension: Arc<str>,
        /// The content type.
        content_type: Arc<str>,
    },
    /// An override for one part.
    Override {
        /// The part's name.
        part: Arc<str>,
        /// The content type.
        content_type: Arc<str>,
    },
}

/// What a VSDX package holds at the document level that the model has no other field for. Filled by the VSDX reader, written back by the VSDX writer,
/// carried by the `.odg` writer. `None` on a document that came from no VSDX file and whose window settings nothing set; **one that holds `windows` alone**
/// is a drawing of no VSDX file whose window settings were set (the model holds them as the windows part holds them), and
/// holds nothing of a package ([`VsdxHeld::holds_windows_alone`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VsdxHeld {
    /// The relationships the writer would not make itself (the package's, the document's, each page's and master's), by source part.
    pub rels: Vec<Rel>,
    /// The content-type rows beyond what the parts need.
    pub content_types: Vec<ContentTypeRow>,
    /// The elements of the properties parts (`core`, `app`) that no field of the properties reads, by element name.
    pub props_rest: Vec<(Arc<str>, Kept)>,
    /// `windows.xml`, whole: the window reads its settings from here ([`crate::WindowFlags`]), and the command that sets them writes them here.
    pub windows: Option<Arc<RawElement>>,
    /// The package holds shape data sets that the reader did not take: their part is held as bytes, and no writer replaces what it holds.
    pub shape_data_sets_unread: bool,
}

impl VsdxHeld {
    /// The text of the `Application` element of the extended properties the package held: the reader gives it to no field of the model, so it is held with the rest of the part (`props_rest`, under
    /// `Properties`), whatever prefix the file gave the element. `None` when the package held no such element. Cut to 64 characters, as the read's report is (`ReadReport::application`).
    #[must_use]
    pub fn application(&self) -> Option<String> {
        let (_, kept) = self.props_rest.iter().find(|(name, _)| &**name == "Properties")?;
        kept.kept.iter().find_map(|placed| match &placed.node {
            RawNode::Element(e) if local_name(&e.name) == "Application" => Some(e.text().trim().chars().take(64).collect()),
            _ => None,
        })
    }

    /// Whether the package says DiaCraft wrote it: its `Application` is [`DIACRAFT_APPLICATION`] (white space round it is none), as the extended properties of every file the VSDX writers make say.
    #[must_use]
    pub(crate) fn names_diacraft(&self) -> bool {
        self.application().is_some_and(|name| name.trim() == DIACRAFT_APPLICATION)
    }

    /// Whether this holds a windows part and nothing else: no relationship row, no content-type row and no element of a property part. **A model read from a package
    /// never does**: no field says the package's own rows (to the document part and the property parts), so the reader holds them. One that holds a windows part alone
    /// came from no package: its window settings were set in DiaCraft, and the VSDX model writer writes it as a drawing made new, with that windows part.
    pub fn holds_windows_alone(&self) -> bool {
        self.windows.is_some() && self.rels.is_empty() && self.content_types.is_empty() && self.props_rest.is_empty() && !self.shape_data_sets_unread
    }
}
