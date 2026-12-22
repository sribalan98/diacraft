use super::*;
use std::hash::DefaultHasher;
use std::sync::Arc;

use crate::model::{BlockFormat, CharFormat, ParaFormat, Rgba, Run, TabStop};

/// One change to each field of the run, of its formats, of a tab stop and of the block.
const CHANGES: &[(&str, Change)] = &[
    ("text", |i| i.0[0].text.push('c')),
    ("font", |i| chars(i).font = "F".to_owned()),
    ("asian font", |i| chars(i).asian_font = "F".to_owned()),
    ("complex script font", |i| chars(i).complex_font = "F".to_owned()),
    ("size", |i| chars(i).size = 2.0),
    ("complex script size", |i| chars(i).complex_size = 2.0),
    ("style", |i| chars(i).style = 1),
    ("case", |i| chars(i).case = 1),
    ("position", |i| chars(i).pos = 1),
    ("font scale", |i| chars(i).scale = 2.0),
    ("letter spacing", |i| chars(i).letterspace = 2.0),
    ("colour", |i| chars(i).color = Rgba::rgb(9, 9, 9)),
    ("transparency", |i| chars(i).transparency = 0.5),
    ("double underline", |i| chars(i).double_underline = true),
    ("overline", |i| chars(i).overline = true),
    ("strikethrough", |i| chars(i).strikethrough = true),
    ("double strikethrough", |i| chars(i).double_strikethrough = true),
    ("language", |i| chars(i).lang = "tr-TR".to_owned()),
    ("bullet", |i| para(i).bullet = 1),
    ("bullet font", |i| para(i).bullet_font = "F".to_owned()),
    ("bullet size", |i| para(i).bullet_size = 2.0),
    ("bullet string", |i| para(i).bullet_string = "-".to_owned()),
    ("flags", |i| para(i).flags = 1),
    ("alignment", |i| para(i).halign = 2),
    ("first line indent", |i| para(i).ind_first = 2.0),
    ("left indent", |i| para(i).ind_left = 2.0),
    ("right indent", |i| para(i).ind_right = 2.0),
    ("space after", |i| para(i).sp_after = 2.0),
    ("space before", |i| para(i).sp_before = 2.0),
    ("line spacing", |i| para(i).sp_line = 2.0),
    ("text position after the bullet", |i| para(i).text_pos_after_bullet = 2.0),
    ("number of tab stops", |i| para(i).tabs.push(TabStop { position: 2.0, alignment: 0 })),
    ("tab position", |i| para(i).tabs[0].position = 2.0),
    ("tab alignment", |i| para(i).tabs[0].alignment = 1),
    ("left margin", |i| i.1.left_margin = 2.0),
    ("a negative zero margin", |i| i.1.left_margin = -0.0),
    ("right margin", |i| i.1.right_margin = 2.0),
    ("top margin", |i| i.1.top_margin = 2.0),
    ("bottom margin", |i| i.1.bottom_margin = 2.0),
    ("vertical alignment", |i| i.1.vertical_align = 2),
    ("text direction", |i| i.1.text_direction = 1),
    ("default tab stop", |i| i.1.default_tab_stop = 2.0),
    ("background colour", |i| i.1.background = Some((Rgba::rgb(9, 9, 9), 0.5))),
    ("background transparency", |i| i.1.background = Some((Rgba::rgb(1, 2, 3), 0.25))),
    ("no background", |i| i.1.background = None),
    ("height", |i| i.1.height = Some(3.0)),
    ("no height", |i| i.1.height = None),
];

type Input = (Vec<Run>, BlockFormat);
type Change = fn(&mut Input);

/// One run with a tab stop, in a block with a background and a height: every field there is can be changed.
fn input() -> Input {
    let para = ParaFormat { tabs: vec![TabStop { position: 1.0, alignment: 0 }], ..ParaFormat::default() };
    let run = Run::new("ab", Arc::new(CharFormat::default()), Arc::new(para));
    let block = BlockFormat { background: Some((Rgba::rgb(1, 2, 3), 0.5)), height: Some(2.0), ..BlockFormat::default() };
    (vec![run], block)
}

fn hashed((runs, block): &Input) -> u64 {
    let mut state = DefaultHasher::new();
    hash_input(runs, block, &mut state);
    state.finish()
}

fn chars(input: &mut Input) -> &mut CharFormat {
    Arc::make_mut(&mut input.0[0].char)
}

fn para(input: &mut Input) -> &mut ParaFormat {
    Arc::make_mut(&mut input.0[0].para)
}

#[test]
fn a_change_to_any_field_of_the_input_changes_the_hash() {
    let base = hashed(&input());
    assert_eq!(base, hashed(&input()), "the same input, built again, hashes the same");
    // The text of the run, 17 fields of its character format, 14 of its paragraph format, 2 of a tab stop and 13 changes of the block.
    assert_eq!(CHANGES.len(), 47);
    for (what, change) in CHANGES {
        let mut changed = input();
        change(&mut changed);
        assert_ne!(hashed(&changed), base, "{what}");
    }
}

#[test]
fn where_the_runs_are_split_and_how_many_there_are_changes_the_hash() {
    let split = |texts: &[&str]| {
        let (runs, block) = input();
        let runs: Vec<Run> = texts.iter().map(|text| Run { text: (*text).to_owned(), ..runs[0].clone() }).collect();
        hashed(&(runs, block))
    };
    let hashes = [split(&[]), split(&["abc"]), split(&["ab", "c"]), split(&["a", "bc"]), split(&["abc", ""])];
    for (i, a) in hashes.iter().enumerate() {
        for b in hashes.iter().skip(i + 1) {
            assert_ne!(a, b, "two different splits have one hash");
        }
    }
}
