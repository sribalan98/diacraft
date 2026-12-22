use std::path::{Path, PathBuf};
use std::sync::Arc;

use egui::Context;

use super::*;

/// A page that only remembers the files it was told to let go of.
#[derive(Default)]
struct Releases(std::sync::Mutex<Vec<PathBuf>>);

impl FileHost for Releases {
    fn choose(&self, _: &Context, _: crate::host::file_host::Want) -> Receiver<Option<PathBuf>> {
        std::sync::mpsc::channel().1
    }

    fn deliver(&self, _: &Context, _: &Path) -> Receiver<std::result::Result<crate::host::file_host::Delivered, String>> {
        std::sync::mpsc::channel().1
    }

    fn dropped(&self) -> Vec<crate::host::file_host::DroppedFile> {
        Vec::new()
    }

    fn refusals(&self) -> Vec<String> {
        Vec::new()
    }

    fn release(&self, path: &Path) {
        self.0.lock().unwrap().push(path.to_path_buf());
    }
}

#[test]
fn a_file_the_chooser_answered_with_is_let_go_when_the_refresh_is_dropped_before_it_is_taken() {
    let page = Arc::new(Releases::default());
    let (tx, rx) = std::sync::mpsc::channel();
    let pick = Pick { set: 1, rx, host: page.clone() };
    tx.send(Some(PathBuf::from("/web/1/costs.csv"))).unwrap();
    drop(pick);
    assert_eq!(*page.0.lock().unwrap(), [PathBuf::from("/web/1/costs.csv")]);
}

#[test]
fn a_chooser_with_no_answer_or_a_file_already_taken_lets_nothing_go() {
    let page = Arc::new(Releases::default());
    let (_waiting, rx) = std::sync::mpsc::channel::<Option<PathBuf>>();
    drop(Pick { set: 1, rx, host: page.clone() });
    let (tx2, rx2) = std::sync::mpsc::channel();
    tx2.send(None).unwrap();
    drop(Pick { set: 2, rx: rx2, host: page.clone() });
    let (tx3, rx3) = std::sync::mpsc::channel();
    tx3.send(Some(PathBuf::from("/web/1/costs.csv"))).unwrap();
    let taken = Pick { set: 3, rx: rx3, host: page.clone() };
    assert!(taken.rx.try_recv().is_ok());
    drop(taken);
    assert!(page.0.lock().unwrap().is_empty());
}
