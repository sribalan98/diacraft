//! The renderer, with the page's paper left clear: the window paints the paper and the grid first, and the picture goes over them (`canvas/page_drawing.rs`).

use std::sync::Arc;

use diacraft_engine::doc::Document;
use diacraft_render::{Parallel, Rendered, Renderer, WorkedCache, default_threads};

use super::{Drawer, Job};

/// The renderer, with the page's paper left clear: the window paints the paper and the grid first, and the picture goes over them
/// (`canvas/page_drawing.rs`).
///
/// **It keeps what the frames of a document work out for the cells that hold a formula and no saved value**: a [`WorkedCache`] made for the document of
/// the job, which the frames of that document share (a pan, a zoom, the rough picture and the full one) and which an edit leaves behind, since an edit makes a new document
/// and the next job's is not the one the cache is for. A page whose cells all hold a value never puts an answer in it.
pub(super) struct RendererDrawer {
    renderer: Renderer,
    cache: Option<Arc<WorkedCache>>,
}

impl RendererDrawer {
    /// A drawer over `renderer`, which draws a frame on the machine's cores less one (`DIACRAFT_THREADS` says otherwise: `diacraft_render::default_threads`).
    /// The frame is the same bytes at any count, and a page of a few shapes is drawn on one thread whatever the count (`Parallel::with_threads`).
    pub(super) fn new(mut renderer: Renderer) -> RendererDrawer {
        renderer.set_parallel(Parallel::with_threads(default_threads()));
        RendererDrawer { renderer, cache: None }
    }

    /// The cache for `doc`: the one the last job's document had, when this job draws that very document, and else a new one for it (the last is let go, and the document
    /// it held with it).
    fn cache_for(&mut self, doc: &Arc<Document>) -> Arc<WorkedCache> {
        match &self.cache {
            Some(cache) if cache.is_for(doc) => Arc::clone(cache),
            _ => {
                let cache = WorkedCache::new(Arc::clone(doc));
                self.cache = Some(Arc::clone(&cache));
                cache
            }
        }
    }
}

impl Drawer for RendererDrawer {
    fn draw(&mut self, job: &Job) -> Rendered {
        let cache = self.cache_for(&job.doc);
        self.renderer.set_worked_cache(Some(cache));
        self.renderer.set_limits(job.limits);
        self.renderer.set_paper(None);
        self.renderer.set_cancel(job.cancel.clone());
        match job.sheet.as_deref() {
            Some((sheet, px_per_inch, color)) => {
                self.renderer.set_print_color(*color);
                self.renderer.render_sheet(&job.doc, sheet, *px_per_inch)
            }
            None => self.renderer.render(&job.doc, job.page, &job.view),
        }
    }

    fn clear_caches(&mut self) {
        self.renderer.clear_caches();
        self.cache = None;
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/canvas/render_worker/renderer_drawer/tests.rs"]
mod tests;
