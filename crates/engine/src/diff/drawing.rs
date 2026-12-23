//! What the drawing holds beside its pages, masters and style sheets: the cells of its own sheet, one item each, and the things it holds as a whole, one item
//! for each that changed.

use std::collections::HashSet;

use diacraft_doc::data_sets::DataSet;
use diacraft_doc::lang::document_language;
use diacraft_doc::{Document, RawNode, SheetRef};
use diacraft_units::Unit;

use super::sheets::{Mode, SheetCtx};
use super::show::sentence;
use super::{Item, Kind, Side, Walk};
use crate::check::meter::Stop;
use crate::draw::protect::settings::box_is_on;
use crate::snap::SnapSettings;

/// The cells of the document's sheet that set how it is looked at or its preview picture saved, which are no change.
const VIEW_CELLS: [&str; 5] = ["ViewMarkup", "AddMarkup", "LockPreview", "PreviewQuality", "PreviewScope"];

/// The boxes of Protect Document.
const PROTECT_BOXES: [&str; 4] = ["ProtectStyles", "ProtectShapes", "ProtectMasters", "ProtectBkgnds"];

/// The attributes of the drawing's settings that name the style a new shape takes, each by the style's `ID`.
const DEFAULT_STYLES: [&str; 4] = ["DefaultTextStyle", "DefaultLineStyle", "DefaultFillStyle", "DefaultGuideStyle"];

/// More walks of the drawing's settings than reading the Snap & Glue options takes.
const SNAP_WALKS: usize = 8;

impl Walk<'_> {
    /// The drawing's own sheet and the things it holds as a whole.
    pub(super) fn drawing_data(&self) -> Result<(), Stop> {
        self.document_sheet()?;
        self.print_and_lists()?;
        self.snap_and_default_styles()?;
        self.themes_and_protection()
    }

    /// The cells of the document's own sheet: what a shape follows (`TheDoc!User.Tint`) is listed here, and the shape's own value, derived, is not.
    fn document_sheet(&self) -> Result<(), Stop> {
        let ctx = SheetCtx { mode: Mode::Document, unit: Unit::Inch, layers: None };
        let changes = self.sheet_changes(&ctx, &(SheetRef::Document, SheetRef::Document), &self.old.doc.sheet, &self.new.doc.sheet)?;
        // The language is one change under the name the Properties dialog gives it: its cell says the same.
        let language = self.old.doc.props.language != self.new.doc.props.language;
        for change in changes {
            let name = change.row.unwrap_or(change.name);
            if VIEW_CELLS.contains(&name.as_str()) || (language && name == "DocLangID") {
                continue;
            }
            self.drawing_item(change.kind, "Document", Some(name), change.was, change.now);
        }
        Ok(())
    }

    /// The printed header and footer, the shape data sets, the rule sets of Check Diagram and the data sets the drawing imported.
    fn print_and_lists(&self) -> Result<(), Stop> {
        let (old, new) = (self.old.doc, self.new.doc);
        self.step(old.passthrough.len().saturating_add(new.passthrough.len()))?;
        if old.print_header_footer() != new.print_header_footer() {
            self.changed_as_a_whole("Header and footer");
        }
        let fields = |doc: &Document| doc.shape_data_sets.sets.iter().map(|set| set.fields.len() + 1).sum::<usize>();
        self.step(fields(old).saturating_add(fields(new)))?;
        if old.shape_data_sets.sets != new.shape_data_sets.sets {
            self.changed_as_a_whole("Shape data sets");
        }
        let rules = |doc: &Document| doc.validation.rule_sets.iter().map(|set| set.rules.len() + 1).sum::<usize>();
        self.step(rules(old).saturating_add(rules(new)))?;
        if old.validation.rule_sets != new.validation.rule_sets {
            self.changed_as_a_whole("Check Diagram rule sets");
        }
        let size = |doc: &Document| {
            doc.data_sets.iter().map(|set| (set.rows().len() + 1) * set.columns().len() + set.link_count() + set.conflicts().len() + 1).sum::<usize>()
        };
        self.step(size(old).saturating_add(size(new)))?;
        let (was, now) = (document_language(old, None), document_language(new, None));
        let mut sets = old.data_sets.iter().zip(new.data_sets.iter());
        if old.data_sets.len() != new.data_sets.len() || !sets.all(|(a, b)| same_data((a, was.as_str()), (b, now.as_str()))) {
            self.changed_as_a_whole("Data sets");
        }
        Ok(())
    }

    /// The Snap & Glue options, the dynamic grid and the styles new shapes take, the styles by name.
    fn snap_and_default_styles(&self) -> Result<(), Stop> {
        let (old, new) = (self.old.doc, self.new.doc);
        self.step(SNAP_WALKS.saturating_mul(settings_len(old).saturating_add(settings_len(new))))?;
        let (mut was, now) = (SnapSettings::of(old), SnapSettings::of(new));
        if was.dynamic_grid != now.dynamic_grid {
            self.changed_as_a_whole("Dynamic Grid");
            was.dynamic_grid = now.dynamic_grid;
        }
        if was != now {
            self.changed_as_a_whole("Snap & Glue options");
        }
        let (was, now) = (default_styles(&self.old), default_styles(&self.new));
        self.step(was.iter().chain(&now).flatten().map(|name| name.len()).sum::<usize>() / 16)?;
        if was != now {
            self.changed_as_a_whole("Default styles");
        }
        Ok(())
    }

    /// The theme parts, by their bytes and whatever their names (a save gives a part a name of its own), and the boxes of Protect Document.
    fn themes_and_protection(&self) -> Result<(), Stop> {
        let (old, new) = (self.old.doc, self.new.doc);
        let parts = |doc: &Document| doc.themes.iter().map(|theme| theme.bytes.len() / 4096 + 1).sum::<usize>();
        self.step(parts(old).saturating_add(parts(new)))?;
        if sorted_themes(old) != sorted_themes(new) {
            self.changed_as_a_whole("Themes");
        }
        self.step(PROTECT_BOXES.len().saturating_mul(settings_len(old).saturating_add(settings_len(new))))?;
        if PROTECT_BOXES.iter().any(|word| box_is_on(old, word) != box_is_on(new, word)) {
            self.changed_as_a_whole("Protect Document");
        }
        Ok(())
    }

    /// One thing the drawing holds as a whole that is not the same: `Document · Themes changed`.
    fn changed_as_a_whole(&self, name: &str) {
        self.emit(Kind::Other, || Item {
            kind: Kind::Other,
            words: sentence("Document", Kind::Other.words(), Some(&format!("{name} changed")), None, None),
            page: None,
            shape: None,
            other: None,
            item: Some(name.to_owned()),
            was: None,
            now: None,
            mark: None,
        });
    }
}

/// The bytes of the theme parts, in an order of their own.
fn sorted_themes(doc: &Document) -> Vec<&[u8]> {
    let mut all: Vec<&[u8]> = doc.themes.iter().map(|theme| &*theme.bytes).collect();
    all.sort_unstable();
    all
}

/// The entries of a drawing's passthrough and the children of each: what one walk of its settings reads, at most.
fn settings_len(doc: &Document) -> usize {
    doc.passthrough
        .iter()
        .map(|placed| if let RawNode::Element(el) = &placed.node { el.children.len() + 1 } else { 1 })
        .fold(0, usize::saturating_add)
}

/// The names of the styles a drawing's settings give new shapes, in the order of [`DEFAULT_STYLES`]: none, and the `ID` 0, are no style.
fn default_styles<'s>(side: &'s Side<'_>) -> [Option<&'s str>; 4] {
    let settings = side.doc.passthrough.iter().find_map(|placed| match &placed.node {
        RawNode::Element(el) if el.name.rsplit_once(':').map_or(&*el.name, |(_, local)| local) == "DocumentSettings" => Some(el),
        _ => None,
    });
    DEFAULT_STYLES.map(|attribute| {
        let id = settings?.attrs.get(attribute)?.trim().parse::<u32>().ok().filter(|id| *id != 0)?;
        let style = side.resolver.style(id)?;
        Some(style.name_u.as_deref().or(style.name.as_deref()).unwrap_or(""))
    })
}

/// Whether two data sets hold the same: the name, the source, the columns (their types, and their order, width and visibility in the window), the key, the rows, the links,
/// the conflicts and the settings (the time of the last refresh among them), with no regard to what a file keeps of them beside these. Each set comes with the language of its
/// drawing: a save writes it for a column that states none, so a column that states it is as one that states none.
fn same_data((a, a_language): (&DataSet, &str), (b, b_language): (&DataSet, &str)) -> bool {
    let columns = a.columns().len() == b.columns().len()
        && a.columns().iter().zip(b.columns()).all(|(x, y)| {
            x.identity == y.identity
                && x.field_name == y.field_name
                && x.display_name == y.display_name
                && (x.order, x.width, x.visible) == (y.order, y.width, y.visible)
                && (x.language() == y.language() || x.language().filter(|tag| *tag != a_language) == y.language().filter(|tag| *tag != b_language))
                && x.kind == y.kind
                && x.unit == y.unit
                && x.currency == y.currency
                && x.calendar == y.calendar
                && x.hyperlink == y.hyperlink
        });
    let links = |set: &DataSet| set.links().collect::<HashSet<_>>();
    a.id() == b.id()
        && a.name() == b.name()
        && a.source() == b.source()
        && columns
        && a.key() == b.key()
        && a.link_rules() == b.link_rules()
        && a.rows() == b.rows()
        && links(a) == links(b)
        && a.conflicts() == b.conflicts()
        && a.settings() == b.settings()
}
