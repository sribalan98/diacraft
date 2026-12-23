//! The document part's child elements, in the three groups the codec writes.

use diacraft_container::xml::El;
use diacraft_doc::{ColorEntry, DocProps, Document};

use super::super::CodecError;
use super::super::ext::Keyed;
use super::super::vocab::{at, el};
use super::{Encoder, is_default_sheet};

impl Encoder<'_> {
    /// The document's own child elements: what it holds of its properties, tables, sheet, styles, themes and solution.
    pub(super) fn document_own_children(&mut self, root: &mut El, keyed: &mut Keyed<'_>, doc: &Document) -> Result<(), CodecError> {
        if *doc.props != DocProps::default() {
            let e = self.props(&doc.props, keyed)?;
            self.add(root, e)?;
        }
        for c in doc.colors.iter() {
            let ColorEntry { ix, rgb } = c;
            let mut e = self.elem(el::COLOR);
            Self::put_u32(&mut e, at::IX, *ix, 0);
            self.put_req(&mut e, at::RGB, rgb)?;
            self.take_keyed(&mut e, keyed, "color", &ix.to_string())?;
            self.add(root, e)?;
        }
        for f in doc.fonts.iter() {
            let e = self.font(f)?;
            self.add(root, e)?;
        }
        if !is_default_sheet(&doc.sheet) {
            let e = self.sheet(&doc.sheet)?;
            self.add(root, e)?;
        }
        for style in doc.styles.iter() {
            let e = self.style(style)?;
            self.add(root, e)?;
        }
        for theme in doc.themes.iter() {
            let e = self.theme(theme)?;
            self.add(root, e)?;
        }
        if let Some(solution) = &doc.diacraft {
            let mut e = self.elem(el::SOLUTION);
            let inner = self.raw_element_el(solution)?;
            self.add(&mut e, inner)?;
            self.add(root, e)?;
        }
        Ok(())
    }

    /// The drawing's data child elements: comments, validation, the shape data sets and the data sets.
    pub(super) fn document_data_children(&mut self, root: &mut El, keyed: &mut Keyed<'_>, doc: &Document) -> Result<(), CodecError> {
        if !doc.comments.is_empty() {
            let e = self.comment_list(&doc.comments, keyed)?;
            self.add(root, e)?;
        }
        if !doc.validation.is_empty() || doc.validation.part.is_some() {
            let e = self.validation_el(&doc.validation, keyed)?;
            self.add(root, e)?;
        }
        // The shape data sets: the `Custom_Property_Sets` element the model makes of them, kept whole, as the application's own data is.
        if !doc.shape_data_sets.is_empty() {
            let mut e = self.elem(el::SHAPE_DATA_SETS);
            let inner = self.raw_element_el(&doc.shape_data_sets.to_element())?;
            self.add(&mut e, inner)?;
            self.add(root, e)?;
        }
        if !doc.data_sets.is_unused() {
            let e = self.data_sets_el(&doc.data_sets, keyed)?;
            self.add(root, e)?;
        }
        Ok(())
    }

    /// The package's child elements: kept content, the extension slot, the parts, held VSDX data and the page and master references.
    pub(super) fn document_package_children(&mut self, root: &mut El, keyed: &mut Keyed<'_>, doc: &Document) -> Result<(), CodecError> {
        self.kept(root, &doc.passthrough)?;
        self.ext_slot(root, &doc.ext, |enc, o, el| enc.odf_doc(o, el, &mut *keyed))?;
        for p in doc.parts.iter() {
            let e = self.part(p, keyed)?;
            self.add(root, e)?;
        }
        if let Some(h) = &doc.vsdx {
            let e = self.vsdx_held(h, keyed)?;
            self.add(root, e)?;
        }
        for (page, name) in doc.pages.iter().zip(Self::part_names(doc.pages.iter().map(|p| p.id), "pages", "page")) {
            let mut e = self.elem(el::PAGE_REF);
            Self::put_u32(&mut e, at::ID, page.id, 0);
            self.put_str(&mut e, at::PART, &name)?;
            self.add(root, e)?;
        }
        for (master, name) in doc.masters.iter().zip(Self::part_names(doc.masters.iter().map(|m| m.id), "masters", "master")) {
            let mut e = self.elem(el::MASTER_REF);
            Self::put_u32(&mut e, at::ID, master.id, 0);
            self.put_str(&mut e, at::PART, &name)?;
            self.add(root, e)?;
        }
        Ok(())
    }
}
