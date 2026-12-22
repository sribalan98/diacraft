//! The extension slot of an object: one pointer, null when it holds nothing.

use super::Kept;
use std::sync::Arc;

/// What the VSDX reader found on an object that the model has no field for, by the element's local name (and `/<IX>` for a colour entry). Filled by
/// the VSDX reader, written back by the VSDX writer, carried by the `.odg` writer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VsdxRest(pub Vec<(Arc<str>, Kept)>);

/// What the slot of an object holds: its ODF data (`T`, a type of `odf.rs`), the VSDX elements it had no slot for, and unknown `.diacraft` content.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExtData<T> {
    /// The object's ODF data: filled by the `.odg` reader, written by the `.odg` writer.
    pub odf: T,
    /// The VSDX elements the object had no slot for: filled by the VSDX reader, written by the VSDX writer.
    pub vsdx: VsdxRest,
    /// Unknown content of a newer `.diacraft`: filled by the `.diacraft` reader, never written into either foreign format.
    pub native: Kept,
}

/// The side of an extension slot that a file format keeps as its own: its reader fills it and its writer writes it natively. The carrier of a format
/// carries the other format's side and the `native` side, and never this one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtSide {
    /// The `.odg`'s own side: [`ExtData::odf`].
    Odf,
    /// The VSDX file's own side: [`ExtData::vsdx`].
    Vsdx,
}

/// The extension slot of an object: one pointer, null when it holds nothing, so an object that carries none pays 8 bytes and a clone takes one
/// reference count.
///
/// `PartialEq` is by hand, and the one rule is: **the slot is equal to what it holds when that is not all defaults, and to an absent one when it
/// is**, so a reader that took the slot for a write and added nothing cannot break `decode(encode(m)) == m`. [`Ext::get`], [`Ext::is_empty`] and
/// [`Ext::tidy`] follow the same rule.
#[derive(Clone, Debug)]
pub struct Ext<T>(Option<Arc<ExtData<T>>>);

impl<T: Default + Clone + PartialEq> Ext<T> {
    /// What the slot holds, or `None` when it holds nothing but defaults (an untidied empty record is nothing). The one place that rule is decided.
    fn live(&self) -> Option<&Arc<ExtData<T>>> {
        self.0.as_ref().filter(|data| ***data != ExtData::default())
    }

    /// What the slot holds, or `None` when it is empty.
    pub fn get(&self) -> Option<&ExtData<T>> {
        self.live().map(|data| &**data)
    }

    /// The data to write to, made if there is none; copied first if a clone of the object shares it. A reader that calls this and adds nothing leaves a
    /// slot that equals an empty one; [`Ext::tidy`] returns it to none.
    pub fn make_mut(&mut self) -> &mut ExtData<T> {
        Arc::make_mut(self.0.get_or_insert_with(|| Arc::new(ExtData::default())))
    }

    /// Back to none when every field is default, so that an object that took the slot for a write and wrote nothing costs 8 bytes again.
    pub fn tidy(&mut self) {
        if self.live().is_none() {
            self.0 = None;
        }
    }

    /// Whether the slot holds nothing (no record, or a record of defaults).
    pub fn is_empty(&self) -> bool {
        self.live().is_none()
    }

    /// What of the slot rides in the carrier of the file format whose own side is `own`: the other format's side and the `native` side, and nothing of `own`.
    #[must_use]
    pub fn carried_except(&self, own: ExtSide) -> Ext<T> {
        let mut out: Ext<T> = Ext::default();
        if let Some(data) = self.get() {
            copy_riders(out.make_mut(), data, own);
            out.tidy();
        }
        out
    }

    /// Whether the slot holds something that rides in the carrier of the format whose own side is `own`: a side other than `own`, or the `native` side, that is not
    /// empty.
    #[must_use]
    pub fn rides_except(&self, own: ExtSide) -> bool {
        self.get().is_some_and(|data| {
            let other = match own {
                ExtSide::Odf => data.vsdx != VsdxRest::default(),
                ExtSide::Vsdx => data.odf != T::default(),
            };
            other || data.native != Kept::default()
        })
    }

    /// Puts what rides in `shell` into the slot: the other format's side and the `native` side, replaced; the side `own`, which the file gave, as it is. A shell that
    /// holds nothing changes nothing.
    pub fn put_except(&mut self, own: ExtSide, shell: &Ext<T>) {
        let Some(data) = shell.get() else { return };
        copy_riders(self.make_mut(), data, own);
        self.tidy();
    }
}

impl<T> Default for Ext<T> {
    fn default() -> Ext<T> {
        Ext(None)
    }
}

impl<T: Default + Clone + PartialEq> PartialEq for Ext<T> {
    fn eq(&self, other: &Ext<T>) -> bool {
        match (&self.0, &other.0) {
            (None, None) => true,
            // Two records are the same record, or are equal as data: if they differ, at most one of them is all defaults, so they are not equal.
            (Some(a), Some(b)) => Arc::ptr_eq(a, b) || **a == **b,
            (Some(_), None) => self.live().is_none(),
            (None, Some(_)) => other.live().is_none(),
        }
    }
}

impl<T: Default + Clone + Eq> Eq for Ext<T> {}

/// Copies into `to` the sides of `from` that ride beside a file whose own side is `own`.
fn copy_riders<T: Clone>(to: &mut ExtData<T>, from: &ExtData<T>, own: ExtSide) {
    match own {
        ExtSide::Odf => to.vsdx = from.vsdx.clone(),
        ExtSide::Vsdx => to.odf = from.odf.clone(),
    }
    to.native = from.native.clone();
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/doc/src/parts/package/ext/tests.rs"]
mod tests;
