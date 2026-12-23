use super::*;

fn comment(id: u32, page: u32, shape: Option<u32>) -> Comment {
    Comment {
        id,
        parent: None,
        page,
        shape,
        author: 1,
        text: Arc::from("t"),
        date: Arc::from("d"),
        edit_date: None,
        done: false,
        raw: RawAttrs::new(),
    }
}

fn comments(list: Vec<Comment>) -> Comments {
    let author = CommentAuthor { id: 1, name: Arc::from("A"), initials: Arc::from("A"), raw: RawAttrs::new() };
    Comments::from_parts(None, RawAttrs::new(), vec![author], list).unwrap()
}

#[test]
fn threads_are_applied_where_both_comments_are_on_one_page_and_shape_and_nowhere_else() {
    let mut c = comments(vec![
        comment(1, 1, Some(4)),
        comment(2, 1, Some(4)),
        comment(3, 1, Some(5)),
        comment(4, 2, Some(4)),
        comment(5, 1, Some(4)),
        comment(6, 1, Some(4)),
    ]);
    // 2 answers 1 (made); 3 is on another shape; 4 is on another page; 9 is no comment; 5 and 6 answer each other (a reply is no comment answered); 1 answers itself.
    let made = c.apply_threads(&[(2, 1), (3, 1), (4, 1), (9, 1), (5, 6), (6, 5), (1, 1)]);
    assert_eq!(made, 1);
    let parents: Vec<Option<u32>> = c.iter().map(|x| x.parent).collect();
    assert_eq!(parents, [None, Some(1), None, None, None, None]);
    // A thread already made is not made again, nor answered.
    assert_eq!(c.apply_threads(&[(2, 1)]), 0);
    assert_eq!(c.apply_threads(&[(5, 2)]), 0, "a reply is no comment to answer");
    assert_eq!(c.apply_threads(&[]), 0);
}

#[test]
fn applying_threads_leaves_the_rest_of_the_list_shared() {
    let mut c = comments((1..=200).map(|id| comment(id, 1, None)).collect());
    let before = c.clone();
    assert_eq!(c.apply_threads(&[(200, 1)]), 1);
    assert_eq!(c.get(200).map(|x| x.parent), Some(Some(1)));
    assert_eq!(before.get(200).map(|x| x.parent), Some(None), "the older copy is as it was");
    assert_eq!(c.text_bytes(), before.text_bytes());
}

#[test]
fn dropping_many_comments_near_the_front_copies_a_linear_number_of_elements() {
    let list: Vec<Comment> = (1..=10_000_u32).map(|id| comment(id, 1, (id <= 100).then_some(7))).collect();
    let mut c = comments(list);
    let n = c.len();
    let gone: BTreeSet<u32> = [7].into_iter().collect();
    crate::work::reset();
    assert_eq!(c.remove_shapes(1, &gone), 100);
    let copied = crate::work::list_copies();
    assert!(copied <= 2 * n as u64, "removing 100 comments copied {copied} elements of a list of {n}");
    assert_eq!(c.len(), n - 100);
    assert!(c.get(1).is_none());
    assert_eq!(c.get(101).map(|x| x.id), Some(101));
}

#[test]
fn a_reply_whose_thread_root_goes_stays_on_its_anchor_as_a_threads_first() {
    let reply = |id, page, shape| Comment { parent: Some(1), ..comment(id, page, shape) };
    let list = vec![comment(1, 1, Some(5)), reply(2, 2, Some(9)), reply(3, 1, Some(6)), reply(4, 1, Some(5))];
    let at = |c: &Comments, id| c.get(id).map(|x| (x.parent, x.page, x.shape));
    let (mut by_shape, mut by_page) = (comments(list.clone()), comments(list));
    assert_eq!(at(&by_shape, 2), Some((Some(1), 2, Some(9))), "read as a reply, wherever it sits");
    assert_eq!(by_shape.remove_shapes(1, &BTreeSet::from([5])), 2);
    assert_eq!((at(&by_shape, 2), at(&by_shape, 3)), (Some((None, 2, Some(9))), Some((None, 1, Some(6)))));
    let added = by_shape.add(NewComment { parent: Some(2), page: 0, shape: None, author: 1, text: Arc::from("t"), date: Arc::from("d") }).unwrap();
    assert_eq!(at(&by_shape, added), Some((Some(2), 2, Some(9))), "a reply to it makes the thread one level deep");
    assert_eq!(by_page.remove_page(1), 3);
    assert_eq!(at(&by_page, 2), Some((None, 2, Some(9))));
}
