//! **The face of a group: the one more member that holds the figure the group draws itself and its own words**: a `draw:g` holds no geometry and no text, so a group's own `Geometry` (a face's disc and mouth, a cylinder's body, a ribbon's panels) and its own words (an org chart position's name and title) were drawn by DiaCraft alone, and other programs drew only the members.

use crate::write::elements::groups::FaceMark;

/// **The face of a group: the one more member that holds the figure the group draws itself and its own words**: a `draw:g` holds no
/// geometry and no text, so a group's own `Geometry` (a face's disc and mouth, a cylinder's body, a ribbon's panels) and its own words (an org chart position's name and title) were drawn by
/// DiaCraft alone, and other programs drew only the members. The member is a custom shape on the group's frame whose path is that `Geometry` (or, for a group that draws none, the frame's
/// rectangle with no fill and no line), whose text is the group's, and whose own automatic style carries `FACE_ATTR`; it is placed first when the group draws its members over its own
/// drawing (`DisplayMode` 1) and last otherwise. **The entry still carries the group's `Geometry`** (and the frame it keeps), and DiaCraft's reader reads a group that has an
/// entry by it, as before; the words are read from the face for every group, since they are the file's own (tier 1), with DiaCraft's data of them on the face's style beside them.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Face {
    /// The member is the group's first, behind its members (`DisplayMode` 1); otherwise its last.
    pub behind: bool,
    /// The member's `draw:enhanced-path`, in the view box `0 0 21600 21600` (`geometry::drawn_outline`), for a face that holds the group's figure; `None` for a text face (`TEXT_FACE_PATH`).
    pub path: Option<String>,
    /// The rows the path was made from, which its making walked.
    pub rows: usize,
    /// The face holds the group's words.
    pub words: bool,
}

impl Face {
    /// What the face's own style says it holds.
    pub(crate) fn mark(&self) -> FaceMark {
        if self.path.is_some() { FaceMark::Figure } else { FaceMark::Text }
    }
}
