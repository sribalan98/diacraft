//! My Shapes in the browser: `localStorage` as the files of the stencils a person keeps, held to a budget of their own beside the settings'.
//!
//! Each file is a key `diacraft.myshapes/<name>` whose value is the file's bytes in base64, because a browser's storage holds text. [`BrowserStore`] is the [`MyShapesStore`] over any
//! [`Storage`]; `prefs/web.rs` (`wasm32` only) is the browser's own, and the tests give a map. **A browser gives an origin about 5 MB for everything**, so My Shapes takes at most
//! [`MY_SHAPES_BYTES`] of it (key names and values, counted over its own keys), and a write past that is refused in words with nothing written. The settings' keys are counted apart
//! (`prefs.rs`). Nothing here reads a key that is not My Shapes' or sends anything anywhere.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use diacraft_engine::prefs::my_shapes::{MAX_LISTED, order};
use diacraft_engine::prefs::{KeptIn, MyShapesError, MyShapesFile, MyShapesName, MyShapesStore};

use crate::prefs::{Storage, size_words};

/// The most bytes (key names and values) all of My Shapes' keys take in the browser's storage: 2 MiB, beside the settings' 1 MiB.
pub const MY_SHAPES_BYTES: usize = 2 << 20;

/// What the key of a file of My Shapes starts with. The budget counts the keys that do and no others.
pub const KEY_PREFIX: &str = "diacraft.myshapes/";

/// The most keys a listing of the storage looks at.
const MAX_KEYS: usize = 10_000;

/// [`MyShapesStore`] over a [`Storage`]: the files of My Shapes as keys, within the budget.
pub struct BrowserStore<S: Storage> {
    storage: S,
    budget: usize,
}

impl<S: Storage> BrowserStore<S> {
    /// A store over `storage` with the budget of [`MY_SHAPES_BYTES`].
    pub fn new(storage: S) -> BrowserStore<S> {
        BrowserStore { storage, budget: MY_SHAPES_BYTES }
    }

    /// A store with a budget of its own, for a test that must reach it without writing two mebibytes.
    pub fn with_budget(storage: S, budget: usize) -> BrowserStore<S> {
        BrowserStore { storage, budget }
    }

    fn failed(e: String) -> MyShapesError {
        MyShapesError::Failed(e)
    }

    /// The names of the files there are: the keys of the storage that are one, at most [`MAX_KEYS`] looked at.
    fn files(&self) -> Result<Vec<(String, MyShapesName)>, MyShapesError> {
        let keys = self.storage.keys().map_err(Self::failed)?;
        Ok(keys
            .into_iter()
            .take(MAX_KEYS)
            .filter_map(|key| {
                let name = MyShapesName::parse(key.strip_prefix(KEY_PREFIX)?).ok()?;
                Some((key, name))
            })
            .collect())
    }

    /// The bytes My Shapes' keys take now, `key`'s own not counted.
    fn taken_by_the_others(&self, key: &str) -> Result<usize, MyShapesError> {
        let mut total = 0_usize;
        for (name, _) in self.files()? {
            if name == key {
                continue;
            }
            let value = self.storage.get(&name).map_err(Self::failed)?.unwrap_or_default();
            total = total.saturating_add(name.len()).saturating_add(value.len());
        }
        Ok(total)
    }
}

impl<S: Storage> MyShapesStore for BrowserStore<S> {
    fn list(&self) -> Result<Vec<MyShapesFile>, MyShapesError> {
        let mut files = Vec::new();
        for (key, name) in self.files()? {
            let value = self.storage.get(&key).map_err(Self::failed)?.unwrap_or_default();
            files.push(MyShapesFile { name, bytes: u64::try_from(decoded_len(&value)).unwrap_or(u64::MAX) });
        }
        order(&mut files);
        files.truncate(MAX_LISTED);
        Ok(files)
    }

    fn read(&self, name: &MyShapesName, limit: u64) -> Result<Option<Vec<u8>>, MyShapesError> {
        let Some(text) = self.storage.get(&key_of(name)).map_err(Self::failed)? else { return Ok(None) };
        if u64::try_from(decoded_len(&text)).unwrap_or(u64::MAX) > limit {
            return Err(MyShapesError::TooLarge { limit });
        }
        let bytes = STANDARD
            .decode(text.as_bytes())
            .map_err(|_| MyShapesError::Failed("this file of My Shapes is damaged in the browser's storage".to_owned()))?;
        if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > limit { Err(MyShapesError::TooLarge { limit }) } else { Ok(Some(bytes)) }
    }

    fn write(&self, name: &MyShapesName, bytes: &[u8]) -> Result<(), MyShapesError> {
        let key = key_of(name);
        let refused = || {
            MyShapesError::Refused(format!(
                "My Shapes in this browser holds {}, and this stencil would take it past that: nothing was saved.",
                size_words(self.budget)
            ))
        };
        // The size is worked out before the bytes are made text, so that a stencil far past the budget costs nothing.
        let value_len = encoded_len(bytes.len()).ok_or_else(refused)?;
        let total = self.taken_by_the_others(&key)?.saturating_add(key.len()).saturating_add(value_len);
        if total > self.budget {
            return Err(refused());
        }
        self.storage.set(&key, &STANDARD.encode(bytes)).map_err(Self::failed)
    }

    fn kept_in(&self) -> KeptIn {
        KeptIn::Browser
    }
}

/// The key a file has in the storage.
pub fn key_of(name: &MyShapesName) -> String {
    format!("{KEY_PREFIX}{}", name.as_str())
}

/// The bytes that `encoded` base64 text stands for, from its length alone: three for every four characters less the padding. Never more than the text decodes to.
pub fn decoded_len(encoded: &str) -> usize {
    let padding = encoded.bytes().rev().take(2).filter(|b| *b == b'=').count();
    (encoded.len() / 4).saturating_mul(3).saturating_sub(padding)
}

/// The characters base64 gives `bytes` bytes: four for every three, rounded up, or `None` when that is more than a count can hold.
pub fn encoded_len(bytes: usize) -> Option<usize> {
    bytes.div_ceil(3).checked_mul(4)
}
