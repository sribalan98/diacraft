//! The paragraphs of a shape's text as it is read: characters and placeholders gathered into lines, each with the `Paragraph` and `Tabs` rows in force at its first character.

use super::Line;
use super::Piece;
use super::Segment;

pub(super) struct Builder {
    pub(super) lines: Vec<Line>,
    pub(super) segments: Vec<Segment>,
    /// The rows in force at the paragraph's first character.
    pub(super) rows: Option<(u32, u32)>,
}

impl Builder {
    pub(super) fn push(&mut self, cp: u32, rows: (u32, u32), piece: Piece) {
        self.rows.get_or_insert(rows);
        self.segments.push(Segment { cp, piece });
    }

    /// Characters: a line feed ends a paragraph, `\r\n` and `\r` read as one.
    pub(super) fn chars(&mut self, chars: &str, cp: u32, rows: (u32, u32)) {
        let text = chars.replace("\r\n", "\n").replace('\r', "\n");
        for (n, piece) in text.split('\n').enumerate() {
            if n > 0 {
                self.end(rows);
            }
            if !piece.is_empty() {
                self.push(cp, rows, Piece::Text(piece.to_owned()));
            }
        }
    }

    fn end(&mut self, rows: (u32, u32)) {
        let (pp, tp) = self.rows.take().unwrap_or(rows);
        self.lines.push(Line { pp, tp, segments: std::mem::take(&mut self.segments) });
    }

    pub(super) fn finish(mut self, rows: (u32, u32)) -> Vec<Line> {
        self.end(rows);
        self.lines
    }
}
