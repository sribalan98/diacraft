//! The Print view's preview as a test has it, behind the `test-support` feature: its worker draws on the calling thread, so the test sees each
//! sheet in the frame that asked for it.

use diacraft_render::Rendered;

use super::Preview;
use crate::canvas::render_worker::{Drawer, Job, MakeDrawer, RenderWorker, bundled_drawer};

/// The bundled faces' drawer, made when it is first asked to draw: as the preview's own worker is made when it is first asked for a sheet.
#[derive(Default)]
struct WhenAsked(Option<Box<dyn Drawer>>);

impl Preview {
    /// Sheets drawn on the calling thread, at once, over the bundled faces: for a test, which then sees a picture in the frame that asked.
    pub(crate) fn inline_bundled() -> Preview {
        let when_asked: MakeDrawer = Box::new(|| Box::new(WhenAsked::default()));
        Preview { make: None, worker: Some(RenderWorker::inline(when_asked)), ..Preview::with_drawer(bundled_drawer()) }
    }
}

impl Drawer for WhenAsked {
    fn draw(&mut self, job: &Job) -> Rendered {
        self.0.get_or_insert_with(|| (bundled_drawer())()).draw(job)
    }

    fn clear_caches(&mut self) {
        if let Some(drawer) = &mut self.0 {
            drawer.clear_caches();
        }
    }
}
