//! The definitions of a drawing that the file read back does not hold, and which of them a save into the opened file may take out.

use std::collections::HashSet;

use diacraft_doc::{DefFamily, Definition, RawElement, RawNode, ShapeList};

use super::super::class::Class;
use super::super::meter::Stop;
use super::{Compare, cut};

/// The prefix of the names DiaCraft gives the definitions it writes.
const OWN_NAME: &str = "DiaCraft_20_";

impl<'d> Compare<'d> {
    /// Whether the writer may take this definition out of the file by its own rule: one of DiaCraft's own, in a save into the opened file.
    pub(super) fn may_be_upkeep(&self, definition: &Definition) -> bool {
        self.splice.is_some() && definition.name.starts_with(OWN_NAME)
    }

    /// Counts a definition of the drawing that is not in the file as it was, in the class of its family.
    pub(super) fn lost_definition(&mut self, wanted: &Definition) {
        let class = match wanted.family {
            DefFamily::Marker => Class::LineEnds,
            DefFamily::Gradient => Class::Gradients,
            DefFamily::FillImage => Class::Pictures,
            DefFamily::Opacity | DefFamily::Hatch | DefFamily::StrokeDash => Class::StyleContent,
        };
        let (family, name) = (wanted.family, &wanted.name);
        self.count(class, 1, || format!("the definition {family:?} {:?} is not in the file as it was", cut(name)));
    }

    /// Counts those of `gone`, definitions of DiaCraft's own that the file does not hold, that something of the file still names. The writer takes out the others:
    /// nothing draws them.
    pub(super) fn lost_upkept(&mut self, gone: &[&Definition]) -> Result<(), Stop> {
        if gone.is_empty() {
            return Ok(());
        }
        let named = self.names_still_held()?;
        for wanted in gone.iter().filter(|definition| named.contains(&*definition.name)) {
            self.lost_definition(wanted);
        }
        Ok(())
    }

    /// The names of DiaCraft's own that the file read back still holds: in the values its shapes and style sheets hold beside their cells, in the styles it keeps
    /// and in the drawing-page styles of its pages. A step for each shape, each style and each attribute.
    fn names_still_held(&mut self) -> Result<HashSet<&'d str>, Stop> {
        let after = self.after;
        let mut names = HashSet::new();
        for style in after.ext.get().into_iter().flat_map(|data| &data.odf.styles) {
            self.element_names(&style.element, &mut names)?;
        }
        for style in after.styles.iter() {
            self.step(1)?;
            let Some(data) = style.ext.get() else { continue };
            for attrs in data.odf.held.iter().map(|held| &held.attrs).chain([&data.odf.unmapped]) {
                self.step(attrs.len())?;
                names.extend(attrs.iter().map(|(_, value)| value).filter(|value| value.starts_with(OWN_NAME)));
            }
        }
        for page in after.pages.iter() {
            if let Some(element) = page.ext.get().and_then(|data| data.odf.drawing_page_style.as_deref()) {
                self.element_names(element, &mut names)?;
            }
            self.shape_names(&page.shapes, &mut names)?;
        }
        for master in after.masters.iter() {
            self.shape_names(&master.shapes, &mut names)?;
        }
        Ok(names)
    }

    /// Adds to `names` the names of DiaCraft's own that the shapes of `list` and of their groups hold.
    fn shape_names(&mut self, list: &'d ShapeList, names: &mut HashSet<&'d str>) -> Result<(), Stop> {
        for (shape, _) in list.walk() {
            self.step(1)?;
            let Some(data) = shape.ext.get() else { continue };
            for held in &data.odf.held {
                self.step(held.attrs.len())?;
                names.extend(held.attrs.iter().map(|(_, value)| value).filter(|value| value.starts_with(OWN_NAME)));
            }
        }
        Ok(())
    }

    /// Adds to `names` the names of DiaCraft's own that an element or a child of it has as a value.
    fn element_names(&mut self, element: &'d RawElement, names: &mut HashSet<&'d str>) -> Result<(), Stop> {
        let mut left = vec![element];
        while let Some(element) = left.pop() {
            self.step(element.attrs.len().saturating_add(1))?;
            names.extend(element.attrs.iter().map(|(_, value)| value).filter(|value| value.starts_with(OWN_NAME)));
            left.extend(element.children.iter().filter_map(|node| match node {
                RawNode::Element(child) => Some(child),
                _ => None,
            }));
        }
        Ok(())
    }
}
