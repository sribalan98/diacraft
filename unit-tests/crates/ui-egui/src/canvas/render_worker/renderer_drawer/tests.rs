use super::super::tests::job;
use super::*;

/// What a document's frames work out is kept for the next frame of that very document, and a changed document gets a cache of its own: the cache is never used for a
/// document it was not made for, so an edit leaves nothing out of date behind.
#[test]
fn the_drawer_keeps_one_cache_for_a_document_and_makes_another_for_the_next_document() {
    let (a, b) = (job(1), job(2));
    let mut drawer = RendererDrawer::new(Renderer::new());
    let first = drawer.cache_for(&a.doc);
    assert!(first.is_for(&a.doc));
    assert!(Arc::ptr_eq(&first, &drawer.cache_for(&a.doc)), "the same document: the same cache");
    // A draw of the job gives the renderer the cache of the job's document.
    drawer.draw(&a);
    assert!(drawer.renderer.worked_cache().is_some_and(|c| Arc::ptr_eq(c, &first)));
    // Another document value, equal or not: a cache of its own, and the first is let go (it held the document it was for).
    let weak = Arc::downgrade(&first);
    drop(first);
    drawer.draw(&b);
    let second = drawer.renderer.worked_cache().cloned().unwrap();
    assert!(second.is_for(&b.doc) && !second.is_for(&a.doc));
    assert!(weak.upgrade().is_none(), "the cache of the document before went with it");
    // Another document replaced this one: nothing is kept for the old.
    drawer.clear_caches();
    assert!(drawer.renderer.worked_cache().is_none() && drawer.cache.is_none());
}
