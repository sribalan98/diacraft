//! Groups of shapes, some of which say which part their relationship ids belong to ([`Shape::rel_source`]).

use std::sync::Arc;

use diacraft_doc::{Shape, ShapeList};
use proptest::prelude::*;

use crate::build::package::DIR;

/// The shape `group` with one or two members of `member`. Three in ten name a page's part as the source of their relationship ids.
pub(super) fn group_of(group: BoxedStrategy<Shape>, member: BoxedStrategy<Shape>) -> BoxedStrategy<Shape> {
    let part = "[a-zé ]{1,6}[0-9]{1,2}".prop_map(|name| format!("{DIR}/pages/{name}.xml"));
    (group, prop::collection::vec(member.prop_map(Arc::new), 1..3), prop::option::weighted(0.3, part))
        .prop_map(|(mut group, members, part)| {
            group.children = ShapeList::from_vec(members);
            group.set_rel_source(part.as_deref());
            group
        })
        .boxed()
}
