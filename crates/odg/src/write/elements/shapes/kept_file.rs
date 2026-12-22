//! What a new shape keeps of the markup of the file it was read from.

use std::collections::HashMap;

use crate::write::markup::emit::Pfx;
use crate::write::markup::kept::Need;
use crate::write::markup::scan::ScanPage;
use crate::write::model::shapes_as_read::AsRead;
use crate::write::splice::shapes::glue::ModelPoints;
use crate::write::{markup::kept, markup::scan, model, splice};

use super::{
    Editor, KeptMarkup, Kind, NewShape, WriteError, goes_before_text, local_of, place_in_custom, refuse, rows_are_own, with_paired_ids,
    written_attributes,
};

/// What the kept markup of one new shape carries from phase to phase.
struct KeptFile<'a, 'e, 'w> {
    ed: &'a mut Editor<'e, 'w>,
    n: &'a NewShape,
    kept: &'a diacraft_doc::Kept,
    kind: Kind,
    frame: bool,
    page: &'a ScanPage,
    pfx: &'a Pfx,
    read: Option<&'a AsRead>,
    as_read: bool,
    out: KeptMarkup,
    held_first: Option<usize>,
    has_geometry: bool,
    read_mirrors: (bool, bool),
    after_content: bool,
    written_from_rows: bool,
    lists_rows: Option<bool>,
    nodes: Vec<(&'a diacraft_doc::RawNode, u32)>,
    points: Option<ModelPoints>,
}

impl<'a, 'e, 'w> KeptFile<'a, 'e, 'w> {
    fn count(&mut self) -> Result<(), WriteError> {
        let kept = self.kept;
        self.ed.work.charge_steps(kept.raw.len().saturating_add(kept.kept.len()).saturating_add(1))?;
        Ok(())
    }

    /// The attributes the shape kept, with the `xml:id` a `draw:id` that stands alone needs beside it (see [`with_paired_ids`]); a `draw:id` that is no name is said in the note. The
    /// declarations the reader kept beside the attributes whose prefix an element above the shape declared: each binds its prefix, for the attributes of this shape, to the
    /// namespace the attribute was read in. A declaration XML Namespaces does not allow binds nothing.
    fn attributes(&mut self) -> Result<(), WriteError> {
        let kept = self.kept;
        let written = written_attributes(self.kind);
        let mut size = 0usize;
        let locals: HashMap<&str, &str> = kept
            .raw
            .iter()
            .filter_map(|(name, value)| kept::declared_by(name).filter(|prefix| kept::declaration_ok(prefix, value)).map(|prefix| (prefix, value)))
            .collect();
        let (held, no_id) = with_paired_ids(&kept.raw, self.ed.legacy)?;
        self.out.left_attrs = self.out.left_attrs.saturating_add(no_id);
        for (name, value) in held {
            // A shape read from a file keeps its own `draw:text-style-name`; a new shape names the paragraph style the writer makes it.
            let own_text_style = self.as_read && name == "draw:text-style-name";
            // The ids a shape of the file held are written as the file had them: the model path never copies a shape, and the id of a shape no connector names is no
            // less its own than one that is named.
            let own_id = matches!(name, "xml:id" | "draw:id");
            if (written.contains(&name) && !own_text_style && !own_id) || name == "draw:z-index" || name.starts_with("xmlns") {
                continue;
            }
            if !kept::is_qname(name) || splice::has_bad_char(value) {
                return refuse(splice::WORDS_XML_CHAR);
            }
            if self.ed.carry_attribute(self.kind, (name, value), &locals, (self.page, self.pfx), (&mut self.out, &mut size))? {
                continue;
            }
            let escaped = usize::try_from(splice::escaped_len(value, b'"')).unwrap_or(usize::MAX);
            size = size.saturating_add(name.len()).saturating_add(escaped).saturating_add(4);
            if size > super::MOST_KEPT_PER_SHAPE {
                return refuse(super::WORDS_KEPT_BIG);
            }
            let uri = match name.split_once(':') {
                // A name with no prefix is in no namespace, wherever it is written.
                None => None,
                Some((prefix, _)) => match self.ed.need(self.page, prefix, self.pfx, (true, locals.get(prefix).copied())) {
                    Need::Bound(uri) => Some(uri),
                    Need::Declare(uri) => {
                        if !self.out.declare.iter().any(|(p, _)| p == prefix) {
                            self.out.declare.push((prefix.to_owned(), uri.clone()));
                        }
                        Some(uri)
                    }
                    Need::Unknown => {
                        self.out.left_attrs = self.out.left_attrs.saturating_add(1);
                        continue;
                    }
                },
            };
            self.out.attrs.push((name.to_owned(), value.to_owned(), uri));
        }
        Ok(())
    }

    /// A group's children are its members' and its own glue points (`draw:glue-point`, in ODF's drawing namespace where it is written), which go before the members by the standard's
    /// content of `draw:g`: a connector glued to one names it, and the reader makes its row of it again. What else a group keeps has no place in it
    /// here, and is said.
    fn group_children(&mut self) -> Result<bool, WriteError> {
        if self.kind != Kind::Group {
            return Ok(false);
        }
        let kept = self.kept;
        let mut points: Vec<&'a diacraft_doc::RawNode> = Vec::new();
        for placed in kept.kept.iter() {
            match &placed.node {
                diacraft_doc::RawNode::Element(e) if local_of(&e.name) == "glue-point" && self.name_uri(e).as_deref() == Some(scan::DRAW_URI) => {
                    points.push(&placed.node);
                }
                diacraft_doc::RawNode::Text(t) if t.trim().is_empty() => {}
                _ => self.out.left_elements = self.out.left_elements.saturating_add(1),
            }
        }
        if !model::bounded(points.iter().copied(), super::MOST_KEPT_PER_SHAPE) {
            return Err(WriteError::Unsupported(super::WORDS_KEPT_BIG));
        }
        for node in points {
            let diacraft_doc::RawNode::Element(el) = node else { continue };
            match self.ed.kept_element(el, self.page, self.pfx)? {
                Some((text, _)) => self.out.body.push_str(&text),
                None => self.out.left_elements = self.out.left_elements.saturating_add(1),
            }
        }
        Ok(true)
    }

    fn name_uri(&self, el: &diacraft_doc::RawElement) -> Option<String> {
        let prefix = el.name.split_once(':').map_or("", |(p, _)| p);
        if let Some(uri) = kept::own_binding(&el.attrs, prefix) {
            return Some(uri.to_owned());
        }
        match self.ed.need(self.page, prefix, self.pfx, (false, None)) {
            Need::Bound(uri) | Need::Declare(uri) => Some(uri),
            Need::Unknown => None,
        }
    }

    /// A custom shape's geometry element is the one in ODF's drawing namespace, by the namespace its prefix stands for where it is written. The outline of a shape the file's element
    /// still says is made again from the rows when the element cannot be written (a prefix nothing binds, markup XML cannot hold, or more than a shape may keep): the file's own markup
    /// of it is not written, and the save says so.
    fn geometry(&mut self) -> Result<(), WriteError> {
        let kind = self.kind;
        let (page, pfx) = (self.page, self.pfx);
        let is_geometry = |ed: &Editor<'_, '_>, e: &diacraft_doc::RawElement| {
            kind == Kind::Custom && local_of(&e.name) == "enhanced-geometry" && ed.name_uri(e, page, pfx).as_deref() == Some(scan::DRAW_URI)
        };
        let held_geometry =
            if kind == Kind::Custom { crate::write::styling::held::enhanced_geometry(&self.n.shape, |e| is_geometry(self.ed, e)) } else { None };
        self.has_geometry = held_geometry.is_some();
        self.read_mirrors = held_geometry.map_or((false, false), splice::shapes::mirrors::mirrors_of);
        if let Some(el) = held_geometry
            && model::bounded_element(el, super::MOST_KEPT_PER_SHAPE)
        {
            self.held_first = self.ed.held_geometry_markup(el, (self.n, self.read.and_then(|r| r.style.as_deref())), page, pfx, &mut self.out)?;
        }
        if held_geometry.is_some() && self.out.geometry.is_none() {
            self.out.left_elements = self.out.left_elements.saturating_add(1);
        }
        Ok(())
    }

    /// **A custom shape written from its rows that lists them as its own glue points keeps no `draw:glue-point` element of its file**: a rectangle or an ellipse that was
    /// flipped is written as a custom shape, whose geometry lists every row; an element beside the list is a point more, with an id the list already holds. A drawn line that writes its
    /// rows as glue points of its own keeps none either (`drawn_line_glue`). The children are the elements, but the geometry element (written in another form: the one held, or one made
    /// from the rows), each with the namespaces it needs.
    fn outline_and_nodes(&mut self) -> Result<(), WriteError> {
        let kept = self.kept;
        let kind = self.kind;
        // Worked out when the first such element is met, and once: a shape with none pays nothing.
        // A frame puts its title, listeners and glue points after its content; a custom shape written for a frame puts them where a custom shape does.
        self.after_content = self.frame && kind != Kind::Custom;
        self.written_from_rows = kind == Kind::Custom && self.out.geometry.is_none();
        for placed in kept.kept.iter() {
            match &placed.node {
                diacraft_doc::RawNode::Element(e)
                    if kind == Kind::Custom && local_of(&e.name) == "enhanced-geometry" && self.name_uri(e).as_deref() == Some(scan::DRAW_URI) => {}
                diacraft_doc::RawNode::Element(_) => self.nodes.push((&placed.node, placed.after)),
                diacraft_doc::RawNode::Text(t) if t.trim().is_empty() => {}
                // A text, a comment or an instruction a shape kept beside its elements has no place in the element written: said.
                _ => self.out.left_elements = self.out.left_elements.saturating_add(1),
            }
        }
        if !model::bounded(self.nodes.iter().map(|(node, _)| *node), super::MOST_KEPT_PER_SHAPE) {
            return Err(WriteError::Unsupported(super::WORDS_KEPT_BIG));
        }
        Ok(())
    }

    /// **The glue points of the rows the session changed**: the elements the file had stand for rows that are as they were read, and the rows it added have none.
    fn model_points(&mut self) -> Result<(), WriteError> {
        self.points = self.ed.model_points(self.n, self.kind, self.read, self.held_first, self.read_mirrors, self.pfx)?;
        Ok(())
    }

    /// The children kept whole, in place, and the glue points the rows added written with them.
    fn children(&mut self) -> Result<(), WriteError> {
        let nodes = std::mem::take(&mut self.nodes);
        let (kind, frame) = (self.kind, self.frame);
        for (node, stood_after) in nodes {
            let diacraft_doc::RawNode::Element(el) = node else { continue };
            let own = frame && self.ed.is_the_frames_picture(self.n, el, self.page, self.pfx)?;
            let linked = self.ed.link_out_of_the_package(el, self.page, self.pfx)?;
            let el = linked.as_ref().unwrap_or(el);
            match self.ed.kept_element_declaring(el, self.page, self.pfx)? {
                Some((text, uri, declared)) => {
                    if own && uri.as_deref() == Some(scan::DRAW_URI) {
                        self.out.image = true;
                    }
                    // An element of a row that was taken away or edited is taken out; the row is given its own, below.
                    let is_point = uri.as_deref() == Some(scan::DRAW_URI) && local_of(&el.name) == "glue-point";
                    let stale = is_point
                        && (*self.lists_rows.get_or_insert_with(|| {
                            (self.written_from_rows && rows_are_own(&self.n.shape.sheet, None))
                                || (kind == Kind::Line && super::drawn_line_glue(self.n).is_some())
                        }) || self.points.as_ref().is_some_and(|p| !p.keeps(&el.attrs)));
                    if stale {
                        continue;
                    }
                    if goes_before_text(uri.as_deref(), local_of(&el.name)) {
                        if self.after_content {
                            self.out.after.push_str(&text);
                        } else {
                            self.out.before.push_str(&text);
                        }
                        continue;
                    }
                    if place_in_custom(kind, &mut self.out, (el, stood_after), (&text, uri.as_deref(), &declared)) {
                        continue;
                    }
                    self.ed.note_replacement(&mut self.out, frame && kind == Kind::Picture && stood_after > 0, self.n, el, self.page, self.pfx)?;
                    // A picture frame writes its own picture between the children that stood before the one it showed and those that stood after it.
                    if frame && kind == Kind::Picture && stood_after > 0 {
                        self.out.behind.push_str(&text);
                        continue;
                    }
                    self.out.body.push_str(&text);
                }
                None => self.out.left_elements = self.out.left_elements.saturating_add(1),
            }
        }
        if let Some(points) = &self.points {
            self.out.before.push_str(&points.made);
        }
        Ok(())
    }
}

/// [`Editor::kept_markup`] without the alt text: what the shape keeps of the markup of the file it was read from.
pub(super) fn kept_markup_of_file(
    ed: &mut Editor<'_, '_>,
    n: &NewShape,
    (kind, frame): (Kind, bool),
    page: &ScanPage,
    pfx: &Pfx,
    read: Option<&AsRead>,
) -> Result<KeptMarkup, WriteError> {
    let as_read = read.is_some();
    let mut out = KeptMarkup::default();
    // A save into the file writes none of what a new shape kept of its file but for an object, which is written as its own element again.
    if !ed.work.model_path && !(kind == Kind::Object || (kind == Kind::Plain && read.is_some())) {
        return Ok(out);
    }
    if kind == Kind::Picture {
        ed.kept_in_image(n, page, pfx, &mut out)?;
    }
    let Some(data) = n.shape.ext.get() else { return Ok(out) };
    let kept = &data.odf.kept;
    if kept.raw.is_empty() && kept.kept.is_empty() {
        return Ok(out);
    }
    let mut state = KeptFile {
        ed,
        n,
        kept,
        kind,
        frame,
        page,
        pfx,
        read,
        as_read,
        out,
        held_first: None,
        has_geometry: false,
        read_mirrors: (false, false),
        after_content: false,
        written_from_rows: false,
        lists_rows: None,
        nodes: Vec::new(),
        points: None,
    };
    // Counted before anything is made: each attribute and child is a step (and the `xml:id` that may go beside a `draw:id`).
    state.count()?;
    state.attributes()?;
    if state.group_children()? {
        return Ok(state.out);
    }
    state.geometry()?;
    state.outline_and_nodes()?;
    state.model_points()?;
    state.children()?;
    Ok(state.out)
}
