//! Why each character of a text is drawn in the face it is: a diagnostic of the font fallback, for a machine whose fonts we cannot see
//! (public issue 20). It reads fonts and prints; it writes nothing.
//!
//! ```text
//! cargo run --release -p diacraft-text --example explain_fonts -- [--family NAME] [--text TEXT] [--bundled-fonts] [--all]
//! ```
//!
//! It reads the machine's font folders as `diacraft-cli export` does (only the bundled faces with `--bundled-fonts`), lays the text out
//! in the family at 24 points, as a shape's text is laid out, and then, for each grapheme cluster of the text, prints:
//! - the family's face, how it was found (by name, a stand-in or a default), its file and index, and whether it draws the cluster;
//! - where it does not, every face the search for a fallback looks at, in the search's order, with its file, index and pass, what the
//!   search's own test made of it ([`FontDb::explain_cover`]), and, for each face whose `cmap` has the cluster, whether it holds pictures
//!   of glyphs and, for each character, its glyph, the kind of its outline, the outline's contours and their areas, and whether the face
//!   draws it. Faces whose `cmap` lacks the cluster are counted; `--all` lists them too;
//! - the face the rules choose, and the face the layout drew the cluster in. The two must be the same: `MISMATCH` says they are not.
//!
//! Defaults: `--family Arial`, `--text "OK ✔ NO ✘ END"`.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_fonts::{Face, FontDb, FontStyle, Outline, Verdict, is_ignorable};
use diacraft_text::{BlockFormat, CharFormat, ParaFormat, Run, lay_out};
use kurbo::{PathEl, Shape};
use unicode_segmentation::UnicodeSegmentation;

/// The most contours whose areas are printed for one glyph.
const MOST_CONTOURS: usize = 8;

struct Args {
    family: String,
    text: String,
    bundled: bool,
    all: bool,
}

fn args() -> Result<Args, String> {
    let mut a = Args { family: "Arial".to_owned(), text: "OK \u{2714} NO \u{2718} END".to_owned(), bundled: false, all: false };
    let mut it = std::env::args_os().skip(1).map(|s| s.to_string_lossy().into_owned());
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--family" => a.family = it.next().ok_or("--family needs a name")?,
            "--text" => a.text = it.next().ok_or("--text needs a text")?,
            "--bundled-fonts" => a.bundled = true,
            "--all" => a.all = true,
            other => return Err(format!("unknown argument {other:?}; see the example's documentation")),
        }
    }
    Ok(a)
}

fn code_points(chars: &[char]) -> String {
    chars.iter().map(|c| format!("U+{:04X}", u32::from(*c))).collect::<Vec<_>>().join(" ")
}

/// What a face's glyph for `c` is: its number, the kind of its outline, its contours and their areas, and whether the face draws it.
fn glyph_report(face: &Face, c: char) -> String {
    if !face.covers(c) {
        return format!("U+{:04X}: not in the cmap", u32::from(c));
    }
    let gid = face.glyph_for(c);
    let outline = face.outline_glyph(gid);
    let shape = match &outline {
        Outline::Drawn(path) => {
            let contours = path.elements().iter().filter(|e| matches!(e, PathEl::MoveTo(_))).count();
            let b = path.bounding_box();
            let areas: Vec<String> = outline.contour_areas(MOST_CONTOURS).iter().map(|a| format!("{a:.1}")).collect();
            format!(
                "drawn: {} path elements, {contours} contours, box ({:.0}, {:.0}) to ({:.0}, {:.0}), contour areas [{}]{}, ink {}",
                path.elements().len(),
                b.x0,
                b.y0,
                b.x1,
                b.y1,
                areas.join(", "),
                if contours > MOST_CONTOURS { " ..." } else { "" },
                yes(outline.has_ink()),
            )
        }
        Outline::Blank => "blank".to_owned(),
        Outline::Broken => "broken (unreadable)".to_owned(),
    };
    format!("U+{:04X}: glyph {gid}, outline {shape}; draws {}", u32::from(c), yes(face.draws(c)))
}

fn yes(b: bool) -> &'static str {
    if b { "yes" } else { "no" }
}

fn where_from(db: &FontDb, face: &Face) -> String {
    match db.file_of(face) {
        Some(path) => format!("{} #{}", path.display(), face.index()),
        None => format!("(in memory) #{}", face.index()),
    }
}

/// What a face holds: its picture tables, and every table its directory lists.
fn tables(face: &Face) -> String {
    let tags = face.table_tags();
    let pictures: Vec<&str> = tags.iter().map(String::as_str).filter(|t| ["sbix", "CBDT", "EBDT", "COLR", "SVG "].contains(t)).collect();
    format!("has pictures {} [{}]; tables: {}", yes(face.has_pictures()), pictures.join(" "), tags.join(" "))
}

fn main() -> std::process::ExitCode {
    let a = match args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("explain_fonts: {e}");
            return std::process::ExitCode::from(2);
        }
    };
    let db = if a.bundled { FontDb::bundled() } else { FontDb::system_and_bundled() };
    println!("DiaCraft {} font fallback explanation", env!("CARGO_PKG_VERSION"));
    println!(
        "database: {}, {} faces ({} built in from craft-fonts); folders: {:?}",
        if a.bundled { "bundled faces only" } else { "the machine's faces and the bundled ones" },
        db.face_count(),
        diacraft_fonts::test_support::craft_font_count(),
        if a.bundled { Vec::new() } else { diacraft_fonts::font_dirs() },
    );
    println!("text: {:?} in {:?}, 24 pt, regular", a.text, a.family);

    // The layout, as a shape's text is laid out: what the export draws and the SVG names.
    let format = CharFormat { font: a.family.clone(), size: 24.0 / 72.0, ..CharFormat::default() };
    let laid = lay_out(&[Run::new(a.text.clone(), Arc::new(format), Arc::new(ParaFormat::default()))], &BlockFormat::default(), Some(100.0), &db);
    let mut drawn_in: HashMap<usize, String> = HashMap::new();
    for run in laid.lines.iter().flat_map(|l| l.runs.iter()) {
        for g in &run.glyphs {
            drawn_in.entry(g.chars.start).or_insert_with(|| run.face.family().to_owned());
        }
    }
    println!("layout notes: {:?}", laid.notes);

    let resolved = db.resolve(&a.family, FontStyle::default());
    let named = resolved.face.clone();
    println!("the family's face: {} {} ({:?}), {}; {}", named.family(), named.style_name(), resolved.kind, where_from(&db, &named), tables(&named));

    let mut seen: Vec<Vec<char>> = Vec::new();
    let mut at = 0usize;
    for cluster in a.text.graphemes(true) {
        let chars: Vec<char> = cluster.chars().collect();
        let start = at;
        at += chars.len();
        let wanted: Vec<char> = chars.iter().copied().filter(|c| !is_ignorable(*c)).collect();
        if wanted.is_empty() || seen.contains(&wanted) {
            continue;
        }
        seen.push(wanted.clone());
        println!();
        println!("cluster {cluster:?} ({}) at character {start}", code_points(&chars));
        for c in &wanted {
            println!("  in the family's face: {}", glyph_report(&named, *c));
        }
        let layout_face = drawn_in.get(&start).cloned().unwrap_or_else(|| "(no glyph)".to_owned());
        let chosen = if wanted.iter().all(|c| named.draws(*c)) {
            println!("  route: the family's face draws it (no fallback search)");
            named.family().to_owned()
        } else {
            explain_search(&db, &wanted, a.all).unwrap_or_else(|| {
                println!("  no face draws it: the family's face keeps it, and the layout counts it as MissingGlyphs");
                named.family().to_owned()
            })
        };
        let agree = if chosen == layout_face { "same" } else { "MISMATCH" };
        println!("  chosen by the rules: {chosen}; drawn by the layout in: {layout_face} ({agree})");
    }
    std::process::ExitCode::SUCCESS
}

/// Print the search for a face that draws `wanted`, face by face, and give the family of the face it takes.
fn explain_search(db: &FontDb, wanted: &[char], all: bool) -> Option<String> {
    let trace = db.explain_cover(wanted);
    println!("  route: the fallback search (passes Declared, Silent, Denied; within each the catalogue's order)");
    let mut lacking = 0usize;
    for (n, step) in trace.steps.iter().enumerate() {
        let quiet = matches!(step.verdict, Verdict::Lacks | Verdict::Unreadable);
        if quiet && !all {
            lacking += 1;
            continue;
        }
        let file = step.file.as_ref().map_or_else(|| "(in memory)".to_owned(), |p| p.display().to_string());
        let mark = if trace.chosen == Some(n) { "  <- CHOSEN" } else { "" };
        println!("  #{n} [{:?}] {} {} ({:?}) {file} #{}: {:?}{mark}", step.pass, step.family, step.style, step.origin, step.index, step.verdict);
        if let Some(face) = &step.face {
            println!("      {}", tables(face));
            for c in wanted {
                println!("      {}", glyph_report(face, *c));
            }
        }
    }
    if lacking > 0 {
        println!("  ({lacking} more faces lack the cluster or have no readable cmap; --all lists them)");
    }
    let chosen = trace.chosen.and_then(|i| trace.steps.get(i)).map(|s| s.family.clone());
    // The search proper, which remembers its answer, must agree with the trace.
    let searched = db.covering(wanted).map(|f| f.family().to_owned());
    if searched != chosen {
        println!("  MISMATCH: covering_checked answers {searched:?}, the trace {chosen:?}");
    }
    chosen
}
