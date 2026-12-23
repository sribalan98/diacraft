use super::*;

const SLOTS: [SchemeSlot; 17] = [
    SchemeSlot::Dk1,
    SchemeSlot::Lt1,
    SchemeSlot::Dk2,
    SchemeSlot::Lt2,
    SchemeSlot::Accent1,
    SchemeSlot::Accent2,
    SchemeSlot::Accent3,
    SchemeSlot::Accent4,
    SchemeSlot::Accent5,
    SchemeSlot::Accent6,
    SchemeSlot::Hlink,
    SchemeSlot::FolHlink,
    SchemeSlot::Bg1,
    SchemeSlot::Tx1,
    SchemeSlot::Bg2,
    SchemeSlot::Tx2,
    SchemeSlot::PhClr,
];

#[test]
fn a_colour_set_through_each_slot_is_the_one_get_gives() {
    let mut wrong = Vec::new();
    for slot in SLOTS {
        let mut scheme = ColorScheme { name: String::new(), colors: [Rgba::BLACK; 12] };
        let c = Rgba { r: 1, g: 2, b: 3, a: 255 };
        scheme.set(slot, c);
        if scheme.get(slot) != c || scheme.colors.iter().filter(|v| **v == c).count() != 1 {
            wrong.push(slot);
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
