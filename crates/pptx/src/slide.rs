//! A slide: the page's name as its title and the page's picture under it, whole, centred and never stretched.

use super::xml::{GROUP, USE_MASTER, attribute, root};
use super::{SLIDE_HEIGHT, SLIDE_WIDTH};

/// Where the title is.
const TITLE: Area = Area { x: 457_200, y: 228_600, cx: 11_277_600, cy: 685_800 };
/// What the picture is fitted into.
pub(crate) const PICTURE: Area = Area { x: 457_200, y: 1_028_700, cx: 11_277_600, cy: 5_600_700 };

const _: () = assert!(TITLE.y + TITLE.cy <= PICTURE.y, "the title is above the picture");
const _: () = assert!(PICTURE.x + PICTURE.cx <= SLIDE_WIDTH && PICTURE.y + PICTURE.cy <= SLIDE_HEIGHT, "the picture is on the slide");

/// The size of a title, in hundredths of a point.
pub(crate) const TITLE_SIZE: u32 = 2800;
/// The most characters of a picture's description.
const MAX_DESCRIPTION_CHARS: usize = 2_000;

/// A page as a slide shows it.
#[derive(Clone, Copy, Debug)]
pub struct Slide<'a> {
    /// The page's name.
    pub title: &'a str,
    /// What the picture shows, in words, for people who cannot see it.
    pub description: &'a str,
    /// The page's width and height on paper, in any one unit: only their proportion counts.
    pub size: (f64, f64),
    /// Whether the slide is skipped when the deck is presented.
    pub hidden: bool,
    /// The page as a PNG.
    pub png: &'a [u8],
}

/// A rectangle of a slide, in EMU.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Area {
    pub(crate) x: u32,
    pub(crate) y: u32,
    pub(crate) cx: u32,
    pub(crate) cy: u32,
}

/// Where the picture of a page of this size sits. `None` for a size that is not two positive numbers.
pub(crate) fn fit((width, height): (f64, f64)) -> Option<Area> {
    if !(width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0) {
        return None;
    }
    let (wide, high) = (f64::from(PICTURE.cx), f64::from(PICTURE.cy));
    // Proportions and not products, so that no page is too large for the arithmetic.
    let (cx, cy) = if height / width <= high / wide {
        (PICTURE.cx, nearest(wide * (height / width), PICTURE.cy))
    } else {
        (nearest(high * (width / height), PICTURE.cx), PICTURE.cy)
    };
    Some(Area { x: centred(PICTURE.x, PICTURE.cx, cx), y: centred(PICTURE.y, PICTURE.cy, cy), cx, cy })
}

/// `length` as the nearest whole number from 1 to `most`.
pub(crate) fn nearest(length: f64, most: u32) -> u32 {
    // The cast holds: the number is whole and between 1 and a `u32`. A length that is no number is 1.
    length.round().min(f64::from(most)).max(1.0) as u32
}

/// Where a side of `length` starts in the middle of the `room` that starts at `from`.
pub(crate) fn centred(from: u32, room: u32, length: u32) -> u32 {
    from.saturating_add(room.saturating_sub(length) / 2)
}

/// The size of the title of a name of this many characters, when it is not the master's: a program shrinks a long title its own way or not at all.
pub(crate) fn title_size(characters: usize) -> Option<u32> {
    match characters {
        0..=31 => None,
        32..=80 => Some(1800),
        81..=180 => Some(1200),
        _ => Some(1000),
    }
}

/// The title placeholder of the master and the layout, which say where it is.
pub(crate) fn title_place(name: &str, outline: &str) -> String {
    let Area { x, y, cx, cy } = TITLE;
    format!(
        r#"<p:sp><p:nvSpPr><p:cNvPr id="2" name="{name}"/><p:cNvSpPr><a:spLocks noGrp="1"/></p:cNvSpPr><p:nvPr><p:ph type="title"/></p:nvPr></p:nvSpPr><p:spPr><a:xfrm><a:off x="{x}" y="{y}"/><a:ext cx="{cx}" cy="{cy}"/></a:xfrm>{outline}</p:spPr><p:txBody><a:bodyPr anchor="ctr"><a:normAutofit/></a:bodyPr><a:lstStyle/><a:p><a:r><a:t>Title</a:t></a:r></a:p></p:txBody></p:sp>"#,
    )
}

/// The title of a slide: the name whole, on one line, with a space for each control character.
fn title(name: &str) -> String {
    let size = title_size(name.chars().count()).map_or_else(String::new, |size| format!(r#"<a:rPr sz="{size}"/>"#));
    let name: String = name.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let name = super::xml::content(&name);
    format!(
        r#"<p:sp><p:nvSpPr><p:cNvPr id="2" name="Title 1"/><p:cNvSpPr><a:spLocks noGrp="1"/></p:cNvSpPr><p:nvPr><p:ph type="title"/></p:nvPr></p:nvSpPr><p:spPr/><p:txBody><a:bodyPr><a:normAutofit/></a:bodyPr><a:lstStyle/><a:p><a:r>{size}<a:t>{name}</a:t></a:r></a:p></p:txBody></p:sp>"#,
    )
}

/// The part of a slide. `None` for a page with no size.
pub(crate) fn part(slide: &Slide<'_>) -> Option<String> {
    let Area { x, y, cx, cy } = fit(slide.size)?;
    let root = root("sld");
    let show = if slide.hidden { r#" show="0""# } else { "" };
    let title = title(slide.title);
    let description: String = slide.description.chars().take(MAX_DESCRIPTION_CHARS).collect();
    let description = attribute(&description);
    Some(format!(
        r#"{root}{show}><p:cSld><p:spTree>{GROUP}{title}<p:pic><p:nvPicPr><p:cNvPr id="3" name="Picture 2" descr="{description}"/><p:cNvPicPr><a:picLocks noChangeAspect="1"/></p:cNvPicPr><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed="rId2"/><a:stretch><a:fillRect/></a:stretch></p:blipFill><p:spPr><a:xfrm><a:off x="{x}" y="{y}"/><a:ext cx="{cx}" cy="{cy}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr></p:pic></p:spTree></p:cSld>{USE_MASTER}</p:sld>"#,
    ))
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/pptx/src/slide/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/pptx/src/slide/kani_proofs.rs"]
mod kani_proofs;
