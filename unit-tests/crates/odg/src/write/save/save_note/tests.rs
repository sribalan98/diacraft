//! The words of the notes of a save.

use super::SaveNote;

/// The note of one field says that the field shows, and the note of two that they show: the count, the verbs and the pronouns agree.
#[test]
fn the_note_of_fields_written_as_text_agrees_with_its_count() {
    let note = |fields| SaveNote::FieldAsText { page: 0, shape: 4, fields }.to_string();
    let one = note(1);
    for said in ["1 field of shape 4 on page 1 has no element", "the characters it shows now", "the field itself is"] {
        assert!(one.contains(said), "{said}: {one}");
    }
    let two = note(2);
    for said in ["2 fields of shape 4 on page 1 have no element", "the characters they show now", "the fields themselves are"] {
        assert!(two.contains(said), "{said}: {two}");
    }
}

/// A note holds the page's place in the file, which starts at 0; a person, and the engine's own notes, count the pages from 1.
#[test]
fn a_note_names_the_first_page_of_the_file_page_1() {
    let notes = [
        SaveNote::ShearDropped { page: 0, shape: 2 },
        SaveNote::RouteNotWritten { page: 0, shape: 2 },
        SaveNote::RouteNotWrittenNoPath { page: 0, shape: 2 },
        SaveNote::RouteDroppedForVersion { page: 0, shape: 2 },
        SaveNote::PathNotWritten { page: 0, shape: 2 },
        SaveNote::ObjectWords { page: 0, shape: 2 },
        SaveNote::DuplicateIds { page: 0, shapes: vec![2], count: 1 },
        SaveNote::NewShapeUnwritten { page: 0, shape: 2, attributes: 1, elements: 0, data: false, foreign: false },
        SaveNote::LineGroups { page: 0, groups: 1, glued: 0 },
        SaveNote::GlueByData { page: 0, rows: 1 },
        SaveNote::GlueLeftOut { page: 0, rows: 1 },
        SaveNote::GroupFrameNotKept { page: 0, shape: 2, glued: Vec::new(), glued_total: 0 },
        SaveNote::OutlineApproximated { page: 0, shape: 2 },
        SaveNote::ObjectStandIn { page: 0, shape: 2 },
        SaveNote::SceneTurnApproximate { page: 0, shape: 2 },
        SaveNote::LinePatternSolid { page: 0, shape: 2 },
        SaveNote::FieldWritten { page: 0, shape: 2, element: "author-name" },
        SaveNote::TextElementsNotWritten { page: 0, shape: 2, elements: 1 },
        SaveNote::TextMarkupUnbound { page: 0, shape: 2, elements: 1 },
        SaveNote::FieldAsText { page: 0, shape: 2, fields: 1 },
    ];
    for note in &notes {
        let words = note.to_string();
        assert!(words.contains("page 1") && !words.contains("page 0"), "{}: {words}", note.class());
    }
}
