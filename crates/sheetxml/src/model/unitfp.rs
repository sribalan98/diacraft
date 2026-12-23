//! The fingerprint of a named unit (the format's 3.19): a `def` carries the stamp of the unit it names, **as 1.0 would say it**, so that a program that
//! edits the unit and keeps the `same` elements that stand for it is found out when the file is read again.
//!
//! A newer writer stamps what it stores with a fingerprint of the object, and an older program that edits the object keeps the stamp exactly as it was; the newer
//! reader computes the fingerprint again and **drops what no longer matches** (5.4). Here the stored data is the name a `same` takes, the object is the unit, and what is
//! dropped is the name: the unit still reads as itself, and the `same` elements that named it name nothing, and are counted.
//!
//! The fingerprint is of the unit's subtree as written, in order: the local name of each element, each attribute that is not a declaration, the text that is not
//! layout, and for a `same` inside the unit **the fingerprint of the unit it names** (a unit that holds one is what that one is). The `def` and the `fp` of the unit
//! itself are not in it. The writer and the reader walk the same tree: the one the writer made, and the one the reader parsed.

use diacraft_container::xml::{El, Node};
use diacraft_doc::local_name;
use diacraft_doc::stamp::{Digest, Stamp};

use super::vocab::{at, el};

/// Feeds an element's name and attributes. A declaration is not an attribute of the content (a program that writes the part again may declare namespaces where it
/// likes), and a unit's own name and fingerprint are not in its fingerprint.
fn open(digest: &mut Digest, e: &El, root: bool) {
    digest.text("<").text(local_name(&e.name));
    for (k, v) in &e.attrs {
        if k == "xmlns" || k.starts_with("xmlns:") || (root && (k == at::DEF || k == at::FP)) {
            continue;
        }
        digest.text(k).text(&super::stamp::as_version_1_0(v));
    }
}

/// The fingerprint of the unit `root`. `named` gives the fingerprint of a unit that an earlier element of the part named, by its name. Not recursive: the stack is
/// at most as deep as the tree, which the container holds to its ceiling.
pub(super) fn fingerprint(root: &El, named: &dyn Fn(&str) -> Option<Stamp>) -> Stamp {
    let mut digest = Digest::new("unit");
    open(&mut digest, root, true);
    let mut stack: Vec<(&El, usize)> = vec![(root, 0)];
    while let Some((e, at_child)) = stack.pop() {
        let Some(node) = e.children.get(at_child) else {
            digest.text("/");
            continue;
        };
        stack.push((e, at_child.saturating_add(1)));
        match node {
            Node::El(child) => {
                if local_name(&child.name) == el::SAME {
                    // What it stands for, and not what it says: a `same` that names no unit is `?`.
                    digest.text("same");
                    match child.attr(at::OF).and_then(named) {
                        Some(fp) => digest.text(&fp.text()),
                        None => digest.text("?"),
                    };
                    continue;
                }
                open(&mut digest, child, false);
                stack.push((child, 0));
            }
            Node::Text(t) | Node::CData(t) => {
                if !t.trim().is_empty() {
                    digest.text("t").text(t);
                }
            }
            // A comment and an instruction are not content a reader keeps outside kept data.
            Node::Comment(_) | Node::Pi { .. } => {}
        }
    }
    digest.finish()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sheetxml/src/model/unitfp/tests.rs"]
mod tests;
