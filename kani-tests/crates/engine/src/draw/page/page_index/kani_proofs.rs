//! PR 18 accounting at the insertion and pruning boundaries of a retained page index.
use std::mem::ManuallyDrop;
use std::sync::Weak;

use diacraft_doc::Shape;
use diacraft_sheetxml::model::cost::law_bytes;

use super::*;
use crate::memory::Budget;

/// The most facts of named chunks inside that an entry here keeps ([`Facts::inner`]). The walk keeps one for each chunk of each group of the chunk that
/// marks a name, so the length has no bound of its own; its price is a function of the length alone (`size_of_val`). Two reach the empty slice, the first
/// allocation and a longer one.
const INNER: usize = 2;

/// The facts of a chunk inside that marks one name of its own: what [`Facts::inner`] keeps.
fn named_inside() -> Arc<Facts> {
    Arc::new(Facts {
        lowest: 1,
        highest: 1,
        count: 1,
        ties_or_type: false,
        typed_inside: false,
        ends: false,
        masters: Box::default(),
        levels: 1,
        cut: false,
        names: Box::new([1]),
        inner: Box::default(),
    })
}

/// An entry whose chunk names `masters` masters, marks `names` names of its own and keeps the facts of `inner` named chunks inside. A chunk holds
/// [`CHUNK`] shapes at most, each naming one master and one name at most, so `masters` and `names` are at most [`CHUNK`]; `inner` is at most [`INNER`].
///
/// The entry is never dropped. [`Facts`] holds the facts of chunks inside, so its drop is recursive, and CBMC unrolls that recursion to the unwind
/// bound for every entry. With the entries dropped and the inner facts collected in a loop, both harnesses that make two entries ran out of memory
/// under the gate's 20 GB. No harness here checks a drop: a price is read from the entry, and pruning tells the charge what an entry it lets go of
/// releases ([`Entry::retain_for`]).
fn entry(masters: usize, names: usize, inner: usize, chunk: Weak<Vec<Arc<Shape>>>) -> ManuallyDrop<Entry> {
    const IDS: [u32; CHUNK] = {
        let mut ids = [0; CHUNK];
        let mut i = 0;
        while i < CHUNK {
            ids[i] = (i + 1) as u32;
            i += 1;
        }
        ids
    };
    // Sorted and each once, as the walk keeps the marks.
    const MARKS: [u64; CHUNK] = {
        let mut marks = [0; CHUNK];
        let mut i = 0;
        while i < CHUNK {
            marks[i] = (i + 1) as u64;
            i += 1;
        }
        marks
    };
    // Arrays of a known length: a list collected in a loop of symbolic length costs the solver far more.
    let inner: Box<[Arc<Facts>]> = match inner {
        0 => Box::default(),
        1 => Box::new([named_inside()]),
        _ => Box::new([named_inside(), named_inside()]),
    };
    let facts = Facts {
        lowest: 1,
        highest: masters.max(1) as u32,
        count: masters.max(1),
        ties_or_type: false,
        typed_inside: false,
        ends: false,
        masters: IDS[..masters].into(),
        levels: 1,
        cut: false,
        names: MARKS[..names].into(),
        inner,
    };
    ManuallyDrop::new(Entry { chunk, depth: 1, facts: Arc::new(facts) })
}

/// A charge with an empty hold on the process budget, which is what `Hold::new(0)` makes in a thread with no budget entered, never dropped.
/// `Hold::new` reads the thread's current budget (`memory::CURRENT`), and dropping a hold reaches the probe a test may set (`memory::GIVEN_BACK`).
/// Both are thread-locals that must be dropped, and Kani 0.68.0 stops compiling at their destructor (an internal error at the `catch_unwind` of
/// `std::rt::thread_cleanup`). The harnesses read only `entries` and `table`, and the hold is never set, so no figure they check changes.
pub(super) fn charge(entries: u64, table: u64) -> ManuallyDrop<Charge> {
    ManuallyDrop::new(Charge { hold: Budget::process().hold(0), entries, table })
}

#[kani::proof]
#[kani::unwind(3)]
fn page_index_master_storage_has_an_exact_monotone_price() {
    let (a, b): (usize, usize) = kani::any();
    kani::assume(a <= b && b <= CHUNK);
    // The name marks and the inner facts are priced too: any the walk keeps, and no fewer in the second entry, so the price is exact and monotone in all three.
    let (m, n, i, j): (usize, usize, usize, usize) = kani::any();
    kani::assume(m <= n && n <= CHUNK && i <= j && j <= INNER);
    let x = entry(a, m, i, Weak::new()).allocation_bytes();
    let y = entry(b, n, j, Weak::new()).allocation_bytes();
    let counts = 2 * size_of::<usize>();
    let fixed = (law_bytes(counts + size_of::<Facts>()) + law_bytes(counts + size_of::<Vec<Arc<Shape>>>())) as u64;
    // A slice that holds something is one allocation at the law; an empty one is none.
    let slice = |len: usize, each: usize| if len == 0 { 0 } else { law_bytes(len * each) as u64 };
    let expected =
        |masters, names, inner| fixed + slice(masters, size_of::<u32>()) + slice(names, size_of::<u64>()) + slice(inner, size_of::<Arc<Facts>>());
    assert_eq!(x, expected(a, m, i));
    assert_eq!(y, expected(b, n, j));
    assert!(x <= y);
    assert!(a != 0 || b == 0 || x < y);
    assert!(m != 0 || n == 0 || x < y);
    assert!(i != 0 || j == 0 || x < y);
    kani::cover!((a == 0) & (b == 0), "empty master storage");
    kani::cover!((a == 0) & (b == 1) & (x < y), "first allocation");
    kani::cover!((a < b) & (x == y), "alignment plateau");
    kani::cover!(b == CHUNK, "full chunk");
    kani::cover!((m == 0) & (n == 1) & (x < y), "first name mark");
    kani::cover!((i == 0) & (j == 1) & (x < y), "first inner facts");
    kani::cover!((b == CHUNK) & (n == CHUNK) & (j == INNER), "every slice at its bound");
}

#[kani::proof]
fn page_index_table_price_keeps_its_high_water() {
    let (a, b, prior): (usize, usize, u64) = kani::any();
    kani::assume(0 < a && a <= b);
    let mut small = charge(0, 0);
    let mut large = charge(0, 0);
    let x = small.inserted(0, 0, a);
    let y = large.inserted(0, 0, b);
    assert!(x <= y);
    let mut kept = charge(0, prior);
    assert_eq!(kept.inserted(0, 0, b), prior.max(y));
    assert_eq!(kept.inserted(0, 0, a), prior.max(y));
    assert_eq!(kept.table, prior.max(y));
    let stride = size_of::<(usize, Entry)>() + 1;
    // Calculate the bucket product in u128 before applying the target's allocation law.
    let request = u128::from(b as u64).next_power_of_two() * (stride as u128) + 32;
    assert_eq!(y, law_bytes(request.min(usize::MAX as u128) as usize) as u64);
    if b == 1 {
        assert_eq!(y, law_bytes(stride + 32) as u64);
    }
    if b > (usize::MAX / 2 + 1) {
        assert_eq!(y, usize::MAX as u64);
    }
    kani::cover!((a == 3) & (b == 7) & (x < y), "first two backing allocations");
    kani::cover!((a == 7) & (b == 8) & (x == y), "same bucket class");
    kani::cover!((a == 8) & (b == 9) & (x < y), "first larger bucket class");
    kani::cover!((b == usize::MAX) & (y == usize::MAX as u64), "power-of-two overflow saturates");
    kani::cover!((prior > y) & (kept.table == prior), "higher existing table retained");
}

#[kani::proof]
#[kani::unwind(3)]
fn page_index_pruning_releases_only_dead_entries_and_preserves_the_table() {
    // The name marks and the inner facts are part of what an entry holds: any the walk keeps, in either entry.
    let (live_names, live_inner, dead_names, dead_inner): (usize, usize, usize, usize) = kani::any();
    kani::assume(live_names <= CHUNK && dead_names <= CHUNK && live_inner <= INNER && dead_inner <= INNER);
    let chunk = Arc::new(Vec::<Arc<Shape>>::new());
    let alive = entry(0, live_names, live_inner, Arc::downgrade(&chunk));
    let expired = Arc::new(Vec::<Arc<Shape>>::new());
    let dead = entry(1, dead_names, dead_inner, Arc::downgrade(&expired));
    drop(expired);
    let live_bytes = alive.allocation_bytes();
    let dead_bytes = dead.allocation_bytes();
    let mut state = charge(live_bytes + dead_bytes, kani::any());
    let table = state.table;
    let dead_first: bool = kani::any();
    let order = if dead_first { [&dead, &alive] } else { [&alive, &dead] };
    for item in order {
        let live = std::ptr::eq(item, &alive);
        let before = state.entries;
        assert_eq!(item.retain_for(Some(&mut *state)), live);
        assert_eq!(state.entries, if live { before } else { before - dead_bytes });
        assert_eq!(state.table, table);
    }
    assert_eq!(state.entries, live_bytes);
    kani::cover!((dead_first) & (table > 0), "dead before live");
    kani::cover!((!dead_first) & (table > 0), "live before dead");
    kani::cover!((live_names > 0) & (live_inner > 0) & (dead_names > 0) & (dead_inner == INNER), "entries that keep names and inner facts");
}
