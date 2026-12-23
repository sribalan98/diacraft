use std::sync::Arc;

use diacraft_doc::{Document, Owner, Shape};
use diacraft_sheetxml::model::cost::law_bytes;

use super::*;
use crate::draw::page_mut;

/// A small repeatable generator (xorshift), so that a failure comes back with the same seed.
struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % n.max(1) as u64).unwrap()
    }
}

#[test]
fn a_read_reserves_only_what_the_retained_page_index_leaves() {
    use crate::{Session, memory};

    // The read reservation takes the available process budget. Give this case its own ledger under cargo test as well as nextest.
    const CHILD: &str = "DIACRAFT_PAGE_INDEX_BUDGET_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "draw::page::page_index::tests::a_read_reserves_only_what_the_retained_page_index_leaves", "--nocapture"])
            .env(CHILD, "1")
            .output()
            .unwrap();
        assert!(result.status.success() && String::from_utf8_lossy(&result.stdout).contains("1 passed"), "{result:?}");
        return;
    }

    let mut doc = Document::new_blank();
    for id in 1..=4 {
        let mut group = Shape::new(id);
        group.push_member(Arc::new(Shape::new(id + 4)));
        page_mut(&mut doc, 1).unwrap().push_shape(Arc::new(group));
    }
    let mut session = Session::new();
    session.replace_document("file.open", doc).unwrap();
    // Leave a small allowance on the ledger without allocating those bytes.
    let beside = memory::Hold::new(memory::read_limits().max_memory - 4096);
    assert_eq!(memory::reserve_read().bytes(), 4096);
    assert_eq!(session.page_stats(1), Some((8, 8)));
    let remaining = memory::reserve_read().bytes();
    let minimum = 5 * (size_of::<Facts>() + size_of::<(usize, Entry)>()) as u64;
    assert!(remaining > 0 && 4096 - remaining >= minimum, "five retained chunks should leave less room for the next read, got {remaining}");
    assert_eq!(session.page_stats(1), Some((8, 8)));
    assert_eq!(memory::reserve_read().bytes(), remaining, "the same chunks are charged once");

    drop(beside);
    session.replace_document("file.new", Document::new_blank()).unwrap();
    assert_eq!(memory::held(), session.model_held().unwrap(), "replacing the drawing releases the index");
    drop(session);
    assert_eq!(memory::held(), 0);
}

#[test]
fn replacing_and_pruning_facts_credit_only_the_allocations_released() {
    let mut group = Shape::new(1);
    group.master = Some(7);
    group.push_member(Arc::new(Shape::new(2)));
    let list = ShapeList::from_vec(vec![Arc::new(group)]);
    let kept = KeptPageIndex::default();
    let _in_use = InUse::enter(&kept);
    ask(|index| assert_eq!(index.stats(&list), (2, 2)));
    let both = kept.held_bytes();
    // At the depth bound the group's facts are replaced. Its master list and the child's separate entry are still held.
    ask(|index| assert_eq!(index.facts(&list, 0, MAX_SHAPE_DEPTH).unwrap().count, 1));
    assert_eq!(kept.held_bytes(), both);
    drop(list);

    // Grow the table past its first allocation. Its slots are still held after all four dead entries are pruned.
    for id in 3..=4 {
        let list = ShapeList::from_vec(vec![Arc::new(Shape::new(id))]);
        ask(|index| assert_eq!(index.stats(&list), (id, 1)));
    }
    let before_pruning = kept.held_bytes();
    let fresh = ShapeList::from_vec(vec![Arc::new(Shape::new(5))]);
    ask(|index| {
        index.look_at = 4;
        assert_eq!(index.stats(&fresh), (5, 1));
        assert_eq!(index.chunks.len(), 1);
    });
    let one = kept.held_bytes();
    let plain = KeptPageIndex::default();
    let _other = InUse::enter(&plain);
    ask(|index| assert_eq!(index.stats(&fresh), (5, 1)));
    assert!(one > plain.held_bytes(), "pruning retains the larger table allocation");
    let counts = 2 * size_of::<usize>();
    let per_chunk = law_bytes(counts + size_of::<Facts>()) + law_bytes(counts + size_of::<Vec<Arc<Shape>>>());
    let masters = law_bytes(size_of::<u32>());
    assert_eq!(both - plain.held_bytes(), (per_chunk + masters) as u64);
    assert_eq!(before_pruning - one, (3 * per_chunk + masters) as u64, "the three released chunks and the old master list");
}

/// The highest `ID` and the count of the shapes of page 1, by a walk of every one.
fn walked(doc: &Document) -> (u32, usize) {
    let mut stack: Vec<&ShapeList> = vec![&doc.page(1).unwrap().shapes];
    let (mut highest, mut count) = (0, 0);
    while let Some(list) = stack.pop() {
        for shape in list.iter() {
            highest = highest.max(shape.id);
            count += 1;
            stack.push(&shape.children);
        }
    }
    (highest, count)
}

/// Changes page 1 of `doc` as an edit might: shapes put in, taken out, renumbered (an `ID` twice now and then), and moved into a group.
fn change(doc: &mut Document, random: &mut Random) {
    let page = page_mut(doc, 1).unwrap();
    let len = page.shapes.len();
    match random.below(6) {
        0 | 1 => {
            for _ in 0..random.below(100) + 1 {
                page.push_shape(Arc::new(Shape::new(u32::try_from(random.below(5_000)).unwrap() + 1)));
            }
        }
        2 if len > 0 => {
            page.remove_shape(random.below(len));
        }
        3 if len > 0 => {
            page.insert_shape(random.below(len), Arc::new(Shape::new(u32::try_from(random.below(9_000)).unwrap() + 1))).unwrap();
        }
        4 if len > 0 => {
            let shape = Arc::make_mut(page.shapes.get_mut(random.below(len)).unwrap());
            if let Some(inner) = shape.children.len().checked_sub(1).map(|n| random.below(n + 1)) {
                Arc::make_mut(shape.children.get_mut(inner).unwrap()).id = u32::try_from(random.below(20_000)).unwrap() + 1;
            } else {
                shape.id = u32::try_from(random.below(20_000)).unwrap() + 1;
            }
        }
        _ if len > 1 => {
            let taken = page.remove_shape(random.below(len)).unwrap();
            let into = random.below(len - 1);
            let group = Arc::make_mut(page.shapes.get_mut(into).unwrap());
            group.push_member(taken);
        }
        _ => page.push_shape(Arc::new(Shape::new(1))),
    }
}

#[test]
fn what_the_index_says_after_any_edit_is_what_a_walk_of_the_page_says() {
    let mut random = Random(0x9e37_79b9_7f4a_7c15);
    let mut index = PageIndex::default();
    // The copies kept stand for the undo history: the index is asked about an older one now and then.
    let mut kept: Vec<Document> = vec![Document::new_blank()];
    let mut doc = Document::new_blank();
    for round in 0..2_000 {
        change(&mut doc, &mut random);
        if random.below(10) == 0 {
            kept.push(doc.clone());
        }
        if random.below(25) == 0 {
            doc = kept[random.below(kept.len())].clone();
        }
        if kept.len() > 20 {
            kept.remove(0);
        }
        let top = doc.page(1).unwrap().shapes.clone();
        assert_eq!(index.stats(&top), walked(&doc), "round {round}");
        for _ in 0..4 {
            let id = match top.len() {
                0 => 1,
                n if random.below(2) == 0 => top.get(random.below(n)).unwrap().id,
                _ => u32::try_from(random.below(20_000)).unwrap() + 1,
            };
            assert_eq!(index.find(&top, id), doc.find_shape(Owner::Page(1), id).map(|at| at.path), "round {round}, ID {id}");
        }
    }
    // The entries of chunks that are gone are let go of: what is held follows what lives, not what was ever read.
    assert!(index.chunks.len() < 4 * LOOK_AT, "{} entries", index.chunks.len());
}

/// A shape `id` holding a chain of `below` more, one inside the next, with the `ID`s from `id` up.
fn chain(id: u32, below: usize) -> Arc<Shape> {
    let mut inner: Option<Arc<Shape>> = None;
    for level in (0..=below).rev() {
        let mut shape = Shape::new(id + u32::try_from(level).unwrap());
        if let Some(member) = inner.take() {
            shape.push_member(member);
        }
        inner = Some(Arc::new(shape));
    }
    inner.unwrap()
}

/// A drawing whose page 1 holds `members` (the very list, shared) under `above` shapes, one inside the next.
fn under(above: usize, members: &ShapeList) -> Document {
    let mut inner: Option<Arc<Shape>> = None;
    for level in (0..above).rev() {
        let mut shape = Shape::new(u32::try_from(level).unwrap() + 1);
        match inner.take() {
            Some(member) => shape.push_member(member),
            None => shape.children = members.clone(),
        }
        inner = Some(Arc::new(shape));
    }
    let mut doc = Document::new_blank();
    page_mut(&mut doc, 1).unwrap().push_shape(inner.unwrap());
    doc
}

/// The highest `ID` and the count of the shapes of page 1 down to [`MAX_SHAPE_DEPTH`] levels, which is as far as a walk of the model goes.
fn walked_to_the_bound(doc: &Document) -> (u32, usize) {
    let mut stack: Vec<(&ShapeList, usize)> = vec![(&doc.page(1).unwrap().shapes, 1)];
    let (mut highest, mut count) = (0, 0);
    while let Some((list, depth)) = stack.pop() {
        for shape in list.iter() {
            highest = highest.max(shape.id);
            count += 1;
            if depth < MAX_SHAPE_DEPTH {
                stack.push((&shape.children, depth + 1));
            }
        }
    }
    (highest, count)
}

#[test]
fn a_chunk_read_at_one_depth_says_at_another_depth_what_a_walk_says_there() {
    // One list of members, 50 levels deep, shared by a drawing that holds it near the top and one that holds it 180 levels down, where the bound of the walks cuts it after 20 levels.
    let members = ShapeList::from_vec(vec![chain(1_000, 49)]);
    let (near, deep) = (under(1, &members), under(180, &members));
    for order in [[&near, &deep], [&deep, &near]] {
        let mut index = PageIndex::default();
        for (turn, doc) in order.into_iter().chain(order).enumerate() {
            let top = &doc.page(1).unwrap().shapes;
            assert_eq!(index.stats(top), walked_to_the_bound(doc), "turn {turn}");
            for id in [1, 1_000, 1_019, 1_020, 1_049] {
                assert_eq!(index.find(top, id), doc.find_shape(Owner::Page(1), id).map(|at| at.path), "turn {turn}, ID {id}");
            }
        }
    }
}

#[test]
fn a_list_has_grown_at_its_end_only_when_every_shape_it_held_is_where_it_was() {
    let mut random = Random(0x2545_f491_4f6c_dd1d);
    let mut doc = Document::new_blank();
    let (mut grown, mut other) = (0, 0);
    for round in 0..2_000 {
        let before = doc.page(1).unwrap().shapes.clone();
        if random.below(3) == 0 {
            let page = page_mut(&mut doc, 1).unwrap();
            page.push_shape(Arc::new(Shape::new(u32::try_from(round).unwrap())));
        } else {
            change(&mut doc, &mut random);
        }
        let after = &doc.page(1).unwrap().shapes;
        let walked = after.len() > before.len() && before.iter().zip(after.iter()).all(|(a, b)| Arc::ptr_eq(a, b));
        assert_eq!(grew_at_end(&before, after), walked, "round {round}");
        if walked {
            grown += 1;
        } else {
            other += 1;
        }
    }
    assert!(grown > 100 && other > 100, "both kinds of change were made: {grown} grown, {other} others");
}
