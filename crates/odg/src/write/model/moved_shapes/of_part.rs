//! The kept automatic styles of one part of a package, as names find them.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{KeptStyle, OdfDoc};

use super::super::kept_styles::KeptStyles;
use super::super::style_refs::{Bound, declare};
use crate::read::kept::odfdoc::kind_of;
use crate::write::markup::scan::PartKind;

/// The kept automatic styles of one part.
pub(super) struct OfPart<'d> {
    /// The container of the styles that names find, and that of those held whole beside them.
    pub(super) containers: [&'static str; 2],
    /// The styles by kind and name, the first of each family and container: the one that a name finds.
    styles: HashMap<Key<'d>, Vec<&'d KeptStyle>>,
    /// The prefixes the part binds.
    pub(super) bound: Bound<'d>,
}

/// A style's kind, as the attributes that name one tell it ([`kind_of`]), and its name.
pub(super) type Key<'d> = (&'static str, &'d str);

impl<'d> OfPart<'d> {
    pub(super) fn of(odf: &'d OdfDoc, part: PartKind) -> OfPart<'d> {
        let containers = match part {
            PartKind::Content => ["auto", "unused"],
            PartKind::Styles => ["auto-styles", "unused-styles"],
        };
        let mut styles: HashMap<Key<'d>, Vec<&'d KeptStyle>> = HashMap::new();
        let mut met: HashSet<(&str, &str)> = HashSet::new();
        for style in &odf.styles {
            let Some((container, kind)) = style.family.split_once(':') else { continue };
            if containers.contains(&container) && kind != "page-layout" && met.insert((&style.family, &style.name)) {
                styles.entry((kind_of(kind), &*style.name)).or_default().push(style);
            }
        }
        let mut bound = Bound::new();
        for attrs in KeptStyles::roots(part, odf) {
            declare(&mut bound, attrs);
        }
        OfPart { containers, styles, bound }
    }

    pub(super) fn get<'s>(&'s self, key: Key<'s>) -> &'s [&'d KeptStyle] {
        self.styles.get(&key).map_or(&[], Vec::as_slice)
    }

    /// Whether the styles of `key` say here what `others`, those of the other part, say there.
    pub(super) fn says(&self, key: Key<'_>, others: &[&KeptStyle]) -> bool {
        let mine = self.get(key);
        mine.len() == others.len() && mine.iter().zip(others).all(|(a, b)| kind_in(a) == kind_in(b) && a.element == b.element)
    }
}

/// The kind in the family of a kept style.
pub(super) fn kind_in(style: &KeptStyle) -> &str {
    style.family.split_once(':').map_or("", |(_, kind)| kind)
}
