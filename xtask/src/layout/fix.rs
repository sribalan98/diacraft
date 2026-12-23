//! Rewriting a file in the order of section 3: its items put together again, formatted by rustfmt, and checked to hold what it held.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::layout::items::{self, Item, Kind, MOST_BYTES, Refusal, Scan};
use crate::layout::{order, report};
use crate::release::brands::rust_lexer::rust_spans;

/// What the fixer did with a text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fixed {
    Unchanged,
    Reordered(String),
}

/// What the fixer did with a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Unchanged,
    Reordered,
    /// The file is one the order does not apply to.
    Skipped(&'static str),
    Refused(Refusal),
}

/// Formats one Rust text.
pub type Format<'a> = dyn Fn(&str) -> Result<String, String> + 'a;

/// Whether two items of one kind may sit on lines next to each other.
fn compact(previous: &Item, next: &Item, text: &str) -> bool {
    let one_line = |item: &Item| text.get(item.code.clone()).is_some_and(|code| !code.contains('\n'));
    previous.kind == next.kind
        && match next.kind {
            Kind::Use | Kind::Mod => previous.public == next.public,
            Kind::Const | Kind::Alias | Kind::MacroCall => one_line(previous) && one_line(next),
            _ => false,
        }
}

/// The white space between two items of the result. `adjacent` says that they were next to each other in the source.
fn separator(text: &str, previous: &Item, next: &Item, adjacent: bool) -> &'static str {
    // Comment lines that trail the previous item, or lead the next one, need a blank line to say whose they are.
    let trails = text.get(previous.code.end..previous.span.end).is_some_and(|rest| rest.contains('\n'));
    let lead = text.get(next.span.start..next.code.start).unwrap_or_default();
    let leads = lead.starts_with('/') && !lead.starts_with("///") && !lead.starts_with("/**");
    let blank = adjacent && text.get(previous.span.end..next.span.start).is_some_and(|gap| gap.matches('\n').count() > 1);
    let joined = match (adjacent, previous.kind) {
        (true, Kind::Preamble) => !blank,
        (true, _) => !blank && compact(previous, next, text),
        (false, _) => matches!(next.kind, Kind::Use | Kind::Mod) && compact(previous, next, text),
    };
    if joined && !trails && !leads { "\n" } else { "\n\n" }
}

/// The items of `scan` in `order`, each with its comments, and the file's last comments after them.
fn assemble(text: &str, scan: &Scan, order: &[usize]) -> String {
    let mut out = String::with_capacity(text.len() + order.len());
    let mut previous: Option<usize> = None;
    for &index in order {
        let Some(item) = scan.items.get(index) else { continue };
        if let Some((p, last)) = previous.and_then(|p| scan.items.get(p).map(|item| (p, item))) {
            out.push_str(separator(text, last, item, p + 1 == index));
        }
        out.push_str(text.get(item.span.clone()).unwrap_or_default().trim_end());
        previous = Some(index);
    }
    let footer = text.get(scan.footer..).unwrap_or_default().trim_end();
    if !footer.is_empty() {
        out.push_str("\n\n");
        out.push_str(footer);
    }
    out.push('\n');
    out
}

/// The bytes of `text` that are not white space or a comma, sorted: what a reorder and rustfmt leave as they are.
fn content(text: &str) -> Vec<u8> {
    let mut bytes: Vec<u8> = text.bytes().filter(|b| !b.is_ascii_whitespace() && *b != b',').collect();
    bytes.sort_unstable();
    bytes
}

/// The lines of the comments of `text`, trimmed, sorted.
fn comments(text: &str) -> Vec<&str> {
    let spans = rust_spans(text.as_bytes());
    let mut lines: Vec<&str> = spans.comments.iter().filter_map(|&(a, b)| text.get(a..b)).flat_map(str::lines).map(str::trim).collect();
    lines.sort_unstable();
    lines
}

/// Fails when `formatted` does not hold what `original` held, or would be reordered again.
pub fn check(original: &str, formatted: &str) -> Result<(), String> {
    let before = items::scan(original).map_err(|r| format!("the text does not read: {r}"))?;
    let after = items::scan(formatted).map_err(|r| format!("the result does not read: {r}"))?;
    let kinds = |scan: &Scan| {
        let mut kinds: Vec<&str> = scan.items.iter().map(|i| i.kind.word()).collect();
        kinds.sort_unstable();
        kinds
    };
    if kinds(&before) != kinds(&after) {
        return Err("the result does not hold the same items".to_owned());
    }
    if comments(original) != comments(formatted) {
        return Err("the result does not hold the same comments".to_owned());
    }
    if content(original) != content(formatted) {
        return Err("the result does not hold the same code".to_owned());
    }
    let order = order::plan(&after).map_err(|r| format!("the result is refused: {r}"))?;
    if !order.iter().copied().eq(0..after.items.len()) {
        return Err("the result would be reordered again".to_owned());
    }
    Ok(())
}

/// `text` with its items in the order of section 3, formatted by `format`. A text already in order is left as it is.
pub fn fix_text(text: &str, format: &Format) -> Result<Fixed, Refusal> {
    let scan = items::scan(text)?;
    let order = order::plan(&scan)?;
    if order.iter().copied().eq(0..scan.items.len()) {
        return Ok(Fixed::Unchanged);
    }
    let whole = |why: String| Refusal { line: 1, why };
    let formatted = format(&assemble(text, &scan, &order)).map_err(|why| whole(format!("rustfmt: {why}")))?;
    check(text, &formatted).map_err(whole)?;
    Ok(Fixed::Reordered(formatted))
}

/// rustfmt with the settings of `root` on standard input, which formats one text and touches no file.
pub fn rustfmt(root: &Path) -> impl Fn(&str) -> Result<String, String> + use<> {
    let config = root.join("rustfmt.toml");
    move |text| {
        let program = std::env::var_os("RUSTFMT").unwrap_or_else(|| "rustfmt".into());
        let mut child = Command::new(program)
            .args(["--edition", "2024", "--emit", "stdout", "--quiet", "--config-path"])
            .arg(&config)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("cannot start: {e}"))?;
        let mut input = child.stdin.take().ok_or("has no standard input")?;
        // The input is written from another thread, so that a full output pipe cannot stop both sides.
        let output = std::thread::scope(|scope| {
            let writer = scope.spawn(move || input.write_all(text.as_bytes()));
            let output = child.wait_with_output();
            writer.join().map_err(|_| "the writer of the input stopped".to_owned())?.map_err(|e| format!("cannot write the input: {e}"))?;
            output.map_err(|e| format!("cannot read the output: {e}"))
        })?;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
        }
        String::from_utf8(output.stdout).map_err(|_| "wrote text that is not UTF-8".to_owned())
    }
}

/// The fixer on the file at `path`. A file that is refused is left as it was; the new text replaces the old one in one step.
pub fn fix_file(path: &Path, format: &Format) -> Result<Outcome, String> {
    let name = path.to_string_lossy().replace('\\', "/");
    if path.extension().is_none_or(|e| e != "rs") {
        return Err(format!("{name}: not a Rust file"));
    }
    if report::is_fuzz(&name) {
        return Ok(Outcome::Skipped("under fuzz/"));
    }
    let size = std::fs::metadata(path).map_err(|e| format!("{name}: cannot read: {e}"))?.len();
    let refused = |why: &str| Ok(Outcome::Refused(Refusal { line: 1, why: why.to_owned() }));
    if size > MOST_BYTES as u64 {
        return refused("is larger than the fixer reads");
    }
    let Ok(text) = String::from_utf8(std::fs::read(path).map_err(|e| format!("{name}: cannot read: {e}"))?) else {
        return refused("is not valid UTF-8");
    };
    if report::is_generated(&text) {
        return Ok(Outcome::Skipped("generated"));
    }
    match fix_text(&text, format) {
        Err(refusal) => Ok(Outcome::Refused(refusal)),
        Ok(Fixed::Unchanged) => Ok(Outcome::Unchanged),
        Ok(Fixed::Reordered(new)) => {
            let draft = path.with_extension("rs.reordering");
            std::fs::write(&draft, new).map_err(|e| format!("{name}: cannot write: {e}"))?;
            std::fs::rename(&draft, path).map_err(|e| format!("{name}: cannot replace: {e}"))?;
            Ok(Outcome::Reordered)
        }
    }
}

/// `cargo xtask layout --fix-order FILE...`: fails when a file is refused, after it has done the others.
pub fn run(root: &Path, files: &[&str]) -> Result<(), String> {
    let format = rustfmt(root);
    let (mut reordered, mut unchanged, mut skipped, mut refused) = (0usize, 0usize, 0usize, 0usize);
    for file in files {
        match fix_file(Path::new(file), &format)? {
            Outcome::Reordered => {
                reordered += 1;
                println!("{file}: reordered");
            }
            Outcome::Unchanged => unchanged += 1,
            Outcome::Skipped(why) => {
                skipped += 1;
                println!("{file}: skipped ({why})");
            }
            Outcome::Refused(refusal) => {
                refused += 1;
                println!("{file}: refused, left as it was: {refusal}");
            }
        }
    }
    println!("layout --fix-order: {reordered} reordered, {unchanged} unchanged, {skipped} skipped, {refused} refused");
    if refused == 0 { Ok(()) } else { Err(format!("{refused} file(s) refused")) }
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/layout/fix/tests.rs"]
mod tests;
