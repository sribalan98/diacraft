//! A style set's strings shown in cells, a font's family or a bullet's characters, made once and shared by every cell that shows them
//! ([`StyleTexts`]).
//!
//! A family named by many styles must not be copied into every conversion (4,000 styles naming a family of a million characters would abort), so each
//! text is made into one [`Value`] the first time it is shown, charged by its bytes then. [`StyleTexts`] finds it again in one step by where the text
//! is held, its address and length, and not by its content, which would hash the whole text on every call. **The key is sound by the type**: a cache
//! is made from a shared borrow of the [`StyleSet`] for a lifetime `'s` and takes only `&'s str`, so a text that could be freed, moved or changed
//! while the cache lives (a temporary clone, whose address the next one could take) does not compile. The set grows during the read, so the root and
//! the style sheets, the master pages' shapes and the pages' shapes each make a cache of their own; the values are shared across them by the content
//! hash of the text ([`Reader::shared_value`]), so a family shown in two stretches is one value, charged once.

use std::collections::HashMap;
use std::marker::PhantomData;

use diacraft_doc::Value;

use super::styles::{File, StyleSet};
use crate::error::OdgError;
use crate::read::Reader;

/// The values of a style set's texts, by where each text is held, for as long as the set is borrowed (`'s`). See the module documentation.
pub(crate) struct StyleTexts<'s> {
    set: &'s StyleSet,
    /// Each text's value, by the text's address and length.
    values: HashMap<(usize, usize), Value>,
    /// The family each face name finds, by where the name is held and the file it is looked up from: a name is hashed once, not once for
    /// every cell that names it.
    faces: HashMap<(usize, usize, File), Option<&'s str>>,
    /// Makes `'s` invariant, so that a cache cannot be taken for one of a shorter lifetime and given a text that does not last.
    held: PhantomData<fn(&'s ()) -> &'s ()>,
}

impl<'s> StyleTexts<'s> {
    /// A cache for the texts `set` holds while it is borrowed.
    pub(crate) fn of(set: &'s StyleSet) -> StyleTexts<'s> {
        StyleTexts { set, values: HashMap::new(), faces: HashMap::new(), held: PhantomData }
    }

    /// The value of `text`, a text the style set holds (a font's family, a bullet's characters): made and charged the first time its place
    /// is seen, and the same value, in one step, every time after. Equal texts held in two places are one value (`Reader::shared_value`).
    pub(crate) fn value(&mut self, r: &mut Reader, text: &'s str) -> Result<Value, OdgError> {
        let at = (text.as_ptr() as usize, text.len());
        if let Some(found) = self.values.get(&at) {
            return Ok(found.clone());
        }
        let value = r.shared_value(text)?;
        self.values.insert(at, value.clone());
        Ok(value)
    }

    /// The family the font face `name` declares for a style of `file` (`StyleSet::font_family`), looked up once for each place a name is
    /// held: a style whose face name is a million characters long, shown by many runs, is not hashed again for each. The bytes of each name
    /// looked up are counted ([`crate::ReadWork::name_bytes`]).
    pub(crate) fn face(&mut self, r: &mut Reader, name: &'s str, file: File) -> Result<Option<&'s str>, OdgError> {
        let at = (name.as_ptr() as usize, name.len(), file);
        if let Some(found) = self.faces.get(&at) {
            return Ok(*found);
        }
        r.take_items(1)?;
        r.name_bytes(name.len());
        let found = self.set.font_family(name, file);
        self.faces.insert(at, found);
        Ok(found)
    }
}
