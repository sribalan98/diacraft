//! What DiaCraft makes of another program's change to a plant of an `.odg` that says no places for the plant's parts (`diacraft:member-positions`), which a save leaves out when the check of
//! the places does not fit in its memory. A plant is a group whose parts hold formulas for their places. (a) A plant moved whole and (b) a part moved so that the box round the plant changes
//! are noticed by the group's frame, and the other program's change stands. (c) A part moved inside that box is not noticed, and the part goes back by its formula.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_container::zip::{ArchiveWriter, Method};
use serde_json::{Value, json};

use crate::Session;

const PLANTS: &str = "crops-vegetables";
const MM: f64 = 25.4;

/// The plant, and its part that is smaller than the plant, so that it can move inside the box round the plant.
const PLANT: u32 = 1;
const PART: u32 = 3;
/// The place of [`PART`] among the elements of the plant's parts.
const PART_AT: usize = 1;

/// The attribute that says where a save put a part.
const PLACES: &str = " diacraft:member-positions=\"";

const FRAME_LEFT_OUT: &str = "DiaCraft's frame of a group is left out";
const PLACE_CHANGED: &str = "a group member's position changed in the drawing";

/// The words of a save that wrote the file without the places.
const NOT_RECORDED: &str = "the places of the parts of grouped shapes were not recorded";

/// The memory given to a save of one plant: it holds the save, and not the read that checks the places.
const ROOM_OF_ONE: u64 = 5_000_000;
/// The memory given to the saves of a bed of three plants of the crop with the most outline points: it holds the first save with the read that checks the places, and the second save, which has the
/// drawing of the file beside it, without that read.
const ROOM_OF_A_BED: u64 = 120_000_000;

/// A scratch folder, removed on drop.
struct Dir(PathBuf);

impl Dir {
    fn new() -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-engine-places-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }

    fn path(&self, name: &str) -> String {
        self.0.join(name).to_str().unwrap().to_owned()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

fn page(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().next().unwrap().id
}

/// A new drawing with the plants' stencil open, and the master `name` of it.
fn with_master(name: &str) -> (Session, Value) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "us" }));
    run(&mut s, "stencil.open", json!({ "id": PLANTS }));
    let listed = run(&mut s, "stencil.list", json!({}));
    let stencil = listed["stencils"].as_array().unwrap().iter().find(|e| e["id"] == PLANTS).unwrap();
    let master = stencil["masters"].as_array().unwrap().iter().find(|m| m["name"] == name).unwrap()["id"].clone();
    (s, master)
}

/// One plant 2 inches wide at (3, 5), with its spacing set, so that its art is smaller than the plant.
fn plant() -> Session {
    let (mut s, master) = with_master("Bibb Lettuce");
    let page = page(&s);
    run(&mut s, "shape.drop", json!({ "stencil": PLANTS, "master": master, "page": page, "x": 3.0, "y": 5.0 }));
    run(&mut s, "shapedata.set", json!({ "id": PLANT, "page": page, "row": "Spacing", "value": "2 in" }));
    s
}

/// Three plants in a row of the crop with the most outline points.
fn bed() -> Session {
    let (mut s, master) = with_master("Curly Endive");
    let page = page(&s);
    for x in 1..=3 {
        run(&mut s, "shape.drop", json!({ "stencil": PLANTS, "master": master, "page": page, "x": x, "y": 1.0 }));
    }
    s
}

fn content(bytes: &[u8]) -> String {
    let package = diacraft_odg::Package::read(bytes, &diacraft_odg::Limits::default()).unwrap();
    String::from_utf8(package.part("content.xml").unwrap().to_vec()).unwrap()
}

/// The package `bytes` with its `content.xml` replaced.
fn with_content(bytes: &[u8], content: &str) -> Vec<u8> {
    let package = diacraft_odg::Package::read(bytes, &diacraft_odg::Limits::default()).unwrap();
    let mut names: Vec<&str> = package.parts().collect();
    names.sort_by_key(|name| *name != "mimetype");
    let mut writer = ArchiveWriter::new();
    for name in names {
        let data = if name == "content.xml" { content.as_bytes() } else { package.part(name).unwrap() };
        writer.add(name, data, if name == "mimetype" { Method::Stored } else { Method::Deflated }).unwrap();
    }
    for folder in package.folders() {
        writer.add_directory(folder).unwrap();
    }
    writer.finish().unwrap()
}

/// The plant's file with the places of its parts, and the same file without them.
fn saved(dir: &Dir) -> (Vec<u8>, Vec<u8>) {
    let path = dir.path("plant.odg");
    run(&mut plant(), "file.save_as", json!({ "path": path }));
    let bytes = std::fs::read(path).unwrap();
    let full = content(&bytes);
    let mut bare = full.clone();
    while let Some(at) = bare.find(PLACES) {
        let value = at + PLACES.len();
        let end = value + bare[value..].find('"').unwrap() + 1;
        bare.replace_range(at..end, "");
    }
    assert!(bare.len() < full.len(), "a save says the places of the parts");
    let bare = with_content(&bytes, &bare);
    (bytes, bare)
}

/// `bytes` as another program leaves it that moved the parts `which` names (by their order in the file) `by` millimetres to the right.
fn moved(bytes: &[u8], which: impl Fn(usize) -> bool, by: f64) -> Vec<u8> {
    let content = content(bytes);
    let mut out = String::new();
    for (at, piece) in content.split_inclusive("<draw:custom-shape ").enumerate() {
        // The piece after the n-th start of an element holds that element's attributes.
        let Some(element) = at.checked_sub(1).filter(|n| which(*n)) else {
            out.push_str(piece);
            continue;
        };
        let start = piece.find("svg:x=\"").unwrap_or_else(|| panic!("part {element} has a place")) + "svg:x=\"".len();
        let end = start + piece[start..].find("in\"").unwrap();
        let x: f64 = piece[start..end].parse().unwrap();
        out.push_str(&format!("{}{}{}", &piece[..start], x + by / MM, &piece[end..]));
    }
    assert_ne!(out, content, "something moved");
    with_content(bytes, &out)
}

/// The drawing open, and what the open warned of.
fn open(dir: &Dir, bytes: &[u8]) -> (Session, Vec<String>) {
    let path = dir.path("moved.odg");
    std::fs::write(&path, bytes).unwrap();
    reopen(&path)
}

fn reopen(path: &str) -> (Session, Vec<String>) {
    let mut s = Session::isolated();
    let answer = run(&mut s, "file.open", json!({ "path": path }));
    let said = answer["file"]["warnings"].as_array().unwrap().iter().map(|w| w.as_str().unwrap().to_owned()).collect();
    (s, said)
}

/// A cell's number in inches, and its formula.
fn cell(s: &mut Session, id: u32, name: &str) -> (f64, String) {
    let page = page(s);
    let answer = run(s, "sheet.cell", json!({ "id": id, "page": page, "cell": name }));
    let number = answer["value"].as_f64().or_else(|| answer["value"].as_str().and_then(|t| t.parse().ok())).unwrap_or_else(|| panic!("{answer}"));
    (number, answer["formula"].as_str().unwrap_or_default().to_owned())
}

#[track_caller]
fn at(s: &mut Session, id: u32, name: &str, want: f64) {
    let (is, formula) = cell(s, id, name);
    assert!((is - want).abs() < 1e-3, "{name} of shape {id} is {is} ({formula}), not {want}");
}

/// The plant's own width set, which every part's place follows by its formula.
fn widen(s: &mut Session, to: &str) {
    let page = page(s);
    run(s, "sheet.set_cell", json!({ "id": PLANT, "page": page, "cell": "Width", "formula": to, "force": true }));
}

/// (a) A plant moved whole is where the other program put it, and its parts keep their places in it and their formulas.
#[test]
fn a_plant_another_program_moved_stands_where_it_was_put_without_the_places_of_its_parts() {
    let dir = Dir::new();
    let (_, bare) = saved(&dir);
    let (mut s, said) = open(&dir, &moved(&bare, |_| true, 20.0));
    assert_eq!(said, [""; 0], "nothing was lost");
    at(&mut s, PLANT, "PinX", 3.0 + 20.0 / MM);
    at(&mut s, PLANT, "Width", 2.0);
    at(&mut s, PART, "PinX", 1.0);
    assert!(cell(&mut s, PART, "PinX").1.contains("Width*0.5"), "the part's formula is kept");

    widen(&mut s, "3 in");
    at(&mut s, PLANT, "PinX", 3.0 + 20.0 / MM);
    at(&mut s, PART, "PinX", 1.5);
}

/// (b) A part moved so that the box round the plant changes: the open says so, the plant is the box of its parts as they are now, and the part stands where the other program put it,
/// also after the drawing is changed, saved and opened again.
#[test]
fn a_part_moved_out_of_its_plants_box_stands_where_it_was_put_without_the_places_of_the_parts() {
    let dir = Dir::new();
    let (_, bare) = saved(&dir);
    let (mut s, said) = open(&dir, &moved(&bare, |n| n == PART_AT, 30.0));
    assert!(said.iter().any(|w| w.contains(FRAME_LEFT_OUT)), "the open says what changed: {said:?}");
    let (width, place) = (1.0 + 30.0 / MM + 0.6, 1.0 + 30.0 / MM);
    at(&mut s, PLANT, "Width", width);
    at(&mut s, PLANT, "PinX", 2.0 + width / 2.0);
    at(&mut s, PART, "PinX", place);
    at(&mut s, PART - 1, "PinX", 1.0);

    let on = page(&s);
    run(&mut s, "shape.move", json!({ "page": on, "ids": [PLANT], "dx": 0.5, "dy": 0.0 }));
    at(&mut s, PART, "PinX", place);
    let again = dir.path("again.odg");
    run(&mut s, "file.save_as", json!({ "path": again }));
    let (mut s, _) = reopen(&again);
    at(&mut s, PLANT, "Width", width);
    at(&mut s, PART, "PinX", place);
}

/// (c) A part moved inside the box round the plant is **not** noticed: the open says nothing and the part keeps the formula of its place, by which it goes back when the plant's size changes.
/// In a file that says the places the same change is noticed, the formula goes and the part stays.
#[test]
fn a_part_moved_inside_its_plants_box_goes_back_by_its_formula_without_the_places_of_the_parts() {
    let dir = Dir::new();
    let (full, bare) = saved(&dir);
    let place = 1.0 + 5.0 / MM;

    let (mut s, said) = open(&dir, &moved(&bare, |n| n == PART_AT, 5.0));
    assert_eq!(said, [""; 0], "the change is not noticed");
    at(&mut s, PLANT, "Width", 2.0);
    at(&mut s, PART, "PinX", place);
    assert!(cell(&mut s, PART, "PinX").1.contains("Width*0.5"), "the part keeps its formula");
    widen(&mut s, "3 in");
    at(&mut s, PART, "PinX", 1.5);

    let (mut s, said) = open(&dir, &moved(&full, |n| n == PART_AT, 5.0));
    assert!(said.iter().any(|w| w.contains(PLACE_CHANGED)), "with the places the change is noticed: {said:?}");
    at(&mut s, PART, "PinX", place);
    widen(&mut s, "3 in");
    at(&mut s, PART, "PinX", place);
}

/// Runs the command `save` in a save's memory of `room` bytes and returns what it warned of.
fn saved_in(room: u64, s: &mut Session, save: &str, params: &Value) -> Vec<String> {
    crate::tally::io::set_memory_override(Some(room));
    let answer = s.execute(save, params);
    crate::tally::io::set_memory_override(None);
    let answer = answer.unwrap_or_else(|e| panic!("{save} in {room} bytes: {e}"));
    answer["warnings"].as_array().unwrap().iter().map(|w| w.as_str().unwrap().to_owned()).collect()
}

/// **A save whose memory does not hold the check of the places writes the file these tests are of**: the drawing whole, no places, and words that say so.
#[test]
fn a_save_with_no_memory_for_the_check_writes_the_file_without_the_places() {
    let dir = Dir::new();
    let (_, bare) = saved(&dir);
    let path = dir.path("small.odg");
    let said = saved_in(ROOM_OF_ONE, &mut plant(), "file.save_as", &json!({ "path": path }));
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains(NOT_RECORDED), "{said:?}");
    assert_eq!(content(&std::fs::read(&path).unwrap()), content(&bare));
}

/// **A bed of the densest crop is saved with every outline a path, and is saved again after a change** in a memory that holds the check of the places in the first save and not in the second, as a
/// garden of many times its plants has it in the memory of a save.
#[test]
fn a_dense_bed_keeps_its_outlines_and_is_saved_again_after_a_change_in_a_small_memory() {
    let dir = Dir::new();
    let path = dir.path("bed.odg");
    let said = saved_in(ROOM_OF_A_BED, &mut bed(), "file.save_as", &json!({ "path": path }));
    assert_eq!(said, [""; 0], "every outline is a path, and the places are recorded");
    assert!(content(&std::fs::read(&path).unwrap()).contains(PLACES));

    let (mut s, said) = reopen(&path);
    assert_eq!(said, [""; 0], "the file opens as it was saved");
    let on = page(&s);
    run(&mut s, "shape.move", json!({ "page": on, "ids": [PLANT], "dx": 0.5, "dy": 0.0 }));
    let said = saved_in(ROOM_OF_A_BED, &mut s, "file.save", &json!({}));
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains(NOT_RECORDED), "{said:?}");

    let (mut s, said) = reopen(&path);
    assert_eq!(said, [""; 0], "the changed file opens");
    at(&mut s, PLANT, "PinX", 1.5);
    let place = cell(&mut bed(), PART, "PinX").0;
    at(&mut s, PART, "PinX", place);
}
