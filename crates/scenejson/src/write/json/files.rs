//! The pictures of a scene, each distinct one once, within what the reader takes of one and of all of them.

use std::collections::HashMap;

use diacraft_doc::splitmix64;

use super::File;
use crate::Limits;
use crate::write::{Picture, WriteError};

/// The pictures of a scene, each distinct one once, within what the reader takes of one and of all of them.
pub(in crate::write) struct Files {
    pub(super) entries: Vec<File>,
    by_bytes: HashMap<Vec<u8>, usize>,
    /// The most bytes of one picture, of all of them, and of their texts together.
    caps: [usize; 3],
    bytes: usize,
    texts: usize,
}

impl Files {
    pub(in crate::write) fn new(limits: &Limits) -> Files {
        // The text of the pictures leaves room for the elements beside them.
        let text = limits.max_file_bytes.min(64 << 20) / 4 * 3;
        Files {
            entries: Vec::new(),
            by_bytes: HashMap::new(),
            caps: [limits.max_image_bytes.min(16 << 20), limits.max_media_bytes.min(64 << 20), text],
            bytes: 0,
            texts: 0,
        }
    }
    /// The `fileId` of the picture at `at`.
    pub(in crate::write) fn id(&self, at: usize) -> Option<String> {
        self.entries.get(at).map(|file| file.id.clone())
    }
    /// The place of the picture, which is now among the files; `None` for one that has no room there.
    pub(in crate::write) fn add(&mut self, picture: &Picture<'_>) -> Result<Option<usize>, WriteError> {
        if let Some(at) = self.by_bytes.get(picture.bytes) {
            return Ok(Some(*at));
        }
        let [one, all, texts] = self.caps;
        let size = picture.bytes.len();
        let text = size.div_ceil(3).saturating_mul(4).saturating_add(64);
        if size > one || self.bytes.saturating_add(size) > all || self.texts.saturating_add(text) > texts {
            return Ok(None);
        }
        let mut url = String::new();
        url.try_reserve(text).map_err(|_| WriteError::memory())?;
        url.push_str("data:");
        url.push_str(picture.mime);
        url.push_str(";base64,");
        base64::Engine::encode_string(&base64::engine::general_purpose::STANDARD, picture.bytes, &mut url);
        (self.bytes, self.texts) = (self.bytes + size, self.texts + text);
        let id = self.new_id(picture.bytes);
        let at = self.entries.len();
        self.by_bytes.insert(picture.bytes.to_vec(), at);
        self.entries.push(File { id, mime: picture.mime, url });
        Ok(Some(at))
    }
    /// 40 hexadecimal digits that only these bytes have in this file, and the same at every save.
    fn new_id(&self, bytes: &[u8]) -> String {
        let mut sum = bytes.chunks(8).fold(bytes.len() as u64, |sum, chunk| {
            splitmix64(chunk.iter().fold(sum.rotate_left(1), |n, byte| n.wrapping_shl(8) ^ n.wrapping_shr(56) ^ u64::from(*byte)))
        });
        loop {
            let mut id = String::with_capacity(48);
            for _ in 0..3 {
                sum = splitmix64(sum);
                id.push_str(&format!("{sum:016x}"));
            }
            id.truncate(40);
            if !self.entries.iter().any(|file| file.id == id) {
                return id;
            }
        }
    }
}
