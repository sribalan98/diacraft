//! A stretch of a shape's text between markers (`cp`, `pp`, `tp`, `fld`) with the formats in force for it.

use std::sync::Arc;

use crate::model::{CharFormat, ParaFormat};

/// A stretch of a shape's text between markers (`cp`, `pp`, `tp`, `fld`) with the formats in force for it. The runs given to a
/// layout are the text in order: a run ends where any marker falls, and a `fld`'s displayed characters are a run of their own.
#[derive(Clone, Debug)]
pub struct Run {
    pub text: String,
    pub char: Arc<CharFormat>,
    pub para: Arc<ParaFormat>,
}

impl Run {
    pub fn new(text: impl Into<String>, char: Arc<CharFormat>, para: Arc<ParaFormat>) -> Run {
        Run { text: text.into(), char, para }
    }
}
