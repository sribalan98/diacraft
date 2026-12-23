//! The content type of a VBA project and whether a media type is one.

/// The content type of a VBA project; its signature parts' types start with it too.
const VBA_CONTENT_TYPE: &str = "application/vnd.ms-office.vbaProject";

/// Whether a media type is that of a VBA project or starts with it, compared without regard to ASCII letter case.
pub(crate) fn is_macro_type(media_type: &str) -> bool {
    media_type.as_bytes().get(..VBA_CONTENT_TYPE.len()).is_some_and(|start| start.eq_ignore_ascii_case(VBA_CONTENT_TYPE.as_bytes()))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/vsdx/src/parts/macro_type/tests.rs"]
mod tests;
