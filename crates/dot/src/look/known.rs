//! Which attributes are read, which mean nothing once the drawing is placed, and which are counted.

use crate::graph::{Attributes, Graph};
use crate::notes::{Notes, class};

/// Attributes that steer the layout, the output or a device, or that a layout wrote as a result: they are passed over without a word.
const SILENT: [&str; 69] = [
    "rank",
    "rankdir",
    "ranksep",
    "nodesep",
    "newrank",
    "clusterrank",
    "compound",
    "concentrate",
    "constraint",
    "group",
    "minlen",
    "weight",
    "ordering",
    "remincross",
    "searchsize",
    "mclimit",
    "nslimit",
    "nslimit1",
    "samehead",
    "sametail",
    "headclip",
    "tailclip",
    "labelangle",
    "labeldistance",
    "labelfloat",
    "layout",
    "quantum",
    "showboxes",
    "fixedsize",
    "regular",
    "size",
    "ratio",
    "dpi",
    "resolution",
    "margin",
    "pad",
    "page",
    "pagedir",
    "center",
    "rotate",
    "landscape",
    "outputorder",
    "forcelabels",
    "charset",
    "comment",
    "class",
    "id",
    "bb",
    "lp",
    "lheight",
    "lwidth",
    "head_lp",
    "tail_lp",
    "xlp",
    "rects",
    "vertices",
    "xdotversion",
    "_background",
    "_draw_",
    "_ldraw_",
    "_hdraw_",
    "_tdraw_",
    "_hldraw_",
    "_tldraw_",
    // Read for every kind of object.
    "fontname",
    "fontsize",
    "fontcolor",
    "colorscheme",
    "label",
];

/// What a row reads beside those, for each kind of object.
const NODE: [&str; 10] = ["shape", "color", "fillcolor", "style", "width", "height", "penwidth", "pos", "labelloc", "peripheries"];
const EDGE: [&str; 10] = ["color", "style", "dir", "arrowhead", "arrowtail", "arrowsize", "penwidth", "pos", "headport", "tailport"];

/// What is read of the graph, and what it sets only for the frames of its clusters, which are counted whole.
const GRAPH: [&str; 9] = ["splines", "labelloc", "cluster", "color", "fillcolor", "pencolor", "penwidth", "style", "peripheries"];

/// What only a cluster's frame and its label have.
const CLUSTER: [&str; 2] = ["bgcolor", "labeljust"];

/// Files and programs a graph can name. Nothing a file names is opened, fetched or run.
const EXTERNAL: [&str; 5] = ["image", "shapefile", "fontpath", "imagepath", "fontnames"];

/// Labels beside an object's own, which are not drawn.
const OTHER_LABELS: [&str; 3] = ["headlabel", "taillabel", "xlabel"];

/// What an attribute is set on.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Object {
    Graph,
    Node,
    Edge,
}

/// Counts what is set on an object and has no place in the drawing, each name once. An attribute set to nothing has its default and is not counted.
pub(super) fn note_unread(attributes: &Attributes, object: Object, notes: &mut Notes) {
    let read: &[&str] = match object {
        Object::Graph => &GRAPH,
        Object::Node => &NODE,
        Object::Edge => &EDGE,
    };
    for (name, value) in attributes.iter() {
        if value.text.is_empty() || SILENT.contains(&name) || read.contains(&name) {
            continue;
        }
        if EXTERNAL.contains(&name) {
            notes.add(class::EXTERNAL_IGNORED, name);
        } else if OTHER_LABELS.contains(&name) && object != Object::Graph {
            notes.add(class::LABEL_DROPPED, name);
        } else {
            notes.add(class::ATTRIBUTE_UNSUPPORTED, name);
        }
    }
}

/// [`note_unread`] for the attributes the subgraphs of `graph` set themselves.
pub(super) fn note_subgraphs(graph: &Graph, notes: &mut Notes) {
    for name in graph.subgraph_attributes.iter().map(AsRef::as_ref) {
        if EXTERNAL.contains(&name) {
            notes.add(class::EXTERNAL_IGNORED, name);
        } else if ![SILENT.as_slice(), &GRAPH, &CLUSTER].iter().any(|list| list.contains(&name)) {
            notes.add(class::ATTRIBUTE_UNSUPPORTED, name);
        }
    }
}
