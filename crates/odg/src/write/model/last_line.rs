//! Whether the file a text was read from has a line after the text's last line break: an empty paragraph, which another program draws.

use diacraft_doc::Text;

use super::runs_model::{ModelPara, characters_stamp};

/// Whether the last paragraph of the text, `paras`, is one that the file has: the text has as many paragraphs as the file, and the last two have the characters of the file's last two. A text
/// that an edit gave as many paragraphs has others before its last line break, and the line after that one is no line of the file.
pub(crate) fn is_the_files(text: &Text, paras: &[ModelPara<'_>], steps: &mut u64) -> bool {
    let Some(held) = text.ext.get().map(|held| &held.odf.paragraphs).filter(|held| held.len() == paras.len()) else { return false };
    held.iter().zip(paras).rev().take(2).all(|(held, para)| {
        *steps = steps.saturating_add(1).saturating_add(para.chars.len() as u64 / 64).saturating_add(held.runs.len() as u64);
        held.characters == Some(characters_stamp(para, held.runs.iter().map(|run| (run.from, run.to))))
    })
}
