//! The masters that changed under their identities take new ones, the next free ordinals of their series, and keep none of the old. A drop into a drawing that holds
//! the old master adds the current master beside it, and the shapes of the old master stay as they are. The table below is the spec's, so that it holds the list the catalogue renews them by.

use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock};

use diacraft_doc::{Document, RawAttrs};
use serde_json::json;

use super::*;

const TABLE: &str = include_str!("renewed.tsv");

static RENEWED_ROWS: LazyLock<Vec<RenewedRow>> = LazyLock::new(|| {
    rows("cat_r16", 105)
        .iter()
        .map(|row| {
            (
                leak(row.get("stencil")),
                leak(row.get("master")),
                u16::try_from(row.i64("series")).unwrap(),
                u16::try_from(row.i64("was")).unwrap(),
                leak(row.get("given")),
            )
        })
        .collect()
});

/// `(stencil, id, series, the ordinal it held, the BaseID written now)`: the two tables, in their order.
pub(in crate::stencil) static CAT_R16: Table = Table(&RENEWED_ROWS);

/// The masters that write another identity than [`CAT_R16`] gives, for other drop sizes or for moved words and a redrawn
/// figure: each and its ordinal.
static CHANGED_AGAIN: LazyLock<Vec<(&'static str, u16)>> =
    LazyLock::new(|| rows("changed", 23).iter().map(|row| (leak(row.get("master")), u16::try_from(row.i64("ordinal")).unwrap())).collect());

/// The first row of each stencil, with the size of its old identity in millimetres, or `None` where the size did not change.
const FIRST_ROWS: [(&str, Option<(f64, f64)>); 13] = [
    ("terminator", Some((38.1, 15.24))),
    ("arrows.bent", Some((35.56, 27.94))),
    ("gane-sarson.interface", Some((40.64, 22.86))),
    ("xfunc.swimlane", Some((76.2, 19.05))),
    ("uml-class.package", Some((60.96, 40.64))),
    ("uml-usecase.actor", Some((12.7, 25.4))),
    ("uml-sequence.lifeline", Some((30.48, 76.2))),
    ("network.modem", Some((25.4, 12.7))),
    ("crows-foot.entity", Some((50.8, 30.48))),
    ("chen.entity", Some((35.56, 17.78))),
    ("decorative.star-8", None),
    ("c4.person", None),
    ("computers.storage", None),
];

#[derive(Clone, Copy)]
pub(in crate::stencil) struct Table(&'static LazyLock<Vec<RenewedRow>>);

type RenewedRow = (&'static str, &'static str, u16, u16, &'static str);

impl std::ops::Deref for Table {
    type Target = Vec<RenewedRow>;

    fn deref(&self) -> &Self::Target {
        std::ops::Deref::deref(&self.0)
    }
}

impl IntoIterator for Table {
    type Item = RenewedRow;
    type IntoIter = std::iter::Copied<std::slice::Iter<'static, RenewedRow>>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter().copied()
    }
}

fn rows(case: &str, count: usize) -> Vec<diacraft_testkit_base::tsv::Row> {
    let rows: Vec<_> = diacraft_testkit_base::tsv::rows(TABLE).into_iter().filter(|row| row.get("case") == case).collect();
    assert_eq!(rows.len(), count, "{case}");
    rows
}

fn leak(text: &str) -> &'static str {
    Box::leak(text.to_owned().into_boxed_str())
}

/// The `BaseID` of ordinal `at` of `series`.
pub(in crate::stencil) fn base_id(series: u16, at: u16) -> String {
    format!("{{D1AC{series:04X}-0000-4000-8000-{at:012X}}}")
}

/// The `BaseID` the master `id` writes today: the one gave it (`given`), or the one of a later change.
pub(in crate::stencil) fn written_now(id: &str, series: u16, given: &str) -> String {
    CHANGED_AGAIN.iter().find(|(changed, _)| *changed == id).map_or_else(|| given.to_owned(), |(_, at)| base_id(series, *at))
}

/// How many of the drawing's masters hold the `BaseID` `base`.
pub(in crate::stencil) fn count(doc: &Document, base: &str) -> usize {
    doc.masters.iter().filter(|m| m.raw.get("BaseID") == Some(base)).count()
}

#[test]
fn no_two_masters_write_one_identity_and_no_master_declares_a_new_ordinal() {
    assert_eq!(RENEWED_ROWS.len(), 105);
    let all: Vec<&MasterSpec> = stencils().iter().flat_map(|s| s.masters()).chain(line_ends::MASTERS.iter()).collect();
    let mut written: BTreeMap<String, &str> = BTreeMap::new();
    for master in &all {
        for guid in master.identities() {
            if let Some(other) = written.insert(guid.clone(), master.id) {
                assert_eq!(other, master.id, "{guid} is two masters' identity");
            }
        }
    }
    for (_, id, series, _, new) in CAT_R16 {
        for master in all.iter().filter(|m| m.identity.0 == series) {
            assert_ne!(base_id(series, master.identity.1), new, "{}: it declares the ordinal {id} writes", master.id);
        }
    }
}

/// The master of the old identity of the row at `at` of [`FIRST_ROWS`], as far as a drawing needs to tell it from today's: its name and its size, as a square under a series nobody has, so that no family's
/// catalogue or finisher touches it.
fn old_build(at: u16, name: &'static str, (width, height): (f64, f64)) -> MasterSpec {
    MasterSpec {
        identity: (999, at),
        id: "test.old-build",
        name,
        width,
        height,
        outline: Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
        points: &SIDES,
        more: &More::PLACEABLE,
    }
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the renewed list's rows are a small count, exact in f64")]
fn a_drawing_that_holds_the_masters_of_0_2_5_reads_back_as_it_was_and_a_drop_adds_the_new_master_beside_each() {
    assert_eq!(RENEWED_ROWS.len(), 105);
    assert_eq!(CHANGED_AGAIN.len(), 23);
    let rows: Vec<(&str, u16, u16, &str, MasterSpec)> = FIRST_ROWS
        .iter()
        .zip(1_u16..)
        .map(|((id, size), at)| {
            let (_, _, series, was, new) = *CAT_R16.iter().find(|row| row.1 == *id).unwrap_or_else(|| panic!("{id} is no row of the renewed list"));
            let spec = crate::stencil::find_any(id).unwrap_or_else(|| panic!("no master {id}"));
            let size = size.map_or((spec.width, spec.height), |(w, h)| (w / 25.4, h / 25.4));
            (*id, series, was, new, old_build(at, spec.name, size))
        })
        .collect();
    let mut s = Session::new();
    s.execute("file.new", &json!({"units": "us"})).unwrap();
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    s.edit_view("test", |doc: &mut Document| {
        for (at, (_, series, was, _, old)) in rows.iter().enumerate() {
            draw::drop_shape(doc, page, old, 2.0 + 3.0 * (at % 3) as f64, 2.0 + 3.0 * (at / 3) as f64).unwrap();
            let held = doc.masters.iter().position(|m| m.raw.get("BaseID") == Some(old.guid().as_str())).unwrap();
            let id = doc.masters.get(held).unwrap().id;
            let mut master = build_master_in(old, id, Units::Us);
            let base = base_id(*series, *was);
            master.unique_id = Some(format!("{{5A1D{at:04X}-1111-4222-8333-000000000001}}").into());
            let mut raw = RawAttrs::new();
            raw.push("BaseID", &base);
            master.raw = raw;
            *doc.masters.get_mut(held).unwrap() = Arc::new(master);
        }
        Ok(((), true))
    })
    .unwrap();
    let shapes = |doc: &Document| -> Vec<u32> { doc.pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect() };
    let ids = shapes(s.document().unwrap());
    assert_eq!(ids.len(), rows.len());
    let before: Vec<_> = ids.iter().map(|id| drawn(s.document().unwrap(), *id)).collect();
    let dir = super::super::flowchart_tests::Dir::new();
    for name in ["old.diacraft", "old.vsdx", "old.odg"] {
        let path = dir.path(name);
        s.execute("file.save_as", &json!({"path": path})).unwrap_or_else(|e| panic!("{name}: save: {e:?}"));
        let mut other = Session::new();
        other.execute("file.open", &json!({"path": path})).unwrap_or_else(|e| panic!("{name}: open: {e:?}"));
        let read = shapes(other.document().unwrap());
        let after: Vec<_> = read.iter().map(|id| drawn(other.document().unwrap(), *id)).collect();
        assert_eq!(after, before, "{name}: what the old masters' shapes draw");
        // A drop past the page's edge would grow the page by a sheet and move every shape (Auto Size), a page's own law and none of the identities'.
        let page = other.document().unwrap().pages.get(0).unwrap().id;
        other.execute("page.auto_size", &json!({"on": false, "page": page})).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        for (at, (id, series, was, new, _)) in rows.iter().enumerate() {
            let held = other.document().unwrap().masters.len();
            let page = other.document().unwrap().pages.get(0).unwrap().id;
            other
                .execute("shape.drop", &json!({"master": id, "page": page, "x": 2.0 + 3.0 * (at % 3) as f64, "y": 2.0 + 3.0 * (at / 3) as f64 + 1.0}))
                .unwrap_or_else(|e| panic!("{name}: {id}: drop: {e:?}"));
            let doc = other.document().unwrap();
            let old = base_id(*series, *was);
            // A master changed again writes its later identity (CHANGED_AGAIN).
            let new = &written_now(id, *series, new);
            // A Swimlane dropped makes the lanes of a flowchart and copies no master, so the drawing's own master stays alone.
            if *id == "xfunc.swimlane" {
                assert_eq!((count(doc, new), count(doc, &old), doc.masters.len()), (0, 1, held), "{name}: {id}: no master is copied");
                continue;
            }
            assert_eq!((count(doc, new), count(doc, &old)), (1, 1), "{name}: {id}: the new master beside the old one");
            assert!(doc.masters.len() > held, "{name}: {id}: a master was added");
        }
        let still: Vec<_> = read.iter().map(|id| drawn(other.document().unwrap(), *id)).collect();
        assert_eq!(still, before, "{name}: the old shapes after the new drops");
    }
}
