//! The document element of the document part, read into the model's document.

use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{
    ColorEntry, DocProps, Document, Ext, FaceName, MAX_COLOR_ENTRIES, MAX_PARTS, MAX_STYLES, OdfDoc, Part, RawElement, RawNode, Sheet, Style, Theme,
    VsdxHeld,
};

use super::super::{Ours, limit};
use super::{Dec, set_native, shape_data_sets_of};
use crate::model::CodecError;
use crate::model::kept::Rest;
use crate::model::vocab::{at, el};
use crate::sheet::ns::Scope;

/// What the children of the document element fill, one field for each thing a document is made of.
#[derive(Default)]
struct DocParts {
    props: DocProps,
    colors: Vec<ColorEntry>,
    fonts: Vec<FaceName>,
    sheet: Option<Arc<Sheet>>,
    styles: Vec<Arc<Style>>,
    themes: Vec<Arc<Theme>>,
    diacraft: Option<Arc<RawElement>>,
    comments: diacraft_doc::Comments,
    validation: diacraft_doc::Validation,
    saw_validation: bool,
    shape_data_sets: diacraft_doc::ShapeDataSets,
    data_sets: Option<diacraft_doc::data_sets::DataSets>,
    parts: Vec<Arc<Part>>,
    vsdx: Option<Arc<VsdxHeld>>,
    ext: Ext<OdfDoc>,
    rest: Rest,
}

impl Dec<'_> {
    pub(in crate::model::decode) fn document(&mut self, root: &El, sc: &Scope<Ours>) -> Result<Document, CodecError> {
        let outer = std::mem::take(&mut self.keyed);
        let (mut version, mut title) = (Document::CURRENT_VERSION, Self::arc(""));
        self.fields(root, sc, |d, n, v| {
            match n {
                at::VERSION => version = d.u32(&v)?,
                at::TITLE => title = Self::arc(&v),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        let mut native = self.start_native(sc)?;
        let mut read = DocParts::default();
        self.children(root, sc, Some(&mut native.kept), |d, child, local, csc| d.document_child(&mut read, child, local, csc))?;
        for record in std::mem::replace(&mut self.keyed, outer).entries {
            self.push_kept(&mut native.kept, 0, RawNode::Element(record))?;
        }
        set_native(&mut read.ext, native);
        Ok(Document {
            version,
            title,
            props: Arc::new(read.props),
            pages: diacraft_doc::SharedVec::new(),
            masters: diacraft_doc::SharedVec::new(),
            styles: read.styles.into_iter().collect(),
            themes: read.themes.into_iter().collect(),
            colors: Arc::new(read.colors),
            fonts: Arc::new(read.fonts),
            sheet: read.sheet.unwrap_or_else(|| self.share.default_sheet()),
            passthrough: read.rest.kept,
            diacraft: read.diacraft,
            ext: read.ext,
            parts: read.parts.into_iter().collect(),
            vsdx: read.vsdx,
            comments: read.comments,
            validation: Arc::new(read.validation),
            shape_data_sets: Arc::new(read.shape_data_sets),
            data_sets: Arc::new(read.data_sets.unwrap_or_default()),
            stand_ins: diacraft_doc::standin::StandIns::default(),
        })
    }

    /// One child of the document element, read into `read`. `false` for an element the vocabulary does not have, which the caller keeps.
    fn document_child(&mut self, read: &mut DocParts, child: &El, local: &str, csc: &Scope<Ours>) -> Result<bool, CodecError> {
        match local {
            el::PROPS => read.props = self.props(child, csc)?,
            el::COLOR => {
                if read.colors.len() >= MAX_COLOR_ENTRIES {
                    return Err(limit("colour table entries", MAX_COLOR_ENTRIES));
                }
                read.colors.push(self.color(child, csc)?);
            }
            el::FONT => read.fonts.push(self.font(child, csc)?),
            el::SHEET | el::SAME => {
                // A place holds one sheet: the first, whether it is a `sheet` or a `same` that stands for one; a second is not read and is counted.
                if read.sheet.is_some() {
                    self.unknown_el(child)?;
                } else if local == el::SHEET {
                    read.sheet = self.shared::<Sheet>(child, csc)?;
                } else {
                    read.sheet = self.same::<Sheet>(child, csc)?;
                }
            }
            el::STYLE => {
                if read.styles.len() >= MAX_STYLES {
                    return Err(limit("styles", MAX_STYLES));
                }
                read.styles.push(Arc::new(self.style(child, csc)?));
            }
            el::THEME => {
                if let Some(t) = self.theme(child, csc)? {
                    read.themes.push(Arc::new(t));
                }
            }
            el::SOLUTION => read.diacraft = self.solution(child, csc)?.map(Arc::new),
            el::SHAPE_DATA_SETS => {
                if let Some(raw) = self.solution(child, csc)? {
                    read.shape_data_sets = shape_data_sets_of(&raw)?;
                }
            }
            // A document holds one list of comments: the first, and a second is not read and is counted.
            el::COMMENT_LIST if !read.comments.is_empty() => self.unknown_el(child)?,
            el::COMMENT_LIST => read.comments = self.comment_list(child, csc)?,
            // A document holds one validation: the first, and a second is not read and is counted.
            el::VALIDATION if read.saw_validation => self.unknown_el(child)?,
            // One list of data sets, as one validation.
            el::DATA_RECORDSETS if read.data_sets.is_some() => self.unknown_el(child)?,
            el::DATA_RECORDSETS => read.data_sets = Some(self.data_sets(child, csc)?),
            el::VALIDATION => {
                read.saw_validation = true;
                read.validation = self.validation(child, csc)?;
            }
            el::EXT => self.ext_child(child, csc, &mut read.ext, |d, o, osc, odf| d.odf_doc(o, osc, odf))?,
            el::PART => {
                if read.parts.len() >= MAX_PARTS {
                    return Err(limit("parts", MAX_PARTS));
                }
                if let Some(p) = self.package_part(child, csc)? {
                    read.parts.push(Arc::new(p));
                }
            }
            el::VSDX_HELD => read.vsdx = Some(Arc::new(self.vsdx_held(child, csc)?)),
            // The lists were read first, by `part_lists`; each is charged here as the element it is.
            el::PAGE_REF | el::MASTER_REF | el::BLOB => {
                // The lists were read by `part_lists` and are charged here as the elements they are. What else is on one is a newer build's, which a
                // record with no slot cannot keep: it is counted.
                let known: &[&str] = if local == el::BLOB { &[at::ID, at::PATH, at::MEDIA_TYPE, at::SIZE, at::STAMP] } else { &[at::ID, at::PART] };
                self.fields(child, csc, |_, n, _| Ok(known.contains(&n)))?;
                self.children(child, csc, None, |_, _, _, _| Ok(false))?;
            }
            el::KEPT => {
                self.rest_child(&mut read.rest, child, csc)?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}
