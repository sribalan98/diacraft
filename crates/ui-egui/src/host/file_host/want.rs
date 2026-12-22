//! What a file is chosen for: the kind decides what the host lets the person choose.

/// What a file is chosen for: the kind decides what the host lets the person choose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Want {
    /// A drawing, a stencil or a template to open (`file.open`), and what is dropped on the page.
    Drawing,
    /// A stencil to open beside the drawing (`stencil.open`).
    Stencil,
    /// A picture to insert (`insert.picture`).
    Picture,
    /// A delimited employee file or workbook for organization chart import.
    EmployeeTable,
    /// A workbook that a data set is read from (`data.import`), chosen in the Data Selector.
    DataWorkbook,
    /// A text file that a data set is read from, chosen in the Data Selector.
    DataText,
    /// A workbook or a text file that a data set is read from, chosen in Quick Import.
    DataFile,
    /// A Hunspell `.aff` or `.dic` file, or an archive of them, to add as a dictionary (`language.add_dictionary`): one file is chosen at a time.
    Dictionary,
}

impl Want {
    /// Whether the file is one a data set is read from: it is read several times, so the page holds it until the dialog lets it go.
    pub fn is_data(self) -> bool {
        matches!(self, Want::DataWorkbook | Want::DataText | Want::DataFile)
    }
}
