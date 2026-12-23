//! `diacraft-cli roundtrip` and `diacraft-cli compare` for an OpenDocument drawing.
//!
//! `roundtrip` reads the package (`diacraft_odg::Package`), writes it again with every entry copied as it is (`copy_unchanged`), and compares
//! the two part by part and element by element (`diff_packages`). What the copy rewrote or left out is said too (`copy_account`), so that
//! `file_identical` false always has a stated cause. `compare` is one call to `diff_packages`, so a harness can plant a difference and see it
//! named. A flat `.fodg` is read and written back by the crate's flat reader and writer ([`flat_run`]); `compare` says `flat_not_compared`.
//!
//! As for VSDX, no file content crosses into the line: a part is told by `diacraft_odg::part_label` (its name only when the format fixes it),
//! an element or attribute only by the label the comparison resolves against the names the specs record, else `(unlisted)`, a place among
//! siblings by a number, and an error by its class.

use std::path::Path;

use diacraft_engine::file::{SaveError, read_file, save_file};
use diacraft_odg::package::Package;
use diacraft_odg::{
    CopyAccount, ElementPath, Form, Limits, OdgError, OriginalPackage, PackageDiff, PartDiff, ReadReport, Variant, WriteOptions, copy_account,
    copy_unchanged, diff_packages, part_label, read, sniff, write_with,
};
use serde_json::{Value, json};

use super::{MOST_LISTED, line, sha256_hex};
use crate::args::{CompareArgs, RoundtripArgs};
use crate::{Failure, write_line};

/// Whether the file is an OpenDocument drawing for the round trip: by its extension (`.odg`, `.otg`, `.fodg`, in any case), or by what its
/// bytes say they are.
pub fn is_odg(path: &Path, bytes: &[u8]) -> bool {
    let extension = path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase);
    matches!(extension.as_deref(), Some("odg" | "otg" | "fodg")) || sniff(bytes).is_some()
}

/// A fixed word for why a save could not be written.
fn save_word(e: &SaveError) -> &'static str {
    match e {
        SaveError::NoFolder => "no_folder",
        SaveError::Denied => "denied",
        SaveError::NotAFile => "not_a_file",
        SaveError::Link => "link",
        SaveError::DanglingLink => "dangling_link",
        SaveError::DiskFull => "disk_full",
        // A file kept in memory (the browser's): the command line never writes one, and the word is for the match to be whole.
        SaveError::NoRoom => "no_room",
        SaveError::Failed => "failed",
        // The command line puts no roots in force, so it is never refused by one; the word is for the match to be whole.
        SaveError::Refused(_) => "not_granted",
    }
}

/// The most bytes of a file read: the package cap, and room for the directory and what is not counted.
fn file_cap(limits: &Limits) -> u64 {
    limits.container.max_package_bytes.saturating_add(64 << 20)
}

pub fn run(args: &RoundtripArgs, bytes: &[u8]) -> Result<(), Failure> {
    let limits = Limits::default();
    let sha256 = sha256_hex(bytes);
    let mut report = json!({ "sha256": sha256, "bytes": bytes.len(), "format": "odg" });
    if Form::of(bytes) == Form::Flat {
        return flat_run(args, bytes, &limits, report);
    }
    let package = match Package::read(bytes, &limits) {
        Ok(package) => package,
        Err(e) => {
            report["opened"] = json!(false);
            report["refusal"] = json!({ "class": e.class() });
            return write_line(&line(&report)?);
        }
    };
    let variant = package.variant();
    report["variant"] = json!(variant.map(Variant::extension));
    report["opened"] = json!(true);
    report["read"] = read_report(&package);
    // The package holds every part inflated and two trees: none of it is needed past its report.
    drop(package);
    if args.shift.is_some() {
        // This trip copies the package and opens no drawing, so there is no shape to move: it is an unedited one, and says so.
        report["moved"] = json!({ "error": "not_supported" });
    }
    let want = variant.unwrap_or(Variant::Drawing).extension();
    let extension = Path::new(&args.out).extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase);
    if extension.as_deref() != Some(want) {
        report["saved"] = json!(false);
        report["save_error"] = json!({ "error": "other_type", "want": want });
        return write_line(&line(&report)?);
    }
    let copy = match copy_unchanged(bytes, &limits) {
        Ok(copy) => copy,
        Err(e) => {
            report["saved"] = json!(false);
            report["save_error"] = json!({ "error": "failed", "class": e.class() });
            return write_line(&line(&report)?);
        }
    };
    if let Err(e) = save_file(Path::new(&args.out), &copy, None) {
        report["saved"] = json!(false);
        report["save_error"] = json!({ "error": save_word(&e) });
        return write_line(&line(&report)?);
    }
    drop(copy);
    report["saved"] = json!(true);
    let after = read_file(Path::new(&args.out), file_cap(&limits)).map_err(|e| Failure::Message(format!("cannot read what was saved: {e}")))?;
    report["out_bytes"] = json!(after.len());
    report["file_identical"] = json!(after == bytes);
    match copy_account(bytes, &limits) {
        Ok(account) => copy_report(&mut report, &account),
        Err(e) => report["bytes_dropped"] = json!({ "count": null, "class": e.class() }),
    }
    report["saved_read"] = match Package::read(&after, &limits) {
        Ok(saved) => read_report(&saved),
        Err(e) => json!({ "reads_back": false, "class": e.class() }),
    };
    compared(&mut report, bytes, &after, &limits);
    write_line(&line(&report)?)
}

/// What a person may be told of a flat drawing read: counts, flags, and the class of each warning (never its words). `pages` is how many pages the drawing has.
fn flat_read_report(pages: usize, report: &ReadReport) -> Value {
    let classes: Vec<&'static str> = report.warning_counts.keys().copied().take(MOST_LISTED).collect();
    json!({
        "reads_back": true,
        "form": "flat",
        "pages": pages,
        "has_macros": report.macros,
        "linked_pictures": report.linked_pictures,
        "warning_count": report.warning_counts.values().sum::<u64>(),
        "warnings": classes,
    })
}

/// The fields of a flat file's line that say what it is: `form`, and either `opened: true` with `variant` and `read`, or `opened: false` with the class of the refusal.
/// Nothing of the file's content: counts and classes. Whether the file was read.
fn flat_about(bytes: &[u8], limits: &Limits, about: &mut Value) -> bool {
    about["form"] = json!("flat");
    match read(bytes, limits) {
        Ok((doc, report)) => {
            about["opened"] = json!(true);
            about["variant"] = json!(report.variant.map(Variant::extension));
            about["read"] = flat_read_report(doc.pages.len(), &report);
            true
        }
        Err(e) => {
            flat_refused(about, &e);
            false
        }
    }
}

/// The fields of a line for a flat file the reader refused: its `form`, `opened: false` and the class of the refusal, and nothing of the file.
fn flat_refused(about: &mut Value, e: &OdgError) {
    about["form"] = json!("flat");
    about["opened"] = json!(false);
    about["refusal"] = json!({ "class": e.class() });
}

/// `roundtrip` of a flat drawing: read with the `odg` crate's reader, and written again through its flat writer with nothing edited, which is the
/// file's own bytes, so the line says whether `--out` is the same file. `--out` must be a flat file's name (`.fodg`): a flat document is not written
/// under another type's name. There is no package to copy and no part to compare, and `--move` cannot be honoured.
fn flat_run(args: &RoundtripArgs, bytes: &[u8], limits: &Limits, mut report: Value) -> Result<(), Failure> {
    let (doc, read_report) = match read(bytes, limits) {
        Ok(read) => read,
        Err(e) => {
            flat_refused(&mut report, &e);
            return write_line(&line(&report)?);
        }
    };
    report["form"] = json!("flat");
    report["opened"] = json!(true);
    report["variant"] = json!(read_report.variant.map(Variant::extension));
    report["read"] = flat_read_report(doc.pages.len(), &read_report);
    if args.shift.is_some() {
        report["moved"] = json!({ "error": "not_supported" });
    }
    let extension = Path::new(&args.out).extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase);
    if extension.as_deref() != Some("fodg") {
        report["saved"] = json!(false);
        report["save_error"] = json!({ "error": "other_type", "want": "fodg" });
        return write_line(&line(&report)?);
    }
    let original = OriginalPackage { bytes, index: &read_report.index };
    let written = match write_with(&doc, Some(&original), &WriteOptions::default()) {
        Ok(written) => written,
        Err(e) => {
            report["saved"] = json!(false);
            report["save_error"] = json!({ "error": "failed", "class": e.class() });
            return write_line(&line(&report)?);
        }
    };
    if let Err(e) = save_file(Path::new(&args.out), &written.bytes, None) {
        report["saved"] = json!(false);
        report["save_error"] = json!({ "error": save_word(&e) });
        return write_line(&line(&report)?);
    }
    report["saved"] = json!(true);
    report["out_bytes"] = json!(written.bytes.len());
    report["file_identical"] = json!(written.bytes == bytes);
    report["saved_read"] = match read(&written.bytes, limits) {
        Ok((saved, saved_report)) => flat_read_report(saved.pages.len(), &saved_report),
        Err(e) => json!({ "reads_back": false, "class": e.class() }),
    };
    write_line(&line(&report)?)
}

/// `compare FIRST SECOND`: each file's hash and read, and what differs between them.
pub fn compare(args: &CompareArgs) -> Result<(), Failure> {
    let limits = Limits::default();
    let from_disk = |path: &str| read_file(Path::new(path), file_cap(&limits)).map_err(|e| Failure::Message(format!("cannot read the file: {e}")));
    let (first, second) = (from_disk(&args.first)?, from_disk(&args.second)?);
    let mut report = json!({ "format": "odg" });
    let mut opened = true;
    let mut flat = false;
    for (side, bytes) in [("first", &first), ("second", &second)] {
        let sha256 = sha256_hex(bytes);
        let mut about = json!({ "sha256": sha256, "bytes": bytes.len() });
        if Form::of(bytes) == Form::Flat {
            flat = true;
            opened &= flat_about(bytes, &limits, &mut about);
            report[side] = about;
            continue;
        }
        match Package::read(bytes, &limits) {
            Ok(package) => {
                about["opened"] = json!(true);
                about["variant"] = json!(package.variant().map(Variant::extension));
                about["read"] = read_report(&package);
            }
            Err(e) => {
                opened = false;
                about["opened"] = json!(false);
                about["refusal"] = json!({ "class": e.class() });
            }
        }
        report[side] = about;
    }
    if opened && flat {
        // A flat drawing is one XML document: it has no parts, and the comparison is of two packages' parts and elements.
        report["parts"] = json!({ "comparable": false, "class": "flat_not_compared" });
    } else if opened {
        compared(&mut report, &first, &second, &limits);
    }
    write_line(&line(&report)?)
}

/// The comparison's fields of a report: `parts_identical`, `parts` and `element_diff`, or `parts.comparable: false` with the class.
fn compared(report: &mut Value, first: &[u8], second: &[u8], limits: &Limits) {
    match diff_packages(first, second, limits) {
        Ok(diff) => {
            report["parts_identical"] = json!(parts_identical(&diff));
            report["parts"] = parts_report(&diff);
            report["element_diff"] = element_report(&diff);
        }
        Err(e) => report["parts"] = json!({ "comparable": false, "class": e.class() }),
    }
}

/// What the copy rewrote and left out: `bytes_dropped` (its `count`, and under `reasons` the bytes of each reason that
/// has any, by the container's fixed word), `headers_rewritten` (entries copied under headers written anew) and `rows_reordered`. The copy
/// is the file, byte for byte, exactly when all three say nothing; counts and words only.
fn copy_report(report: &mut Value, account: &CopyAccount) {
    let reasons: serde_json::Map<String, Value> =
        account.dropped.reasons().into_iter().filter(|&(_, bytes)| bytes > 0).map(|(word, bytes)| (word.to_owned(), json!(bytes))).collect();
    report["bytes_dropped"] = json!({ "count": account.dropped.total(), "reasons": reasons });
    report["headers_rewritten"] = json!(account.rewritten);
    report["rows_reordered"] = json!(account.rows_reordered);
}

/// The classes of `warnings`, each once, in the order first told.
fn warning_classes(warnings: &[diacraft_odg::Warning]) -> Vec<&'static str> {
    let mut classes: Vec<&'static str> = Vec::new();
    for warning in warnings {
        let class = warning.class();
        if !classes.contains(&class) {
            classes.push(class);
        }
    }
    classes
}

/// What a person may be told of a package read: counts, flags, and the class of each warning (never its words).
fn read_report(package: &Package) -> Value {
    let classes = warning_classes(package.warnings());
    json!({
        "reads_back": true,
        "files": package.parts().count(),
        "folders": package.folders().count(),
        "manifest_rows": package.manifest().entries.len(),
        "mimetype_regular": package.mimetype_regular(),
        "signed": package.signed(),
        "has_macros": package.has_macros(),
        "warning_count": package.warnings().len(),
        "warnings": classes.into_iter().take(MOST_LISTED).collect::<Vec<_>>(),
    })
}

/// Every file of the one package is a file of the other with the same bytes.
fn parts_identical(diff: &PackageDiff) -> bool {
    diff.parts.is_empty() && diff.bytes_only.is_empty() && diff.unparsed.is_empty() && diff.added.is_empty() && diff.removed.is_empty()
}

/// Part names as a person may see them, the first [`MOST_LISTED`].
fn labels<'a>(names: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    names.take(MOST_LISTED).map(part_label).collect()
}

fn parts_report(diff: &PackageDiff) -> Value {
    let headers: Vec<Value> =
        diff.headers_changed.iter().take(MOST_LISTED).map(|h| json!({ "part": part_label(&h.name), "fields": h.fields })).collect();
    json!({
        "identical": diff.identical,
        "element_changed": labels(diff.parts.iter().map(|p| p.part.as_str())),
        "element_changed_count": diff.parts.len(),
        "bytes_only": labels(diff.bytes_only.iter().map(String::as_str)),
        "bytes_only_count": diff.bytes_only.len(),
        "unparsed": diff.unparsed.iter().take(MOST_LISTED).map(|u| json!({ "part": part_label(&u.part), "class": u.class })).collect::<Vec<_>>(),
        "added": labels(diff.added.iter().map(String::as_str)),
        "added_count": diff.added.len(),
        "removed": labels(diff.removed.iter().map(String::as_str)),
        "removed_count": diff.removed.len(),
        "methods_changed": labels(diff.methods_changed.iter().map(String::as_str)),
        "headers_changed": headers,
        "headers_changed_count": diff.headers_changed.len(),
        "order_changed": diff.order_changed,
    })
}

/// Element paths as a person may see them, by their labels, the first [`MOST_LISTED`].
fn paths(list: &[ElementPath]) -> Vec<&str> {
    list.iter().take(MOST_LISTED).map(|p| p.label.as_str()).collect()
}

fn part_report(part: &PartDiff) -> Value {
    let changed: Vec<Value> = part
        .changed
        .iter()
        .take(MOST_LISTED)
        .map(|c| {
            json!({
                "path": c.label,
                "attributes": c.attribute_labels,
                "attribute_count": c.attribute_count,
                "reordered": c.reordered,
                "text": c.text,
            })
        })
        .collect();
    let moved: Vec<Value> = part.moved.iter().take(MOST_LISTED).map(|m| json!({ "from": m.from.label, "to": m.to.label })).collect();
    let c = part.counts;
    json!({
        "part": part_label(&part.part),
        "counts": { "added": c.added, "removed": c.removed, "changed": c.changed, "moved": c.moved, "whitespace": c.whitespace },
        "added": paths(&part.added),
        "removed": paths(&part.removed),
        "changed": changed,
        "moved": moved,
        "whitespace": paths(&part.whitespace),
    })
}

fn element_report(diff: &PackageDiff) -> Value {
    json!({
        "parts_changed": diff.parts.len(),
        "parts": diff.parts.iter().take(MOST_LISTED).map(part_report).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
#[path = "../../../../unit-tests/apps/diacraft-cli/src/roundtrip/odg/tests.rs"]
mod tests;
