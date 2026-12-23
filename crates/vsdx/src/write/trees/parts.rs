//! The package-level trees a save edits: a part's tree with what surrounds its root, relationships and content types.
//!
//! A relationships part is edited as a tree: a row this crate does not touch stays as it is, with the attributes and the
//! order it had, an `Id` is never renumbered, and a row for no part is kept. Only the rows an edit adds or takes out change. The content types stream
//! is edited at its rows too, and keeps the bytes of the rows it does not touch (`types.rs`).

mod id_walk;
mod rels_tree;
mod tree;

pub(in crate::write) use id_walk::{IdWalk, least_free_rid};
pub(in crate::write) use rels_tree::{RelRow, RelsTree};
pub(in crate::write) use tree::Tree;

use diacraft_opc::name::rels_part_name;

pub(in crate::write) const NS_TYPES: &str = "http://schemas.openxmlformats.org/package/2006/content-types";
/// The content type of a relationships part: what the `Default` row for `rels`, which every package has, gives (ECMA-376 Part 2, 10.1.2.2).
pub(crate) const CT_RELS: &str = "application/vnd.openxmlformats-package.relationships+xml";
/// The content type that a `Default` row for `xml` gives.
pub(crate) const CT_XML: &str = "application/xml";
pub(in crate::write) const CT_PAGES: &str = "application/vnd.ms-visio.pages+xml"; // brand-ok: a content type the format defines
pub(in crate::write) const CT_WINDOWS: &str = "application/vnd.ms-visio.windows+xml"; // brand-ok: a content type the format defines
pub(in crate::write) const CT_SOLUTIONS: &str = "application/vnd.ms-visio.solutions+xml"; // brand-ok: a content type the format defines
pub(in crate::write) const CT_SOLUTION: &str = "application/vnd.ms-visio.solution+xml"; // brand-ok: a content type the format defines

/// The folder of a part name, with its trailing slash: `/visio/pages/pages.xml` is `/visio/pages/`.
pub(in crate::write) fn folder_of(part: &str) -> &str {
    part.rfind('/').map_or("/", |i| part.get(..=i).unwrap_or("/"))
}

/// The `Target` that reaches `target` from the part `source`, relative to `source`'s folder: `../masters/master1.xml`.
pub(crate) fn relative_target(source: &str, target: &str) -> String {
    let from: Vec<&str> = folder_of(source).split('/').filter(|s| !s.is_empty()).collect();
    let to: Vec<&str> = target.split('/').filter(|s| !s.is_empty()).collect();
    let common = from.iter().zip(&to).take_while(|(a, b)| a.eq_ignore_ascii_case(b)).count().min(to.len().saturating_sub(1));
    let mut out = String::new();
    for _ in common..from.len() {
        out.push_str("../");
    }
    out.push_str(&to.get(common..).unwrap_or_default().join("/"));
    out
}

// -------------------------------------------------------------------------------------------------------------- relationships

/// The name of the relationships part of `source` (`/` for the package).
pub(in crate::write) fn rels_name(source: &str) -> String {
    rels_part_name(source)
}
