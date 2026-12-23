//! The parameter struct of the shape start-tag attribute writer.

use crate::read::values::names::Ns;
use crate::write::elements::shapes::NewShape;
use crate::write::markup::emit::Pfx;

/// The arguments of [`super::Editor::head_attrs`].
pub(crate) struct HeadAttrs<'a> {
    pub(crate) n: &'a NewShape,
    pub(crate) pfx: &'a Pfx,
    pub(crate) styles: (Option<&'a str>, Option<&'a str>, Option<&'a str>),
    pub(crate) z: Option<i64>,
    pub(crate) id: Option<&'a str>,
    pub(crate) wrote: &'a mut Vec<(Ns, &'static str)>,
}
