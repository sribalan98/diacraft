//! `command_batch` is all or nothing (its description and `docs/mcp.md`: "if a step fails, none of them has any effect"), for what a step writes to the disk too: the file
//! commands that write refuse to run inside a batch, and a step that writes a file of its own is not left done when a later step fails. Every command the tool names as refused is.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use diacraft_engine::Session;
use diacraft_engine::prefs::{MemoryStore, MyShapesStore, ProfileChange};
use diacraft_mcp::Backend;
use serde_json::{Value, json};

use crate::{call, lines, request, talk, talk_on, tool_text};

const STEPS: &str = include_str!("batch_files.tsv");

/// A folder of its own with a saved drawing to compare with.
fn folder(name: &str) -> (PathBuf, String) {
    let dir = std::env::temp_dir().join(format!("diacraft-mcp-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let other = dir.join("other.diacraft");
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("file.save_as", &json!({"path": other.to_str().unwrap()})).unwrap();
    (dir, other.to_str().unwrap().to_owned())
}

/// The reply to a `command_batch` of `steps`, after a `file.new`, on `backend`.
fn batch_on(mut backend: Backend, steps: Value) -> Value {
    let replies =
        talk_on(&mut backend, &lines(&[call(1, "command_run", json!({"id": "file.new"})), call(2, "command_batch", json!({"steps": steps}))]));
    replies[1].clone()
}

/// The reply to a `command_batch` of `steps`, after a `file.new`, on a headless session.
fn batch(steps: Value) -> Value {
    batch_on(Backend::Headless(Box::new(Session::new())), steps)
}

/// Replaces each placeholder string of a JSON template with the value `expand` gives it.
fn resolve(value: Value, expand: &dyn Fn(&str) -> Option<String>) -> Value {
    match value {
        Value::String(text) => expand(&text).map_or(Value::String(text), Value::String),
        Value::Array(items) => Value::Array(items.into_iter().map(|item| resolve(item, expand)).collect()),
        Value::Object(map) => Value::Object(map.into_iter().map(|(key, item)| (key, resolve(item, expand))).collect()),
        other => other,
    }
}

#[test]
fn a_batch_that_fails_leaves_no_file_that_an_earlier_step_wrote() {
    let (dir, other) = folder("batch-files");
    let compare = |results: &PathBuf| json!({"id": "drawing.compare", "params": {"other": other, "results": results.to_str().unwrap()}});
    // Without `results` the command runs in a batch as it does outside one.
    let plain = batch(json!([{"id": "drawing.compare", "params": {"other": other}}]));
    assert_eq!(plain["result"]["isError"], false, "{plain}");
    // With `results`, a batch refuses the step rather than write a file it cannot take back.
    let kept = dir.join("kept.csv");
    let reply = batch(json!([compare(&kept)]));
    assert_eq!(reply["result"]["isError"], true, "{reply}");
    assert!(tool_text(&reply).contains("batch"), "{reply}");
    assert!(!kept.exists(), "a step refused in a batch writes no file");
    // The same step, and then one that fails: the batch has no effect, the file included.
    let dropped = dir.join("dropped.csv");
    let reply = batch(json!([compare(&dropped), {"id": "page.rename", "params": {"id": 999, "name": "x"}}]));
    assert_eq!(reply["result"]["isError"], true, "{reply}");
    let written = dropped.exists();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(!written, "the batch failed, and the file its first step wrote is on the disk");
}

#[test]
fn a_batch_that_fails_leaves_no_my_shapes_file_that_an_earlier_step_wrote() {
    let store = Arc::new(MemoryStore::new());
    let mut session = Session::new();
    session.set_my_shapes_store(store.clone());
    let reply = batch_on(
        Backend::Headless(Box::new(session)),
        json!([
            {"id": "master.add_to_my_shapes", "params": {"stencil": "basic", "masters": ["rectangle"], "to": "favorites"}},
            {"id": "page.rename", "params": {"id": 999, "name": "x"}},
        ]),
    );
    assert_eq!(reply["result"]["isError"], true, "{reply}");
    assert!(tool_text(&reply).contains("batch"), "{reply}");
    assert!(store.list().unwrap().is_empty(), "the failed batch wrote no My Shapes file");
}

/// The reply to a batch with a host's profile sink, and the changes the sink was told at once.
fn dictionary_batch(steps: Value) -> (Value, Vec<ProfileChange>) {
    let written = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&written);
    let mut session = Session::new();
    session.set_profile_sink(Arc::new(move |change| {
        seen.lock().unwrap().push(change.clone());
        Ok(())
    }));
    let reply = batch_on(Backend::Headless(Box::new(session)), steps);
    let changes = written.lock().unwrap().clone();
    (reply, changes)
}

#[test]
fn a_batch_that_fails_leaves_no_dictionary_that_an_earlier_step_wrote() {
    let (reply, changes) = dictionary_batch(json!([
        {"id": "dictionary.new", "params": {"name": "Medical"}},
        {"id": "page.rename", "params": {"id": 999, "name": "x"}},
    ]));
    assert_eq!(reply["result"]["isError"], true, "{reply}");
    assert!(tool_text(&reply).contains("batch"), "{reply}");
    assert!(changes.is_empty(), "the failed batch wrote no dictionary: {changes:?}");
}

#[test]
fn a_batch_that_fails_leaves_no_word_that_an_earlier_step_wrote() {
    let (reply, changes) = dictionary_batch(json!([
        {"id": "dictionary.add_word", "params": {"word": "zork"}},
        {"id": "page.rename", "params": {"id": 999, "name": "x"}},
    ]));
    assert_eq!(reply["result"]["isError"], true, "{reply}");
    assert!(tool_text(&reply).contains("batch"), "{reply}");
    assert!(changes.is_empty(), "the failed batch wrote no word: {changes:?}");
}

/// Runs `id` in `session`, which must take it.
fn run(session: &mut Session, id: &str, params: Value) -> Value {
    session.execute(id, &params).unwrap_or_else(|e| panic!("{id}: {e}"))
}

/// A session with a saved drawing at `file` that has a step to undo and one to redo, a window of a master of it (made, and left for the drawing) and a stencil open for editing → the session, the window and the stencil.
fn session_with_a_window_and_a_stencil(file: &str) -> (Session, Value, String) {
    let mut session = Session::new();
    session.set_my_shapes_store(Arc::new(MemoryStore::new()));
    run(&mut session, "file.new", json!({}));
    run(&mut session, "file.save_as", json!({"path": file}));
    run(&mut session, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 1.0, "y": 1.0}));
    run(&mut session, "page.add", json!({}));
    run(&mut session, "edit.undo", json!({}));
    let window = run(&mut session, "master.edit", json!({"master": 1}))["document"].clone();
    run(&mut session, "document.activate", json!({"document": "drawing"}));
    let stencil = run(&mut session, "stencil.new", json!({}))["id"].as_str().unwrap().to_owned();
    (session, window, stencil)
}

#[test]
fn each_command_that_the_tool_names_as_refused_is_refused_in_a_batch() {
    let (dir, other) = folder("batch-refused");
    let path = |name: &str| dir.join(name).to_str().unwrap().to_owned();
    let tools = talk(&[request(1, "tools/list", json!({}))]);
    let tool = tools[0]["result"]["tools"].as_array().unwrap().iter().find(|tool| tool["name"] == "command_batch").unwrap().clone();
    let description = tool["description"].as_str().unwrap();
    assert!(description.contains("another batch"), "{description}");

    let (_, window, stencil) = session_with_a_window_and_a_stencil(&path("probe.diacraft"));
    let window = window.as_str().unwrap().to_owned();
    let results = path("results.csv");
    let expand = |text: &str| -> Option<String> {
        match text {
            "@other" => Some(other.clone()),
            "@results" => Some(results.clone()),
            "@stencil" => Some(stencil.clone()),
            "@window" => Some(window.clone()),
            "@stencil_document" => Some(format!("stencil:{stencil}")),
            _ => text.strip_prefix("@path:").map(&path),
        }
    };
    let steps: Vec<(String, Value)> = diacraft_testkit_base::tsv::rows(STEPS)
        .into_iter()
        .map(|row| {
            let command = row.get("command");
            let params = serde_json::from_str(row.get("params")).unwrap_or_else(|error| panic!("{command}: {error}"));
            (command.to_owned(), resolve(params, &expand))
        })
        .collect();
    let mut wrong = Vec::new();
    for (n, (command, params)) in steps.into_iter().enumerate() {
        // `command.batch` is named in words, and `master.new` stands for the master commands on an open stencil.
        assert!(matches!(command.as_str(), "command.batch" | "master.new") || description.contains(&command), "the tool does not name {command}");
        let (mut session, window, _) = session_with_a_window_and_a_stencil(&path(&format!("saved-{n}.diacraft")));
        // While a master window of the drawing is open, no other drawing can be made or opened, in a batch or out of it: the window is closed first.
        if matches!(command.as_str(), "file.new" | "file.open") {
            run(&mut session, "master.close", json!({"document": window, "update": false}));
        }
        let mut backend = Backend::Headless(Box::new(session));
        let replies = talk_on(&mut backend, &lines(&[call(1, "command_batch", json!({"steps": [{"id": command, "params": params}]}))]));
        let text = tool_text(&replies[0]);
        if replies[0]["result"]["isError"] != true || !(text.contains("inside a batch") || text.contains("cannot nest")) {
            wrong.push(format!("{command}: {text}"));
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(wrong.is_empty(), "not refused as a batch refuses:\n{}", wrong.join("\n"));
}
