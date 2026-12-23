use std::path::PathBuf;

use diacraft_engine::Session;
use serde_json::json;

use super::*;

/// A file of `text` in a folder of its own, and its stamp as a read of it gives it.
fn read(name: &str, text: &str) -> (PathBuf, FileStamp) {
    let folder = std::env::temp_dir().join(format!("diacraft-kept-answers-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("costs.csv");
    std::fs::write(&path, text).unwrap();
    let stamp = stamp(&path);
    (path, stamp)
}

fn stamp(path: &Path) -> FileStamp {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let work = session.file_work("data.preview", &json!({"kind": "csv", "path": path.to_str().unwrap()})).unwrap().unwrap();
    work.run().stamp().unwrap()
}

fn answer(rows: usize) -> Arc<Preview> {
    Arc::new(Preview { headings: vec!["ID".to_owned()], rows: vec![vec!["1".to_owned()]; rows], ..Preview::default() })
}

#[test]
fn an_answer_stands_while_the_file_is_as_it_was_and_no_longer() {
    let (path, stamp) = read("stands", "ID\n1\n");
    let shown = path.to_str().unwrap();
    let mut kept = KeptAnswers::default();
    let (comma, tab) = (json!({"delimiter": ","}), json!({"delimiter": "tab"}));
    kept.keep(comma.clone(), &answer(1), stamp);
    kept.keep(tab.clone(), &answer(2), stamp);
    assert_eq!(kept.of(&comma, shown).map(|a| a.rows.len()), Some(1));
    assert_eq!(kept.of(&tab, shown).map(|a| a.rows.len()), Some(2));
    assert!(kept.of(&json!({"delimiter": ";"}), shown).is_none(), "the file was never read so");
    std::fs::write(&path, "ID\n1\n2\n3\n").unwrap();
    assert!(kept.of(&comma, shown).is_none(), "the file has other rows now");
    assert!(kept.of(&tab, shown).is_none(), "nor does what it said to another question stand");
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn an_answer_of_the_file_as_it_is_takes_the_place_of_those_of_the_file_as_it_was() {
    let (path, before) = read("replaced", "ID\n1\n");
    let mut kept = KeptAnswers::default();
    kept.keep(json!(1), &answer(1), before);
    std::fs::write(&path, "ID\n1\n2\n").unwrap();
    kept.keep(json!(2), &answer(2), stamp(&path));
    assert_eq!(kept.kept.iter().map(|k| k.params.clone()).collect::<Vec<_>>(), [json!(2)]);
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn the_oldest_answers_go_when_the_answers_hold_too_much_together_and_the_newest_never() {
    assert_eq!(too_many(&[], 10), 0);
    assert_eq!(too_many(&[4, 3, 3], 10), 0);
    assert_eq!(too_many(&[5, 3, 3], 10), 1);
    assert_eq!(too_many(&[1, 1, 11], 10), 2);
    assert_eq!(too_many(&[usize::MAX, usize::MAX], 10), 1);
}
