use leptos::*;
use wasm_bindgen::prelude::*;

mod components;
mod network_model;
mod utils;

use components::HttpRequestVisualizer;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <HttpRequestVisualizer />
    }
}

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
    leptos::mount_to_body(App);
}
