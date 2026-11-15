//! Web entrypoint for the Ruau sandbox GUI.

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;
#[cfg(target_arch = "wasm32")]
use web_sys::{HtmlCanvasElement, window};

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
/// Launch the GUI inside the checked-in web canvas.
pub async fn run() {
    console_error_panic_hook::set_once();

    let document = window()
        .and_then(|window| window.document())
        .expect("document not available");
    let canvas = document
        .get_element_by_id("ruau-sandbox")
        .expect("canvas with id 'ruau-sandbox' not found")
        .dyn_into::<HtmlCanvasElement>()
        .expect("element is not a canvas");

    eframe::WebRunner::new()
        .start(
            canvas,
            eframe::WebOptions::default(),
            Box::new(|cc| {
                // The fragment of the address names an example or holds a
                // project.
                let fragment = window()
                    .and_then(|window| window.location().hash().ok())
                    .unwrap_or_default();
                Ok(Box::new(ruau_sandbox_gui::SandboxApp::from_link(
                    cc, &fragment,
                )))
            }),
        )
        .await
        .expect("failed to start eframe web app");
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {}

#[cfg(target_arch = "wasm32")]
fn main() {}
