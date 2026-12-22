//! The command line's settings: `run` and `mcp` open the person's `config.toml` and save it, `DIACRAFT_NO_PREFS` and an empty `DIACRAFT_CONFIG_DIR` isolate them, and what
//! is wrong with a settings file is said once on standard error. Every program here is given a folder of its own as `DIACRAFT_CONFIG_DIR`, or isolated: none reads the real settings.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

use crate::{BIN, TempDir, json_lines};

const RUN: [&str; 3] = ["run", "--cmd", "app.version"];

/// `diacraft-cli args` with `env`, no standard input, and what it printed and how it ended.
fn cli_with(args: &[&str], env: &[(&str, &str)]) -> std::process::Output {
    let mut command = Command::new(BIN);
    command.args(args).env_remove("RUST_LOG").env_remove("DIACRAFT_NO_PREFS").env_remove("DIACRAFT_CONFIG_DIR");
    for (key, value) in env {
        command.env(key, value);
    }
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).output().unwrap()
}

fn stderr(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn a_run_opens_the_settings_and_writes_them_where_the_variable_says() {
    let dir = TempDir::new("prefs-run");
    let folder = dir.path("settings");
    let out = cli_with(&RUN, &[("DIACRAFT_CONFIG_DIR", folder.to_str().unwrap())]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(stderr(&out).is_empty(), "nothing is wrong, so nothing is said: {}", stderr(&out));
    let text = std::fs::read_to_string(folder.join("config.toml")).unwrap();
    assert!(text.starts_with("schema_version = 1") && text.contains("[proofing]") && text.contains("[language]"), "{text}");
}

#[test]
fn the_editing_language_of_a_new_profile_is_the_systems() {
    let dir = TempDir::new("prefs-lang");
    let folder = dir.path("settings");
    // A made-up system: the language variables that come before LC_ALL are empty, which reads as unset.
    let env = [("DIACRAFT_CONFIG_DIR", folder.to_str().unwrap()), ("LANGUAGE", ""), ("LC_ALL", "pt_BR.UTF-8"), ("LC_MESSAGES", ""), ("LANG", "")];
    let out = cli_with(&RUN, &env);
    assert!(out.status.success(), "{}", stderr(&out));
    let text = std::fs::read_to_string(folder.join("config.toml")).unwrap();
    assert!(text.contains("editing = [\"pt-BR\"]"), "{text}");
}

/// A first run under `LANG=C` (or `POSIX`, or with no language variable) is a system that names no language, and the profile stores none: `en-US` saved by it would stay for
/// good, and a later run under a real locale would never decide. The later run takes its language, and one that has been decided is kept by a run under `C`.
#[test]
fn a_first_run_under_c_or_posix_stores_no_language_and_a_later_run_decides() {
    let dir = TempDir::new("prefs-lang-c");
    let systems: [(&str, [(&str, &str); 4]); 3] = [
        ("LC_ALL=C", [("LANGUAGE", ""), ("LC_ALL", "C"), ("LC_MESSAGES", ""), ("LANG", "")]),
        ("LANG=POSIX", [("LANGUAGE", ""), ("LC_ALL", ""), ("LC_MESSAGES", ""), ("LANG", "POSIX")]),
        ("no language variable", [("LANGUAGE", ""), ("LC_ALL", ""), ("LC_MESSAGES", ""), ("LANG", "")]),
    ];
    for (n, (name, system)) in systems.iter().enumerate() {
        let folder = dir.path(&format!("settings-{n}"));
        let run_under = |system: &[(&str, &str)]| {
            let mut env: Vec<(&str, &str)> = system.to_vec();
            env.push(("DIACRAFT_CONFIG_DIR", folder.to_str().unwrap()));
            let out = cli_with(&RUN, &env);
            assert!(out.status.success(), "{name}: {}", stderr(&out));
            std::fs::read_to_string(folder.join("config.toml")).unwrap()
        };
        let first = run_under(system);
        assert!(!first.contains("en-US"), "{name}: the first run stores no language:\n{first}");
        let later = run_under(&[("LANGUAGE", ""), ("LC_ALL", "pt_BR.UTF-8"), ("LC_MESSAGES", ""), ("LANG", "")]);
        assert!(later.contains("editing = [\"pt-BR\"]"), "{name}: a later run under a real locale decides:\n{later}");
        let again = run_under(system);
        assert!(again.contains("editing = [\"pt-BR\"]"), "{name}: and a run under C keeps what was decided:\n{again}");
    }
}

#[test]
fn no_prefs_and_an_empty_config_dir_leave_everything_alone() {
    let dir = TempDir::new("prefs-none");
    let folder = dir.path("settings");
    for env in [
        vec![("DIACRAFT_NO_PREFS", "1"), ("DIACRAFT_CONFIG_DIR", folder.to_str().unwrap())],
        vec![("DIACRAFT_NO_PREFS", ""), ("DIACRAFT_CONFIG_DIR", folder.to_str().unwrap())],
        vec![("DIACRAFT_CONFIG_DIR", "")],
    ] {
        let out = cli_with(&RUN, &env);
        assert!(out.status.success(), "{env:?}: {}", stderr(&out));
        assert!(!folder.exists(), "{env:?}: nothing is made");
    }
}

#[test]
fn the_other_commands_open_no_settings() {
    let dir = TempDir::new("prefs-others");
    let folder = dir.path("settings");
    let env = [("DIACRAFT_CONFIG_DIR", folder.to_str().unwrap())];
    assert!(cli_with(&["commands"], &env).status.success());
    // `mcp --connect` drives another program's session and its settings: a connection that fails opens none either.
    let out = cli_with(&["mcp", "--connect", "127.0.0.1:1"], &env);
    assert!(!out.status.success(), "no program listens there");
    assert!(!folder.exists(), "no settings were opened");
}

#[test]
fn a_broken_file_is_said_once_and_the_run_goes_on() {
    let dir = TempDir::new("prefs-broken");
    let folder = dir.path("settings");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("config.toml"), "this is [[[ not toml").unwrap();
    let out = cli_with(&RUN, &[("DIACRAFT_CONFIG_DIR", folder.to_str().unwrap())]);
    assert!(out.status.success(), "{}", stderr(&out));
    let said = stderr(&out);
    assert_eq!(said.lines().count(), 1, "once: {said}");
    assert!(said.starts_with("diacraft-cli: ") && said.contains("not valid TOML") && said.contains("moved to"), "{said}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("\"command\":\"app.version\""), "the command ran: {:?}", out.stdout);
    assert!(folder.join("config.toml").is_file(), "a new file was written");
}

#[test]
fn a_file_from_a_newer_build_is_said_and_left_as_it_is() {
    let dir = TempDir::new("prefs-newer");
    let folder = dir.path("settings");
    std::fs::create_dir_all(&folder).unwrap();
    let newer = "schema_version = 99\n[proofing]\nignore_uppercase = false\n";
    std::fs::write(folder.join("config.toml"), newer).unwrap();
    let out = cli_with(&RUN, &[("DIACRAFT_CONFIG_DIR", folder.to_str().unwrap())]);
    assert!(out.status.success(), "{}", stderr(&out));
    let said = stderr(&out);
    assert_eq!(said.lines().count(), 1, "once, and not again at the end: {said}");
    assert!(said.contains("newer DiaCraft") && said.contains("left as it is"), "{said}");
    assert_eq!(std::fs::read_to_string(folder.join("config.toml")).unwrap(), newer);
}

#[test]
fn a_mcp_session_of_its_own_shares_the_settings() {
    let dir = TempDir::new("prefs-mcp");
    let folder = dir.path("settings");
    let mut child = Command::new(BIN)
        .args(["mcp", "--headless"])
        .env_remove("RUST_LOG")
        .env_remove("DIACRAFT_NO_PREFS")
        .env("DIACRAFT_CONFIG_DIR", &folder)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // The client has nothing to say: the session ends at once.
    drop(child.stdin.take());
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(folder.join("config.toml").is_file(), "the session opened and saved the settings");
}

/// Apply Theme to New Shapes is kept between runs in `[themes]`, whether or not a later step of the same run fails, and a headless MCP session reads it.
#[test]
fn a_run_keeps_apply_theme_to_new_shapes_for_the_next_one() {
    let dir = TempDir::new("prefs-themes");
    let folder = dir.path("settings");
    let env = [("DIACRAFT_CONFIG_DIR", folder.to_str().unwrap())];
    let text = || std::fs::read_to_string(folder.join("config.toml")).unwrap();
    let ask = ["run", "--cmd", "theme.apply_to_new_shapes"];
    let out = cli_with(&ask, &env);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(String::from_utf8_lossy(&out.stdout).contains("\"on\":true"), "on at first: {:?}", String::from_utf8_lossy(&out.stdout));
    assert!(text().contains("apply_to_new_shapes = true"), "{}", text());
    let out = cli_with(&["run", "--cmd", "theme.apply_to_new_shapes", "--params", r#"{"on":false}"#], &env);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(text().contains("apply_to_new_shapes = false"), "{}", text());
    let out = cli_with(&ask, &env);
    assert!(String::from_utf8_lossy(&out.stdout).contains("\"on\":false"), "the next run: {:?}", String::from_utf8_lossy(&out.stdout));
    // The step after the change fails: what the person set is still saved.
    let out = cli_with(&["run", "--cmd", "theme.apply_to_new_shapes", "--params", r#"{"on":true}"#, "--cmd", "no.such"], &env);
    assert!(!out.status.success());
    assert!(text().contains("apply_to_new_shapes = true"), "{}", text());
}

/// A session makes new drawings in the person's preferred editing language, and a run with no profile in en-US, whatever the system says.
#[test]
fn a_new_drawing_of_a_session_takes_the_preferred_editing_language() {
    let dir = TempDir::new("prefs-doclang");
    let folder = dir.path("settings");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("config.toml"), "schema_version = 1\n[language]\nediting = [\"fr-FR\", \"en-GB\"]\n").unwrap();
    let ask = ["run", "--cmd", "file.new", "--cmd", "language.at"];
    let out = cli_with(&ask, &[("DIACRAFT_CONFIG_DIR", folder.to_str().unwrap())]);
    assert!(out.status.success(), "{}", stderr(&out));
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(said.contains("\"language\":\"fr-FR\""), "{said}");

    let out = cli_with(&ask, &[("DIACRAFT_NO_PREFS", "1"), ("LANGUAGE", ""), ("LC_ALL", "pt_BR.UTF-8"), ("LC_MESSAGES", ""), ("LANG", "")]);
    assert!(out.status.success(), "{}", stderr(&out));
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(said.contains("\"language\":\"en-US\""), "{said}");
}

/// Every file in `dir`, by its name below `dir`, with its bytes.
fn files_in(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    let Ok(entries) = std::fs::read_dir(dir) else { return files };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            for (name, bytes) in files_in(&path) {
                files.insert(path.strip_prefix(dir).unwrap().join(name), bytes);
            }
        } else {
            let name = path.strip_prefix(dir).unwrap().to_path_buf();
            files.insert(name, std::fs::read(&path).unwrap());
        }
    }
    files
}

fn run_command(id: u64, command: &str, params: Value) -> String {
    format!(
        "{}\n",
        json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": "command_run", "arguments": {"id": command, "params": params}}})
    )
}

/// A session kept to a write root reads the person's settings, keeps every change of them in memory while it runs, and leaves the config folder as it was.
#[test]
fn a_rooted_mcp_session_keeps_settings_changes_in_memory_only() {
    let dir = TempDir::new("prefs-rooted");
    let settings = dir.path("settings");
    let root = dir.path("write-root");
    std::fs::create_dir_all(&settings).unwrap();
    std::fs::create_dir_all(&root).unwrap();
    let config =
        "schema_version = 1\n[proofing]\nignore_uppercase = true\n[themes]\napply_to_new_shapes = false\n[language]\nediting = [\"en-US\"]\n";
    std::fs::write(settings.join("config.toml"), config).unwrap();
    let before = files_in(&settings);
    let input = [
        run_command(1, "dictionary.add_word", json!({"word": "zork"})),
        run_command(2, "dictionary.words", json!({})),
        run_command(3, "language.editing", json!({"languages": ["fr-FR"]})),
        run_command(4, "language.editing", json!({})),
        run_command(5, "theme.apply_to_new_shapes", json!({"on": true})),
        run_command(6, "theme.apply_to_new_shapes", json!({})),
        run_command(7, "proofing.options", json!({"ignore_uppercase": false})),
        run_command(8, "proofing.options", json!({})),
    ]
    .concat();
    let mut child = Command::new(BIN)
        .args(["mcp", "--headless", "--automation-write-root", root.to_str().unwrap()])
        .env_remove("RUST_LOG")
        .env_remove("DIACRAFT_NO_PREFS")
        .env("DIACRAFT_CONFIG_DIR", &settings)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "{}", stderr(&out));
    let replies = json_lines(&out.stdout);
    let answer = |n: usize| -> Value {
        assert_eq!(replies[n]["result"]["isError"], false, "{}", replies[n]);
        serde_json::from_str(replies[n]["result"]["content"][0]["text"].as_str().unwrap()).unwrap()
    };
    assert_eq!((answer(0)["changed"].clone(), answer(0)["saved"].clone()), (json!(true), json!(true)), "{}", replies[0]);
    assert_eq!(answer(1)["words"], json!(["zork"]));
    assert_eq!(answer(2)["changed"], true, "{}", replies[2]);
    assert_eq!(answer(3)["preferred"], "fr-FR", "{}", replies[3]);
    assert_eq!(answer(4)["on"], true, "{}", replies[4]);
    assert_eq!(answer(5)["on"], true, "{}", replies[5]);
    assert_eq!(answer(6)["changed"], json!(["ignore_uppercase"]), "{}", replies[6]);
    assert_eq!(answer(7)["ignore_uppercase"], false, "{}", replies[7]);
    assert_eq!(files_in(&settings), before, "the config folder holds no new or changed file");
    let said = stderr(&out);
    assert_eq!(said.lines().filter(|line| line.contains("settings") && line.contains("not saved")).count(), 1, "{said}");
}
