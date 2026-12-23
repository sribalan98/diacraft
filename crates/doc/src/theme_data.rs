//! What the theme functions read from a theme part, as the reader took it: the colour
//! variants, the style variants, and the lists of `a:fmtScheme` and `vt:fmtConnectorScheme` with the VSDX extensions beside them.
//!
//! This is a **view of the bytes**, never their replacement: `Theme::bytes` stays verbatim and is what a save writes. A slot that could not be
//! read is `None` (a list position that is unreadable keeps its place, so that an entry number still names the entry it names), and the
//! reader warns. Every list is capped (the `MAX_` constants), so a hostile part cannot make the view larger than the bytes it came from.
//!
//! Units are the file's: EMU for widths and distances, 60000ths of a degree for angles, 100000ths for a modifier's value. What a cell makes of
//! them is `calc`'s.

mod fill_to_rect;
mod reflection_entry;
mod theme_entries;

pub use fill_to_rect::FillToRect;
pub use reflection_entry::ReflectionEntry;
pub use theme_entries::{
    BevelEntry, CameraEntry, ColourVariant, EffectEntry, FillEntry, FillProps, FontProps, GlowEntry, GradientEntry, GradientKind, LightRigEntry,
    LineEntry, LineEx, Rotation3d, Scene3dEntry, ShadowEntry, Shape3dEntry, SketchEntry, StyleLists, StyleVariant, ThemeBase, ThemeColour,
    ThemeEntries, ThemeStop, VarStyle,
};

/// Most entries kept of one list (a fill, line or effect list, a variant list, the list of a font group). Real lists hold 3 to 7;
/// a part with more is read up to this and warned of. Labelled choice.
pub const MAX_THEME_ENTRIES: usize = 256;
/// Most gradient stops kept of one entry. Real entries hold 2 to 8. Labelled choice.
pub const MAX_THEME_STOPS: usize = 64;
/// Most modifiers kept of one colour. Real colours hold up to 2 or 3. Labelled choice.
pub const MAX_THEME_MODIFIERS: usize = 16;
