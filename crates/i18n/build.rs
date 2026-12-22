//! Reads `i18n/languages.toml` and writes the table of the languages the programs offer, with each one's catalog built in.
//!
//! The browser build carries no catalog: its rows are fetched when the window shows that language (`fetched.rs`), so the module does not hold them.
//! A language with `app = "offered"` needs its catalog, `i18n/app/locales/<code>/diacraft.tsv`; a missing catalog, a right-to-left language and a key this script does not
//! know stop the build, so a mistake in the file shows when it is made.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{env, fs};

use toml::{Table, Value};

/// The keys a language's table may hold.
const KEYS: &[&str] = &["name", "scripts", "rtl", "app", "site", "model", "translated_on"];

/// The most characters of a language's name.
const MOST_NAME_CHARS: usize = 64;

/// One offered language, as the table is written.
struct Offered {
    code: String,
    name: String,
    rtl: bool,
    scripts: Vec<String>,
    ai: bool,
}

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    if let Err(message) = run() {
        println!("cargo::error=diacraft-i18n: {message}");
    }
}

fn run() -> Result<(), String> {
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").ok_or("no CARGO_MANIFEST_DIR")?);
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("no OUT_DIR")?);
    let tree = manifest.join("../../i18n");
    let languages = tree.join("languages.toml");
    println!("cargo::rerun-if-changed={}", languages.display());
    println!("cargo::rerun-if-changed={}", tree.join("app/locales").display());
    let text = fs::read_to_string(&languages).map_err(|e| format!("cannot read {}: {e}", languages.display()))?;
    let table: Table = text.parse().map_err(|e| format!("{} is not TOML: {e}", languages.display()))?;
    let mut offered = Vec::new();
    for (code, value) in &table {
        let language = value.as_table().ok_or_else(|| format!("{code}: not a table"))?;
        check_code(code)?;
        check_keys(code, language)?;
        if text_of(code, language, "app")? == "offered" {
            offered.push(offered_language(code, language, &tree)?);
        }
    }
    offered.sort_by(|a, b| a.code.cmp(&b.code));
    let carried = env::var("CARGO_CFG_TARGET_ARCH").as_deref() != Ok("wasm32");
    fs::write(out.join("languages.rs"), generated(&offered, carried)).map_err(|e| format!("cannot write the table: {e}"))
}

fn offered_language(code: &str, language: &Table, tree: &Path) -> Result<Offered, String> {
    let catalog = tree.join("app/locales").join(code).join("diacraft.tsv");
    if !catalog.is_file() {
        return Err(format!("{code}: app = \"offered\" but {} does not exist", catalog.display()));
    }
    println!("cargo::rerun-if-changed={}", catalog.display());
    let name = text_of(code, language, "name")?;
    if name.is_empty() || name.chars().count() > MOST_NAME_CHARS || name.chars().any(char::is_control) {
        return Err(format!("{code}: name must be 1 to {MOST_NAME_CHARS} characters with no control character"));
    }
    let rtl = language.get("rtl").and_then(Value::as_bool).unwrap_or(false);
    if rtl {
        return Err(format!("{code}: a right-to-left language is not offered until the window is mirrored (rtl = true with app = \"offered\")"));
    }
    let scripts = scripts_of(code, language)?;
    let ai = language.get("model").and_then(Value::as_str).is_some_and(|model| !model.trim().is_empty());
    Ok(Offered { code: code.to_owned(), name: name.to_owned(), rtl, scripts, ai })
}

fn scripts_of(code: &str, language: &Table) -> Result<Vec<String>, String> {
    let list = language.get("scripts").and_then(Value::as_array).ok_or_else(|| format!("{code}: scripts must be an array of script codes"))?;
    let mut scripts = Vec::new();
    for item in list {
        let script = item.as_str().filter(|s| s.len() == 4 && s.bytes().all(|b| b.is_ascii_alphabetic()));
        scripts.push(script.ok_or_else(|| format!("{code}: a script is four letters, as Latn"))?.to_owned());
    }
    if scripts.is_empty() {
        return Err(format!("{code}: scripts is empty"));
    }
    Ok(scripts)
}

fn text_of<'a>(code: &str, language: &'a Table, key: &str) -> Result<&'a str, String> {
    language.get(key).and_then(Value::as_str).ok_or_else(|| format!("{code}: {key} must be text"))
}

fn check_keys(code: &str, language: &Table) -> Result<(), String> {
    match language.keys().find(|key| !KEYS.contains(&key.as_str())) {
        Some(key) => Err(format!("{code}: unknown key `{key}`")),
        None => Ok(()),
    }
}

/// A code is lower case: a language of two or three letters, then subtags of two to eight letters or digits, as `pt-br`.
fn check_code(code: &str) -> Result<(), String> {
    let mut parts = code.split('-');
    let language = parts.next().unwrap_or_default();
    let fits = (2..=3).contains(&language.len())
        && language.bytes().all(|b| b.is_ascii_lowercase())
        && parts.all(|p| (2..=8).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()));
    if fits { Ok(()) } else { Err(format!("`{code}` is not a language code in lower case, as `de` or `pt-br`")) }
}

/// The Rust text of the three tables, in code order: the languages, their catalogs (the text of each when `carried`, else nothing) and the names a site gives the files.
fn generated(offered: &[Offered], carried: bool) -> String {
    let mut out = String::from("// @generated by build.rs from i18n/languages.toml; do not edit.\n\n");
    out.push_str("pub(crate) static OFFERED: &[crate::LangInfo] = &[\n");
    for language in offered {
        let scripts: Vec<String> = language.scripts.iter().map(|s| format!("{s:?}")).collect();
        let _ = writeln!(
            out,
            "    crate::LangInfo {{ code: {:?}, name: {:?}, rtl: {}, scripts: &[{}], ai: {} }},",
            language.code,
            language.name,
            language.rtl,
            scripts.join(", "),
            language.ai
        );
    }
    out.push_str("];\n\npub(crate) static EMBEDDED: &craft_i18n::Embedded = &[\n");
    for language in offered {
        let text = if carried {
            format!("include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/../../i18n/app/locales/{}/diacraft.tsv\"))", language.code)
        } else {
            "\"\"".to_owned()
        };
        let _ = writeln!(out, "    ({:?}, \"\", {text}),", language.code);
    }
    out.push_str("];\n\n/// The offered languages that have a catalog, by code, with the name a site gives the fetched file (`catalog-<code>`), in code order.\n");
    out.push_str("pub const CATALOG_ASSETS: &[(&str, &str)] = &[\n");
    for language in offered {
        let _ = writeln!(out, "    ({:?}, \"catalog-{}\"),", language.code, language.code);
    }
    out.push_str("];\n");
    out
}
