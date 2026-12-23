//! What a gauge counts of the extension slot of an object: the `ext` element a save writes for what a file kept that no field holds.
//!
//! A slot holds the object's ODF data, the elements a VSDX file had no place for, and what a newer build wrote. Each is counted by the walks of the attributes and of the kept
//! nodes ([`Weigh::raw`], [`Weigh::passthrough`]), once for every place the file says it. A count of memory does not weigh a slot.

use std::sync::Arc;

use diacraft_doc::{Ext, Kept, OdfPage, OdfRow, OdfShape, OdfText, OdfTextStyle, Passthrough, RawAttrs, RawElement};

use super::Weigh;
use crate::model::gauge::Gauge;

/// What the charge holds for the allocation of a slot's data.
const SLOT_BYTES: u64 = 512;
/// What the words of a held value's group and stamp are as written, at the most: eight letters and sixteen digits.
const WORDS_XML: u64 = 24;

/// A held value's attributes and kept nodes, and the same of the value in its place before.
type Held<'a> = (&'a RawAttrs, &'a Passthrough);

impl Weigh {
    /// Runs `f` on the gauge, when the walk has one.
    fn said(&mut self, f: impl FnOnce(&mut Gauge)) {
        if let Some(g) = self.gauge.as_deref_mut() {
            f(g);
        }
    }

    /// The slot of a shape.
    pub(super) fn shape_slot(&mut self, slot: &Ext<OdfShape>, was: Option<&Ext<OdfShape>>) {
        self.slot(slot, was, Weigh::odf_shape);
    }

    /// The slot of a row.
    pub(super) fn row_slot(&mut self, slot: &Ext<OdfRow>, was: Option<&Ext<OdfRow>>) {
        self.slot(slot, was, Weigh::odf_row);
    }

    /// The slot of a text.
    pub(super) fn text_slot(&mut self, slot: &Ext<OdfText>) {
        self.slot(slot, None, |w, odf, _| w.odf_text(odf));
    }

    /// The slot of a page.
    pub(super) fn page_slot(&mut self, slot: &Ext<OdfPage>, was: Option<&Ext<OdfPage>>) {
        self.slot(slot, was, Weigh::odf_page);
    }

    /// The slot of an object whose ODF side is a kept pair as well: a cell's extra, a section, a sheet, a connect, a master and a foreign object.
    pub(super) fn kept_slot(&mut self, slot: &Ext<Kept>, was: Option<&Ext<Kept>>) {
        self.slot(slot, was, Weigh::kept_pair);
    }

    /// The `ext` element of an object, and what is in it (a gauge's walk only). A slot that is the one the same place held before is passed.
    fn slot<T>(&mut self, slot: &Ext<T>, was: Option<&Ext<T>>, odf: impl FnOnce(&mut Weigh, &T, Option<&T>))
    where
        T: Default + Clone + PartialEq,
    {
        if self.gauge.is_none() {
            return;
        }
        let Some(data) = slot.get() else { return };
        let old = was.and_then(Ext::get);
        if old.is_some_and(|o| std::ptr::eq(o, data)) {
            return;
        }
        self.said(|g| {
            g.element(0);
            g.extra = g.extra.saturating_add(SLOT_BYTES);
        });
        if data.odf != T::default() {
            odf(self, &data.odf, old.map(|o| &o.odf));
        }
        if !data.vsdx.0.is_empty() {
            self.said(|g| g.element(0));
            for (i, (key, kept)) in data.vsdx.0.iter().enumerate() {
                self.said(|g| {
                    g.element(1);
                    g.unpriced(key);
                });
                self.kept_pair(kept, old.and_then(|o| o.vsdx.0.get(i)).map(|rest| &rest.1));
            }
        }
        self.kept_pair(&data.native, old.map(|o| &o.native));
    }

    /// The attributes and the nodes an object keeps.
    fn kept_pair(&mut self, kept: &Kept, was: Option<&Kept>) {
        self.raw(&kept.raw, was.map(|o| &o.raw));
        self.passthrough(&kept.kept, was.map(|o| &o.kept));
    }

    /// One held value: its element with its group and stamp, its attributes and its nodes.
    fn held_value(&mut self, (attrs, kept): Held<'_>, was: Option<Held<'_>>) {
        self.said(|g| {
            g.element(2);
            g.xml = g.xml.saturating_add(WORDS_XML);
        });
        self.raw(attrs, was.map(|o| o.0));
        self.passthrough(kept, was.map(|o| o.1));
    }

    /// The attributes of a bag, in an element of their own.
    fn bag(&mut self, attrs: &RawAttrs, was: Option<&RawAttrs>) {
        if !attrs.is_empty() {
            self.said(|g| g.element(0));
            self.raw(attrs, was);
        }
    }

    /// An element kept whole, in a wrapper of its own.
    fn element_in(&mut self, element: Option<&Arc<RawElement>>) {
        let Some(e) = element else { return };
        self.said(|g| {
            g.element(0);
            g.element(1);
        });
        self.string(&e.name, None);
        self.raw(&e.attrs, None);
        self.kept_nodes(e.children.iter().collect());
    }

    fn odf_shape(&mut self, odf: &OdfShape, was: Option<&OdfShape>) {
        self.said(|g| {
            g.element(1 + u64::from(odf.in_styles));
            if let Some(name) = &odf.style_name {
                g.unpriced(name);
            }
        });
        self.kept_pair(&odf.kept, was.map(|o| &o.kept));
        for (i, held) in odf.held.iter().enumerate() {
            let before = was.and_then(|o| o.held.get(i));
            self.held_value((&held.attrs, &held.kept), before.map(|h| (&h.attrs, &h.kept)));
        }
        self.bag(&odf.units, was.map(|o| &o.units));
    }

    fn odf_row(&mut self, odf: &OdfRow, was: Option<&OdfRow>) {
        self.said(|g| {
            g.element(1);
            if let Some(name) = &odf.style_name {
                g.unpriced(name);
            }
        });
        self.kept_pair(&odf.kept, was.map(|o| &o.kept));
        if let Some(held) = &odf.held {
            let before = was.and_then(|o| o.held.as_ref());
            self.held_value((&held.attrs, &held.kept), before.map(|h| (&h.attrs, &h.kept)));
        }
    }

    fn odf_page(&mut self, odf: &OdfPage, was: Option<&OdfPage>) {
        self.said(|g| {
            g.element(3);
            g.xml = g.xml.saturating_add(WORDS_XML);
            for name in [&odf.master_page, &odf.layout].into_iter().flatten() {
                g.unpriced(name);
            }
        });
        self.kept_pair(&odf.kept, was.map(|o| &o.kept));
        self.bag(&odf.master_page_attrs, was.map(|o| &o.master_page_attrs));
        self.bag(&odf.layout_props, was.map(|o| &o.layout_props));
        self.element_in(odf.drawing_page_style.as_ref());
        self.bag(&odf.units, was.map(|o| &o.units));
    }

    /// A text's slot: its kept markup, and for each paragraph its style, its elements, its list levels and its runs.
    fn odf_text(&mut self, odf: &OdfText) {
        self.said(|g| g.element(0));
        self.kept_pair(&odf.kept, None);
        for paragraph in &odf.paragraphs {
            self.said(|g| {
                g.element(1);
                g.xml = g.xml.saturating_add(WORDS_XML);
            });
            self.text_style(&paragraph.style);
            self.element_in(paragraph.element.as_ref());
            for level in &paragraph.levels {
                self.said(|g| g.element(0));
                self.element_in(level.list.as_ref());
                self.element_in(level.item.as_ref());
            }
            for run in &paragraph.runs {
                self.said(|g| g.element(2));
                self.text_style(&run.style);
                self.element_in(run.element.as_ref());
            }
        }
    }

    /// The style a paragraph or a run names, and the values it holds.
    fn text_style(&mut self, style: &OdfTextStyle) {
        if *style == OdfTextStyle::default() {
            return;
        }
        self.said(|g| {
            g.element(2);
            g.xml = g.xml.saturating_add(WORDS_XML);
            if let Some(name) = &style.name {
                g.unpriced(name);
            }
        });
        for value in &style.held {
            self.held_value((&value.attrs, &value.kept), None);
        }
    }
}
