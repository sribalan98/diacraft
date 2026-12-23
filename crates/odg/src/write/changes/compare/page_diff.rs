//! What one page changed.

use crate::index::PageSource;
use crate::read::values::units::LenUnit;
use crate::write::changes::compare::FaceEdit;
use crate::write::changes::compare::GlueEdit;
use crate::write::changes::compare::Renumber;
use crate::write::changes::compare::ShapeDiff;
use crate::write::elements::shapes::NewShape;
use crate::write::styling::stylemap::PageEdit;
use crate::write::{changes::compare::Level, elements, splice};
use diacraft_doc::Connect;
use std::collections::{HashMap, HashSet};

/// What one page changed.
#[derive(Debug)]
pub(crate) struct PageDiff {
    /// The page's place in the model.
    pub page_at: usize,
    /// The place of the page's entry in the index the caller holds, and so in the file as it was read; `None` for a page the model added, whose
    /// element the save makes: its `source` is then a place after those of the file's pages, which no scan holds.
    pub held_at: Option<usize>,
    pub source: PageSource,
    /// The page's height in inches (the flip) and the unit of its width.
    pub height: f64,
    /// The page's width in inches.
    pub width: f64,
    /// The height the page had in the file, which differs from `height` when the page was resized: a shape that keeps its `PinY` then keeps its
    /// distance from the bottom, and its `svg:y` is written anew.
    pub height_was: f64,
    pub unit: LenUnit,
    /// The page's size, margins or orientation edited: what is written into its layout.
    pub size: Option<PageEdit>,
    /// How many shape elements the page holds in the file.
    pub elements: u32,
    pub shapes: Vec<ShapeDiff>,
    /// The ordinals of the baseline's modelled shapes that the model no longer has, in order.
    pub deleted: Vec<u32>,
    pub levels: Vec<Level>,
    /// The ends of connectors of the file whose glue the model changed, sorted by connector and end: an end taken off its shape, glued to another one or glued anew.
    pub glue: Vec<GlueEdit>,
    /// Each shape of the model as it is, by `ID` and the ordinal of its element.
    pub survivors: Vec<(u32, u32)>,
    /// The shapes the model has put on the page that the file lacks, in the model's order, each with the shape it follows.
    pub new: Vec<NewShape>,
    /// The connections of the new shapes: a new connector's two ends.
    pub new_connects: Vec<Connect>,
    /// The groups of the page that are one-dimensional shapes, by `ID`, on a page that has connections: a connection from one is said by its entry in DiaCraft's document file and by no element.
    pub line_groups: HashSet<u32>,
    /// The layers of the page, which a new shape is written on (R8 `draw:layer`).
    pub layers: elements::layers::PageLayers,
    /// The ends of connectors of the file whose glue ids are written again for the flips of what they are glued to.
    pub renumber: Vec<Renumber>,
    /// The groups of the file that this save changed something under (a member's pose, a member taken away, the group's own) and whose frame, as the model has it, is not
    /// the box of their members: the file holds such a group as its members and the reader gives the box, so each is told in a note ([`crate::SaveNote::GroupFrameNotKept`]).
    /// Their `ID`s, in the order the page holds them. (A new group is judged where it is written.)
    pub unkept: Vec<u32>,
    /// The frames of the groups of the page whose frame is not the box of their members and that the file keeps (`groups::kept_frames`): a package in the
    /// group's entry, a new group of a flat drawing on its own style. Their frame is read back as the session has it, so the save says nothing of it. By the group's `ID`; found for a page that has a
    /// group to tell in a note or a new group, none for the others.
    pub kept_frames: HashMap<u32, elements::groups::KeptFrame>,
    /// The connectors glued to a group (to the group itself, and not to a member) as `(group, connector)`, sorted and with no pair twice: found for a page that has a
    /// group to tell in a note, none for the others.
    pub glued_to_groups: Vec<(u32, u32)>,
    /// The flips on the page, x and y, of each shape that an end the save glues anew or a new connector is glued to and that has a flip, by `ID`: its standard glue points may be numbered another
    /// way round (`write::shapes::glue_id`).
    pub target_flips: HashMap<u32, (bool, bool)>,
    /// For a page of the file with a layer set of its own (a `draw:layer-set` of its `draw:page` or master page), the layers of that set whose `Visible`, `Print` or `Lock` the
    /// model changed, with their new flags: written on the set's `draw:layer` elements as the document's set has them written (`layers::reflagged`).
    pub layer_flags: Vec<elements::layers::NewLayer>,
    /// The page's comments as a save writes them, when they are not what the file's annotations read as (`comments.rs`).
    pub comments: Option<splice::shapes::comments::CommentEdit>,
    /// The new shapes the page's comments are on, by `ID`: they keep their `ID`s in the file, as a shape another names does.
    pub tied: Vec<u32>,
    /// The groups of the file whose own figure the save writes again, writes anew or takes out (`groups::Face`), in the order the page holds them.
    pub faces: Vec<FaceEdit>,
    /// The shapes of the file that this save gives their `ID`s, by `ID`: those a formula of a new shape names, the targets of the new connections, and those the
    /// writing before this one found the file would number otherwise than the model does ([`crate::write::splice::shapes::named`]). A shape of the file that holds its number already is in the set all the same: its style is left as it is.
    pub stamped: HashSet<u32>,
    /// The groups among [`PageDiff::stamped`]: their numbers ride in DiaCraft's document file, and not on a style.
    pub stamped_groups: Vec<u32>,
    /// The page's tree as the model has it, when the save moves a shape of the file into or out of a group, or puts a new shape into a group of the file: the lists the
    /// elements are put into (`regroup.rs`). `None` for every other page, whose elements keep their lists.
    pub regroup: Option<splice::shapes::regroup::Tree>,
}

impl PageDiff {
    /// The connections of the new shapes that an element of the file says: those of the new connectors, and none of a group that is a one-dimensional shape ([`PageDiff::line_groups`]).
    pub(in crate::write) fn connects_of_elements(&self) -> impl Iterator<Item = &Connect> {
        self.new_connects.iter().filter(|c| !self.line_groups.contains(&c.from_sheet))
    }

    /// How much taller the page is than the file had it, inches (negative for a shorter one): the distance from the top a shape of the file keeps is as it was, and its
    /// y, up from the bottom, is `grew_by` more.
    pub(crate) fn grew_by(&self) -> f64 {
        self.height - self.height_was
    }

    /// Whether the page changed at all.
    pub(crate) fn any(&self) -> bool {
        !self.shapes.is_empty()
            || !self.deleted.is_empty()
            || !self.levels.is_empty()
            || !self.glue.is_empty()
            || self.size.is_some()
            || !self.new.is_empty()
            || !self.layer_flags.is_empty()
            || self.comments.is_some()
            || !self.faces.is_empty()
            || self.regroup.is_some()
    }
}
