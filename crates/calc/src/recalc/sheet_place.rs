//! Where a sheet is, as numbers and fixed words: what a report names a sheet by.

use diacraft_doc::Owner;

/// Where a sheet is, as numbers and fixed words: what a report names a sheet by. It holds no name a person made up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetPlace {
    /// The `DocumentSheet`.
    Document,
    /// A style sheet, by its `ID`.
    Style(u32),
    /// A page's sheet, by the page's `ID`.
    Page(u32),
    /// A master's sheet, by the master's `ID`.
    Master(u32),
    /// A shape of the page's or the master's part: its own `ID` (`None` when the shape could not be found again), and how deep it sits (1 for a
    /// shape directly in the part).
    Shape { owner: Owner, id: Option<u32>, depth: u32 },
}

impl SheetPlace {
    /// The place as a report words it: `document`, `style:<id>`, `page:<id>`, `master:<id>`, `page:<id>/shape:<ID>`, `master:<id>/shape:<ID>`.
    pub fn label(&self) -> String {
        match self {
            SheetPlace::Document => "document".to_owned(),
            SheetPlace::Style(id) => format!("style:{id}"),
            SheetPlace::Page(id) => format!("page:{id}"),
            SheetPlace::Master(id) => format!("master:{id}"),
            SheetPlace::Shape { owner, id, .. } => {
                let part = match owner {
                    Owner::Page(id) => format!("page:{id}"),
                    Owner::Master(id) => format!("master:{id}"),
                };
                match id {
                    Some(id) => format!("{part}/shape:{id}"),
                    None => part,
                }
            }
        }
    }
}
