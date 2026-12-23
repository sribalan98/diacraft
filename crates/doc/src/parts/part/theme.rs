//! A DrawingML theme part: the bytes, which are kept as they are unless a command edits them, and what the reader took from them for the colours and fonts a viewer needs.

use crate::theme_data::ThemeEntries;
use diacraft_color::{ColorScheme, Rgba};
use std::sync::Arc;

/// A DrawingML theme part: the bytes, which are kept as they are unless a command edits them, and what the
/// reader took from them for the colours and fonts a viewer needs. The theme's selections and effects are in the `Theme`
/// style's cells and in the bytes. `entries` is what the theme functions read of the rest: the variants, the style lists and the reference app's
/// extensions.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Theme {
    /// The part's name in the package.
    pub part: Arc<str>,
    /// The part's bytes, verbatim.
    pub bytes: Arc<[u8]>,
    /// `a:clrScheme`'s twelve colours, if the part has a colour scheme **and all twelve could be read**: no colour is invented,
    /// so one slot that cannot be read leaves this `None` and the others are in `slots`.
    pub colors: Option<ColorScheme>,
    /// The twelve slots of `a:clrScheme` one by one, in the order `dk1`, `lt1`, `dk2`, `lt2`, `accent1` to `accent6`, `hlink`, `folHlink`: a
    /// slot is `None` when the part has no such colour or it is not one the reader reads (an `a:srgbClr`, or an `a:sysClr` with its
    /// `lastClr` or one of the two system colours). MS-VSDX's viewer ignores `dk2`, `lt2`, `hlink` and `folHlink`, so a part that spoils
    /// one of them still gives the other eleven.
    pub slots: [Option<Rgba>; 12],
    /// `a:majorFont` and `a:minorFont` Latin typefaces.
    pub major_font: Option<Arc<str>>,
    pub minor_font: Option<Arc<str>>,
    /// The `vt:schemeID` of each of the theme's five components: the number a `ColorSchemeIndex`,
    /// `FontSchemeIndex`, `EffectSchemeIndex`, `ConnectorSchemeIndex` or `ThemeIndex` cell selects it by, found by the child element's name
    /// and not by the extension's URI. `None` where the part has no such extension.
    pub color_scheme_id: Option<SchemeId>,
    pub font_scheme_id: Option<SchemeId>,
    pub effect_scheme_id: Option<SchemeId>,
    pub connector_scheme_id: Option<SchemeId>,
    pub theme_scheme_id: Option<SchemeId>,
    /// The variants and style lists the theme functions read (see [`ThemeEntries`]); empty where the part has none or none could be read.
    pub entries: ThemeEntries,
}

/// A `vt:schemeID`: `schemeEnum` is the index a cell selects the component by; 65535 means the colour scheme comes from
/// the master whose `UniqueID` is `schemeGUID`, and for every other number `schemeGUID` is ignored (it is kept as the file had it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemeId {
    pub scheme_enum: u32,
    pub scheme_guid: Option<Arc<str>>,
}

impl Theme {
    /// The colour a scheme slot holds in this part: `dk1` and `tx1` the first of `slots`, and so on. `None` for `phClr` (which stands for
    /// another colour), and for a slot the reader could not read.
    pub fn slot_colour(&self, slot: diacraft_color::SchemeSlot) -> Option<Rgba> {
        use diacraft_color::SchemeSlot as S;
        let at = match slot {
            S::Dk1 | S::Tx1 => 0,
            S::Lt1 | S::Bg1 => 1,
            S::Dk2 | S::Tx2 => 2,
            S::Lt2 | S::Bg2 => 3,
            S::Accent1 => 4,
            S::Accent2 => 5,
            S::Accent3 => 6,
            S::Accent4 => 7,
            S::Accent5 => 8,
            S::Accent6 => 9,
            S::Hlink => 10,
            S::FolHlink => 11,
            S::PhClr => return None,
        };
        self.slots.get(at).copied().flatten()
    }
}
