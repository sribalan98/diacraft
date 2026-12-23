//! What is said when a print did not work.

use diacraft_engine::EngineError;

/// The words a person is told when `file.print` did not work: the engine's own, without the command's name. A bug's text is not told.
pub(super) fn print_refusal(error: EngineError) -> String {
    match error.without_past_steps() {
        EngineError::Failed { msg, .. }
        | EngineError::BadParams { msg, .. }
        | EngineError::StencilUnavailable { msg, .. }
        | EngineError::NotLoaded { msg, .. } => msg,
        EngineError::Internal { .. } => "DiaCraft met an internal problem while printing. Please report this bug.".to_owned(),
        other => other.to_string(),
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/backstage/print/print_refusal/tests.rs"]
mod tests;
