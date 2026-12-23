//! Feeds what a layout is given into a hasher, bit for bit.
//!
//! The renderer keeps its layouts under a hash of the runs and the block. A number goes in by its bits, so -0 is not 0, and a name by
//! its bytes. Every struct is taken apart field by field, so a field that is added does not compile until it is hashed.

use std::hash::{Hash, Hasher};

use crate::model::{BlockFormat, CharFormat, ParaFormat, Run, TabStop};

/// Feeds `runs` and `block`, all that [`lay_out`](crate::lay_out) is given but the width and the faces, into `state`.
pub fn hash_input<H: Hasher>(runs: &[Run], block: &BlockFormat, state: &mut H) {
    state.write_usize(runs.len());
    for Run { text, char, para } in runs {
        text.hash(state);
        hash_char(char, state);
        hash_para(para, state);
    }
    hash_block(block, state);
}

fn hash_char<H: Hasher>(format: &CharFormat, state: &mut H) {
    let CharFormat {
        font,
        asian_font,
        complex_font,
        size,
        complex_size,
        style,
        case,
        pos,
        scale,
        letterspace,
        color,
        transparency,
        double_underline,
        overline,
        strikethrough,
        double_strikethrough,
        lang,
    } = format;
    [font, asian_font, complex_font, lang].hash(state);
    hash_numbers(&[*size, *complex_size, *scale, *letterspace, *transparency], state);
    [*style, *case, *pos].hash(state);
    [*double_underline, *overline, *strikethrough, *double_strikethrough].hash(state);
    color.hash(state);
}

fn hash_para<H: Hasher>(format: &ParaFormat, state: &mut H) {
    let ParaFormat {
        bullet,
        bullet_font,
        bullet_size,
        bullet_string,
        flags,
        halign,
        ind_first,
        ind_left,
        ind_right,
        sp_after,
        sp_before,
        sp_line,
        text_pos_after_bullet,
        tabs,
    } = format;
    [bullet_font, bullet_string].hash(state);
    [*bullet, *flags, *halign].hash(state);
    hash_numbers(&[*bullet_size, *ind_first, *ind_left, *ind_right, *sp_after, *sp_before, *sp_line, *text_pos_after_bullet], state);
    state.write_usize(tabs.len());
    for TabStop { position, alignment } in tabs {
        state.write_u64(position.to_bits());
        state.write_u8(*alignment);
    }
}

fn hash_block<H: Hasher>(block: &BlockFormat, state: &mut H) {
    let BlockFormat { left_margin, right_margin, top_margin, bottom_margin, vertical_align, text_direction, default_tab_stop, background, height } =
        block;
    hash_numbers(&[*left_margin, *right_margin, *top_margin, *bottom_margin, *default_tab_stop], state);
    [*vertical_align, *text_direction].hash(state);
    background.map(|(colour, transparency)| (colour, transparency.to_bits())).hash(state);
    height.map(f64::to_bits).hash(state);
}

fn hash_numbers<H: Hasher>(numbers: &[f64], state: &mut H) {
    for number in numbers {
        state.write_u64(number.to_bits());
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/text/src/hash_input/tests.rs"]
mod tests;
