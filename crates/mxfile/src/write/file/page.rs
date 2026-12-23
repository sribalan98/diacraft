//! One page of the file.

use super::{FileCell, Wrapper};

/// One page of the file.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    /// `p<ID>` (W-R3).
    pub id: String,
    pub name: String,
    /// `diacraftUnits` (W-R3): the code of the page's measurement units; the default is `IN`, Inches (decimal), which a cell with no unit holds.
    pub units: String,
    /// `pageWidth`, `pageHeight` in px and `pageScale`.
    pub width: f64,
    pub height: f64,
    pub scale: f64,
    /// `background`: `#RRGGBB`.
    pub background: Option<String>,
    /// `backgroundImage`'s page link.
    pub background_page: Option<BackgroundPage>,
    /// The page's data: the root cell's wrapper properties (W-R6). Names are held by W-R9 here too.
    pub data: Vec<(String, String)>,
    /// The page's tags (W-R6): the root wrapper's `tags` attribute, written when not empty.
    pub tags: Option<String>,
    /// In order; the first is `1` (W-R6). Empty means one layer `1` with no name.
    pub layers: Vec<Layer>,
    /// In the order they are written (W-R6): each after its parent.
    pub cells: Vec<FileCell>,
}

/// A background page's link.
#[derive(Clone, Debug, PartialEq)]
pub struct BackgroundPage {
    /// The background page's `p<ID>`.
    pub id: String,
    pub width: f64,
    pub height: f64,
}

/// A layer of a page.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layer {
    /// `1`, `L2`, `L3`, … (W-R6).
    pub id: String,
    /// Empty: no `value` written.
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    /// The wrapper's `link`.
    pub link: Option<String>,
    /// What the layer's wrapper holds beside the link: a layer is wrapped when it holds either.
    pub wrapper: Wrapper,
}

impl Default for Page {
    fn default() -> Self {
        Page {
            id: String::new(),
            name: String::new(),
            units: "IN".to_owned(),
            width: 0.0,
            height: 0.0,
            scale: 0.0,
            background: None,
            background_page: None,
            data: Vec::new(),
            tags: None,
            layers: Vec::new(),
            cells: Vec::new(),
        }
    }
}
