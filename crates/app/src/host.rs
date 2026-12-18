//! What the page does for the game: web/host.js, as Rust sees it.
use wasm_bindgen::prelude::*;
use web_sys::{HtmlCanvasElement, HtmlElement};
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = fasHost)] pub fn lock(el: &HtmlElement);
    #[wasm_bindgen(js_namespace = fasHost, js_name = savesList, catch)] pub async fn saves_list() -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_namespace = fasHost, js_name = savePut, catch)] pub async fn save_put(slot: u32, card: String, text: String) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_namespace = fasHost, js_name = saveGet, catch)] pub async fn save_get(slot: u32) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_namespace = fasHost, js_name = saveDelete, catch)] pub async fn save_delete(slot: u32) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_namespace = fasHost)] pub fn download(name: &str, text: &str);
    #[wasm_bindgen(js_namespace = fasHost, js_name = pickFile, catch)] pub async fn pick_file() -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_namespace = fasHost)] pub fn photo(c: &HtmlCanvasElement);
    #[wasm_bindgen(js_namespace = fasHost)] pub fn picture(c: &HtmlCanvasElement) -> String;
    #[wasm_bindgen(js_namespace = fasHost)] pub fn pad(out: &mut [f32]) -> bool;
    #[wasm_bindgen(js_namespace = fasHost)] pub fn rumble(strong: f32, weak: f32, ms: f32);
    #[wasm_bindgen(js_namespace = fasHost, js_name = focusStep)] pub fn focus_step(by: i32);
    #[wasm_bindgen(js_namespace = fasHost)] pub fn crashed(why: &str);
    #[wasm_bindgen(js_namespace = fasHost)] pub fn ready();
    #[wasm_bindgen(js_namespace = fasHost)] pub fn mark(name: &str);
    #[wasm_bindgen(js_namespace = fasHost)] pub async fn step(words: &str, done: f32);
    #[wasm_bindgen(js_namespace = fasHost)] pub async fn pipes(most: f32);
    /// Begins or ends a rehearsal of pipelines (host.js); false where there can be none.
    #[wasm_bindgen(js_namespace = fasHost)] pub fn dry(on: bool) -> bool;
    /// The models in their packed parts, a null for each that must be made here. Never fails.
    #[wasm_bindgen(js_namespace = fasHost)] pub async fn parts() -> JsValue;
    #[wasm_bindgen(js_namespace = fasHost)] pub fn marks() -> String;
    #[wasm_bindgen(js_namespace = fasHost, js_name = poolListen)] pub fn pool_listen(mesh: &Closure<MeshFn>, chart: &Closure<dyn FnMut(u32, Vec<f32>)>, picture: &Closure<dyn FnMut(String, String)>, lost: &Closure<dyn FnMut(u32, u8, i32, i32, u32)>);
    #[wasm_bindgen(js_namespace = fasHost, js_name = poolSize)] pub fn pool_size() -> usize;
    #[wasm_bindgen(js_namespace = fasHost, js_name = poolWorld)] pub fn pool_world(world: &str, digs: Vec<f32>);
    #[wasm_bindgen(js_namespace = fasHost, js_name = poolDigs)] pub fn pool_digs(digs: Vec<f32>);
    #[wasm_bindgen(js_namespace = fasHost, js_name = poolMesh)] pub fn pool_mesh(epoch: u32, lod: u8, x: i32, z: i32, rev: u32);
    #[wasm_bindgen(js_namespace = fasHost, js_name = poolChart)] pub fn pool_chart(epoch: u32, x0: f32, z0: f32, step: f32, n: u32);
    #[wasm_bindgen(js_namespace = fasHost, js_name = poolPictures)] pub fn pool_pictures();
    /// A mouse's travel, which web-sys gives in whole counts only.
    pub type Moved;
    #[wasm_bindgen(method, getter, js_name = movementX)] pub fn x(this: &Moved) -> f64;
    #[wasm_bindgen(method, getter, js_name = movementY)] pub fn y(this: &Moved) -> f64;
}
/// epoch, lod, x, z, rev, origin, vertices, indices (both as bytes).
pub type MeshFn = dyn FnMut(u32, u8, i32, i32, u32, js_sys::Float32Array, js_sys::Uint8Array, js_sys::Uint8Array);
