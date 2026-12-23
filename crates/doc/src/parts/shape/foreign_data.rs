//! `ForeignData`: what a `Foreign` shape shows.

use crate::parts::package::{Ext, Kept};
use crate::sheet::raw::{Passthrough, RawAttrs};
use std::sync::Arc;

/// A picture held by the package, as the reader found it through a relationship, shared by every shape that shows it.
/// The bytes are the part's, unchanged; the model never decodes them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Media {
    /// The part's name in the package.
    pub part: Arc<str>,
    pub content_type: Arc<str>,
    pub bytes: Arc<[u8]>,
}

/// `ForeignData`: what a `Foreign` shape shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ForeignData {
    /// Every attribute, verbatim and in order (`ForeignType`, `ObjectType`, `ShowAsIcon`, `ObjectWidth`, `ObjectHeight`,
    /// `MappingMode`, `ExtentX`, `ExtentY`, `CompressionType`, `CompressionLevel`): the reader and the renderer take the ones
    /// they use with [`ForeignData::attr`].
    pub attrs: RawAttrs,
    /// The `r:id` of the `Rel`, kept so that a writer gives the relationship back under the same id.
    pub rel_id: Option<Arc<str>>,
    /// The picture to draw: the target of the relationship when it is a picture, or the picture an unsupported target
    /// (an embedded object) falls back to. `None` when there is none, or the reader could not load it.
    pub picture: Option<Arc<Media>>,
    /// Text inside the element: the schema makes it mixed content.
    pub text: Option<Arc<str>>,
    pub passthrough: Passthrough,
    /// What the element holds that no field reads, tagged by format (an ODF picture's link type and MIME type, a newer `.diacraft`'s additions); see
    /// [`crate::package`]. Filled by the `.odg` and `.diacraft` readers.
    pub ext: Ext<Kept>,
}

impl ForeignData {
    /// An attribute's value, matched exactly.
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.get(name)
    }

    /// Whether the picture is all it shows: of the types of R42, those whose relationship leads to the picture itself, and not to an object beside it.
    pub fn is_picture(&self) -> bool {
        matches!(self.attr("ForeignType"), Some("Bitmap" | "EnhMetaFile" | "MetaFile"))
    }
}
