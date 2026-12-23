//! The fuzz target's law (`crates/bpmn/fuzz/src/lib.rs`), run on crafted bytes and on bytes made from a seed.

#[path = "../../../../crates/bpmn/fuzz/src/lib.rs"]
mod law;

use diacraft_testkit_base::rng::xorshift_bytes;

/// Models whose every element is whole: the pieces that only open or only close one are left out.
#[test]
fn the_law_holds_for_models_made_from_seeds() {
    let pieces = u8::try_from(law::PIECES.len()).unwrap();
    let whole: Vec<u8> = (0..pieces).filter(|at| is_balanced(law::PIECES[usize::from(*at)])).collect();
    assert!(whole.len() > 40 && whole.len() < law::PIECES.len());
    let mut read = 0;
    for seed in 0..3_000_u64 {
        let mut data = xorshift_bytes(seed, 4 + usize::try_from(seed % 40).unwrap());
        data.iter_mut().skip(1).for_each(|byte| *byte = whole[usize::from(*byte) % whole.len()]);
        law::exercise(&data);
        read += law::files(&data).iter().filter(|file| diacraft_bpmn::read(file, 1 << 28).is_ok()).count();
    }
    assert!(read > 2_000, "{read} of the models are read");
}

/// Whether every element `piece` opens it closes.
fn is_balanced(piece: &str) -> bool {
    let (opened, closed, alone) =
        (piece.matches('<').count() - piece.matches("</").count(), piece.matches("</").count(), piece.matches("/>").count());
    opened == closed + alone
}

#[test]
fn the_law_holds_for_bytes_made_from_seeds() {
    for seed in 0..1_000_u64 {
        let mut data = xorshift_bytes(seed, 4 + usize::try_from(seed % 120).unwrap());
        if seed % 3 != 0 {
            data.iter_mut().for_each(|byte| *byte %= 70);
        }
        law::exercise(&data);
    }
}

#[test]
fn the_law_holds_for_a_file_cut_anywhere() {
    let body: Vec<u8> = (0..u8::try_from(law::PIECES.len()).unwrap()).filter(|at| is_balanced(law::PIECES[usize::from(*at)])).collect();
    let file = law::files(&[&[1], body.as_slice()].concat()).pop().unwrap();
    assert!(diacraft_bpmn::read(&file, 1 << 28).is_ok(), "{:?}", diacraft_bpmn::read(&file, 1 << 28).map(drop));
    for at in (0..file.len()).step_by(7) {
        law::exercise(&file[..at]);
    }
}
