//! Where a program reads its language packs, and the packs of a real build read by the same code. The test of a real build is ignored: it needs the folder the packs
//! were laid out in (`bash packaging/language-packs.sh fetch FOLDER`), named by `DIACRAFT_LANGUAGE_PACKS_DIR`. Run it with `--run-ignored all`.

use std::path::{Path, PathBuf};
use std::process::Command;

use diacraft_proof::{Load, Source, Sources, State, installed_packs_dir};

use crate::support::{held, tag};

const TABLE: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../packaging/language-packs.txt"));

/// What the child test below prints before the folder.
const SAID: &str = "the packs of this program: ";

/// The locales of the table.
fn locales() -> Vec<&'static str> {
    TABLE.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).filter_map(|l| l.split('\t').next()).collect()
}

/// Every pack of the table gives its language a dictionary from the shipped folder. A locale whose language is served by another pack of the same language (the
/// engine's own choice of a regional dictionary) is printed, so that the report names it.
#[test]
#[ignore = "needs the laid-out language packs in DIACRAFT_LANGUAGE_PACKS_DIR"]
fn every_pack_of_the_table_is_read_from_the_folder() {
    let folder = PathBuf::from(std::env::var_os("DIACRAFT_LANGUAGE_PACKS_DIR").expect("DIACRAFT_LANGUAGE_PACKS_DIR names the folder of packs"));
    let _held = held();
    let sources = Sources::new(Load::Now);
    sources.set_folders(None, Some(folder.clone()));
    let mut not_their_own = Vec::new();
    for locale in locales() {
        let state = sources.load_now(&tag(locale));
        let State::Ready(Source::Shipped(dic)) = &state else {
            panic!("{locale}: {state:?}, {:?}", sources.load_error(&tag(locale)));
        };
        let pack = dic.parent().and_then(|p| p.file_name()).and_then(|n| n.to_str()).unwrap_or_default();
        if pack != locale {
            not_their_own.push(format!("{locale} reads {pack}"));
        }
    }
    println!("packs not read by their own locale: {not_their_own:?}");
    sources.set_folders(None, None);
}

#[test]
fn a_program_reads_the_packs_from_the_folder_the_variable_names() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("proof-shipped").join("named");
    std::fs::create_dir_all(&folder).expect("a folder");
    let exe = std::env::current_exe().expect("the path of this test binary");
    let out = Command::new(exe)
        .args(["--exact", "shipped::says_where_the_packs_of_this_program_are", "--ignored", "--nocapture"])
        .env("DIACRAFT_LANGUAGE_PACKS_DIR", &folder)
        .output()
        .expect("run this test binary");
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success() && said.contains(&format!("{SAID}{:?}", Some(&folder))), "{said}");
}

#[test]
#[ignore = "a child of the test above, which gives it the variable"]
fn says_where_the_packs_of_this_program_are() {
    println!("{SAID}{:?}", installed_packs_dir());
}
