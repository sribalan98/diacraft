//! The phases of the document part's patch.

use diacraft_doc::Document;
use diacraft_opc::xml::{El, Node};

use crate::ns::Scope;
use crate::write::beside_pages::published::drop_published_pages;
use crate::write::beside_pages::settings;
use crate::write::trees::build;
use crate::write::trees::parts::Tree;
use crate::write::trees::patch;
use crate::write::{Plan, R, WriteError};

use super::document_changes::DocumentChanges;
use super::replace_unknown;

/// The Snap and Glue words, patched where they sit; false when nothing else changed and the part is as it was.
pub(super) fn words(plan: &mut Plan<'_>, tree: &mut Tree, sc: &Scope, prefix: &str, doc: &Document, changes: &DocumentChanges) -> R<bool> {
    if changes.words
        && let settings::Patched::Left(why) = settings::patch_words(&mut tree.root, sc, prefix, &doc.snap_words())?
    {
        plan.warnings.push(why.to_owned());
        plan.words_left = true;
        // Nothing else changed: the part is as it was.
        if changes.only_words() {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The unknown elements of the document part, made the model's.
pub(super) fn unknown(tree: &mut Tree, sc: &Scope, doc: &Document) -> R<()> {
    replace_unknown(&mut tree.root, sc, doc)
}

/// The colour table of the document part.
pub(super) fn colors(tree: &mut Tree, sc: &Scope, prefix: &str, doc: &Document) -> R<()> {
    replace(&mut tree.root, sc, prefix, "Colors", &["FaceNames", "StyleSheets", "DocumentSheet"], build::colors_el_ext(&doc.colors, &doc.ext)?);
    Ok(())
}

/// The font table of the document part.
pub(super) fn fonts(tree: &mut Tree, sc: &Scope, prefix: &str, doc: &Document) -> R<()> {
    replace(&mut tree.root, sc, prefix, "FaceNames", &["StyleSheets", "DocumentSheet"], build::fonts_el_ext(&doc.fonts, &doc.ext)?);
    Ok(())
}

/// The style sheets of the document part, patched in place or inserted.
pub(super) fn styles(tree: &mut Tree, sc: &Scope, prefix: &str, base: &Document, doc: &Document) -> R<()> {
    let b: Vec<_> = base.styles.iter().map(|s| &**s).collect();
    let n: Vec<_> = doc.styles.iter().map(|s| &**s).collect();
    match find(&tree.root, sc, "StyleSheets") {
        Some(at) => {
            if let Some(Node::El(el)) = tree.root.children.get_mut(at) {
                let esc = sc.enter(el);
                patch::patch_styles(el, &esc, &b, &n)?;
            }
        }
        None => {
            if !b.is_empty() {
                return Err(WriteError::Mismatch("the document part lacks the styles the model was read from"));
            }
            let styles: Vec<Node> = n.iter().map(|s| build::style_el(s).map(Node::El)).collect::<R<Vec<Node>>>()?;
            let mut el = build::element("StyleSheets", Vec::new(), styles);
            build::with_prefix(&mut el, prefix);
            let at = insert_before(&tree.root, sc, &["DocumentSheet"]);
            tree.root.children.insert(at, Node::El(el));
        }
    }
    Ok(())
}

/// The `PublishedPage` rows of the pages that went, taken out. → whether one was.
pub(super) fn published(tree: &mut Tree, sc: &Scope, changes: &DocumentChanges) -> bool {
    !changes.gone_pages.is_empty() && drop_published_pages(&mut tree.root, sc, &|id| changes.gone_pages.contains(&id))
}

/// The document sheet of the document part.
pub(super) fn sheet(tree: &mut Tree, sc: &Scope, base: &Document, doc: &Document) -> R<()> {
    patch::patch_sheet_only(&mut tree.root, sc, "DocumentSheet", &[], &base.sheet, &doc.sheet)
}

/// Where `local` is among the root's children.
fn find(root: &El, sc: &Scope, local: &str) -> Option<usize> {
    root.children.iter().position(|n| matches!(n, Node::El(e) if sc.enter(e).is(e, local)))
}

/// The table that comes after: where a new one goes.
fn insert_before(root: &El, sc: &Scope, locals: &[&str]) -> usize {
    root.children.iter().position(|n| matches!(n, Node::El(e) if locals.iter().any(|l| sc.enter(e).is(e, l)))).unwrap_or(root.children.len())
}

/// Puts `made` in place of the root's `local` child, or before the first of `later`.
fn replace(root: &mut El, sc: &Scope, prefix: &str, local: &str, later: &[&str], mut made: El) {
    build::with_prefix(&mut made, prefix);
    match find(root, sc, local) {
        Some(at) => {
            if let Some(slot) = root.children.get_mut(at) {
                *slot = Node::El(made);
            }
        }
        None => {
            let at = insert_before(root, sc, later);
            root.children.insert(at, Node::El(made));
        }
    }
}
