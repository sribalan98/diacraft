//! Who said yes to a data file: the person's yes holds for whoever asks later, and a program's only where its roots let the file be read (with
//! the automation roots of `docs/control-protocol.md`). The files are real ones in a scratch folder. All values are invented.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::file_access::{AutomationRoots, confine_automation};
use serde_json::{Value, json};

use super::{number_of, rows};
use crate::support::native_common::Dir;
use crate::{blank_session, run};

const TWO: &str = "ID,Name\n1,Ann\n2,Bo\n";
const THREE: &str = "ID,Name\n1,Ann\n2,Bo\n3,Cy\n";

/// A folder with `read`, the read root of a program, and `outside`, each with a `costs.csv`: two rows inside, three outside.
struct Folders {
    dir: Dir,
    roots: Arc<AutomationRoots>,
}

impl Folders {
    fn new() -> Folders {
        let dir = Dir::new();
        for folder in ["read", "outside"] {
            std::fs::create_dir(dir.path(folder)).unwrap();
        }
        dir.write("read/costs.csv", TWO.as_bytes());
        dir.write("outside/costs.csv", THREE.as_bytes());
        let roots = AutomationRoots::new(&[dir.path("read").as_ref()], &[]).unwrap().unwrap();
        Folders { dir, roots }
    }

    /// Runs a command as a program with the roots in force.
    fn program(&self, s: &mut Session, id: &str, params: Value) -> Value {
        confine_automation(Some(&self.roots), || run(s, id, params))
    }

    /// The file at `folder` imported by the person, and the drawing saved and opened in a session that picked no file; the id of the data set.
    fn reopened(&self, folder: &str) -> (Session, u32) {
        let mut s = blank_session();
        let set = number_of(
            &run(&mut s, "data.import", json!({"kind": "csv", "path": self.dir.path(&format!("{folder}/costs.csv")), "key": ["ID"]}))["set"],
        );
        run(&mut s, "file.save_as", json!({"path": self.dir.path("linked.diacraft")}));
        let mut other = blank_session();
        run(&mut other, "file.open", json!({"path": self.dir.path("linked.diacraft")}));
        (other, set)
    }

    /// Puts a link to the file outside in the place of the file inside the read root.
    #[cfg(unix)]
    fn link_out(&self) {
        std::fs::remove_file(self.dir.path("read/costs.csv")).unwrap();
        std::os::unix::fs::symlink(self.dir.path("outside/costs.csv"), self.dir.path("read/costs.csv")).unwrap();
    }
}

fn trusted(s: &mut Session) -> Value {
    run(s, "data.refresh_status", json!({}))["sets"][0]["trusted"].clone()
}

fn status(answer: &Value) -> &str {
    answer["results"][0]["status"].as_str().unwrap()
}

#[test]
fn a_yes_of_a_program_for_a_file_it_is_refused_is_no_yes() {
    let f = Folders::new();
    let (mut s, set) = f.reopened("outside");
    let answer = f.program(&mut s, "data.refresh", json!({"trust": true}));
    assert_eq!(status(&answer), "failed");
    assert!(answer["results"][0]["reason"].as_str().unwrap().contains("--automation-read-root"), "{answer}");
    assert_eq!(trusted(&mut s), json!(false), "the refused file is not one the session may read");
    assert_eq!(status(&run(&mut s, "data.refresh", json!({"sets": [set]}))), "needs_trust", "and a refresh nobody is asked about reads none of it");
}

#[test]
fn a_yes_of_a_program_for_a_file_that_could_not_be_read_is_no_yes() {
    let f = Folders::new();
    let (mut s, _) = f.reopened("read");
    std::fs::remove_file(f.dir.path("read/costs.csv")).unwrap();
    assert_eq!(status(&f.program(&mut s, "data.refresh", json!({"trust": true}))), "failed");
    assert_eq!(trusted(&mut s), json!(false));
}

#[test]
fn a_yes_of_a_program_holds_for_a_file_inside_its_read_root() {
    let f = Folders::new();
    let (mut s, set) = f.reopened("read");
    assert_eq!(status(&f.program(&mut s, "data.refresh", json!({"trust": true}))), "completed");
    f.dir.write("read/costs.csv", THREE.as_bytes());
    // The refresh by the clock and the person's, which name no program.
    assert_eq!(trusted(&mut s), json!(true));
    assert_eq!(status(&run(&mut s, "data.refresh", json!({"sets": [set]}))), "completed");
    assert_eq!(rows(&mut s, set).len(), 3);
}

/// The person's yes is kept whether or not the file can be read at that moment, and no program changes it.
#[test]
fn a_yes_of_the_person_is_kept_as_it_was_given() {
    let f = Folders::new();
    let (mut s, set) = f.reopened("outside");
    std::fs::remove_file(f.dir.path("outside/costs.csv")).unwrap();
    assert_eq!(status(&run(&mut s, "data.refresh", json!({"trust": true}))), "failed");
    f.dir.write("outside/costs.csv", TWO.as_bytes());
    assert_eq!(status(&run(&mut s, "data.refresh", json!({}))), "completed", "the person is asked once");
    // A program is judged by its roots, whatever the person said, and leaves the yes as it was.
    assert_eq!(status(&f.program(&mut s, "data.refresh", json!({"trust": true}))), "failed");
    f.dir.write("outside/costs.csv", THREE.as_bytes());
    assert_eq!(status(&run(&mut s, "data.refresh", json!({}))), "completed");
    assert_eq!(rows(&mut s, set).len(), 3);
}

#[cfg(unix)]
#[test]
fn a_file_only_a_program_said_yes_to_is_read_by_nobody_once_it_leads_outside_the_read_root() {
    let f = Folders::new();
    let mut s = blank_session();
    let set = number_of(&f.program(&mut s, "data.import", json!({"kind": "csv", "path": f.dir.path("read/costs.csv"), "key": ["ID"]}))["set"]);
    assert_eq!(trusted(&mut s), json!(true), "an import is a yes");
    f.link_out();
    assert_eq!(trusted(&mut s), json!(false));
    assert_eq!(status(&run(&mut s, "data.refresh", json!({"sets": [set]}))), "needs_trust");
    assert_eq!(rows(&mut s, set).len(), 2, "the file outside the read root was read");
    // The person says yes to it: the file is theirs to read from now on.
    assert_eq!(status(&run(&mut s, "data.refresh", json!({"trust": true}))), "completed");
    assert_eq!(status(&run(&mut s, "data.refresh", json!({}))), "completed");
    assert_eq!(rows(&mut s, set).len(), 3);
}

/// Configure Refresh reads the file again to tell the rows left out at import apart by another key: under the same yes.
#[cfg(unix)]
#[test]
fn a_new_key_reads_no_file_that_only_a_program_said_yes_to_once_it_leads_outside_the_read_root() {
    let f = Folders::new();
    let mut s = blank_session();
    let import = json!({"kind": "csv", "path": f.dir.path("read/costs.csv"), "key": ["ID"], "filter": [1]});
    let set = number_of(&f.program(&mut s, "data.import", import)["set"]);
    f.link_out();
    let why = crate::draw::data::shapedata::refused(&mut s, "data.configure_refresh", json!({"set": set, "key": "row_order"}));
    assert!(why.contains("refresh the data set first"), "{why}");
}
