//! `cargo fuzz run scene_write`: any bytes as the recipe of a drawing, whose page is written as an Excalidraw scene, read back and written again (`fuzz/src/scene.rs` says how).
//!
//! The properties: nothing panics; a page is refused in words or is a scene that its reader mends nothing of; what it opens as is written as the same elements. No file is read or written.
//!
//! The recipe of a run by hand is in `docs/testing.md` ("How a target is run by hand"); no corpus is committed.
#![no_main]

use std::cell::RefCell;

use diacraft_render::Renderer;
use libfuzzer_sys::fuzz_target;

thread_local! {
    static RENDERER: RefCell<Renderer> = RefCell::new(Renderer::with_shared_fonts(diacraft_engine::measure::use_bundled_fonts()));
}

fuzz_target!(|data: &[u8]| RENDERER.with_borrow_mut(|renderer| diacraft_engine_fuzz::scene::scene_write(renderer, data)));
