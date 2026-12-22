//! The row of a new solution in a solutions index: a `Solution` with a `Rel` whose relationship id is under a prefix the index binds where the row stands.

use diacraft_opc::xml::{El, Node};

use crate::ns::NS_REL;
use crate::write::trees::build;
use crate::write::trees::parts::Tree;

/// Adds to the root of the index `tree` the row of the solution `name`, whose relationship is `rel_id`.
///
/// The `Rel` names the relationship by the prefix of an attribute `xmlns:` of the root that binds the relationships namespace, which is what reaches a new row. A prefix declared on another row
/// does not reach it, so a root with none is given one, `r` or the first of `r1`, `r2` and so on that binds nothing else.
pub(in crate::write) fn add_row(tree: &mut Tree, name: &str, rel_id: String) {
    let prefix = bound_prefix(&tree.root).unwrap_or_else(|| {
        let free = std::iter::once("r".to_owned())
            .chain((1..).map(|n: u32| format!("r{n}")))
            .find(|p| !tree.root.attrs.iter().any(|(k, _)| k.strip_prefix("xmlns:") == Some(p)))
            .unwrap_or_else(|| "r".to_owned());
        tree.root.attrs.push((format!("xmlns:{free}"), NS_REL.to_owned()));
        free
    });
    let tag = tree.root.prefix().to_owned();
    let rel = El { name: "Rel".to_owned(), attrs: vec![(format!("{prefix}:id"), rel_id)], children: Vec::new() };
    let mut row = El { name: "Solution".to_owned(), attrs: vec![("Name".to_owned(), name.to_owned())], children: vec![Node::El(rel)] };
    build::with_prefix(&mut row, &tag);
    tree.root.children.push(Node::El(row));
}

/// The prefix the root binds the relationships namespace to.
fn bound_prefix(root: &El) -> Option<String> {
    root.attrs.iter().find_map(|(k, v)| (v == NS_REL).then(|| k.strip_prefix("xmlns:")).flatten().map(str::to_owned))
}
