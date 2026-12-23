//! The picture a field's value is shown by.

use crate::draw::fields;
use crate::draw::shapedata::Field;

/// The picture the value of a field is shown by: the one `asked` names, else the field's own, else its kind's.
#[expect(clippy::cast_precision_loss, reason = "type_number keeps only a whole number a double holds exactly")]
pub(super) fn picture_of(asked: Option<&str>, field: Option<&Field>) -> String {
    if let Some(asked) = asked.filter(|a| !a.is_empty()) {
        return asked.to_owned();
    }
    let own = field.filter(|f| !f.kind.is_list() && !f.format.trim().is_empty()).map(|f| f.format.clone());
    let code = field.and_then(|f| f.type_code).map(|c| c as f64);
    own.unwrap_or_else(|| fields::default_format(fields::prop_kind(code)).to_owned())
}
