//! The faces text is measured with: a font database, shared.

use std::sync::Arc;

use diacraft_fonts::FontDb;

/// The faces text is measured with: a font database, shared. The database a caller gives is the machine's: the window shares the renderer's
/// with the engine's commits through [`Fonts::shared`], or [`Fonts::lazy`] while the machine's folders are still being read on a thread of its own
/// (the engine's `measure` module), so that a text box is sized in the faces it is drawn in, and the sample-file harness gives
/// `FontDb::system_and_bundled()`. A caller that gives none (a headless session, a test) measures with the bundled faces, which are the same on
/// every machine and reach no file (the web build compiles this).
#[derive(Clone)]
pub struct Fonts(Source);

/// Where the faces are: in hand, or found when a measure first needs them.
#[derive(Clone)]
enum Source {
    Ready(Arc<FontDb>),
    /// Found on demand: the caller's scan of the machine may still be going on a thread of its own, and a measure waits for it, which a formula
    /// that measures no text never does.
    Later(Arc<dyn Fn() -> Arc<FontDb> + Send + Sync>),
}

impl Fonts {
    /// These faces.
    pub fn new(db: FontDb) -> Fonts {
        Fonts(Source::Ready(Arc::new(db)))
    }

    /// A database the caller shares with others (the renderer's).
    pub fn shared(db: Arc<FontDb>) -> Fonts {
        Fonts(Source::Ready(db))
    }

    /// Faces `find` gives when a text is first measured, and not before: the evaluation asks for them only to measure, so one that measures no
    /// text does not wait for a scan that is still going. `find` may block; it is called once for each measure.
    pub fn lazy(find: impl Fn() -> Arc<FontDb> + Send + Sync + 'static) -> Fonts {
        Fonts(Source::Later(Arc::new(find)))
    }

    pub(super) fn database(&self) -> Arc<FontDb> {
        match &self.0 {
            Source::Ready(db) => Arc::clone(db),
            Source::Later(find) => find(),
        }
    }
}

impl std::fmt::Debug for Fonts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.0 {
            Source::Ready(db) => write!(f, "Fonts({} faces)", db.face_count()),
            Source::Later(_) => write!(f, "Fonts(on demand)"),
        }
    }
}
