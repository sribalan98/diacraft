//! The things a document holds besides its own sheet: pages, masters, styles and themes.

mod connects;
mod master;
mod page;
mod theme;

pub use connects::{Connect, Connects};
pub use master::Master;
pub use page::Page;
pub use theme::{SchemeId, Theme};

use std::sync::Arc;

use crate::held::odf::OdfStyle;
use crate::parts::package::{Ext, Kept};
use crate::sheet::Sheet;
use crate::sheet::raw::{Passthrough, RawAttrs};

/// A style sheet: cells and sections like any sheet, and three links to the styles it is based on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Style {
    /// `ID`, unique in the list. Style 0, `No Style`, is the root every style reaches.
    pub id: u32,
    pub name: Option<Arc<str>>,
    pub name_u: Option<Arc<str>>,
    /// The style's cells, sections and its three links to other styles.
    pub sheet: Arc<Sheet>,
    /// `IsCustomName`, `IsCustomNameU`, and any other attribute.
    pub raw: RawAttrs,
    pub passthrough: Passthrough,
    /// The style's ODF data (name, display name, parent, family, unmapped properties, units) and the VSDX elements and unknown `.diacraft` content it
    /// had no slot for. Filled by the `.odg`, VSDX and `.diacraft` readers.
    pub ext: Ext<OdfStyle>,
}

fn leave_package_ext<T: Default + Clone + PartialEq>(ext: &mut Ext<T>, contents: &str) {
    if !ext.is_empty() {
        let rest = &mut ext.make_mut().vsdx.0;
        rest.retain(|(key, _)| &**key != "Rel");
        for (key, kept) in rest.iter_mut() {
            if &**key == contents {
                let declared = RawAttrs::from_pairs(kept.raw.iter().filter(|(name, _)| name.starts_with("xmlns:")));
                *kept = Kept { raw: declared, kept: Passthrough::new() };
            }
        }
        rest.retain(|(key, kept)| &**key != contents || !kept.raw.is_empty());
        ext.tidy();
    }
}
