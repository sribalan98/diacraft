//! Kani harnesses of the order and numbers of a definition's items: a move among them ([`Definition::move_item`]), an icon set's
//! rules ([`rule_rows`], [`initial_rules`]) and whether a rule is used ([`Rule::is_used`]). Each harness says its law; what is not proved is
//! the last section of this file.
//!
//! Called: `Definition::move_item(&mut self, usize, usize) -> bool`, `rule_rows(&str) -> usize`, `initial_rules(&str) -> Vec<Rule>`,
//! `Rule::is_used(&self) -> bool`, the fields of `Item`, `Rule` and `Operand`, `ItemType::ALL`, `Operator::ALL`, `OperandKind::ALL` and
//! `ICON_STYLES`.

use super::{
    ColoringMethod, Definition, ICON_STYLES, Item, ItemType, Operand, OperandKind, Operator, Position, RULES, Rule, initial_rules, rule_rows,
};

macro_rules! a_move_among {
    ($name:ident, $n:literal, $unwind:literal) => {
        #[kani::proof]
        #[kani::unwind($unwind)]
        fn $name() {
            let mut kinds = [ItemType::Text; $n];
            let mut at = 0;
            while at < $n {
                kinds[at] = any_kind();
                at += 1;
            }
            let draws = |at: usize| at < $n && kinds[at] != ItemType::ColorByValue;
            let settled = colours_first(kinds.iter().copied());
            let unmoved = moved::<$n>(0, 0);
            // Every place of the list, the place after it and the last `usize`.
            let mut places = [usize::MAX; $n + 2];
            let mut at = 0;
            while at <= $n {
                places[at] = at;
                at += 1;
            }
            let mut moved_unsettled = false;
            for from in places {
                for to in places {
                    let mut list = listing(&kinds);
                    let made = list.move_item(from, to);
                    assert_eq!(made, (from != to) & draws(from) & draws(to));
                    holds(&list, &kinds, &if made { moved::<$n>(from, to) } else { unmoved });
                    if settled {
                        assert!(colours_first(list.items.iter().map(|item| item.kind)));
                    }
                    kani::cover!(made & (from > to), "a move up");
                    kani::cover!(made & (from < to), "a move down");
                    kani::cover!(!made & settled & (from < $n) & (to < $n) & (from != to), "a move of a colour item, or to the place of one");
                    kani::cover!(!made & (from == usize::MAX), "a place far past the list");
                    moved_unsettled |= made & !settled;
                    std::mem::forget(list);
                }
            }
            // Two items cannot hold a colour item after one that draws and still move.
            if $n >= 3 {
                kani::cover!(moved_unsettled, "a move in a list with a colour item after one that draws");
            }
        }
    };
}

// [`Definition::move_item`]: for a list of two or three items of any types in any order, and any two places (every place of the list, the place after
// it and the last `usize`), the move is made exactly when the places differ and an item that draws stands at each, and it is then the move of that
// one item from the first place to the second, the others keeping their order; else nothing changes. A list whose Color by Value items are first
// keeps them first. The items are told apart by their numbers and carry no text. The places are walked one by one as constants: the first form, with
// the places outside the list any `usize`, ran CBMC out of memory (20 GB) for two and three items, as `remove` and `insert` at a symbolic place of a
// `Vec` of large items are out of Kani's reach. By reading, `move_item` uses a place only to look up the item there and in `from == to`, so every
// place past the list acts as the place after it. Two items take 17 s and three 43 s alone; four run past 600 s, so the harnesses stop at three. The
// command `data_graphic.item_move` hands it a definition read from its master, whose Color by Value items are first (`saved::parse`). Edit Data
// Graphic hands it a draft, where a new item stands where it was added until the definition is written, so a Color by Value item may stand after one
// that draws; its arrows move an item by one place.
a_move_among!(a_move_among_2_items_is_the_move_of_one_that_draws_among_those_that_draw, 2, 6);
a_move_among!(a_move_among_3_items_is_the_move_of_one_that_draws_among_those_that_draw, 3, 7);

/// Any of the four item types.
fn any_kind() -> ItemType {
    let pick: u8 = kani::any();
    kani::assume(pick < 4);
    ItemType::ALL[usize::from(pick)]
}

/// An item of `kind` numbered `number` that holds no text and no list.
fn bare(kind: ItemType, number: u32) -> Item {
    Item {
        kind,
        field: String::new(),
        style: String::new(),
        details: Vec::new(),
        rules: Vec::new(),
        coloring: ColoringMethod::Unique,
        assignments: Vec::new(),
        other_assignments: Vec::new(),
        use_default_position: true,
        position: Position::default(),
        tag: String::new(),
        number,
    }
}

/// A definition of the items of `kinds`, numbered 1 up in their order.
fn listing<const N: usize>(kinds: &[ItemType; N]) -> Definition {
    let mut list = Definition::new("");
    list.items = Vec::with_capacity(N);
    let mut at = 0;
    while at < N {
        list.items.push(bare(kinds[at], at as u32 + 1));
        at += 1;
    }
    list
}

/// Whether no Color by Value item stands after an item that draws, in a list of items of the types `kinds`.
fn colours_first(kinds: impl Iterator<Item = ItemType>) -> bool {
    let mut seen_drawn = false;
    for kind in kinds {
        if kind != ItemType::ColorByValue {
            seen_drawn = true;
        } else if seen_drawn {
            return false;
        }
    }
    true
}

/// The numbers of a list of `N` items numbered 1 up after the item at `from` is moved to `to`.
fn moved<const N: usize>(from: usize, to: usize) -> [u32; N] {
    let mut order = [0_u32; N];
    let mut at = 0;
    while at < N {
        order[at] = at as u32 + 1;
        at += 1;
    }
    let item = order[from];
    let mut at = from;
    while at < to {
        order[at] = order[at + 1];
        at += 1;
    }
    while at > to {
        order[at] = order[at - 1];
        at -= 1;
    }
    order[to] = item;
    order
}

/// The items of `list` are those of `kinds`, numbered 1 up, in the order `order`.
fn holds<const N: usize>(list: &Definition, kinds: &[ItemType; N], order: &[u32; N]) {
    assert_eq!(list.items.len(), N);
    let mut at = 0;
    while at < N {
        let number = order[at];
        assert_eq!(list.items[at].number, number);
        assert!(list.items[at].kind == kinds[number as usize - 1]);
        at += 1;
    }
}

/// The unwind covers the compare of a name with "Icon set 1", ten bytes.
/// For each of the eighteen sets and a name that is none of them, two to five rows; a new item's five rules are `equals` for those rows and not used
/// after them, none with an operand, so none [`Rule::is_used`].
#[kani::proof]
#[kani::unwind(12)]
fn an_icon_set_uses_two_to_five_rules_and_starts_them_as_equals() {
    const OTHERS: [&str; 3] = ["", "icon set 1", "Icon set 5"];
    let pick: usize = kani::any();
    kani::assume(pick < ICON_STYLES.len() + OTHERS.len());
    let style = if pick < ICON_STYLES.len() { ICON_STYLES[pick] } else { OTHERS[pick - ICON_STYLES.len()] };
    let rows = rule_rows(style);
    assert!((2..=RULES).contains(&rows));
    let rules = initial_rules(style);
    assert_eq!(rules.len(), RULES);
    let mut at = 0;
    while at < RULES {
        let rule = &rules[at];
        assert!(rule.operator == if at < rows { Operator::Equals } else { Operator::NotUsed });
        assert!(rule.first.is_none() & rule.second.is_none());
        assert!(!rule.is_used());
        at += 1;
    }
    std::mem::forget(rules);
    kani::cover!(rows == 2, "two rules");
    kani::cover!(rows == 3, "three rules");
    kani::cover!(rows == 4, "four rules");
    kani::cover!((rows == RULES) & (pick < ICON_STYLES.len()), "a set of five");
    kani::cover!((rows == RULES) & (pick >= ICON_STYLES.len()), "a name that is no set");
}

/// No operand, or one of any kind with no text.
fn any_operand() -> Option<Operand> {
    let pick: u8 = kani::any();
    kani::assume(pick <= 4);
    OperandKind::ALL.get(usize::from(pick)).map(|kind| Operand { kind: *kind, text: String::new() })
}

/// [`Rule::is_used`]: for every operator and every operand kind, given or blank.
#[kani::proof]
fn a_rule_is_used_when_it_compares_and_has_an_operand() {
    let pick: usize = kani::any();
    kani::assume(pick < Operator::ALL.len());
    let operator = Operator::ALL[pick];
    let rule = Rule { operator, first: any_operand(), second: any_operand() };
    let given = rule.first.is_some() | rule.second.is_some();
    assert_eq!(rule.is_used(), (operator != Operator::NotUsed) & given);
    kani::cover!(rule.is_used() & rule.first.is_none(), "used by its second operand alone");
    kani::cover!(!rule.is_used() & given, "an operand but not used");
    std::mem::forget(rule);
}

// --- Not proved here ---

// **Not proved here:**
// * `in_list_order` (the same items, each with its origin, the Color by Value items first and among them by number, ties in the order they came in).
//   Its harness over three items failed on an order the real code cannot give. Kani 0.68 gets `<` on symbolic `bool`s wrong (a harness of std alone
//   fails: for `false` and `true` it finds `x < y` false), and `list_rank` gives `sort_by_key` keys of `(bool, u32)`, so the sort comes out unsorted
//   under Kani;
// * `number_items` (numbers different and not 0, the next number above them all). It keeps the numbers it has seen in a `HashSet`, which draws its
//   keys at random by a system call Kani does not model; and the definition it numbers against is read from a master's shapes.
//
// A unit test of each law, with items of every type and numbers at the limits, would hold what Kani cannot here.
