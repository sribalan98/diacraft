//! The phases of a text's comparison.

use std::sync::Arc;

use diacraft_doc::{ExtData, Kept, OdfListLevel, OdfText, RawElement, RawNode, Text, count_read_here};

use super::super::class::Class;
use super::super::kept;
use super::super::meter::Stop;
use super::stretches::split;
use super::{Compare, cut, shows_picture, sized_in_text, text_bytes};

/// The nodes of a text held where they stand, each with the cost of comparing it.
type ElementCosts<'a> = Vec<(&'a RawNode, usize)>;

impl Compare<'_> {
    /// The characters are copied once for each side to be told paragraph by paragraph: a step for each sixty-four bytes, charged before they are.
    pub(super) fn text_paragraphs(&mut self, before: &Text, after: Option<&Text>) -> Result<(), Stop> {
        self.step(text_bytes(before).saturating_add(after.map_or(0, text_bytes)) >> 6)?;
        let mut differing = 0usize;
        let mut first: Option<usize> = None;
        let wanted = split(before);
        let found = after.map(split).unwrap_or_default();
        for (at, paragraph) in wanted.iter().enumerate() {
            if found.get(at).map(|p| &p.characters) != Some(&paragraph.characters) {
                differing += 1;
                first.get_or_insert(at);
            }
        }
        self.count(Class::Text, u64::try_from(differing).unwrap_or(u64::MAX), || {
            let at = first.unwrap_or(0);
            let of = |list: &[super::stretches::Paragraph]| list.get(at).map(|p| cut(&p.characters));
            format!("the paragraph {at} {:?} is {:?} in the file", of(&wanted), of(&found))
        });
        Ok(())
    }

    /// What a text keeps beside its characters: the attributes of the element that held it and what stood there among its paragraphs, and what a newer `.diacraft` said of it. Each is asked for
    /// in the file's text, and, of a text box written as a custom shape, in `moved` too: what the file's shape holds of the box ([`kept::box_on_the_shape`]).
    pub(super) fn beside_the_characters(&mut self, before: &ExtData<OdfText>, after: Option<&ExtData<OdfText>>, moved: Option<&Kept>) {
        let none = Kept::default();
        let text = after.map_or(&none, |found| &found.odf.kept);
        let joined = moved.map(|moved| kept::joined(text, moved));
        let same = self.kept_kept(&before.native, after.map_or(&none, |found| &found.native))
            && self.kept_kept(&before.odf.kept, joined.as_ref().unwrap_or(text));
        if !same {
            self.count(Class::KeptData, 1, || "what the text kept beside its characters".to_owned());
        }
    }

    /// **What a text holds whole where it stands** (a mark, a drawing object anchored as a character): each of the drawing's is in the file's text, in order. One that is not is
    /// told as a picture when it shows one (a frame of a `draw:image`), and as kept data otherwise. Charged before the walk: a step for each part of both texts.
    pub(super) fn text_elements(&mut self, before: &Text, after: Option<&Text>) -> Result<(), Stop> {
        self.step(before.parts.len().saturating_add(after.map_or(0, |t| t.parts.len())))?;
        let (wanted_list, found) = self.text_element_costs(before, after)?;
        self.match_text_elements(wanted_list, found)
    }

    /// Each node with what a comparison of it walks (its nodes, attributes and bytes, [`super::node_cost`]), found once: a walk of each tree, charged as the walk of the text's parts is.
    fn text_element_costs<'a>(&mut self, before: &'a Text, after: Option<&'a Text>) -> Result<(ElementCosts<'a>, ElementCosts<'a>), Stop> {
        let found = after.map(sized_in_text).unwrap_or_default();
        let wanted_list = sized_in_text(before);
        let walked = found.iter().chain(wanted_list.iter()).map(|(_, cost)| *cost).fold(0usize, usize::saturating_add);
        self.step(walked)?;
        Ok((wanted_list, found))
    }

    /// The file's are looked through from the one after the last found, and **each comparison is charged by the smaller of the two trees before it is made** (a comparison of two trees walks
    /// them to where they differ, at most the smaller): a text of many large ones that are not there stops the walk, in words, rather than scan without end.
    fn match_text_elements(&mut self, wanted_list: ElementCosts<'_>, found: ElementCosts<'_>) -> Result<(), Stop> {
        let mut next = 0usize;
        for (wanted, cost) in wanted_list {
            let mut at = next;
            let mut hit = None;
            while let Some((have, have_cost)) = found.get(at) {
                self.step(cost.min(*have_cost).max(1))?;
                if **have == *wanted {
                    hit = Some(at);
                    break;
                }
                at += 1;
            }
            match hit {
                Some(at) => next = at.saturating_add(1),
                None => {
                    let class = if shows_picture(wanted) { Class::Pictures } else { Class::KeptData };
                    self.count(class, 1, || {
                        "an element the text held where it stands (a mark, or an object anchored as a character) is not in the file's text".to_owned()
                    });
                }
            }
        }
        Ok(())
    }
}

/// Whether the lists round a paragraph are not the drawing's in the file: another number of them, or one whose element lacks what the drawing's holds beside its paragraphs. (How many paragraphs stood
/// between two such children is the text's own to say.)
pub(super) fn levels_differ(wanted: &[OdfListLevel], found: &[OdfListLevel]) -> bool {
    fn beside(shell: Option<&Arc<RawElement>>) -> impl Iterator<Item = &RawNode> {
        shell.into_iter().flat_map(|shell| shell.children.iter()).filter(|node| count_read_here(node).is_none())
    }
    let lost =
        |wanted: Option<&Arc<RawElement>>, found: Option<&Arc<RawElement>>| beside(wanted).next().is_some() && !beside(wanted).eq(beside(found));
    wanted.len() != found.len()
        || wanted.iter().zip(found).any(|(w, f)| lost(w.list.as_ref(), f.list.as_ref()) || lost(w.item.as_ref(), f.item.as_ref()))
}
