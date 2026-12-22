//! `cargo xtask previews [--check]`: the pictures of the templates on the New screen, drawn from their recipes by the generator
//! `apps/diacraft-stencil-gen` (`previews`).
//!
//! The generator runs through cargo, as xtask depends on no engine crate. It is built with no `CRAFT_FONTS_DIR`: the pictures draw no words, and
//! nothing else of them depends on the machine's fonts. docs/development.md, "Files a command writes", says how a recipe's author works.

use std::path::Path;

const USAGE: &str = "usage: cargo xtask previews [--check]";
/// The generator's package.
const GENERATOR: &str = "diacraft-stencil-gen";
/// The recipes, from the repository root: beside the template catalogue.
pub const RECIPES: &str = "crates/engine/src/template/previews.txt";
/// The folder of the pictures, from the repository root.
pub const PICTURES: &str = "crates/ui-egui/previews";
/// The table the window reads the pictures from, from the repository root.
pub const TABLE: &str = "crates/ui-egui/src/backstage/template_previews/table.rs";

/// What the arguments ask for.
#[derive(Debug, PartialEq, Eq)]
pub enum Mode {
    /// With no flag: each recipe of [`RECIPES`] is drawn into `<template>.png` of [`PICTURES`], the pictures no recipe draws are taken away, and
    /// [`TABLE`] is written. Nothing is written when the pictures together pass the cap of the generator (600,000 bytes).
    Write,
    /// `--check`, a step of `ci`: nothing is written. It fails, naming each, on a picture that is missing or stale (another picture than its recipe
    /// draws, within a shade of the renderer's soft edges), a picture no recipe draws, a table that is not the recipes' (a changed recipe has another
    /// digest), and pictures past the cap.
    Check,
}

/// The mode the arguments name.
pub fn parse(args: &[&str]) -> Result<Mode, String> {
    match args {
        [] => Ok(Mode::Write),
        ["--check"] => Ok(Mode::Check),
        _ => Err(USAGE.into()),
    }
}

/// The arguments the generator is run with for `mode`, the repository at `root`.
pub fn generator_args(root: &Path, mode: &Mode) -> Vec<String> {
    let at = |rel: &str| root.join(rel).display().to_string();
    let folder = match mode {
        Mode::Write => "--out",
        Mode::Check => "--check",
    };
    ["previews", "--recipes", &at(RECIPES), folder, &at(PICTURES), "--table", &at(TABLE)].iter().map(|s| (*s).to_owned()).collect()
}

pub fn run(args: &[&str]) -> Result<(), String> {
    let mode = parse(args)?;
    let mut command = crate::cargo();
    command.args(["run", "--locked", "-p", GENERATOR, "--"]).args(generator_args(&crate::root(), &mode)).env_remove("CRAFT_FONTS_DIR");
    let what = match mode {
        Mode::Write => format!("cargo run -p {GENERATOR} -- previews (writes {PICTURES} and {TABLE})"),
        Mode::Check => format!("cargo run -p {GENERATOR} -- previews --check {PICTURES}"),
    };
    crate::run(command, &what)
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/generators/previews/tests.rs"]
mod tests;
