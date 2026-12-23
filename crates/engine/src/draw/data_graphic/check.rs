//! The checks of a design's parameters.

use super::{Follows, Request};
use crate::draw::Problem;

/// The parameters a design takes: a sample design takes none; one that follows text takes `field`; one that follows a number takes `field`, `min` and `max`.
pub(super) fn check_request(request: &Request<'_>) -> Result<(), Problem> {
    let design = request.design;
    match design.follows {
        None if request.field.is_some() || request.min.is_some() || request.max.is_some() => {
            Err(Problem::bad(format!("{} shows its sample values and reads no field: it takes no `field`, `min` or `max`", design.id)))
        }
        Some(_) if request.field.is_none() => {
            Err(Problem::bad(format!("{} follows a Shape Data field: give `field`, the row's name (shapedata.list gives them)", design.id)))
        }
        Some(Follows::Text) if request.min.is_some() || request.max.is_some() => {
            Err(Problem::bad(format!("{} follows the text of a field and takes no `min` or `max`", design.id)))
        }
        _ => Ok(()),
    }
}
