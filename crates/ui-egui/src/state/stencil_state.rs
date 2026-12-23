//! What the Shapes window remembers.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::Receiver;

use crate::files::file_open::FilePicker;
use crate::stencils::cache::{Figures, Icons};
use crate::stencils::{AvailableStencil, Scratch, StencilInfo};

/// What the Shapes window remembers.
#[derive(Default)]
pub struct StencilState {
    /// The engine's `stencil.list`, read when the window first needs it and again when the stencils opened change.
    pub list: Option<Arc<Vec<StencilInfo>>>,
    /// The built-in stencils that were not open when `list` was read (`stencil.list`'s `available`): More Shapes offers them, and a choice opens one.
    pub available: Arc<Vec<AvailableStencil>>,
    /// The stencils that were open when `list` was read: the built-in ones that were (they change with a template), then the stencil files
    /// opened. A different set is a list to read again.
    pub listed_for: Vec<String>,
    /// The list was given (`with_stencil_list`) and is not read from the engine.
    pub fixed: bool,
    /// The id of the stencil whose masters show; the first when none is chosen.
    pub current: Option<String>,
    /// Local master-name filter, bounded to 128 Unicode characters by the shared UI/API setter.
    pub filter: String,
    /// The actual selected stencil when this filter was last synchronized (including fallback).
    pub filter_stencil: Option<String>,
    /// Focus from the last drawn filter, needed because egui drops it before an Escape frame.
    pub filter_focus: Option<egui::Id>,
    /// The filter owns this frame's keyboard, including the Escape that leaves it.
    pub filter_keys_held: bool,
    /// Reset the one gallery scroll state when the query or stencil changes.
    pub reset_scroll: bool,
    /// The figures read from masters' outlines, by [`crate::stencils::MasterInfo::key`] (`None`: the engine could not give one). Held within a number and a number of bytes
    /// (`stencils::cache`): a master looked at long ago is read again when it comes back into view.
    pub figures: Figures,
    /// The pictures of masters' icons, by the same key (`None`: the icon is not one the window reads), held the same way.
    pub icons: Icons,
    /// The files the window opened stencils from, by the stencil's id: what is opened again in a drawing that is read from a file (the session is a new one then). A figure is not drawn
    /// from the file again: the session that draws it takes the model the window's session holds.
    /// With the scope each was opened in (`diacraft_engine::file_access`): a stencil a request opened is read again under that request's roots, and one the person opened under none.
    pub files: Vec<(String, PathBuf, diacraft_engine::file_access::ScopeHandle)>,
    /// The sessions the figures of stencils are drawn in, by the stencil's id (`None`: it could not be opened). Each holds its stencil's model, shared with the window's session (a bundled one or a stencil file),
    /// so they are let go when the stencils opened change or a drawing replaces the old one (`StencilState::forget_scratch`).
    pub scratch: HashMap<String, Option<Scratch>>,
    /// The bundled stencils (by id) that the window's session does not hold, whose bytes were read for their tiles while a read held the budget and were refused room: **not asked for again until
    /// no read holds the budget** (a stencil past the room it is given beside a read that runs was parsed on the window's thread for every tile in every frame).
    pub deferred: HashSet<String>,
    /// The bundled stencils (by id) whose files could not be read for the tiles of a search result: **not read again** until the stencils opened change.
    pub unreadable: HashSet<String>,
    /// How many times a session was made to draw a stencil's tiles (`Scratch::open_file` and `Scratch::open_bundled` take the model the window has): the work that a frame must not repeat
    /// (for a test and `ui.inspect`).
    pub scratch_opens: usize,
    /// How many times the window made the list of the open stencils' ids to see whether `list` still holds: the work that must not grow with the number of masters on view (for a test).
    pub id_lists: usize,
    /// The chooser of the stencil file: the desktop app's native dialog (`with_stencil_picker`).
    pub picker: Option<FilePicker>,
    /// The dialog on its thread, until it answers.
    pub pick: Option<Receiver<Option<PathBuf>>>,
    /// A command asked for the chooser: the next frame shows it.
    pub want_dialog: bool,
    /// The results of the last search for shapes (`shapes.search`), kept as the stencil `search` until the box is cleared or another search is made.
    pub search: Option<crate::stencils::Found>,
    /// Whether a search takes any of the words (OR) and not all of them (AND, the default).
    pub search_any: bool,
    /// The stencil that was shown when the search began: where clearing the search goes back to.
    pub before_search: Option<String>,
    /// Where the Quick Shapes group and the rest of the masters stood in the last frame, for a master that is dragged across the divider.
    pub zones: Option<Zones>,
    /// The order the person gave the stencils in the title list (`stencils/stack.rs`); empty while they have given none. The window's own: no
    /// drawing and no stencil file holds it.
    pub order: Vec<String>,
    /// The order of More Shapes' stencils taken when the menu opened (`stencils::tree::Tree::order`): while the menu stays open after a choice its rows keep their places.
    /// `None` while it is closed. The window's own, never kept.
    pub more_order: Option<Vec<String>>,
    /// The list of open stencils at the top of the minimised strip's More Shapes menu, as the menu opened and as the last frame drew it (`StripList`). `None` while the menu is closed.
    /// The window's own, never kept.
    pub strip_list: Option<StripList>,
    /// The pane's own look and keyboard (`shapes_window.rs`).
    pub pane: crate::stencils::shapes_window::PaneState,
}

/// What the minimised strip's menu remembers of its list of open stencils while it is open. The list keeps the height it had when the menu opened, as far as its rows reach, so that the
/// rows under it and the submenus anchored to them keep their places while a stencil opens or closes; and a row that was not in the last frame is scrolled to.
#[derive(Clone, Debug, Default)]
pub struct StripList {
    /// The height of the rows at the first frame the menu was drawn.
    pub height: f32,
    /// The ids of the stencils that had a row in the last frame.
    pub rows: Vec<String>,
}

/// The two parts of a stencil's gallery, in points on the screen, and where each tile of the Quick Shapes group stood.
#[derive(Clone, Debug, PartialEq)]
pub struct Zones {
    /// The id of the stencil the gallery shows.
    pub stencil: String,
    /// Above the divider: the Quick Shapes group.
    pub quick: egui::Rect,
    /// Below it: the other masters.
    pub rest: egui::Rect,
    /// Each tile of the group that is drawn: its place in the whole group (the words in the box may hide some of the group), and where it stands.
    pub tiles: Vec<(usize, egui::Rect)>,
}

impl StencilState {
    /// Forgets the list that was read, so that the next frame reads it again: a new drawing has the stencils its template opened.
    pub(crate) fn forget_list(&mut self) {
        if !self.fixed {
            self.list = None;
            self.listed_for.clear();
        }
    }

    /// Forgets what was read of the stencils opened, so that the next frame reads it again.
    pub(crate) fn forget_opened(&mut self) {
        if !self.fixed {
            self.list = None;
            self.listed_for.clear();
        }
        self.figures.retain(|key| !key.contains('\u{1}'));
        self.icons.clear();
        self.forget_scratch();
    }

    /// Lets go of the sessions the figures of stencils are drawn in, and of what was put off for them: a drawing that replaced the old one has closed stencils they hold the models of, and a
    /// session made for a figure asked for later takes the model the window has then. The figures read stay: a master does not change.
    pub(crate) fn forget_scratch(&mut self) {
        self.scratch.clear();
        self.deferred.clear();
        self.unreadable.clear();
    }

    /// Puts every id of a stencil file that the window keeps through `ids`, from the id the stencil had to the one it has now (`None`: its file did not open again); an id that `ids` does
    /// not name stays as it is. All go through it at once, since a new id may be another stencil's old one. A result of a search whose file is gone leaves the list, and the Shapes window's
    /// own marks of it go. The list read and the parts laid out in the last frame are read again by the next one.
    pub(crate) fn renumber(&mut self, ids: &HashMap<String, Option<String>>) {
        let id = |old: &str| ids.get(old).map_or_else(|| Some(old.to_owned()), Clone::clone);
        let key = |old: &str| match old.split_once('\u{1}') {
            Some((stencil, master)) => id(stencil).map(|now| format!("{now}\u{1}{master}")),
            None => Some(old.to_owned()),
        };
        let renumber_all = |list: &mut Vec<String>| {
            list.retain_mut(|held| {
                id(held).is_some_and(|now| {
                    *held = now;
                    true
                })
            })
        };
        for slot in [
            &mut self.current,
            &mut self.before_search,
            &mut self.filter_stencil,
            &mut self.pane.reveal_title,
            &mut self.pane.reveal_more,
            &mut self.pane.title_drag,
        ] {
            *slot = slot.take().and_then(|old| id(&old));
        }
        for slot in [&mut self.pane.roving, &mut self.pane.reveal_tile, &mut self.pane.focus_tile] {
            *slot = slot.take().and_then(|old| key(&old));
        }
        let selected: Vec<String> = self.pane.selection.keys().iter().filter_map(|old| key(old)).collect();
        self.pane.selection.all(selected);
        renumber_all(&mut self.order);
        if let Some(order) = &mut self.more_order {
            renumber_all(order);
        }
        if let Some(menu) = &mut self.strip_list {
            renumber_all(&mut menu.rows);
        }
        if let Some(found) = &mut self.search {
            let listed = found.stencil.masters.len();
            found.stencil.masters.retain_mut(|master| {
                let Some(old) = master.stencil.take() else { return true };
                let Some(now) = id(&old) else { return false };
                if let Some(home) = master.home.as_mut().filter(|home| home.id == old) {
                    home.id.clone_from(&now);
                }
                master.stencil = Some(now);
                true
            });
            let gone = listed.saturating_sub(found.stencil.masters.len());
            found.matches = found.matches.saturating_sub(u64::try_from(gone).unwrap_or(u64::MAX));
            found.more = std::mem::take(&mut found.more).into_iter().filter_map(|(old, presses)| Some((id(&old)?, presses))).collect();
        }
        self.zones = None;
    }
}
