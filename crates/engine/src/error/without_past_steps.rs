//! What every caller but a preview reads of a recalculation past its steps.

use super::EngineError;

impl EngineError {
    /// This error as every caller but a preview answers it: [`EngineError::PastSteps`] is the [`EngineError::Failed`] of the same words. A caller that answers `Failed` in its own words
    /// reads the error through this.
    pub fn without_past_steps(self) -> EngineError {
        match self {
            EngineError::PastSteps { cmd, msg } => EngineError::Failed { cmd, msg },
            other => other,
        }
    }
}
