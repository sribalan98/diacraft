//! The Details rows read of each data bar style.

pub(super) type Row = (&'static str, &'static str);

fn single(ends: &[Row], rows: &[Row]) -> Vec<Row> {
    ends.iter().chain(rows).copied().collect()
}

pub(super) fn progress_bar(ends: &[Row]) -> Vec<Row> {
    single(
        ends,
        &[
            ("Value Position", "Interior"),
            ("Value Format", ""),
            ("Value Font Size", "8 pt"),
            ("Label Position", "Top"),
            ("Label", "[Default]"),
            ("Label Font Size", "8 pt"),
            ("Callout Offset", "None"),
            ("Callout Width", "0"),
        ],
    )
}

pub(super) fn data_bar_1_or_speedometer(ends: &[Row]) -> Vec<Row> {
    single(
        ends,
        &[
            ("Value Format", ""),
            ("Value Font Size", "8 pt"),
            ("Label", "[Default]"),
            ("Label Font Size", "8 pt"),
            ("Callout Offset", "None"),
            ("Callout Width", "0"),
            ("Value Position", "Interior"),
            ("Label Position", "Top"),
        ],
    )
}

pub(super) fn data_bar_2(ends: &[Row]) -> Vec<Row> {
    single(
        ends,
        &[
            ("Value Format", ""),
            ("Value Font Size", "14 pt"),
            ("Label", "[Default]"),
            ("Label Font Size", "6 pt"),
            ("Value Position", "Left"),
            ("Label Position", "Left"),
            ("Callout Offset", "None"),
            ("Callout Width", "0"),
        ],
    )
}

pub(super) fn data_bar_3(ends: &[Row]) -> Vec<Row> {
    single(
        ends,
        &[
            ("Value Format", ""),
            ("Value Font Size", "6 pt"),
            ("Label", "[Default]"),
            ("Label Font Size", "6 pt"),
            ("Callout Offset", "None"),
            ("Callout Width", "0"),
            ("Value Position", "Interior"),
            ("Label Position", "Left"),
        ],
    )
}

pub(super) fn data_bar_4(ends: &[Row]) -> Vec<Row> {
    single(
        ends,
        &[
            ("Value Format", ""),
            ("Value Font Size", "8 pt"),
            ("Label", "[Default]"),
            ("Label Font Size", "8 pt"),
            ("Callout Offset", "None"),
            ("Callout Width", "0"),
            ("Label Position", "Top"),
            ("Value Position", "Not Shown"),
        ],
    )
}

pub(super) fn progress_circle(ends: &[Row]) -> Vec<Row> {
    single(
        ends,
        &[
            ("Value Format", ""),
            ("Value Font Size", "8 pt"),
            ("Label", "[Default]"),
            ("Label Font Size", "8 pt"),
            ("Label Position", "Bottom"),
            ("Value Position", "Right"),
            ("Callout Offset", "None"),
            ("Callout Height", "0"),
        ],
    )
}

pub(super) fn star_rating(ends: &[Row]) -> Vec<Row> {
    single(
        ends,
        &[
            ("Value Format", ""),
            ("Value Font Size", "8 pt"),
            ("Label", "[Default]"),
            ("Label Font Size", "8 pt"),
            ("Callout Offset", "None"),
            ("Callout Width", "0"),
            ("Value Position", "Not Shown"),
            ("Label Position", "Top"),
        ],
    )
}

pub(super) fn multi_bar_graph(ends: &[Row], several: &[Row]) -> Vec<Row> {
    let mut rows = single(
        ends,
        &[
            ("Value Format", ""),
            ("Value Font Size", "8 pt"),
            ("Label Font Size", "8 pt"),
            ("Callout Height", "0"),
            ("Value Position", "Interior"),
            ("Label Position", "Not Shown"),
            ("Callout Offset", "None"),
        ],
    );
    rows.extend(several);
    rows
}

pub(super) fn people_rating_or_stacked_bar_1(head: &[Row], several: &[Row]) -> Vec<Row> {
    let mut rows = head.to_vec();
    rows.push(("Callout Offset", "None"));
    rows.extend(several);
    rows.extend([("Value Position", "Interior"), ("Label Position", "Not Shown"), ("Callout Width", "0")]);
    rows
}

pub(super) fn thermometer_or_stacked_bar_2(head: &[Row], several: &[Row]) -> Vec<Row> {
    let mut rows = head.to_vec();
    rows.extend(several);
    rows.extend([("Value Position", "Interior"), ("Label Position", "Not Shown"), ("Callout Offset", "None"), ("Callout Height", "0")]);
    rows
}
