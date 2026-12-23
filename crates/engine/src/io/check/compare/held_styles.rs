//! The styles that a file holds beside the drawing's style sheets: each comes back as it was, or is one that the save leaves out on purpose.

use std::collections::HashSet;

use diacraft_doc::{Kept, KeptStyle, OdfParagraph, RawElement, RawNode, Shape};

use super::super::class::Class;
use super::super::meter::Stop;
use super::{Compare, ELEMENT_STEPS, cut};

/// The automatic styles that one part of the file names.
#[derive(Default)]
struct Named<'d> {
    /// By its shapes, paragraphs and runs: each style by its kind and name.
    by_shapes: HashSet<(&'static str, &'d str)>,
    /// By the markup kept as it was, whatever the kind.
    by_markup: HashSet<&'d str>,
}

/// What `content.xml` and `styles.xml` name.
#[derive(Default)]
struct NamedInFile<'d> {
    content: Named<'d>,
    styles: Named<'d>,
}

impl<'d> Named<'d> {
    /// Notes what a shape names, but for its text, and gives the elements it was read with.
    fn shape(&mut self, shape: &'d Shape) -> impl Iterator<Item = &'d RawElement> + use<'d> {
        let own = shape.ext.get().map(|ext| &ext.odf);
        self.by_shapes.extend(own.and_then(|odf| odf.style_name.as_deref()).map(|name| ("graphic", name)));
        self.by_shapes.extend(own.and_then(|odf| odf.kept.raw.get("draw:text-style-name")).map(|name| ("paragraph", name)));
        let foreign = shape.foreign.as_deref().and_then(|foreign| foreign.ext.get()).map(|ext| &ext.odf);
        let text = shape.text.as_deref().and_then(|text| text.ext.get()).map(|ext| &ext.odf.kept);
        [own.map(|odf| &odf.kept), foreign, text].into_iter().flatten().flat_map(elements)
    }

    /// Notes what a paragraph and its runs name, and gives the elements they were read with.
    fn paragraph(&mut self, paragraph: &'d OdfParagraph) -> impl Iterator<Item = &'d RawElement> + use<'d> {
        self.by_shapes.extend(paragraph.style.name.as_deref().map(|name| ("paragraph", name)));
        self.by_shapes.extend(paragraph.runs.iter().filter_map(|run| run.style.name.as_deref()).map(|name| ("text", name)));
        let lists = paragraph.levels.iter().flat_map(|level| [level.list.as_deref(), level.item.as_deref()]);
        let runs = paragraph.runs.iter().map(|run| run.element.as_deref());
        std::iter::once(paragraph.element.as_deref()).chain(lists).chain(runs).flatten()
    }
}

impl<'d> Compare<'d> {
    /// Compares the styles of the other families (paragraph, text, drawing page, list styles): the writer names an automatic one anew, and a common one keeps its name.
    pub(super) fn held_styles(&mut self, before: &[KeptStyle], after: &[KeptStyle]) -> Result<(), Stop> {
        self.step(before.len().saturating_mul(after.len()).saturating_mul(ELEMENT_STEPS))?;
        let mut named = None;
        for wanted in before.iter().filter(|s| !matches!(s.family.split_once(':'), Some(("auto" | "auto-styles", _)))) {
            let held = |found: &KeptStyle| found.family == wanted.family && found.name == wanted.name && found.element == wanted.element;
            if !after.iter().any(held) && !self.style_left_on_purpose(wanted)? && !self.is_of_the_shapes(wanted, &mut named)? {
                let (family, name) = (&wanted.family, &wanted.name);
                self.count(Class::StyleContent, 1, || {
                    format!("the style {:?} of the family {:?} is not in the file as it was", cut(name), cut(family))
                });
            }
        }
        Ok(())
    }

    /// Whether `style`, which the drawing holds whole since nothing named it or only markup kept as it was did, is in the file one that a shape, a paragraph or a run names and no kept markup
    /// does (words typed in a shape take the place of an empty paragraph that named it): a read of the file holds such a style with what names it, and the shapes are compared by what they show.
    fn is_of_the_shapes(&mut self, style: &KeptStyle, named: &mut Option<NamedInFile<'d>>) -> Result<bool, Stop> {
        let Some((container @ ("unused" | "unused-styles"), kind @ ("graphic" | "paragraph" | "text"))) = style.family.split_once(':') else {
            return Ok(false);
        };
        let named = match named {
            Some(named) => named,
            None => named.insert(self.named_in_the_file()?),
        };
        let part = if container == "unused" { &named.content } else { &named.styles };
        Ok(part.by_shapes.contains(&(kind, &*style.name)) && !part.by_markup.contains(&*style.name))
    }

    /// The styles that the file names: one walk through its shapes and what they were read with, each shape, run, element and attribute a step.
    fn named_in_the_file(&mut self) -> Result<NamedInFile<'d>, Stop> {
        let after = self.after;
        let mut named = NamedInFile::default();
        for page in &after.pages {
            // The shapes of a background page are a master page's.
            let part = if page.background { &mut named.styles } else { &mut named.content };
            let kept = page.ext.get().into_iter().flat_map(|ext| elements(&ext.odf.kept));
            self.note_markup(part, kept)?;
            for (shape, _) in page.shapes.walk() {
                self.step(1)?;
                let kept = part.shape(shape);
                self.note_markup(part, kept)?;
                let text = shape.text.as_deref().and_then(|text| text.ext.get());
                for paragraph in text.into_iter().flat_map(|ext| &ext.odf.paragraphs) {
                    self.step(paragraph.runs.len().saturating_add(1))?;
                    let kept = part.paragraph(paragraph);
                    self.note_markup(part, kept)?;
                }
            }
        }
        for style in after.ext.get().into_iter().flat_map(|ext| &ext.odf.styles) {
            let of_content = matches!(style.family.split_once(':'), Some(("auto" | "unused" | "repeat", _)));
            let part = if of_content { &mut named.content } else { &mut named.styles };
            self.note_markup(part, std::iter::once(&*style.element))?;
        }
        Ok(named)
    }

    /// Notes what the elements `kept`, and those in them, name.
    fn note_markup(&mut self, part: &mut Named<'d>, kept: impl Iterator<Item = &'d RawElement>) -> Result<(), Stop> {
        let mut stack: Vec<&'d RawElement> = kept.collect();
        while let Some(el) = stack.pop() {
            self.step(el.attrs.len().saturating_add(1))?;
            part.by_markup.extend(el.attrs.iter().filter(|(name, _)| name.ends_with("style-name")).map(|(_, value)| value));
            stack.extend(el.children.iter().filter_map(element_of));
        }
        Ok(())
    }
}

fn elements(kept: &Kept) -> impl Iterator<Item = &RawElement> {
    kept.kept.iter().filter_map(|placed| element_of(&placed.node))
}

fn element_of(node: &RawNode) -> Option<&RawElement> {
    match node {
        RawNode::Element(el) => Some(el),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/check/compare/held_styles/tests.rs"]
mod tests;
