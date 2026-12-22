//! The parameter structs of the shapes writers.

use diacraft_doc::Connect;

use super::{Targets, TierCtx};
use crate::write::changes::compare::{NewShape, PageDiff};
use crate::write::markup::emit::Pfx;

/// The arguments of [`super::Editor::line_text`].
pub(super) struct LineText<'a, 't> {
    pub(super) n: &'a NewShape,
    pub(super) diff: &'a PageDiff,
    pub(super) pfx: &'a Pfx,
    pub(super) id: Option<&'a str>,
    pub(super) z: Option<i64>,
    pub(super) tc: &'a TierCtx<'t>,
}

/// The arguments of [`super::Editor::connector_text`].
pub(super) struct ConnectorText<'a, 't> {
    pub(super) n: &'a NewShape,
    pub(super) diff: &'a PageDiff,
    pub(super) pfx: &'a Pfx,
    pub(super) connects: &'a [&'a Connect],
    pub(super) id: Option<&'a str>,
    pub(super) z: Option<i64>,
    pub(super) tc: &'a TierCtx<'t>,
    pub(super) targets: Targets<'a>,
}
