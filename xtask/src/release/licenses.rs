//! `cargo xtask licenses`: the notices that go with DiaCraft's programs, one file for each entry of [`policy::OUTPUTS`].
//!
//! The permissive licences of the crates the programs are built from ask that their notices and texts travel with the programs. A file lists every
//! crate of its builds, with its licence, the licence DiaCraft uses it under, and every licence and notice text once. docs/development.md, "Files a
//! command writes", says where the crates come from and what `--check` fails for.
//!
//! [`gather`] asks cargo, [`assemble`] decides and collects, [`render`] writes, [`packs`] adds the language packs, and [`policy`], [`spdx`],
//! [`classify`] and [`files`] hold what they need.

pub mod assemble;
pub mod classify;
pub mod files;
pub mod gather;
pub mod packs;
pub mod policy;
pub mod render;
pub mod spdx;

use std::collections::BTreeSet;
use std::path::Path;

use assemble::{Assembly, Inputs, assemble_with};
use policy::{OUTPUTS, Output};

/// The usage line.
const USAGE: &str = "usage: cargo xtask licenses [--check]";

/// Runs the command.
pub fn run(root: &Path, args: &[&str]) -> Result<(), String> {
    match args {
        [] => write(root),
        ["--check"] => check(root),
        _ => Err(USAGE.to_owned()),
    }
}

/// The notices for one file of `OUTPUTS`: the builds of its platforms alone.
pub fn notices_for(inputs: &Inputs, output: &Output) -> Result<(String, Assembly), Vec<String>> {
    let part = inputs.only(output.triples);
    if part.builds.is_empty() {
        return Err(vec![format!("{}: none of its platforms ({}) has a build", output.file, output.triples.join(", "))]);
    }
    notices_with(&part, output.checks_lists)
}

fn notices_with(inputs: &Inputs, check_lists: bool) -> Result<(String, Assembly), Vec<String>> {
    let assembly = assemble_with(inputs, check_lists);
    if !assembly.problems.is_empty() {
        return Err(assembly.problems);
    }
    Ok((render::render(&assembly, &inputs.builds), assembly))
}

/// The entries of the lists of `policy.rs` whose crate none of the `assemblies` holds, which must be those of every output: a crate may be built for one
/// file alone, so the check of one file cannot tell.
pub fn entries_of_crates_in_no_build<'a>(assemblies: impl IntoIterator<Item = &'a Assembly>) -> Vec<String> {
    let crates: BTreeSet<&str> = assemblies.into_iter().flat_map(|a| a.entries.iter().map(|entry| entry.name.as_str())).collect();
    policy::listed_crates()
        .into_iter()
        .filter(|(_, krate)| !crates.contains(krate))
        .map(|(list, krate)| format!("xtask/src/release/licenses/policy.rs: {list} names {krate}, which is in no build: remove the entry"))
        .collect()
}

fn problems_text(file: &str, problems: &[String]) -> String {
    format!("{} problem(s) with the third-party licences of {file}:\n  - {}", problems.len(), problems.join("\n  - "))
}

/// Prints what the notices hold, for each platform.
fn summary(assembly: &Assembly, inputs: &Inputs, file: &str) {
    for c in render::counts(assembly, &inputs.builds) {
        let programs: Vec<String> = c.programs.iter().map(|(p, n)| format!("{p} {n}")).collect();
        println!("licenses: {file}: {:<24} {} crates ({}), {} licences, {} texts", c.label, c.together, programs.join(", "), c.licences, c.texts);
    }
    println!(
        "licenses: {file}: {} crates in all, {} texts, {} of DiaCraft's own crates left out",
        assembly.entries.len(),
        assembly.texts.len(),
        assembly.own.len()
    );
    if !assembly.warnings.is_empty() {
        let names: Vec<&str> = assembly.warnings.iter().map(|w| w.split(':').next().unwrap_or(w)).collect();
        println!(
            "licenses: {file}: {} licence files are none of the licences this tool knows (a short COPYRIGHT or COPYING note, a notice of a licence): they are listed as they are ({})",
            names.len(),
            names.join("; ")
        );
    }
}

/// The language packs of the table, checked: a licence a download may not carry stops the command.
fn language_packs(root: &Path) -> Result<Vec<packs::Pack>, String> {
    let rows = packs::read(root)?;
    let problems = packs::problems(&rows);
    if problems.is_empty() { Ok(rows) } else { Err(problems_text(packs::TABLE, &problems)) }
}

/// The notices of one file of `OUTPUTS`, with the language packs in the one the desktop downloads carry.
fn made(inputs: &Inputs, output: &Output, rows: &[packs::Pack]) -> Result<(String, Assembly), String> {
    let (text, assembly) = notices_for(inputs, output).map_err(|p| problems_text(output.file, &p))?;
    let text = if output.language_packs { packs::with_packs(&text, render::next_section(&assembly), rows)? } else { text };
    Ok((text, assembly))
}

fn write(root: &Path) -> Result<(), String> {
    let rows = language_packs(root)?;
    let inputs = gather::inputs(root)?;
    // Every file is made before one is written, so that a list entry no build has a use for stops the command with the files as they were.
    let all: Vec<(&Output, String, Assembly)> =
        OUTPUTS.iter().map(|output| made(&inputs, output, &rows).map(|(text, assembly)| (output, text, assembly))).collect::<Result<_, _>>()?;
    let unused = entries_of_crates_in_no_build(all.iter().map(|(_, _, assembly)| assembly));
    if !unused.is_empty() {
        return Err(unused.join("\n"));
    }
    for (output, text, assembly) in all {
        let path = root.join(output.file);
        std::fs::write(&path, &text).map_err(|e| format!("{}: {e}", path.display()))?;
        summary(&assembly, &inputs.only(output.triples), output.file);
        println!("licenses: wrote {} ({} bytes)", output.file, text.len());
    }
    Ok(())
}

fn check(root: &Path) -> Result<(), String> {
    let rows = language_packs(root)?;
    let inputs = gather::inputs(root)?;
    // Every file is looked at before the first failure is told, so that one run shows what is out of date.
    let mut failures = Vec::new();
    let mut assemblies = Vec::new();
    for output in OUTPUTS {
        let (text, assembly) = match made(&inputs, output, &rows) {
            Ok(made) => made,
            Err(problem) => {
                failures.push(problem);
                continue;
            }
        };
        summary(&assembly, &inputs.only(output.triples), output.file);
        assemblies.push(assembly);
        let path = root.join(output.file);
        let have = match std::fs::read_to_string(&path) {
            Ok(have) => have,
            Err(e) => {
                failures.push(format!("{}: {e} (make it with `cargo xtask licenses`)", path.display()));
                continue;
            }
        };
        if have != text {
            failures.push(format!(
                "{} is not what Cargo.lock and the crates' files say now ({} bytes kept, {} bytes made): run `cargo xtask licenses` and commit the file",
                output.file,
                have.len(),
                text.len()
            ));
            continue;
        }
        println!("licenses: {} is current", output.file);
    }
    // Of every file or of none: a file that could not be made leaves its builds' crates out.
    if assemblies.len() == OUTPUTS.len() {
        failures.extend(entries_of_crates_in_no_build(&assemblies));
    }
    if failures.is_empty() { Ok(()) } else { Err(failures.join("\n")) }
}
