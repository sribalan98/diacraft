//! One item of the clipboard: the same content in several formats, best first, each given at once or promised.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use thiserror::Error;
use web_time::Instant;

use crate::{ClipboardError, Format};

/// The most formats one item holds.
pub const MAX_OFFERS: usize = 16;
/// The most bytes one format holds: the cap on a picture (`insert.picture`) and on a pasted format.
pub const MAX_OFFER_BYTES: usize = 64 * 1024 * 1024;
/// The most bytes an item holds in all its formats.
pub const MAX_ITEM_BYTES: usize = 128 * 1024 * 1024;

/// What a promised format is given to make itself in: the most bytes it may be, and the time it should be done by. A renderer that runs past the deadline cannot be
/// stopped, so it looks at it itself.
#[derive(Clone, Copy, Debug)]
pub struct RenderBudget {
    pub max_bytes: usize,
    pub deadline: Instant,
}

/// Why a format could not be put into an item.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ItemError {
    #[error("a clipboard item holds a format twice")]
    Duplicate,
    #[error("a clipboard item holds more than {MAX_OFFERS} formats")]
    TooMany,
    #[error("the clipboard data is larger than {limit} bytes")]
    TooLarge { limit: usize },
    #[error("the clipboard text is not UTF-8")]
    NotText,
}

/// The bytes of one format: in hand, still to be made, or never to be.
enum Data {
    Ready(Arc<[u8]>),
    Promised(Renderer),
    Failed(ClipboardError),
}

/// The formats of one copy, in the order they are offered (best first).
#[derive(Default)]
pub struct Item {
    offers: Vec<(Format, Data)>,
    /// The bytes in hand: never more than [`MAX_ITEM_BYTES`].
    held: usize,
}

/// Makes the bytes of a promised format, once.
pub type Renderer = Box<dyn FnOnce(&RenderBudget) -> Result<Vec<u8>, String> + Send>;

impl Item {
    /// An item with no format.
    pub fn new() -> Item {
        Item::default()
    }

    /// An item of plain text alone.
    pub fn text(text: impl Into<String>) -> Result<Item, ItemError> {
        let mut item = Item::new();
        item.add(Format::Text, text.into().into_bytes())?;
        Ok(item)
    }

    /// Whether another format may be added.
    fn room_for(&self, format: &Format) -> Result<(), ItemError> {
        if self.offers.iter().any(|(held, _)| held == format) {
            return Err(ItemError::Duplicate);
        }
        if self.offers.len() >= MAX_OFFERS {
            return Err(ItemError::TooMany);
        }
        Ok(())
    }

    /// The most bytes one more format may be.
    fn room(&self) -> usize {
        MAX_OFFER_BYTES.min(MAX_ITEM_BYTES.saturating_sub(self.held))
    }

    /// Adds a format whose bytes are in hand.
    pub fn add(&mut self, format: Format, bytes: Vec<u8>) -> Result<(), ItemError> {
        self.room_for(&format)?;
        let limit = self.room();
        if bytes.len() > limit {
            return Err(ItemError::TooLarge { limit });
        }
        if format == Format::Text && std::str::from_utf8(&bytes).is_err() {
            return Err(ItemError::NotText);
        }
        self.held = self.held.saturating_add(bytes.len());
        self.offers.push((format, Data::Ready(bytes.into())));
        Ok(())
    }

    /// Adds a format that is made when it is asked for.
    pub fn promise(
        &mut self,
        format: Format,
        render: impl FnOnce(&RenderBudget) -> Result<Vec<u8>, String> + Send + 'static,
    ) -> Result<(), ItemError> {
        self.room_for(&format)?;
        self.offers.push((format, Data::Promised(Box::new(render))));
        Ok(())
    }

    /// The formats offered, in order.
    pub fn formats(&self) -> Vec<Format> {
        self.offers.iter().map(|(format, _)| format.clone()).collect()
    }

    /// Whether the item holds no format.
    pub fn is_empty(&self) -> bool {
        self.offers.is_empty()
    }

    /// Whether `format` is still to be made.
    pub(crate) fn is_promised(&self, format: &Format) -> bool {
        self.offers.iter().any(|(held, data)| held == format && matches!(data, Data::Promised(_)))
    }

    /// The bytes of `format`, made now if they were promised (once: what it made, or why it could not, is kept); `None` if the item does not offer it. A promise
    /// is not started once `deadline` has passed.
    pub fn fetch(&mut self, format: &Format, deadline: Instant) -> Result<Option<Arc<[u8]>>, ClipboardError> {
        let limit = self.room();
        let Some((_, data)) = self.offers.iter_mut().find(|(held, _)| held == format) else { return Ok(None) };
        match data {
            Data::Ready(bytes) => return Ok(Some(Arc::clone(bytes))),
            Data::Failed(why) => return Err(why.clone()),
            Data::Promised(_) if Instant::now() >= deadline => return Err(ClipboardError::Timeout),
            Data::Promised(_) => {}
        }
        // The promise is taken out to be run once. What is left in its place is what a second call hears if this one never ends well.
        let taken = std::mem::replace(data, Data::Failed(ClipboardError::Render("the renderer did not finish".to_owned())));
        let Data::Promised(render) = taken else { return Err(ClipboardError::Render("the renderer did not finish".to_owned())) };
        let budget = RenderBudget { max_bytes: limit, deadline };
        let made = match catch_unwind(AssertUnwindSafe(move || render(&budget))) {
            Ok(Ok(bytes)) if bytes.len() > limit => Err(ClipboardError::TooLarge { limit }),
            Ok(Ok(bytes)) if *format == Format::Text && std::str::from_utf8(&bytes).is_err() => Err(ClipboardError::NotText),
            Ok(Ok(bytes)) => Ok(Arc::<[u8]>::from(bytes)),
            Ok(Err(why)) => Err(ClipboardError::Render(why)),
            Err(_) => Err(ClipboardError::Render("the renderer panicked".to_owned())),
        };
        match &made {
            Ok(bytes) => {
                self.held = self.held.saturating_add(bytes.len());
                *data = Data::Ready(Arc::clone(bytes));
            }
            Err(why) => *data = Data::Failed(why.clone()),
        }
        made.map(Some)
    }
}

impl std::fmt::Debug for Item {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Item").field("formats", &self.formats()).finish()
    }
}
