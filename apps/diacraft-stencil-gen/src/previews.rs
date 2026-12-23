//! `diacraft-stencil-gen previews ...`: the pictures of the templates on the New screen, drawn once when they are made and kept as files,
//! from the recipes of `crates/engine/src/template/previews.txt`. Run by `cargo xtask previews`, which names the folders.
//!
//! [`USAGE`] gives the arguments. [`Mode::Write`] draws the pictures and writes them with the table the window reads them from, and
//! [`Mode::Check`] writes nothing and fails on any picture, file or table the recipes would not make. `docs/development.md` ("Template
//! pictures") says how the author of a recipe works.

mod draw;
mod picture;
mod recipe;

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use picture::FILE;

const USAGE: &str = "usage: diacraft-stencil-gen previews --recipes <FILE> (--out <DIR> --table <FILE> [--only <ID>[,<ID>...]] [--sheet <FILE>] [--pages <DIR>] | --check <DIR> --table <FILE>)";

/// The most bytes all the pictures may take together: the browser downloads them with the program (owner's cap).
pub const MAX_TOTAL_BYTES: usize = 600_000;

/// What changes every picture when it changes, and so is part of each recipe's digest: the generator's way of drawing and its sizes.
const DRAWN_BY: &str = "previews 1: words left out, 112x70 and 224x140 on #EFE9DC, 64 colours";

/// How many hex digits of a recipe's SHA-256 the table keeps.
const DIGEST_DIGITS: usize = 16;

/// What the arguments ask for.
#[derive(Debug, PartialEq, Eq)]
enum Mode {
    /// Draws every recipe ([`draw`]), writes each template's picture as `<out>/<template>.png` ([`picture`]), takes away the other `.png`
    /// files of `out`, and writes the table the window reads them from (Rust: the template, the digest of its recipe and the file). Refuses,
    /// writing nothing, when the files together pass [`MAX_TOTAL_BYTES`]. `only` draws only those recipes and writes only their pictures (no
    /// table, nothing taken away), for the author of a recipe. `sheet` also writes the pictures drawn side by side into one PNG, to look at.
    /// `pages` writes, for each recipe drawn, the page whole with its words and a line every inch (`<template>-page.png`), `document.inspect`
    /// of it (`<template>-inspect.json`) and the masters of the template's stencils (`<template>-masters.txt`): what the author works from.
    Write { out: PathBuf, only: Option<Vec<String>>, sheet: Option<PathBuf>, pages: Option<PathBuf> },
    /// Writes nothing and fails, naming each, on a picture that is missing, one that is not the picture its recipe draws (within a shade:
    /// `picture::same_picture`), a `.png` of `dir` that is no recipe's, a table that is not the one the recipes make (a recipe whose text
    /// changed has another digest), and files past the cap.
    Check { dir: PathBuf },
}

#[derive(Debug, PartialEq, Eq)]
struct Args {
    recipes: PathBuf,
    table: PathBuf,
    mode: Mode,
}

/// One template's picture as made: the template, the digest of its recipe and the PNG.
struct Made {
    template: String,
    digest: String,
    png: Vec<u8>,
}

fn parse_args(args: &[OsString]) -> Result<Args, String> {
    let (mut recipes, mut table, mut out, mut check, mut only, mut sheet, mut pages) = (None, None, None, None, None, None, None);
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let value = it.next().filter(|v| !v.is_empty()).ok_or(USAGE)?;
        let slot = match flag.to_str() {
            Some("--recipes") => &mut recipes,
            Some("--table") => &mut table,
            Some("--out") => &mut out,
            Some("--check") => &mut check,
            Some("--only") => &mut only,
            Some("--sheet") => &mut sheet,
            Some("--pages") => &mut pages,
            _ => return Err(USAGE.to_owned()),
        };
        if slot.replace(PathBuf::from(value)).is_some() {
            return Err(USAGE.to_owned());
        }
    }
    let (Some(recipes), Some(table)) = (recipes, table) else { return Err(USAGE.to_owned()) };
    let mode = match (out, check) {
        (Some(out), None) => {
            let only = only.map(|ids| ids.to_string_lossy().split(',').map(str::to_owned).filter(|id| !id.is_empty()).collect());
            Mode::Write { out, only, sheet, pages }
        }
        (None, Some(dir)) if only.is_none() && sheet.is_none() && pages.is_none() => Mode::Check { dir },
        _ => return Err(USAGE.to_owned()),
    };
    Ok(Args { recipes, table, mode })
}

/// The digest the table keeps of a recipe: its template, its text and [`DRAWN_BY`].
fn digest_of(recipe: &recipe::Recipe) -> String {
    let bytes = Sha256::digest(format!("{DRAWN_BY}\n{}\n{}", recipe.template, recipe.text));
    bytes.iter().map(|b| format!("{b:02x}")).collect::<String>().chars().take(DIGEST_DIGITS).collect()
}

/// Draws one recipe into its file.
fn make(recipe: &recipe::Recipe) -> Result<Made, String> {
    let drawing = draw::make(recipe)?;
    let pictures = draw::pictures(&drawing).map_err(|e| format!("{}: {e}", recipe.template))?;
    let png = picture::encode(&pictures).map_err(|e| format!("{}: {e}", recipe.template))?;
    Ok(Made { template: recipe.template.clone(), digest: digest_of(recipe), png })
}

/// The table the window reads the pictures from: Rust, generated, one row for each picture in the order of the recipes. `folder` is how the table's own
/// folder names the pictures' folder.
fn table_text(made: &[Made], folder: &str) -> String {
    let mut text = String::from(
        "//! The pictures of the templates on the New screen, by template: generated by `cargo xtask previews` from the recipes of\n\
         //! `crates/engine/src/template/previews.txt`. Do not edit: change a recipe and run `cargo xtask previews` again.\n\
         \n\
         /// Each template's picture: the template's id, the digest of the recipe it was drawn from (which `cargo xtask previews --check` compares) and its PNG.\n\
         #[rustfmt::skip]\n\
         pub(super) const PREVIEWS: &[(&str, &str, &[u8])] = &[\n",
    );
    for m in made {
        let picture = format!("include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/{folder}/{}.png\"))", m.template);
        text.push_str(&format!("    (\"{}\", \"{}\", {picture}),\n", m.template, m.digest));
    }
    text.push_str("];\n");
    text
}

/// How the table names the pictures' folder: its path from the folder of the crate that holds the table, which a move of the table within its crate does not change.
fn pictures_from_crate(table: &Path, pictures: &Path) -> Result<String, String> {
    let absolute = |p: &Path| std::path::absolute(p).map_err(|e| format!("{}: {e}", p.display()));
    let table = absolute(table)?;
    let holds = |folder: &&Path| folder.join("Cargo.toml").is_file();
    let crate_folder = table.ancestors().skip(1).find(holds).ok_or_else(|| format!("{}: no crate holds it", table.display()))?;
    relative(crate_folder, pictures)
}

/// The path from one folder to another, through their nearest common folder.
fn relative(from_folder: &Path, to: &Path) -> Result<String, String> {
    let absolute = |p: &Path| std::path::absolute(p).map_err(|e| format!("{}: {e}", p.display()));
    let (from, to) = (absolute(from_folder)?, absolute(to)?);
    let (a, b): (Vec<_>, Vec<_>) = (from.components().collect(), to.components().collect());
    let common = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let mut parts: Vec<String> = std::iter::repeat_n("..".to_owned(), a.len() - common).collect();
    parts.extend(b.iter().skip(common).map(|c| c.as_os_str().to_string_lossy().into_owned()));
    Ok(parts.join("/"))
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("reading {}: {e}", path.display()))
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if fs::read(path).ok().as_deref() == Some(bytes) {
        return Ok(());
    }
    diacraft_engine::prefs::written(craft_atomic::atomic_write(path, bytes)).map_err(|e| format!("writing {}: {e}", path.display()))
}

/// The names of the `.png` files of `dir`, sorted; none where there is no such folder.
fn pngs_in(dir: &Path) -> Result<Vec<String>, String> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut names = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| format!("reading {}: {e}", dir.display()))? {
        let entry = entry.map_err(|e| format!("reading {}: {e}", dir.display()))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".png") && entry.path().is_file() {
            names.push(name);
        }
    }
    names.sort();
    Ok(names)
}

fn total(made: &[Made]) -> usize {
    made.iter().map(|m| m.png.len()).sum()
}

/// Fails when the pictures together pass the cap, naming the largest.
fn within_cap(made: &[Made]) -> Result<(), String> {
    let all = total(made);
    if all <= MAX_TOTAL_BYTES {
        return Ok(());
    }
    let largest =
        made.iter().max_by_key(|m| m.png.len()).map(|m| format!(" (the largest: {}, {} bytes)", m.template, m.png.len())).unwrap_or_default();
    Err(format!("the pictures take {all} bytes together, past the cap of {MAX_TOTAL_BYTES}{largest}"))
}

/// The pictures in `made` compared with the files of `dir` and the table `table` holds: each fault in words, in the order of the recipes, then the files no
/// recipe made. Empty when the folder and the table are what the recipes make.
fn faults(made: &[Made], dir: &Path, table: &str, table_wanted: &str) -> Result<Vec<String>, String> {
    let mut faults = Vec::new();
    for m in made {
        let path = dir.join(format!("{}.png", m.template));
        if !path.is_file() {
            faults.push(format!("`{}`: no picture ({} is missing)", m.template, path.display()));
            continue;
        }
        if let Err(why) = picture::same_picture(&read(&path)?, &m.png) {
            faults.push(format!("`{}`: the picture is stale: {why}", m.template));
        }
    }
    for name in pngs_in(dir)? {
        if !made.iter().any(|m| format!("{}.png", m.template) == name) {
            faults.push(format!("{name} is no recipe's picture"));
        }
    }
    if table != table_wanted {
        let stale: Vec<&str> =
            made.iter().filter(|m| !table.contains(&format!("(\"{}\", \"{}\",", m.template, m.digest))).map(|m| m.template.as_str()).collect();
        if stale.is_empty() {
            faults.push("the table is not the one the recipes make".to_owned());
        } else {
            faults.push(format!("the table is not the one the recipes make: the recipe of {} is not the one drawn", stale.join(", ")));
        }
    }
    if let Err(why) = within_cap(made) {
        faults.push(why);
    }
    Ok(faults)
}

/// A sheet of the pictures side by side, four to a row, each picture at twice the tile's size over the one at the tile's size, on grey: for a person to look at.
fn sheet(made: &[Made]) -> Result<Vec<u8>, String> {
    const GAP: u32 = 12;
    const COLUMNS: u32 = 4;
    let rows = u32::try_from(made.len().div_ceil(COLUMNS as usize)).map_err(|_| "too many pictures")?.max(1);
    let mut whole = picture::Rgb::filled(COLUMNS * (FILE.0 + GAP) + GAP, rows * (FILE.1 + GAP) + GAP, [0x80, 0x80, 0x80]);
    for (n, m) in made.iter().enumerate() {
        let one = picture::decode(&m.png).ok_or_else(|| format!("{}: the picture does not read", m.template))?;
        let n = u32::try_from(n).map_err(|_| "too many pictures")?;
        whole.put(&one, GAP + (n % COLUMNS) * (FILE.0 + GAP), GAP + (n / COLUMNS) * (FILE.1 + GAP));
    }
    rgb_png(&whole)
}

/// A PNG of all the colours of `picture`, for a person to look at.
fn rgb_png(picture: &picture::Rgb) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, picture.width, picture.height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(&picture.pixels.concat()).map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())?;
    Ok(bytes)
}

pub fn run(args: &[OsString]) -> Result<String, String> {
    let args = parse_args(args)?;
    let text = String::from_utf8(read(&args.recipes)?).map_err(|_| format!("{} is not UTF-8", args.recipes.display()))?;
    let recipes = recipe::parse(&text).map_err(|e| format!("{}: {e}", args.recipes.display()))?;
    match args.mode {
        Mode::Write { out, only, sheet: sheet_path, pages } => {
            let chosen: Vec<&recipe::Recipe> = match &only {
                Some(ids) => {
                    if let Some(missing) = ids.iter().find(|id| !recipes.iter().any(|r| &r.template == *id)) {
                        return Err(format!("no recipe for `{missing}`"));
                    }
                    recipes.iter().filter(|r| ids.contains(&r.template)).collect()
                }
                None => recipes.iter().collect(),
            };
            if let Some(dir) = &pages {
                fs::create_dir_all(dir).map_err(|e| format!("making {}: {e}", dir.display()))?;
                for r in &chosen {
                    let (page, inspect, masters) = draw::pages(r)?;
                    write(&dir.join(format!("{}-page.png", r.template)), &rgb_png(&page)?)?;
                    write(&dir.join(format!("{}-inspect.json", r.template)), inspect.as_bytes())?;
                    write(&dir.join(format!("{}-masters.txt", r.template)), masters.as_bytes())?;
                }
            }
            let made = chosen.into_iter().map(make).collect::<Result<Vec<_>, _>>()?;
            fs::create_dir_all(&out).map_err(|e| format!("making {}: {e}", out.display()))?;
            if only.is_none() {
                within_cap(&made)?;
                for name in pngs_in(&out)? {
                    if !made.iter().any(|m| format!("{}.png", m.template) == name) {
                        let path = out.join(&name);
                        fs::remove_file(&path).map_err(|e| format!("removing {}: {e}", path.display()))?;
                    }
                }
            }
            for m in &made {
                write(&out.join(format!("{}.png", m.template)), &m.png)?;
            }
            if only.is_none() {
                write(&args.table, table_text(&made, &pictures_from_crate(&args.table, &out)?).as_bytes())?;
            }
            if let Some(path) = sheet_path {
                write(&path, &sheet(&made)?)?;
            }
            let sizes: Vec<String> = made.iter().map(|m| format!("{} {}", m.template, m.png.len())).collect();
            Ok(format!("{} pictures, {} bytes in all, in {}: {}", made.len(), total(&made), out.display(), sizes.join(", ")))
        }
        Mode::Check { dir } => {
            let made = recipes.iter().map(make).collect::<Result<Vec<_>, _>>()?;
            let table = fs::read_to_string(&args.table).unwrap_or_default();
            let wanted = table_text(&made, &pictures_from_crate(&args.table, &dir)?);
            let faults = faults(&made, &dir, &table, &wanted)?;
            if faults.is_empty() {
                return Ok(format!("previews: the {} pictures ({} bytes) and their table are what the recipes draw", made.len(), total(&made)));
            }
            Err(format!(
                "the templates' pictures are not what their recipes draw:\n{}\nTo fix it, run `cargo xtask previews` and commit the pictures and the table.",
                faults.join("\n")
            ))
        }
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft-stencil-gen/src/previews/tests.rs"]
mod tests;
