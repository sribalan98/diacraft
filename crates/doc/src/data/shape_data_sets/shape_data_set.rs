//! One set: a `Set` element.

use super::{CUST_PROP, MAX_SET_FIELDS, NAME, SET, SetField, ShapeDataSetsError, attrs_with, element, local, other_attrs, qualified, read_children};
use crate::parts::package::Kept;
use crate::sheet::raw::RawElement;
use std::sync::Arc;

/// One set: a `Set` element.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShapeDataSet {
    /// `name`.
    pub name: Arc<str>,
    pub fields: Vec<SetField>,
    /// The other attributes and the elements inside.
    pub kept: Kept,
}

impl ShapeDataSet {
    pub(super) fn read(el: &RawElement, prefix: &str) -> Result<ShapeDataSet, ShapeDataSetsError> {
        let mut fields = Vec::new();
        let kept = read_children(el, |child| {
            if local(&child.name) != CUST_PROP {
                return Ok(false);
            }
            if fields.len() >= MAX_SET_FIELDS {
                return Err(ShapeDataSetsError::TooManyFields);
            }
            fields.push(SetField::read(child, prefix)?);
            Ok(true)
        })?;
        Ok(ShapeDataSet { name: Arc::from(el.attrs.get(NAME).unwrap_or_default()), fields, kept: Kept { raw: other_attrs(el, &[NAME]), kept } })
    }

    pub(super) fn write(&self, prefix: &str) -> RawElement {
        let fields = self.fields.iter().map(|f| f.write(prefix)).collect();
        element(&qualified(prefix, SET), attrs_with(&[(NAME, &self.name)], &self.kept.raw), fields, &self.kept.kept)
    }
}
