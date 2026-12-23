//! The characters of a text that is written plain: no run, no row.

use diacraft_doc::{Text, TextPart};

use super::{WriteError, paragraphs, refuse, splice};
use crate::ext::last_break;
use crate::write::WriteWork;
use crate::write::model::last_line;
use crate::write::model::runs_model::model_paragraphs;

/// The characters of `text`, a field's as it shows them, without the line break that ends them. The text is copied, so one of more than the retext's bound is refused.
pub(super) fn plain_words(text: &Text, work: &mut WriteWork) -> Result<String, WriteError> {
    let shown = || {
        text.parts.iter().filter_map(|part| match part {
            TextPart::Chars(chars) | TextPart::Fld { text: chars, .. } => Some(&**chars),
            _ => None,
        })
    };
    if shown().map(str::len).fold(0, usize::saturating_add) > paragraphs::text::MOST_EDITED_TEXT {
        return refuse("a new shape with more than 16 MiB of text");
    }
    let mut whole = String::new();
    for chars in shown() {
        splice::writable_text(chars).map_err(WriteError::Unsupported)?;
        whole.push_str(chars);
    }
    let mut line_of_the_file = false;
    if last_break::ends(Some(text)) && text.ext.get().is_some_and(|held| held.odf.paragraphs.len() > 1) {
        let mut steps = 0;
        let model = model_paragraphs(text, &mut steps).map_err(WriteError::Unsupported)?;
        line_of_the_file = last_line::is_the_files(text, &model.paras, &mut steps);
        work.charge_steps(usize::try_from(steps).unwrap_or(usize::MAX))?;
    }
    Ok(if line_of_the_file { whole } else { last_break::written(whole) })
}
