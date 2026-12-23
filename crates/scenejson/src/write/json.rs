//! The JSON of a written scene: its envelope, its elements and its pictures.
mod bound;
mod bounded;
mod clipboard_of;
mod cropped;
mod elements;
mod file_of;
mod files;
mod held;
mod num;
mod out;
mod pictures;
mod point;
mod round;
mod said;
pub use file_of::SOURCE;
pub(super) use files::Files;
pub(super) use out::Written;

use std::io;

use super::{Scene, WriteError, grouped};
use diacraft_color::Rgba;

use bound::Bound;
use bounded::Bounded;
use clipboard_of::ClipboardOf;
use cropped::Cropped;
use elements::Elements;
use file_of::FileOf;
use held::Held;
use num::Num;
use out::Out;
use pictures::Pictures;
use point::Point;
use round::Round;
use said::Said;

struct File {
    id: String,
    mime: &'static str,
    url: String,
}
/// What stopped the writer. A bounded text gives two reasons, and the records of a scene none of their own.
fn stopped(error: &serde_json::Error, most: usize) -> WriteError {
    if error.io_error_kind() == Some(io::ErrorKind::OutOfMemory) {
        return WriteError::memory();
    }
    WriteError::large(format!("its text is longer than {} bytes", grouped(most)))
}

/// The text of a file of `scene`, keys in the source editor's order and two spaces to a level.
pub(super) fn file(scene: &Scene, paper: Rgba) -> Result<Vec<u8>, WriteError> {
    let mut out = Bounded { text: Vec::new(), most: scene.most };
    serde_json::to_writer_pretty(&mut out, &FileOf(scene, paper)).map_err(|error| stopped(&error, scene.most))?;
    Ok(out.text)
}
/// The clipboard text of `scene`, on one line.
pub(super) fn clipboard(scene: &Scene) -> Result<Vec<u8>, WriteError> {
    let mut out = Bounded { text: Vec::new(), most: scene.most };
    serde_json::to_writer(&mut out, &ClipboardOf(scene)).map_err(|error| stopped(&error, scene.most))?;
    Ok(out.text)
}
