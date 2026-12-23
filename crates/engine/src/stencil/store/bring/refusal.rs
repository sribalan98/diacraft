//! Why a master was not brought in.

use std::fmt;

use crate::stencil::refs;

use super::MAX_BRING_NODES;

/// Why a master was not brought in. The target is as it was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    NoSuchMaster,
    /// Its shapes hold this many pictures, objects, embedded packages or other references to a part of the stencil's package.
    Pictures(usize),
    /// Kept text declares more namespace prefixes than a copy reads (`refs::MAX_XMLNS_PER_ELEMENT`, `MAX_XMLNS_IN_SCOPE`).
    KeptTooComplex,
    /// More shapes, cells and styles than a copy visits.
    TooBig,
    /// The target already holds the most of this kind.
    Limit(&'static str),
    /// No colour number from 24 to 253 is free.
    ColourTableFull,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::NoSuchMaster => write!(f, "the stencil has no such master"),
            Refusal::Pictures(1) => {
                write!(
                    f,
                    "it holds a picture, an object or another part of the stencil's file, which a saved drawing cannot yet carry in from a stencil"
                )
            }
            Refusal::Pictures(n) => {
                write!(
                    f,
                    "it holds {n} pictures, objects or other parts of the stencil's file, which a saved drawing cannot yet carry in from a stencil"
                )
            }
            Refusal::TooBig => write!(f, "it is too large to copy (more than {MAX_BRING_NODES} shapes, rows, cells and styles)"),
            Refusal::Limit(what) => write!(f, "the drawing already holds as many {what} as it can"),
            Refusal::KeptTooComplex => write!(
                f,
                "it holds text of the stencil's file that declares more namespace prefixes than a copy reads ({} on one element, {} at once)",
                refs::MAX_XMLNS_PER_ELEMENT,
                refs::MAX_XMLNS_IN_SCOPE
            ),
            Refusal::ColourTableFull => write!(f, "the drawing's colour table has no number free for the master's colours"),
        }
    }
}

impl std::error::Error for Refusal {}
