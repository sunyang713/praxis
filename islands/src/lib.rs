mod camera;
mod canvas;
mod dom;
mod graph;
mod page;
mod search;

pub use canvas::Canvas;
pub use page::Page;
pub use search::Search;

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    leptos::mount::hydrate_islands();
}
