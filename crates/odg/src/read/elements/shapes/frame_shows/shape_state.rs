//! The state of a shape being read: the head's values and the fields the later phases fill in.

use std::rc::Rc;
use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{Kept, Row, Shape, Sheet};

use super::super::super::alt;
use super::super::super::connectors;
use super::super::super::extrude;
use super::super::super::text;
use super::super::{Bounds, Built, Cx, Kindof, MemberPositions, PageCx, Scope, ShapeStyle, Transform, turned};
use super::{FaceWords, FrameShows, Units};
use crate::ext::docfile::Binding;
use crate::read::values::names::{Attrs, Names};

/// The state of a shape being read, its phases in order.
pub(super) struct ShapeRead<'a, 'c, 's, 't> {
    pub(super) names: &'a mut Names<'t>,
    pub(super) cx: &'a mut Cx<'c>,
    pub(super) el: &'t El,
    pub(super) kind: Kindof,
    pub(super) pcx: &'a mut PageCx,
    pub(super) sc: &'a mut Scope<'s, 't>,
    pub(super) ordinal: u32,
    pub(super) id: u32,
    pub(super) copy: bool,
    pub(super) bound: Binding,
    pub(super) shows: Option<FrameShows<'t>>,
    pub(super) object: Option<&'static str>,
    pub(super) frame_label: Option<&'static str>,
    pub(super) attrs: Attrs<'t>,
    pub(super) shape: Shape,
    pub(super) odf_kept: Kept,
    pub(super) style_name: Option<Arc<str>>,
    pub(super) z: Option<i64>,
    pub(super) graphic: Option<usize>,
    pub(super) style: Rc<ShapeStyle>,
    pub(super) sheet: Sheet,
    pub(super) work: Work<'t>,
}

/// What the phases after the head fill in.
pub(super) struct Work<'t> {
    pub(super) transform: Option<Transform>,
    pub(super) ends: [Option<connectors::Glue>; 2],
    pub(super) one_d: bool,
    pub(super) line: Option<connectors::Line>,
    pub(super) sheared: bool,
    pub(super) w: f64,
    pub(super) h: f64,
    pub(super) bounds: Bounds,
    pub(super) corners: Option<Box<turned::Corners>>,
    pub(super) members: Vec<Built>,
    pub(super) group_words: Option<FaceWords>,
    pub(super) u: Units,
    pub(super) extra_glue: Vec<Arc<Row>>,
    pub(super) standard_glue: bool,
    pub(super) has_connector_path: bool,
    pub(super) boxed: connectors::Boxed,
    pub(super) text_turn: Option<f64>,
    pub(super) place: connectors::Place,
    pub(super) shown_image: Option<&'t El>,
    pub(super) text_paragraphs: Vec<text::ParaOdf>,
    pub(super) bare_text: bool,
    pub(super) alt: alt::Alt<'t>,
    pub(super) carries_tier2: bool,
    pub(super) positions: Option<Box<MemberPositions>>,
    pub(super) frame_formulas: Vec<(diacraft_doc::CellName, diacraft_doc::Cell)>,
    pub(super) entry_markers: Vec<(u32, Arc<Shape>)>,
    pub(super) own_markers: Vec<Arc<Shape>>,
    pub(super) stale: Vec<crate::ext::fingerprint::Key>,
    pub(super) stale_link: Option<crate::index::MasterLink>,
    pub(super) natives: Option<crate::ext::tier3::Natives>,
    pub(super) carried: turned::Carried,
    pub(super) geometry_carried: bool,
    pub(super) gradient_carried: bool,
    pub(super) extruded: Option<extrude::Judged>,
}

/// The defaults of the fields the phases after the head fill in.
pub(super) fn new_work<'t>() -> Work<'t> {
    Work {
        transform: None,
        ends: [None, None],
        one_d: false,
        line: None,
        sheared: false,
        w: 0.0,
        h: 0.0,
        bounds: Bounds { x0: 0.0, x1: 0.0, y0: 0.0, y1: 0.0 },
        corners: None,
        members: Vec::new(),
        group_words: None,
        u: Units { width: None, height: None },
        extra_glue: Vec::new(),
        standard_glue: true,
        has_connector_path: false,
        boxed: connectors::Boxed::Frame,
        text_turn: None,
        place: connectors::Place { angle: 0.0, flip: (false, false), boxed: connectors::Boxed::Frame },
        shown_image: None,
        text_paragraphs: Vec::new(),
        bare_text: false,
        alt: alt::Alt::default(),
        carries_tier2: false,
        positions: None,
        frame_formulas: Vec::new(),
        entry_markers: Vec::new(),
        own_markers: Vec::new(),
        stale: Vec::new(),
        stale_link: None,
        natives: None,
        carried: turned::Carried::default(),
        geometry_carried: false,
        gradient_carried: false,
        extruded: None,
    }
}
