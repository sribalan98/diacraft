//! Helpers of the ribbon enabled-control check.

use diacraft_ui_egui::ribbon::spec::{self, all_tabs};
use serde_json::json;

use crate::support::{Window, run_command};

const WORKING_CONTROLS: &[&str] = &[
    "PointerTool",
    "ConnectorTool",
    "TextTool",
    "TextBlockTool",
    "DrawingToolsMenu",
    "SelectMenu",
    "ShowRuler",
    "ShowGrid",
    "ShowGuides",
    "TaskPanesMenu",
    "ZoomFitToWindow",
    "ZoomPageWidth",
    "BlankPageInsertMenu",
    "TextBoxInsertMenu",
    "PageOrientation",
    "PageSize",
    "AutoSizePage",
    "PageSetupDialog",
    "PageSetupPageDialog",
    // The Layout group's launcher opens Page Setup on Layout and Routing.
    "PageSetupLayoutAndRoutingDialog",
    "DynamicGrid",
    "ConnectionPoints",
    "AutoConnect",
    "SnapAndGlueDialog",
    "SnapToggle",
    "SnapToGrid",
    "ZoomDialog",
    "ThemesGallery",
    // Design, Backgrounds: the Backgrounds and Borders & Titles galleries put a design on the page wherever there is a drawing.
    "BackgroundsGallery",
    "BordersAndTitlesGallery",
    "ConnectorsGallery",
    "LassoSelect",
    "FindMenu",
    "LayersMenu",
    "FlyoutAnchorInsertPictures",
    // The Insert tab's Container gallery adds a container wherever there is a drawing.
    "ContainerGallery",
    "CalloutGallery",
    // The Data tab's Shape Data Window box opens the pane wherever there is a drawing.
    "ShapeDataWindow",
    // The Data tab's Data Graphic Fields box opens the pane wherever there is a drawing.
    "DataOptionsPane",
    // The Data tab's Advanced Data Graphics menu: Create New Data Graphic... and Apply after Linking Data to Shapes work wherever there is a drawing.
    "DataGraphicsGallery",
    // The Data tab's Insert Legend menu: Horizontal and Vertical work wherever there is a drawing.
    "LegendInsertGallery",
    // The Data tab's External Data Window box opens that window wherever there is a drawing, with data or without.
    "ExternalDataWindow",
    // The Review tab's Comments group: New Comment and the split button of the Comments pane.
    "ReviewNewComment",
    "CommentsPaneSplitButton",
    // Review, Accessibility, Check Accessibility opens the Accessibility pane wherever there is a drawing.
    "AccessibilityChecker",
    // Process, Diagram Validation, Check Diagram and Issues Window work wherever there is a drawing; the Ignore menu waits for an issue.
    "DiagramCheckMenu",
    "IssuesWindow",
    // View, Show, Page Breaks is a box of the drawing; the Position menu and Re-Layout Page wait for a shape.
    "ShowPageBreaks",
    // Review, Language: Set Proofing Language and Language Preferences open their windows.
    "LanguageCommands",
    // Review, Reports, Shape Reports opens the Reports dialog wherever there is a drawing.
    "ShapeReports",
    // Review, Compare, Compare Drawings opens the dialog of Compare Drawings wherever there is a drawing.
    "CompareDrawings",
    // Data, External Data, Quick Import and Custom Import open their dialogs wherever there is a drawing.
    "QuickDataLinkDataToShapes",
    "DataLinkDataToShapes",
    // Data, External Data, Refresh All: its own part waits for a data set, but the menu's check item Autolink After Refresh is live wherever there is a drawing
    // with no data set, so the split button is live.
    "RefreshMenu",
    // View, Show's launcher opens the Ruler & Grid dialog wherever there is a drawing.
    "RulerAndGridDialog",
    // View, Views, Presentation Mode starts the mode wherever there is a drawing.
    "ViewFullScreenView",
    // Home, Font, Paragraph and Shape Styles set what the next shapes drawn take with nothing selected: the 22 controls of the
    // reference's live list, and the three text direction buttons, which send the same commands. Rotate Text, Quick Styles, Effects and the Font and Paragraph launchers wait for a shape.
    "Font",
    "FontSize",
    "FontSizeIncrease",
    "FontSizeDecrease",
    "Bold",
    "Italic",
    "Underline",
    "Strikethrough",
    "ChangeCaseDialogClassic",
    "FontColorGallery",
    "TextAlignTop",
    "TextAlignMiddle",
    "TextAlignBottom",
    "Bullets",
    "TextDirectionLeftToRight",
    "TextDirectionRightToLeft",
    "AlignLeft",
    "AlignCenter",
    "AlignRight",
    "AlignJustify",
    "TextDirectionVertical",
    "IndentDecreaseWord",
    "IndentIncreaseWord",
    "FillColorGallery",
    "LineColorGallery",
    // Help, Help opens the Help pane, with or without a drawing.
    "Help",
    // View, Window: New Window opens another window of the drawing and Switch Windows lists the windows, wherever there is a drawing.
    "WindowNew",
    "WindowSwitchWindowsMenuWord",
];

pub(super) fn show_language_controls(window: &mut Window) {
    // A right-to-left and an East Asian language show the direction buttons and Vertical Text, which this walk expects (`lang_ui.rs`).
    run_command(window, "language.editing", json!({"languages": ["en-US", "ar-SA", "ja-JP"]}));
}

pub(super) fn enabled_controls_seen(window: &mut Window) -> Vec<&'static str> {
    let mut enabled_seen = Vec::new();
    // Developer, Org Chart, Container Format and Cross-Functional Flowchart are not on the row until their object is there (the last two are tested in `container.rs` and `swimlane.rs`).
    for tab in all_tabs()
        .into_iter()
        .filter(|t| !matches!(t.label, "Developer" | "Org Chart" | "Container Format" | "Cross-Functional Flowchart" | "ShapeSheet Design"))
    {
        run_command(window, "window.tab", json!({ "tab": tab.label }));
        for group in tab.groups {
            let mut tops = group.top_level();
            tops.extend(group.launcher.iter());
            for ctl in tops {
                let name = format!("ribbon.{}.{}", tab.label, ctl.id);
                let Some(drawn) = window.state().element(&name) else { panic!("{name} was not drawn") };
                // The Shape Styles launcher asks for a selection in its arguments, which a command alone cannot say: its own test holds it.
                if ctl.id == "ObjectFormatDialog" {
                    assert!(!drawn.enabled, "{name}: the launcher waits for a selection");
                    continue;
                }
                // The Data Graphics gallery waits for a page with shapes, which its command alone cannot say: `data_graphic_fields.rs` holds it.
                if ctl.id == "DataGraphicCalloutsGallery" {
                    assert!(!drawn.enabled, "{name}: the gallery waits for a shape");
                    continue;
                }
                let wired = |c: &spec::Ctl| {
                    // A gallery follows its own command: its strip is its main action, and a menu row inside it may be about
                    // something else (the Variants menu's colour sets wait with the variants for a theme).
                    if c.kind == spec::Kind::Gallery {
                        return c.command.is_some_and(|cmd| window.state().command_enabled(cmd).is_ok());
                    }
                    let mut any = false;
                    c.walk(&mut |i| any |= i.command.is_some_and(|cmd| window.state().command_enabled(cmd).is_ok()));
                    any
                };
                assert_eq!(drawn.enabled, wired(ctl), "{name}: enabled {} but wired {}", drawn.enabled, wired(ctl));
                if drawn.enabled {
                    enabled_seen.push(ctl.id);
                }
            }
        }
    }
    enabled_seen
}

pub(super) fn controls_that_work_are_enabled(enabled_seen: &[&str]) {
    // The controls that work today: Pointer Tool, Connector, Text and Text Block, the Drawing Tools menu, Select (it holds Select All), Ruler, Grid, Guides,
    // Task Panes (it holds Shapes), Fit to Window, Page Width, New Page and Text Box (split buttons: their own parts add a page and turn the Text tool on), and the Design tab's
    // Orientation, Size, Auto Size and the launchers of Page Setup, and
    // the View tab's Dynamic Grid, Connection Points and the launcher of Visual Aids, the Snap & Glue dialog, and its Snap and Snap to Grid boxes
    // and the Zoom dialog's button, and the Design tab's Themes gallery and Connectors menu; its Variants gallery waits for a theme, as its variants do,
    // the Draw tab's Lasso Select, the Home tab's Find menu (it holds Find and Replace) and the Insert tab's Pictures menu (Link, Field and Symbol need a shape selected) and its Callout gallery.
    for &id in WORKING_CONTROLS {
        assert!(enabled_seen.contains(&id), "{id} should work: {enabled_seen:?}");
    }
}

pub(super) fn ninety_controls_are_enabled(enabled_seen: &[&str]) {
    // 90 controls are enabled, the controls of the ribbon whose command can run now or whose menu holds one that can.
    assert_eq!(enabled_seen.len(), 90, "{enabled_seen:?}");
}
