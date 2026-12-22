//! Text and selection sizes, in points: the theme's size constants.

/// Text sizes, in points.
pub mod size {
    /// A ribbon button's label.
    pub const LABEL: f32 = 12.5;
    /// A group's name under its controls.
    pub const GROUP: f32 = 11.5;
    /// A tab's name.
    pub const TAB: f32 = 13.0;
    /// Text in the title bar and the status bar.
    pub const BAR: f32 = 12.5;
}

/// Sizes of the marks a selection is drawn with, in screen points: they keep their size whatever the zoom. The figures are read from published
/// images and are approximate; each is kept here so that the look can be tuned in one place.
pub mod select {
    /// The width of the net's outline.
    pub const NET_LINE: f32 = 1.0;
    /// The width of the frame of a shape in a multiple selection, and of the primary one's: the primary's is twice as wide.
    pub const FRAME: f32 = 2.0;
    pub const FRAME_PRIMARY: f32 = 4.0;
    /// The width of the box line round a selection.
    pub const BOX_LINE: f32 = 1.0;
    /// The room between the combined box of several shapes and the boxes of the outermost (1.3 handle widths in the pictures that agree; the rule is
    /// open). A single shape's box has none.
    pub const BOX_MARGIN: f32 = 1.3 * HANDLE;
    /// A handle's outer width, ring included, and the ring's width (11 to 12 across with a one-pixel ring).
    pub const HANDLE: f32 = 12.0;
    pub(crate) const HANDLE_RING: f32 = 1.0;
    /// The rotation handle (in handle widths of 12: the glyph 1.6 to 2 across, the stem 1.5 to 1.9 long, the glyph's centre 2.9 to 3.2 above the box
    /// line): the glyph's outer width, the height of its centre above the box line, and the width of its ring and of the stem.
    pub(crate) const ROTATE_GLYPH: f32 = 21.0;
    pub const ROTATE_CENTRE: f32 = 36.0;
    pub const ROTATE_RING: f32 = 2.0;
    pub const ROTATE_STEM: f32 = 1.0;
    /// A glued connector end: a filled disc this wide with a white halo of the ring's width round it (365 look). A free end: a square this wide
    /// with a ring of that width (the 2016 look; no later one is pictured).
    pub(crate) const END_DISC: f32 = 9.0;
    pub(crate) const END_HALO: f32 = 1.0;
    pub(crate) const END_SQUARE: f32 = 6.0;
    /// A leg's handle: a filled blue disc this wide with a white halo of the ring's width round it (365 look: "a bend or middle handle is a filled blue disc about 9
    /// pixels"). A leg shorter than `BEND_LEG` on the screen has no handle, so that the handle does not touch the marks at the ends.
    pub const BEND: f32 = 9.0;
    pub(crate) const BEND_HALO: f32 = 1.0;
    pub(crate) const BEND_LEG: f32 = 24.0;
    /// The pin: a ring with a plus in it, this wide, its lines this thick.
    pub const PIN: f32 = 11.0;
    pub(crate) const PIN_LINE: f32 = 1.0;
}
