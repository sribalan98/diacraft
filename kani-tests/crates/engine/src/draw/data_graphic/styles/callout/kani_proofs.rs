//! Kani harness of the width of a Text callout: [`width_of`], through `settings::inches`, for every number its Callout Width can be read as.
//!
//! The number a text is read as is `diacraft_calc::parse_decimal`'s. The harness puts in its place [`any_number`], which gives any number, NaN and the infinities
//! included, or none, whatever the text: what it proves then holds for every answer the real reader can give.

use super::width_of;
use crate::draw::data_graphic::definition::{ColoringMethod, Item, ItemType, Position};
use crate::draw::data_graphic::settings;

/// Whatever number the Callout Width `$said` is read as, NaN and the infinities included, a callout's width read in inches is held to 0 to 20, and the callout is 24
/// to 1,920 units wide: a quarter of an inch to 20 inches.
macro_rules! a_callout_width {
    ($($harness:ident: $said:expr;)*) => {$(
        #[kani::proof]
        #[kani::stub(diacraft_calc::parse_decimal, any_number)]
        #[kani::unwind(16)]
        fn $harness() {
            let item = callout($said);
            let inches = settings::inches(&item, "Callout Width", 0.0, (0.0, 20.0));
            assert!((0.0..=20.0).contains(&inches));
            let width = width_of(&item);
            assert!((24.0..=1920.0).contains(&width));
            kani::cover!(width == 120.0, "the width where it says nothing usable");
        }
    )*};
}

a_callout_width! {
    a_callout_width_in_inches_is_a_quarter_inch_to_twenty_inches: Some(SAID[0]);
    a_callout_width_in_points_is_a_quarter_inch_to_twenty_inches: Some(SAID[1]);
    a_bare_callout_width_is_a_quarter_inch_to_twenty_inches: Some(SAID[2]);
    a_callout_width_in_small_points_is_a_quarter_inch_to_twenty_inches: Some(SAID[3]);
    a_callout_width_in_words_is_a_quarter_inch_to_twenty_inches: Some(SAID[4]);
    a_callout_with_no_width_is_a_quarter_inch_to_twenty_inches: None;
}

/// What a Callout Width may say: in inches, in points in any letter case, a bare number with blanks before it, and a word.
const SAID: [&str; 5] = ["2 in", "144 PT", "  3.5", "7pt", "wide"];

/// Any reading of a text as a number, or none.
fn any_number(_text: &str) -> Option<f64> {
    kani::any()
}

/// A Text callout whose Callout Width says `said`, or which has no Callout Width.
fn callout(said: Option<&str>) -> Item {
    Item {
        kind: ItemType::Text,
        field: String::new(),
        style: String::from("Text callout"),
        details: said.map(|s| vec![(String::from("Callout Width"), s.to_owned())]).unwrap_or_default(),
        rules: Vec::new(),
        coloring: ColoringMethod::Unique,
        assignments: Vec::new(),
        other_assignments: Vec::new(),
        use_default_position: true,
        position: Position::default(),
        tag: String::new(),
        number: 0,
    }
}
