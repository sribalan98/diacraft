//! **A bevel and a 3-D turn as ODF's extrusion** (the extrusion and
//! `draw:secondary-fill-color` rows): which attributes of a custom shape's `draw:enhanced-geometry` the effect cells make, and the fingerprints DiaCraft's data holds of them. The
//! light and material numbers are [`diacraft_doc::bevel`]'s, the tables, which the 3-D drawing reads too.
//!
//! ODF's extrusion has no bevel and no contour: the profiles, the contour, `KeepTextFlat`, `DistanceFromGround` and `RotationZAngle` are in DiaCraft's data only.
//!
//! **Reading it back** is [`cells_of`]'s mapping, judged part by part ([`Part`]) by the fingerprints a save left ([`JUDGED`], and the [`Record`] of an extrusion made
//! from inherited values). The reader that applies them is `read::elements::extrude`.
mod part;
mod record;
mod said;

use diacraft_doc::{Cell, Sheet, Stamp, Value, bevel, stamp_cells};

use crate::ext::fingerprint::{Digest, Fp};
use crate::read::{values, values::names::Ns};
pub(crate) use part::Part;
pub(crate) use record::{MOST_RECORD_BYTES, Record};
pub(crate) use said::Said;

/// **The signs and axes that wait for a measurement** (the effects work's fifth research ask, gestures 4 to 7), in one place: a measured answer changes these and nothing else of the writer.
pub(crate) mod provisional {
    /// What each of `draw:extrusion-rotation-angle`'s two angles is multiplied by: `RotationYAngle` (about ODF's x-axis), then `RotationXAngle` (about its y-axis). 1: the cell's own sign.
    pub(crate) const ROTATION_SIGNS: [f64; 2] = [1.0, 1.0];
    /// The viewpoint a perspective is written with, where the file holds none: its x and y (inches), and what its distance along z is multiplied by.
    pub(crate) const VIEWPOINT: [f64; 3] = [0.0, 0.0, 1.0];
    /// The angle of `draw:extrusion-skew` for `RotationType` 3 to 6: top left, top right, bottom left, bottom right (degrees).
    pub(crate) const SKEW_ANGLES: [u16; 4] = [135, 45, 225, 315];
    /// The amount of that skew.
    pub(crate) const SKEW_AMOUNT: u16 = 50;
    /// What a light direction in the axes of [`diacraft_doc::bevel`] (x right, y down the page, z towards the viewer) is multiplied by, axis by axis, in the file.
    pub(crate) const LIGHT_SIGNS: [f64; 3] = [1.0, 1.0, 1.0];
}

/// The cells an extrusion is made from (the row, and `BevelDepthColor` of the style's row): an edit that changes none of them leaves the file's extrusion as it is.
pub const CELLS: [&str; 13] = [
    "BevelTopType",
    "BevelTopHeight",
    "BevelBottomType",
    "BevelBottomHeight",
    "BevelDepthSize",
    "BevelDepthColor",
    "BevelMaterialType",
    "BevelLightingType",
    "BevelLightingAngle",
    "RotationType",
    "RotationXAngle",
    "RotationYAngle",
    "Perspective",
];

/// The cells that say whether there is an extrusion at all.
pub(crate) const SWITCHES: [&str; 3] = ["BevelTopType", "BevelBottomType", "RotationType"];

const ON: [Name; 1] = [(Ns::Draw, "extrusion")];
const DEPTH: [Name; 1] = [(Ns::Draw, "extrusion-depth")];

const TURN: [Name; 4] =
    [(Ns::Draw, "extrusion-rotation-angle"), (Ns::Dr3d, "projection"), (Ns::Draw, "extrusion-skew"), (Ns::Draw, "extrusion-viewpoint")];

/// `secondary-fill-color` is the attribute of the shape's style; the others are the geometry's.
const COLOUR: [Name; 2] = [(Ns::Draw, "extrusion-color"), (Ns::Draw, SECONDARY)];

const LIGHT: [Name; 6] = [
    (Ns::Draw, "extrusion-first-light-direction"),
    (Ns::Draw, "extrusion-first-light-level"),
    (Ns::Draw, "extrusion-first-light-harsh"),
    (Ns::Draw, "extrusion-second-light-direction"),
    (Ns::Draw, "extrusion-second-light-level"),
    (Ns::Draw, "extrusion-brightness"),
];

const MATERIAL: [Name; 6] = [
    (Ns::Draw, "extrusion-metal"),
    (Ns::Draw, "extrusion-diffusion"),
    (Ns::Draw, "extrusion-specularity"),
    (Ns::Draw, "extrusion-shininess"),
    (Ns::Draw, "extrusion-light-face"),
    (Ns::Dr3d, "shade-mode"),
];

/// The local name of the style's colour of the sides.
pub(crate) const SECONDARY: &str = "secondary-fill-color";

/// **The attributes each cell's fingerprint covers**: the turn's four cells share the four attributes of the turn; the depth, the colour, the light and the material have their own;
/// the bevel's types are judged by whether the extrusion is on. A bevel's heights are judged by none: they stay when another program changes the depth.
pub(crate) const JUDGED: [(&str, &[Name]); 11] = [
    ("RotationType", &TURN),
    ("RotationXAngle", &TURN),
    ("RotationYAngle", &TURN),
    ("Perspective", &TURN),
    ("BevelDepthSize", &DEPTH),
    ("BevelDepthColor", &COLOUR),
    ("BevelLightingType", &LIGHT),
    ("BevelLightingAngle", &LIGHT),
    ("BevelMaterialType", &MATERIAL),
    ("BevelTopType", &ON),
    ("BevelBottomType", &ON),
];

/// The cells a shape must hold one of for DiaCraft to say these attributes of an extrusion the file already has: the cell that chooses the turn, the light or the material (an angle alone chooses
/// none), one of the three lengths the depth is the sum of (a bevel's type alone gives no length).
const SAYS: [(&[&str], &[Name]); 6] = [
    (&["BevelTopType", "BevelBottomType"], &ON),
    (&["BevelDepthSize", "BevelTopHeight", "BevelBottomHeight"], &DEPTH),
    (&["RotationType"], &TURN),
    (&["BevelDepthColor"], &COLOUR),
    (&["BevelLightingType"], &LIGHT),
    (&["BevelMaterialType"], &MATERIAL),
];

/// Every part, in the order a record holds their fingerprints.
pub(crate) const PARTS: [Part; 6] = [Part::On, Part::Depth, Part::Turn, Part::Colour, Part::Light, Part::Material];

/// The most a depth is written as, in points, and a viewpoint's distance, in inches: far past any drawing, and short in text.
const MOST: f64 = 1_000_000.0;

/// From here on a number is far past any drawing, and [`decimal`] gives its short form: as a plain decimal a few characters of a file (`1e308`) would be 309 digits, and slow to make.
const PLAIN_BELOW: f64 = 1e15;

/// The extrusion a shape's cells make.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Extrusion {
    /// The attributes of `draw:enhanced-geometry`, in the order they are written.
    pub attrs: Vec<(Name, String)>,
    /// `draw:secondary-fill-color` of the shape's style, `None` when the cells give no colour as ODF writes one.
    pub colour: Option<String>,
}

/// An attribute, by its namespace and local name.
pub(crate) type Name = (Ns, &'static str);

/// What a save that wrote an extrusion says of a cell's fingerprint: the new one, or `None` to take it out.
pub(crate) type Stamped = (&'static str, Option<Fp>);

/// A cell a read gives.
pub(crate) type Read = (&'static str, Cell);

impl Extrusion {
    /// The extrusion of a shape with the cells of `sheet`, `None` when it has no active bevel and no 3-D turn. `held_viewpoint` is the viewpoint the file's element
    /// holds, whose x and y are kept.
    pub(crate) fn of(sheet: &Sheet, held_viewpoint: Option<&str>) -> Option<Extrusion> {
        let (top, bottom, turn) = (kind(sheet, "BevelTopType"), kind(sheet, "BevelBottomType"), kind(sheet, "RotationType"));
        if top == 0 && bottom == 0 && turn == 0 {
            return None;
        }
        let mut attrs: Vec<(Name, String)> = Vec::with_capacity(20);
        let mut put = |ns: Ns, local: &'static str, value: String| attrs.push(((ns, local), value));
        put(Ns::Draw, "extrusion", "true".to_owned());
        // The solid's thickness: the depth and the heights of the bevels that are on, in points, none of it in front of the shape.
        let height = |on: i64, name: &str| if on == 0 { 0.0 } else { number(sheet, name).max(0.0) };
        let thickness = number(sheet, "BevelDepthSize").max(0.0) + height(top, "BevelTopHeight") + height(bottom, "BevelBottomHeight");
        put(Ns::Draw, "extrusion-depth", format!("{}pt 0", decimal((thickness * 72.0).min(MOST), 4)));
        // The turn: none for a bevel with no turn, whose cells' angles do not apply.
        let angle = |name: &str, sign: f64| if turn == 0 { 0.0 } else { degrees(sheet, name) * sign };
        let [about_x, about_y] = provisional::ROTATION_SIGNS;
        put(
            Ns::Draw,
            "extrusion-rotation-angle",
            format!("{} {}", decimal(angle("RotationYAngle", about_x), 4), decimal(angle("RotationXAngle", about_y), 4)),
        );
        match (turn == 2).then(|| distance(sheet)).flatten() {
            Some(d) => {
                put(Ns::Dr3d, "projection", "perspective".to_owned());
                put(Ns::Draw, "extrusion-viewpoint", viewpoint(d, held_viewpoint));
            }
            None => {
                put(Ns::Dr3d, "projection", "parallel".to_owned());
                // An oblique turn's corner; every other parallel view is straight on (ODF's default `50 45` would shear it).
                let corner = usize::try_from(turn.saturating_sub(3)).ok().and_then(|i| provisional::SKEW_ANGLES.get(i));
                let skew = match corner {
                    Some(angle) => format!("{} {angle}", provisional::SKEW_AMOUNT),
                    None => "0 45".to_owned(),
                };
                put(Ns::Draw, "extrusion-skew", skew);
            }
        }
        let colour = sheet
            .cell("BevelDepthColor")
            .and_then(|c| c.value.as_ref())
            .map(|v| v.text().to_ascii_lowercase())
            .filter(|c| crate::write::is_colour(c));
        put(Ns::Draw, "extrusion-color", colour.is_some().to_string());
        // The light and the material; a shape that names none says none, and ODF's own hold.
        let lighting = kind(sheet, "BevelLightingType");
        if let Some(rig) = bevel::rig(lighting) {
            let turned = lighting_angle(sheet);
            // A rig with no key light still says a direction, for its level of 0.
            let first = rig.key.unwrap_or(bevel::KeyLight { azimuth: -45.0, share: 0.0 });
            put(Ns::Draw, "extrusion-first-light-direction", direction(first.azimuth + turned));
            put(Ns::Draw, "extrusion-first-light-level", percent(first.share));
            // Harsh, the fourth rig.
            put(Ns::Draw, "extrusion-first-light-harsh", (lighting == 4).to_string());
            if let Some(second) = rig.second {
                put(Ns::Draw, "extrusion-second-light-direction", direction(second.azimuth + turned));
            }
            put(Ns::Draw, "extrusion-second-light-level", percent(rig.second.map_or(0.0, |s| s.share)));
            put(Ns::Draw, "extrusion-brightness", percent(rig.ambient));
        }
        if let Some(material) = bevel::material(kind(sheet, "BevelMaterialType")) {
            put(Ns::Draw, "extrusion-metal", material.metal.to_string());
            put(Ns::Draw, "extrusion-diffusion", percent(material.diffuse));
            put(Ns::Draw, "extrusion-specularity", percent(material.specular));
            put(Ns::Draw, "extrusion-shininess", percent(material.shininess / 100.0));
            put(Ns::Draw, "extrusion-light-face", (material.surface != bevel::Surface::Unshaded).to_string());
            let shade = if material.surface == bevel::Surface::Wireframe { "draft" } else { "flat" };
            put(Ns::Dr3d, "shade-mode", shade.to_owned());
        }
        Some(Extrusion { attrs, colour })
    }

    /// The value the extrusion gives the attribute `name`.
    pub(crate) fn value(&self, name: Name) -> Option<&str> {
        self.attrs.iter().find(|(n, _)| *n == name).map(|(_, v)| v.as_str())
    }
}

/// Every attribute of the geometry element the cells make: what a write of the extrusion may change. What a file holds beside them (`draw:extrusion-allowed`, `-origin`,
/// `-rotation-center`, `-number-of-line-segments`, `-second-light-harsh`, ...) is no cell's and stays.
pub(crate) fn made_names() -> impl Iterator<Item = Name> {
    ON.iter().chain(&DEPTH).chain(&TURN).chain(&COLOUR[..1]).chain(&LIGHT).chain(&MATERIAL).copied()
}

/// Whether `sheet` says nothing of the attribute `name` ([`SAYS`]). In an extrusion a file holds that is on, such an attribute is the file's own and stays.
pub(crate) fn is_the_files_own(sheet: &Sheet, name: Name) -> bool {
    !SAYS.iter().any(|(cells, names)| names.contains(&name) && cells.iter().any(|cell| sheet.cell(cell).is_some()))
}

/// The fingerprint of the attributes `names`, each as `value` gives it (`None`: not there). The style's colour of the sides counts only while the geometry says it uses it.
pub(crate) fn fingerprint(names: &[Name], value: impl Fn(Name) -> Option<String>) -> Fp {
    let colours = value((Ns::Draw, "extrusion-color")).is_some_and(|v| v == "true");
    let mut digest = Digest::new("extrusion");
    for name in names {
        digest.text(name.1);
        match value(*name).filter(|_| name.1 != SECONDARY || colours) {
            Some(v) => digest.text("1").text(&canonical(&v)),
            None => digest.text("0"),
        };
    }
    digest.finish()
}

/// A number a word of an attribute spells.
fn plain_number(word: &str) -> Option<f64> {
    word.parse::<f64>().ok().filter(|n| n.is_finite())
}

/// **A value as a fingerprint counts it**: another program writes a length in its own unit with no edit, so a length is its hundredths of a millimetre, a percentage is to two places, any
/// other number to three, a word is in lower case, and the brackets and runs of white space are one space.
fn canonical(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for word in value.split(|c: char| c.is_ascii_whitespace() || c == '(' || c == ')').filter(|w| !w.is_empty()) {
        if !out.is_empty() {
            out.push(' ');
        }
        if let Some(n) = word.strip_suffix('%').and_then(plain_number) {
            out.push_str(&decimal(n, 2));
            out.push('%');
        } else if let Some(n) = plain_number(word) {
            out.push_str(&decimal(n, 3));
        } else if let Some(length) = crate::read::values::units::length(word) {
            out.push_str(&decimal((length.inches * 2540.0).round(), 0));
            out.push_str("hmm");
        } else {
            out.push_str(&word.to_ascii_lowercase());
        }
    }
    out
}

/// The fingerprint of each cell of [`JUDGED`] over the attributes an element now has, as `value` gives them.
pub(crate) fn stamped(value: impl Fn(Name) -> Option<String>) -> Vec<Stamped> {
    JUDGED.iter().map(|(cell, names)| (*cell, Some(fingerprint(names, &value)))).collect()
}

/// The fingerprints after an edit turned the extrusion off: the bevel's types are judged by `draw:extrusion="false"`, and no other cell by anything.
pub(crate) fn stamped_off() -> Vec<Stamped> {
    JUDGED.iter().map(|(cell, names)| (*cell, (*names == ON.as_slice()).then(|| fingerprint(names, |_| Some("false".to_owned()))))).collect()
}

/// The fingerprints of the turn's cells only, over the attributes `value` gives: for a save that wrote the viewpoint alone.
pub(crate) fn stamped_turn(value: impl Fn(Name) -> Option<String>) -> Vec<Stamped> {
    JUDGED.iter().filter(|(_, names)| *names == TURN.as_slice()).map(|(cell, names)| (*cell, Some(fingerprint(names, &value)))).collect()
}

/// The heights of the bevels that are on, which are in a written depth with `BevelDepthSize`, in inches.
pub(crate) fn bevel_heights(sheet: &Sheet) -> f64 {
    let height = |kind_name: &str, name: &str| if kind(sheet, kind_name) == 0 { 0.0 } else { number(sheet, name).max(0.0) };
    height("BevelTopType", "BevelTopHeight") + height("BevelBottomType", "BevelBottomHeight")
}

/// What the cells of `sheet` give the attributes of `part`, as a digest: two sheets of one digest write the part the same.
fn cells_digest(part: Part, sheet: &Sheet) -> Fp {
    let mut digest = Digest::new("extrusion-cells");
    let cell = |digest: &mut Digest, name: &str| {
        match sheet.cell(name).and_then(|c| c.value.as_ref()) {
            Some(v) => match v.number() {
                Some(n) => digest.text(&decimal(n, 6)),
                None => digest.text(&v.text().to_ascii_lowercase()),
            },
            None => digest.text("-"),
        };
    };
    match part {
        Part::On => {
            digest.text(&SWITCHES.iter().any(|name| kind(sheet, name) != 0).to_string());
        }
        // The thickness the three lengths add up to: a bevel's type alone gives no length.
        Part::Depth => {
            digest.text(&decimal(number(sheet, "BevelDepthSize").max(0.0) + bevel_heights(sheet), 6));
        }
        Part::Turn => {
            for name in part.cells() {
                cell(&mut digest, name);
            }
            // A perspective's viewpoint is made from the size.
            if kind(sheet, "RotationType") == 2 {
                cell(&mut digest, "Width");
                cell(&mut digest, "Height");
            }
        }
        Part::Colour | Part::Light | Part::Material => {
            for name in part.cells() {
                cell(&mut digest, name);
            }
        }
    }
    digest.finish()
}

/// **The cells of each part as digests, in text**: held beside a geometry element that has an extrusion, so that a writer of the model knows which parts changed since the read.
pub(crate) fn parts_digest(sheet: &Sheet) -> String {
    PARTS.map(|part| cells_digest(part, sheet).text()).join(" ")
}

/// Whether the cells of `part` in `sheet` say what the digests `held` ([`parts_digest`]) say they said.
pub(crate) fn part_unchanged(held: &str, part: Part, sheet: &Sheet) -> bool {
    held.split_ascii_whitespace().nth(part.at()).and_then(Fp::parse) == Some(cells_digest(part, sheet))
}

/// ODF's defaults for the attributes a read needs when the file says none (ODF 1.4 Part 3 §19.148 to §19.169).
mod odf_default {
    pub(super) const DEPTH_INCHES: f64 = 0.5;
    pub(super) const SKEW: (f64, f64) = (50.0, 45.0);
    /// The distance along z of `(3.5cm -3.5cm 25cm)`.
    pub(super) const VIEWPOINT_INCHES: f64 = 25.0 / 2.54;
    pub(super) const FIRST_LIGHT: [f64; 3] = [5.0, 0.0, 1.0];
}

/// The numbers of a value such as `10 30` or `(5 0 1)`.
fn numbers<const N: usize>(text: &str) -> Option<[f64; N]> {
    let mut words = text.split(|c: char| c.is_ascii_whitespace() || c == '(' || c == ')').filter(|w| !w.is_empty());
    let mut out = [0.0; N];
    for n in &mut out {
        let word = words.next()?;
        *n = plain_number(word.strip_suffix("deg").unwrap_or(word))?;
    }
    Some(out)
}

/// The corner (`RotationType` 3 to 6) whose angle of is nearest `angle` degrees.
fn nearest_corner(angle: f64) -> f64 {
    let apart = |to: u16| {
        let d = (angle - f64::from(to)).rem_euclid(360.0);
        d.min(360.0 - d)
    };
    let mut best = (3.0, f64::INFINITY);
    for (kind, corner) in [3.0, 4.0, 5.0, 6.0].into_iter().zip(provisional::SKEW_ANGLES) {
        if apart(corner) < best.1 {
            best = (kind, apart(corner));
        }
    }
    best.0
}

/// The cell `name` of the number `value`, in `unit` when it has one.
fn read_cell(name: &'static str, value: f64, unit: &str) -> Option<Read> {
    let cell = Cell::constant(Value::from_number(value)?);
    Some((name, if unit.is_empty() { cell } else { cell.with_unit(unit) }))
}

/// **The cells the markup's attributes of `part` give**, each with its value and unit.
pub(crate) fn cells_of(part: Part, said: &Said<'_>) -> Vec<Read> {
    let cells = match part {
        Part::On => vec![read_cell("BevelTopType", 0.0, ""), read_cell("BevelBottomType", 0.0, "")],
        Part::Depth => vec![depth_cell(said)],
        Part::Turn => turn_cells(said).into(),
        Part::Colour => vec![colour_cell(said)],
        Part::Light => light_cells(said).into(),
        Part::Material => vec![material_cell(said)],
    };
    cells.into_iter().flatten().collect()
}

/// `BevelDepthSize`: the depth's first value, less the bevel heights that are in it.
fn depth_cell(said: &Said<'_>) -> Option<Read> {
    let depth = said
        .get(Ns::Draw, "extrusion-depth")
        .and_then(|t| t.split_ascii_whitespace().next().and_then(crate::read::values::units::length))
        .map_or(odf_default::DEPTH_INCHES, |l| l.inches);
    read_cell("BevelDepthSize", (depth - said.heights).clamp(0.0, MOST / 72.0), "PT")
}

/// `RotationType`, the two angles and `Perspective`.
fn turn_cells(said: &Said<'_>) -> [Option<Read>; 4] {
    let perspective = said.get(Ns::Dr3d, "projection").is_some_and(|v| v.trim() == "perspective");
    let [amount, corner] = said.get(Ns::Draw, "extrusion-skew").and_then(|t| numbers::<2>(&t)).unwrap_or([odf_default::SKEW.0, odf_default::SKEW.1]);
    let kind = if perspective {
        2.0
    } else if amount > 0.0 {
        nearest_corner(corner)
    } else {
        1.0
    };
    let [first, second] = said.get(Ns::Draw, "extrusion-rotation-angle").and_then(|t| numbers::<2>(&t)).unwrap_or([0.0, 0.0]);
    let [about_x, about_y] = provisional::ROTATION_SIGNS;
    let angle = if perspective { perspective_angle(said) } else { 0.0 };
    [
        read_cell("RotationType", kind, ""),
        read_cell("RotationXAngle", (second % 360.0 * about_y).to_radians(), "DEG"),
        read_cell("RotationYAngle", (first % 360.0 * about_x).to_radians(), "DEG"),
        read_cell("Perspective", angle, "DEG"),
    ]
}

/// The angle of view of a perspective: 2 atan(s / 2d), s the shape's larger side and d the viewpoint's distance.
fn perspective_angle(said: &Said<'_>) -> f64 {
    let along = said
        .get(Ns::Draw, "extrusion-viewpoint")
        .and_then(|t| t.trim().strip_suffix(')')?.split_ascii_whitespace().next_back().and_then(crate::read::values::units::length))
        .map_or(odf_default::VIEWPOINT_INCHES, |l| l.inches);
    let d = along / provisional::VIEWPOINT[2];
    if d > 0.0 && said.side > 0.0 { 2.0 * (said.side / (2.0 * d)).atan() } else { 0.0 }
}

/// `BevelDepthColor`: the style's colour of the sides while the extrusion uses it, else the fill's.
fn colour_cell(said: &Said<'_>) -> Option<Read> {
    let own = said.flag("extrusion-color", false).then(|| said.get(Ns::Draw, SECONDARY)).flatten().map(|c| c.to_ascii_lowercase());
    let colour = own.filter(|c| crate::write::is_colour(c)).or_else(|| said.fill.map(str::to_ascii_lowercase));
    colour.filter(|c| crate::write::is_colour(c)).map(|c| ("BevelDepthColor", Cell::constant(Value::from_text(&c))))
}

/// `BevelMaterialType`, by the first of the rules that holds.
fn material_cell(said: &Said<'_>) -> Option<Read> {
    let draft = said.get(Ns::Dr3d, "shade-mode").is_some_and(|v| v.trim() == "draft");
    let kind = if draft {
        8.0
    } else if said.flag("extrusion-metal", false) {
        4.0
    } else if !said.flag("extrusion-light-face", true) {
        7.0
    } else if said.share("extrusion-specularity").is_some_and(|s| s > 0.0) {
        3.0
    } else {
        1.0
    };
    read_cell("BevelMaterialType", kind, "")
}

/// `BevelLightingType` and `BevelLightingAngle`.
fn light_cells(said: &Said<'_>) -> [Option<Read>; 2] {
    let dark = |local: &'static str| said.share(local) == Some(0.0);
    let flat = dark("extrusion-first-light-level") && dark("extrusion-second-light-level");
    let [x, y, _] = said.get(Ns::Draw, "extrusion-first-light-direction").and_then(|t| numbers::<3>(&t)).unwrap_or(odf_default::FIRST_LIGHT);
    let [sx, sy, _] = provisional::LIGHT_SIGNS;
    // The azimuth is clockwise from the top of the face, whose y runs down; a light from straight ahead has none.
    let key = bevel::rig(1).and_then(|r| r.key).map_or(0.0, |k| k.azimuth);
    let (across, down) = (x * sx, y * sy);
    let turned = if across == 0.0 && down == 0.0 { 0.0 } else { (across.atan2(-down).to_degrees() - key).rem_euclid(360.0) };
    // To two places, as the controls show it.
    let turned = (turned * 100.0).round() / 100.0;
    [
        read_cell("BevelLightingType", if flat { 12.0 } else { 1.0 }, ""),
        read_cell("BevelLightingAngle", if turned >= 360.0 { 0.0 } else { turned }, ""),
    ]
}

/// The distance of the viewpoint of the shape's perspective, `None` for a view that has none.
fn perspective_distance(sheet: &Sheet) -> Option<f64> {
    (kind(sheet, "RotationType") == 2).then(|| distance(sheet)).flatten()
}

/// Whether an edit that changed no cell of [`CELLS`] changed the perspective's viewpoint all the same: the shape's size did, and the viewpoint's distance is made from it.
pub(crate) fn viewpoint_moved(was: &Sheet, now: &Sheet) -> bool {
    let along = |sheet: &Sheet| perspective_distance(sheet).map(|d| decimal(d, 6));
    along(was) != along(now)
}

/// Whether the distance of the viewpoint `held` is another than the one of the shape's perspective now (never for a view that has none).
pub(crate) fn viewpoint_stale(sheet: &Sheet, held: Option<&str>) -> bool {
    let Some(d) = perspective_distance(sheet) else { return false };
    let along = held.and_then(|text| text.trim().strip_suffix(')')?.split_ascii_whitespace().next_back().and_then(values::units::length));
    along.is_none_or(|z| (z.inches - d * provisional::VIEWPOINT[2]).abs() > 0.001)
}

/// Whether `sheet` says, with a switch of its own, whether there is an extrusion: only then may an edit turn a file's off.
pub(crate) fn has_a_switch(sheet: &Sheet) -> bool {
    SWITCHES.iter().any(|name| sheet.cell(name).is_some())
}

/// The stamp of the cells of [`CELLS`] in `sheet`: what the reader holds beside a geometry that has an extrusion, so that a writer can tell whether an effect changed since.
pub(crate) fn stamp(sheet: &Sheet) -> Stamp {
    stamp_cells(sheet, &CELLS)
}

fn number(sheet: &Sheet, name: &str) -> f64 {
    sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).filter(|n| n.is_finite()).unwrap_or(0.0)
}

/// A cell that holds a type: a whole number.
#[expect(clippy::cast_possible_truncation, reason = "a finite cell's rounded value saturates at i64's range")]
fn kind(sheet: &Sheet, name: &str) -> i64 {
    // (A cast of a float saturates.)
    number(sheet, name).round() as i64
}

/// `value` to `places` decimals as a plain decimal, with no exponent, no trailing zero and no `-0`; from [`PLAIN_BELOW`] on with an exponent, which nothing that is written has (the caller of
/// a text to write bounds the value).
fn decimal(value: f64, places: usize) -> String {
    let value = if value.is_finite() { value } else { 0.0 };
    if value.abs() >= PLAIN_BELOW {
        return format!("{value:e}");
    }
    let text = format!("{value:.places$}");
    let text = if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.') } else { text.as_str() };
    if text == "-0" { "0".to_owned() } else { text.to_owned() }
}

fn percent(share: f64) -> String {
    format!("{}%", decimal(share.clamp(0.0, 1.0) * 100.0, 4))
}

/// The angle cell `name` (radians in the model) in degrees, with its own sign; past a whole turn, what is left of it.
fn degrees(sheet: &Sheet, name: &str) -> f64 {
    let degrees = number(sheet, name).to_degrees();
    if degrees.is_finite() { degrees % 360.0 } else { 0.0 }
}

/// `BevelLightingAngle` in degrees: its value is degrees, and radians when it says its unit is degrees.
fn lighting_angle(sheet: &Sheet) -> f64 {
    let in_radians = sheet.cell("BevelLightingAngle").is_some_and(|c| c.unit.as_deref().is_some_and(|u| u.eq_ignore_ascii_case("DEG")));
    if in_radians { degrees(sheet, "BevelLightingAngle") } else { number(sheet, "BevelLightingAngle") % 360.0 }
}

fn direction(azimuth: f64) -> String {
    let [x, y, z] = bevel::direction(azimuth);
    let [sx, sy, sz] = provisional::LIGHT_SIGNS;
    format!("({} {} {})", decimal(x * sx, 6), decimal(y * sy, 6), decimal(z * sz, 6))
}

/// The distance of the viewpoint of a perspective of `Perspective` radians on a shape of the sheet's size, in inches: the larger side over 2 tan of half the angle. `None` when that is no
/// distance (an angle of 0 or of a half turn and more, a shape of no size).
fn distance(sheet: &Sheet) -> Option<f64> {
    let angle = number(sheet, "Perspective");
    if !(angle > 0.0 && angle < std::f64::consts::PI) {
        return None;
    }
    let side = number(sheet, "Width").abs().max(number(sheet, "Height").abs());
    let d = side / (2.0 * (angle / 2.0).tan());
    (d.is_finite() && d > 0.0).then(|| d.min(MOST))
}

/// The `draw:extrusion-viewpoint` at the distance `d`: `x` and `y` are those of `held` (the file's own viewpoint, which no cell takes) where it holds three parts.
fn viewpoint(d: f64, held: Option<&str>) -> String {
    let [x, y, along] = provisional::VIEWPOINT;
    let kept = held.and_then(|text| {
        let inner = text.trim().strip_prefix('(')?.strip_suffix(')')?;
        let mut parts = inner.split_ascii_whitespace();
        let (x, y, _) = (parts.next()?, parts.next()?, parts.next()?);
        parts.next().is_none().then(|| (x.to_owned(), y.to_owned()))
    });
    let (x, y) = kept.unwrap_or_else(|| (format!("{}in", decimal(x, 6)), format!("{}in", decimal(y, 6))));
    format!("({x} {y} {}in)", decimal(d * along, 6))
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/odg/src/extrusion/tests.rs"]
mod tests;
