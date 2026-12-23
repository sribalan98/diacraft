//! The loop the reader runs over the parts that the document's relationships of one type lead to, for a part beside the pages (comments, validation).

use crate::error::VsdxError;
use crate::read::reader::Reader;

/// How many relationships of one type the reader tries before it gives up (a file can name any number, each at a part of its choosing).
pub(super) const MAX_CANDIDATES: usize = 4;

impl Reader<'_> {
    /// Offers the targets of the document's relationships of the type `ty` to `read`, once each, in order and at most [`MAX_CANDIDATES`] of them, until it says that it
    /// took one into the model.
    pub(super) fn read_first_candidate(
        &mut self,
        doc_rels: &diacraft_opc::Rels,
        ty: &str,
        mut read: impl FnMut(&mut Self, &str) -> Result<bool, VsdxError>,
    ) -> Result<(), VsdxError> {
        let mut tried: Vec<String> = Vec::new();
        for target in doc_rels.items.iter().filter(|r| r.ty == ty).filter_map(|r| r.target.as_ref()) {
            let key = diacraft_opc::name::fold(target);
            if tried.contains(&key) {
                continue;
            }
            if tried.len() >= MAX_CANDIDATES {
                break;
            }
            tried.push(key);
            if read(self, target)? {
                break;
            }
        }
        Ok(())
    }
}
