use super::*;

#[test]
fn a_bucket_is_asked_about_at_most_the_cap_whatever_it_holds() {
    // A bucket made as no `add` would make it, to show that the walk alone is bounded.
    let bucket = StampBucket((0..1000).collect());
    let mut asked = 0usize;
    assert_eq!(
        bucket.find(|_| {
            asked += 1;
            false
        }),
        None
    );
    assert_eq!(asked, BUCKET_MAX);
    assert_eq!(bucket.find(|id| id == 1), Some(1));
    assert_eq!(bucket.find(|id| id == u32::try_from(BUCKET_MAX).unwrap()), None, "an entry past the cap is not asked about");
    assert_eq!(StampBucket::default().find(|_| true), None);
}

#[test]
fn a_bucket_takes_the_cap_and_no_more() {
    let mut bucket = StampBucket::default();
    for id in 0..u32::try_from(BUCKET_MAX).unwrap() {
        assert!(bucket.add(id));
    }
    assert!(!bucket.add(99), "a full bucket does not enter another");
    assert_eq!(bucket.0.len(), BUCKET_MAX);
    assert_eq!(bucket.find(|id| id == 99), None);
    assert_eq!(bucket.find(|id| id == 0), Some(0));
}
