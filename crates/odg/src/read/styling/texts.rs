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
use crate::read::{ITEM_BYTES, Reader, cost};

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
        r.holds_for_later(1);
        r.name_bytes(name.len());
        let found = self.set.font_family(name, file);
        self.faces.insert(at, found);
        Ok(found)
    }
}

impl Reader<'_> {
    /// The one value a style's text is shown by (a font's family, a bullet's characters), made when the text is first shown: it is hashed
    /// once, an equal text held in another place gives the value it already has, and a new one is charged by its bytes before it is made.
    /// [`StyleTexts::value`] finds it again by where the text is held, so that a family named by many styles is one copy and not one
    /// for each conversion.
    pub(in crate::read) fn shared_value(&mut self, text: &str) -> Result<Value, OdgError> {
        let hash = {
            use std::hash::{Hash, Hasher};
            let mut hasher = std::hash::DefaultHasher::new();
            text.hash(&mut hasher);
            hasher.finish()
        };
        self.take_items(1)?;
        self.holds_for_later(1);
        let same = self.style_texts_by_hash.get(&hash).and_then(|list| list.iter().find(|v| v.text() == text)).cloned();
        match same {
            Some(value) => Ok(value),
            None => {
                self.take_bytes(text.len())?;
                self.holds_for_later(cost::text(text.len()).div_ceil(ITEM_BYTES));
                let value = Value::from_text(text);
                #[cfg(debug_assertions)]
                if text.len() > crate::read::values::cells::SHORT_TEXT {
                    self.shared_long.insert(value.text().as_ptr() as usize);
                }
                self.style_texts_by_hash.entry(hash).or_default().push(value.clone());
                Ok(value)
            }
        }
    }
}
