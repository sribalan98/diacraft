//! A command that reads a data file, in its two halves: the file read beside the session (`Session::file_work`, `FileWork::run`), and the change of the drawing by the command that is handed what
//! was read (`Session::hold_files_read`). All values are invented.

use diacraft_engine::file_access::{AutomationRoots, confine_automation};
use diacraft_engine::{FileWork, FilesRead, Session};
use serde_json::{Value, json};

use crate::support::native_common::Dir;
use crate::{blank_session, run};

const TWO: &str = "ID,Name\n1,Ann\n2,Bo\n";
const THREE: &str = "ID,Name\n1,Ann\n2,Bo\n3,Cy\n";
const STAFF: &str = "Identifier,Reports To,Name\nA,,Mina\nB,A,Jae\n";

/// What the reading half of the command `id` reads.
fn read(s: &Session, id: &str, params: &Value) -> FilesRead {
    s.file_work(id, params).unwrap().expect("the call reads a file").run()
}

/// The command `id` run with what was read for it.
fn with_read(s: &mut Session, read: FilesRead, params: &Value) -> diacraft_engine::Result<Value> {
    let id = read.command();
    s.hold_files_read(Some(read));
    let done = s.execute(id, params);
    s.hold_files_read(None);
    done
}

/// A folder with `costs.csv` of two rows, imported with the key `ID` as data set 1.
fn costs() -> (Dir, Session, String) {
    let dir = Dir::new();
    let path = dir.write("costs.csv", TWO.as_bytes());
    let mut s = blank_session();
    run(&mut s, "data.import", json!({"kind": "csv", "path": path, "key": ["ID"]}));
    (dir, s, path)
}

fn row_count(s: &Session) -> usize {
    s.document().unwrap().data_sets.get(1).map_or(0, |set| set.rows().len())
}

/// The file is gone once its half has run: the command that is handed what was read reads nothing.
#[test]
fn a_command_with_its_file_read_before_answers_and_changes_what_it_does_alone() {
    for (id, more) in [
        ("data.preview", json!({"count": 1})),
        ("data.import", json!({"filter": [2], "quick_link": true})),
        ("orgchart.import", json!({"mapping": {"identifier": 0, "reports_to": 1, "name": 2}})),
    ] {
        let dir = Dir::new();
        let staff = id == "orgchart.import";
        let path = dir.write("costs.csv", if staff { STAFF } else { TWO }.as_bytes());
        let mut params = json!({"path": path});
        for (key, value) in more.as_object().unwrap() {
            params[key] = value.clone();
        }
        if !staff {
            params["kind"] = json!("csv");
        }
        let (mut alone, mut halves) = (blank_session(), blank_session());
        let answer = run(&mut alone, id, params.clone());
        let read = read(&halves, id, &params);
        std::fs::remove_file(&path).unwrap();
        assert_eq!(with_read(&mut halves, read, &params).unwrap(), answer, "{id}");
        let sets = |s: &Session| s.document().unwrap().data_sets.iter().map(|set| (set.rows().clone(), set.source().cloned())).collect::<Vec<_>>();
        assert_eq!(sets(&halves), sets(&alone), "{id}");
        assert_eq!(halves.document().unwrap().pages, alone.document().unwrap().pages, "{id}");
        assert_eq!(halves.history().unwrap().undo_len(), alone.history().unwrap().undo_len(), "{id}: one step, as the command alone makes");
    }
}

#[test]
fn a_refresh_with_its_files_read_before_is_one_undo_step() {
    let (dir, mut s, path) = costs();
    dir.write("costs.csv", THREE.as_bytes());
    let steps = s.history().unwrap().undo_len();
    let params = json!({"sets": [1]});
    let read = read(&s, "data.refresh", &params);
    std::fs::remove_file(path).unwrap();
    let answer = with_read(&mut s, read, &params).unwrap();
    assert_eq!((&answer["results"][0]["status"], &answer["results"][0]["added"]), (&json!("completed"), &json!(1)), "{answer}");
    assert_eq!((row_count(&s), s.history().unwrap().undo_len()), (3, steps + 1));
}

#[test]
fn a_refusal_of_the_reading_half_is_the_refusal_of_the_command() {
    let dir = Dir::new();
    let broken = dir.write("broken.csv", b"ID,Name\n\"1,Ann\n");
    let gone = dir.path("gone.csv");
    for (id, params) in [
        ("data.preview", json!({"kind": "csv", "path": broken})),
        ("data.preview", json!({"kind": "csv", "path": gone})),
        ("data.import", json!({"kind": "csv", "path": broken})),
        ("data.import", json!({"kind": "csv", "path": gone})),
        ("data.import", json!({"kind": "dbf", "path": gone})),
        ("orgchart.import", json!({"path": gone, "mapping": {"identifier": 0, "reports_to": 1, "name": 2}})),
    ] {
        let mut s = blank_session();
        let said = |done: diacraft_engine::Result<Value>| done.map_err(|e| e.to_string());
        let alone = said(s.execute(id, &params));
        let read = read(&s, id, &params);
        assert_eq!(said(with_read(&mut s, read, &params)), alone, "{id} {params}");
        assert_eq!(s.history().unwrap().undo_len(), 0);
    }
}

#[test]
fn what_is_refused_before_a_file_is_read_is_refused_before_the_reading_half() {
    let (_dir, s, _) = costs();
    let refused = |id: &str, params: Value| s.file_work(id, &params).err().expect("a refusal").to_string();
    assert!(refused("data.refresh", json!({"sets": [9]})).contains('9'));
    assert!(refused("data.configure_refresh", json!({"set": 1, "interval": 5000})).contains("1440"));
    assert!(refused("data.import", json!({"file": "a.csv"})).contains("unknown parameter"));
    assert!(refused("data.sets", json!({})).contains("reads no data file"));
    assert!(refused("data.nothing", json!({})).contains("unknown command"));
}

#[test]
fn what_was_read_is_only_for_the_call_it_was_read_for_and_only_once() {
    let (dir, mut s, path) = costs();
    let other = dir.write("other.csv", THREE.as_bytes());
    let first = json!({"kind": "csv", "path": path});
    let import = json!({"kind": "csv", "path": other});
    s.hold_files_read(Some(read(&s, "data.import", &first)));
    assert_eq!(run(&mut s, "data.import", import.clone())["sets"][0]["rows"], json!(3), "a call of another file reads that file");
    s.hold_files_read(Some(read(&s, "data.preview", &first)));
    assert_eq!(run(&mut s, "data.import", import)["sets"][0]["rows"], json!(3), "and so does another command");
    let two = read(&s, "data.import", &first);
    s.hold_files_read(Some(two));
    dir.write("costs.csv", THREE.as_bytes());
    assert_eq!(run(&mut s, "data.import", first.clone())["sets"][0]["rows"], json!(2), "what was read is what is imported");
    assert_eq!(run(&mut s, "data.import", first)["sets"][0]["rows"], json!(3), "the next call reads the file as it is");
}

#[test]
fn a_data_set_that_was_removed_or_changed_while_its_file_was_read_takes_no_rows() {
    let changes: [(&str, Value, &str); 3] = [
        ("data.set", json!({"set": 1, "remove": true}), "removed"),
        ("data.configure_refresh", json!({"set": 1, "key": "row_order"}), "changed"),
        ("data.configure_refresh", json!({"set": 1, "source": {"kind": "csv", "path": "other.csv"}}), "changed"),
    ];
    for (id, mut change, said) in changes {
        let (dir, mut s, path) = costs();
        // A second data set, which nothing happens to.
        run(&mut s, "data.import", json!({"kind": "csv", "path": path, "key": ["ID"]}));
        if change["source"].is_object() {
            change["source"]["path"] = json!(dir.write("other.csv", TWO.as_bytes()));
        }
        dir.write("costs.csv", THREE.as_bytes());
        let params = json!({"sets": [1, 2]});
        let read = read(&s, "data.refresh", &params);
        run(&mut s, id, change);
        let answer = with_read(&mut s, read, &params).unwrap();
        assert_eq!(answer["results"][0]["status"], json!("skipped"), "{answer}");
        assert!(answer["results"][0]["reason"].as_str().unwrap().contains(said), "{answer}");
        assert_eq!(row_count(&s), if said == "removed" { 0 } else { 2 });
        assert_eq!(answer["results"][1]["status"], json!("completed"), "the other data set is refreshed: {answer}");
    }
}

/// The width of a column, the name and the interval have no part in what a file gives.
#[test]
fn a_change_that_leaves_the_rows_and_the_file_alone_does_not_stop_a_refresh() {
    let (dir, mut s, _) = costs();
    dir.write("costs.csv", THREE.as_bytes());
    let params = json!({"sets": [1]});
    let read = read(&s, "data.refresh", &params);
    run(&mut s, "data.columns", json!({"set": 1, "column": "Name", "width": 90}));
    run(&mut s, "data.set", json!({"set": 1, "rename": "Prices"}));
    run(&mut s, "data.configure_refresh", json!({"set": 1, "interval": 5}));
    let answer = with_read(&mut s, read, &params).unwrap();
    assert_eq!((&answer["results"][0]["status"], &answer["results"][0]["name"]), (&json!("completed"), &json!("Prices")), "{answer}");
    assert_eq!(row_count(&s), 3);
}

/// The person may turn the page while the file is read: the rows are linked on the page the command names when it runs.
#[test]
fn a_refresh_links_on_the_page_the_command_names_whatever_page_it_was_read_for() {
    let (dir, mut s, _) = costs();
    dir.write("costs.csv", THREE.as_bytes());
    let read = read(&s, "data.refresh", &json!({"sets": [1], "autolink": true, "page": 1}));
    let page = run(&mut s, "page.add", json!({}))["id"].clone();
    let answer = with_read(&mut s, read, &json!({"sets": [1], "autolink": true, "page": page})).unwrap();
    assert_eq!(answer["results"][0]["added"], json!(1), "{answer}");
    let read = self::read(&s, "data.refresh", &json!({"sets": [1]}));
    let refused = with_read(&mut s, read, &json!({"sets": [1], "autolink": true, "page": 99})).unwrap_err().to_string();
    assert!(refused.contains("99"), "{refused}");
}

#[test]
fn configure_refresh_reads_a_file_only_when_the_source_or_the_rows_left_out_need_one() {
    let (dir, mut s, path) = costs();
    let reads = |s: &Session, params: Value| s.file_work("data.configure_refresh", &params).unwrap().map(|work| work.files());
    assert_eq!(reads(&s, json!({"set": 1, "interval": 5, "key": "row_order"})), None);
    let other = dir.write("other.csv", THREE.as_bytes());
    let change = json!({"set": 1, "source": {"kind": "csv", "path": other}});
    assert_eq!(reads(&s, change.clone()), Some(vec![other.clone().into()]));
    let read = read(&s, "data.configure_refresh", &change);
    std::fs::remove_file(&other).unwrap();
    assert_eq!(with_read(&mut s, read, &change).unwrap()["sets"][0]["source"]["path"], json!(other));
    // Rows left out at import are told apart by the key: a new key needs the file's rows.
    let left = run(&mut s, "data.import", json!({"kind": "csv", "path": path, "key": ["ID"], "filter": [1]}))["set"].clone();
    let rekey = json!({"set": left, "key": ["Name"]});
    assert_eq!(reads(&s, rekey.clone()), Some(vec![path.clone().into()]));
    let read = self::read(&s, "data.configure_refresh", &rekey);
    run(&mut s, "data.configure_refresh", json!({"set": left, "key": "row_order"}));
    let refused = with_read(&mut s, read, &rekey).unwrap_err().to_string();
    assert!(refused.contains("changed while the file was read"), "{refused}");
}

/// A program's yes that was given where its roots let the file be read stays the program's, whoever hands over what was read.
#[test]
fn a_yes_given_beside_the_session_is_the_yes_of_whoever_gave_it() {
    let dir = Dir::new();
    std::fs::create_dir(dir.path("read")).unwrap();
    let path = dir.write("read/costs.csv", TWO.as_bytes());
    let roots = AutomationRoots::new(&[dir.path("read").as_ref()], &[]).unwrap().unwrap();
    let mut s = blank_session();
    let import = json!({"kind": "csv", "path": path, "key": ["ID"]});
    let work = s.file_work("data.import", &import).unwrap().unwrap();
    let read = confine_automation(Some(&roots), || work.run());
    with_read(&mut s, read, &import).unwrap();
    let trusted = |s: &mut Session| run(s, "data.refresh_status", json!({}))["sets"][0]["trusted"].clone();
    assert_eq!(trusted(&mut s), json!(true));
    // The program's yes is good for what its roots hold, and for no more.
    #[cfg(unix)]
    {
        let outside = dir.write("outside.csv", THREE.as_bytes());
        std::fs::remove_file(&path).unwrap();
        std::os::unix::fs::symlink(outside, &path).unwrap();
        assert_eq!(trusted(&mut s), json!(false), "the file leads outside the roots now");
    }
}

#[test]
fn a_program_whose_roots_do_not_hold_the_file_gets_the_refusal_of_the_command() {
    let (dir, s, path) = costs();
    std::fs::create_dir(dir.path("read")).unwrap();
    let roots = AutomationRoots::new(&[dir.path("read").as_ref()], &[]).unwrap().unwrap();
    let import = json!({"kind": "csv", "path": path});
    let work = s.file_work("data.import", &import).unwrap().unwrap();
    let read = confine_automation(Some(&roots), || work.run());
    let mut s = s;
    let refused = with_read(&mut s, read, &import).unwrap_err().to_string();
    assert!(refused.contains("--automation-read-root"), "{refused}");
    assert_eq!(s.document().unwrap().data_sets.len(), 1);
}

#[test]
fn a_preview_says_how_its_file_looked_when_it_was_read() {
    let (dir, s, path) = costs();
    let stamp = read(&s, "data.preview", &json!({"kind": "csv", "path": path})).stamp().unwrap();
    assert!(stamp.still_fits(path.as_ref()));
    dir.write("costs.csv", THREE.as_bytes());
    assert!(!stamp.still_fits(path.as_ref()), "the file is longer");
    std::fs::remove_file(&path).unwrap();
    assert!(!stamp.still_fits(path.as_ref()), "the file is gone");
    assert_eq!(read(&s, "data.preview", &json!({"kind": "csv", "path": path})).stamp(), None, "a file that could not be read has no looks");
}

#[test]
fn a_file_the_roots_do_not_hold_is_not_known_to_be_the_same() {
    let (dir, s, path) = costs();
    std::fs::create_dir(dir.path("read")).unwrap();
    let roots = AutomationRoots::new(&[dir.path("read").as_ref()], &[]).unwrap().unwrap();
    let stamp = read(&s, "data.preview", &json!({"kind": "csv", "path": path})).stamp().unwrap();
    assert!(!confine_automation(Some(&roots), || stamp.still_fits(path.as_ref())));
}

#[test]
fn the_steps_of_the_organization_chart_wizard_read_beside_the_session_too() {
    let dir = Dir::new();
    let path = dir.write("staff.csv", STAFF.as_bytes());
    let work = FileWork::employees(&path, None);
    assert_eq!((work.command(), work.files()), ("orgchart.import", vec![path.clone().into()]));
    let source = std::sync::Arc::new(work.run().into_employees().unwrap());
    let table = FileWork::employee_table(std::sync::Arc::clone(&source), 0, true).run().into_employee_table().unwrap();
    assert_eq!(table, source.table(0, true).unwrap());
    assert!(FileWork::employees(&dir.path("gone.csv"), None).run().into_employees().is_err());
    assert!(FileWork::employees(&path, None).run().into_employee_table().is_err(), "one step's answer is not another's");
}
