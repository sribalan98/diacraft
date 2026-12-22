//! The folders of More Shapes the built-in stencils stand in, by stable ids (`docs/commands/shapes.md`;  `docs/commands/stencils.md`).
//! A stencil's registration names its folder ([`StencilSpec::folder`](crate::stencil::StencilSpec)) and
//! may name more ([`StencilSpec::also_in`](crate::stencil::StencilSpec)), so each folder's id and name are written once, here.
//!
//! The categories are the ones a public page and a published screenshot give. The drawing aids'
//! category has DiaCraft's own name and stands last. A folder with no stencil
//! under it shows nowhere, and a stencil file stands in no folder.

use serde_json::{Value, json};

use crate::stencil::family::FAMILIES;
use crate::stencil::names;

/// The most folders a path holds: a category and three folders in it. The deepest path a public page gives is two.
pub const MAX_FOLDER_DEPTH: usize = 4;

/// Business.
pub(crate) static BUSINESS: Folder = Folder::top("business");

/// Business > Business Process, where the reference lists Arrow Shapes besides Flowchart.
pub(crate) static BUSINESS_PROCESS: Folder =
    Folder { id: "business-process", name: names::folder("business-process"), parent: Some(&BUSINESS), last: false };

/// Flowchart.
pub(crate) static FLOWCHART: Folder = Folder::top("flowchart");
/// General.
pub(crate) static GENERAL: Folder = Folder::top("general");
/// Network.
pub(crate) static NETWORK: Folder = Folder::top("network");
/// Software and Database.
pub(crate) static SOFTWARE: Folder = Folder::top("software-database");
/// Drawing Aids, the category of the drawing aids, last in the menu. No stencil stands in it yet, so no listing names it.
pub(crate) static DRAWING_AIDS: Folder = Folder { id: "drawing-aids", name: names::folder("drawing-aids"), parent: None, last: true };
/// Engineering.
static ENGINEERING: Folder = Folder::top("engineering");
/// Icons.
pub(crate) static ICONS: Folder = Folder::top("icons");
/// Infographics.
pub(crate) static INFOGRAPHICS: Folder = Folder::top("infographics");
/// Maps and Floor Plans.
pub(crate) static MAPS: Folder = Folder::top("maps-floor-plans");
/// Schedule.
pub(crate) static SCHEDULE: Folder = Folder::top("schedule");
/// Business > Organization Chart.
pub(crate) static ORG_CHART: Folder = Folder { id: "org-chart", name: names::folder("org-chart"), parent: Some(&BUSINESS), last: false };
/// Business > Brainstorming.
pub(crate) static BRAINSTORMING: Folder = Folder { id: "brainstorming", name: names::folder("brainstorming"), parent: Some(&BUSINESS), last: false };
/// Business > Charts and Graphs.
pub(crate) static CHARTS_GRAPHS: Folder = Folder { id: "charts-graphs", name: names::folder("charts-graphs"), parent: Some(&BUSINESS), last: false };
/// Business > Drill-down Diagram.
pub(crate) static DRILL_DOWN: Folder =
    Folder { id: "drill-down-diagram", name: names::folder("drill-down-diagram"), parent: Some(&BUSINESS), last: false };
/// Software and Database > Database.
pub(crate) static DATABASE: Folder = Folder { id: "database", name: names::folder("database"), parent: Some(&SOFTWARE), last: false };
/// Software and Database > Software.
pub(crate) static SOFTWARE_SOFTWARE: Folder = Folder { id: "software", name: names::folder("software"), parent: Some(&SOFTWARE), last: false };
/// Software and Database > Web Diagram.
pub(crate) static WEB_DIAGRAM: Folder = Folder { id: "web-diagram", name: names::folder("web-diagram"), parent: Some(&SOFTWARE), last: false };
/// Software and Database > Wireframe.
pub(crate) static WIREFRAME: Folder = Folder { id: "wireframe", name: names::folder("wireframe"), parent: Some(&SOFTWARE), last: false };
/// Maps and Floor Plans > Building Plan.
pub(crate) static BUILDING_PLAN: Folder = Folder { id: "building-plan", name: names::folder("building-plan"), parent: Some(&MAPS), last: false };
/// Maps and Floor Plans > Map.
pub(crate) static MAP: Folder = Folder { id: "map", name: names::folder("map"), parent: Some(&MAPS), last: false };

/// Engineering > Electrical Engineering.
pub(crate) static ELECTRICAL: Folder =
    Folder { id: "electrical-engineering", name: names::folder("electrical-engineering"), parent: Some(&ENGINEERING), last: false };

/// Engineering > Mechanical Engineering.
pub(crate) static MECHANICAL: Folder =
    Folder { id: "mechanical-engineering", name: names::folder("mechanical-engineering"), parent: Some(&ENGINEERING), last: false };

/// Engineering > Process Engineering.
pub(crate) static PROCESS: Folder =
    Folder { id: "process-engineering", name: names::folder("process-engineering"), parent: Some(&ENGINEERING), last: false };

/// Every folder written here: those of the first batches and the ones the stencil batches share, by id. A family's own are in its table ([`all`]).
pub static FOLDERS: [&Folder; 25] = [
    &BRAINSTORMING,
    &BUILDING_PLAN,
    &BUSINESS,
    &BUSINESS_PROCESS,
    &CHARTS_GRAPHS,
    &DATABASE,
    &DRAWING_AIDS,
    &DRILL_DOWN,
    &ELECTRICAL,
    &ENGINEERING,
    &FLOWCHART,
    &GENERAL,
    &ICONS,
    &INFOGRAPHICS,
    &MAP,
    &MAPS,
    &MECHANICAL,
    &NETWORK,
    &ORG_CHART,
    &PROCESS,
    &SCHEDULE,
    &SOFTWARE_SOFTWARE,
    &SOFTWARE,
    &WEB_DIAGRAM,
    &WIREFRAME,
];

/// A folder of the More Shapes menu: a category, or a folder inside one.
#[derive(Debug, PartialEq, Eq)]
pub struct Folder {
    /// A stable lowercase id, unique among the folders: a change of the name, or of its translation, changes nothing that keeps the id.
    pub id: &'static str,
    /// What a person reads ([`names::FOLDER_NAMES`]).
    pub name: &'static str,
    /// The folder it stands in; `None` for a category.
    pub parent: Option<&'static Folder>,
    /// Stands after the folders beside it, which are in alphabetical order.
    pub(crate) last: bool,
}

impl Folder {
    /// A category, in its alphabetical place.
    const fn top(id: &'static str) -> Folder {
        Folder { id, name: names::folder(id), parent: None, last: false }
    }

    /// The folders from the category down to this one. At most [`MAX_FOLDER_DEPTH`] of them, the nearest to the category: a test holds every folder written here to that depth.
    fn path(&'static self) -> Vec<&'static Folder> {
        let mut path: Vec<&'static Folder> = Vec::with_capacity(MAX_FOLDER_DEPTH);
        let mut next = Some(self);
        // A chain of parents that loops, which only a mistake in a table here makes, ends at twice the depth.
        while let Some(folder) = next.filter(|_| path.len() < MAX_FOLDER_DEPTH * 2) {
            path.push(folder);
            next = folder.parent;
        }
        path.reverse();
        path.truncate(MAX_FOLDER_DEPTH);
        path
    }

    /// The category the folder stands in: itself for a category.
    pub(crate) fn category(&'static self) -> &'static Folder {
        self.path().first().copied().unwrap_or(self)
    }
}

/// Every folder of More Shapes: [`FOLDERS`] and then each family's.
pub fn all() -> impl Iterator<Item = &'static Folder> {
    FOLDERS.iter().copied().chain(FAMILIES.iter().flat_map(|family| family.folders.iter().copied()))
}

/// The folder with the id `id`, as the stencil index names it.
pub(in crate::stencil) fn by_id(id: &str) -> Option<&'static Folder> {
    all().find(|folder| folder.id == id)
}

/// The path of `folder` as a listing says it: `[{id, name}]` from the category down, with `last: true` on a folder that stands after its neighbours.
pub(in crate::stencil) fn path_json(folder: &'static Folder) -> Value {
    Value::Array(
        folder
            .path()
            .into_iter()
            .map(|f| if f.last { json!({ "id": f.id, "name": f.name, "last": true }) } else { json!({ "id": f.id, "name": f.name }) })
            .collect(),
    )
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/model/tree/tests.rs"]
mod tests;
