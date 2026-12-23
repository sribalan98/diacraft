//! The automatic styles held whole: those that nothing the model has writes again.

use std::collections::{HashMap, HashSet};

use diacraft_container::xml::El;

use super::StyleSet;
use crate::error::OdgError;
use crate::read::styling::styles::{Family, File};
use crate::read::values::names::{Names, Ns};
use crate::read::{Reader, kept};

/// What the walk of [`StyleSet::hold_unused`] keeps from one container of automatic styles to the next in a part.
#[derive(Default)]
struct Walk<'t> {
    /// The pairs of family and name met (the names borrowed from the tree, none copied): the first of each is the style a reference finds.
    seen: HashSet<(Family, &'t str)>,
    /// How many repeats of each pair were met.
    repeated: HashMap<(Family, &'t str), usize>,
}

impl StyleSet {
    /// **Holds whole the automatic styles of the part `root` that nothing names, and those that kept markup names** (a writer would drop an automatic style that
    /// nothing names, which the source holds, and the content check counts it; a style that markup kept as it was names is written for no shape, or as the shape that names it too is by then).
    /// Run once the part's shapes, paragraphs and runs are read, since a style no reference found is the one to hold:
    /// each style of the graphic, paragraph and text families of the part's `office:automatic-styles` whose `named` flag no reference set, and each that repeats a name its container holds (a
    /// reference finds the first of a name and never the others). The part's tree is walked once more, each style a step; a style is held whole and charged before it is copied
    /// ([`crate::read::kept::odfdoc::DocData::keep_unused`]), and **replaces the remainder it was given when it was read** (the style is held once), but for a style that a shape, a paragraph
    /// or a run names besides, whose remainder goes with that. A style with no name was held when it was read.
    /// `only` is the one container a flat drawing reads (its first); `None` reads every `office:automatic-styles` the root holds, as the reader of a package does.
    pub(crate) fn hold_unused<'t>(
        &mut self,
        r: &mut Reader,
        names: &mut Names<'t>,
        root: &'t El,
        file: File,
        only: Option<&El>,
    ) -> Result<(), OdgError> {
        // The same walk the reader made: the places of what it read are the places of this walk.
        let mut walk = Walk::default();
        for container in root.elements() {
            let mark = names.enter(container);
            if names.is(container, Ns::Office, "automatic-styles") && only.is_none_or(|first| std::ptr::eq(first, container)) {
                r.saw_element();
                // The declarations down to this container are the model's own, a style's own are local, as when the container was read.
                let held = names.hold();
                let done = self.hold_unused_in(r, names, container, file, &mut walk);
                if held {
                    names.release();
                }
                if let Err(error) = done {
                    names.leave(mark);
                    return Err(error);
                }
            }
            names.leave(mark);
        }
        r.kept_styles.clear();
        Ok(())
    }

    /// The styles of one `office:automatic-styles` that [`StyleSet::hold_unused`] holds.
    fn hold_unused_in<'t>(
        &mut self,
        r: &mut Reader,
        names: &mut Names<'t>,
        container: &'t El,
        file: File,
        walk: &mut Walk<'t>,
    ) -> Result<(), OdgError> {
        for child in container.elements() {
            r.saw_element();
            let mark = names.enter(child);
            let attrs = names.attrs(child);
            let family = if names.is(child, Ns::Style, "style") { attrs.peek(Ns::Style, "family").and_then(Family::of) } else { None };
            let name = attrs.peek(Ns::Style, "name").unwrap_or_default();
            let (Some(family), false) = (family, name.is_empty()) else {
                names.leave(mark);
                continue;
            };
            let kind = match family {
                Family::Graphic => "graphic",
                Family::Paragraph => "paragraph",
                Family::Text => "text",
            };
            let outcome = if walk.seen.insert((family, name)) {
                // The first of its name: the one a reference finds, unused when none did.
                let map = if file == File::Styles { &self.auto_styles } else { &self.auto_content };
                match map.get(&(family, name.to_owned())).and_then(|&at| self.list.get(at)).map(|style| (style.named.get(), style.remainder_at)) {
                    Some((named, remainder)) => {
                        let (by_part, by_masters) = r.kept_styles.names(family, name);
                        let pieces =
                            kept::odfdoc::StylePieces { names, file, kind, name, el: child, replace: remainder.filter(|_| !named), repeat: false };
                        self.hold_whole(r, pieces, (by_part || !named && !by_masters, by_masters))
                    }
                    None => Ok(()),
                }
            } else {
                // A repeat of a name: found by no reference, and held as one under the name it has.
                let taken = walk.repeated.entry((family, name)).or_insert(0);
                let replace = self
                    .repeats
                    .get(&(file, family, name.to_owned()))
                    .and_then(|list| list.get(*taken))
                    .and_then(|&at| self.list.get(at))
                    .and_then(|s| s.remainder_at);
                *taken = taken.saturating_add(1);
                self.doc.keep_unused(r, kept::odfdoc::StylePieces { names, file, kind, name, el: child, replace, repeat: true })
            };
            names.leave(mark);
            outcome?;
        }
        Ok(())
    }

    /// Holds one style whole as a style of its part, of the master pages' part (which a flat drawing has in the one container), of both or of none. The first takes the place of the remainder.
    fn hold_whole(&mut self, r: &mut Reader, pieces: kept::odfdoc::StylePieces<'_, '_>, (part, masters): (bool, bool)) -> Result<(), OdgError> {
        if part {
            self.doc.keep_unused(r, pieces)?;
        }
        if masters {
            self.doc.keep_unused(r, kept::odfdoc::StylePieces { file: File::Styles, replace: pieces.replace.filter(|_| !part), ..pieces })?;
        }
        Ok(())
    }
}
