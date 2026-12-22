//! Parts that the two formats write alike: the document's settings, its header and footer, and its drawing window.
//! They are kept as the model keeps another program's markup, less everything that names a file or is not listed here.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{RawAttrs, RawElement, RawNode};
use diacraft_sheetxml::price::{RAW_NODE_BYTES, arc_str, children_bytes, raw_attr_bytes};

use crate::error::Error;
use crate::ns::Scope;
use crate::reader::Reader;
use crate::report::{ELEMENT_UNKNOWN, PART_LEFT_OUT};
use crate::values::{text_of, whole};

const SNAP_ANGLES: Carried = Carried { name: "SnapAngles", attributes: &[], children: &[leaf("SnapAngle")] };

const SETTINGS: Carried = Carried {
    name: "DocumentSettings",
    attributes: &["TopPage", "DefaultTextStyle", "DefaultLineStyle", "DefaultFillStyle", "DefaultGuideStyle"],
    children: &[
        leaf("GlueSettings"),
        leaf("SnapSettings"),
        leaf("SnapExtensions"),
        SNAP_ANGLES,
        leaf("DynamicGridEnabled"),
        leaf("ProtectStyles"),
        leaf("ProtectShapes"),
        leaf("ProtectMasters"),
        leaf("ProtectBkgnds"),
    ],
};

/// The children of the settings that hold, or name, a file of toolbars or menus.
const TOOLBARS: [&str; 3] = ["AttachedToolbars", "CustomMenusFile", "CustomToolbarsFile"];

const HEADER_FOOTER: Carried = Carried {
    name: "HeaderFooter",
    attributes: &["HeaderFooterColor"],
    children: &[
        Carried { name: "HeaderMargin", attributes: &["Unit"], children: &[] },
        Carried { name: "FooterMargin", attributes: &["Unit"], children: &[] },
        leaf("HeaderLeft"),
        leaf("HeaderCenter"),
        leaf("HeaderRight"),
        leaf("FooterLeft"),
        leaf("FooterCenter"),
        leaf("FooterRight"),
        Carried {
            name: "HeaderFooterFont",
            attributes: &[
                "Height",
                "Width",
                "Escapement",
                "Orientation",
                "Weight",
                "Italic",
                "Underline",
                "StrikeOut",
                "CharSet",
                "OutPrecision",
                "ClipPrecision",
                "Quality",
                "PitchAndFamily",
                "FaceName",
            ],
            children: &[],
        },
    ],
};

/// The drawing window: no attribute that names a file, a stencil or a window of another kind.
const WINDOW: Carried = Carried {
    name: "Window",
    attributes: &[
        "ID",
        "WindowType",
        "WindowState",
        "WindowLeft",
        "WindowTop",
        "WindowWidth",
        "WindowHeight",
        "ContainerType",
        "Page",
        "ViewScale",
        "ViewCenterX",
        "ViewCenterY",
    ],
    children: &[
        leaf("ShowRulers"),
        leaf("ShowGrid"),
        leaf("ShowPageBreaks"),
        leaf("ShowGuides"),
        leaf("ShowConnectionPoints"),
        leaf("GlueSettings"),
        leaf("SnapSettings"),
        leaf("SnapExtensions"),
        SNAP_ANGLES,
        leaf("DynamicGridEnabled"),
        leaf("TabSplitterPos"),
    ],
};

/// An element that is carried: the attributes it keeps, and the elements in it.
struct Carried {
    name: &'static str,
    attributes: &'static [&'static str],
    children: &'static [Carried],
}

/// The numbers the carried parts name things by.
pub(crate) struct Named<'a> {
    pub pages: &'a HashSet<u32>,
}

impl Reader<'_> {
    /// The document's settings, with its toolbars counted and left out.
    pub(crate) fn settings(&mut self, el: &El, sc: &Scope, named: &Named<'_>) -> Result<RawElement, Error> {
        self.carry(el, sc, &SETTINGS, named)
    }

    pub(crate) fn header_footer(&mut self, el: &El, sc: &Scope, named: &Named<'_>) -> Result<RawElement, Error> {
        self.carry(el, sc, &HEADER_FOOTER, named)
    }

    /// The windows part with the one window that shows the drawing, or `None` when there is none. A path it names is dropped unread.
    pub(crate) fn windows(&mut self, el: &El, sc: &Scope, named: &Named<'_>) -> Result<Option<RawElement>, Error> {
        for child in el.elements() {
            let Some(inside) = self.ours(sc, child, WINDOW.name)? else { continue };
            if !matches!(child.attr("WindowType"), Some("Drawing" | "1")) {
                continue;
            }
            let window = self.carry(child, &inside, &WINDOW, named)?;
            return Ok(Some(RawElement { name: Arc::from("Windows"), attrs: RawAttrs::new(), children: vec![RawNode::Element(window)] }));
        }
        Ok(None)
    }

    /// The model's copy of `el`, which is `what`: the attributes and the elements it lists, and the text of those that hold no element.
    fn carry(&mut self, el: &El, sc: &Scope, what: &Carried, named: &Named<'_>) -> Result<RawElement, Error> {
        self.sheets.take_items(1)?;
        self.sheets.take_bytes(arc_str(what.name.len()).saturating_add(children_bytes(el.children.len().min(what.children.len().max(1)))))?;
        let mut attrs = RawAttrs::new();
        for (at, name) in what.attributes.iter().enumerate() {
            if let Some(value) = el.attr(name)
                && self.names_something(name, value, named)
            {
                self.sheets.take_bytes(raw_attr_bytes(at, name.len(), value.len()))?;
                attrs.push(name, value);
            }
        }
        let mut children: Vec<RawNode> = Vec::new();
        let mut seen: HashSet<&str> = HashSet::new();
        for child in el.elements() {
            let Some((inside, _)) = self.known(sc, child)? else { continue };
            let local = child.local();
            let Some(inner) = what.children.iter().find(|inner| inner.name == local) else {
                let class = if TOOLBARS.contains(&local) { PART_LEFT_OUT } else { ELEMENT_UNKNOWN };
                self.notes.note(class, local);
                continue;
            };
            // Each of these stands once, but for the angles.
            if !seen.insert(inner.name) && inner.name != "SnapAngle" {
                continue;
            }
            self.sheets.take_bytes(RAW_NODE_BYTES as u64)?;
            children.push(RawNode::Element(self.carry(child, &inside, inner, named)?));
        }
        if what.children.is_empty() && el.children.iter().any(|node| matches!(node, Node::Text(_) | Node::CData(_))) {
            let text = self.cut_value(text_of(el), what.name);
            self.sheets.take_bytes(arc_str(text.len()))?;
            children.push(RawNode::Text(Arc::from(text.as_ref())));
        }
        Ok(RawElement { name: Arc::from(what.name), attrs, children })
    }

    /// Whether an attribute that names a page or a style by its number names one the drawing has. Any other attribute names nothing.
    fn names_something(&self, name: &str, value: &str, named: &Named<'_>) -> bool {
        match name {
            "TopPage" | "Page" => whole(value).is_some_and(|id| named.pages.contains(&id)),
            "DefaultTextStyle" | "DefaultLineStyle" | "DefaultFillStyle" | "DefaultGuideStyle" => {
                whole(value).is_some_and(|id| self.styles.contains(&id))
            }
            _ => true,
        }
    }
}

/// An element that holds only text.
const fn leaf(name: &'static str) -> Carried {
    Carried { name, attributes: &[], children: &[] }
}
