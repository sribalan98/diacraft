//! The blocks of Help Markdown, line by line.
//!
//! One pass over the lines of a body: each line starts a block of the kind it looks like, the block takes the lines that belong to it, and the next line starts
//! the next block, so the work is linear in the bytes. What breaks a rule is reported with its line and read as plainly as it can be, so that a topic always reads
//! (the checker refuses it, the program shows it).

mod build;
mod parser;

use std::collections::HashSet;

use crate::Problem;
use crate::md::Doc;

use build::Build;

use parser::Parser;
pub(crate) use parser::plain;

/// The piece of a text that one line gives: its line and its words.
type Piece = (usize, String);

/// Reads the body of a topic, whose first line is line `first_line` of the file.
pub(crate) fn parse_body(body: &str, first_line: usize, problems: &mut Vec<Problem>) -> Doc {
    let lines: Vec<(usize, &str)> = body.lines().enumerate().map(|(i, l)| (first_line + i, l)).collect();
    let mut parser = Parser { lines, pos: 0, blocks: Vec::new(), anchors: HashSet::new(), cut_short: false, problems };
    parser.run();
    Doc { blocks: parser.blocks, cut_short: parser.cut_short }
}
