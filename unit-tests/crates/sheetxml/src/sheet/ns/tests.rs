use super::*;

#[derive(Clone, Copy, Default)]
struct Anything;

impl Vocabulary for Anything {
    fn reads(self, _uri: Option<&str>) -> bool {
        true
    }
}

fn declaring(prefix: &str, uri: &str) -> El {
    El { name: "x:e".to_owned(), attrs: vec![(format!("xmlns:{prefix}"), uri.to_owned())], children: Vec::new() }
}

/// How many prefixes the open frames are listed under, and how many frames in all.
fn listed(scope: &Scope<Anything>) -> (usize, usize) {
    let declared = scope.frame.shared.declared.borrow();
    (declared.len(), declared.values().map(Declarers::len).sum())
}

#[test]
fn a_frame_that_closes_leaves_no_entry_for_its_prefixes_and_no_empty_list() {
    // A part of a million distinct prefixes, each declared by an element that closes, must not leave a million entries (or a million empty lists).
    let root = Scope::<Anything>::empty();
    assert_eq!(listed(&root), (0, 0));
    {
        let outer = root.enter(&declaring("a", "urn:a"));
        assert_eq!(listed(&outer), (1, 1));
        {
            let inner = outer.enter(&declaring("a", "urn:a2"));
            let other = inner.enter(&declaring("b", "urn:b"));
            assert_eq!(listed(&other), (2, 3));
        }
        assert_eq!(listed(&outer), (1, 1), "the two inner frames are out of the list, and the prefix only they declared is out of the table");
    }
    assert_eq!(listed(&root), (0, 0));
    for i in 0..1_000 {
        let _closed = root.enter(&declaring(&format!("p{i}"), "urn:p"));
    }
    assert_eq!(listed(&root), (0, 0));
}

#[test]
fn a_frame_that_declares_no_prefix_is_never_listed() {
    // A default namespace is no prefix: the frame is made, and nothing is listed under any name for it.
    let root = Scope::<Anything>::empty();
    let default = El { name: "e".to_owned(), attrs: vec![("xmlns".to_owned(), "urn:d".to_owned())], children: Vec::new() };
    let inside = root.enter(&default);
    assert_eq!(listed(&inside), (0, 0));
}

/// What a frame keeps under the prefixes asked of it: the number of answers, and the bytes of the keys.
fn kept_answers(scope: &Scope<Anything>) -> (usize, usize) {
    let asked = scope.frame.asked.borrow();
    (asked.len(), asked.keys().map(String::len).sum())
}

#[test]
fn a_frame_keeps_no_answer_under_a_prefix_longer_than_the_most_a_key_may_be() {
    // A prefix may be a mebibyte long and a frame kept eight of them, uncharged (sixteen frames, 137 MiB).
    let root = Scope::<Anything>::empty();
    let long = "p".repeat(ASKED_KEY_MAX + 1);
    let outer = root.enter(&declaring(&long, "urn:long"));
    let inner = outer.enter(&declaring("q", "urn:q"));
    // Asked of the frame that declares it, and of one below: found, and kept under no key.
    assert_eq!(outer.bound(&long).as_deref(), Some("urn:long"));
    assert_eq!(inner.bound(&long).as_deref(), Some("urn:long"));
    assert_eq!(kept_answers(&outer), (0, 0));
    assert_eq!(kept_answers(&inner), (0, 0));
    // An unbound one is no more kept (it never was).
    assert_eq!(inner.bound(&"z".repeat(1 << 20)), None);
    assert_eq!(kept_answers(&inner), (0, 0));
}

#[test]
fn a_prefix_binds_where_a_declaration_of_it_is_in_force() {
    let root = Scope::<Anything>::empty();
    let inner = root.enter(&declaring("q", "urn:q"));
    assert!(inner.binds("q") && !inner.binds("z") && !root.binds("q"));
}

#[test]
fn a_frame_keeps_the_answer_under_a_prefix_of_exactly_the_most_a_key_may_be() {
    let root = Scope::<Anything>::empty();
    let longest = "p".repeat(ASKED_KEY_MAX);
    let outer = root.enter(&declaring(&longest, "urn:long"));
    let inner = outer.enter(&declaring("q", "urn:q"));
    assert_eq!(inner.bound(&longest).as_deref(), Some("urn:long"));
    assert_eq!(kept_answers(&inner), (1, ASKED_KEY_MAX));
}

#[test]
fn a_frame_keeps_the_answers_of_the_first_eight_prefixes_asked_of_it_and_no_more() {
    let root = Scope::<Anything>::empty();
    let many =
        El { name: "x:e".to_owned(), attrs: (0..ASKED_MAX + 4).map(|i| (format!("xmlns:w{i}"), "urn:w".to_owned())).collect(), children: Vec::new() };
    let outer = root.enter(&many);
    let busy = outer.enter(&declaring("busy", "urn:busy"));
    for i in 0..ASKED_MAX + 4 {
        assert_eq!(busy.bound(&format!("w{i}")).as_deref(), Some("urn:w"));
    }
    assert_eq!(kept_answers(&busy).0, ASKED_MAX);
}

#[test]
fn each_frame_has_an_id_of_its_own() {
    let root = Scope::<Anything>::empty();
    let first = root.enter(&declaring("a", "urn:a"));
    let second = root.enter(&declaring("b", "urn:b"));
    let third = first.enter(&declaring("c", "urn:c"));
    let ids = [root.frame.id, first.frame.id, second.frame.id, third.frame.id];
    for (i, a) in ids.iter().enumerate() {
        for b in ids.iter().skip(i + 1) {
            assert_ne!(a, b, "{ids:?}");
        }
    }
}

/// `count` elements beside each other in `parent` that declare `prefix`, all held open, the first one first.
fn beside(parent: &Scope<Anything>, prefix: &str, count: usize) -> Vec<Scope<Anything>> {
    (0..count).map(|i| parent.enter(&declaring(prefix, &format!("urn:{i}")))).collect()
}

#[test]
fn elements_beside_each_other_that_close_first_to_last_cost_steps_in_proportion_to_their_number() {
    // A vector of scopes is dropped first to last: each close went through every frame after it, and none of that was counted.
    for count in [1_000_usize, 4_000] {
        let root = Scope::<Anything>::empty();
        let open = beside(&root, "a", count);
        let before = root.lookup_steps();
        drop(open);
        let steps = root.lookup_steps() - before;
        let count = u64::try_from(count).unwrap();
        // Each close but the last looks for its frame among the open ones, by halves.
        assert!(steps >= count - 1, "{count} closes counted {steps} steps");
        assert!(steps <= 16 * count, "{count} closes took {steps} steps");
        assert_eq!(listed(&root), (0, 0));
    }
}

#[test]
fn elements_beside_each_other_that_close_last_to_first_cost_steps_in_proportion_to_their_number() {
    let root = Scope::<Anything>::empty();
    let mut open = beside(&root, "a", 4_000);
    let before = root.lookup_steps();
    while open.pop().is_some() {}
    let steps = root.lookup_steps() - before;
    assert!((3_999..=64_000).contains(&steps), "{steps}");
    assert_eq!(listed(&root), (0, 0));
}

#[test]
fn a_frame_that_closes_between_open_ones_is_counted_for_the_frames_it_moves() {
    let root = Scope::<Anything>::empty();
    let mut open = beside(&root, "a", 1_001);
    let before = root.lookup_steps();
    drop(open.remove(500));
    let steps = root.lookup_steps() - before;
    assert!((500..=520).contains(&steps), "{steps}");
    assert_eq!(listed(&root), (1, 1_000));
}

#[test]
fn a_frame_that_closes_before_the_ones_opened_after_it_is_the_one_taken_out() {
    // A prefix too long for its answer to be kept, so that each question goes to the table of open frames.
    let prefix = "p".repeat(ASKED_KEY_MAX + 1);
    let asked = |scope: &Scope<Anything>| scope.bound(&prefix);
    let root = Scope::<Anything>::empty();
    let outer = root.enter(&declaring(&prefix, "urn:outer"));
    let mut open = beside(&outer, &prefix, 7);
    // The first, one in the middle and the last: what is left answers for itself, and the element around them for itself.
    for (closed, left) in [(0, &[1, 2, 3, 4, 5, 6][..]), (2, &[1, 2, 4, 5, 6][..]), (4, &[1, 2, 4, 5][..])] {
        drop(open.remove(closed));
        assert_eq!(listed(&root), (1, left.len() + 1));
        let answers: Vec<Option<String>> = open.iter().map(asked).collect();
        let want: Vec<Option<String>> = left.iter().map(|i| Some(format!("urn:{i}"))).collect();
        assert_eq!(answers, want);
        assert_eq!(asked(&outer).as_deref(), Some("urn:outer"));
        assert_eq!(asked(&root), None);
    }
    drop(outer);
    // The element around them is held by those inside it, and closes with the last of them.
    assert_eq!(listed(&root), (1, 5));
    drop(open);
    assert_eq!(listed(&root), (0, 0));
}
