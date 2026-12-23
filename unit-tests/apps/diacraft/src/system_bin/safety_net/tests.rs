use std::fs::File;
use std::path::Path;

use super::super::tests::{BYTES, Shelf, drawing, index_of, netted};

use super::*;

/// The safety net of a window over the folder of copies `copies`.
fn window_over(copies: &Path) -> SafetyNet {
    netted(Some(copies.to_owned()), &Shelf::default(), |_| {}).net.unwrap()
}

/// The index's lock file, opened as a window opens it.
fn lock_file(copies: &Path) -> File {
    File::options().create(true).truncate(false).write(true).open(copies.join("index.txt.lock")).unwrap()
}

/// Two windows may delete at once. One takes a line out of the index while the other adds one: neither loses the other's.
#[test]
fn a_line_added_while_another_window_rewrites_the_index_is_kept() {
    let (dir, file, copies) = drawing("net-two-windows");
    let (second, third) = (file.with_file_name("second.vsdx"), file.with_file_name("third.vsdx"));
    std::fs::write(&second, BYTES).unwrap();
    std::fs::write(&third, BYTES).unwrap();
    let (one, mut other) = (window_over(&copies), window_over(&copies));
    // The second window waits as long as the first needs, however busy the machine.
    other.lock_tries = 3_000;
    let gone = one.keep(&file).unwrap();
    one.keep(&second).unwrap();
    std::fs::remove_file(&gone).unwrap();
    let adding = std::cell::RefCell::new(None);
    one.unlist_with(&gone, || {
        let free = lock_file(&copies).try_lock().is_ok();
        let third = third.clone();
        let add = move || other.keep(&third).map(|_| ());
        // A lock held by the first window makes the other wait for it, so it adds its line from a thread of its own.
        if free {
            add().unwrap();
        } else {
            *adding.borrow_mut() = Some(std::thread::spawn(add));
        }
    });
    if let Some(adding) = adding.into_inner() {
        adding.join().unwrap().unwrap();
    }
    let index = index_of(&copies);
    assert!(index.contains("second.vsdx") && index.contains("third.vsdx") && !index.contains("plan.vsdx"), "{index}");
    std::fs::remove_dir_all(&dir).ok();
}

/// While another holds the index's lock through every try, no line is taken out (a line that stays does no harm), and a new copy still gets its line.
#[test]
fn an_index_another_holds_keeps_its_lines_and_still_takes_new_ones() {
    let (dir, file, copies) = drawing("net-held");
    let second = file.with_file_name("second.vsdx");
    std::fs::write(&second, BYTES).unwrap();
    let mut net = window_over(&copies);
    net.lock_tries = 2;
    let gone = net.keep(&file).unwrap();
    let held = lock_file(&copies);
    held.try_lock().unwrap();
    net.forget(&gone);
    assert!(!gone.exists(), "the copy goes");
    net.keep(&second).unwrap();
    let index = index_of(&copies);
    assert!(index.contains("plan.vsdx") && index.contains("second.vsdx"), "{index}");
    drop(held);
    net.unlist(&gone);
    let index = index_of(&copies);
    assert!(!index.contains("plan.vsdx") && index.contains("second.vsdx"), "{index}");
    std::fs::remove_dir_all(&dir).ok();
}

/// A copy is named by when it was made, the file's name and eight hex digits of its folder, in under 120 characters, and keeps the file's type.
#[test]
fn a_copys_name_says_when_what_and_where_from() {
    let stamp = "20261203T231500Z";
    let name = copy_name(stamp, "plan.vsdx", r"C:\Users\p", 1);
    let hex = name.strip_prefix("20261203T231500Z_plan_").and_then(|rest| rest.strip_suffix(".vsdx")).unwrap();
    assert!(hex.len() == 8 && hex.chars().all(|c| c.is_ascii_hexdigit()), "{name}");
    assert_ne!(copy_name(stamp, "plan.vsdx", r"D:\other", 1), name);
    assert!(copy_name(stamp, "plan.vsdx", r"C:\Users\p", 2).ends_with("-2.vsdx"));
    for file in ["x".repeat(255), format!("{}.vsdx", "é".repeat(300)), format!("a.{}", "y".repeat(300))] {
        let long = copy_name(stamp, &file, r"C:\Users\p", 100);
        assert!(long.chars().count() < 120 && long.starts_with(stamp), "{} {long}", long.chars().count());
    }
    assert!(copy_name(stamp, &format!("{}.vsdx", "x".repeat(300)), "", 1).ends_with(".vsdx"));
    assert!(!copy_name(stamp, "a\u{7}\tb.vsdx", "", 1).chars().any(char::is_control));
}
