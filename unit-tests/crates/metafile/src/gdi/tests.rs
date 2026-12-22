#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "test vectors write fixed-width record fields and use known small sizes"
)]

use crate::limits::Budget;

fn u16s(v: &[u16]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

fn u32s(v: &[u32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

fn i32s(v: &[i32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

fn record(typ: u32, fields: &[u8]) -> Vec<u8> {
    let mut body = fields.to_vec();
    while !body.len().is_multiple_of(4) {
        body.push(0);
    }
    let mut out = u32s(&[typ, 8 + body.len() as u32]);
    out.extend(body);
    out
}

fn emf(records: &[Vec<u8>]) -> Vec<u8> {
    let mut body: Vec<u8> = records.iter().flatten().copied().collect();
    body.extend(record(14, &u32s(&[0, 16, 20])));
    let mut fields = i32s(&[0, 0, 79, 39]);
    fields.extend(i32s(&[0, 0, 2000, 1000]));
    fields.extend(u32s(&[0x464D_4520, 0x10000, (108 + body.len()) as u32, records.len() as u32 + 2]));
    fields.extend(u16s(&[4, 0]));
    fields.extend(u32s(&[0, 0, 0]));
    fields.extend(i32s(&[320, 160]));
    fields.extend(i32s(&[80, 40]));
    fields.extend(u32s(&[0, 0, 0]));
    fields.extend(u32s(&[80_000, 40_000]));
    let mut out = record(1, &fields);
    assert_eq!(out.len(), 108);
    out.extend(body);
    out
}

#[test]
fn a_move_inside_a_path_bracket_is_charged_to_the_points_budget() {
    let moves = 1_000u32;
    let mut records = vec![record(59, &[])];
    for i in 0..moves {
        records.push(record(27, &i32s(&[i as i32, 0])));
    }
    records.push(record(60, &[]));
    let bytes = emf(&records);
    let mut budget = Budget::new();
    let before = budget.points_left();
    let _pic = crate::parse_with(&bytes, &mut budget, 0).expect("the file reads");
    let spent = before - budget.points_left();
    assert_eq!(spent, u64::from(moves), "each move inside a bracket is one path point");
}
