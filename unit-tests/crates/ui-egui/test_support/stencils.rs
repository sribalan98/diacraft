//! What the Shapes window's tests ask that needs nothing private to a stencil file: a window given stencil descriptors of its own, and what
//! its tiles were drawn from and how much they read.

use std::sync::Arc;

use crate::app::DiacraftApp;
use crate::stencils::{self, MasterInfo};

impl DiacraftApp {
    /// Gives the Shapes window the stencils in `list` (an answer of `stencil.list`) instead of the engine's own: for an app whose engine
    /// has others, and for a test.
    pub fn with_stencil_list(mut self, list: &serde_json::Value) -> DiacraftApp {
        self.set_stencil_list(list);
        self
    }

    /// [`with_stencil_list`](DiacraftApp::with_stencil_list) for a window that is running: the stencils change, and what stays is what the window keeps by their ids (the stencil on view, the
    /// open folder of More Shapes).
    pub fn set_stencil_list(&mut self, list: &serde_json::Value) {
        self.ui.stencils.list = Some(Arc::new(stencils::parse(list)));
        self.ui.stencils.available = Arc::new(stencils::parse_available(list));
        self.ui.stencils.fixed = true;
    }

    /// What the tile of the master `master` of the stencil `stencil` (`None`: a built-in one) was last drawn from: `"icon"`, `"outline"` or `"box"`;
    /// `None` when no tile was drawn for it (it was out of view). For a test and for `ui.inspect`.
    pub fn tile_art(&self, stencil: Option<&str>, master: &str) -> Option<&'static str> {
        let key = MasterInfo {
            id: master.to_owned(),
            name: String::new(),
            width: 1.0,
            height: 1.0,
            one_d: false,
            autoconnect: true,
            part: false,
            report: false,
            stencil: stencil.map(str::to_owned),
            member_of: None,
            icon: false,
            home: None,
            ends: None,
            prompt: None,
            pattern: None,
        }
        .key();
        if self.ui.stencils.icons.peek(&key).is_some_and(Option::is_some) {
            return Some("icon");
        }
        match self.ui.stencils.figures.peek(&key) {
            Some(Some(_)) => Some("outline"),
            Some(None) => Some("box"),
            None => None,
        }
    }

    /// How many times a session was made to draw a stencil's tiles (once for a stencil, and not in every frame; a stencil file is not read again for it).
    pub fn scratch_opens(&self) -> usize {
        self.ui.stencils.scratch_opens
    }

    /// How many times the window made the list of the open stencils' ids (a frame must make it a fixed number of times, whatever the gallery holds).
    pub fn stencil_id_lists(&self) -> usize {
        self.ui.stencils.id_lists
    }

    /// How many figures and icons have been read for tiles: a stencil of hundreds of masters reads only those in view.
    pub fn tiles_read(&self) -> usize {
        self.ui.stencils.figures.len() + self.ui.stencils.icons.len()
    }

    /// About how many bytes the figures and icons held take (`stencils::cache` caps each).
    pub fn tile_bytes(&self) -> usize {
        self.ui.stencils.figures.bytes().saturating_add(self.ui.stencils.icons.bytes())
    }
}
