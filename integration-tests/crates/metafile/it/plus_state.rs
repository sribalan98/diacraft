//! What the records of an EMF+ file draw under the state they set.

use diacraft_metafile::{Drawn, Placement, parse};

use crate::build::*;
use crate::inspect::*;

#[test]
fn a_driver_string_puts_each_glyph_at_its_position_through_its_matrix() {
    // Font 0 with an em of 8 in world units, then "abcd" at four positions, and a matrix that doubles and moves by (10, 5).
    let mut run = u32s(&[argb(0, 0, 0, 255), 1, 1, 4]);
    run.extend(u16s(&[u16::from(b'a'), u16::from(b'b'), u16::from(b'c'), u16::from(b'd')]));
    run.extend(f32s(&[0.0, 0.0, 5.0, 0.0, 10.0, 0.0, 15.0, 0.0]));
    run.extend(f32s(&[2.0, 0.0, 0.0, 2.0, 10.0, 5.0]));
    let pic = parse(&emf(&[hp(), c(&[font_object(8.0, 0), p(0x4036, 0x8000, &run)])])).unwrap();
    let text = pic.items.iter().find_map(|i| if let Drawn::Text(t) = &i.drawn { Some(t) } else { None });
    let text = text.unwrap_or_else(|| panic!("a text item: {:?}", pic.report));
    assert_eq!(text.text, "abcd");
    let Placement::Origins(at) = &text.placement else { panic!("a position for each glyph: {:?}", text.placement) };
    let want = [[10.0, 5.0], [20.0, 5.0], [30.0, 5.0], [40.0, 5.0]];
    assert!(at.len() == 4 && at.iter().zip(want).all(|(a, w)| near(a[0], w[0]) && near(a[1], w[1])), "{at:?}");
    assert!(near(text.size, 8.0) && near(text.basis[0], 2.0) && near(text.basis[3], -2.0), "{} {:?}", text.size, text.basis);
}
