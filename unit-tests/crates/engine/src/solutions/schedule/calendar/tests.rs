use super::*;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

#[test]
fn a_calendar_with_no_ids_left_is_refused_and_changes_nothing() {
    let mut doc = DocBuilder::new()
        .page(
            1,
            PageBuilder::new()
                .shape(ShapeBuilder::new(1).group().cell("Width", "2").cell("Height", "2"))
                .shape(ShapeBuilder::new(u32::MAX).cell("PinX", "1").cell("PinY", "1").cell("Width", "1").cell("Height", "1")),
        )
        .build();
    let before = doc.clone();
    let today = jiff::civil::date(2026, 11, 15);
    let ask = Request { month: Some(2), year: Some(2026), ..Request::default() };
    let got = calendar(&mut doc, 1, 1, Kind::Month, &ask, today);
    assert!(matches!(&got, Err(problem) if problem.message.contains("no shape ids are left")), "{got:?}");
    assert_eq!(doc, before, "a refusal changes nothing");
}

/// Finding the day under a drop reads the corners of each calendar member: each member is read where it is in its group and not looked up by its `ID` from the top of the page,
/// so a page holding a calendar of many members costs what the page holds and not its members times the page.
#[test]
fn a_day_under_a_calendar_of_many_members_looks_each_shape_up_a_bounded_number_of_times() {
    const COPIES: u32 = 500;
    let mut group = ShapeBuilder::new(1).group();
    for k in 0..COPIES {
        group = group.child(
            ShapeBuilder::new(1_000 + k)
                .cell("PinX", "1")
                .cell("PinY", "1")
                .cell("LocPinX", "0")
                .cell("LocPinY", "0")
                .cell("Width", "1")
                .cell("Height", "1")
                .row_cell("User", None, diacraft_doc::RowKey::name("CalDay"), "Value", "46000"),
        );
    }
    let doc = DocBuilder::new().page(1, PageBuilder::new().shape(group)).build();
    let shapes = u64::from(COPIES) + 1;
    diacraft_doc::work::reset();
    let found = day_under(&doc, 1, (50.0, 50.0), 0);
    let visits = diacraft_doc::work::finds_visited();
    let linear = 64 * shapes;
    assert!(found.is_none(), "{found:?}");
    assert!(
        visits <= linear,
        "a day under a calendar of {COPIES} members on a page of {shapes} shapes visited {visits} shapes looking them up, more than {linear}"
    );
}

/// A member whose `ID` another shape also holds is read at its own place, not where the first shape with that `ID` is.
#[test]
fn a_member_with_a_repeated_id_is_read_at_its_own_place() {
    let member = |serial: &str, x: &str, y: &str, width: &str| {
        ShapeBuilder::new(5)
            .cell("PinX", x)
            .cell("PinY", y)
            .cell("LocPinX", "0")
            .cell("LocPinY", "0")
            .cell("Width", width)
            .cell("Height", width)
            .row_cell("User", None, diacraft_doc::RowKey::name("CalDay"), "Value", serial)
    };
    let group = |id: u32, member: ShapeBuilder| {
        ShapeBuilder::new(id)
            .group()
            .cell("PinX", "0")
            .cell("PinY", "0")
            .cell("LocPinX", "0")
            .cell("LocPinY", "0")
            .cell("Width", "20")
            .cell("Height", "20")
            .child(member)
    };
    let doc = DocBuilder::new()
        .page(1, PageBuilder::new().shape(group(1, member("46001", "1", "1", "1"))).shape(group(2, member("46002", "10", "10", "2"))))
        .build();
    assert_eq!(day_under(&doc, 1, (11.0, 11.0), 0), Some((2, 46002.0, 2.0)));
}
