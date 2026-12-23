//! `cargo xtask stencils`: the pre-built stencil files and the stencil index, written by the generator `apps/diacraft-stencil-gen`.
//!
//! The generator runs through cargo, as xtask depends on no engine crate. It is built with no `CRAFT_FONTS_DIR`: text is then measured in the faces
//! every build holds, so the files do not depend on the machine's fonts. It is built with the dev profile, which writes the same bytes as a release
//! build and compiles several times faster.
//!
//! [`Mode`] says what each flag does. docs/development.md, "Files a command writes", says when to run it and how to resolve a merge conflict in the
//! index.

mod documents;
mod facts;
mod listing;
mod marker;
mod page;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const USAGE: &str = "usage: cargo xtask stencils [--write | --out <DIR> | --check]";
/// The generator's package.
const GENERATOR: &str = "diacraft-stencil-gen";
/// The end of a stencil file's name.
const SUFFIX: &str = ".diacraft-stencil";
/// The committed stencil index, from the repository root (`crates/engine/build.rs` packs it).
pub const INDEX: &str = "crates/engine/stencil-index";
/// The folder of a run that holds its index.
const RUN_INDEX: &str = "index";
/// What writes the index again.
const FIX: &str = "run `cargo xtask stencils` and commit crates/engine/stencil-index";

/// The most `.tsv` files [`index_files`] reads, and the most bytes of one (the largest file of the index is some tens of kilobytes).
const MAX_INDEX_FILES: usize = 4096;
const MAX_INDEX_TEXT: u64 = 8 * 1024 * 1024;
/// The longest name of a stencil file: what the browser's fetch takes (`apps/diacraft-web/src/stencils.rs`, `is_stencil_file`).
const MAX_FILE_NAME: usize = 128;

/// What the arguments ask for.
#[derive(Debug, PartialEq, Eq)]
pub enum Mode {
    /// Write the files. `--out DIR` names a folder: the files go into it and the index into its `index/`, and the committed index is left as it is.
    ///
    /// With no flag or `--write`, the files go into `<target>/stencils`, with a copy of the stencil files in `stencils/` of each profile folder that
    /// holds a built `diacraft`, where a development build looks for them. The committed index ([`INDEX`]), the stencil list of `docs/stencils.md`
    /// and the count lines (`documents`) become what the run wrote. The generator builds with a broken index too (`crates/engine/build.rs`), so this
    /// also resolves a merge conflict in it.
    Write(Option<PathBuf>),
    /// `--check`, a step of `ci`: two runs, each into a folder of its own, must give the same bytes. The committed index is then held to what they
    /// wrote: each stale stencil is named, and each file that the index does not give.
    Check,
}

/// One stencil file the index names: the `file` line of a stencil's `.tsv`, with the stencil's id and title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexFile {
    /// The stencil's id: the name of its `.tsv` without the extension.
    pub stencil: String,
    /// The stencil's title (`title=` of its `stencil` or `bundled` line), or its id where the line has none: what a message names.
    pub title: String,
    /// `<id>.<the first 16 hex digits of its SHA-256>.diacraft-stencil`.
    pub name: String,
    pub bytes: u64,
    /// 64 lower-case hexadecimal digits.
    pub sha256: String,
}

/// The mode the arguments name.
pub fn parse(args: &[&str]) -> Result<Mode, String> {
    match args {
        [] | ["--write"] => Ok(Mode::Write(None)),
        ["--out", dir] if !dir.is_empty() => Ok(Mode::Write(Some(PathBuf::from(dir)))),
        ["--check"] => Ok(Mode::Check),
        _ => Err(USAGE.into()),
    }
}

fn at(what: &str, path: &Path, e: std::io::Error) -> String {
    format!("{what} {}: {e}", path.display())
}

/// The folders directly under `dir`, sorted; none where `dir` is not there.
fn folders_in(dir: &Path) -> Result<Vec<PathBuf>, String> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| at("reading", dir, e))? {
        let path = entry.map_err(|e| at("reading", dir, e))?.path();
        if path.is_dir() {
            found.push(path);
        }
    }
    found.sort();
    Ok(found)
}

/// Whether `folder` holds a built `diacraft`.
fn holds_program(folder: &Path) -> bool {
    ["diacraft", "diacraft.exe"].iter().any(|name| folder.join(name).is_file())
}

/// The folders under `target` that hold a built `diacraft`: a profile's (`debug`, `release`) and a target triple's profile's, sorted.
pub fn profile_folders(target: &Path) -> Result<Vec<PathBuf>, String> {
    let mut found = Vec::new();
    for folder in folders_in(target)? {
        if holds_program(&folder) {
            found.push(folder);
        } else {
            found.extend(folders_in(&folder)?.into_iter().filter(|inner| holds_program(inner)));
        }
    }
    found.sort();
    Ok(found)
}

/// The names of the files of `dir`, sorted.
fn file_names(dir: &Path) -> Result<BTreeSet<String>, String> {
    let mut names = BTreeSet::new();
    for entry in fs::read_dir(dir).map_err(|e| at("reading", dir, e))? {
        let entry = entry.map_err(|e| at("reading", dir, e))?;
        if entry.file_type().map_err(|e| at("reading", &entry.path(), e))?.is_file() {
            names.insert(entry.file_name().to_string_lossy().into_owned());
        }
    }
    Ok(names)
}

/// Puts the stencil files of the folder `from` into `stencils/` of each of `folders`, and takes away the stencil files there that `from` does not hold.
pub fn install(from: &Path, folders: &[PathBuf]) -> Result<(), String> {
    let wanted: BTreeSet<String> = file_names(from)?.into_iter().filter(|name| name.ends_with(SUFFIX)).collect();
    for folder in folders {
        let into = folder.join("stencils");
        fs::create_dir_all(&into).map_err(|e| at("making the folder", &into, e))?;
        for name in file_names(&into)?.into_iter().filter(|name| name.ends_with(SUFFIX) && !wanted.contains(name)) {
            let path = into.join(name);
            fs::remove_file(&path).map_err(|e| at("removing", &path, e))?;
        }
        for name in &wanted {
            let path = into.join(name);
            fs::copy(from.join(name), &path).map_err(|e| at("copying to", &path, e))?;
        }
    }
    Ok(())
}

/// Fails, naming each, when a file is in one folder and not the other, or holds other bytes.
pub fn same_files(first: &Path, second: &Path) -> Result<(), String> {
    let (a, b) = (file_names(first)?, file_names(second)?);
    if a.is_empty() && b.is_empty() {
        return Err("neither run wrote a file".into());
    }
    let mut differ = Vec::new();
    for name in a.union(&b) {
        match (a.contains(name), b.contains(name)) {
            (true, true) => {
                let read = |dir: &Path| fs::read(dir.join(name)).map_err(|e| at("reading", &dir.join(name), e));
                if read(first)? != read(second)? {
                    differ.push(format!("{name}: other bytes"));
                }
            }
            (true, false) => differ.push(format!("{name}: only in the first run")),
            _ => differ.push(format!("{name}: only in the second run")),
        }
    }
    if differ.is_empty() { Ok(()) } else { Err(format!("two runs gave other files:\n{}", differ.join("\n"))) }
}

/// The names of the `.tsv` files of `dir`, sorted; none where `dir` is not there.
fn index_names(dir: &Path) -> Result<BTreeSet<String>, String> {
    if !dir.is_dir() {
        return Ok(BTreeSet::new());
    }
    Ok(file_names(dir)?.into_iter().filter(|name| name.ends_with(".tsv")).collect())
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| at("reading", path, e))
}

/// The stencil a file of the index is of, as a message names it.
fn named(file: &str) -> String {
    match file.strip_suffix(".tsv") {
        Some("_catalogue") => format!("the order of the stencils ({file})"),
        Some(id) => format!("stencil `{id}`"),
        None => file.to_owned(),
    }
}

/// Fails, naming each stencil, when the committed index `committed` is not the one a run wrote, `generated`.
pub fn check_index(generated: &Path, committed: &Path) -> Result<(), String> {
    let (wanted, held) = (index_names(generated)?, index_names(committed)?);
    if wanted.is_empty() {
        return Err("the run wrote no index".into());
    }
    let mut stale = Vec::new();
    for name in wanted.union(&held) {
        match (wanted.contains(name), held.contains(name)) {
            (true, true) => {
                if read(&generated.join(name))? != read(&committed.join(name))? {
                    stale.push(format!("{} is stale", named(name)));
                }
            }
            (true, false) => stale.push(format!("{} is not in the committed index", named(name))),
            _ => stale.push(format!("{} is committed, and the tables give no such file", named(name))),
        }
    }
    if stale.is_empty() {
        return Ok(());
    }
    Err(format!("the committed stencil index is not what the tables give:\n{}\nTo fix it, {FIX}.", stale.join("\n")))
}

/// Makes the index `committed` the one a run wrote, `generated`: each file that differs is written and each the run did not write is taken away. → how many files changed.
pub fn sync_index(generated: &Path, committed: &Path) -> Result<usize, String> {
    let wanted = index_names(generated)?;
    if wanted.is_empty() {
        return Err("the run wrote no index".into());
    }
    fs::create_dir_all(committed).map_err(|e| at("making the folder", committed, e))?;
    let mut changed = 0_usize;
    for name in index_names(committed)?.difference(&wanted) {
        let path = committed.join(name);
        fs::remove_file(&path).map_err(|e| at("removing", &path, e))?;
        changed += 1;
    }
    for name in &wanted {
        let bytes = read(&generated.join(name))?;
        let path = committed.join(name);
        if fs::read(&path).ok().as_ref() != Some(&bytes) {
            fs::write(&path, &bytes).map_err(|e| at("writing", &path, e))?;
            changed += 1;
        }
    }
    Ok(changed)
}

fn is_lower_hex(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Whether `name` is a stencil file's name as the generator makes it: `<id>.<16 lower-case hexadecimal digits>.diacraft-stencil`, of lower-case letters, digits, `.`, `-` and `_`, at most
/// 128 characters, not starting with a dot, and with no `..` (nothing that could leave a folder or name another site).
pub fn is_file_name(name: &str) -> bool {
    let plain = name.len() <= MAX_FILE_NAME
        && !name.starts_with('.')
        && !name.contains("..")
        && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'-' | b'_'));
    let shaped = name
        .strip_suffix(SUFFIX)
        .and_then(|stem| stem.rsplit_once('.'))
        .is_some_and(|(id, digits)| !id.is_empty() && digits.len() == 16 && is_lower_hex(digits));
    plain && shaped
}

/// The text of the file at `path`: a regular file, not a link, of at most [`MAX_INDEX_TEXT`] bytes of UTF-8.
fn index_text(path: &Path) -> Result<String, String> {
    let meta = fs::symlink_metadata(path).map_err(|e| at("reading", path, e))?;
    if !meta.is_file() || meta.len() > MAX_INDEX_TEXT {
        return Err(format!("{}: not a regular file of at most {MAX_INDEX_TEXT} bytes", path.display()));
    }
    String::from_utf8(read(path)?).map_err(|_| format!("{}: not UTF-8", path.display()))
}

/// The stencil files the index in `dir` names, sorted by name: each `file` line of its `.tsv` files (`file`, the name, the size, the SHA-256, divided by tabs). A line that is not of that
/// form, a name that is not the stencil's own (`<id>.<the first 16 digits of the SHA-256>.diacraft-stencil`, where `<id>` is the `.tsv`'s name), a stencil with two files, a name named
/// twice, a folder that is not there and an index that names no file are errors, in words. What is read is bounded: at most 4096 files of at most 8 MiB each.
pub fn index_files(dir: &Path) -> Result<Vec<IndexFile>, String> {
    if !dir.is_dir() {
        return Err(format!("there is no stencil index: {} is not a folder", dir.display()));
    }
    let names = index_names(dir)?;
    if names.len() > MAX_INDEX_FILES {
        return Err(format!("{}: more than {MAX_INDEX_FILES} files of the index", dir.display()));
    }
    let mut files: Vec<IndexFile> = Vec::new();
    for tsv in &names {
        let path = dir.join(tsv);
        let text = index_text(&path)?;
        let stencil = tsv.strip_suffix(".tsv").unwrap_or(tsv);
        let mut title = stencil.to_owned();
        let mut found: Option<IndexFile> = None;
        for (n, line) in text.lines().enumerate() {
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.first() {
                // A stencil's line, or a bundled clip art file's: the title is on either.
                Some(&"stencil" | &"bundled") => {
                    if let Some(said) = fields.iter().find_map(|field| field.strip_prefix("title=")) {
                        title = said.to_owned();
                    }
                }
                Some(&"file") => {
                    let bad = || {
                        format!("{}: line {}: a `file` line is `file`, the name, the size and the SHA-256, divided by tabs", path.display(), n + 1)
                    };
                    let [_, name, bytes, sha256] = fields.as_slice() else { return Err(bad()) };
                    let bytes: u64 = if bytes.bytes().all(|b| b.is_ascii_digit()) { bytes.parse().map_err(|_| bad())? } else { return Err(bad()) };
                    if sha256.len() != 64 || !is_lower_hex(sha256) || bytes == 0 {
                        return Err(bad());
                    }
                    let own = format!("{stencil}.{}{SUFFIX}", sha256.get(..16).unwrap_or(sha256));
                    if !is_file_name(name) || *name != own {
                        return Err(format!(
                            "{}: line {}: the file `{name}` is not named `{own}`, as the generator names the file of `{stencil}`",
                            path.display(),
                            n + 1
                        ));
                    }
                    if found.is_some() {
                        return Err(format!("{}: line {}: a second file of `{stencil}`: a stencil has one", path.display(), n + 1));
                    }
                    found = Some(IndexFile {
                        stencil: stencil.to_owned(),
                        title: String::new(),
                        name: (*name).to_owned(),
                        bytes,
                        sha256: (*sha256).to_owned(),
                    });
                }
                _ => {}
            }
        }
        if let Some(mut file) = found {
            file.title = title;
            files.push(file);
        }
    }
    if files.is_empty() {
        return Err(format!("the stencil index in {} names no file", dir.display()));
    }
    files.sort_by(|a, b| a.name.cmp(&b.name));
    if let Some(pair) = files.windows(2).find(|pair| pair.first().map(|f| &f.name) == pair.get(1).map(|f| &f.name)) {
        let name = pair.first().map_or("", |f| f.name.as_str());
        return Err(format!("the stencil index in {} names `{name}` twice", dir.display()));
    }
    Ok(files)
}

/// The workspace's target folder, as cargo says it (`CARGO_TARGET_DIR` and the configuration count).
pub fn target_folder() -> Result<PathBuf, String> {
    crate::metadata()?.get("target_directory").and_then(|t| t.as_str()).map(PathBuf::from).ok_or_else(|| "cargo names no target folder".into())
}

/// Runs the generator, which writes the stencil files, their index and the list of its builders' modules into `dir` (`cargo xtask site --web` runs it too, for the app's `stencils/`).
pub fn generate(dir: &Path) -> Result<(), String> {
    let mut command = crate::cargo();
    command.args(["run", "--locked", "-p", GENERATOR, "--", "--out"]).arg(dir).env_remove("CRAFT_FONTS_DIR");
    crate::run(command, &format!("cargo run -p {GENERATOR} -- --out {}", dir.display()))
}

pub fn run(args: &[&str]) -> Result<(), String> {
    match parse(args)? {
        Mode::Write(Some(dir)) => {
            // The generator runs in the workspace's folder, so a folder named from another one is made whole first.
            let dir = std::path::absolute(&dir).map_err(|e| at("naming", &dir, e))?;
            generate(&dir)
        }
        Mode::Write(None) => {
            let target = target_folder()?;
            let dir = target.join("stencils");
            generate(&dir)?;
            let changed = sync_index(&dir.join(RUN_INDEX), &crate::root().join(INDEX))?;
            println!("stencils: {changed} files of {INDEX} changed");
            for file in documents::write(&crate::root(), &dir, documents::Floors::REPOSITORY)? {
                println!("stencils: wrote {file}");
            }
            let folders = profile_folders(&target)?;
            install(&dir, &folders)?;
            for folder in folders {
                println!("stencils: copied into {}", folder.join("stencils").display());
            }
            Ok(())
        }
        Mode::Check => {
            let scratch = target_folder()?.join("stencils-check");
            let clear = || if scratch.exists() { fs::remove_dir_all(&scratch).map_err(|e| at("removing", &scratch, e)) } else { Ok(()) };
            clear()?;
            let (first, second) = (scratch.join("first"), scratch.join("second"));
            generate(&first)?;
            generate(&second)?;
            same_files(&first, &second)?;
            same_files(&first.join(RUN_INDEX), &second.join(RUN_INDEX))?;
            check_index(&first.join(RUN_INDEX), &crate::root().join(INDEX))?;
            documents::check(&crate::root(), &first, documents::Floors::REPOSITORY)?;
            println!(
                "stencils: two runs gave the same {} files, the committed index is what they wrote, and the pages say its counts",
                file_names(&first)?.len()
            );
            clear()
        }
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/generators/stencils/tests.rs"]
mod tests;
