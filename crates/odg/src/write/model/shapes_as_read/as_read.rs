//! What a shape the `.odg` reader made held, as the model writer reads it: the element it came from, its automatic style, layer, units, the frame, outline and other values the file wrote, and whether its outline stamp still holds.

use crate::read::HeldValue as Value;

use crate::read::values::units::LenUnit;

use crate::write::markup::lengths::unit_of_suffix;

use crate::write::model::shapes_as_read::NotRead;

use crate::write::model::shapes_as_read::ObjectKind;

use crate::write::model::shapes_as_read::attr_ns;

use crate::write::model::shapes_as_read::local;

use crate::write::splice::has_bad_char;

use diacraft_doc::{Held, HeldGroup, RawAttrs, RawNode, Shape};

/// What a shape the `.odg` reader made held, as the model writer reads it: the element it came from, its automatic style, layer, units and the frame, outline and other values the file wrote.
#[derive(Clone, Debug, Default)]
pub(crate) struct AsRead {
    /// The object the element is, when it is the element of a callout, a dimension line or a 3-D scene.
    pub object: Option<ObjectKind>,
    /// The turn and the flips the reader gave the shape.
    pub pose: ReadPose,
    /// The element is a text frame that holds more than its text box (an image map, a contour: the bullet on flips, item 6): a flip of it is DiaCraft's data and the element is written again.
    pub more_than_text: bool,
    /// The local name of the element the shape was read from.
    pub element: String,
    /// The attributes beside its frame that give a plain shape's outline (`draw:kind`, the angles), as written.
    pub outline: Vec<(String, String)>,
    /// The element is a plain shape's own, whose outline the element gives; false for an element the model has no outline stamp for.
    pub plain: bool,
    /// The stamp of the `Geometry` sections is the one the reader set (a plain shape's outline is as it was read; always true for the rest).
    pub outline_holds: bool,
    /// The element held a bare `text:p`.
    pub bare_text: bool,
    /// The automatic style the shape named.
    pub style: Option<String>,
    /// The `draw:layer` the file wrote, when it wrote one.
    pub layer: Option<String>,
    /// The unit each length attribute was written in where no cell spells it.
    pub units: Vec<(String, String)>,
    /// The frame of a 2-D shape as written, when its element had a transform.
    pub frame2d: Option<Vec<(String, String)>>,
    /// The ends of a segment as written (and its transform).
    pub frame1d: Option<Vec<(String, String)>>,
    /// A circle's or an ellipse's centre form.
    pub centre: Option<Vec<(String, String)>>,
    /// A rectangle's corner radii.
    pub corner: Vec<(String, String)>,
    /// A polygon's or polyline's `svg:viewBox`.
    pub view_box: Option<String>,
    /// **The outline attributes of a polygon or polyline the reader could not read** (a view box with no width or height, or none, or one that is no four numbers; points that
    /// are no points): it left them in the shape's kept attributes and gave the shape the rectangle of its frame for an outline. Those that the kept attributes hold, among `svg:viewBox` and
    /// `draw:points`, are the file's and are written back as they were (`kept_tag`), while the `Geometry` sections are the stand-in the reader made. Empty for an outline the reader read.
    pub unread_outline: Vec<&'static str>,
    /// A path's `svg:d` and `svg:viewBox`, while the rows are as they were read.
    pub path: Option<Vec<(String, String)>>,
    /// A connector's route (`svg:d`, `svg:viewBox`, `draw:line-skew`), while the rows are as they were read; and whether the file held one at all.
    pub route: Option<Vec<(String, String)>>,
    pub route_held: bool,
    /// A connector's `draw:type` as written (`Some(None)`: the file wrote none), when the shape is a connector.
    pub conn_type: Option<Option<String>>,
}

/// The turn (radians) and the flips the reader gave an object when it read its file: what the element's own kept markup (a callout's point, a scene's transform, a dimension line's order of
/// points) is measured against.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ReadPose {
    pub angle: f64,
    pub flips: (bool, bool),
    /// The size of its frame (inches), which a scene's terms for its turn were fitted to.
    pub size: (f64, f64),
}

impl AsRead {
    /// Whether the shape is a callout or a 3-D scene, whose turn is DiaCraft's data and whose frame is written upright or as a box (items 5 and 6 of the bullet on objects written again).
    pub(crate) fn turns_in_data(&self) -> bool {
        matches!(self.object, Some(ObjectKind::Caption | ObjectKind::Scene))
    }

    /// What `shape` held when it was read, or why it is not written as it was: it is no shape an `.odg` reader made ([`NotRead::NoElement`]), or **it holds a name or a value the writer
    /// does not write** ([`NotRead::Refused`], with how many): an attribute name that is no qualified name of ODF's namespaces under the prefixes the writer has, or a value with a
    /// character XML 1.0 does not allow. Such a shape is written as a new shape, and the save says how many attributes it held that were not written.
    pub(crate) fn of(shape: &Shape) -> Result<AsRead, NotRead> {
        let odf = &shape.ext.get().ok_or(NotRead::NoElement)?.odf;
        let mut out = AsRead { style: odf.style_name.as_ref().map(|s| s.to_string()), units: pairs(&odf.units), ..AsRead::default() };
        let mut found = false;
        for h in odf.held.iter().filter(|h| h.group == HeldGroup::Geometry && h.attrs.is_empty()) {
            let Some(el) = h.kept.iter().find_map(|p| if let RawNode::Element(e) = &p.node { Some(e) } else { None }) else { continue };
            out.element = local(&el.name).to_owned();
            out.object = ObjectKind::of(&out.element);
            out.more_than_text = out.element == "frame" && more_than_text(shape);
            out.outline = pairs(&el.attrs);
            out.bare_text = el.children.iter().any(|c| matches!(c, RawNode::Element(e) if local(&e.name) == "p"));
            out.plain = h.stamp.is_some();
            out.outline_holds = !out.plain || h.stamp == Value::PlainOutline.stamp(&shape.sheet);
            found = true;
            break;
        }
        if !found || !crate::write::markup::kept::is_ncname(&out.element) {
            return Err(NotRead::NoElement);
        }
        if matches!(out.element.as_str(), "polygon" | "polyline") {
            out.unread_outline = ["svg:viewBox", "draw:points"].into_iter().filter(|name| odf.kept.raw.get(name).is_some()).collect();
        }
        for h in &odf.held {
            out.take(h, shape);
        }
        out.validated()
    }

    /// What a **group** of the model held when it was read, as far as the model writer writes it back: the automatic graphic style it named, and nothing else (a `draw:g` has
    /// no frame, outline or layer of its own). `Ok(None)` for a group that names no style, or names the empty one, which is a new group with none. **The record is checked as a shape's is**
    /// ([`AsRead::validated`]): a style name with a character XML 1.0 does not allow is `Err`, so that the group's own style, which the markup writes, is refused where the shape's is, and the
    /// document file and the markup tell a styled group by this one answer ([`super::super::super::elements::groups::names_a_style`]).
    pub(crate) fn of_group(shape: &Shape) -> Result<Option<AsRead>, NotRead> {
        let name = shape.ext.get().and_then(|data| data.odf.style_name.as_deref()).filter(|name| !name.is_empty());
        let Some(name) = name else { return Ok(None) };
        AsRead { style: Some(name.to_owned()), ..AsRead::default() }.validated().map(Some)
    }

    /// The record itself, when every name and value that is written from it is one the writer writes, else `Err` with how many are not: **the one check of what a shape's or a group's record
    /// holds**, so that the two ways of making a record cannot differ in it. A name is a qualified name under a prefix the writer has, a value holds no character XML 1.0 does not allow, and a unit
    /// is one of the six.
    fn validated(self) -> Result<AsRead, NotRead> {
        let out = self;
        let bad_pair = |(k, v): &(String, String)| attr_ns(k).is_none() || has_bad_char(v);
        let lists =
            [&out.outline, &out.corner].into_iter().chain([&out.frame2d, &out.frame1d, &out.centre, &out.path, &out.route].into_iter().flatten());
        let mut bad: usize = lists.map(|l| l.iter().filter(|p| bad_pair(p)).count()).sum();
        bad += out.units.iter().filter(|(k, v)| attr_ns(k).is_none() || unit_of_suffix(v).is_none()).count();
        let texts = [out.style.as_deref(), out.layer.as_deref(), out.view_box.as_deref(), out.conn_type.as_ref().and_then(|t| t.as_deref())];
        bad += texts.into_iter().flatten().filter(|t| has_bad_char(t)).count();
        if bad > 0 {
            return Err(NotRead::Refused(bad));
        }
        Ok(out)
    }

    /// Sorts one held value of the shape into its field.
    fn take(&mut self, h: &Held, shape: &Shape) {
        let get = |name: &str| h.attrs.get(name).map(str::to_owned);
        match h.group {
            HeldGroup::Frame => {
                if h.attrs.get("FlipX").is_some() {
                    // The turn and the flips the reader gave an object, as numbers.
                    let angle = get("Angle").and_then(|a| a.parse::<f64>().ok()).filter(|a| a.is_finite()).unwrap_or(0.0);
                    let size = |name: &str| get(name).and_then(|a| a.parse::<f64>().ok()).filter(|a| a.is_finite()).unwrap_or(0.0);
                    self.pose = ReadPose {
                        angle,
                        flips: (get("FlipX").as_deref() == Some("1"), get("FlipY").as_deref() == Some("1")),
                        size: (size("Width"), size("Height")),
                    };
                } else if let Some(layer) = get("draw:layer") {
                    self.layer = Some(layer);
                } else if h.attrs.get("svg:x1").is_some() {
                    self.frame1d = Some(pairs(&h.attrs));
                } else if h.attrs.get("svg:cx").is_some() {
                    self.centre = Some(pairs(&h.attrs));
                } else if !h.attrs.is_empty() {
                    self.frame2d = Some(pairs(&h.attrs));
                }
            }
            HeldGroup::Geometry => {
                if h.attrs.is_empty() {
                    // The element, the enhanced geometry (a stamp alone, written by the custom shape's own code) and a connector's type that the file did not write.
                    if self.element == "connector" && h.stamp.is_none() && h.kept.is_empty() {
                        self.conn_type = Some(None);
                    }
                } else if h.attrs.get("svg:d").is_some() {
                    if self.element == "connector" {
                        self.route_held = true;
                        if !crate::write::is_stale_path(h, &shape.sheet) {
                            self.route = Some(pairs(&h.attrs));
                        }
                    } else if !crate::write::is_stale_path(h, &shape.sheet) {
                        self.path = Some(pairs(&h.attrs));
                    }
                } else if h.attrs.get("draw:line-skew").is_some() && self.element == "connector" {
                    self.route_held = true;
                    if !crate::write::is_stale_path(h, &shape.sheet) {
                        self.route = Some(pairs(&h.attrs));
                    }
                } else if h.attrs.get("svg:viewBox").is_some() && h.attrs.iter().count() == 1 {
                    self.view_box = get("svg:viewBox");
                } else if self.element == "connector" && h.attrs.get("draw:type").is_some() && h.attrs.iter().count() == 1 {
                    self.conn_type = Some(get("draw:type"));
                } else if ["draw:corner-radius", "svg:rx", "svg:ry"].iter().any(|k| h.attrs.get(k).is_some()) {
                    self.corner = pairs(&h.attrs);
                }
            }
            _ => {}
        }
    }

    /// The unit the held `units` give the attribute `attr`.
    pub(super) fn held_unit(&self, attr: &str) -> Option<LenUnit> {
        self.units.iter().find(|(k, _)| k == attr).and_then(|(_, v)| unit_of_suffix(v))
    }
}

/// Whether the text frame `shape` was read from holds more than its text box, or its text box more than paragraphs: what a custom shape written in its place would not hold.
pub(super) fn more_than_text(shape: &Shape) -> bool {
    let beside = |node: &RawNode| matches!(node, RawNode::Element(e) if !matches!(local(&e.name), "event-listeners" | "glue-point" | "title" | "desc" | "text-box"));
    shape.ext.get().is_some_and(|data| data.odf.kept.kept.iter().any(|placed| beside(&placed.node)))
        || shape.text.as_ref().and_then(|text| text.ext.get()).is_some_and(|held| !held.odf.kept.kept.is_empty())
}

fn pairs(attrs: &RawAttrs) -> Vec<(String, String)> {
    attrs.iter().map(|(k, v)| (k.to_owned(), v.to_owned())).collect()
}
