//! The attributes of a `shape` element.

use super::{AttrDef, at, flag, text, u32_};

/// The attributes of a `shape`, in the order they are written.
pub(super) const SHAPE_ATTRS: &[AttrDef] = &[
    u32_(at::ID, Some("0"), "the shape's ID"),
    text(at::NAME, None, "its name"),
    text(at::NAME_U, None, "its universal name"),
    text(at::TYPE, None, "Shape, Group, Foreign or Guide; absent is a shape with no type"),
    text(at::TYPE_OTHER, None, "a type the model has no word for, as it was"),
    u32_(at::MASTER, None, "the ID of the master it is an instance of"),
    u32_(at::MASTER_SHAPE, None, "the ID of the master's shape it stands for"),
    flag(at::DEL, "deleted locally"),
    text(at::DATA1, None, "Data1"),
    text(at::DATA2, None, "Data2"),
    text(at::DATA3, None, "Data3"),
    text(at::REL_SOURCE, None, "the part whose relationships the shape's relationship IDs belong to, when it is not the part of its page"),
];
