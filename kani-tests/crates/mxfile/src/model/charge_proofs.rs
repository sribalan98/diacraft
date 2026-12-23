//! The actual private budget operations reached from the crate's Kani harnesses.
use super::{contents::data::admit_property, passes::cost, passes::kit::reserve_formula};

pub(crate) fn two_properties(lengths: [u8; 4], room: u16) {
    let [l1, v1, l2, v2] = lengths.map(usize::from);
    let max = 2 * cost::PROP_ROW_BYTES + 2048;
    let room = usize::from(room);
    kani::assume(room < max); // The original tally already has a charge.
    let used = max - room;
    let mut original = cost::Tally::new(max as u64);
    original.charge(used).unwrap();

    let row_cost = |label: usize, value: usize| cost::PROP_ROW_BYTES + cost::text_bytes(label) + cost::text_bytes(value);
    let first = row_cost(l1, v1);
    let both = first + row_cost(l2, v2);
    let mut preflight = original;
    let result = admit_property(&mut preflight, l1, v1).and_then(|one| {
        assert_eq!(one, l1 + v1);
        admit_property(&mut preflight, l2, v2).map(|two| {
            assert_eq!(two, l2 + v2);
            one + two
        })
    });
    assert_eq!(result.is_ok(), both <= room);
    let charged = if room < first {
        0
    } else if room < both {
        first
    } else {
        both
    };
    assert_eq!(preflight.bytes(), (used + charged) as u64);
    if let Ok(payload) = result {
        let mut retained = original;
        retained.charge(payload).unwrap();
        assert_eq!(retained.bytes(), (used + l1 + v1 + l2 + v2) as u64);
    }
    assert_eq!(original.bytes(), used as u64);
    kani::cover!(room + 1 == first, "first row one short");
    kani::cover!(room + 1 == both, "second row one short");
    kani::cover!((room == both) & (l1 + v1 > 0) & (l2 + v2 > 0), "two nonempty payloads at exact fit");
}

pub(crate) fn formula(room: u16, source: u8, nodes: u8, shared: bool) {
    const MAX: usize = 4096;
    const NODE: usize = 96; // Price per parsed node at this revision.
    let (room, source, nodes) = (usize::from(room), usize::from(source), usize::from(nodes));
    kani::assume(room < MAX);
    let used = MAX - room;
    let mut original = cost::Tally::new(MAX as u64);
    original.charge(used).unwrap();
    let bytes = source * if shared { 2 } else { 1 };
    let reserved = reserve_formula(original, source, shared);
    assert_eq!(reserved.is_ok(), bytes <= room);
    if let Ok((mut admitted, count)) = reserved {
        assert_eq!(admitted.bytes(), (used + bytes) as u64);
        assert!(count * NODE <= room - bytes && (count + 1) * NODE > room - bytes);
        let settled = admitted.charge(nodes * NODE).is_ok();
        assert_eq!(settled, nodes <= count);
        let expected = used + bytes + if settled { nodes * NODE } else { 0 };
        assert_eq!(admitted.bytes(), expected as u64);
    }
    assert_eq!(original.bytes(), used as u64);
    kani::cover!((source > 0) & (room + 1 == bytes), "one byte short of storing the source");
    kani::cover!((room == bytes) & (nodes == 0), "source alone exactly fits");
    kani::cover!((nodes > 0) & (room + 1 == bytes + nodes * NODE), "one byte short of the last node");
    kani::cover!((!shared) & (source > 0) & (nodes > 0) & (room == bytes + nodes * NODE), "unshared source and nodes exactly fit");
    kani::cover!((shared) & (source > 0) & (nodes > 0) & (room == bytes + nodes * NODE), "shared source, cache key and nodes exactly fit");
}
