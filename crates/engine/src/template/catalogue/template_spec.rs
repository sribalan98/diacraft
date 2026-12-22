//! A built-in template: its name, category and description, the start of each of its two unit systems, and its seed.

use super::{Seed, Start};
use crate::stencil::Units;

/// The words people search for that a template's name, category and description do not hold, by template ID: File > New and `template.list {query}` match them
/// beside those fields. Each ID names a template of the catalogue.
pub(in crate::template) const KEYWORDS: &[(&str, &str)] =
    &[("gantt_chart", "project schedule"), ("basic_network", "lan topology"), ("organization_chart", "hierarchy reporting")];

#[derive(Clone, Copy, Debug)]
pub struct TemplateSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub first: Start,
    pub second: Option<Start>,
    pub seed: Option<Seed>,
}

impl TemplateSpec {
    /// This template's search keywords, or none.
    pub(in crate::template) fn keywords(&self) -> &'static str {
        KEYWORDS.iter().find(|(id, _)| *id == self.id).map_or("", |(_, words)| *words)
    }

    pub fn variants(&self) -> impl Iterator<Item = &Start> {
        std::iter::once(&self.first).chain(self.second.as_ref())
    }

    /// A request for the other units on a single-variant template still opens that template.
    pub fn start(&self, units: Units) -> &Start {
        self.second.as_ref().filter(|v| v.units == units).unwrap_or(&self.first)
    }

    pub fn default_start(&self) -> &Start {
        self.start(system_units())
    }
}

/// The measurement locale has priority over the language on Unix. A locale without a
/// US-system region uses metric units, including the C locale and unavailable locales.
pub fn system_units() -> Units {
    let locale = ["LC_ALL", "LC_MEASUREMENT"]
        .iter()
        .find_map(|name| std::env::var(name).ok().filter(|v| !v.is_empty()))
        .or_else(|| diacraft_prefs::LocaleSource::System.read());
    measurement_units(locale.as_deref().unwrap_or_default())
}

pub(in crate::template) fn measurement_units(locale: &str) -> Units {
    let Some(tag) = diacraft_prefs::tag_of_locale(locale) else { return Units::Metric };
    let region = tag.split('-').skip(1).take_while(|s| s.len() > 1).find(|s| s.len() == 2);
    match region {
        Some("US" | "LR" | "MM") => Units::Us,
        _ => Units::Metric,
    }
}
