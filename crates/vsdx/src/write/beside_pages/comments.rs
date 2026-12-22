//! The comments part in a save (`crate::comments` reads and builds it).
//!
//! **A save into a file** compares the model's comments with the baseline's. Equal, the part is the original's, byte for byte (and a part the model could not read stays a part held as
//! bytes, which is not this one). Different, the part the document's relationship of the type `comments` names is **rewritten** from the model (its relationship and content type as
//! they were), or, when the file has none, a part is **added**: `comments.xml` beside the document part (or the next free name), with the document's relationship to it and its
//! content type. A rewrite says what of the file's part it leaves out: its elements that the model does not hold, and the attributes whose prefix nothing declares. A model whose comments were all taken away writes the part with empty lists, as a file with no comment in it holds one. The model writer's (`held.rs`) and a new
//! drawing's (the skeleton, patched like a file) come to the same part.

use diacraft_opc::name::{fold, resolve};

use crate::parts::comments::{comments_type, left_out_words, root_counted, unread_elements, unread_words};
use crate::write::from_model::held::CT_COMMENTS;
use crate::write::trees::parts::{folder_of, relative_target};
use crate::write::{Plan, R, Tree, WriteError};

impl Plan<'_> {
    /// Says what of the file's comments part a rewrite leaves out, in the read's words.
    fn say_unread_comments(&mut self, name: &str) -> R<()> {
        let Some(bytes) = self.pkg.part(name) else { return Ok(()) };
        let unread = unread_elements(&Tree::parse(name, bytes)?.root);
        if unread > 0 {
            self.warnings.push(unread_words(unread));
        }
        Ok(())
    }

    /// The part the model's comments make, as bytes: what of the model it cannot write is said in the save's warnings (an attribute whose prefix nothing in the part declares).
    fn comments_bytes(&mut self, name: &str) -> R<Vec<u8>> {
        let (root, left) = root_counted(&self.doc.comments);
        let bytes = Tree::new(root).bytes(name)?;
        if left > 0 {
            self.warnings.push(left_out_words(left));
        }
        Ok(bytes)
    }

    /// The model's comments against the baseline's: see the module documentation.
    pub(in crate::write) fn comments(&mut self) -> R<()> {
        let (base, doc) = (self.base, self.doc);
        if base.comments == doc.comments {
            return Ok(());
        }
        let ty = comments_type();
        let document = self.document_part.clone();
        // **Only the part the read took as the comments part is rewritten** (`Comments::part`): a relationship of the type leads wherever the file says (to a page, to the document), and a save
        // that wrote the comments over what it leads to would destroy it. With no such part, the comments are a part of their own with a relationship of their own.
        let known = base.comments.part.as_deref().map(fold);
        let found = known.and_then(|known| {
            self.document_rels
                .iter()
                .filter(|r| r.ty == ty && !r.external)
                .filter_map(|r| resolve(&document, &r.target))
                .find(|target| fold(target) == known)
        });
        match found {
            Some(name) => {
                self.say_unread_comments(&name)?;
                let bytes = self.comments_bytes(&name)?;
                self.set_part(&name, bytes, None);
            }
            None if doc.comments.is_empty() => return Ok(()),
            None => {
                let folder = folder_of(&document);
                let preferred = format!("{folder}comments.xml");
                let name = if !self.present.contains_key(&fold(&preferred)) && !self.reserved.contains(&fold(&preferred)) {
                    preferred
                } else {
                    self.fresh_names(folder, "comments", ".xml", 1).pop().ok_or(WriteError::Limit("no part name was left for the comments part"))?
                };
                self.reserved.insert(fold(&name));
                let bytes = self.comments_bytes(&name)?;
                self.set_part(&name, bytes, Some(CT_COMMENTS));
                let target = relative_target(&document, &name);
                let rels = self.rels_mut(&document)?;
                let id = rels.next_id();
                rels.add(&id, &ty, &target);
            }
        }
        self.edited = true;
        Ok(())
    }
}
