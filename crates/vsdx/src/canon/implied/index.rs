//! What the pages index and the masters index of a package say: which part each page and each master is, and each page's background page.

use std::collections::HashMap;

use diacraft_container::Work;
use diacraft_container::xml::{XmlLimits, parse_counted};
use diacraft_opc::Package;
use diacraft_opc::name::fold;

use crate::ns::{Scope, ScopeExt};
use crate::passthrough::read_u32;

use super::{VIS, count};

/// What the pages index and the masters index of a package say: which part each page and each master is, and each page's background page.
pub(super) struct Index {
    /// A page's part (folded) to the `ID` of its background page.
    pub(super) back_of: HashMap<String, Option<u32>>,
    /// A page's `ID` to its part (folded), the first of an `ID`.
    pub(super) page_part: HashMap<u32, String>,
    /// A master's `ID` to its part (folded), the first of an `ID`.
    pub(super) master_part: HashMap<u32, String>,
}

/// Which index part is read.
#[derive(Clone, Copy)]
enum Rows {
    Pages,
    Masters,
}

impl Index {
    pub(super) fn read(package: &Package, limits: &XmlLimits, work: &mut Work) -> Option<Index> {
        let target_of = |rels: &diacraft_opc::Rels, word: &str| -> Option<String> {
            let ty = format!("{VIS}{word}");
            rels.of_type(&ty).find_map(|rel| rel.target.clone())
        };
        let document = target_of(&package.rels("/").ok()?, "document")?;
        let rels = package.rels(&document).ok()?;
        let mut index = Index { back_of: HashMap::new(), page_part: HashMap::new(), master_part: HashMap::new() };
        if let Some(pages) = target_of(&rels, "pages") {
            index.read_rows(package, &pages, Rows::Pages, limits, work)?;
        }
        if let Some(masters) = target_of(&rels, "masters") {
            index.read_rows(package, &masters, Rows::Masters, limits, work)?;
        }
        Some(index)
    }

    /// The rows of an index part `part`: each with an `ID` and a `Rel` that a relationship of the row's type answers.
    fn read_rows(&mut self, package: &Package, part: &str, which: Rows, limits: &XmlLimits, work: &mut Work) -> Option<()> {
        let (root, row, word) = match which {
            Rows::Pages => ("Pages", "Page", "page"),
            Rows::Masters => ("Masters", "Master", "master"),
        };
        let tree = parse_counted(package.part(part)?, limits, work).ok()?;
        let scope = Scope::empty().enter(&tree);
        if !scope.is(&tree, root) {
            return None;
        }
        let rels = package.rels(part).ok()?;
        let ty = format!("{VIS}{word}");
        for child in tree.elements() {
            count(work, 1);
            let sc = scope.enter(child);
            if !sc.is(child, row) {
                continue;
            }
            let Some(id) = child.attr("ID").and_then(|v| read_u32(v).0) else { continue };
            let back = child.attr("BackPage").and_then(|v| read_u32(v).0);
            let rel_id = child.elements().find_map(|g| {
                let gsc = sc.enter(g);
                if gsc.is(g, "Rel") { gsc.rel_id(g) } else { None }
            });
            let target = rel_id.and_then(|rid| rels.get(rid)).filter(|rel| rel.ty == ty).and_then(|rel| rel.target.as_deref()).map(fold);
            let Some(target) = target else {
                // A row with no part: a page with no shapes. It still has its background page.
                continue;
            };
            match which {
                Rows::Pages => {
                    self.page_part.entry(id).or_insert_with(|| target.clone());
                    self.back_of.entry(target).or_insert(back);
                }
                Rows::Masters => {
                    self.master_part.entry(id).or_insert(target);
                }
            }
        }
        Some(())
    }
}
