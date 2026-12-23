//! The `PublishedPage` rows of the document part's `PublishSettings` name pages by `ID`: a row of a page that went goes with it.

use std::collections::HashSet;

use diacraft_doc::Document;
use diacraft_opc::xml::{El, Node};

use crate::ns::Scope;
use crate::passthrough::{is_blank, read_u32};

/// Takes out of the document part's `root` each `PublishedPage` whose page `goes` says is gone, with the white space before it. → whether one went.
pub(in crate::write) fn drop_published_pages(root: &mut El, sc: &Scope, goes: &dyn Fn(u32) -> bool) -> bool {
    let mut dropped = false;
    for node in &mut root.children {
        let Node::El(settings) = node else { continue };
        let inner = sc.enter(settings);
        if !inner.is(settings, "PublishSettings") {
            continue;
        }
        let mut kept: Vec<Node> = Vec::with_capacity(settings.children.len());
        for child in std::mem::take(&mut settings.children) {
            if let Node::El(row) = &child
                && inner.enter(row).is(row, "PublishedPage")
                && row.attr("ID").and_then(|v| read_u32(v).0).is_some_and(goes)
            {
                dropped = true;
                if matches!(kept.last(), Some(Node::Text(t)) if is_blank(t)) {
                    kept.pop();
                }
                continue;
            }
            kept.push(child);
        }
        settings.children = kept;
    }
    dropped
}

/// The same for a document part made from the model: after an edit (`edited`), the row of a page the model does not hold goes.
pub(in crate::write) fn drop_unheld_pages(root: &mut El, doc: &Document, edited: bool) {
    if !edited {
        return;
    }
    let pages: HashSet<u32> = doc.pages.iter().map(|p| p.id).collect();
    let sc = Scope::empty().enter(root);
    drop_published_pages(root, &sc, &|id| !pages.contains(&id));
}
