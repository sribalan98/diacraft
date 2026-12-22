//! What a read charges for its model (`Report::model_bytes`, the budget `Limits::max_model_bytes` holds) against what the read keeps, **counted** by the binary's allocator
//! (`GLOBAL` in `main.rs`), as the other readers' prices are held: the charge covers the bytes kept, an eighth of them for the size classes of the app's allocator
//! and, for each allocation, the most the system's adds to one. It is not far over that, since what it counts too much is a drawing the reader refuses for nothing.
//!
//! A child process reads each drawing, so that no other test's allocations are in the count. A unit's price is the difference of a drawing of many units and one of one.

use std::process::Command;

use diacraft_mxfile::{Limits, read};
use diacraft_testkit::mxfile::{COUNTED_KINDS, counted_file};
use stats_alloc::Region;

use crate::GLOBAL;

/// The kind a child counts.
const KIND: &str = "DIACRAFT_MXFILE_COUNTED_KIND";

/// The most a charge may be of what the law asks, in hundredths.
const MOST: u64 = 115;

/// The units of the larger file of `kind`: one more than a power of two, so that a vector that grows by doubling keeps room for twice what it holds. A page costs more to read.
fn many(kind: &str) -> usize {
    if kind == "pages" { 129 } else { 1_025 }
}

/// The charge for a drawing of `n` units of `kind`, and what the law asks for what its read keeps (the whole of it, the report and the empty drawing's root too).
fn counted(kind: &str, n: usize) -> (u64, u64) {
    let xml = counted_file(kind, n);
    let region = Region::new(GLOBAL);
    let made = read(xml.as_bytes(), &Limits::default()).unwrap_or_else(|e| panic!("{kind}: {e:?}"));
    let change = region.change();
    let bytes = change.bytes_allocated.saturating_sub(change.bytes_deallocated) as u64;
    let blocks = change.allocations.saturating_sub(change.deallocations) as u64;
    (made.report.model_bytes, bytes + bytes / 8 + 24 * blocks)
}

#[test]
fn counted_child() {
    let Ok(kind) = std::env::var(KIND) else { return };
    // A read of one first, so that what the reader keeps for the life of the process is not in the count.
    let _ = counted(&kind, 1);
    let ((none, root), (one, least), (all, most)) = (counted(&kind, 0), counted(&kind, 1), counted(&kind, many(&kind)));
    println!("counted {} {} {none} {root}", all - one, most - least);
}

#[test]
fn the_charge_for_a_model_covers_what_it_keeps_and_is_not_far_over_it() {
    let mut wrong = Vec::new();
    for kind in COUNTED_KINDS {
        let out = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "model::memory_counted::counted_child", "--nocapture", "--test-threads=1"])
            .env(KIND, kind)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stdout).into_owned();
        let line = said.split("counted ").nth(1).and_then(|t| t.lines().next()).unwrap_or_else(|| panic!("{kind}: {said}"));
        let mut figures = line.split(' ').map(|f| f.parse::<u64>().unwrap());
        let (charged, law, none, root) = (figures.next().unwrap(), figures.next().unwrap(), figures.next().unwrap(), figures.next().unwrap());
        let units = many(kind) as u64 - 1;
        println!(
            "{kind}: charged {} a unit, the law asks {}, {}%; the empty drawing is charged {none}, the law asks {root}",
            charged / units,
            law / units,
            charged * 100 / law
        );
        if charged < law || charged * 100 > law * MOST {
            wrong.push(format!("{kind}: charged {} a unit, the law asks {}", charged / units, law / units));
        }
        if none < root {
            wrong.push(format!("{kind}: the empty drawing is charged {none}, the law asks {root}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
