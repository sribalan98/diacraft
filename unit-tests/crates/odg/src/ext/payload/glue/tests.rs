use super::super::*;
use crate::limits::Limits;

/// A token that reads as no glue is left out with a warning, a second token for an end is too, and no more than two are read.
#[test]
fn a_token_of_glue_that_names_nothing_is_left_out() {
    let read = |text: &str| {
        let pairs = vec![(names::CONNECTS.to_owned(), text.to_owned())];
        decode_free(&Limits::default(), 1_000, &pairs).unwrap().0.connects
    };
    assert_eq!(
        read("b5:101:9:Connections_2EX2:1000000:2000000"),
        vec![Glue {
            begin: true,
            to_sheet: 5,
            to_part: Some(101),
            from_part: Some(9),
            to_cell: "Connections.X2".to_owned(),
            at: (1_000_000, 2_000_000)
        }]
    );
    assert_eq!(read("b5:_:_:A:0:0").first().map(|g| (g.to_part, g.from_part)), Some((None, None)), "no part is `_`");
    for bad in [
        "",
        "x5:1:1:A:0:0",
        "b:1:1:A:0:0",
        "b05:1:1:A:0:0",
        "b5:1:1::0:0",
        "b5:1:1:A",
        "b5:1:1:A:0",
        "b5:1:1:A:0:y",
        "b5:1:1:A:0:0:0",
        "b5:1:A:0:0",
        "b5:01:1:A:0:0",
        "b5:1:1:_:0:0",
        "b-1:1:1:A:0:0",
        "b4294967296:1:1:A:0:0",
        "b5 :1:1:A:0:0",
    ] {
        assert!(read(bad).is_empty(), "{bad:?} names no glue");
    }
    let many = read("b1:1:1:A:0:0 b2:1:1:A:0:0 e3:1:1:A:0:0 e4:1:1:A:0:0 b5:1:1:A:0:0");
    assert_eq!(
        many.iter().map(|g| (g.begin, g.to_sheet)).collect::<Vec<_>>(),
        [(true, 1)],
        "two tokens are read, and the second of the begin is left out"
    );
    assert_eq!(read(&"b1:1:1:A:0:0 ".repeat(100_000)).len(), 1);
}

/// A place is below 1e15 millionths of an inch, so that the float it is compared as holds it exactly: a token that names one further out is no glue.
#[test]
fn a_place_of_1e15_millionths_of_an_inch_or_more_is_no_glue() {
    let at = |x: i64, y: i64| Glue::parse(&format!("b3:_:_:Connections_2EX1:{x}:{y}")).map(|g| g.at);
    let most = 999_999_999_999_999;
    assert_eq!(at(most, -most), Some((most, -most)), "one millionth short");
    for (x, y) in [(most + 1, 0), (-most - 1, 0), (0, most + 1), (0, i64::MIN)] {
        assert_eq!(at(x, y), None, "{x} {y}");
    }
}
