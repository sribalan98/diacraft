//! The kinds of items this build writes and reads.

/// The kinds of items this build writes and reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Document,
    /// The parts and custom properties of the other formats: bytes and fields that sit beside nothing the file says, so the item has no stamp (an item with no
    /// stamp is not judged).
    Parts,
    Page,
    Master,
    Style,
    Shape,
    MasterShape,
    /// Which comments answer which: a VSDX file's comments part holds no thread, so a reply is written as a comment of its own and this item names the links (none, where
    /// the drawing's comments are each a thread of their own). Its stamp is what the comments part says, so a file whose comments another program changed has the item left out, and is
    /// read by its anchors (`comments.rs`).
    Comments,
    /// The original of an SVG or WebP picture whose PNG stand-in a shape of a page shows: keyed like the shape's item,
    /// with the PNG's part, the original's type and size, and the part of DiaCraft's that holds it. Its stamp is of the PNG's bytes, so that a picture another
    /// program changed reads as that program's PNG.
    Picture,
    /// [`Kind::Picture`] of a shape of a master.
    MasterPicture,
    /// Where a data set's rows came from: what a VSDX connection does not say. Its stamp is of what the connection says, so a connection another
    /// program changed keeps its own.
    DataSource,
}

impl Kind {
    pub(crate) fn word(self) -> &'static str {
        match self {
            Kind::Document => "document",
            Kind::Parts => "parts",
            Kind::Page => "page",
            Kind::Master => "master",
            Kind::Style => "style",
            Kind::Shape => "shape",
            Kind::MasterShape => "master-shape",
            Kind::Comments => "comments",
            Kind::Picture => "picture",
            Kind::MasterPicture => "master-picture",
            Kind::DataSource => "data-source",
        }
    }

    pub(crate) fn of(word: &str) -> Option<Kind> {
        Some(match word {
            "document" => Kind::Document,
            "parts" => Kind::Parts,
            "page" => Kind::Page,
            "master" => Kind::Master,
            "style" => Kind::Style,
            "shape" => Kind::Shape,
            "master-shape" => Kind::MasterShape,
            "comments" => Kind::Comments,
            "picture" => Kind::Picture,
            "master-picture" => Kind::MasterPicture,
            "data-source" => Kind::DataSource,
            _ => return None,
        })
    }

    /// The local name of the element of the codec's vocabulary that the item's fragment is.
    pub(crate) fn fragment(self) -> &'static str {
        match self {
            Kind::Document | Kind::Parts => "document",
            Kind::Page => "page",
            Kind::Master => "master",
            Kind::Style => "style",
            Kind::Shape | Kind::MasterShape => "shape",
            Kind::Comments => "comments",
            Kind::Picture | Kind::MasterPicture => "picture",
            Kind::DataSource => "data-source",
        }
    }
}
