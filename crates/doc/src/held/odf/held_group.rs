//! How the held values are grouped: the eight groups, and the hyperlinks round a shape.

/// How the held values are grouped: the eight groups, and the hyperlinks round a shape.
///
/// **A group is only a grouping**. A shape's `held` list may hold several values of one group, and each carries its own stamp
/// ([`Held::stamp`](crate::held::odf::Held::stamp)) over the cells R22 names for that value, so that an edit of one cell drops the values that rest on it and no others (a colour edit
/// leaves a dash alone). The lists [`HeldGroup::cells`] and [`HeldGroup::sections`], and the rows some groups rest on besides, are what the table gives each group in
/// all, the union of what its values rest on: **the reader of a file stamps a value by the spec's list for that value, never by a group's.** `LineWeight`
/// is in one group only, `LineEnds`, for the width of DiaCraft's own marker that no size class matches: a foreign marker's width and a dash's lengths are
/// their own, so a weight edit leaves both right.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HeldGroup {
    /// `draw:fill` as `gradient`, `hatch` or `bitmap`, its names and parameters, `draw:opacity-name`: the gradient stops are the rows of `FillGradient`.
    Fill,
    /// A dash DiaCraft did not write and `draw:stroke-linejoin`.
    Line,
    /// A marker DiaCraft did not write at either end, with its width and centre flag.
    LineEnds,
    /// The shadow attributes the table does not map.
    Shadow,
    /// The text area's alignment (`justify`), padding as one attribute and writing mode.
    Text,
    /// A shear and the extra terms of `draw:transform`, and the form a circle or ellipse given by its centre was written in. **Not stamped**: these are
    /// judged by the shape's pose on the page through every enclosing group, so a value of this group has no stamp and the group stamps no cell.
    Frame,
    /// A glue point's element: held on a `Connection` row and stamped by that row **whole** ([`crate::held::stamp::stamp_row`]: every cell the row holds, and not four
    /// that a list names), so the group names no cell and no section: its stamp is the row.
    Glue,
    /// The kept `draw:enhanced-geometry`, whole: its stamp is rows, the `Geometry` sections and the `User` rows `ODFEq<i>`, and no cell.
    Geometry,
    /// A `draw:a` the shape's element stands in: its attributes, and its other children, each `after` 0 before the shape and 1 after it.
    /// One value for each `draw:a`, the outermost first. **Not stamped**: no cell of the shape says it.
    Link,
}

impl HeldGroup {
    /// Every group.
    pub const ALL: [HeldGroup; 9] = [
        HeldGroup::Fill,
        HeldGroup::Line,
        HeldGroup::LineEnds,
        HeldGroup::Shadow,
        HeldGroup::Text,
        HeldGroup::Frame,
        HeldGroup::Glue,
        HeldGroup::Geometry,
        HeldGroup::Link,
    ];

    /// The cells the group's values rest on, in all: direct cells of the shape's sheet, stamped by [`crate::held::stamp::stamp_cells`]. **Empty for
    /// [`HeldGroup::Geometry`]**, whose stamp is rows, **for [`HeldGroup::Glue`]**, whose stamp is its whole row, **and for
    /// [`HeldGroup::Frame`] and [`HeldGroup::Link`]**, which are not stamped. A value's own stamp covers the cells the spec names for it, which may be fewer.
    ///
    /// A stamp covers the shape's own sheet: the cells of an enclosing group, and the page's, are for the caller to mix in.
    pub fn cells(self) -> &'static [&'static str] {
        match self {
            // `FillForegnd` is the colour of a hatch read as `FillPattern` 1, which a colour set on it makes solid; the opacity name rests on `FillForegndTrans`; and a fill's
            // `FillGradientAngle`, the angle of a linear or axial gradient's stand-in, which the `.odg` reader's fill stamp covers.
            HeldGroup::Fill => &["FillPattern", "FillGradientEnabled", "FillGradientDir", "FillGradientAngle", "FillForegnd", "FillForegndTrans"],
            // The join rests on `LineCap` and `draw:stroke="dash"` on `LinePattern`; a foreign dash is written as held on every save, beside the `draw:stroke` a `LinePattern` of 0 or 1 writes.
            HeldGroup::Line => &["LineCap", "LinePattern"],
            // `LineWeight` is for the width of DiaCraft's own marker that no size class matches, which the splice writer names again on a weight edit.
            HeldGroup::LineEnds => &["BeginArrow", "BeginArrowSize", "EndArrow", "EndArrowSize", "LineWeight"],
            HeldGroup::Shadow => &["ShdwPattern", "ShapeShdwType", "ShdwForegnd", "ShdwForegndTrans", "ShapeShdwOffsetX", "ShapeShdwOffsetY"],
            HeldGroup::Text => &["VerticalAlign", "TopMargin", "BottomMargin", "LeftMargin", "RightMargin", "TextDirection"],
            // The pose of the shape and of every group around it says whether a frame value is good: no cell of the shape is stamped for it.
            HeldGroup::Frame => &[],
            HeldGroup::Glue => &[],
            HeldGroup::Geometry => &[],
            HeldGroup::Link => &[],
        }
    }

    /// The sections whose rows the group's values rest on, all of them, stamped by [`crate::held::stamp::stamp_sections`]: `FillGradient` for the fill's
    /// stops and `Geometry` for the outline. None for the groups that are cells alone, and for [`HeldGroup::Glue`], whose one row is stamped on its own.
    pub fn sections(self) -> &'static [&'static str] {
        match self {
            HeldGroup::Fill => &["FillGradient"],
            HeldGroup::Geometry => &["Geometry"],
            HeldGroup::Line | HeldGroup::LineEnds | HeldGroup::Shadow | HeldGroup::Text | HeldGroup::Frame | HeldGroup::Glue | HeldGroup::Link => &[],
        }
    }
}
