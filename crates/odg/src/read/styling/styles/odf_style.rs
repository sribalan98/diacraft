//! A style of a family the reader maps.

use super::super::typed::Prop;
use crate::read::styling::styles::Dia;
use crate::read::styling::styles::Family;
use crate::read::styling::styles::File;
use crate::read::styling::styles::Kind;
use crate::read::styling::styles::P;
use crate::read::styling::styles::Spelled;
use crate::read::{Tab, kept};
use std::rc::Rc;

/// A style of a family the reader maps.
pub(crate) struct OdfStyle {
    pub name: String,
    pub display: Option<String>,
    pub family: Family,
    pub parent: Option<String>,
    /// A common style (`office:styles`), not an automatic one.
    pub common: bool,
    /// A `style:default-style`.
    pub default: bool,
    pub file: File,
    /// The mapped properties of its three properties elements, in the order written.
    pub(super) props: [Vec<(P, Prop)>; 3],
    pub tabs: Option<Rc<[Tab]>>,
    pub dia: Dia,
    /// The `ID` of the style sheet made of it (common styles only).
    pub sheet: Option<u32>,
    /// What the `.odg` holds of a style sheet's style that no cell reads, for the sheet's own slot (`Style.ext.odf`): its names, the attributes of its properties that no cell
    /// reads and the units of the lengths no cell spells. `None` for a style that is no style sheet.
    pub odf: Option<Box<diacraft_doc::OdfStyle>>,
    /// The held values a shape's own automatic graphic style gives, made once for every shape that names the style (`held.rs`); empty for any other style.
    pub templates: Vec<kept::held::Template>,
    /// The held values an automatic paragraph or text style gives each paragraph or run that names it (`held.rs`); empty for any other style.
    pub text_templates: Vec<kept::held::TextTemplate>,
    /// The mirrors its `style:graphic-properties` `style:mirror` says (a picture's), as (`FlipX`, `FlipY`): `None` when it sets none.
    pub mirror: Option<(bool, bool)>,
    /// Its `style:graphic-properties` `draw:secondary-fill-color`, the colour of an extrusion's sides (`shape-effects.md`), as written.
    pub secondary: Option<Box<str>>,
    /// Whether a reference found the style (a shape, a paragraph or a run of the drawing named it, or a style whose parent it is): an automatic style that none found is **unused** and
    /// is held whole once the part is read ([`StyleSet::hold_unused`]).
    pub named: std::cell::Cell<bool>,
    /// The place of the remainder this automatic style was given among the document's kept styles ([`odfdoc::DocData::push_style`]), which the whole style takes over when it is unused.
    pub remainder_at: Option<usize>,
    /// The attributes of the `Style` group (weight, style and small caps, and the complex script's weight and style) a **style sheet's** text properties spell, as written:
    /// the sheet holds the spelling when the cells would write another ([`super::super::sheets`]).
    pub spelled: Vec<Spelled>,
}

impl OdfStyle {
    /// The value this style itself gives `p` on its `kind` properties.
    pub(crate) fn own(&self, kind: Kind, p: P) -> Option<&str> {
        self.own_prop(kind, p).map(|v| v.text.as_str())
    }

    /// The property this style itself sets as `p` on its `kind` properties: its text and what it reads as.
    pub(crate) fn own_prop(&self, kind: Kind, p: P) -> Option<&Prop> {
        self.props.get(kind.at()).and_then(|list| list.iter().find(|(q, _)| *q == p)).map(|(_, v)| v)
    }

    /// The properties this style sets on `kind`, in the order written.
    pub(crate) fn props(&self, kind: Kind) -> &[(P, Prop)] {
        self.props.get(kind.at()).map_or(&[], Vec::as_slice)
    }
}
