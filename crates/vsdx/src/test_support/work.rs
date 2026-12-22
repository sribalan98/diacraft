//! Counts of the work the writer does on a package of many parts, and the reader does to hold the parts the model has no field for, for the
//! tests that hold a cost to a count: a count does not move with the load on the machine, as a time does, and a ratio of two timings (a save that keeps a macro
//! project against one that drops it) is a measure of the machine as much as of the code.
//!
//! Compiled only with the `test-support` feature, which this crate's own tests turn on; shipped code carries no counter, and the calls that bump
//! one compile to nothing. The counts are of the calling thread, and the writer works on the thread that calls it.

pub(crate) fn lookahead_changed(_ahead: &crate::ahead::Ahead, _set_aside: u64) {}

/// Shipped code never waits for the work ahead: a part no thread has begun is parsed by the read.
pub(crate) fn waits_for_the_work_ahead() -> bool {
    false
}

pub(crate) fn ahead_used() {}

pub(crate) fn ahead_abandoned(_: usize) {}

pub(crate) fn ahead_stopped() {}

pub(crate) fn rels(_: usize) {}

pub(crate) fn overrides(_: usize) {}

pub(crate) fn parts(_: usize) {}

pub(crate) fn name_probe() {}

pub(crate) fn declaration_reads(_: usize) {}

pub(crate) fn id_scan(_: usize) {}

pub(crate) fn theme_bytes(_: usize) {}

pub(crate) fn comment_entry() {}

pub(crate) fn type_scan(_: usize) {}

pub(crate) fn held_part() {}

pub(crate) fn held_rows(_: usize) {}

pub(crate) fn held_bytes(_: usize) {}

pub(crate) fn rels_parse() {}

pub(crate) fn type_rows(_: usize) {}

pub(crate) fn model_part() {}

pub(crate) fn model_row() {}

pub(crate) fn model_bytes(_: usize) {}

pub(crate) fn model_type() {}

pub(crate) fn carry_walked(_: usize) {}

pub(crate) fn carry_stamped(_: usize) {}

pub(crate) fn carry_judged(_: usize) {}

pub(crate) fn carry_blob_bytes(_: usize) {}

pub(crate) fn carry_part_read(_: usize) {}

pub(crate) fn carry_png_stamped(_: usize) {}

pub(crate) fn carry_png_checked(_: usize) {}

pub(crate) fn xml_events(_: u64) {}

/// Parses `bytes` as XML within `limits` and counts the events the parser read (`xml_events_read`, in the test build): **the reader parses a part of the document through this**, so that a part it does
/// not parse (a macro project, an object, a part of DiaCraft's) is seen to cost none.
pub(crate) fn parse(bytes: &[u8], limits: &diacraft_container::XmlLimits) -> Result<diacraft_container::xml::El, diacraft_container::XmlError> {
    let mut work = diacraft_container::Work::default();
    let out = diacraft_container::xml::parse_counted(bytes, limits, &mut work);
    xml_events(work.xml_events);
    out
}

pub(crate) fn carry_copied(_: usize) {}

pub(crate) fn object_frames(_: usize) {}

pub(crate) fn object_parts(_: usize) {}

pub(crate) fn object_bytes_read(_: usize) {}

pub(crate) fn object_bytes_copied(_: usize) {}

pub(crate) fn kept_step(_: usize) {}

pub(crate) fn kept_copy(_: usize) {}

pub(crate) fn language_sheet() {}

pub(crate) fn language_cell() {}

pub(crate) fn string_sheet() {}

pub(crate) fn string_sheet_fitted() {}
