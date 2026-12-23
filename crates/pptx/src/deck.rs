//! A presentation made one slide at a time.

use crate::{Error, Parts, Properties, Slide, properties, slide, xml};

/// The most slides of a deck, hidden ones included: as many as a drawing may have pages.
pub const MAX_SLIDES: usize = 1_000;
/// The most bytes of the finished file.
pub const MAX_BYTES: usize = 512 * 1024 * 1024;
/// The width of a slide in EMU, 914,400 to the inch.
pub const SLIDE_WIDTH: u32 = 12_192_000;
/// The height of a slide in EMU.
pub const SLIDE_HEIGHT: u32 = 6_858_000;

/// A presentation made one slide at a time.
pub struct Deck {
    parts: Parts,
    /// `docProps/app.xml` up to the counts of slides, which end it.
    app: String,
    slides: usize,
    added: usize,
    pub(super) hidden: usize,
    left_out: Vec<String>,
}

impl Deck {
    /// Starts a deck of `slides` slides that holds `properties`.
    pub fn new(slides: usize, properties: &Properties<'_>) -> Result<Self, Error> {
        Self::with_room(slides, properties, MAX_BYTES)
    }

    fn with_room(slides: usize, properties: &Properties<'_>, most: usize) -> Result<Self, Error> {
        match slides {
            0 => return Err(Error::NoSlides),
            1..=MAX_SLIDES => {}
            _ => return Err(Error::TooManySlides),
        }
        let custom = properties::custom(&properties.custom);
        let mut parts = Parts::start(&xml::content_types(slides, custom.part.is_some()), most)?;
        for (name, text) in xml::fixed_parts(slides, custom.part.is_some()) {
            parts.add(name, text.as_bytes())?;
        }
        parts.add("/docProps/core.xml", properties::core(properties).as_bytes())?;
        if let Some(part) = custom.part {
            parts.add("/docProps/custom.xml", part.as_bytes())?;
        }
        Ok(Self { parts, app: properties::app(properties), slides, added: 0, hidden: 0, left_out: custom.left_out })
    }

    /// Adds the next slide.
    pub fn add(&mut self, slide: &Slide<'_>) -> Result<(), Error> {
        if self.added == self.slides {
            return Err(Error::Unfinished);
        }
        let number = self.added.saturating_add(1);
        let part = slide::part(slide).filter(|_| !slide.png.is_empty()).ok_or(Error::NoPicture)?;
        self.parts.add(&format!("/ppt/slides/slide{number}.xml"), part.as_bytes())?;
        self.parts.add(&format!("/ppt/slides/_rels/slide{number}.xml.rels"), xml::slide_relationships(number).as_bytes())?;
        self.parts.add(&format!("/ppt/media/image{number}.png"), slide.png)?;
        self.added = number;
        self.hidden = self.hidden.saturating_add(usize::from(slide.hidden));
        Ok(())
    }

    /// The names of the custom properties a presentation cannot hold, at most 20.
    pub fn properties_left_out(&self) -> &[String] {
        &self.left_out
    }

    /// The whole file, once every slide is in.
    pub fn finish(mut self) -> Result<Vec<u8>, Error> {
        if self.added != self.slides {
            return Err(Error::Unfinished);
        }
        let app = properties::app_end(self.app, self.slides, self.hidden);
        self.parts.add("/docProps/app.xml", app.as_bytes())?;
        Ok(self.parts.package.finish()?)
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/pptx/src/deck/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/pptx/src/deck/kani_proofs.rs"]
mod kani_proofs;
