//! Shapes: a `Shape` element of a page or master part, with its sheet, its text and its members.
//!
//! The sheet is the shape. Position, size, rotation, geometry, connection points, text transform, line and fill are all
//! cells of [`Shape::sheet`]; nothing here caches any of them (`AGENTS.md`: no second source of truth). What a shape holds
//! besides its sheet is what the file holds outside the cells: its identity, its ties to a master, its text and its members.

mod foreign_data;
mod rel_source;
mod shape_type;
mod walk;

pub use foreign_data::{ForeignData, Media};
pub use rel_source::REL_SOURCE;
pub use shape_type::ShapeType;
pub use walk::ShapeWalk;

pub(crate) use rel_source::with_rel_source;

use std::sync::Arc;

use crate::held::odf::{OdfShape, OdfText};
use crate::parts::package::Ext;
use crate::sheet::Sheet;
use crate::sheet::raw::{Passthrough, RawAttrs, RawNode};
use crate::sheet::shared_vec::SharedVec;

/// Most levels of nested `Shape` elements: the cap (median 2, 99th percentile 8, maximum seen 11). Every
/// walk of a shape tree in this crate stops at it ([`ShapeList::walk`] where its caller says), and the reader of a file refuses a part nested deeper.
pub const MAX_SHAPE_DEPTH: usize = 200;

/// One piece of a shape's text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextPart {
    /// Characters, exactly as the file had them, blanks and line breaks included (`xml:space="preserve"`, R4 of the document spec).
    Chars(Arc<str>),
    /// `<cp IX="..."/>`: from here on, runs use `Character` row `IX`, until the next one.
    Cp(u32),
    /// `<pp IX="..."/>`: `Paragraph` row `IX`.
    Pp(u32),
    /// `<tp IX="..."/>`: `Tabs` row `IX`.
    Tp(u32),
    /// `<fld IX="...">text</fld>`: `Field` row `IX`, and the displayed form of the field.
    Fld { ix: u32, text: Arc<str> },
    /// Anything else inside `Text`: a marker whose `IX` is not a number, an unknown element. **VSDX's** markup, like every `raw` and `passthrough`.
    Raw(RawNode),
    /// A node the `.odg` reader kept inside the text (a bookmark, a field it does not map): **ODF's** markup, never written into VSDX. The
    /// `.odg` writer writes it where it stands, and rendering and text extraction treat it as they treat [`TextPart::Raw`]. **Boxed**, so that the
    /// part is 48 bytes and not 56: it is rare, and a text of a million markers is a million parts.
    OdfRaw(Box<RawNode>),
    /// A node a newer `.diacraft` kept inside the text and this build does not know (filled by the `.diacraft` reader). No foreign writer emits it, and
    /// rendering and text extraction treat it as they treat [`TextPart::Raw`].
    NativeRaw(Box<RawNode>),
}

/// A shape's `Text` element: mixed content. The markers and the rows they name must stay in
/// step, so the text is kept in pieces, not flattened.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Text {
    pub parts: Vec<TextPart>,
    /// The text's ODF data: the style each paragraph and run named, held per paragraph and per run with a stamp of its own, and what its markup held that
    /// nothing else does, tagged by format (see [`crate::package`]). Filled by the `.odg` and `.diacraft` readers.
    ///
    /// **It is the file's paragraphs, in the file's order** (an [`OdfParagraph`](crate::OdfParagraph) for each `text:p` the file had), and not the paragraphs
    /// of these parts: the writer matches the file's paragraphs to the text's by content when it saves, as its paragraph plan does (`write/runs.rs`, `plan`:
    /// the same characters and the same rows, at the head and the tail, then by the characters; two lists of one length are paired paragraph by paragraph), so a
    /// newline typed before a held paragraph leaves its style on it, and an edit of one paragraph leaves the others'. So **an edit of a text carries the slot
    /// forward** (`shape.set_text`, a range of it, and `text.format` do), and a text made new (a shape operation's, a text box's) starts with an empty one: nothing
    /// held is taken for what is new.
    pub ext: Ext<OdfText>,
}

/// A `Shape` element.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shape {
    /// `ID`: an unsigned 32-bit key, any value, not unique across a part.
    pub id: u32,
    /// `Name` and `NameU`: the local and universal names.
    pub name: Option<Arc<str>>,
    pub name_u: Option<Arc<str>>,
    pub kind: ShapeType,
    /// `Master`: the `ID` of the master this shape is an instance of.
    pub master: Option<u32>,
    /// `MasterShape`: the `ID` of the shape in the master of the nearest ancestor holding `Master` that this shape stands for.
    /// Ignored on a shape that has `Master`.
    pub master_shape: Option<u32>,
    /// `Del`: a shape inherited from a master that was deleted locally. Such a `Shape` is a **deleted-member marker and no shape**:
    /// it is left out of every count of shapes, every lookup by `ID` and every check of `ID`s, inherits nothing, is not drawn,
    /// selected, listed or exported, and no edit writes into it. It is kept for the save only, where it stands among its siblings.
    pub del: bool,
    /// The shape's cells, sections and style links.
    pub sheet: Arc<Sheet>,
    pub text: Option<Arc<Text>>,
    /// `Data1`, `Data2`, `Data3`: text MS-VSDX calls unused, read by the functions of the same names.
    pub data1: Option<Arc<str>>,
    pub data2: Option<Arc<str>>,
    pub data3: Option<Arc<str>>,
    pub foreign: Option<Arc<ForeignData>>,
    /// The members of a group, in file order.
    pub children: ShapeList,
    /// Attributes with no field: `OriginalID`, `UniqueID`, `IsCustomName`, `IsCustomNameU`, and any other.
    pub raw: RawAttrs,
    /// Elements with no field, between the typed children where the file put them.
    pub passthrough: Passthrough,
    /// The shape's ODF data (its automatic style name, held values, units, kept markup) and the VSDX elements and unknown `.diacraft` content it had no
    /// slot for. Filled by the `.odg`, VSDX and `.diacraft` readers; see [`crate::package`].
    pub ext: Ext<OdfShape>,
}

/// The shapes of a page, a master or a group, in file order: a later shape draws in front of an earlier one,
/// so the order is data. A persistent list, so editing one shape of ten thousand copies a few
/// hundred reference counts and not the page: see [`SharedVec`].
pub type ShapeList = SharedVec<Arc<Shape>>;

impl Shape {
    /// An empty shape with this `ID` and an empty sheet.
    pub fn new(id: u32) -> Shape {
        Shape { id, ..Shape::default() }
    }

    /// Whether the shape holds a member that is no deleted-member marker ([`Shape::del`]): a marker is no shape of the drawing, so a shape whose members are all markers is no group of it.
    pub fn has_members(&self) -> bool {
        self.children.iter().any(|member| !member.del)
    }
}
