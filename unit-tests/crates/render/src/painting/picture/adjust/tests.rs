use std::sync::Arc;

use vello_cpu::Pixmap;
use vello_cpu::color::PremulRgba8;

use super::*;

#[test]
fn a_faded_picture_has_its_alpha_scaled_and_its_colour_kept() {
    // `Transparency` 0.35 and a pixel of alpha 0.8 give alpha 0.52, the colour unchanged. The pixel is premultiplied.
    let mut image = Pixmap::new(1, 1);
    for pixel in image.data_mut() {
        *pixel = PremulRgba8 { r: 204, g: 102, b: 0, a: 204 };
    }
    let faded = Arc::new(faded_pixmap(&image, 166));
    let [r, g, b, a] = [0, 1, 2, 3].map(|i| faded.data_as_u8_slice()[i]);
    assert_eq!(a, 133, "0.52 of 255");
    assert_eq!((r, g, b), (133, 66, 0), "the straight colour is 1, 0.5 and 0 as before");
}

#[test]
fn a_whole_byte_stays_whole_and_none_is_left_of_it_at_no_opacity() {
    assert_eq!((scaled(255, OPAQUE), scaled(128, OPAQUE), scaled(255, 0), scaled(255, 128)), (255, 128, 0, 128));
}
