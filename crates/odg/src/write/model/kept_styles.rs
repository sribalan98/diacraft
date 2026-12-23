//! The kept automatic styles of the model as the names of one part find them.

use diacraft_doc::{KeptStyle, OdfDoc, RawAttrs};

use crate::write::elements::shapes::Editor;
use crate::write::markup::scan::PartKind;

/// The containers of the automatic styles of `content.xml`: of those something names, and of those nothing does (`docs/diacraft-format.md` 3.15).
const OF_CONTENT: (&str, &str) = ("auto", "unused");

/// The same of `styles.xml`.
const OF_STYLES: (&str, &str) = ("auto-styles", "unused-styles");

/// The kept automatic styles of the model as the names of one part find them: **the styles of the part come first**, since the two parts may each have a style of one name.
#[derive(Clone, Copy)]
pub(crate) struct KeptStyles<'a> {
    styles: &'a [KeptStyle],
    containers: &'static [(&'static str, &'static str)],
}

impl<'a> KeptStyles<'a> {
    /// The styles `styles` as the names of `part` find them, or, for a `flat` drawing, whose one container holds the styles of both parts, as any name does.
    pub(crate) fn of(styles: &'a [KeptStyle], part: PartKind, flat: bool) -> KeptStyles<'a> {
        let containers: &'static [(&'static str, &'static str)] = match (part, flat) {
            (_, true) => &[OF_CONTENT, OF_STYLES],
            (PartKind::Content, false) => &[OF_CONTENT],
            // DiaCraft 0.2 said `auto` of the styles of both parts: what a master page names is looked for there when `styles.xml` has none of the name.
            (PartKind::Styles, false) => &[OF_STYLES, OF_CONTENT],
        };
        KeptStyles { styles, containers }
    }

    /// The steps one look through them takes.
    pub(crate) fn steps(self) -> usize {
        self.styles.len().saturating_mul(self.containers.len()).saturating_add(1)
    }

    /// The automatic styles that something names, each with its place among the kept styles and its kind, in the order a name finds them: the first of a kind and a name is the one.
    pub(crate) fn every_automatic(self) -> impl Iterator<Item = (usize, &'a str, &'a KeptStyle)> {
        self.containers.iter().flat_map(move |(container, _)| {
            self.styles.iter().enumerate().filter_map(move |(at, style)| {
                let (of, kind) = style.family.split_once(':')?;
                (of == *container).then_some((at, kind, style))
            })
        })
    }

    /// The automatic graphic style `name`, whether something the reader knows names it or not.
    pub(crate) fn graphic(self, name: &str) -> Option<&'a KeptStyle> {
        self.containers
            .iter()
            .flat_map(|(named, unused)| [*named, *unused])
            .find_map(|container| self.styles.iter().find(|s| &*s.name == name && s.family.split_once(':') == Some((container, "graphic"))))
    }

    /// The attributes of the root of `part` and of the container of its automatic styles, as read: where the prefixes of what a style kept are bound when the style does not declare them.
    pub(crate) fn roots(part: PartKind, odf: &'a OdfDoc) -> impl Iterator<Item = &'a RawAttrs> {
        let keys = match part {
            PartKind::Content => ["content.xml", "content.xml/office:automatic-styles"],
            PartKind::Styles => ["styles.xml", "styles.xml/office:automatic-styles"],
        };
        keys.into_iter().filter_map(|key| odf.roots.iter().find(|(name, _)| &**name == key).map(|(_, attrs)| attrs))
    }
}

impl<'w> Editor<'_, 'w> {
    /// The document's kept automatic styles as the names of the part being written find them.
    pub(crate) fn kept_styles(&self) -> KeptStyles<'w> {
        let doc = self.doc;
        KeptStyles::of(doc.ext.get().map(|data| data.odf.styles.as_slice()).unwrap_or_default(), self.part, self.flat)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/model/kept_styles/tests.rs"]
mod tests;
