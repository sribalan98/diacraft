use std::sync::Arc;

use diacraft_doc::{Shape, ShapeList};

use super::*;
use crate::file::FileFormat;

/// `shapes` as the shapes of a page or of a group.
pub(super) fn list_of(shapes: Vec<Shape>) -> ShapeList {
    ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect())
}

/// The group `id` of `members`.
pub(super) fn group(id: u32, members: Vec<Shape>) -> Shape {
    let mut shape = Shape::new(id);
    shape.children = list_of(members);
    shape
}

/// `levels` shapes, each but the last the group that holds the next one, their `ID`s 1 and up from the top.
pub(super) fn chain(levels: u32) -> Shape {
    (1..levels).rev().fold(Shape::new(levels), |inner, id| group(id, vec![inner]))
}

fn given(boxed: u64) -> onto::Given {
    onto::Given {
        doc: None,
        left: hold::Left::default(),
        boxed,
        dressed: 0,
        routable: 0,
        fielded: 0,
        texts: 0,
        unlinked: 0,
        stringed: 0,
        inherited: 0,
    }
}

/// **A drawing with no pictures of an `.odg` is never made another model by a save** (a new drawing is saved as it is), and a `.diacraft` drawing, or one with no working
/// file (made from a template), is when the writer is given pictures an `.odg` holds (`boxed`). Over every working file and a drawing with none, some and many such pictures.
#[test]
fn only_an_odg_drawing_and_a_drawing_of_odg_pictures_become_the_model_their_vsdx_file_reads_as() {
    for boxed in [0, 1, 7, u64::MAX] {
        let given = given(boxed);
        assert!(adopts_by_working_file(Some(FileFormat::Odg), &given), "an .odg drawing, {boxed} pictures");
        assert_eq!(adopts_by_working_file(Some(FileFormat::Diacraft), &given), boxed > 0, "a .diacraft drawing, {boxed} pictures");
        assert_eq!(adopts_by_working_file(None, &given), boxed > 0, "a drawing with no file (new, or made from a template), {boxed} pictures");
        assert!(!adopts_by_working_file(Some(FileFormat::Vsdx), &given), "a VSDX drawing's file is its own, {boxed} pictures");
    }
}

/// A `.diacraft` drawing, or one with no working file, whose field rows are given the `Type`, the `Format` or the unit they lacked becomes the model its file reads as (the file holds
/// the cells and the drawing does not: a Save into the file would take them out of the file again); a VSDX drawing's file stays its own.
#[test]
fn a_drawing_whose_field_rows_were_given_what_they_lacked_becomes_the_model_its_vsdx_file_reads_as() {
    for fielded in [0, 1, u64::MAX] {
        let given = onto::Given { fielded, ..given(0) };
        assert!(adopts_by_working_file(Some(FileFormat::Odg), &given));
        assert_eq!(adopts_by_working_file(Some(FileFormat::Diacraft), &given), fielded > 0, "a .diacraft drawing, {fielded} shapes");
        assert_eq!(adopts_by_working_file(None, &given), fielded > 0, "a drawing with no file, {fielded} shapes");
        assert!(!adopts_by_working_file(Some(FileFormat::Vsdx), &given), "a VSDX drawing's file is its own, {fielded} shapes");
    }
}

/// A `.diacraft` drawing, or one with no working file, whose `User` and `Field` text is given the unit `STR` becomes the model its file reads as (the file holds the units and the
/// drawing does not: a Save into a file whose program is not DiaCraft would take them out of the file again); a VSDX drawing's file stays its own.
#[test]
fn a_drawing_whose_user_and_field_text_was_given_the_unit_becomes_the_model_its_vsdx_file_reads_as() {
    for stringed in [0, 1, u64::MAX] {
        let given = onto::Given { stringed, ..given(0) };
        assert!(adopts_by_working_file(Some(FileFormat::Odg), &given));
        assert_eq!(adopts_by_working_file(Some(FileFormat::Diacraft), &given), stringed > 0, "a .diacraft drawing, {stringed} sheets");
        assert_eq!(adopts_by_working_file(None, &given), stringed > 0, "a drawing with no file, {stringed} sheets");
        assert!(!adopts_by_working_file(Some(FileFormat::Vsdx), &given), "a VSDX drawing's file is its own, {stringed} sheets");
    }
}

/// A `.diacraft` drawing, or one with no working file, whose ends glued to the whole of a shape were given the glue formulas becomes the model its file reads as (the file holds the
/// formulas and the drawing does not: a Save into the file would write the plain places over them); a VSDX drawing's file stays its own.
#[test]
fn a_drawing_whose_whole_shape_ends_were_given_glue_formulas_becomes_the_model_its_vsdx_file_reads_as() {
    for dressed in [0, 1, u64::MAX] {
        let given = onto::Given { dressed, ..given(0) };
        assert!(adopts_by_working_file(Some(FileFormat::Odg), &given));
        assert_eq!(adopts_by_working_file(Some(FileFormat::Diacraft), &given), dressed > 0, "a .diacraft drawing, {dressed} shapes");
        assert_eq!(adopts_by_working_file(None, &given), dressed > 0, "a drawing with no file, {dressed} shapes");
        assert!(!adopts_by_working_file(Some(FileFormat::Vsdx), &given), "a VSDX drawing's file is its own, {dressed} shapes");
    }
}

/// A `.diacraft` drawing, or one with no working file, whose connectors of DiaCraft's were given `ObjType` and `GlueType` becomes the model its file reads as (the file holds the
/// cells and the drawing does not: a Save into the file would take them out of the file again); a VSDX drawing's file stays its own.
#[test]
fn a_drawing_whose_connectors_were_given_the_cells_that_make_them_routable_becomes_the_model_its_vsdx_file_reads_as() {
    for routable in [0, 1, u64::MAX] {
        let given = onto::Given { routable, ..given(0) };
        assert!(adopts_by_working_file(Some(FileFormat::Odg), &given));
        assert_eq!(adopts_by_working_file(Some(FileFormat::Diacraft), &given), routable > 0, "a .diacraft drawing, {routable} connectors");
        assert_eq!(adopts_by_working_file(None, &given), routable > 0, "a drawing with no file, {routable} connectors");
        assert!(!adopts_by_working_file(Some(FileFormat::Vsdx), &given), "a VSDX drawing's file is its own, {routable} connectors");
    }
}

/// A `.diacraft` drawing, or one with no working file, whose shapes read from an `.odg` were given no style link that is their master's becomes the model its file reads as (a Save
/// into the file would give the links back); a VSDX drawing's file stays its own.
#[test]
fn a_drawing_whose_odg_instances_were_given_no_link_of_their_masters_becomes_the_model_its_vsdx_file_reads_as() {
    for unlinked in [0, 1, u64::MAX] {
        let given = onto::Given { unlinked, ..given(0) };
        assert!(adopts_by_working_file(Some(FileFormat::Odg), &given));
        assert_eq!(adopts_by_working_file(Some(FileFormat::Diacraft), &given), unlinked > 0, "a .diacraft drawing, {unlinked} shapes");
        assert_eq!(adopts_by_working_file(None, &given), unlinked > 0, "a drawing with no file, {unlinked} shapes");
        assert!(!adopts_by_working_file(Some(FileFormat::Vsdx), &given), "a VSDX drawing's file is its own, {unlinked} shapes");
    }
}

/// A `.diacraft` drawing, or one with no working file, whose instances were given back to their masters' embedded objects becomes the model its file reads as (the file holds no `ForeignData`
/// on them and the drawing does: a Save into the file would refuse the difference); a VSDX drawing's file stays its own.
#[test]
fn a_drawing_whose_instances_take_their_masters_object_again_becomes_the_model_its_vsdx_file_reads_as() {
    for inherited in [0, 1, u64::MAX] {
        let given = onto::Given { inherited, ..given(0) };
        assert!(adopts_by_working_file(Some(FileFormat::Odg), &given));
        assert_eq!(adopts_by_working_file(Some(FileFormat::Diacraft), &given), inherited > 0, "a .diacraft drawing, {inherited} instances");
        assert_eq!(adopts_by_working_file(None, &given), inherited > 0, "a drawing with no file, {inherited} instances");
        assert!(!adopts_by_working_file(Some(FileFormat::Vsdx), &given), "a VSDX drawing's file is its own, {inherited} instances");
    }
}
