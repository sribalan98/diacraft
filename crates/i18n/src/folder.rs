//! Reading a person's folder of catalogs, to see a correction before it is built in.

use std::fs::File;
use std::io::Read as _;
use std::path::Path;

use crate::active::install;
use crate::caps::cap_catalog;
use crate::catalogs::Catalogs;
use crate::limits::{MAX_CATALOG_BYTES, MAX_LOCALES};

/// The file a language's catalog is in, inside the language's folder.
const CATALOG_FILE: &str = "diacraft.tsv";

/// Reads `dir`, which holds a folder for each language with a `diacraft.tsv` in it (`de/diacraft.tsv`), and looks texts up in the built-in catalogs with those rows over them,
/// from now on. English is shown until the window says another language. It returns what was wrong, in words for the log: a folder that cannot be read, a catalog past
/// [`MAX_CATALOG_BYTES`] (never read whole), a row left out, a language this program does not offer. None of it stops anything: a catalog that is not used leaves the built-in
/// one as it was. At most [`MAX_LOCALES`] folders are looked at. It is how a person sees a correction before it is built in.
pub fn use_folder(dir: &Path) -> Vec<String> {
    let mut problems = Vec::new();
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) => return vec![format!("the folder {} cannot be read: {e}", dir.display())],
    };
    let mut found = Vec::new();
    for entry in entries.flatten().take(MAX_LOCALES) {
        let Some(code) = entry.file_name().to_str().map(str::to_ascii_lowercase) else {
            problems.push("a folder whose name is not text is left out".to_owned());
            continue;
        };
        let path = entry.path().join(CATALOG_FILE);
        if !path.is_file() {
            continue;
        }
        match read_catalog(&path) {
            Ok(text) => {
                let (text, left_out) = cap_catalog(&text);
                problems.extend(left_out.into_iter().map(|p| format!("{code}: {p}")));
                found.push((code, text));
            }
            Err(problem) => problems.push(format!("{code}: {problem}")),
        }
    }
    found.sort();
    let (catalogs, more) = Catalogs::overlaid(&found);
    problems.extend(more);
    install(catalogs);
    problems
}

/// The text of a catalog file, read no further than [`MAX_CATALOG_BYTES`] and one byte: a file past it is refused without being read whole.
fn read_catalog(path: &Path) -> Result<String, String> {
    let file = File::open(path).map_err(|e| format!("cannot be opened: {e}"))?;
    let mut text = String::new();
    file.take(MAX_CATALOG_BYTES as u64 + 1).read_to_string(&mut text).map_err(|e| format!("cannot be read as text: {e}"))?;
    if text.len() > MAX_CATALOG_BYTES {
        return Err(format!("the catalog is past the {MAX_CATALOG_BYTES} bytes a catalog may have; it is not used"));
    }
    Ok(text)
}
