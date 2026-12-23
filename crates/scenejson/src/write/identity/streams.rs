//! The series of every shape, each going on where it was left: two shapes of one number, as instances of a master repeat the numbers of its members, take one after the other.

use std::collections::{HashMap, HashSet};

use diacraft_doc::splitmix64;

use super::Stream;

/// The letters of an id, as the source editor makes them.
const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_-";
const ID_LETTERS: usize = 21;

/// The series of every shape, each going on where it was left: two shapes of one number, as instances of a master repeat the numbers of its members, take one after the other.
pub(super) struct Streams(pub(super) HashMap<Stream, u64>);
impl Streams {
    pub(super) fn draw(&mut self, stream: Stream) -> u64 {
        let at = self.0.entry(stream).or_insert_with(|| splitmix64(stream.0));
        let drawn = splitmix64(*at);
        *at = at.wrapping_add(1);
        drawn
    }
    fn id(&mut self, stream: Stream) -> String {
        let mut id = String::with_capacity(ID_LETTERS);
        while id.len() < ID_LETTERS {
            let mut bits = self.draw(stream);
            for _ in 0..10 {
                let letter = LETTERS.get((bits & 63) as usize).copied().unwrap_or(b'A');
                if id.len() < ID_LETTERS {
                    id.push(char::from(letter));
                }
                bits >>= 6;
            }
        }
        id
    }
    /// The next id of the series that is not among `taken`, which then holds it.
    pub(super) fn new_id(&mut self, stream: Stream, taken: &mut HashSet<String>) -> String {
        loop {
            let id = self.id(stream);
            if taken.insert(id.clone()) {
                return id;
            }
        }
    }
}
