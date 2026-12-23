//! A drawing that the reader admits and no save has the room for: its first page is most of a large model, in long formulas, whose trees are what the model holds and the file does not, and both of its pages have long
//! texts, which the file holds as they are.

#[cfg(target_os = "linux")]
use std::process::Command;

use std::fmt::Write as _;

use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder};
use serde_json::json;

use super::status_kib;
use crate::support::odg_build::Dir;

/// Megabytes of text on each of the two pages, and thousands of formula nodes on the first.
const SIZES: &str = "ENGINE_VSDX_NO_ROOM";

/// Shapes on each page.
const SHAPES: usize = 3_750;

/// `len` letters and digits that a compression takes little from, by `seed`.
fn text(seed: &mut u64, len: usize) -> String {
    let mut out = String::with_capacity(len);
    while out.len() < len {
        *seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        let _ = write!(out, "{:x}", *seed >> 16);
    }
    out.truncate(len);
    out
}

/// A page of [`SHAPES`] shapes with `text_bytes` of text between them, whose widths are the largest of `nodes` numbers between them.
fn page(seed: &mut u64, text_bytes: usize, nodes: usize) -> String {
    let mut out = String::with_capacity(text_bytes + nodes * 2 + SHAPES * 200);
    let numbers = vec!["1"; (nodes / SHAPES).max(1)].join(",");
    for id in 1..=SHAPES {
        let words = text(seed, text_bytes / SHAPES);
        let _ = write!(
            out,
            "<Shape ID=\"{id}\" Type=\"Shape\"><Cell N=\"PinX\" V=\"{id}\"/><Cell N=\"PinY\" V=\"1\"/><Cell N=\"Width\" V=\"1\" F=\"MAX({numbers})\"/><Text>{words}</Text></Shape>"
        );
    }
    out
}

#[test]
#[ignore = "run by the test below under `ulimit -v`; alone it needs the sizes in the environment"]
fn vsdx_no_room_child() {
    let sizes = std::env::var(SIZES).expect("the sizes");
    let (text_mb, nodes) = sizes.split_once(':').map(|(a, b)| (a.parse::<usize>().unwrap(), b.parse::<usize>().unwrap())).expect("text:nodes");
    let dir = Dir::new();
    let path = {
        let mut seed = 7;
        let first = page(&mut seed, text_mb * 1_000_000, nodes * 1_000);
        let mut builder = VsdxBuilder::new().page(PageSpec::new(1, "One").shapes(&first));
        drop(first);
        builder = builder.page(PageSpec::new(2, "Two").shapes(&page(&mut seed, text_mb * 1_000_000, 0)));
        dir.write("a.vsdx", &builder.build())
    };
    let mut s = Session::new();
    s.execute("file.open", &json!({ "path": path })).expect("the reader admits the package");
    let held = s.model_held().unwrap_or(0) >> 20;
    s.execute("shape.move", &json!({ "ids": [1], "dx": 0.5, "dy": 0.0 })).expect("an edit");
    let out = s.execute("file.save_as", &json!({ "path": dir.path("out.vsdx") }));
    let said = out.map(|_| "saved".to_owned()).unwrap_or_else(|e| e.to_string());
    println!("NOROOM {sizes}: held {held} MiB, {said:?}, VmPeak {} MiB", status_kib("VmPeak") >> 10);
    println!("no room: no abort");
}

/// The sizes `200:7500` make a drawing that holds 1,330 MiB; its save would hold 3,232 MiB, which is more than the 2,883 MiB that it may.
#[test]
#[cfg(target_os = "linux")]
fn a_vsdx_whose_largest_page_has_no_room_beside_the_drawing_is_read_and_refused_in_words_at_the_save() {
    let exe = std::env::current_exe().unwrap();
    let script =
        "ulimit -v 3000000 && exec \"$0\" --exact io::disk::vsdx_save_peak::no_room::vsdx_no_room_child --ignored --nocapture --test-threads=1";
    let out = Command::new("/bin/sh").arg("-c").arg(script).arg(exe).env(SIZES, "200:7500").output().unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success() && text.contains("no room: no abort"), "{text}");
    let line = text.lines().find(|l| l.contains("NOROOM")).unwrap_or_default();
    assert!(line.contains("could not be saved") && line.contains("a second copy of the largest page"), "{line}");
}
