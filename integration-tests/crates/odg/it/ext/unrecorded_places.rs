//! A save that has not the memory to measure where the file puts the members of the groups it changed (`diacraft:member-positions`): it goes on without them, and leaves no record of an earlier save that
//! a read would take for its own.

use std::sync::Arc;

use diacraft_odg::{Limits, OriginalPackage, SaveNote, WriteError, WriteOptions, Written, read, write_with};

use crate::ext::tier3::{edited, group_with_position_formulas, member_pin, position_owners, refit_left};
use crate::write::plan::write_core::{Open, open_bytes, part};

/// `drawing` saved into its own file in `memory` bytes.
fn save(drawing: &Open, memory: u64) -> Result<Written, WriteError> {
    let options = WriteOptions { limits: Limits { max_write_memory: memory, ..Limits::default() }, ..WriteOptions::default() };
    write_with(&drawing.doc, Some(&OriginalPackage { bytes: &drawing.bytes, index: &drawing.index }), &options)
}

/// The least memory `drawing` is saved in.
fn least(drawing: &Open) -> u64 {
    let (mut no, mut yes) = (0, Limits::default().max_write_memory);
    while yes - no > 1 {
        let mid = no + (yes - no) / 2;
        if save(drawing, mid).is_ok() { yes = mid } else { no = mid }
    }
    yes
}

/// `bytes` opened, with the left member of the first page's group moved a quarter inch right: the group's corner moves with it, and the other member, which stays on the page, is that much nearer to it.
fn changed(bytes: Vec<u8>) -> Open {
    let mut drawing = open_bytes(bytes);
    let page = Arc::make_mut(drawing.doc.pages.get_mut(0).unwrap());
    refit_left(Arc::make_mut(page.shapes.get_mut(0).unwrap()), 0.25);
    drawing
}

fn records(bytes: &[u8]) -> usize {
    part(bytes, "content.xml").matches("member-positions=").count()
}

/// **The least memory a changed drawing is saved in does not hold the read of the places, and the save is made**: it says so, the record of the earlier save is gone, and the member that stayed keeps
/// its formula when the file is read. The old record would have taken its nearer place for another program's move.
#[test]
fn a_changed_group_whose_places_are_not_measured_has_no_record_and_keeps_its_formulas() {
    let formula = Some("Width*2.5".to_owned());
    let legacy = open_bytes(group_with_position_formulas().bytes());
    let first = write_with(&legacy.doc, None, &WriteOptions::default()).unwrap().bytes;
    assert_eq!(records(&first), 1);
    let drawing = changed(first);
    let tight = save(&drawing, least(&drawing)).unwrap();
    assert_eq!(tight.notes, [SaveNote::MemberPlacesNotRecorded]);
    assert_eq!(records(&tight.bytes), 0);
    assert_eq!(member_pin(&tight.bytes, "PinX"), (2.25, formula.clone()));
    assert_eq!(read(&tight.bytes, &Limits::default()).unwrap().1.warned("diacraft_stale"), 0);

    // With the memory every save has, nothing is left out.
    let roomy = save(&drawing, Limits::default().max_write_memory).unwrap();
    assert_eq!((roomy.notes.as_slice(), records(&roomy.bytes)), (&[][..], 1));
    assert_eq!(member_pin(&roomy.bytes, "PinX"), (2.25, formula.clone()));

    // A member with no record gets none from a later change of its group: no save can tell whether another program moved it since. It keeps its formula through that change too.
    let mut again = open_bytes(tight.bytes);
    refit_left(Arc::make_mut(Arc::make_mut(again.doc.pages.get_mut(0).unwrap()).shapes.get_mut(0).unwrap()), 0.25);
    let later = save(&again, Limits::default().max_write_memory).unwrap();
    assert_eq!((later.notes.as_slice(), records(&later.bytes)), (&[][..], 0));
    assert_eq!(member_pin(&later.bytes, "PinX"), (2.0, formula));
}

/// The member of a group the save did not change keeps its record, by which a later read still tells another program's move. Where the two share a style the record goes with the style, and neither is
/// judged.
#[test]
fn the_member_of_an_unchanged_group_keeps_its_record_unless_it_shares_the_style() {
    for shared in [false, true] {
        let drawing = changed(position_owners(shared).bytes());
        let saved = save(&drawing, least(&drawing)).unwrap();
        assert_eq!(saved.notes, [SaveNote::MemberPlacesNotRecorded], "shared: {shared}");
        assert_eq!(records(&saved.bytes), usize::from(!shared), "shared: {shared}");
        let pins = |bytes: &[u8]| -> Vec<(Option<f64>, Option<String>)> {
            let (doc, _) = read(bytes, &Limits::default()).unwrap();
            let mut pins = Vec::new();
            for page in &doc.pages {
                let cell = page.shapes.get(0).unwrap().children.get(1).unwrap().sheet.cell("PinX").cloned().unwrap();
                pins.push((cell.value.as_ref().and_then(diacraft_doc::Value::number), cell.formula.text().map(str::to_owned)));
            }
            pins
        };
        let formula = Some("Width*2.5".to_owned());
        assert_eq!(pins(&saved.bytes), [(Some(2.25), formula.clone()), (Some(2.5), formula.clone())], "shared: {shared}");
        // Another program moves the right member of both groups by half an inch.
        let moved = edited(&saved.bytes, |xml| xml.replace(r#"svg:x="4in""#, r#"svg:x="4.5in""#));
        let kept = if shared { formula.clone() } else { None };
        assert_eq!(pins(&moved), [(Some(2.75), formula), (Some(3.0), kept)], "shared: {shared}");
    }
}
