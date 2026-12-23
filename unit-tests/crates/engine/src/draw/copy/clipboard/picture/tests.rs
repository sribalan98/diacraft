use super::*;

fn budget(deadline: Instant) -> PictureBudget {
    PictureBudget { deadline, max_bytes: 1 }
}

/// `ms` milliseconds after `start`. The tests of the times give [`until_at`] its clock, so that a busy host changes none of their answers.
fn after(start: Instant, ms: u64) -> Instant {
    start + Duration::from_millis(ms)
}

#[test]
fn the_pictures_of_one_write_share_its_time_and_the_next_write_has_its_own() {
    let mut made = Made::default();
    let start = Instant::now();
    let write = after(start, 60_000);
    let first = until_at(&mut made, &budget(write), start).unwrap();
    assert_eq!(first, start + PICTURE_TIME);
    assert_eq!(until_at(&mut made, &budget(write), after(start, 1_500)).unwrap(), first, "the next format of the write shares it");
    let later = after(start, 1_800);
    assert_eq!(until_at(&mut made, &budget(after(write, 1_000)), later).unwrap(), later + PICTURE_TIME, "another write starts its own time");
    // A write that has less than the pictures' time keeps its own end.
    let short = after(later, 50);
    assert_eq!(until_at(&mut made, &budget(short), later).unwrap(), short);
    // The time of a write that has run out is not given again.
    assert!(matches!(until_at(&mut made, &budget(write), first), Err(PictureError::TooSlow(_))));
    assert!(matches!(until_at(&mut made, &budget(start), later), Err(PictureError::TooSlow(_))), "its deadline has passed");
}

#[test]
fn another_writes_format_between_two_formats_of_one_write_does_not_give_the_first_its_time_again() {
    let mut made = Made::default();
    let start = Instant::now();
    let first_write = after(start, 60_000);
    let other_write = after(first_write, 1_000);
    let first = until_at(&mut made, &budget(first_write), start).unwrap();
    until_at(&mut made, &budget(other_write), after(start, 100)).unwrap();
    assert_eq!(until_at(&mut made, &budget(first_write), after(start, 200)).unwrap(), first, "the first write keeps the time it started with");
}

/// As many writes as the table keeps, all asking for their first format at `start`: their deadlines, a minute off and a second apart, and their times.
fn full(made: &mut Made, start: Instant) -> Vec<(Instant, Instant)> {
    (0..MAX_BURSTS as u64)
        .map(|n| {
            let deadline = after(start, 60_000 + 1_000 * n);
            (deadline, until_at(made, &budget(deadline), start).unwrap())
        })
        .collect()
}

#[test]
fn a_write_past_its_deadline_does_not_take_a_running_writes_place() {
    let mut made = Made::default();
    let start = Instant::now();
    let (first_write, first) = full(&mut made, start)[0];
    let now = after(start, 100);
    assert!(matches!(until_at(&mut made, &budget(start), now), Err(PictureError::TooSlow(_))));
    assert_eq!(until_at(&mut made, &budget(first_write), now).unwrap(), first, "the first write keeps the time it started with");
}

#[test]
fn a_write_more_than_are_kept_is_refused_until_one_of_them_passes_its_deadline() {
    let mut made = Made::default();
    let start = Instant::now();
    let (first_write, first) = full(&mut made, start)[0];
    let more = budget(after(start, 90_000));
    let answer = until_at(&mut made, &more, after(start, 100));
    assert_eq!(until_at(&mut made, &budget(first_write), after(start, 200)).unwrap(), first, "the first write keeps the time it started with");
    assert!(matches!(answer, Err(PictureError::Failed(_))), "{answer:?}");
    // The first write's deadline passes: its place is free.
    let later = after(first_write, 1);
    assert_eq!(until_at(&mut made, &more, later).unwrap(), later + PICTURE_TIME);
}

/// The pictures of a copy of a blank page.
fn page_picture() -> ClipboardPicture {
    let taken = Arc::new(Taken { view: Document::new_blank(), page: 1, scope: Scope::Page });
    ClipboardPicture(Arc::new(Shared { taken, made: Mutex::new(Made::default()) }))
}

#[test]
fn a_png_not_made_yet_does_not_start_encoding_after_the_writes_cutoff() {
    let picture = page_picture();
    picture.0.made().raster = Some(Arc::new(Raster { width: 1, height: 1, rgba: vec![0; 4] }));
    let spent = PictureBudget { deadline: Instant::now(), max_bytes: 1 << 20 };
    let answer = picture.png(&spent);
    assert!(matches!(answer, Err(PictureError::TooSlow(_))), "{answer:?}");
}

#[test]
fn a_drawing_that_left_something_out_is_refused_and_a_stand_in_is_not() {
    let skip = |kind| vec![Skipped { kind, count: 3, first: "shape 1".to_owned() }];
    for kind in [SkipKind::FrameBudget, SkipKind::TextBudget, SkipKind::Cancelled] {
        assert!(matches!(complete(&skip(kind)), Err(PictureError::TooSlow(_))), "{kind:?}");
    }
    for kind in [SkipKind::ShapeLimit, SkipKind::RowLimit, SkipKind::WorkLimit, SkipKind::TextCharBudget, SkipKind::OutOfRange, SkipKind::ViewRefused]
    {
        assert!(matches!(complete(&skip(kind)), Err(PictureError::TooLarge(_))), "{kind:?}");
    }
    for kind in [SkipKind::Recovered, SkipKind::ShapeFailed, SkipKind::NoSuchPage] {
        assert!(matches!(complete(&skip(kind)), Err(PictureError::Failed(_))), "{kind:?}");
    }
    for kind in [SkipKind::FaceStandIn, SkipKind::TextAsOutlines, SkipKind::ShadowApproximate, SkipKind::Guide] {
        assert_eq!(complete(&skip(kind)), Ok(()), "{kind:?}");
    }
    assert_eq!(complete(&[]), Ok(()));
}

#[test]
fn a_bitmap_is_within_its_sides_and_its_pixels() {
    let side = f64::from(MAX_PICTURE_SIDE);
    assert_eq!(within_bitmap(side, 1.0), Ok(()));
    assert_eq!(within_bitmap(4_000.0, 4_000.0), Ok(()));
    for (w, h) in [(side + 1.0, 1.0), (1.0, side + 1.0), (4_001.0, 4_000.0), (f64::INFINITY, 1.0), (f64::NAN, 1.0)] {
        assert!(matches!(within_bitmap(w, h), Err(PictureError::TooLarge(_))), "{w} {h}");
    }
}
