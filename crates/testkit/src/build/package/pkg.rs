//! The package parts of a VSDX fixture: the document and its relationships, the pages and masters indexes and parts, themes, solutions and hooks.

use super::{
    CT_APP, CT_CORE, CT_MASTER, CT_MASTERS, CT_PAGE, CT_PAGES, CT_SOLUTION, CT_SOLUTIONS, CT_THEME, DIR, DIR_REL, NS_R, OD, PK, Pkg, VIS,
    VsdxBuilder, default_app, default_core, esc, merge,
};

impl VsdxBuilder {
    /// The package, to add to before it is written: other parts, relationships, hostile items.
    pub fn pkg(&self) -> Pkg {
        let document = format!("{DIR}/document.xml");
        let document = document.as_str();
        let mut pkg = self.document_pkg(document);
        let mut doc_rel = 0;
        let mut next = |_: &str| {
            doc_rel += 1;
            format!("rId{doc_rel}")
        };
        pkg = self.pages_pkg(pkg, document, &mut next);
        pkg = self.masters_pkg(pkg, document, &mut next);
        self.themes_solution_hook_pkg(pkg, document, &mut next)
    }

    /// The document part and its relationships, and the core and app properties.
    fn document_pkg(&self, document: &str) -> Pkg {
        Pkg::new()
            .part(document, &self.document_type, self.document_xml())
            .rel("/", "rId1", &format!("{VIS}document"), &format!("{DIR_REL}/document.xml"))
            .part("/docProps/core.xml", CT_CORE, self.core.clone().unwrap_or_else(|| default_core(self.document_type.contains("stencil"))))
            .rel("/", "rId2", &format!("{PK}core-properties"), "docProps/core.xml")
            .part("/docProps/app.xml", CT_APP, self.app.clone().unwrap_or_else(default_app))
            .rel("/", "rId3", &format!("{OD}extended-properties"), "docProps/app.xml")
    }

    /// The pages index and the pages that have a part.
    fn pages_pkg(&self, mut pkg: Pkg, document: &str, next: &mut impl FnMut(&str) -> String) -> Pkg {
        if self.pages_part {
            pkg = pkg.part(&format!("{DIR}/pages/pages.xml"), CT_PAGES, self.pages_xml()).rel(
                document,
                &next("pages"),
                &format!("{VIS}pages"),
                "pages/pages.xml",
            );
            for (i, page) in self.pages.iter().enumerate() {
                if page.no_part {
                    continue;
                }
                let name = format!("{DIR}/pages/page{}.xml", i + 1);
                pkg = pkg
                    .part(&name, CT_PAGE, page.part_xml.clone().unwrap_or_else(|| self.contents_xml("PageContents", &page.shapes, &page.connects)))
                    .rel(&format!("{DIR}/pages/pages.xml"), &format!("rId{}", i + 1), &format!("{VIS}page"), &format!("page{}.xml", i + 1));
                for (id, ty, target) in &page.rels {
                    pkg = pkg.rel(&name, id, ty, target);
                }
            }
        }
        pkg
    }

    /// The masters index and the masters that have a part.
    fn masters_pkg(&self, mut pkg: Pkg, document: &str, next: &mut impl FnMut(&str) -> String) -> Pkg {
        if self.masters_part {
            pkg = pkg.part(&format!("{DIR}/masters/masters.xml"), CT_MASTERS, self.masters_xml()).rel(
                document,
                &next("masters"),
                &format!("{VIS}masters"),
                "masters/masters.xml",
            );
            for (i, master) in self.masters.iter().enumerate() {
                if master.no_part {
                    continue;
                }
                let name = format!("{DIR}/masters/master{}.xml", i + 1);
                pkg = pkg
                    .part(
                        &name,
                        CT_MASTER,
                        master.part_xml.clone().unwrap_or_else(|| self.contents_xml("MasterContents", &master.shapes, &master.connects)),
                    )
                    .rel(&format!("{DIR}/masters/masters.xml"), &format!("rId{}", i + 1), &format!("{VIS}master"), &format!("master{}.xml", i + 1));
                for (id, ty, target) in &master.rels {
                    pkg = pkg.rel(&name, id, ty, target);
                }
            }
        }
        pkg
    }

    /// The theme parts, the solution and its index, and the hooks.
    fn themes_solution_hook_pkg(&self, mut pkg: Pkg, document: &str, next: &mut impl FnMut(&str) -> String) -> Pkg {
        for (i, bytes) in self.themes.iter().enumerate() {
            let name = format!("{DIR}/theme/theme{}.xml", i + 1);
            pkg = pkg.part(&name, CT_THEME, bytes).rel(document, &next("theme"), &format!("{OD}theme"), &format!("theme/theme{}.xml", i + 1));
        }
        if let Some((name, xml)) = &self.solution {
            let index = format!(
                "<?xml version=\"1.0\" encoding=\"utf-8\"?><Solutions xmlns=\"{}\" xmlns:r=\"{NS_R}\"><Solution Name=\"{}\"><Rel r:id=\"rId1\"/></Solution></Solutions>",
                self.ns_uri(),
                esc(name)
            );
            pkg = pkg
                .part(&format!("{DIR}/solutions/solutions.xml"), CT_SOLUTIONS, index)
                .rel(document, &next("solutions"), &format!("{VIS}solutions"), "solutions/solutions.xml")
                .part(&format!("{DIR}/solutions/solution1.xml"), CT_SOLUTION, xml)
                .rel(&format!("{DIR}/solutions/solutions.xml"), "rId1", &format!("{VIS}solution"), "solution1.xml");
        }
        for extra in &self.pkg_hook {
            pkg = merge(pkg, extra);
        }
        pkg
    }
}
