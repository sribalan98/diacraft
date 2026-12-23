//! A kept automatic text or paragraph style with the namespaces bound where it stood.

use std::sync::Arc;

use diacraft_doc::RawElement;

use super::remainder::declared_bindings;
use crate::write::markup::kept::Bindings;
use crate::write::markup::scan::STYLE_URI;

/// The kept element of an automatic style, and the namespaces bound where it stood: by the element itself, and by the root of its part and the container of its automatic styles.
pub(super) struct KeptStyleAt<'a> {
    pub(super) el: &'a RawElement,
    pub(super) own: Bindings,
    pub(super) root: Arc<Bindings>,
    /// What the style took from its parent is the cells' to say.
    pub(super) orphan: bool,
}

impl<'a> KeptStyleAt<'a> {
    /// The kept style `el`, which stood under `root`.
    pub(super) fn of(el: &'a RawElement, root: Arc<Bindings>, orphan: bool) -> KeptStyleAt<'a> {
        KeptStyleAt { el, own: declared_bindings(&el.attrs), root, orphan }
    }

    /// The namespace `prefix` stands for among `inner` (the declarations nearer to where it is used), on the style or outside it.
    pub(super) fn uri<'b>(&'b self, inner: Option<&'b Bindings>, prefix: &str) -> Option<&'b str> {
        inner
            .and_then(|bound| bound.get(prefix))
            .or_else(|| self.own.get(prefix))
            .or_else(|| self.root.get(prefix))
            .map(String::as_str)
            .filter(|uri| !uri.is_empty())
    }

    /// The local name of the attribute `key` of the style's own element, when it is one of the standard's `style` namespace.
    pub(super) fn style_attribute<'k>(&self, key: &'k str) -> Option<&'k str> {
        let (prefix, local) = key.split_once(':')?;
        (self.uri(None, prefix) == Some(STYLE_URI)).then_some(local)
    }

    /// The name of the parent the style names, when it names one.
    pub(super) fn parent(&self) -> Option<&str> {
        let named = self.el.attrs.iter().find(|(key, _)| self.style_attribute(key) == Some("parent-style-name"));
        named.map(|(_, name)| name).filter(|name| !name.is_empty())
    }
}
