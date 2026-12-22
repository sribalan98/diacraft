//! The checked parameters of `swimlane.create`.

use serde_json::Value;

use crate::Session;
use crate::cmd::optional_text;
use crate::cmd::params::{optional_number, units_per_inch};
use crate::draw;
use crate::draw::container::Dir;
use crate::draw::container::swimlane::{DEFAULT_THICKNESS_INCHES, MAX_NEW};
use crate::draw::container::swimlane_style::FlowchartStyle;
use crate::error::{Result, bad};
use crate::stencil::swimlane::{LANE_LABEL, PHASE_LABEL};

/// What `swimlane.create` is asked for, checked.
pub(super) struct CreateParams<'a> {
    pub(super) page: u32,
    pub(super) dir: Dir,
    pub(super) labels: Vec<&'a str>,
    pub(super) lanes: usize,
    pub(super) phases: usize,
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) length: f64,
    pub(super) thickness: f64,
    pub(super) k: f64,
    pub(super) thick: Vec<f64>,
    pub(super) margin: Option<f64>,
    pub(super) phase_band: Option<f64>,
    pub(super) lane_label: &'a str,
    pub(super) phase_label: &'a str,
    pub(super) style: Option<&'static FlowchartStyle>,
    pub(super) above: u32,
    pub(super) follow: bool,
}

/// Reads and checks the parameters of `swimlane.create`.
pub(super) fn params_of<'a>(s: &Session, p: &'a Value, cmd: &str) -> Result<CreateParams<'a>> {
    let page = super::page_of(s, p, &[], cmd)?;
    let dir = match optional_text(p, "orientation", cmd)? {
        None => Dir::Down,
        Some(word) => super::dir_of(word, cmd)?,
    };
    let labels = super::text_list(p, "labels", cmd)?;
    let thicknesses = super::number_list(p, "thicknesses", cmd)?;
    // With no `lanes`, as many lanes as titles, else as thicknesses, else three.
    let given = labels.len().max(thicknesses.len());
    let lanes = super::whole_in(p, "lanes", cmd, if given > 0 { given } else { 3 }, MAX_NEW)?;
    let phases = super::whole_in(p, "phases", cmd, 0, MAX_NEW)?;
    if lanes == 0 {
        return Err(bad(cmd, format!("`lanes` must be from 1 to {MAX_NEW}")));
    }
    if labels.len() > lanes {
        return Err(bad(cmd, format!("`labels` holds {} titles, more than the {lanes} lanes", labels.len())));
    }
    if thicknesses.len() > lanes {
        return Err(bad(cmd, format!("`thicknesses` holds {} thicknesses, more than the {lanes} lanes", thicknesses.len())));
    }
    let (setup, k) = {
        let doc = s.document_or(cmd)?;
        (draw::read_setup(doc, page).map_err(|e| e.into_engine(cmd))?, units_per_inch(doc, page))
    };
    let x = optional_number(p, "x", cmd)?.unwrap_or(0.5);
    let y = optional_number(p, "y", cmd)?.unwrap_or(setup.height - 0.5);
    let room = match dir {
        Dir::Down => setup.width,
        Dir::Across => setup.height,
    };
    let length = optional_number(p, "length", cmd)?.unwrap_or((room - 1.0).max(4.0));
    let thickness = optional_number(p, "thickness", cmd)?.unwrap_or(DEFAULT_THICKNESS_INCHES);
    let margin = optional_number(p, "margin", cmd)?;
    let phase_band = optional_number(p, "phase_band", cmd)?;
    let lane_label = optional_text(p, "label", cmd)?.unwrap_or(LANE_LABEL);
    let phase_label = optional_text(p, "phase_label", cmd)?.unwrap_or(PHASE_LABEL);
    let style = super::optional_style(p, cmd)?;
    let thick: Vec<f64> = thicknesses.iter().map(|t| t * k).collect();
    let above = s.id_floor(page);
    let follow = s.apply_theme_to_new_shapes();
    Ok(CreateParams {
        page,
        dir,
        labels,
        lanes,
        phases,
        x,
        y,
        length,
        thickness,
        k,
        thick,
        margin,
        phase_band,
        lane_label,
        phase_label,
        style,
        above,
        follow,
    })
}
