//! The folder the generator writes: each file under the name `<stencil id>.<first 16 hex digits of its SHA-256>.diacraft-stencil` (the naming), and the
//! table of the files, [`TABLE_NAME`].
//!
//! A run takes away the files an earlier run left of the stencils it writes, and no other file: only a file whose name is exactly a name this makes. The stencil index is
//! written into a folder of its own, [`INDEX_FOLDER`], whose `.tsv` files are all the run's.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use diacraft_engine::stencil::index::write::{FileFacts, file_name, order_name};
use sha2::{Digest, Sha256};

/// The table of the files: a header, then `id`, file name, size in bytes and SHA-256 of each file, in the order of the catalogue, divided by tabs.
pub const TABLE_NAME: &str = "files.tsv";

/// The folder of the stencil index inside the folder of a run.
pub const INDEX_FOLDER: &str = "index";

/// The end of a stencil file's name.
const SUFFIX: &str = ".diacraft-stencil";
/// How many hex digits of a file's SHA-256 its name holds.
const NAMED_DIGITS: usize = 16;

/// The list of the builders' modules: the file beside the stencil files that names, one to a line, each module of `diacraft_engine::stencil` that compiles only with the
/// feature `stencil-tables`. `cargo xtask site --web` reads it and refuses a web module whose `name` section holds a function of one of them: a shipped program would then hold the tables and
/// the code that builds masters from them, which it must leave out.
pub const BUILDERS_NAME: &str = "builders.txt";

/// The modules of `diacraft_engine::stencil` that compile only with `stencil-tables`, sorted, each as its path below `stencil` (`files`, `store::files`): the families' tables and builders, and
/// the code that makes the files. A test holds this list to the `#[cfg(feature = "stencil-tables")]` module lines of `crates/engine/src/stencil.rs` and of every source below
/// `stencil/`, so a module that moves takes its entry along and a new one cannot be left out.
pub const BUILDER_MODULES: [&str; 61] = [
    "catalogue::index::write",
    "catalogue::keywords",
    "families::drawn::arrows",
    "families::drawn::bpmn",
    "families::drawn::c4",
    "families::drawn::chen",
    "families::drawn::cloud",
    "families::drawn::computers",
    "families::drawn::crows_foot",
    "families::drawn::decorative",
    "families::drawn::embellishments",
    "families::drawn::family_galleries",
    "families::drawn::family_garden",
    "families::drawn::family_residential",
    "families::drawn::family_workflow",
    "families::drawn::gane_sarson",
    "families::drawn::network",
    "families::drawn::uml::uml_activity",
    "families::drawn::uml::uml_class",
    "families::drawn::uml::uml_component",
    "families::drawn::uml::uml_sequence",
    "families::drawn::uml::uml_state",
    "families::drawn::uml::uml_usecase",
    "families::tables::family_business_org",
    "families::tables::family_business_process",
    "families::tables::family_business_visual",
    "families::tables::family_cloud",
    "families::tables::family_drawing_aids",
    "families::tables::family_engineering_electrical",
    "families::tables::family_engineering_process",
    "families::tables::family_extras",
    "families::tables::family_flowchart::arrow_figures",
    "families::tables::family_flowchart::draw",
    "families::tables::family_flowchart::groups",
    "families::tables::family_flowchart::idef0_figures",
    "families::tables::family_flowchart::looks",
    "families::tables::family_flowchart::misc_figures",
    "families::tables::family_flowchart::pin_figures",
    "families::tables::family_flowchart::sdl_figures",
    "families::tables::family_flowchart::step_figures",
    "families::tables::family_flowchart::tables",
    "families::tables::family_general::blocks",
    "families::tables::family_general::blocks_perspective",
    "families::tables::family_general::blocks_raised",
    "families::tables::family_general::graph_math",
    "families::tables::family_general::venn",
    "families::tables::family_icons",
    "families::tables::family_infographics",
    "families::tables::family_kubernetes",
    "families::tables::family_maps_building",
    "families::tables::family_maps_services",
    "families::tables::family_maps_site",
    "families::tables::family_network",
    "families::tables::family_schedule",
    "families::tables::family_software_icons",
    "families::tables::family_software_notation",
    "families::tables::family_software_systems",
    "families::tables::family_wireframe",
    "icon_data",
    "store::files",
    "store::own_frames",
];

/// What a run wrote.
#[derive(Debug)]
pub struct Written {
    pub files: usize,
    /// The bytes of the stencil files, the table not counted.
    pub bytes: u64,
    /// What each stencil's file is, by the stencil's id.
    pub facts: HashMap<String, FileFacts>,
}

/// The SHA-256 of `bytes`, in lower-case hexadecimal.
fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// The name of the file of the stencil `id` whose digest is `digest`.
fn named(id: &str, digest: &str) -> String {
    format!("{id}.{}{SUFFIX}", digest.get(..NAMED_DIGITS).unwrap_or(digest))
}

/// The stencil a name this module makes is of: `None` for any other name.
fn stencil_of(name: &str) -> Option<&str> {
    let (id, digits) = name.strip_suffix(SUFFIX)?.rsplit_once('.')?;
    (digits.len() == NAMED_DIGITS && digits.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))).then_some(id)
}

/// Writes into `dir` the file of each stencil of `ids`, made by `build`, and the table, and takes away the files of the same stencils that an earlier run left.
pub fn write_into(dir: &Path, ids: &[&str], mut build: impl FnMut(&str) -> Result<Vec<u8>, String>) -> Result<Written, String> {
    let at = |what: &str, path: &Path, e: std::io::Error| format!("{what} {}: {e}", path.display());
    fs::create_dir_all(dir).map_err(|e| at("making the folder", dir, e))?;
    let mut table = String::from("id\tfile\tbytes\tsha256\n");
    let mut written = Written { files: 0, bytes: 0, facts: HashMap::new() };
    let mut names: HashMap<&str, String> = HashMap::new();
    for id in ids {
        let bytes = build(id)?;
        let digest = digest(&bytes);
        let name = named(id, &digest);
        let path = dir.join(&name);
        diacraft_engine::prefs::written(craft_atomic::atomic_write(&path, &bytes)).map_err(|e| at("writing", &path, e))?;
        table.push_str(&format!("{id}\t{name}\t{}\t{digest}\n", bytes.len()));
        written.files = written.files.saturating_add(1);
        let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        written.bytes = written.bytes.saturating_add(size);
        written.facts.insert((*id).to_owned(), FileFacts { name: name.clone(), bytes: size, sha256: digest });
        names.insert(id, name);
    }
    let now: HashSet<&str> = names.values().map(String::as_str).collect();
    for entry in fs::read_dir(dir).map_err(|e| at("reading the folder", dir, e))? {
        let entry = entry.map_err(|e| at("reading the folder", dir, e))?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let ours = stencil_of(name).is_some_and(|id| names.contains_key(id));
        if ours && !now.contains(name) && entry.file_type().is_ok_and(|kind| kind.is_file()) {
            let path = entry.path();
            fs::remove_file(&path).map_err(|e| at("removing", &path, e))?;
        }
    }
    let path = dir.join(TABLE_NAME);
    diacraft_engine::prefs::written(craft_atomic::atomic_write(&path, table.as_bytes())).map_err(|e| at("writing", &path, e))?;
    Ok(written)
}

/// The text of [`BUILDERS_NAME`]: a comment line, then the path of each module of [`BUILDER_MODULES`] (`diacraft_engine::stencil::families::drawn::arrows`), one to a line.
pub fn builders_text() -> String {
    let mut text =
        String::from("# The modules whose code a shipped program leaves out (written by diacraft-stencil-gen; read by cargo xtask site --web).\n");
    for module in BUILDER_MODULES {
        text.push_str(&format!("diacraft_engine::stencil::{module}\n"));
    }
    text
}

/// Writes [`builders_text`] into `dir` as [`BUILDERS_NAME`].
pub fn write_builders(dir: &Path) -> Result<(), String> {
    let path = dir.join(BUILDERS_NAME);
    diacraft_engine::prefs::written(craft_atomic::atomic_write(&path, builders_text().as_bytes()))
        .map_err(|e| format!("writing {}: {e}", path.display()))
}

/// Writes into `dir` the index file of each stencil of `ids`, whose text `text` gives, and the file that orders them, `order`; and takes away every other `.tsv` file of the folder.
pub fn write_index(dir: &Path, ids: &[&str], order: &str, text: impl Fn(&str) -> Result<String, String>) -> Result<(), String> {
    let at = |what: &str, path: &Path, e: std::io::Error| format!("{what} {}: {e}", path.display());
    fs::create_dir_all(dir).map_err(|e| at("making the folder", dir, e))?;
    let mut names: HashSet<String> = HashSet::new();
    for id in ids {
        let path = dir.join(file_name(id));
        diacraft_engine::prefs::written(craft_atomic::atomic_write(&path, text(id)?.as_bytes())).map_err(|e| at("writing", &path, e))?;
        names.insert(file_name(id));
    }
    let path = dir.join(order_name());
    diacraft_engine::prefs::written(craft_atomic::atomic_write(&path, order.as_bytes())).map_err(|e| at("writing", &path, e))?;
    names.insert(order_name().to_owned());
    for entry in fs::read_dir(dir).map_err(|e| at("reading the folder", dir, e))? {
        let entry = entry.map_err(|e| at("reading the folder", dir, e))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".tsv") && !names.contains(&name) && entry.file_type().is_ok_and(|kind| kind.is_file()) {
            let path = entry.path();
            fs::remove_file(&path).map_err(|e| at("removing", &path, e))?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft-stencil-gen/src/output/tests.rs"]
mod tests;
