use super::*;

/// 1 July 2009 at 23:30 UTC: a day whose date is a single digit, on which most zones are not at UTC's date or hour.
fn a_summer_night() -> i64 {
    "2009-07-01T23:30:00Z".parse::<jiff::Timestamp>().unwrap().as_second()
}

/// A print told in the United States' formats.
fn us(origin: PrintOrigin) -> PrintOrigin {
    PrintOrigin { region: Some("en-US".to_owned()), ..origin }
}

/// The date and time fields are the computer's local date and time, written in the region's formats: in the United
/// States the short date `7/1/09`, the full date `Wednesday, July 1, 2009` (no zero before the day) and the time with seconds `11:30:00 PM`.
#[test]
fn the_date_and_time_fields_are_the_computers_local_ones_in_the_regions_formats() {
    let at = a_summer_night();
    let fields = us(PrintOrigin { unix_seconds: Some(at), ..PrintOrigin::default() }).fields(&Document::new_blank());
    let local = TimeZone::system().to_datetime(jiff::Timestamp::from_second(at).unwrap());
    let short = format!("{}/{}/{:02}", local.month(), local.day(), local.year() % 100);
    assert_eq!(fields.short_date, short);
    assert_eq!(fields.long_date, local.strftime("%A, %B %-d, %Y").to_string());
    assert_eq!(fields.time, local.strftime("%-I:%M:%S %p").to_string());
    assert_eq!(fields.short_time, local.strftime("%H:%M").to_string());
}

#[test]
fn the_fields_are_told_in_the_zone_the_print_names() {
    let doc = Document::new_blank();
    let told = |hours: i8| {
        let zone = TimeZone::fixed(jiff::tz::Offset::from_hours(hours).unwrap());
        let fields = us(PrintOrigin { unix_seconds: Some(a_summer_night()), zone: Some(zone), ..PrintOrigin::default() }).fields(&doc);
        (fields.short_date, fields.long_date, fields.time)
    };
    let owned = |a: &str, b: &str, c: &str| (a.to_owned(), b.to_owned(), c.to_owned());
    assert_eq!(told(0), owned("7/1/09", "Wednesday, July 1, 2009", "11:30:00 PM"));
    assert_eq!(told(-5), owned("7/1/09", "Wednesday, July 1, 2009", "6:30:00 PM"));
    assert_eq!(told(3), owned("7/2/09", "Thursday, July 2, 2009", "2:30:00 AM"));
    // No time, no date: a print with no clock fills only the names.
    let fields = PrintOrigin::default().fields(&doc);
    assert!(fields.short_date.is_empty() && fields.long_date.is_empty() && fields.time.is_empty());
}

/// F: `&t` prints the time with seconds as the region writes it, and `&T` hours and minutes on the 24-hour clock.
#[test]
fn the_time_has_seconds_and_the_short_time_hours_and_minutes() {
    let zone = TimeZone::fixed(jiff::tz::Offset::from_hours(0).unwrap());
    let fields = us(PrintOrigin { unix_seconds: Some(a_summer_night()), zone: Some(zone), ..PrintOrigin::default() }).fields(&Document::new_blank());
    assert_eq!((fields.time.as_str(), fields.short_time.as_str()), ("11:30:00 PM", "23:30"));
}

/// The formats follow the region: German writes its own month and day names and a 24-hour clock, Japanese its own date order; `&T` is hours and
/// minutes on the 24-hour clock in every region. The space CLDR puts before AM or PM (U+202F) is written as a plain space, which every print font has.
#[test]
fn the_date_and_time_follow_the_regions_formats() {
    let zone = TimeZone::fixed(jiff::tz::Offset::from_hours(0).unwrap());
    let told = |tag: &str| {
        let origin =
            PrintOrigin { unix_seconds: Some(a_summer_night()), zone: Some(zone.clone()), region: Some(tag.to_owned()), ..PrintOrigin::default() };
        origin.fields(&Document::new_blank())
    };
    let german = told("de-DE");
    assert!(german.long_date.contains("Mittwoch") && german.long_date.contains("Juli") && german.long_date.contains("2009"), "{}", german.long_date);
    assert!(german.short_date.contains("07") && german.short_date.contains("09"), "{}", german.short_date);
    assert_eq!((german.time.as_str(), german.short_time.as_str()), ("23:30:00", "23:30"));
    let japanese = told("ja-JP");
    assert!(japanese.long_date.contains("2009年7月1日") && japanese.long_date.contains("水曜日"), "{}", japanese.long_date);
    assert!(japanese.short_date.starts_with("2009/"), "{}", japanese.short_date);
    assert_eq!(japanese.short_time, "23:30");
    let american = told("en-US");
    assert!(!american.time.contains('\u{202f}') && american.time.ends_with(" PM"), "{:?}", american.time);
}

/// F: `&f` and `&e` of a drawing never saved print the name the window gives it and the extension its Save offers first: the name Save
/// offers, which the window gives the print. A file's own name comes first; with neither, the drawing's title and no extension.
#[test]
fn an_unsaved_drawing_prints_the_name_its_save_offers() {
    let doc = Document::new_blank();
    let named = |source: Option<&str>, unsaved: Option<&str>| {
        let origin = PrintOrigin { source: source.map(PathBuf::from), unsaved_name: unsaved.map(str::to_owned), ..PrintOrigin::default() };
        let fields = origin.fields(&doc);
        (fields.file_stem, fields.file_extension)
    };
    let pair = |stem: &str, extension: &str| (stem.to_owned(), extension.to_owned());
    assert_eq!(named(None, Some("Drawing3.diacraft")), pair("Drawing3", ".diacraft"));
    assert_eq!(named(None, Some("plan.v2.drawio")), pair("plan.v2", ".drawio"));
    assert_eq!(named(Some("/notes/field.vsdx"), Some("Drawing3.diacraft")), pair("field", ".vsdx"));
    assert_eq!(named(None, None), pair(&doc.title, ""));
}

#[test]
fn the_sheets_of_a_print_are_drawn_with_a_cache_for_the_document_drawn_and_the_renderers_own_is_put_back() {
    let doc = Document::new_blank();
    let mut renderer = Renderer::new();
    assert!(renderer.worked_cache().is_none());
    let own = WorkedCache::new(Arc::new(doc.clone()));
    renderer.set_worked_cache(Some(Arc::clone(&own)));
    let seen = with_worked_cache(&mut renderer, &doc, |renderer, shared| {
        let cache = renderer.worked_cache().cloned().expect("a cache while the sheets are drawn");
        (cache.is_for(shared), cache.is_for(&doc), Arc::ptr_eq(&cache, &own))
    });
    assert_eq!(seen, (true, false, false), "a cache for the value the sheets are drawn from, and no other");
    assert!(renderer.worked_cache().is_some_and(|c| Arc::ptr_eq(c, &own)), "the renderer's own cache is back");
    let mut bare = Renderer::new();
    with_worked_cache(&mut bare, &doc, |_, _| ());
    assert!(bare.worked_cache().is_none(), "and a renderer that had none has none");
}
