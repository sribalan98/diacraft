//! `cargo xtask icons`: the offline importer of icon files into the data the engine builds its icon masters from.
//!
//! Each folder of `assets/icons/` holds a pinned list: one release of the set, its commit and a SHA-256 of every file. The importer reads nothing
//! else and never touches a network. It reads every file, checks every digest and reads every icon before it writes anything, so a fault stops the
//! whole import and leaves the last output as it was. The same inputs give the same bytes, whatever the machine, so `--check` can say that the
//! committed output is not those bytes.
//!
//! An outline set is read by [`svg`] and a filled set by [`filled`]. docs/architecture.md, "Icons", says what is made and what is refused.

pub mod filled;
pub mod svg;

use std::fmt::Write as _;
use std::io::{Read as _, Write as _};
use std::path::{Component, Path, PathBuf};

use sha2::{Digest as _, Sha256};

/// Where the pinned lists are, under the root.
const SETS: &str = "assets/icons";
/// The list's file name in a set's folder.
const MANIFEST: &str = "manifest.toml";
/// The folder of a set that holds its icon files.
const ICONS: &str = "outline";
/// The most bytes of a list.
const MAX_MANIFEST_BYTES: usize = 512 * 1024;
/// The most bytes of a licence text.
const MAX_LICENSE_BYTES: usize = 64 * 1024;
/// The most sets, and the most icons of one set.
const MAX_SETS: usize = 8;
pub const MAX_ICONS: usize = 2_048;
/// The most bytes of one output file.
const MAX_OUTPUT_BYTES: usize = 32 * 1024 * 1024;
/// The largest side of a master, in inches.
const MAX_SIZE: f64 = 100.0;

/// The folders of a filled set: the labelled forms, and the unlabelled ones.
const LABELED: &str = "labeled";
const UNLABELED: &str = "unlabeled";

/// How a set's icons are drawn, and so which reader reads them.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Style {
    /// Stroked outlines of one weight, in `outline/` ([`svg`]), such as Tabler Icons: an `IconDef` for each file.
    Outline,
    /// Filled and stroked shapes of a few colours, and labels, in `labeled/` and `unlabeled/` ([`filled`]), such as the Kubernetes icon set: a
    /// `FilledIcon` for each icon, with its labelled form and, where the list names one, its unlabelled form.
    Filled,
}

/// What a list says of its set.
struct Set {
    style: Style,
    id: String,
    name: String,
    release: String,
    commit: String,
    repository: String,
    license: String,
    license_file: String,
    license_sha256: String,
    output: String,
    constant: String,
    size: f64,
    /// The ids written again to `examples_output`, in the list's order, and the name of their slice there.
    examples: Vec<String>,
    examples_output: Option<String>,
    examples_constant: Option<String>,
    /// A filled set's paints, from the bottom one up, and the colours drawn as another.
    paints: filled::Paints,
    /// A filled set's trademark line, written in a comment at the top of its output.
    trademark: Option<String>,
}

/// What a list says of one icon.
struct Entry {
    id: String,
    name: String,
    file: String,
    sha256: String,
    /// A filled set's unlabelled form of the icon, where the list names one: its file and SHA-256.
    unlabeled: Option<(String, String)>,
}

impl Style {
    /// The folders of a set's icon files.
    fn folders(self) -> &'static [&'static str] {
        match self {
            Style::Outline => &[ICONS],
            Style::Filled => &[LABELED, UNLABELED],
        }
    }
}

/// `cargo xtask icons [--check] [--root DIR]`.
pub fn run(root: &Path, args: &[&str]) -> Result<(), String> {
    const USAGE: &str = "usage: cargo xtask icons [--check] [--root DIR]";
    let mut check = false;
    let mut root = root.to_path_buf();
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match *arg {
            "--check" => check = true,
            "--root" => root = PathBuf::from(rest.next().ok_or(USAGE)?),
            _ => return Err(USAGE.to_owned()),
        }
    }
    // Everything is made first, and only then is anything written.
    let made = import_all(&root)?;
    for (output, text, count) in &made {
        let path = root.join(output);
        let current = read_file(&root, output.as_str(), MAX_OUTPUT_BYTES).ok();
        if current.as_deref() == Some(text.as_bytes()) {
            println!("icons: {output} is up to date ({count} icons)");
        } else if check {
            return Err(format!("{output} is out of date: run `cargo xtask icons`"));
        } else {
            replace(&path, text.as_bytes())?;
            println!("icons: wrote {count} icons to {output}");
        }
    }
    Ok(())
}

/// Writes `bytes` to `path` by way of a temporary file beside it, so that the file is the old one or the new one.
fn replace(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let say = |e: std::io::Error| format!("{}: {e}", path.display());
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(say)?;
    }
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(format!(".tmp-{}", std::process::id()));
    let temporary = PathBuf::from(temporary);
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)
        .map_err(|e| format!("{}: the temporary output: {e}", temporary.display()))?;
    if let Err(e) = file.write_all(bytes) {
        drop(file);
        // The temporary file is only litter when it cannot be written whole.
        let _ = std::fs::remove_file(&temporary);
        return Err(format!("{}: {e}", temporary.display()));
    }
    drop(file);
    std::fs::rename(&temporary, path).map_err(|e| {
        // The temporary file is only litter when the rename fails.
        let _ = std::fs::remove_file(&temporary);
        say(e)
    })
}

/// Every set of `root` read and turned into its output: `(output, text, icons)`.
fn import_all(root: &Path) -> Result<Vec<(String, String, usize)>, String> {
    let sets = folder_names(&root.join(SETS), MAX_SETS).map_err(|e| format!("{SETS}: {e}"))?;
    let mut made: Vec<(String, String, usize)> = Vec::new();
    for set in sets {
        // The folder's name goes into the generated file's first line, so it is a plain word.
        if !is_slug(&set) {
            return Err(format!("{SETS}: the set folder `{}` must be named in lower case letters, digits and hyphens", set.escape_debug()));
        }
        let at = format!("{SETS}/{set}");
        for (output, text, count) in import_set(root, &at).map_err(|e| format!("{at}: {e}"))? {
            if made.iter().any(|(other, _, _)| normalised(other) == normalised(&output)) {
                return Err(format!("{at}: another set writes `{output}` too"));
            }
            made.push((output, text, count));
        }
    }
    if made.is_empty() {
        return Err(format!("{SETS} holds no list of icons"));
    }
    Ok(made)
}

/// The folders of `folder`, by name, in order.
fn folder_names(folder: &Path, most: usize) -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    let mut entries = 0usize;
    for entry in std::fs::read_dir(folder).map_err(|e| e.to_string())? {
        entries += 1;
        if entries > most {
            return Err(format!("too many sets: at most {most}"));
        }
        let entry = entry.map_err(|e| e.to_string())?;
        if entry.file_type().map_err(|e| e.to_string())?.is_dir() {
            names.push(entry.file_name().into_string().map_err(|_| "a folder name is not UTF-8".to_owned())?);
        }
    }
    names.sort();
    Ok(names)
}

/// The bytes of the regular file `root/rel`, at most `most` of them. A link is refused at every step of the path inside the root: a list names files, not where they lead.
fn read_file(root: &Path, rel: &str, most: usize) -> Result<Vec<u8>, String> {
    let mut path = root.to_path_buf();
    for part in Path::new(rel).components() {
        let Component::Normal(part) = part else {
            return Err(format!("{rel} is not a plain path inside the root"));
        };
        path.push(part);
        let meta = std::fs::symlink_metadata(&path).map_err(|e| format!("{rel}: {e}"))?;
        if meta.file_type().is_symlink() {
            return Err(format!("{rel} is a link, and a list names files, not where they lead"));
        }
    }
    let meta = std::fs::symlink_metadata(&path).map_err(|e| format!("{rel}: {e}"))?;
    if !meta.is_file() {
        return Err(format!("{rel} is not a plain file"));
    }
    let file = std::fs::File::open(&path).map_err(|e| format!("{rel}: {e}"))?;
    let limit = u64::try_from(most).unwrap_or(u64::MAX);
    let mut bytes = Vec::new();
    file.take(limit.saturating_add(1)).read_to_end(&mut bytes).map_err(|e| format!("{rel}: {e}"))?;
    if bytes.len() > most {
        return Err(format!("{rel} is too large (at most {most} bytes)"));
    }
    Ok(bytes)
}

/// The SHA-256 of `bytes` in lower-case hexadecimal.
fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().fold(String::with_capacity(64), |mut out, b| {
        // Writing to a `String` cannot fail.
        let _ = write!(out, "{b:02x}");
        out
    })
}

fn expect_digest(rel: &str, bytes: &[u8], listed: &str) -> Result<(), String> {
    let found = digest(bytes);
    if found == listed { Ok(()) } else { Err(format!("the sha256 of {rel} is {found}, and the list says {listed}")) }
}

/// The text of the key `key` of a table: there, non-empty, printable and short.
fn text<'a>(table: &'a toml::Table, key: &str) -> Result<&'a str, String> {
    let value = table.get(key).and_then(toml::Value::as_str).ok_or_else(|| format!("`{key}` is missing or is not text"))?;
    let plain = |c: char| !c.is_control() && c != '"' && c != '\\';
    if value.is_empty() || value.len() > 200 || !value.chars().all(plain) {
        return Err(format!("`{key}` is not a short plain text"));
    }
    Ok(value)
}

/// Fails on a key of `table` that is not one of `keys`.
fn only_keys(table: &toml::Table, keys: &[&str]) -> Result<(), String> {
    match table.keys().find(|k| !keys.contains(&k.as_str())) {
        Some(unknown) => Err(format!("the list has an unknown key `{unknown}`")),
        None => Ok(()),
    }
}

/// Whether `s` is `1..=most` characters, each one of `allowed`.
fn made_of(s: &str, most: usize, allowed: impl Fn(u8) -> bool) -> bool {
    !s.is_empty() && s.len() <= most && s.bytes().all(allowed)
}

fn is_digest(s: &str) -> bool {
    s.len() == 64 && made_of(s, 64, |b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn is_slug(s: &str) -> bool {
    made_of(s, 64, |b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// A path of the list that stays inside the root and names a Rust file in a crate, or in a crate's tests under `integration-tests/`.
fn is_output(path: &str) -> bool {
    let inside = Path::new(path).components().all(|c| matches!(c, Component::Normal(_)));
    inside && path.strip_prefix("integration-tests/").unwrap_or(path).starts_with("crates/") && path.ends_with(".rs")
}

/// The parts of a path, so that two spellings of one path (`crates//a.rs` and `crates/a.rs`) are the same path.
fn normalised(path: &str) -> Vec<String> {
    Path::new(path)
        .components()
        .filter_map(|c| match c {
            Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect()
}

fn read_set(table: &toml::Table) -> Result<Set, String> {
    only_keys(
        table,
        &[
            "id",
            "name",
            "style",
            "repository",
            "release",
            "commit",
            "license",
            "license_file",
            "license_sha256",
            "output",
            "constant",
            "size_in",
            "examples",
            "examples_output",
            "examples_constant",
            "paints",
            "alike",
            "trademark",
        ],
    )?;
    let owned = |key: &str| text(table, key).map(str::to_owned);
    let style = text(table, "style")?;
    let set = Set {
        style: if style == "filled" { Style::Filled } else { Style::Outline },
        id: owned("id")?,
        name: owned("name")?,
        release: owned("release")?,
        commit: owned("commit")?,
        repository: owned("repository")?,
        license: owned("license")?,
        license_file: owned("license_file")?,
        license_sha256: owned("license_sha256")?,
        output: owned("output")?,
        constant: owned("constant")?,
        size: table.get("size_in").and_then(toml::Value::as_float).ok_or("`size_in` is missing or is not a number with a point")?,
        examples: examples(table)?,
        examples_output: table.get("examples_output").map(|_| owned("examples_output")).transpose()?,
        examples_constant: table.get("examples_constant").map(|_| owned("examples_constant")).transpose()?,
        paints: paints(table, if style == "filled" { Style::Filled } else { Style::Outline })?,
        trademark: table.get("trademark").map(|_| owned("trademark")).transpose()?,
    };
    set_problems(&set, style)?;
    Ok(set)
}

fn set_problems(set: &Set, style: &str) -> Result<(), String> {
    let constant_name =
        |c: &str| made_of(c, 64, |b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_') && c.starts_with(|c: char| c.is_ascii_uppercase());
    let examples_given = !set.examples.is_empty() || set.examples_output.is_some() || set.examples_constant.is_some();
    let licensed = match set.style {
        Style::Outline => set.license == "MIT" || set.license == "ISC",
        Style::Filled => ["MIT", "ISC", "Apache-2.0"].contains(&set.license.as_str()),
    };
    let problems = [
        (!matches!(style, "outline" | "filled"), "`style` must be `outline` or `filled`: the importer reads outline icons and filled ones"),
        (!is_slug(&set.id), "`id` must be lower case letters, digits and hyphens"),
        (!made_of(&set.commit, 40, |b| b.is_ascii_hexdigit()) || set.commit.len() != 40, "`commit` must be a full commit hash"),
        (!licensed && set.style == Style::Outline, "`license` must be MIT or ISC, the licences the rules of the icon sets allow"),
        (!licensed, "`license` must be MIT, ISC or Apache-2.0, the licences the rules of the icon sets allow"),
        (set.style == Style::Filled && set.examples_output.is_some(), "a filled set has no `examples`"),
        (set.style == Style::Outline && set.trademark.is_some(), "an outline set has no `trademark`"),
        (
            !made_of(&set.license_file, 64, |b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-') || set.license_file.starts_with('.'),
            "`license_file` must be a file name",
        ),
        (!is_digest(&set.license_sha256), "`license_sha256` must be 64 hexadecimal digits"),
        (!is_output(&set.output) || !set.output.starts_with("crates/"), "`output` must be a `.rs` file under `crates/`"),
        (!constant_name(&set.constant), "`constant` must be an upper case name"),
        (!(set.size > 0.0 && set.size <= MAX_SIZE), "`size_in` must be above 0 and at most 100 inches"),
        (
            examples_given && (set.examples.is_empty() || set.examples_output.is_none() || set.examples_constant.is_none()),
            "`examples`, `examples_output` and `examples_constant` go together",
        ),
        (
            set.examples_output.as_deref().is_some_and(|o| !is_output(o) || normalised(o) == normalised(&set.output)),
            "`examples_output` must be a `.rs` file under `crates/` or `integration-tests/crates/` other than `output`",
        ),
        (set.examples_constant.as_deref().is_some_and(|c| !constant_name(c)), "`examples_constant` must be an upper case name"),
    ];
    problems.iter().find(|(wrong, _)| *wrong).map_or(Ok(()), |(_, problem)| Err((*problem).to_owned()))
}

/// A filled set's `paints` (the colours an icon may paint, from the bottom one up) and `alike` (pairs of a colour and the paint it is drawn as). An outline set
/// has neither.
fn paints(table: &toml::Table, style: Style) -> Result<filled::Paints, String> {
    let colours = |value: &toml::Value| -> Option<Vec<[u8; 3]>> {
        value.as_array()?.iter().map(|c| c.as_str().and_then(filled::colour)).collect::<Option<Vec<_>>>()
    };
    if style == Style::Outline {
        if table.contains_key("paints") || table.contains_key("alike") {
            return Err("`paints` and `alike` belong to a filled set".to_owned());
        }
        return Ok(filled::Paints::default());
    }
    let list = table.get("paints").and_then(colours).filter(|l| !l.is_empty() && l.len() <= filled::MAX_COLOURS);
    let list = list.ok_or_else(|| format!("`paints` must be a list of 1 to {} colours written `#rrggbb`", filled::MAX_COLOURS))?;
    if (1..list.len()).any(|i| list.get(..i).is_some_and(|before| list.get(i).is_some_and(|c| before.contains(c)))) {
        return Err("`paints` names a colour twice".to_owned());
    }
    let mut alike = Vec::new();
    if let Some(value) = table.get("alike") {
        let pairs = value.as_array().filter(|p| p.len() <= filled::MAX_COLOURS).ok_or("`alike` must be a list of pairs of colours")?;
        for pair in pairs {
            match pair.as_array().and_then(|_| colours(pair)).as_deref() {
                Some([from, to]) if list.contains(to) && !list.contains(from) => alike.push((*from, *to)),
                _ => return Err("`alike` must be a list of pairs: a colour `paints` does not name, and the paint it is drawn as".to_owned()),
            }
        }
    }
    Ok(filled::Paints { colours: list, alike })
}

/// The ids of the list's `examples`, if it has them: short plain texts, at most as many as a list holds.
fn examples(table: &toml::Table) -> Result<Vec<String>, String> {
    let Some(value) = table.get("examples") else { return Ok(Vec::new()) };
    let list = value.as_array().filter(|l| l.len() <= MAX_ICONS).ok_or("`examples` must be a list of icon ids")?;
    list.iter()
        .map(|id| {
            id.as_str()
                .filter(|id| made_of(id, 64, |b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'-'))
                .map(str::to_owned)
                .ok_or_else(|| "`examples` must be a list of icon ids".to_owned())
        })
        .collect()
}

fn read_entry(set: &str, style: Style, value: &toml::Value) -> Result<Entry, String> {
    let table = value.as_table().ok_or("an `[[icon]]` entry is not a table")?;
    match style {
        Style::Outline => only_keys(table, &["id", "name", "file", "sha256"])?,
        Style::Filled => only_keys(table, &["id", "name", "file", "sha256", "unlabeled", "unlabeled_sha256"])?,
    }
    let owned = |key: &str| text(table, key).map(str::to_owned);
    let unlabeled = match (table.get("unlabeled"), table.get("unlabeled_sha256")) {
        (None, None) => None,
        (Some(_), Some(_)) => Some((owned("unlabeled")?, owned("unlabeled_sha256")?)),
        _ => return Err("`unlabeled` and `unlabeled_sha256` go together".to_owned()),
    };
    let entry = Entry { id: owned("id")?, name: owned("name")?, file: owned("file")?, sha256: owned("sha256")?, unlabeled };
    let folder = style.folders().first().copied().unwrap_or(ICONS);
    let stem = entry.file.strip_prefix(folder).and_then(|f| f.strip_prefix('/')).and_then(|f| f.strip_suffix(".svg")).filter(|s| is_slug(s));
    let stem = stem.ok_or_else(|| format!("`{}`: `file` must be `{folder}/<name>.svg`", entry.id))?;
    if stem.starts_with("brand-") {
        return Err(format!("`{}` is a brand mark, and brand marks are never imported", entry.file));
    }
    if stem == "logo" || stem.starts_with("logo-") || stem.ends_with("-logo") {
        return Err(format!("`{}` is a set's logo, and a logo is never imported", entry.file));
    }
    if let Some((file, sha256)) = &entry.unlabeled {
        if *file != format!("{UNLABELED}/{stem}.svg") {
            return Err(format!("`{}`: `unlabeled` must be `{UNLABELED}/{stem}.svg`", entry.id));
        }
        if !is_digest(sha256) {
            return Err(format!("`{}`: `unlabeled_sha256` must be 64 hexadecimal digits", entry.id));
        }
    }
    if entry.id != format!("{set}.{stem}") {
        return Err(format!("the id of `{}` must be `{set}.{stem}`", entry.file));
    }
    if !is_digest(&entry.sha256) {
        return Err(format!("`{}`: `sha256` must be 64 hexadecimal digits", entry.id));
    }
    Ok(entry)
}

/// One set: its list, licence and icons read and checked, as the text of its outputs.
///
/// The first output is the published data: one definition for each listed file, named after it, and a list of them all (the list's `constant`). The
/// stencils that show the same icon refer to its one definition. The list may name `examples`, ids written again as a slice to `examples_output` for
/// the tests that read the examples alone.
fn import_set(root: &Path, folder: &str) -> Result<Vec<(String, String, usize)>, String> {
    let manifest = read_file(root, &format!("{folder}/{MANIFEST}"), MAX_MANIFEST_BYTES)?;
    let manifest = std::str::from_utf8(&manifest).map_err(|_| "the list is not UTF-8".to_owned())?;
    let table: toml::Table = toml::from_str(manifest).map_err(|e| format!("{MANIFEST}: {e}"))?;
    only_keys(&table, &["set", "icon"])?;
    let set = read_set(table.get("set").and_then(toml::Value::as_table).ok_or("the list has no `[set]` table")?)?;
    let entries = table.get("icon").and_then(toml::Value::as_array).ok_or("the list has no `[[icon]]` entry")?;
    if entries.is_empty() || entries.len() > MAX_ICONS {
        return Err(format!("a list holds from 1 to {MAX_ICONS} icons"));
    }
    let entries = entries.iter().map(|e| read_entry(&set.id, set.style, e)).collect::<Result<Vec<_>, _>>()?;
    check_unique(&entries)?;
    let statics = static_names(&set, &entries)?;
    if let Some(missing) = set.examples.iter().find(|id| !entries.iter().any(|e| e.id == **id)) {
        return Err(format!("the example `{missing}` is not in the list"));
    }

    let license = read_file(root, &format!("{folder}/{}", set.license_file), MAX_LICENSE_BYTES)?;
    expect_digest(&set.license_file, &license, &set.license_sha256)?;
    if !String::from_utf8_lossy(&license).contains("Copyright") {
        return Err(format!("{} has no copyright line", set.license_file));
    }
    check_folder(root, folder, set.style, &entries)?;
    if set.style == Style::Filled {
        return import_filled(root, folder, &set, &entries, &statics);
    }

    let mut published = provenance(folder, &set);
    let mut examples = String::new();
    for (entry, name) in entries.iter().zip(&statics) {
        let bytes = read_file(root, &format!("{folder}/{}", entry.file), svg::MAX_SVG_BYTES)?;
        expect_digest(&entry.file, &bytes, &entry.sha256)?;
        let outline = svg::parse(&bytes).map_err(|e| format!("{}: {e}", entry.file))?;
        if outline.category.as_deref().is_some_and(|c| c.to_ascii_lowercase().contains("brand")) {
            return Err(format!("{} is a brand mark (its category), and brand marks are never imported", entry.file));
        }
        let definition = definition(&set, entry, &outline)?;
        // Writing to a `String` cannot fail.
        let _ = write!(published, "/// `{}`, from `{folder}/{}`.\npub static {name}: IconDef = {definition};\n\n", entry.id, entry.file);
        if set.examples.contains(&entry.id) {
            for line in definition.lines() {
                let _ = writeln!(examples, "    {line}");
            }
            examples.truncate(examples.len().saturating_sub(1));
            examples.push_str(",\n");
        }
        if published.len().max(examples.len()) > MAX_OUTPUT_BYTES {
            return Err(format!("the output would be larger than {MAX_OUTPUT_BYTES} bytes"));
        }
    }
    let _ = writeln!(published, "{}pub static {}: [&IconDef; {}] = [", svg::LIST_HEAD, set.constant, entries.len());
    for name in &statics {
        let _ = writeln!(published, "    &{name},");
    }
    published.push_str("];\n");
    let mut made = vec![(set.output.clone(), published, entries.len())];
    if let (Some(output), Some(constant)) = (&set.examples_output, &set.examples_constant) {
        let opening = format!("{}/// The icons of the pinned list, in its order.\npub const {constant}: &[IconDef] = &[\n", provenance(folder, &set));
        made.push((output.clone(), format!("{opening}{examples}];\n"), set.examples.len()));
    }
    Ok(made)
}

/// The name of each icon's definition in the published data: its file's name in upper case, a hyphen an underscore (`dice-5` is `DICE_5`), and `ICON_` before
/// one that starts with a digit. Two names that are the same, or one that is the list's, are refused.
fn static_names(set: &Set, entries: &[Entry]) -> Result<Vec<String>, String> {
    let mut seen = std::collections::BTreeSet::from([set.constant.clone()]);
    entries
        .iter()
        .map(|entry| {
            let stem = entry.file.split_once('/').and_then(|(_, f)| f.strip_suffix(".svg")).unwrap_or_default();
            let upper = stem.to_ascii_uppercase().replace('-', "_");
            let name = if upper.starts_with(|c: char| c.is_ascii_digit()) { format!("ICON_{upper}") } else { upper };
            if !name.chars().any(|c| c != '_') {
                return Err(format!("`{}` would be named `{name}`, which is not a Rust name", entry.file));
            }
            if seen.insert(name.clone()) { Ok(name) } else { Err(format!("`{}` would be named `{name}`, a name the data has already", entry.file)) }
        })
        .collect()
}

/// Ids, names (as a drop finds a master: without case) and files are each their own.
fn check_unique(entries: &[Entry]) -> Result<(), String> {
    let mut seen = std::collections::BTreeSet::new();
    for entry in entries {
        let unlabeled = entry.unlabeled.iter().map(|(file, _)| format!("file {file}"));
        for key in
            [format!("id {}", entry.id), format!("name {}", entry.name.to_lowercase()), format!("file {}", entry.file)].into_iter().chain(unlabeled)
        {
            if !seen.insert(key.clone()) {
                return Err(format!("the list names the {key} twice"));
            }
        }
    }
    Ok(())
}

/// Every file of the set's icon folders is in the list. A filled set's `unlabeled/` may be missing when no icon names an unlabelled form.
fn check_folder(root: &Path, folder: &str, style: Style, entries: &[Entry]) -> Result<(), String> {
    let files = entries.iter().flat_map(|e| std::iter::once(e.file.as_str()).chain(e.unlabeled.iter().map(|(file, _)| file.as_str())));
    let listed: std::collections::BTreeSet<&str> = files.collect();
    for icons in style.folders() {
        let at = root.join(folder).join(icons);
        if style == Style::Filled && !at.exists() && !listed.iter().any(|f| f.starts_with(&format!("{icons}/"))) {
            continue;
        }
        for found in std::fs::read_dir(&at).map_err(|e| format!("{folder}/{icons}: {e}"))? {
            let name = found.map_err(|e| e.to_string())?.file_name();
            if !name.to_str().is_some_and(|n| listed.contains(format!("{icons}/{n}").as_str())) {
                return Err(format!("{icons}/{} is not in the list: only the listed icons may be in the folder", name.to_string_lossy()));
            }
        }
    }
    Ok(())
}

/// The lines that open an output file: where it comes from.
fn provenance(folder: &str, set: &Set) -> String {
    format!(
        "// Generated by `cargo xtask icons` from `{folder}/{MANIFEST}`. Do not edit it: change the list or the files and run the command again.\n\
         // {name}, release {release}, commit {commit}, {repository}, {license} License (the full text is in NOTICE).\n\
         // Each icon's own outline, as runs of lines and Bezier curves in shares of its box (x right, y up), with the stroke width the file gives.\n\
         \n",
        name = set.name,
        release = set.release,
        commit = set.commit,
        repository = set.repository,
        license = set.license,
    )
}

/// A fixed identifier for a master, from the icon's id: a UUID of version 8 made from a SHA-256, so that the id alone says it, on any machine.
fn guid(id: &str) -> String {
    let hash = digest(format!("diacraft-icon:{id}").as_bytes()).to_ascii_uppercase();
    let part = |from: usize, to: usize| hash.get(from..to).unwrap_or_default();
    let variant = match u8::from_str_radix(part(16, 17), 16) {
        Ok(n) => char::from_digit(u32::from(n & 0x3 | 0x8), 16).map_or('8', |c| c.to_ascii_uppercase()),
        Err(_) => '8',
    };
    format!("{{{}-{}-8{}-{variant}{}-{}}}", part(0, 8), part(8, 12), part(13, 16), part(17, 20), part(20, 32))
}

/// A number as the output writes it: nine decimals, no trailing zeros but one, and no negative zero. **The same bytes on every machine**: the last bits of a
/// computed curve do not reach the ninth decimal.
fn number(n: f64) -> String {
    let rounded = (n * 1.0e9).round() / 1.0e9;
    let rounded = if rounded == 0.0 { 0.0 } else { rounded };
    let text = format!("{rounded:.9}");
    let trimmed = text.trim_end_matches('0');
    if trimmed.ends_with('.') { format!("{trimmed}0") } else { trimmed.to_owned() }
}

/// A segment's text: `IconSeg::Cubic(c1x, c1y, c2x, c2y, x, y)`.
fn segment(seg: &svg::Seg) -> String {
    let (kind, points): (&str, Vec<svg::Pt>) = match *seg {
        svg::Seg::Line(p) => ("Line", vec![p]),
        svg::Seg::Quad(a, p) => ("Quad", vec![a, p]),
        svg::Seg::Cubic(a, b, p) => ("Cubic", vec![a, b, p]),
    };
    let numbers: Vec<String> = points.iter().flat_map(|p| [number(p.x), number(p.y)]).collect();
    format!("IconSeg::{kind}({})", numbers.join(", "))
}

/// A measurement of a master as the generated data can hold it: finite, and not one that rounds to zero at nine decimals.
fn measure(name: &str, value: f64) -> Result<f64, String> {
    let rounded = (value * 1.0e9).round() / 1.0e9;
    if !value.is_finite() || !rounded.is_finite() || rounded == 0.0 {
        return Err(format!("the master's {name} would be {value}, which generated data cannot hold"));
    }
    Ok(value)
}

/// One icon's definition, from `IconDef {` to its closing brace, its lines indented from the first.
fn definition(set: &Set, entry: &Entry, outline: &svg::Outline) -> Result<String, String> {
    let width = measure("width", set.size)?;
    let height = measure("height", set.size * outline.height / outline.width)?;
    let stroke = measure("stroke", set.size * outline.stroke / outline.width)?;
    let mut out = String::new();
    // Writing to a `String` cannot fail.
    let _ = write!(
        out,
        "IconDef {{\n    id: \"{id}\",\n    name: \"{name}\",\n    guid: \"{guid}\",\n    width: {width},\n    height: {height},\n    stroke: {stroke},\n    paths: &[\n",
        id = entry.id,
        name = entry.name,
        guid = guid(&entry.id),
        width = number(width),
        height = number(height),
        stroke = number(stroke),
    );
    for run in &outline.runs {
        let _ = write!(out, "        IconPath {{\n            start: ({}, {}),\n            segs: &[\n", number(run.start.x), number(run.start.y));
        for seg in &run.segs {
            let _ = writeln!(out, "                {},", segment(seg));
        }
        out.push_str("            ],\n        },\n");
    }
    out.push_str("    ],\n}");
    Ok(out)
}

/// A filled set's icons read and checked, as the text of its one output: a `FilledIcon` for each icon, named after its labelled file, and the list of them all.
fn import_filled(root: &Path, folder: &str, set: &Set, entries: &[Entry], statics: &[String]) -> Result<Vec<(String, String, usize)>, String> {
    let mut published = provenance_filled(folder, set);
    for (entry, name) in entries.iter().zip(statics) {
        let read = |file: &str, sha256: &str| -> Result<filled::Filled, String> {
            let bytes = read_file(root, &format!("{folder}/{file}"), filled::MAX_FILLED_BYTES)?;
            expect_digest(file, &bytes, sha256)?;
            filled::parse(&bytes, &set.paints).map_err(|e| format!("{file}: {e}"))
        };
        let labelled = read(&entry.file, &entry.sha256)?;
        let unlabelled = entry.unlabeled.as_ref().map(|(file, sha256)| read(file, sha256)).transpose()?;
        if let Some(other) = &unlabelled
            && (other.width != labelled.width || other.height != labelled.height)
        {
            return Err(format!("{}: the two forms of `{}` have view boxes of different sizes", folder, entry.id));
        }
        let files = match &entry.unlabeled {
            Some((file, _)) => format!("`{folder}/{}` and `{folder}/{file}`", entry.file),
            None => format!("`{folder}/{}`", entry.file),
        };
        // Writing to a `String` cannot fail.
        let _ = write!(
            published,
            "/// `{}`, from {files}.\npub static {name}: FilledIcon = {};\n\n",
            entry.id,
            filled_definition(set, entry, &labelled, unlabelled.as_ref())?
        );
        if published.len() > MAX_OUTPUT_BYTES {
            return Err(format!("the output would be larger than {MAX_OUTPUT_BYTES} bytes"));
        }
    }
    let _ = writeln!(published, "{}pub static {}: [&FilledIcon; {}] = [", svg::LIST_HEAD, set.constant, entries.len());
    for name in statics {
        let _ = writeln!(published, "    &{name},");
    }
    published.push_str("];\n");
    Ok(vec![(set.output.clone(), published, entries.len())])
}

/// The lines that open a filled set's output: where it comes from, and the set's trademark line.
fn provenance_filled(folder: &str, set: &Set) -> String {
    let mut out = format!(
        "// Generated by `cargo xtask icons` from `{folder}/{MANIFEST}`. Do not edit it: change the list or the files and run the command again.\n\
         // {name}, {release}, commit {commit}, {repository}, {license} (the full text is in NOTICE).\n\
         // Each icon's areas, one for each paint from the bottom one up, as closed runs of lines and Bezier curves in shares of its box (x right, y up),\n\
         // and its labels; the labelled form, and the unlabelled one where the set has it.\n",
        name = set.name,
        release = set.release,
        commit = set.commit,
        repository = set.repository,
        license = set.license,
    );
    if let Some(line) = &set.trademark {
        let _ = writeln!(out, "// {line}");
    }
    out.push('\n');
    out
}

/// A colour as the output writes it: `0x` and six hexadecimal digits.
fn colour_number(c: [u8; 3]) -> String {
    format!("0x{}", filled::hex(c))
}

/// One form of a filled icon, from `IconForm {` to its closing brace, its lines indented by `indent` after the first.
fn filled_form(form: &filled::Filled, indent: &str) -> String {
    let mut out = String::new();
    // Writing to a `String` cannot fail.
    let _ = writeln!(out, "IconForm {{\n{indent}    layers: &[");
    for layer in &form.layers {
        let _ = writeln!(
            out,
            "{indent}        IconLayer {{\n{indent}            colour: {},\n{indent}            paths: &[",
            colour_number(layer.colour)
        );
        for run in &layer.runs {
            let _ = writeln!(
                out,
                "{indent}                IconPath {{\n{indent}                    start: ({}, {}),\n{indent}                    segs: &[",
                number(run.start.x),
                number(run.start.y)
            );
            for seg in &run.segs {
                let _ = writeln!(out, "{indent}                        {},", segment(seg));
            }
            let _ = writeln!(out, "{indent}                    ],\n{indent}                }},");
        }
        let _ = writeln!(out, "{indent}            ],\n{indent}        }},");
    }
    let _ = writeln!(out, "{indent}    ],\n{indent}    labels: &[");
    for label in &form.labels {
        let anchor = match label.anchor {
            filled::Anchor::Start => "Start",
            filled::Anchor::Middle => "Middle",
            filled::Anchor::End => "End",
        };
        let _ = writeln!(
            out,
            "{indent}        IconLabel {{ text: {:?}, at: ({}, {}), size: {}, anchor: LabelAnchor::{anchor}, colour: {}, bold: {} }},",
            label.text,
            number(label.at.x),
            number(label.at.y),
            number(label.size),
            colour_number(label.colour),
            label.bold
        );
    }
    let _ = write!(out, "{indent}    ],\n{indent}}}");
    out
}

/// One filled icon's definition, from `FilledIcon {` to its closing brace.
fn filled_definition(set: &Set, entry: &Entry, labelled: &filled::Filled, unlabelled: Option<&filled::Filled>) -> Result<String, String> {
    let width = measure("width", set.size)?;
    let height = measure("height", set.size * labelled.height / labelled.width)?;
    let mut out = String::new();
    // Writing to a `String` cannot fail.
    let _ = write!(
        out,
        "FilledIcon {{\n    id: \"{id}\",\n    name: \"{name}\",\n    guid: \"{guid}\",\n    width: {width},\n    height: {height},\n    labelled: {labelled},\n",
        id = entry.id,
        name = entry.name,
        guid = guid(&entry.id),
        width = number(width),
        height = number(height),
        labelled = filled_form(labelled, "    "),
    );
    match unlabelled {
        Some(form) => {
            let _ = writeln!(out, "    unlabelled: Some({}),", filled_form(form, "    "));
        }
        None => out.push_str("    unlabelled: None,\n"),
    }
    out.push('}');
    Ok(out)
}
