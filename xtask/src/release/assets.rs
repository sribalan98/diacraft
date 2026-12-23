//! `cargo xtask assets`: every asset must be attributed in `ATTRIBUTION.md`, and every Rust file that a row of it names must be in the repository.
//!
//! An asset (AGENTS.md) is any non-code material the project includes: every git-tracked (and
//! untracked, not ignored) file under `assets/` and `samples/` (the sample diagrams'
//! scripts), and every such file anywhere with an asset extension (images, icons, fonts, colour profiles, audio, video, archives, PDFs, the
//! drawings, graphs, workbooks and dictionaries the program opens, CAD and metafile documents). The gate fails if a path is not the first cell of a row of the
//! ATTRIBUTION.md table. A folder that does not exist yet has no files and passes. Files a test generates at
//! run time sit in ignored folders (`target/`) and are not listed.

use std::collections::HashSet;
use std::path::Path;

// One group of formats to a line or two, which the formatter would spread over seventy lines.
#[rustfmt::skip]
const ASSET_EXT: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "webp", "bmp", "tif", "tiff", "ico", "icns", "svg", "pdf", "ai", "eps", "psd", "icc", "icm", "ttf", "otf", "woff",
    "woff2", "ttc", "eot", "ase", "aco", "abr", "mp4", "webm", "mov", "avif", "wav", "mp3", "ogg", "flac",
    // The VSDX family's documents, stencils, templates, add-on libraries and web drawings: sample documents are assets, and a
    // file made with the reference app must never be committed at all (AGENTS.md).
    "vsd", "vsdx", "vsdm", "vss", "vssx", "vssm", "vst", "vstx", "vstm", "vdx", "vsx", "vtx", "vsl", "vdw",
    // CAD and metafile documents (the formats DiaCraft imports): someone else's drawings, so assets too.
    "dwg", "dxf", "emf", "wmf",
    // The other drawings the program opens (its own drawings, templates and stencils, OpenDocument's, draw.io's, scenes, graphs, process models,
    // flowcharts and zipped SVG), and the workbooks, dictionaries and archives that it reads or a page offers. Text that the tree keeps its own data
    // in (`json`, `csv`, `tsv`, `txt`) is not listed.
    "diacraft", "diacraft-template", "diacraft-stencil", "odg", "otg", "fodg", "drawio", "dio", "excalidraw", "svgz", "dot", "gv", "graphml", "bpmn",
    "mmd", "mermaid", "xlsx", "xlsm", "aff", "dic", "oxt", "zip",
];
const ASSET_DIRS: &[&str] = &["assets/", "samples/"];

pub fn is_asset(path: &str) -> bool {
    let ext = Path::new(path).extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).unwrap_or_default();
    ASSET_DIRS.iter().any(|d| path.starts_with(d)) || ASSET_EXT.contains(&ext.as_str())
}

/// The paths in the first cell of each table row of ATTRIBUTION.md, without backticks.
pub fn attributed(attribution_md: &str) -> Vec<String> {
    attribution_md
        .lines()
        .filter_map(|l| l.trim().strip_prefix('|'))
        .filter_map(|l| l.split('|').next())
        .map(|cell| cell.trim().trim_matches('`').to_owned())
        .collect()
}

/// Paths that need an ATTRIBUTION.md entry but lack one.
pub fn missing(files: &[String], attribution_md: &str) -> Vec<String> {
    let rows = attributed(attribution_md);
    files.iter().filter(|f| is_asset(f) && !rows.contains(f)).cloned().collect()
}

/// The Rust files that the table rows of ATTRIBUTION.md name: each word of a row that ends in `.rs`, a web address apart.
pub fn named_sources(attribution_md: &str) -> Vec<String> {
    let mut named: Vec<String> = attribution_md
        .lines()
        .filter(|line| line.trim_start().starts_with('|'))
        .flat_map(|line| line.split(|c: char| c.is_whitespace() || "|`()[]<>,;\"'".contains(c)))
        .map(|word| word.trim_end_matches(['.', ':']))
        .filter(|word| word.ends_with(".rs") && !word.contains("://"))
        .map(str::to_owned)
        .collect();
    named.sort();
    named.dedup();
    named
}

/// The named Rust files that `files` does not hold: a path by the whole of it, a bare file name by any file of that name.
pub fn gone_sources(files: &[String], attribution_md: &str) -> Vec<String> {
    let paths: HashSet<&str> = files.iter().map(String::as_str).collect();
    let names: HashSet<&str> = files.iter().filter_map(|file| file.rsplit('/').next()).collect();
    named_sources(attribution_md)
        .into_iter()
        .filter(|named| !paths.contains(named.as_str()) && (named.contains('/') || !names.contains(named.as_str())))
        .collect()
}

pub fn run(root: &Path) -> Result<(), String> {
    let files = crate::repo_files(root)?;
    let md = std::fs::read_to_string(root.join("ATTRIBUTION.md")).map_err(|e| format!("ATTRIBUTION.md: {e}"))?;
    let miss = missing(&files, &md);
    let gone = gone_sources(&files, &md);
    let mut problems = Vec::new();
    if !miss.is_empty() {
        problems.push(format!("{} asset file(s) lack an ATTRIBUTION.md row (author, source, licence):\n  {}", miss.len(), miss.join("\n  ")));
    }
    if !gone.is_empty() {
        let list = gone.join("\n  ");
        problems.push(format!(
            "ATTRIBUTION.md names {} Rust file(s) that the repository does not have (was one moved or renamed?):\n  {list}",
            gone.len()
        ));
    }
    if !problems.is_empty() {
        return Err(problems.join("\n"));
    }
    let assets = files.iter().filter(|f| is_asset(f)).count();
    println!(
        "assets: all {assets} asset files attributed in ATTRIBUTION.md, and the {} Rust files its rows name are there",
        named_sources(&md).len()
    );
    Ok(())
}
