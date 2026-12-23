//! The pictures of a PDF, each encoded, counted and made once for the length of a print or of an export.

use std::borrow::Cow;
use std::collections::HashMap;
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
use std::sync::{Arc, Weak};

use craft_pdf::write::backend as krilla;
use diacraft_render::export::{ExportError, pixmap_png};
use diacraft_render::{Pixmap, gray_pixmap};
use krilla::geom::Size;
use krilla::image::Image;
use kurbo::Affine;

use super::{BYTES_PER_PAINT, PdfTarget, in_range, xf};

/// The pictures made so far. Each is found by the address of its `Arc`, so that a further draw of it costs a constant, and by its pixels, for one that comes as another
/// `Arc` (the renderer let it go and decoded it again, or two parts hold the same bytes). **No pixel is held**: the `Weak` keeps the address from being given to another
/// picture for as long as the entry lives, and frees the pixels when the renderer lets the picture go.
#[derive(Default)]
pub(crate) struct Pictures {
    by_address: HashMap<(usize, bool), (Weak<Pixmap>, Image)>,
    by_pixels: HashMap<(u16, u16, bool, u64), Image>,
    hasher: RandomState,
}

/// What a picture not yet made is kept by once it is.
pub(crate) struct Fresh {
    address: (usize, bool),
    pixels: (u16, u16, bool, u64),
    picture: Weak<Pixmap>,
}

impl Pictures {
    /// The picture made for `image`, grey or not, or what to keep it by once it is made.
    fn find(&mut self, image: &Arc<Pixmap>, gray: bool) -> Result<Image, Fresh> {
        let address = (Arc::as_ptr(image) as usize, gray);
        if let Some((_, made)) = self.by_address.get(&address) {
            return Ok(made.clone());
        }
        let pixels = (image.width(), image.height(), gray, self.hasher.hash_one(image.data_as_u8_slice()));
        match self.by_pixels.get(&pixels) {
            Some(made) => {
                let made = made.clone();
                self.by_address.insert(address, (Arc::downgrade(image), made.clone()));
                Ok(made)
            }
            None => Err(Fresh { address, pixels, picture: Arc::downgrade(image) }),
        }
    }

    fn keep(&mut self, fresh: Fresh, made: &Image) {
        self.by_address.insert(fresh.address, (fresh.picture, made.clone()));
        self.by_pixels.insert(fresh.pixels, made.clone());
    }
}

impl PdfTarget<'_> {
    /// Draws a picture (premultiplied RGBA, y down), in greys when `gray`, through `place`, its pixel space to paper inches.
    pub(super) fn picture(&mut self, image: &Arc<Pixmap>, place: Affine, gray: bool) {
        if !self.visible() {
            return;
        }
        let Some(made) = self.made_picture(image, gray) else { return };
        let m = self.to_px * place;
        let (Some(size), true) = (Size::from_wh(f32::from(image.width()), f32::from(image.height())), in_range(&m.as_coeffs())) else {
            return;
        };
        self.surface.push_transform(&xf(m));
        self.surface.draw_image(made, size);
        self.surface.pop();
    }

    /// The picture as the file holds it, encoded, counted and made for its first draw and counted a constant for each further one (the file holds it once however often it
    /// is drawn). `None`: nothing is to be drawn.
    fn made_picture(&mut self, image: &Arc<Pixmap>, gray: bool) -> Option<Image> {
        let fresh = match self.pictures.find(image, gray) {
            Ok(made) => return self.charge(BYTES_PER_PAINT).then_some(made),
            Err(fresh) => fresh,
        };
        let pixels = if gray { Cow::Owned(gray_pixmap(image)) } else { Cow::Borrowed(image.as_ref()) };
        let png = match pixmap_png(&pixels) {
            Ok(png) => png,
            Err(e) => {
                self.failed.get_or_insert(e);
                return None;
            }
        };
        if !self.charge(BYTES_PER_PAINT + png.len() as u64) {
            return None;
        }
        match Image::from_png(png.into(), true) {
            Ok(made) => {
                self.pictures.keep(fresh, &made);
                Some(made)
            }
            Err(why) => {
                self.failed.get_or_insert(ExportError::Encode(format!("a picture could not be written: {why}")));
                None
            }
        }
    }
}
