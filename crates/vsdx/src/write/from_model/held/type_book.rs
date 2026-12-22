//! The rows of the content types: what each part is typed by.

use std::collections::{HashMap, HashSet};

/// The rows of the content types: what each part is typed by.
#[derive(Default)]
pub(in crate::write) struct TypeBook {
    /// The `Default` rows: the two every package has, the held rows, and those the writer chose.
    pub defaults: Vec<(String, String)>,
    /// The `Default`s the writer chose and the type of each, by extension in lower case.
    chosen: HashMap<String, String>,
    /// The extensions of the `Default` rows the model holds: a part of such an extension is typed by an `Override`.
    pub(super) held_defaults: HashSet<String>,
    pub overrides: Vec<(String, String)>,
    /// The thumbnails an edited save leaves out, whose `Default` rows stay.
    pub thumbnails: Vec<(String, String)>,
}

impl TypeBook {
    /// How a part named `name` of type `ct` is typed: a `Default` of its extension (a row is made once), or an `Override` (`emit` says whether it is written: a part left out has no row of its own).
    pub(super) fn part(&mut self, name: &str, ct: &str, emit: bool) {
        crate::work::model_type();
        let ct = if ct.is_empty() { crate::write::CT_OCTET } else { ct };
        let extension = extension_of(name);
        let by_default = match &extension {
            Some(ext) => self.by_default(ext, ct),
            None => false,
        };
        if !by_default && emit {
            self.overrides.push((name.to_owned(), ct.to_owned()));
        }
    }

    /// Whether the extension's `Default` gives `ct` (made if the writer chooses one): the two standard ones, a type that is no XML (a picture, a `.bin`, a signature origin) when no held `Default` of the
    /// extension says that every part had an `Override`.
    fn by_default(&mut self, ext: &str, ct: &str) -> bool {
        if self.held_defaults.contains(ext) {
            return false;
        }
        if let Some((_, existing)) = self.defaults.iter().find(|(e, _)| e.eq_ignore_ascii_case(ext) && (ext == "rels" || ext == "xml")) {
            return existing.eq_ignore_ascii_case(ct);
        }
        if let Some(existing) = self.chosen.get(ext) {
            return existing.eq_ignore_ascii_case(ct);
        }
        let lower = ct.to_ascii_lowercase();
        // The format's own parts and the property parts are XML and typed by an `Override`; a signature of a macro project is too.
        let xml = lower.ends_with("xml") || lower.starts_with("application/vnd.ms-office.vbaprojectsignature");
        if xml {
            return false;
        }
        self.chosen.insert(ext.to_owned(), ct.to_owned());
        self.defaults.push((ext.to_owned(), ct.to_owned()));
        true
    }
}

/// The extension a part is typed by: the text after the last dot of its last segment, in lower case.
fn extension_of(name: &str) -> Option<String> {
    let last = name.rsplit('/').next()?;
    let (_, extension) = last.rsplit_once('.')?;
    (!extension.is_empty()).then(|| extension.to_ascii_lowercase())
}
