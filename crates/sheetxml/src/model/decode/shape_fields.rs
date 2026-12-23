//! What a shape's attributes hold, gathered as they are read.

use std::sync::Arc;

use diacraft_doc::{Ext, OdfShape, ShapeType};

use super::super::cost::{element_bytes, text_bytes};
use super::super::vocab::{at, el};
use super::CodecError;
use super::Dec;

/// What a shape's attributes hold, gathered as they are read.
pub(super) struct ShapeFields {
    pub(super) id: u32,
    pub(super) name: Option<Arc<str>>,
    pub(super) name_u: Option<Arc<str>>,
    pub(super) kind: ShapeType,
    pub(super) master: Option<u32>,
    pub(super) master_shape: Option<u32>,
    pub(super) del: bool,
    pub(super) data1: Option<Arc<str>>,
    pub(super) data2: Option<Arc<str>>,
    pub(super) data3: Option<Arc<str>>,
    /// The part the relationship ids of the shape belong to ([`Shape::rel_source`](diacraft_doc::Shape::rel_source)), as the file says it.
    pub(super) rel_source: Option<String>,
}

impl ShapeFields {
    pub(super) fn apply(&mut self, d: &mut Dec<'_>, name: &str, value: &str) -> Result<bool, CodecError> {
        match name {
            at::ID => self.id = d.u32(value)?,
            at::NAME => self.name = Some(Arc::from(value)),
            at::NAME_U => self.name_u = Some(Arc::from(value)),
            at::TYPE => {
                self.kind = match value {
                    "Shape" => ShapeType::Shape,
                    "Group" => ShapeType::Group,
                    "Foreign" => ShapeType::Foreign,
                    "Guide" => ShapeType::Guide,
                    _ => return Err(d.bad("a shape type the vocabulary does not list")),
                }
            }
            at::TYPE_OTHER => self.kind = ShapeType::Other(Arc::from(value)),
            at::MASTER => self.master = Some(d.u32(value)?),
            at::MASTER_SHAPE => self.master_shape = Some(d.u32(value)?),
            at::DEL => self.del = d.flag(value)?,
            at::DATA1 => self.data1 = Some(Arc::from(value)),
            at::DATA2 => self.data2 = Some(Arc::from(value)),
            at::DATA3 => self.data3 = Some(Arc::from(value)),
            at::REL_SOURCE => self.rel_source = Some(value.to_owned()),
            _ => return Ok(false),
        }
        Ok(true)
    }
}

impl Default for ShapeFields {
    fn default() -> ShapeFields {
        ShapeFields {
            id: 0,
            name: None,
            name_u: None,
            kind: ShapeType::Unspecified,
            master: None,
            master_shape: None,
            del: false,
            data1: None,
            data2: None,
            data3: None,
            rel_source: None,
        }
    }
}

/// `ext`, the slot of a shape, with the part the shape's relationship ids belong to, as the file says it: a name that no part can have is read as none. It is charged as an `ext` element with
/// one entry is.
pub(super) fn with_rel_source(d: &mut Dec<'_>, part: Option<&str>, mut ext: Ext<OdfShape>) -> Result<Ext<OdfShape>, CodecError> {
    if let Some(part) = part {
        let slot = [el::EXT, el::REST, el::ATTR].map(element_bytes).into_iter().fold(text_bytes(part.len()), u64::saturating_add);
        d.budget.charge_bytes(slot)?;
        ext.set_rel_source(Some(part));
    }
    Ok(ext)
}
