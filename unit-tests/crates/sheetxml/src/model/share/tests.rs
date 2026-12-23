use super::fixtures::{Entry, Recording};
use super::*;

impl Share {
    /// The key of the unit `root`, in the scope `sc` inside it.
    fn key(&self, root: &El, sc: &Scope<Ours>) -> u128 {
        self.keyer.key_len(root, sc).0
    }

    /// The stream of the unit `root`, in the scope `sc` inside it, of `len` bytes (what [`Share::key_len`] said).
    fn stream(&self, root: &El, sc: &Scope<Ours>, len: u64) -> Box<[u8]> {
        let mut out = Recording(Vec::with_capacity(usize::try_from(len).unwrap_or(0)));
        walk(root, sc, &mut out);
        out.0.into_boxed_slice()
    }
}

fn el(name: &str, attrs: &[(&str, &str)], children: Vec<Node>) -> El {
    El { name: name.to_owned(), attrs: attrs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect(), children }
}

/// The scope inside a root that declares `prefix` as `uri` (and the codec's own namespace as the default).
fn scope(prefix: &str, uri: &str) -> Scope<Ours> {
    let root = el("r", &[("xmlns", super::super::URN), (&format!("xmlns:{prefix}"), uri)], vec![]);
    Scope::<Ours>::empty().enter(&root)
}

fn key_of(share: &Share, unit: &El) -> u128 {
    share.key(unit, &scope("q", "urn:q"))
}

#[test]
fn a_key_is_the_same_for_the_same_subtree_and_a_hash_of_every_part_of_it() {
    let share = Share::new(Sharing::Keep);
    let cell = |attrs: &[(&str, &str)]| Node::El(el("Cell", attrs, vec![]));
    let unit = |children: Vec<Node>| el("Section", &[("N", "a")], children);
    let base = unit(vec![cell(&[("N", "ab"), ("V", "c")])]);
    assert_eq!(key_of(&share, &base), key_of(&share, &base.clone()), "the same subtree, the same key");
    let others = [
        unit(vec![cell(&[("N", "a"), ("V", "bc")])]),
        unit(vec![cell(&[("V", "c"), ("N", "ab")])]),
        unit(vec![cell(&[("N", "ab"), ("V", "c"), ("U", "")])]),
        unit(vec![cell(&[("N", "ab"), ("V", "c")]), cell(&[("N", "ab"), ("V", "c")])]),
        unit(vec![Node::El(el("Cell", &[("N", "ab"), ("V", "c")], vec![Node::Text(" ".to_owned())]))]),
        unit(vec![Node::El(el("Cell", &[("N", "ab"), ("V", "c")], vec![Node::Comment(" ".to_owned())]))]),
        unit(vec![Node::El(el("Cell", &[("N", "ab"), ("V", "c")], vec![Node::CData(" ".to_owned())]))]),
        unit(vec![Node::El(el("Cell", &[("N", "ab"), ("V", "c")], vec![Node::Pi { target: "t".to_owned(), data: String::new() }]))]),
        unit(vec![Node::El(el("Cell", &[("N", "ab"), ("V", "c")], vec![Node::Pi { target: String::new(), data: "t".to_owned() }]))]),
        unit(vec![Node::El(el("Cell", &[("N", "ab"), ("V", "c")], vec![Node::El(el("extra", &[], vec![]))]))]),
        el("Section", &[("N", "b")], vec![cell(&[("N", "ab"), ("V", "c")])]),
        el("Row", &[("N", "a")], vec![cell(&[("N", "ab"), ("V", "c")])]),
        unit(vec![]),
    ];
    let mut keys: Vec<u128> = others.iter().map(|o| key_of(&share, o)).collect();
    keys.push(key_of(&share, &base));
    let distinct: std::collections::HashSet<u128> = keys.iter().copied().collect();
    assert_eq!(distinct.len(), keys.len(), "every difference of the text is a difference of the key");
}

#[test]
fn a_key_says_what_the_prefixes_of_a_subtree_are_bound_to_where_it_stands() {
    let share = Share::new(Sharing::Keep);
    let unit = el("Section", &[("N", "a")], vec![Node::El(el("q:x", &[("q:a", "1")], vec![]))]);
    let one = share.key(&unit, &scope("q", "urn:one"));
    let two = share.key(&unit, &scope("q", "urn:two"));
    assert_ne!(one, two, "the same text under two bindings of a prefix is two units");
    assert_eq!(one, share.key(&unit, &scope("q", "urn:one")), "and under one binding it is one");
    // A prefix the subtree does not use is no part of its key; the default namespace, which its unprefixed names are in, is.
    let plain = el("Section", &[("N", "a")], vec![]);
    assert_eq!(share.key(&plain, &scope("z", "urn:1")), share.key(&plain, &scope("z", "urn:2")), "a prefix no name of the subtree uses");
    let under = |uri: &str| {
        let root = el("r", &[("xmlns", uri)], vec![]);
        share.key(&plain, &Scope::<Ours>::empty().enter(&root))
    };
    assert_ne!(under("urn:a"), under("urn:b"), "an unprefixed name is in the default namespace of where it stands");
    assert_eq!(under("urn:a"), under("urn:a"));
}

#[test]
fn a_prefix_that_only_an_attribute_uses_is_bound_in_the_key_and_the_declarations_and_the_xml_prefix_are_not_names() {
    let share = Share::new(Sharing::Keep);
    // A kept attribute of a prefix is written back with the declaration of its prefix, so what the prefix is bound to is part of what the unit is.
    let unit = el("Cell", &[("N", "a"), ("z:note", "1")], vec![]);
    assert_ne!(share.key(&unit, &scope("z", "urn:one")), share.key(&unit, &scope("z", "urn:two")));
    // A declaration is not a use of its prefix, and `xml` is bound by no one: units that differ only in what the scope binds to prefixes they do not use are one.
    let declares = el("Cell", &[("N", "a"), ("xmlns:z", "urn:inside"), ("xml:space", "preserve")], vec![]);
    let under = |prefix: &str, uri: &str| share.key(&declares, &scope(prefix, uri));
    assert_eq!(under("q", "urn:one"), under("q", "urn:two"));
}

#[test]
fn a_key_is_a_hash_of_a_hundred_and_twenty_eight_bits_and_both_halves_are_the_subtree() {
    let share = Share::new(Sharing::Keep);
    for i in 0..32 {
        let key = key_of(&share, &el("Section", &[("N", &format!("s{i}"))], vec![]));
        assert_ne!(key >> 64, 0, "{i}: the high half");
        assert_ne!(key & u128::from(u64::MAX), 0, "{i}: the low half");
        assert_ne!(key >> 64, key & u128::from(u64::MAX), "{i}: the two halves are two hashes");
    }
}

#[test]
fn the_placeholder_of_a_sheet_that_a_check_gives_for_a_unit_it_keeps_nothing_of_is_the_one_empty_sheet() {
    for mode in [Sharing::Keep, Sharing::Count] {
        let share = Share::new(mode);
        assert!(Arc::ptr_eq(&<Sheet as Unit>::placeholder(&share), &share.default_sheet()));
        assert!(Arc::ptr_eq(&<Section as Unit>::placeholder(&share), &<Section as Unit>::placeholder(&share)));
        assert_eq!(*<Section as Unit>::placeholder(&share), Section::new("", None));
    }
}

#[test]
fn a_key_made_by_another_decode_is_another_key_of_the_same_subtree() {
    // The keys of a decode are its own: no file can make two units collide by a hash it can compute.
    let (a, b) = (Share::new(Sharing::Keep), Share::new(Sharing::Keep));
    let unit = el("Section", &[("N", "a")], vec![]);
    assert_ne!(key_of(&a, &unit), key_of(&b, &unit));
}

#[test]
fn the_empty_sheet_of_a_shape_is_one_copy_when_a_decode_shares_and_a_new_one_when_it_does_not() {
    for mode in [Sharing::Keep, Sharing::Count] {
        let share = Share::new(mode);
        assert!(Arc::ptr_eq(&share.default_sheet(), &share.default_sheet()), "{mode:?}");
    }
    let off = Share::new(Sharing::Off);
    assert!(!Arc::ptr_eq(&off.default_sheet(), &off.default_sheet()));
    assert_eq!(*off.default_sheet(), Sheet::default());
}

fn entry(items: u64, stream: &[u8]) -> Entry<Sheet> {
    Entry { items, unknown: 2, value: Some(Arc::new(Sheet::default())), stream: stream.into() }
}

#[test]
fn a_table_gives_back_what_it_was_given_by_its_key_and_its_stream_and_nothing_else() {
    let mut share = Share::new(Sharing::Keep);
    let any = |_: &[u8]| true;
    assert!(share.sheets.find(7, any).is_none());
    assert!(share.sheets.put(7, entry(5, b"one")));
    let hit = share.sheets.find(7, any).expect("an entry");
    assert_eq!((hit.items, hit.unknown), (5, 2));
    assert!(share.sheets.find(8, any).is_none());
    assert!(share.sections.find(7, any).is_none(), "the tables of the kinds are apart");
    assert_eq!(share.sheets.len(), 1);
    // A key whose stream is not the one asked for has no entry, and the next of the key is found beside the first.
    assert!(share.sheets.find(7, |stream| stream == b"two").is_none());
    assert!(share.sheets.put(7, entry(6, b"two")));
    assert_eq!(share.sheets.find(7, |stream| stream == b"two").expect("the second").items, 6);
    assert_eq!(share.sheets.find(7, |stream| stream == b"one").expect("the first").items, 5);
    assert_eq!(share.sheets.len(), 2);
}

#[test]
fn the_names_of_a_part_are_one_map_for_both_kinds_given_once_and_taken_back_with_the_unit_that_gave_them() {
    let fp = Stamp(7);
    let sheet = |items| AnyDef::Sheet(Def { value: None, items, unknown: 0, fp });
    let section = |items| AnyDef::Section(Def { value: None, items, unknown: 0, fp });
    let mut defs = Defs::default();
    assert_eq!(defs.len(), 0);
    assert!(defs.insert("a".to_owned(), sheet(1)));
    assert!(!defs.insert("a".to_owned(), section(2)), "a name is given once, whatever the kinds");
    assert!(defs.insert("b".to_owned(), section(3)));
    assert_eq!(defs.len(), 2);
    // What a name names is of one kind.
    let kind = |name: &str| defs.get(name).map(|d| (<Sheet as Unit>::of_kind(d).map(|d| d.items), <Section as Unit>::of_kind(d).map(|d| d.items)));
    assert_eq!(kind("a"), Some((Some(1), None)));
    assert_eq!(kind("b"), Some((None, Some(3))));
    assert_eq!(kind("c"), None);
    // The names of a unit that is not read are taken back, and only those.
    let mark = defs.mark();
    assert!(defs.insert("c".to_owned(), sheet(4)) && defs.insert("d".to_owned(), sheet(5)));
    assert_eq!(defs.len(), 4);
    defs.rollback(mark);
    assert_eq!((defs.len(), defs.get("c").is_none(), defs.get("a").is_some()), (2, true, true));
    assert!(defs.insert("c".to_owned(), sheet(6)), "a name that was taken back can be given");
    assert_eq!(defs.fingerprint_of("c"), Some(fp));
    defs.clear();
    assert_eq!(defs.len(), 0);
    assert_eq!(defs.mark(), 0);
}

#[test]
fn a_key_holds_at_most_a_few_different_units_and_a_unit_past_them_is_not_entered() {
    let mut share = Share::new(Sharing::Keep);
    for i in 0..BUCKET_MAX {
        assert!(share.sheets.has_room(1), "{i}");
        assert!(share.sheets.put(1, entry(i as u64, &[u8::try_from(i).unwrap()])), "{i}");
    }
    assert!(!share.sheets.has_room(1));
    assert!(!share.sheets.put(1, entry(99, b"more")));
    assert_eq!(share.sheets.len(), BUCKET_MAX);
    assert!(share.sheets.has_room(2), "another key has room of its own");
}

#[test]
fn the_stream_of_a_unit_is_the_same_bytes_for_the_same_unit_and_is_no_other_unit_s() {
    let share = Share::new(Sharing::Keep);
    let unit = el("Section", &[("N", "a")], vec![Node::El(el("Cell", &[("N", "x"), ("V", "1")], vec![]))]);
    let sc = scope("q", "urn:q");
    let (key, len, _) = share.key_len(&unit, &sc);
    let stream = share.stream(&unit, &sc, len);
    assert_eq!(u64::try_from(stream.len()).unwrap(), len, "the length that was counted is the length that is made");
    assert!(same_stream(&unit, &sc, &stream));
    assert!(same_stream(&unit.clone(), &sc, &stream));
    // One byte more or one byte less in what is kept, and one byte different in the unit, are all different units.
    let mut longer = stream.to_vec();
    longer.push(0);
    assert!(!same_stream(&unit, &sc, &longer));
    assert!(!same_stream(&unit, &sc, &stream[..stream.len() - 1]));
    let other = el("Section", &[("N", "a")], vec![Node::El(el("Cell", &[("N", "x"), ("V", "2")], vec![]))]);
    assert!(!same_stream(&other, &sc, &stream));
    assert_ne!(share.key(&other, &sc), key);
    // And what a prefix is bound to is in the stream.
    let used = el("Section", &[("N", "a")], vec![Node::El(el("q:x", &[], vec![]))]);
    let (_, n, _) = share.key_len(&used, &scope("q", "urn:one"));
    let kept = share.stream(&used, &scope("q", "urn:one"), n);
    assert!(same_stream(&used, &scope("q", "urn:one"), &kept));
    assert!(!same_stream(&used, &scope("q", "urn:two"), &kept));
}

#[test]
fn a_key_that_every_unit_has_still_tells_two_units_apart_by_their_streams() {
    // What a target whose hasher keys are no secret can be made to do: two different units under one key are two units, and the same unit twice is one.
    let share = Share::colliding(Sharing::Keep);
    let sc = scope("q", "urn:q");
    let a = el("Section", &[("N", "a")], vec![]);
    let b = el("Section", &[("N", "b")], vec![]);
    assert_eq!(share.key(&a, &sc), share.key(&b, &sc), "the test's keys all collide");
    let mut share = share;
    let (key, len, _) = share.key_len(&a, &sc);
    let stream = share.stream(&a, &sc, len);
    share.enter::<Sheet>(key, Entry { items: 1, unknown: 0, value: Some(Arc::new(Sheet::default())), stream });
    assert!(share.find::<Sheet>(key, &a, &sc).is_some(), "the same unit is found");
    assert!(share.find::<Sheet>(key, &b, &sc).is_none(), "a different unit under the same key is not");
}

#[test]
fn the_streams_an_entry_holds_are_held_to_what_a_kind_keeps() {
    let mut share = Share::new(Sharing::Keep);
    let key = 3;
    // Under the sheets' room a sheet is entered, and past it, with the streams held, it is not; a section has the room that the sheets leave, up to its own.
    assert!(share.has_room::<Sheet>(key, SHEET_STREAM_BYTES));
    assert!(!share.has_room::<Sheet>(key, SHEET_STREAM_BYTES + 1));
    assert!(share.has_room::<Section>(key, SECTION_STREAM_BYTES));
    assert!(!share.has_room::<Section>(key, SECTION_STREAM_BYTES + 1));
    share.enter::<Sheet>(key, entry(1, &[0u8; 1000]));
    assert!(share.has_room::<Sheet>(9, SHEET_STREAM_BYTES - 1000));
    assert!(!share.has_room::<Sheet>(9, SHEET_STREAM_BYTES - 999));
    assert!(share.has_room::<Section>(9, SECTION_STREAM_BYTES - 1000));
    assert!(!share.has_room::<Section>(9, SECTION_STREAM_BYTES - 999));
}

#[test]
fn the_key_and_the_stream_of_a_unit_have_each_string_after_its_length_and_each_element_closed() {
    // Two subtrees that differ only in where a string ends, or where an element ends, are two units, in their keys and in their streams. A stream that left out the
    // length of a string, or the close of an element, would write the same bytes for both.
    let share = Share::new(Sharing::Keep);
    let sc = scope("q", "urn:q");
    let cell = |n: &str| Node::El(el("Cell", &[("N", n)], vec![]));
    let row = |children: Vec<Node>| Node::El(el("Row", &[], children));
    // A cell closed with its row, and a cell after it.
    let one = el("Section", &[], vec![row(vec![cell("a")]), cell("b")]);
    let two = el("Section", &[], vec![row(vec![cell("a"), cell("b")])]);
    // Where the text of the attributes ends.
    let ab = el("Section", &[("a", "bc"), ("d", "e")], vec![]);
    let abc = el("Section", &[("a", "b"), ("cd", "e")], vec![]);
    // Text, and a name that holds the bytes a separator would be.
    let tab = el("Section", &[], vec![Node::Text("a\tb".to_owned())]);
    let tabs = el("Section", &[], vec![Node::Text("a".to_owned()), Node::Text("b".to_owned())]);
    for (x, y) in [(&one, &two), (&ab, &abc), (&tab, &tabs)] {
        let ((kx, lx, _), (ky, ly, _)) = (share.key_len(x, &sc), share.key_len(y, &sc));
        assert_ne!(kx, ky, "{x:?} and {y:?}");
        let (sx, sy) = (share.stream(x, &sc, lx), share.stream(y, &sc, ly));
        assert_ne!(sx, sy, "{x:?} and {y:?}");
        assert!(!same_stream(y, &sc, &sx) && !same_stream(x, &sc, &sy));
    }
}

#[test]
fn namespace_uris_that_hold_a_tab_or_a_line_feed_are_bound_by_their_length_and_not_by_a_separator() {
    // A binding written as `prefix TAB uri LF` would write the same text for these pairs of scopes.
    let share = Share::new(Sharing::Keep);
    let unit = el("Section", &[], vec![Node::El(el("q:a", &[("r:b", "1")], vec![]))]);
    let scope2 = |q: &str, r: &str| {
        let root = el("r", &[("xmlns", super::super::URN), ("xmlns:q", q), ("xmlns:r", r)], vec![]);
        Scope::<Ours>::empty().enter(&root)
    };
    let pairs = [
        (scope2("a", "b"), scope2("a\tb", "")),
        (scope2("a\nr\tb", ""), scope2("a", "b")),
        (scope2("u\tv", "w"), scope2("u", "v\tw")),
        (scope2("u\nv", "w"), scope2("u", "v\nw")),
        (scope2("", "a\nq\tb"), scope2("a", "b")),
    ];
    for (x, y) in &pairs {
        let ((kx, lx, _), (ky, ly, _)) = (share.key_len(&unit, x), share.key_len(&unit, y));
        assert_ne!(kx, ky);
        let (sx, sy) = (share.stream(&unit, x, lx), share.stream(&unit, y, ly));
        assert_ne!(sx, sy);
        assert!(!same_stream(&unit, y, &sx));
    }
}

#[test]
fn a_table_keeps_its_units_in_a_few_chunks_and_no_unit_has_an_allocation_of_its_own() {
    // Three thousand different units of a hundred bytes and a little more: the streams are in chunks (the first as long as the first stream, each next twice as long as the last),
    // so there are a dozen of them and not three thousand, and each stream is where it was put, whole.
    let mut share = Share::new(Sharing::Keep);
    let stream = |i: u32| vec![(i % 251) as u8; 100 + (i % 7) as usize];
    for i in 0..3_000u32 {
        assert!(share.sheets.put(u128::from(i), entry(u64::from(i), &stream(i))), "{i}");
    }
    assert_eq!(share.sheets.len(), 3_000);
    assert!(share.sheets.chunk_count() <= 14, "{} chunks", share.sheets.chunk_count());
    let (room, held) = share.sheets.chunk_bytes();
    assert_eq!(held, (0..3_000u32).map(|i| stream(i).len()).sum::<usize>(), "every stream is in a chunk, and nothing else is");
    assert!(room < 3 * held, "the chunks have room for less than three times what they hold ({room} for {held})");
    for i in 0..3_000u32 {
        let want = stream(i);
        let hit = share.sheets.find(u128::from(i), |s| s == want.as_slice()).expect("the unit");
        assert_eq!(hit.items, u64::from(i), "{i}");
        assert!(share.sheets.find(u128::from(i), |s| s != want.as_slice()).is_none(), "{i}: no other stream is under the key");
    }
}

#[test]
fn a_chunk_is_as_long_as_its_first_stream_then_twice_the_last_to_a_mebibyte_and_what_it_has_beyond_its_stream_is_told_before_it_is_made() {
    let mut share = Share::new(Sharing::Keep);
    let table = |share: &Share| (share.sheets.chunk_count(), share.sheets.chunk_bytes());
    // The first stream makes a chunk as long as itself: nothing beyond it.
    assert_eq!(share.sheets.chunk_slack(100), 0);
    assert!(share.sheets.put(1, entry(0, &[1u8; 100])));
    assert_eq!(table(&share), (1, (100, 100)));
    // A second does not fit in it, and makes a chunk twice as long as the last: a hundred bytes beyond itself.
    assert_eq!(share.sheets.chunk_slack(100), 100);
    assert!(share.sheets.put(2, entry(0, &[2u8; 100])));
    assert_eq!(table(&share), (2, (300, 200)));
    // The hundred bytes left in it take a third, and tell of nothing beyond it.
    assert_eq!(share.sheets.chunk_slack(100), 0);
    assert!(share.sheets.put(3, entry(0, &[3u8; 100])));
    assert_eq!(table(&share), (2, (300, 300)));
    // A fourth makes a chunk of 400 (three hundred beyond itself); one that is longer than twice the last makes a chunk as long as itself.
    assert_eq!(share.sheets.chunk_slack(100), 300);
    assert_eq!(share.sheets.chunk_slack(900), 0);
    assert!(share.sheets.put(4, entry(0, &[4u8; 900])));
    assert_eq!(table(&share), (3, (1_200, 1_200)));
    // The chunks do not grow past a mebibyte, unless a stream is longer: then it is a chunk of its own, as long as it.
    let mebibyte = 1usize << 20;
    let mut key = 10;
    while share.sheets.chunk_bytes().0 < 4 * mebibyte {
        assert!(share.sheets.put(key, entry(0, &vec![5u8; 300_000])));
        key += 1;
    }
    let last = share.sheets.chunk_bytes().0;
    assert_eq!(share.sheets.chunk_slack(3 * mebibyte), 0, "a stream longer than the chunks is the length of its chunk");
    assert!(share.sheets.chunk_slack(100) <= mebibyte, "a chunk is at most a mebibyte beyond its stream");
    assert_eq!(last, share.sheets.chunk_bytes().0);
}

/// **What the guard of an edit leaves over for each kind of unit rests on this**: whatever the lengths of the streams and their order, the chunks have room for no more than one chunk
/// ([`OPEN_CHUNK_BYTES`]) beyond the streams, and what a chunk left unused at its end when the next stream did not fit it. So an edit that moves which unit is read first moves the room by one
/// chunk and such ends at most, whatever it does to the number of chunks.
#[test]
fn the_chunks_have_no_more_room_beyond_their_streams_than_one_chunk_and_the_ends_left_unused() {
    let chunk = usize::try_from(OPEN_CHUNK_BYTES).expect("a chunk fits a usize");
    for seed in [1u64, 7, 99] {
        let (mut share, mut x) = (Share::new(Sharing::Keep), seed);
        for i in 0..3_000u32 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let len = 1 + usize::try_from(x % 4_096).expect("a length");
            assert!(share.sheets.put(u128::from(i), entry(0, &vec![0u8; len])), "{i}");
            let (room, held) = share.sheets.chunk_bytes();
            assert!(room - held <= chunk + share.sheets.chunk_count() * 4_096, "seed {seed}, unit {i}: room for {room}, {held} held");
        }
    }
}

#[test]
fn a_stream_the_table_cannot_make_whole_is_not_entered_and_leaves_the_others_as_they_were() {
    let mut share = Share::new(Sharing::Keep);
    let made = |items| Made { items, unknown: 0, value: None };
    assert!(share.sheets.put_with(1, 4, made(1), |chunk| chunk.extend_from_slice(b"abcd")));
    // A stream that is made shorter or longer than it said is no entry, and what it wrote is taken back.
    assert!(!share.sheets.put_with(2, 4, made(2), |chunk| chunk.extend_from_slice(b"ab")));
    assert!(!share.sheets.put_with(3, 4, made(3), |chunk| chunk.extend_from_slice(b"abcdef")));
    assert_eq!(share.sheets.len(), 1);
    assert!(share.sheets.find(2, |_| true).is_none() && share.sheets.find(3, |_| true).is_none());
    assert!(share.sheets.put_with(4, 3, made(4), |chunk| chunk.extend_from_slice(b"xyz")));
    assert_eq!(share.sheets.find(1, |s| s == b"abcd").expect("the first").items, 1);
    assert_eq!(share.sheets.find(4, |s| s == b"xyz").expect("the last").items, 4);
    assert_eq!(share.sheets.chunk_bytes().1, 7, "the bytes of the streams that failed are not held");
}
