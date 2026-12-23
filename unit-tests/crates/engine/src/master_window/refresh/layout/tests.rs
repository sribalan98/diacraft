use super::super::tests::{list, parent};
use super::*;

#[test]
fn a_master_of_one_shape_gives_its_instances_that_shapes_kind_and_members() {
    let shapes = list(vec![parent(1, vec![Shape::new(2), Shape::new(3)])]);
    let layout = Layout::of(&shapes);
    assert_eq!((layout.kind, layout.top), (ShapeType::Group, Some(1)));
    assert_eq!(layout.source.len(), 2);
}

#[test]
fn a_master_of_several_shapes_gives_a_group_that_lists_each_of_them() {
    let shapes = list(vec![Shape::new(1), Shape::new(2)]);
    let layout = Layout::of(&shapes);
    assert_eq!((layout.kind, layout.top, layout.source.len()), (ShapeType::Group, None, 2));
}

#[test]
fn a_deleted_shape_of_the_master_gives_no_member() {
    let shapes = list(vec![Shape { del: true, ..Shape::new(1) }, Shape::new(2)]);
    let layout = Layout::of(&shapes);
    assert_eq!((layout.kind, layout.top), (ShapeType::Unspecified, Some(2)));
}
