//! What a worker can be asked for (web/worker.js): the ground's meshes, the chart's heights, the catalogue's pictures.
use fas_core::{game::Game, input::NewWorld, land::{Dig, Land}};
use wasm_bindgen::prelude::*;
pub fn flat(digs: &[Dig]) -> Vec<f32> { digs.iter().flat_map(|d| [d.at[0], d.at[1], d.at[2], d.r]).collect() }
fn digs_of(flat: &[f32]) -> impl Iterator<Item = Dig> + '_ { flat.chunks_exact(4).map(|d| Dig { at: [d[0], d[1], d[2]], r: d[3] }) }
/// A worker says what stopped it in its own console, and its error is caught by the page.
#[wasm_bindgen]
pub fn quiet() { console_error_panic_hook::set_once(); }
/// One part of the models, packed to be handed over.
#[wasm_bindgen]
pub fn part(k: usize) -> Vec<u8> { fas_models::Library::part(k).pack() }
#[wasm_bindgen]
pub struct Digger { land: Land }
#[wasm_bindgen]
impl Digger {
    #[wasm_bindgen(constructor)]
    pub fn new(world: &str, digs: &[f32]) -> Result<Digger, JsError> {
        let w: NewWorld = serde_json::from_str(world)?; let land = Game::surveyed(&w);
        Ok(Self { land: if digs.is_empty() { land } else { Land::new(land.atlas.clone(), digs_of(digs).collect()) } })
    }
    /// More has been dug since.
    pub fn dug(&mut self, digs: &[f32]) { for d in digs_of(digs) { self.land.take(d); } }
    /// [origin, vertices as bytes, indices], each in a buffer of its own that can be handed over.
    pub fn mesh(&self, lod: u8, x: i32, z: i32) -> js_sys::Array {
        let m = fas_view::ground(self.land.mesh(lod, x, z));
        js_sys::Array::of3(&js_sys::Float32Array::from(&m.origin.to_array()[..]), &js_sys::Uint8Array::from(bytemuck::cast_slice::<_, u8>(&m.mesh.verts)), &js_sys::Uint8Array::from(bytemuck::cast_slice::<_, u8>(&m.mesh.indices)))
    }
    pub fn chart(&self, x0: f32, z0: f32, step: f32, n: usize) -> Vec<f32> { self.land.chart(x0, z0, step, n) }
}
#[wasm_bindgen]
pub struct Easel { it: crate::easel::Easel }
#[wasm_bindgen]
impl Easel {
    #[wasm_bindgen(constructor)]
    pub fn new(size: usize) -> Self { Self { it: crate::easel::Easel::new(size) } }
    pub fn count(&self) -> usize { self.it.count() }
    pub fn name(&self, n: usize) -> String { self.it.name(n).into() }
    pub fn draw(&self, n: usize) -> Option<Vec<u8>> { self.it.draw(n) }
}
