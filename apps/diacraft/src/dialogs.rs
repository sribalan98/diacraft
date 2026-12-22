//! The native Open dialog: the desktop's own file chooser, through `rfd` (the portal on Linux, the system's dialog elsewhere), and the message box of a start that failed.
//!
//! The window runs the chooser on a thread of its own (`FilePicker` in the window crate), because it blocks until the person
//! chooses or cancels. This file is the app's alone: the window crate depends on no dialog library, so it builds for the web, where
//! the Open controls stay disabled.

use std::sync::Arc;

use diacraft_ui_egui::DataPickers;
use diacraft_ui_egui::ExportPicker;
use diacraft_ui_egui::FilePicker;
use diacraft_ui_egui::kinds::{
    DATA_FILE_EXTENSIONS, DATA_TEXT_EXTENSIONS, DATA_WORKBOOK_EXTENSIONS, DICTIONARY_EXTENSIONS_DESKTOP, EMPLOYEE_TABLE_EXTENSIONS, OPEN_GROUPS,
    PICTURE_EXTENSIONS, STENCIL_EXTENSIONS,
};
use diacraft_ui_egui::{SavePicker, SaveRequest};

/// The title of the chooser of the file a hyperlink points at ((c)).
const LINK_FILE_TITLE: &str = "Link to File";

/// The title of the Export dialog: it writes a picture of a page or a copy of the drawing.
const EXPORT_TITLE: &str = "Export";

/// The filters of the Export dialog, in the order it lists them: the three pictures of a page, a web page of the whole drawing (`.htm` is its other name), a presentation
/// of its pages, then a diagram of the whole drawing, alone and inside a picture of a page, then one page as a scene (the label is the owner's).
const EXPORT_FILTERS: [(&str, &[&str]); 11] = [
    ("PNG image (.png)", &["png"]),
    ("SVG drawing (.svg)", &["svg"]),
    ("PDF document (.pdf)", &["pdf"]),
    ("Web page (.html)", &["html", "htm"]),
    ("Presentation (.pptx)", &["pptx"]),
    ("draw.io diagram (.drawio)", &["drawio"]),
    ("draw.io diagram in an SVG image (.drawio.svg)", &["drawio.svg"]),
    ("draw.io diagram in a PNG image (.drawio.png)", &["drawio.png"]),
    (diacraft_engine::file::ExcalidrawExport::Scene.label(), &["excalidraw"]),
    (diacraft_engine::file::ExcalidrawExport::Png.label(), &["excalidraw.png"]),
    (diacraft_engine::file::ExcalidrawExport::Svg.label(), &["excalidraw.svg"]),
];

/// The filters of the Open dialog, in the order it lists them, the first the one it selects: the groups of [`OPEN_GROUPS`], then every file so a file with another name can be tried
/// (the window says plainly if it is not a drawing).
fn open_filters() -> [(&'static str, &'static [&'static str]); 13] {
    std::array::from_fn(|at| OPEN_GROUPS.get(at).copied().unwrap_or(("All files", &["*"])))
}

/// The chooser for File, Open: DiaCraft's own files first (`open_filters`).
pub fn open_picker() -> FilePicker {
    Arc::new(|| {
        let mut dialog = rfd::FileDialog::new().set_title("Open a drawing");
        for (label, extensions) in open_filters() {
            dialog = dialog.add_filter(label, extensions);
        }
        dialog.pick_file()
    })
}

/// The chooser for Compare Drawings' Browse: the drawing types File, Open lists, under a title of its own.
pub fn compare_picker() -> FilePicker {
    Arc::new(|| {
        let mut dialog = rfd::FileDialog::new().set_title("Choose the drawing to compare it with");
        for (label, extensions) in open_filters() {
            dialog = dialog.add_filter(label, extensions);
        }
        dialog.pick_file()
    })
}

/// The chooser for the Compare pane's Save Results: a name to start with and CSV as the only kind. A name that comes back without an extension gets `.csv` from the window.
pub fn compare_results_picker() -> ExportPicker {
    Arc::new(|suggestion: String| {
        rfd::FileDialog::new()
            .set_title("Save the changes as a CSV file")
            .set_file_name(suggestion)
            .add_filter("CSV file (.csv)", &["csv"])
            .save_file()
    })
}

/// The chooser for More Shapes, Open Stencil: the stencil kinds as the filter, DiaCraft's own first, and every file as a second so that a file with another name can be tried
/// (the engine says plainly if it is not a stencil).
pub fn stencil_picker() -> FilePicker {
    Arc::new(|| {
        rfd::FileDialog::new().set_title("Open a stencil").add_filter("Stencils", &STENCIL_EXTENSIONS).add_filter("All files", &["*"]).pick_file()
    })
}

/// The chooser for Insert, Pictures: the picture types as the filter, and every file as a second so that a file with another name can be tried (the engine says plainly if it is not a
/// picture).
pub fn picture_picker() -> FilePicker {
    Arc::new(|| {
        rfd::FileDialog::new().set_title("Insert a picture").add_filter("Pictures", &PICTURE_EXTENSIONS).add_filter("All files", &["*"]).pick_file()
    })
}

/// The chooser for Options, Language, Add a dictionary from a file: a Hunspell pair's `.aff` or `.dic`, or an archive that holds pairs, and every file as a second filter (the engine says
/// plainly if it holds no dictionary).
pub fn dictionary_picker() -> FilePicker {
    Arc::new(|| {
        rfd::FileDialog::new()
            .set_title("Add a dictionary")
            .add_filter("Dictionaries", &DICTIONARY_EXTENSIONS_DESKTOP)
            .add_filter("All files", &["*"])
            .pick_file()
    })
}

/// The chooser for the Hyperlinks dialog's Local File: every file, with no filter. The window puts the path chosen into the link's address and opens nothing.
pub fn link_file_picker() -> FilePicker {
    Arc::new(|| rfd::FileDialog::new().set_title(LINK_FILE_TITLE).pick_file())
}

/// Choose an employee table for the Organization Chart wizard.
pub fn employee_picker() -> FilePicker {
    Arc::new(|| rfd::FileDialog::new().set_title("Import employee data").add_filter("Employee tables", &EMPLOYEE_TABLE_EXTENSIONS).pick_file())
}

/// The choosers of the file a data set is read from (Data, External Data): the Data Selector asks for a workbook or a text file, Quick Import for either.
/// The older workbook types are not listed: DiaCraft does not read them, and the engine says so when one is chosen from All files.
pub fn data_pickers() -> DataPickers {
    DataPickers {
        workbook: data_picker("Choose a workbook", "Excel workbooks (.xlsx, .xlsm)", &DATA_WORKBOOK_EXTENSIONS),
        text: data_picker("Choose a text file", "Text files (.csv, .tsv, .txt)", &DATA_TEXT_EXTENSIONS),
        any: data_picker("Choose the file to import", "Workbooks and text files", &DATA_FILE_EXTENSIONS),
    }
}

fn data_picker(title: &'static str, kinds: &'static str, extensions: &'static [&'static str]) -> FilePicker {
    Arc::new(move || rfd::FileDialog::new().set_title(title).add_filter(kinds, extensions).add_filter("All files", &["*"]).pick_file())
}

/// The extensions a Save kind's filter lists: its own, and, for the diagram inside a picture that the name `suggested` ends as, the picture's too: the XDG portal's fallback that
/// sets the chosen type's extension replaces the last part of a name whose extension the filter does not list, which would give `flow.drawio.drawio.svg`.
fn filter_extensions<'a>(suggested: &str, extension: &'a str) -> Vec<&'a str> {
    match extension.rsplit_once('.') {
        Some((_, last)) if suggested.to_ascii_lowercase().ends_with(&format!(".{extension}")) => vec![extension, last],
        _ => vec![extension],
    }
}

/// The chooser for File, Save As: a name to start with (the drawing's) and the kinds of file the window asks it to offer, **the drawing's own first** (the dialog selects its
/// first kind). Which kinds, and in what order, is the window's request ([`SaveRequest`]): it asks the engine which saves are written, and this keeps no list of its own.
/// **The dialog keeps the name's extension in step with the kind chosen** (`rfd` is pinned to the fork that does this on each system, in `[patch.crates-io]`): the name starts with
/// the first kind's extension, so that is the one the dialog selects, and choosing another kind changes it to that kind's, unless the person typed an extension of their own. A name that
/// still comes back without an extension (a dialog that does not set one, such as the zenity fallback on Linux) gets the drawing's own type from the window.
pub fn save_picker() -> SavePicker {
    Arc::new(|request: SaveRequest| {
        let mut dialog = rfd::FileDialog::new().set_title("Save the drawing").set_file_name(request.name.as_str());
        // The drawing made of a diagram has no file: the dialog starts in the folder the diagram came from.
        if let Some(directory) = &request.directory {
            dialog = dialog.set_directory(directory);
        }
        for kind in &request.kinds {
            dialog = dialog.add_filter(kind.label, &filter_extensions(&request.name, kind.extension));
        }
        dialog.save_file()
    })
}

/// The chooser for File, Export: a name to start with (the drawing's, as a PNG) and the kinds the engine writes as the filters (`EXPORT_FILTERS`). As in [`save_picker`], the dialog gives the name
/// the extension of the kind chosen; a name that comes back without an extension gets `.png` from the window, and one with another extension is told so in words.
pub fn export_picker() -> ExportPicker {
    Arc::new(|suggestion: String| {
        let mut dialog = rfd::FileDialog::new().set_title(EXPORT_TITLE).set_file_name(suggestion);
        for (label, extensions) in EXPORT_FILTERS {
            dialog = dialog.add_filter(label, extensions);
        }
        dialog.save_file()
    })
}

/// The chooser for the Run Report step's Browse: a name to start with (the report's, with `.csv`) and CSV as the only kind. A name that comes back with no type
/// gets `.csv` from the window, and one with another type is told so in words.
pub fn csv_picker() -> ExportPicker {
    Arc::new(|suggestion: String| {
        rfd::FileDialog::new().set_title("Save report as").set_file_name(suggestion).add_filter("CSV file (.csv)", &["csv"]).save_file()
    })
}

/// The chooser for the Print view's Save as PDF: a name to start with (the drawing's, as a PDF) and PDF as the only kind. A name that comes back without an
/// extension gets `.pdf` from the window; one with another extension is told so in words.
pub fn print_pdf_picker() -> ExportPicker {
    Arc::new(|suggestion: String| {
        rfd::FileDialog::new()
            .set_title("Save what would be printed as a PDF")
            .set_file_name(suggestion)
            .add_filter("PDF document (.pdf)", &["pdf"])
            .save_file()
    })
}

/// The message box of a start that failed (`failure`): the system's own (`rfd`: `MessageBoxW` on Windows, an alert on macOS, zenity on Linux), with an error icon and one OK button.
/// It waits until the person closes it. Where the system has no way to show it (Linux with no zenity) it shows nothing: the log and standard error have the text.
pub fn failure_box(title: &str, body: &str) {
    // The answer of a box with one button says nothing; there is nobody to tell if it could not be shown.
    let _ = rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title(title)
        .set_description(body)
        .set_buttons(rfd::MessageButtons::Ok)
        .show();
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft/src/dialogs/tests.rs"]
mod tests;
