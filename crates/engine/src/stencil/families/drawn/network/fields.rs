//! The Shape Data and the label of a device (of
//!). The rows are the reference's, by name, in two of its groups: *equipment* and *network*. The labels are the row
//! names in spaced words; every row is text and starts empty, but `NetworkName`, which starts as the device's kind.
//!
//! The label is two fields of the master's text, `NetworkName` over `IPAddress`, below the figure and flowing down from its top. The `device!` macro makes a master's
//! four statics (rows, text, dress, extras) from its kind at compile time, and Cloud Services calls the same pieces.

use crate::stencil::dress::{CharRow, Dress, FieldDef, FieldKind, FieldText, TextSpec};

#[macro_use]
mod device_macro {
    /// Makes the statics of a device inside a module of its own: `module::MORE` is the master's extras. `kind` is the text the name starts as, and the braces, when there are
    /// any, are fields of the dress that differ from [`device_dress`] (a fill, a line weight).
    macro_rules! device {
        ($module:ident, $kind:literal) => {
            $crate::stencil::network::fields::device!($module, $kind, {});
        };
        ($module:ident, $kind:literal, { $($over:tt)* }) => {
            mod $module {
                use $crate::stencil::dress::{Dress, FieldDef, FieldText, More};
                use $crate::stencil::network::fields;

                static DATA: [FieldDef; fields::COUNT] = fields::data($kind);
                static TEXT: [FieldText; 2] = fields::label($kind);
                static DRESS: Dress = Dress { $($over)* ..fields::device_dress(&DATA, &TEXT) };
                pub(super) static MORE: More = More { dress: Some(&DRESS), hidden: false, brings: &[] };
            }
        };
    }

    pub(crate) use device;
}

pub(in crate::stencil) use device_macro::device;

/// How many rows a device holds.
pub(in crate::stencil) const COUNT: usize = 17;

/// The rows a device holds, in the order the Shape Data window lists them: equipment (0 to 8) and network (9 to 16).
const ROWS: [FieldDef; COUNT] = [
    row("Manufacturer", "Manufacturer", "Who makes the device"),
    row("ProductNumber", "Product Number", "The maker's product number"),
    row("PartNumber", "Part Number", "The part number"),
    row("ProductDescription", "Product Description", "What the product is"),
    row("AssetNumber", "Asset Number", "The asset number on the device's tag"),
    row("SerialNumber", "Serial Number", "The serial number"),
    row("Location", "Location", "Where the device is"),
    row("Building", "Building", "The building it is in"),
    row("Room", "Room", "The room it is in"),
    row("NetworkName", "Network Name", "The device's name on the network"),
    row("IPAddress", "IP Address", "The device's address on the network"),
    row("SubnetMask", "Subnet Mask", "The subnet mask"),
    row("MACAddress", "MAC Address", "The hardware address"),
    row("AdminInterface", "Admin Interface", "How the device is managed"),
    row("NumberofPorts", "Number of Ports", "How many ports the device has"),
    row("CommunityString", "Community String", "The management community string"),
    row("NetworkDescription", "Network Description", "What the device does on the network"),
];

/// The index of `NetworkName` in [`ROWS`]: the one row that does not start empty.
const NETWORK_NAME: usize = 9;

/// The name at 9 points and the address at 8, in the style's colour.
static LABEL_CHARS: [CharRow; 2] = [CharRow { size_pt: 9.0, style: 0, color: None }, CharRow { size_pt: 8.0, style: 0, color: None }];

/// `VerticalAlign` 0: the text flows down from the top of its block. The block is below the figure, and two lines of text would otherwise be centred on it and climb onto the figure. (A dress
/// has no field for a text block's cells, so the cell goes in with the protection cells, which are written as plain numbers.)
static TOP_ALIGNED: [(&str, f64); 1] = [("VerticalAlign", 0.0)];

/// A text row of Shape Data that starts empty.
const fn row(name: &'static str, label: &'static str, prompt: &'static str) -> FieldDef {
    FieldDef { row: name, label, kind: FieldKind::String, value: "", prompt }
}

/// The rows a device holds, in order, with `NetworkName` starting as `kind`.
pub(in crate::stencil) const fn data(kind: &'static str) -> [FieldDef; COUNT] {
    let mut out = ROWS;
    out[NETWORK_NAME].value = kind;
    out
}

/// The label: `NetworkName` over `IPAddress`, the name's shown form starting as `kind` and the address's empty.
pub(in crate::stencil) const fn label(kind: &'static str) -> [FieldText; 2] {
    [
        FieldText { formula: "Prop.NetworkName", shown: kind, char_row: 0, line_after: true },
        FieldText { formula: "Prop.IPAddress", shown: "", char_row: 1, line_after: false },
    ]
}

/// The dress of a device: its Shape Data, the label over two fields of the data, `ObjType` 1 (a shape people join) and the text top aligned.
pub(in crate::stencil) const fn device_dress(data: &'static [FieldDef], text: &'static [FieldText]) -> Dress {
    Dress { text: TextSpec::Fields(text), chars: &LABEL_CHARS, data, locks: &TOP_ALIGNED, obj_type: Some(1), ..Dress::NONE }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/stencil/families/drawn/network/fields/tests.rs"]
mod tests;
