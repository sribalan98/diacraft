//! Kani proofs of the writer's budget (and the second count of an EMF+ Dual file): the five charges of [`Out`] (`charge_points`,
//! `charge_plus_points`, `charge_plus_reader`, `charge_plus_record` and `charge_reader`). Copy, export and save make an `Out` for every EMF
//! they write. Each harness takes an `Out` of a small byte cap whose counts, Dual flag, open section and refusal are any values, and one charge
//! of any size picked from the five ([`any_charge`]): one symbolic step from any state, so the laws hold for every sequence of charges.

use super::*;
use crate::Refusal;
use crate::limits::{MAX_POINTS, READER_POINTS, READER_RECORDS, READER_WORK};

/// One charge of the budget, with its sizes.
#[derive(Clone, Copy)]
pub(super) enum Charge {
    Points(u64),
    PlusPoints(u64),
    PlusReader(u64, u64),
    PlusRecord(usize),
    Reader(u64, u64),
}

/// Everything a charge may change, and what it must leave alone, read from an `Out`.
#[derive(Clone, PartialEq)]
pub(super) struct Counts {
    pub(super) len: usize,
    pub(super) cap: usize,
    pub(super) records: u32,
    pub(super) points: u64,
    pub(super) reader_points: u64,
    pub(super) reader_work: u64,
    pub(super) dual: bool,
    pub(super) section: bool,
    pub(super) plus_points: u64,
    pub(super) plus_reader_points: u64,
    pub(super) plus_reader_work: u64,
    pub(super) reader_records: u64,
    pub(super) refused: Option<Refusal>,
}

/// Any of the five charges, of any size.
pub(super) fn any_charge() -> Charge {
    match kani::any::<u8>() {
        0 => Charge::Points(kani::any()),
        1 => Charge::PlusPoints(kani::any()),
        2 => Charge::PlusReader(kani::any(), kani::any()),
        3 => Charge::PlusRecord(kani::any()),
        _ => Charge::Reader(kani::any(), kani::any()),
    }
}

/// Makes the charge, as the writer does.
pub(super) fn charge(out: &mut Out, c: Charge) -> bool {
    match c {
        Charge::Points(n) => out.charge_points(n),
        Charge::PlusPoints(n) => out.charge_plus_points(n),
        Charge::PlusReader(points, work) => out.charge_plus_reader(points, work),
        Charge::PlusRecord(size) => out.charge_plus_record(size),
        Charge::Reader(points, work) => out.charge_reader(points, work),
    }
}

/// No refusal, or one of several kinds (the charges give only `Points` and `Reader`; the others come from the records and clips).
fn any_refusal() -> Option<Refusal> {
    match kani::any::<u8>() {
        0 => Some(Refusal::Points),
        1 => Some(Refusal::Reader),
        2 => Some(Refusal::Records),
        3 => Some(Refusal::Bytes(kani::any())),
        4 => Some(Refusal::Saves),
        _ => None,
    }
}

pub(super) fn counts(out: &Out) -> Counts {
    Counts {
        len: out.bytes.len(),
        cap: out.cap,
        records: out.records,
        points: out.points,
        reader_points: out.reader_points,
        reader_work: out.reader_work,
        dual: out.dual,
        section: out.section,
        plus_points: out.plus_points,
        plus_reader_points: out.plus_reader_points,
        plus_reader_work: out.plus_reader_work,
        reader_records: out.reader_records,
        refused: out.refused.clone(),
    }
}

/// An `Out` of a 64-byte cap, plain or Dual, its section open or not, its counts and its refusal any values.
pub(super) fn any_out() -> Out {
    let mut out = Out::new(64);
    out.dual = kani::any();
    out.section = kani::any();
    out.records = kani::any();
    out.points = kani::any();
    out.reader_points = kani::any();
    out.reader_work = kani::any();
    out.plus_points = kani::any();
    out.plus_reader_points = kani::any();
    out.plus_reader_work = kani::any();
    out.reader_records = kani::any();
    out.refused = any_refusal();
    out
}

/// `a + b <= cap`, with no wrap.
fn fits(a: u64, b: u64, cap: u64) -> bool {
    u128::from(a) + u128::from(b) <= u128::from(cap)
}

/// What a charge leaves when it passes (`None` when it must be refused), from counts of a file not yet refused: the spec of the five
/// charges, written apart from them. In an open GetDC section of a Dual file, points and reader spending count toward the EMF+ half too;
/// an EMF+ record is one record for the reader and its words plus one of work.
fn passed(b: &Counts, c: Charge) -> Option<Counts> {
    let mut a = b.clone();
    let section = b.dual && b.section;
    match c {
        Charge::Points(n) => {
            if !fits(b.points, n, MAX_POINTS) || (section && !fits(b.plus_points, n, MAX_POINTS)) {
                return None;
            }
            a.points = b.points + n;
            if section {
                a.plus_points = b.plus_points + n;
            }
        }
        Charge::PlusPoints(n) => {
            if !fits(b.plus_points, n, MAX_POINTS) {
                return None;
            }
            a.plus_points = b.plus_points + n;
        }
        Charge::PlusReader(points, work) => {
            if !fits(b.plus_reader_points, points, READER_POINTS) || !fits(b.plus_reader_work, work, READER_WORK) {
                return None;
            }
            a.plus_reader_points = b.plus_reader_points + points;
            a.plus_reader_work = b.plus_reader_work + work;
        }
        Charge::PlusRecord(size) => {
            let work = (size / 4) as u64 + 1;
            if !fits(b.reader_records, 1, READER_RECORDS)
                || !fits(b.plus_reader_points, 0, READER_POINTS)
                || !fits(b.plus_reader_work, work, READER_WORK)
            {
                return None;
            }
            a.reader_records = b.reader_records + 1;
            a.plus_reader_work = b.plus_reader_work + work;
        }
        Charge::Reader(points, work) => {
            if !fits(b.reader_points, points, READER_POINTS)
                || !fits(b.reader_work, work, READER_WORK)
                || (section && (!fits(b.plus_reader_points, points, READER_POINTS) || !fits(b.plus_reader_work, work, READER_WORK)))
            {
                return None;
            }
            a.reader_points = b.reader_points + points;
            a.reader_work = b.reader_work + work;
            if section {
                a.plus_reader_points = b.plus_reader_points + points;
                a.plus_reader_work = b.plus_reader_work + work;
            }
        }
    }
    Some(a)
}

/// The words a refused charge gives: the points cap's for the points, the reader's for its spending and records.
fn words(c: Charge) -> Refusal {
    match c {
        Charge::Points(_) | Charge::PlusPoints(_) => Refusal::Points,
        Charge::PlusReader(..) | Charge::PlusRecord(_) | Charge::Reader(..) => Refusal::Reader,
    }
}

/// A charge answers `true` exactly when the file is not refused after it: a refused charge refuses the file, and a file refused before
/// keeps the words of its first refusal. For counts of any values, past their caps too.
#[kani::proof]
fn a_charge_is_refused_exactly_when_the_file_is_refused_after_it() {
    let mut out = any_out();
    let first = out.refused.clone();
    let ok = charge(&mut out, any_charge());
    assert!(ok == out.ok());
    if first.is_some() {
        assert!(out.refused == first);
    }
    kani::cover!(ok, "a charge that passes");
    kani::cover!(!ok & first.is_none(), "the charge that refuses the file");
}

/// Once the file is refused, every later charge is refused and changes nothing: no count, no byte, not the words of the first refusal.
#[kani::proof]
fn a_refused_file_refuses_every_later_charge_and_changes_nothing() {
    let mut out = any_out();
    kani::assume(!out.ok());
    let before = counts(&out);
    let ok = charge(&mut out, any_charge());
    assert!(!ok);
    assert!(counts(&out) == before);
}

/// From a file not yet refused, a charge passes exactly when every count it adds to stays within its cap ([`passed`], the spec written
/// apart), and then it adds exactly its sizes to those counts and changes nothing else; otherwise it refuses the file with its cap's words.
/// So the budget never refuses a file that fits, and never lets one past.
#[kani::proof]
fn a_charge_passes_exactly_when_its_counts_stay_within_their_caps_and_adds_exactly_them() {
    let mut out = any_out();
    kani::assume(out.ok());
    let before = counts(&out);
    let c = any_charge();
    let ok = charge(&mut out, c);
    match passed(&before, c) {
        Some(want) => {
            assert!(ok);
            assert!(counts(&out) == want);
        }
        None => {
            assert!(!ok);
            assert!(out.refused == Some(words(c)));
        }
    }
    kani::cover!(ok & before.dual & before.section & matches!(c, Charge::Reader(..)), "a reader charge in a GetDC section");
    kani::cover!(!ok & before.dual & before.section & matches!(c, Charge::Points(_)) & (before.points == 0), "points refused by the EMF+ half only");
}
