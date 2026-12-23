//! The language packs of the desktop downloads: their table (`packaging/language-packs.txt`), the script that fetches and lays them out
//! (`packaging/language-packs.sh`), the check of a folder of packs (`packaging/packs.sh`), the licences they may be under and what a package holds. The network is not
//! used: a stand-in `curl` serves the files of a test.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use xtask::release::licenses::packs::{self, EXCEPTIONS, PERMITTED, Pack};

use crate::TempDir;
use crate::ci::packaging::{PACK_MARKER, PACKS, elf, names, pack_word_list, package, programs, say, write_script};

/// A stand-in for `curl`: the file of the address's last part, from `served/`, goes to `--output`.
const FAKE_CURL: &str = r#"#!/bin/sh
output=""
url=""
while [ $# -gt 0 ]; do
    case $1 in
    --output) output=$2; shift ;;
    https://*) url=$1 ;;
    esac
    shift
done
served=$(dirname "$0")/../served/$(basename "$url")
[ -f "$served" ] || exit 22
cp "$served" "$output"
"#;

/// A folder for a test's run of the script: the table, and what a stand-in `curl` serves, by the last part of the address.
struct Fetch {
    dir: TempDir,
}

impl Fetch {
    /// Two packs: `aa`, from an archive (with a licence text and a hyphenation file it does not ship, and one copied from the repository), and `bb`, from upstream files.
    fn new() -> Fetch {
        let dir = TempDir::new("fetch-packs");
        write_script(&dir, "tools/curl", FAKE_CURL);
        for (name, bytes) in [("spelling.aff", "AFF aa"), ("spelling.dic", "DIC aa"), ("hyphenation.pat", "PAT"), ("LICENCES/MPL-2.0.txt", "MPL")] {
            dir.write(&format!("archive/{name}"), bytes);
        }
        let tar = dir.path().join("aa.tar");
        let made = Command::new("tar")
            .args(["-C"])
            .arg(dir.path().join("archive"))
            .args(["-cf"])
            .arg(&tar)
            .args(["spelling.aff", "spelling.dic", "hyphenation.pat", "LICENCES/MPL-2.0.txt"])
            .output()
            .unwrap();
        assert!(made.status.success(), "{}", say(&made));
        std::fs::create_dir_all(dir.path().join("served")).unwrap();
        let zipped = Command::new("zstd").arg("-q").arg("-o").arg(dir.path().join("served/aa.tar.zst")).arg(&tar).output().unwrap();
        assert!(zipped.status.success(), "{}", say(&zipped));
        for (name, bytes) in [("b.aff", "AFF bb"), ("b.dic", "DIC bb"), ("LICENSE", "MPL")] {
            dir.write(&format!("served/{name}"), bytes);
        }
        let test = Fetch { dir };
        test.table(&test.row_aa(), &test.row_bb());
        test
    }

    fn sha(&self, rel: &str) -> String {
        xtask::sha256(&std::fs::read(self.dir.path().join(rel)).unwrap())
    }

    fn row_aa(&self) -> String {
        format!(
            "aa\tAaa\tMPL-2.0\thttps://example.invalid/aa\t{}\t{}\thttps://example.invalid/aa.tar.zst\t{}\tspelling.aff,spelling.dic,LICENCES/MPL-2.0.txt,LICENCES/SCOWL-LICENCE.txt=repo:docs/licenses/language/SCOWL-LICENCE.txt",
            xtask::sha256(b"AFF aa"),
            xtask::sha256(b"DIC aa"),
            self.sha("served/aa.tar.zst"),
        )
    }

    fn row_bb(&self) -> String {
        let (aff, dic) = (xtask::sha256(b"AFF bb"), xtask::sha256(b"DIC bb"));
        format!(
            "bb\tBbb\tMPL-2.0\thttps://example.invalid/bb\t{aff}\t{dic}\tupstream\t-\tspelling.aff=https://example.invalid/b.aff#{aff},spelling.dic=https://example.invalid/b.dic#{dic},LICENCES/LICENSE=https://example.invalid/LICENSE#{}",
            xtask::sha256(b"MPL")
        )
    }

    fn table(&self, a: &str, b: &str) {
        self.dir.write("table.txt", &format!("# a test table\n{a}\n{b}\n"));
    }

    fn run(&self, mode: &str, out: &str) -> Output {
        Command::new("bash")
            .env("PATH", format!("{}:/usr/bin:/bin", self.dir.path().join("tools").display()))
            .env("DIACRAFT_LANGUAGE_PACKS_TABLE", self.dir.path().join("table.txt"))
            .env_remove("DIACRAFT_LANGUAGE_PACKS_CACHE")
            .arg(xtask::root().join("packaging/language-packs.sh"))
            .args([mode])
            .arg(self.dir.path().join(out))
            .output()
            .unwrap()
    }

    fn file(&self, rel: &str) -> PathBuf {
        self.dir.path().join(rel)
    }
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(xtask::root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The rows of the real table, split in their columns.
fn rows() -> Vec<Vec<String>> {
    read(packs::TABLE).lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).map(|l| l.split('\t').map(str::to_owned).collect()).collect()
}

#[test]
fn the_table_has_the_thirty_seven_packs_european_portuguese_and_the_named_ones() {
    let locales: Vec<String> = rows().iter().map(|r| r[0].clone()).collect();
    let mut expected: Vec<&str> = vec![
        "es", "es-ar", "es-bo", "es-cl", "es-co", "es-cr", "es-cu", "es-do", "es-ec", "es-gq", "es-gt", "es-hn", "es-mx", "es-ni", "es-pa", "es-pe",
        "es-ph", "es-pr", "es-py", "es-sv", "es-us", "es-uy", "es-ve", "fr", "hu", "sk", "sr", "sr-latn", "pt-br", "mn", "nl", "lt", "ru", "fa",
        "pl", "tr", "ka",
    ];
    assert_eq!(expected.len(), 37, "the permissive and MPL-2.0 packs of the design");
    expected.extend(["pt-pt", "da", "de", "de-at", "de-ch", "it", "sv", "sv-fi"]);
    let mut got: Vec<&str> = locales.iter().map(String::as_str).collect();
    got.sort_unstable();
    expected.sort_unstable();
    assert_eq!(got, expected);
}

#[test]
fn every_row_of_the_table_is_complete_and_ships_no_hyphenation_file() {
    for row in rows() {
        assert_eq!(row.len(), 9, "{}: nine columns", row[0]);
        let files: Vec<&str> = row[8].split(',').collect();
        assert!(!row[8].contains("hyphenation"), "{}: no hyphenation file ships", row[0]);
        let dest = |entry: &&str| entry.split('=').next().unwrap().to_owned();
        let kept: Vec<String> = files.iter().map(dest).collect();
        for needed in ["spelling.aff", "spelling.dic"] {
            assert!(kept.iter().any(|f| f == needed), "{}: {needed}", row[0]);
        }
        assert!(kept.iter().any(|f| f.starts_with("LICENCES/")), "{}: a licence text", row[0]);
        for entry in files {
            if let Some((_, from)) = entry.split_once('=')
                && let Some(file) = from.strip_prefix("repo:")
            {
                assert!(xtask::root().join(file).is_file(), "{}: {file} is in the repository", row[0]);
            }
        }
    }
}

#[test]
fn each_licence_of_the_table_is_permitted_or_the_packs_named_exception() {
    let table = packs::parse(&read(packs::TABLE)).unwrap();
    assert_eq!(packs::problems(&table), Vec::<String>::new());
    for pack in &table {
        let permitted = PERMITTED.contains(&pack.licence.as_str());
        let excepted = EXCEPTIONS.iter().any(|(l, lic)| *l == pack.locale && *lic == pack.licence);
        assert!(permitted != excepted, "{}: {} is one of the two", pack.locale, pack.licence);
    }
    // The licence of a pack is not one that `deny.toml` allows for a crate, unless it is permitted.
    let deny = read("deny.toml");
    for (_, licence) in EXCEPTIONS {
        assert!(!deny.lines().any(|l| l.trim() == format!("\"{licence}\",")), "{licence} is not a licence a crate may have");
    }
}

#[test]
fn a_licence_nobody_named_a_twin_row_and_an_unused_exception_are_problems() {
    let row = |locale: &str, licence: &str| Pack { locale: locale.into(), name: "x".into(), licence: licence.into(), upstream: "https://x".into() };
    let mut table = packs::parse(&read(packs::TABLE)).unwrap();
    table.push(row("nl-x", "GPL-3.0-only"));
    table.push(row("fr", "MPL-2.0"));
    let said = packs::problems(&table).join("\n");
    assert!(said.contains("nl-x is under GPL-3.0-only"), "{said}");
    assert!(said.contains("fr is named twice"), "{said}");
    // An exception is by name: the same licence for another pack is refused.
    let german_as_italian = packs::problems(&[row("it", "GPL-2.0-only OR GPL-3.0-only")]).join("\n");
    assert!(german_as_italian.contains("it is under"), "{german_as_italian}");
    let none = packs::problems(&[row("fr", "MPL-2.0")]).join("\n");
    assert!(none.contains("the exception for da (MPL-1.1) has no row"), "{none}");
}

#[test]
fn the_notices_of_the_desktop_list_the_packs_before_their_end() {
    let table = packs::parse(&read(packs::TABLE)).unwrap();
    let text = read("THIRD-PARTY-LICENSES.txt");
    let section = "The spelling dictionaries beside the programs";
    assert!(text.contains(section), "the kept notices list the packs");
    for pack in &table {
        assert!(text.contains(&format!("  {}: {}", pack.locale, pack.licence)), "{}", pack.locale);
    }
    assert!(!read("THIRD-PARTY-LICENSES-WEB.txt").contains(section), "the web build carries no pack");
    let end = format!("{}\nEnd of the third-party licences.\n", "=".repeat(80));
    let made = packs::with_packs(&format!("top\n{end}"), 6, &table).unwrap();
    assert!(made.starts_with("top\n") && made.ends_with(&end) && made.contains("6. The spelling dictionaries"), "{made}");
    let after_words = packs::with_packs(&format!("top\n6. The English word lists\n{end}"), 7, &table).unwrap();
    assert!(after_words.contains("7. The spelling dictionaries"), "{after_words}");
    assert!(packs::with_packs("cut short", 6, &table).is_err());
}

#[test]
fn the_script_lays_each_pack_out_with_its_licences_and_no_hyphenation_file() {
    let test = Fetch::new();
    let out = test.run("fetch", "packs");
    assert!(out.status.success(), "{}", say(&out));
    assert_eq!(names(&test.file("packs")), ["aa", "bb"]);
    assert_eq!(names(&test.file("packs/aa")), ["LICENCES", "pack.toml", "spelling.aff", "spelling.dic"]);
    assert_eq!(names(&test.file("packs/aa/LICENCES")), ["MPL-2.0.txt", "SCOWL-LICENCE.txt"]);
    assert_eq!(names(&test.file("packs/bb/LICENCES")), ["LICENSE"]);
    assert_eq!(std::fs::read(test.file("packs/bb/spelling.dic")).unwrap(), b"DIC bb");
    let toml = std::fs::read_to_string(test.file("packs/aa/pack.toml")).unwrap();
    let table: toml::Table = toml.parse().unwrap();
    assert_eq!(table["locale"].as_str(), Some("aa"));
    assert_eq!(table["licence"].as_str(), Some("MPL-2.0"));
    assert_eq!(table["name"].as_str(), Some("Aaa"));
    assert!(toml.starts_with(PACK_MARKER), "{toml}");
    // A second run finds them there; a check of the folder passes.
    let again = test.run("fetch", "packs");
    assert!(again.status.success() && say(&again).contains("holds the packs already"), "{}", say(&again));
    let checked = test.run("check", "packs");
    assert!(checked.status.success(), "{}", say(&checked));
}

#[test]
fn the_script_stops_at_a_file_that_is_missing_or_is_not_the_pinned_one() {
    for (file, words) in [("served/aa.tar.zst", "is not the pinned one"), ("served/b.dic", "is not the pinned one")] {
        let test = Fetch::new();
        std::fs::write(test.file(file), b"changed").unwrap();
        let out = test.run("fetch", "packs");
        assert!(!out.status.success() && say(&out).contains(words), "{file}: {}", say(&out));
        assert!(!test.file("packs").exists(), "{file}: nothing is left to ship");
    }
    let test = Fetch::new();
    std::fs::remove_file(test.file("served/b.dic")).unwrap();
    let out = test.run("fetch", "packs");
    assert!(!out.status.success() && say(&out).contains("cannot fetch https://example.invalid/b.dic"), "{}", say(&out));
    // The words are held to their own digests too, not only the archive.
    let test = Fetch::new();
    test.table(&test.row_aa().replace(&xtask::sha256(b"DIC aa"), &"0".repeat(64)), &test.row_bb());
    let out = test.run("fetch", "packs");
    assert!(!out.status.success() && say(&out).contains("not the table's"), "{}", say(&out));
    // A folder that holds something else is left alone.
    let test = Fetch::new();
    test.dir.write("packs/mine.txt", "keep");
    let out = test.run("fetch", "packs");
    assert!(!out.status.success() && say(&out).contains("is not empty"), "{}", say(&out));
    assert!(test.file("packs/mine.txt").is_file());
}

#[test]
fn a_check_refuses_a_folder_that_is_not_the_tables() {
    let test = Fetch::new();
    assert!(test.run("fetch", "packs").status.success());
    let refused = |what: &str, words: &str| {
        let out = test.run("check", "packs");
        assert!(!out.status.success() && say(&out).contains(words), "{what}: {}", say(&out));
    };
    std::fs::write(test.file("packs/aa/hyphenation.pat"), b"PAT").unwrap();
    refused("a hyphenation file", "the table does not name");
    std::fs::remove_file(test.file("packs/aa/hyphenation.pat")).unwrap();
    std::fs::rename(test.file("packs/bb/LICENCES/LICENSE"), test.file("licence")).unwrap();
    refused("a missing licence text", "missing");
    std::fs::rename(test.file("licence"), test.file("packs/bb/LICENCES/LICENSE")).unwrap();
    std::fs::write(test.file("packs/bb/spelling.dic"), b"other words").unwrap();
    refused("a changed dictionary", "bb/spelling.dic");
    std::fs::write(test.file("packs/bb/spelling.dic"), b"").unwrap();
    refused("an empty file", "an empty file");
    std::fs::write(test.file("packs/bb/spelling.dic"), b"DIC bb").unwrap();
    std::fs::create_dir(test.file("packs/cc")).unwrap();
    refused("an empty folder", "a language pack folder that the table does not name");
    std::fs::remove_dir(test.file("packs/cc")).unwrap();
    std::os::unix::fs::symlink(test.file("packs/aa/spelling.dic"), test.file("packs/aa/link")).unwrap();
    refused("a link", "holds a link");
}

#[test]
fn a_row_that_names_a_path_outside_its_pack_stops_the_script() {
    let test = Fetch::new();
    for bad in [
        test.row_aa().replace("LICENCES/MPL-2.0.txt", "LICENCES/../../escape"),
        test.row_aa().replace("repo:docs/licenses/language/SCOWL-LICENCE.txt", "repo:../secret"),
        test.row_aa().replace("aa\tAaa", "../aa\tAaa"),
        test.row_aa().replace("spelling.aff,", ""),
    ] {
        test.table(&bad, &test.row_bb());
        let out = test.run("fetch", "packs");
        assert!(!out.status.success() && say(&out).contains("not of its form"), "{bad}: {}", say(&out));
    }
}

/// The paths of the files in a tar archive.
fn listing(archive: &Path) -> Vec<String> {
    let out = Command::new("tar").arg("-tzf").arg(archive).output().unwrap();
    assert!(out.status.success(), "{}", say(&out));
    String::from_utf8(out.stdout).unwrap().lines().map(str::to_owned).collect()
}

#[test]
fn a_download_carries_the_packs_beside_the_programs_and_is_refused_without_them() {
    let dir = TempDir::new("package-packs");
    programs(&dir, &elf(0x3e), &elf(0x3e), "");
    let out = package("linux", &dir.path().join("out"), &dir.path().join("bin"));
    assert!(out.status.success(), "{}", say(&out));
    let base = "diacraft-dev-test-linux-x86_64";
    let files = listing(&dir.path().join("out").join(format!("{base}.tar.gz")));
    for (locale, licence) in PACKS {
        for file in ["pack.toml", "spelling.aff", "spelling.dic", &format!("LICENCES/{licence}.txt")] {
            let path = format!("{base}/language-packs/{locale}/{file}");
            assert!(files.contains(&path), "{path} is not in {files:?}");
        }
    }
    // Without the folder, or with another dictionary, no download is made.
    let other = pack_word_list("other").1;
    std::fs::write(dir.path().join("bin/language-packs/fr/spelling.dic"), other).unwrap();
    let out = package("linux", &dir.path().join("again"), &dir.path().join("bin"));
    assert!(!out.status.success() && say(&out).contains("not the table's"), "{}", say(&out));
    std::fs::remove_dir_all(dir.path().join("bin/language-packs")).unwrap();
    let out = package("linux", &dir.path().join("again"), &dir.path().join("bin"));
    assert!(!out.status.success() && say(&out).contains("has no language packs"), "{}", say(&out));
    assert!(!dir.path().join("again").join(format!("{base}.tar.gz")).exists());
}

#[test]
fn the_install_script_takes_the_packs_and_uninstall_removes_only_its_own() {
    let dir = TempDir::new("install-packs");
    programs(&dir, &elf(0x3e), &elf(0x3e), "");
    let out = dir.path().join("out");
    let made = package("linux", &out, &dir.path().join("bin"));
    assert!(made.status.success(), "{}", say(&made));
    let base = "diacraft-dev-test-linux-x86_64";
    let unpack = Command::new("tar").arg("-xzf").arg(out.join(format!("{base}.tar.gz"))).arg("-C").arg(&out).output().unwrap();
    assert!(unpack.status.success(), "{}", say(&unpack));
    let prefix = dir.path().join("prefix");
    let packs = prefix.join("share/diacraft/language-packs");
    // A pack of an older download goes; a folder that is not DiaCraft's stays.
    std::fs::create_dir_all(packs.join("old")).unwrap();
    std::fs::write(packs.join("old/pack.toml"), format!("{PACK_MARKER}\n")).unwrap();
    std::fs::create_dir_all(packs.join("mine")).unwrap();
    std::fs::write(packs.join("mine/notes.txt"), "keep").unwrap();
    let script = out.join(base).join("install.sh");
    let run = |args: &[&str]| {
        let result = Command::new(&script).args(args).env("PREFIX", &prefix).env("XDG_DATA_HOME", prefix.join("share")).output().unwrap();
        assert!(result.status.success(), "{}", say(&result));
    };
    run(&[]);
    for (locale, _) in PACKS {
        assert!(packs.join(locale).join("spelling.dic").is_file(), "{locale}");
    }
    assert!(!packs.join("old").exists());
    run(&["--uninstall"]);
    for (locale, _) in PACKS {
        assert!(!packs.join(locale).exists(), "{locale}");
    }
    assert!(packs.join("mine/notes.txt").is_file());
}

/// Each desktop packaging script and check looks for the packs, and the release fetches them once for all of them.
#[test]
fn every_desktop_package_and_its_check_take_the_packs() {
    for script in ["packaging/package.sh", "packaging/linux/make-deb.sh", "packaging/linux/make-rpm.sh", "packaging/linux/make-appimage.sh"] {
        assert!(read(script).contains("add_language_packs "), "{script}");
    }
    assert_eq!(read("packaging/package.sh").matches("add_language_packs ").count(), 3, "linux, windows and macOS");
    for script in ["packaging/linux/check-rpm.sh", "packaging/windows/check-msi.sh", "packaging/windows/make-msi.sh"] {
        assert!(read(script).contains("check_language_packs "), "{script}");
    }
    let release = read(".github/workflows/release.yml");
    assert!(release.contains("bash packaging/language-packs.sh fetch language-packs"), "one job fetches them");
    assert_eq!(
        release.matches("name: diacraft-language-packs-${{ needs.plan.outputs.name }}").count(),
        5,
        "one upload and a download for each build"
    );
    assert_eq!(release.matches("needs: [plan, draft, stencils, packs]").count(), 3, "linux, windows and macOS wait for them");
    // The six MCP bundles and the web version carry none.
    assert!(!read("packaging/mcp-bundle.sh").contains("language"), "the bundles carry no pack");
    assert!(read("packaging/mcp-bundle-check.sh").contains("language-packs"), "and the check says so");
}
