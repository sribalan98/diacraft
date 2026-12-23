//! The ten report definitions DiaCraft ships, as data (`docs/commands/file.md`, "Shape reports").
//!
//! **Inventory** comes first: it counts by the name of the master
//! ([`Rows::ByMaster`], rules in `inventory.rs`); what it counts and its two columns are the reference's, so it is not provisional. **The nine others
//! are DiaCraft's own and provisional**: no source gives the reference's columns or their order, what its Move report
//! reports, or the format its definitions are held in. Their columns are the shape's text and the shown Shape Data rows of the class read, in the
//! stencil specifications' order (the D rows and M10 rows named at each report); a hidden row is left out unless a column says otherwise
//! ([`Column::even_hidden`]). The four process lists take the reference's columns, order and labels,
//! start with Displayed Text ([`Source::TextOrTag`]) and go by it ([`Rows::EachShapeByText`]); the rest keep the
//! page's.

static DOOR_FILTER: [Match; 1] = [class_is("ShapeType", &["Door"])];

static DOOR_COLUMNS: [Column; 7] = [
    text(),
    prop("door_height", "VisDoorHeight", "Door height"),
    prop("door_width", "SubType", "Door width"),
    prop("door_open_percentage", "VisDoorOpenPercent", "Door open percentage"),
    prop("fire_rating", "FireRating", "Fire rating"),
    prop("door_number", "DoorNumber", "Door number"),
    prop("base_elevation", "BaseElevation", "Base elevation"),
];

/// The doors of the page: `Prop.ShapeType` `Door`; the door rows and the doors'
/// own.
pub static DOOR_SCHEDULE: Report = Report {
    id: "door-schedule",
    name: "Door schedule",
    description: "The doors of the page, one row each: height, width, how far open, fire rating, number and base elevation.",
    filter: &DOOR_FILTER,
    columns: &DOOR_COLUMNS,
    rows: Rows::EachShape,
    provisional: true,
};

static WINDOW_FILTER: [Match; 1] = [class_is("ShapeType", &["Window"])];

static WINDOW_COLUMNS: [Column; 7] = [
    text(),
    prop("window_height", "visWndwHeight", "Window height"),
    prop("window_width", "SubType", "Window width"),
    prop("window_header_height", "VisWndwHeaderHeight", "Window header height"),
    prop("window_within_wall_offset", "VisJustification", "Window within wall offset"),
    prop("fire_rating", "FireRating", "Fire rating"),
    prop("window_number", "WndwNumber", "Window number"),
];

/// The windows of the page: `Prop.ShapeType` `Window`; the window rows and the windows' own.
pub static WINDOW_SCHEDULE: Report = Report {
    id: "window-schedule",
    name: "Window schedule",
    description: "The windows of the page, one row each: height, width, header height, place in the wall, fire rating and number.",
    filter: &WINDOW_FILTER,
    columns: &WINDOW_COLUMNS,
    rows: Rows::EachShape,
    provisional: true,
};

static SPACE_FILTER: [Match; 1] = [class_is("ShapeType", &["Space"])];

static SPACE_COLUMNS: [Column; 12] = [
    text(),
    prop("name", "Name", "Name"),
    prop("space_id", "LocationID", "Space ID"),
    prop("department", "Department", "Department"),
    prop("space_use", "Use", "Space use"),
    prop("phone_number", "PhoneNumber", "Phone number"),
    prop("occupancy", "OccupantCount", "Occupancy"),
    prop("capacity", "OccupantCapacity", "Capacity"),
    prop("space_height", "SpaceHeight", "Space height"),
    prop("zones", "Zones", "Zones"),
    prop("calculated_area", "visArea", "Calculated area"),
    prop("base_elevation", "BaseElevation", "Base elevation"),
];

/// The spaces of the page: `Prop.ShapeType` `Space`; the space rows and the spaces' own.
pub static SPACE_REPORT: Report = Report {
    id: "space-report",
    name: "Space report",
    description: "The spaces of the page, one row each: name, space ID, department, use, phone, occupancy, capacity, height, zones, area and base elevation.",
    filter: &SPACE_FILTER,
    columns: &SPACE_COLUMNS,
    rows: Rows::EachShape,
    provisional: true,
};

static ASSET_FILTER: [Match; 2] = [class_is("ShapeClass", &["Asset"]), class_is("ShapeType", &["Asset", "Computer", "Printer"])];

static ASSET_COLUMNS: [Column; 10] = [
    text(),
    prop("name", "Name", "Name"),
    prop("department", "Department", "Department"),
    prop("asset_number", "AssetNumber", "Asset number"),
    prop("serial_number", "SerialNumber", "Serial number"),
    prop("manufacturer", "Manufacturer", "Manufacturer"),
    prop("product_number", "ProductNumber", "Product number"),
    prop("product_description", "ProductDescription", "Product description"),
    prop("purchase_date", "PurchaseDate", "Purchase date"),
    prop("base_elevation", "BaseElevation", "Base elevation"),
];

/// The furniture, equipment and resource labels of the page: a shape whose `Prop.ShapeClass` is `Asset` (the furniture and equipment) or
/// whose `Prop.ShapeType` is `Asset`, `Computer` or `Printer` (the resource labels); the asset rows and the
/// resource labels' M10.
pub static ASSET_REPORT: Report = Report {
    id: "asset-report",
    name: "Asset report",
    description: "The assets of the page (furniture, equipment, computers and printers), one row each: name, department, asset and serial numbers, maker, product and purchase date.",
    filter: &ASSET_FILTER,
    columns: &ASSET_COLUMNS,
    rows: Rows::EachShape,
    provisional: true,
};

static MOVE_COLUMNS: [Column; 5] = [
    text(),
    prop("name", "Name", "Name"),
    prop("department", "Department", "Department"),
    Column { key: "belongs_to", label: "Belongs to", source: Source::Prop("BelongsTo"), even_hidden: true },
    prop("asset_number", "AssetNumber", "Asset number"),
];

/// The assets of the page with the space each belongs to (`Prop.BelongsTo`), which the masters hold hidden: its column reads the row even so.
/// What the reference's Move report shows is not known.
pub static MOVE_REPORT: Report = Report {
    id: "move-report",
    name: "Move report",
    description: "The assets of the page with the space each belongs to, for planning a move.",
    filter: &ASSET_FILTER,
    columns: &MOVE_COLUMNS,
    rows: Rows::EachShape,
    provisional: true,
};

static EQUIPMENT_FILTER: [Match; 1] = [user_class(&["Equipment"])];

static EQUIPMENT_COLUMNS: [Column; 5] = [
    displayed_text(None),
    prop("description", "Description", "Description"),
    prop("manufacturer", "Manufacturer", "Manufacturer"),
    prop("material", "Material", "Material"),
    prop("model", "Model", "Model"),
];

/// The process equipment of the page: `User.ShapeClass` `Equipment`.
pub static EQUIPMENT_LIST: Report = Report {
    id: "equipment-list",
    name: "Equipment list",
    description: "The process equipment of the page (vessels, pumps, heat exchangers and the like), one row each: displayed text, description, maker, material and model.",
    filter: &EQUIPMENT_FILTER,
    columns: &EQUIPMENT_COLUMNS,
    rows: Rows::EachShapeByText,
    provisional: true,
};

static PIPELINE_FILTER: [Match; 1] = [user_class(&["Pipelines"])];

static PIPELINE_COLUMNS: [Column; 7] = [
    displayed_text(None),
    prop("description", "Description", "Description"),
    prop("line_size", "LineSize", "Line Size"),
    prop("schedule", "Schedule", "Schedule"),
    prop("design_pressure", "DesignPressure", "Design Pressure"),
    prop("design_temperature", "DesignTemperature", "Design Temperature"),
    Column { key: "quantity", label: "Quantity", source: Source::One, even_hidden: false },
];

/// The pipelines of the page: `User.ShapeClass` `Pipelines`.
pub static PIPELINE_LIST: Report = Report {
    id: "pipeline-list",
    name: "Pipeline list",
    description: "The pipelines of the page, one row each: displayed text, description, line size, schedule, design pressure and temperature, and quantity.",
    filter: &PIPELINE_FILTER,
    columns: &PIPELINE_COLUMNS,
    rows: Rows::EachShapeByText,
    provisional: true,
};

static VALVE_FILTER: [Match; 1] = [user_class(&["Valve"])];

static VALVE_COLUMNS: [Column; 6] = [
    displayed_text(Some("V-0")),
    prop("description", "Description", "Description"),
    prop("line_size", "LineSize", "Line Size"),
    prop("valve_class", "ValveClass", "Valve Class"),
    prop("manufacturer", "Manufacturer", "Manufacturer"),
    prop("model", "Model", "Model"),
];

/// The valves of the page: `User.ShapeClass` `Valve`.
pub static VALVE_LIST: Report = Report {
    id: "valve-list",
    name: "Valve list",
    description: "The valves of the page, one row each: displayed text, description, line size, valve class, maker and model.",
    filter: &VALVE_FILTER,
    columns: &VALVE_COLUMNS,
    rows: Rows::EachShapeByText,
    provisional: true,
};

static INSTRUMENT_FILTER: [Match; 1] = [user_class(&["Instrument"])];

static INSTRUMENT_COLUMNS: [Column; 6] = [
    displayed_text(None),
    prop("description", "Description", "Description"),
    prop("connection_size", "ConnectionSize", "Connection Size"),
    prop("service", "Service", "Service"),
    prop("manufacturer", "Manufacturer", "Manufacturer"),
    prop("model", "Model", "Model"),
];

/// The instruments of the page: `User.ShapeClass` `Instrument`. An instrument has no Shape Data, so its cells after the
/// first hold nothing until a person adds rows of those names.
pub static INSTRUMENT_LIST: Report = Report {
    id: "instrument-list",
    name: "Instrument list",
    description: "The instruments of the page, one row each: displayed text, description, connection size, service, maker and model.",
    filter: &INSTRUMENT_FILTER,
    columns: &INSTRUMENT_COLUMNS,
    rows: Rows::EachShapeByText,
    provisional: true,
};

static INVENTORY_COLUMNS: [Column; 2] = [
    Column { key: "master_name", label: "Master Name", source: Source::MasterName, even_hidden: false },
    Column { key: "quantity", label: "Quantity", source: Source::Quantity, even_hidden: false },
];

/// The shapes of the page that come from a master, and DiaCraft's own connectors, counted by the name of the master.
pub static INVENTORY: Report = Report {
    id: "inventory",
    name: "Inventory",
    description: "Counts the shapes of the page that come from a master: one row for each master's name, with how many there are. Connectors count too.",
    filter: &[],
    columns: &INVENTORY_COLUMNS,
    rows: Rows::ByMaster,
    provisional: false,
};

/// The ten definitions, in the order the Reports dialog lists them: Inventory, the one that fits every drawing, then the floor plan's five,
/// then the process lists.
pub static REPORTS: [&Report; 10] = [
    &INVENTORY,
    &DOOR_SCHEDULE,
    &WINDOW_SCHEDULE,
    &SPACE_REPORT,
    &ASSET_REPORT,
    &MOVE_REPORT,
    &EQUIPMENT_LIST,
    &PIPELINE_LIST,
    &VALVE_LIST,
    &INSTRUMENT_LIST,
];

/// Where a column reads its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The text the shape shows: its own, or its master's while it holds none, its fields' results in place.
    Text,
    /// [`Source::Text`], or where the shape shows none the shape's component tag (`User.PEComponentTag`): the Displayed Text of the four process lists.
    /// A tag equal to `unnumbered` shows as none: the Valve list's `V-0`.
    TextOrTag { unnumbered: Option<&'static str> },
    /// The shown value of the Shape Data row of this name (`Prop.<row>`), matched in any letter case.
    Prop(&'static str),
    /// 1: what a row of one shape counts (the Pipeline list's Quantity).
    One,
    /// The name of the master a row counts (a report of [`Rows::ByMaster`]).
    MasterName,
    /// How many shapes a row counts (a report of [`Rows::ByMaster`]), in decimal digits.
    Quantity,
}

/// How a report makes its rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rows {
    /// One row for each shape that passes the report's tests, in the order the scan meets them: the floor plan's five.
    EachShape,
    /// As [`Rows::EachShape`], the rows in the order of names of their first column, the Displayed Text; rows of one Displayed Text keep the order the
    /// scan meets them: the four process lists.
    EachShapeByText,
    /// One row for each kind of shape the page holds that comes from a master, the kind being the name of the shape's master (and DiaCraft's own connectors
    /// being of the kind "Dynamic connector"), with how many shapes are of it: Inventory. The report's tests are not read.
    ByMaster,
}

/// One column of a report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Column {
    /// The key a program reads the column by.
    pub key: &'static str,
    /// The words of its heading.
    pub label: &'static str,
    pub source: Source,
    /// Whether a Shape Data row the shape holds hidden is read all the same: only the Move report's Belongs to.
    pub even_hidden: bool,
}

/// What a report reads its class from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    /// `Prop.<row>`: Shape Data.
    Prop,
    /// `User.<row>`.
    User,
}

/// One test a shape passes to be reported: the value of a row is one of `values`, compared without the blanks at either end and in any letter case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Match {
    pub section: Section,
    pub row: &'static str,
    pub values: &'static [&'static str],
}

/// A report definition.
#[derive(Debug, PartialEq, Eq)]
pub struct Report {
    /// The id a program names it by.
    pub id: &'static str,
    /// The name a person sees, and its heading on the page.
    pub name: &'static str,
    /// What it lists, in words.
    pub description: &'static str,
    /// The shapes it reads: a shape that passes any one test (every report but one of [`Rows::ByMaster`]).
    pub filter: &'static [Match],
    pub columns: &'static [Column],
    /// How it makes its rows.
    pub rows: Rows,
    /// Whether the definition is DiaCraft's provisional target, which no source confirms: the nine others are; Inventory's columns, order and counting
    /// rules are the reference's own.
    pub provisional: bool,
}

const fn text() -> Column {
    Column { key: "text", label: "Text", source: Source::Text, even_hidden: false }
}

/// The Displayed Text of the four process lists, always there: the shape's text, else its tag, and nothing while the tag is `unnumbered`.
const fn displayed_text(unnumbered: Option<&'static str>) -> Column {
    Column { key: "text", label: "Displayed Text", source: Source::TextOrTag { unnumbered }, even_hidden: false }
}

const fn prop(key: &'static str, row: &'static str, label: &'static str) -> Column {
    Column { key, label, source: Source::Prop(row), even_hidden: false }
}

const fn class_is(row: &'static str, values: &'static [&'static str]) -> Match {
    Match { section: Section::Prop, row, values }
}

const fn user_class(values: &'static [&'static str]) -> Match {
    Match { section: Section::User, row: "ShapeClass", values }
}

/// The definition a program or a person names: by its id, or by its name in any letter case.
pub fn find(key: &str) -> Option<&'static Report> {
    let key = key.trim();
    REPORTS.iter().copied().find(|r| r.id == key || r.name.eq_ignore_ascii_case(key))
}
