//! What a template drops on its first page when it opens: swimlanes, or an organization chart's first shape.

/// The master an organization chart's template drops on its page: the Executive.
pub(crate) const ORG_CHART_SEED: &str = "orgchart.executive";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seed {
    Swimlanes { lanes: usize, phases: usize },
    OrgChart,
}

impl Seed {
    /// The built-in masters the seed drops: their stencils' files are what a template waits for in the browser besides its own stencils. The lanes of a cross-functional
    /// flowchart are made by a rule and drop no master.
    pub fn masters(self) -> &'static [&'static str] {
        match self {
            Seed::Swimlanes { .. } => &[],
            Seed::OrgChart => &[ORG_CHART_SEED],
        }
    }
}
