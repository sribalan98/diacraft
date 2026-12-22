//! Measurements of a draw.io finish for tests.

pub(crate) use crate::tally::io::Peaks;

use diacraft_doc::Document;

use super::Room;

impl Room {
    pub(crate) fn measure(doc: &mut Document, report: &diacraft_mxfile::Report) -> (super::super::Finished, Peaks) {
        let room = Self::new(doc, u64::MAX).unwrap();
        crate::tally::io::begin_room_peaks();
        let finished = room.enter(|| super::super::finish(doc, report));
        assert!(room.accepted(doc));
        let scratch = room.lock().scratch;
        assert_eq!(scratch, 0);
        (finished, crate::tally::io::take_room_peaks())
    }
}
