//! The interface: HTML over the canvas, changed only where what it says has changed. Owners: hud.rs + touch.rs + web/hud.css (HUD); sheets.rs (and files under sheets/) + start.rs + web/sheets.css (SHEETS). This file is the contract between them and the shell.
use crate::settings::Settings;
use fas_core::{event::Event, input::*, view::{Hud, Over, Sheets}};
pub mod dom;
pub mod hud;
pub mod touch;
pub mod sheets;
pub mod start;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sheet { Pause, Bench, Chart, Pack, Guide, Parts, Settings, Keys, Saves, Boats, Spells }
/// What the interface asks of the shell.
#[derive(Clone, Debug)]
pub enum Out { Act(Act), Ask(Ask), Open(Sheet), Close, Settings(Settings), New(NewWorld), /// A saved world's slot.
    Load(u32), Delete(u32), Save, Export, Import(String), Resume, Quit, Photo }
/// Something kept, for the start screen's list.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SaveCard { pub slot: u32, pub name: String, pub sea: String, pub day: u32, pub chapter: u8, pub renown: u32, pub hours: f32, pub when: f64, /// A small jpeg as a data url, or "".
    pub picture: String }
/// What a finger is doing on the glass, added to the keys' Input.
#[derive(Clone, Copy, Debug, Default)]
pub struct Touch { pub walk: glam::Vec2, pub look: glam::Vec2, pub up: bool, pub down: bool, pub run: bool, pub main: bool, pub scope: bool }
pub struct Ui { pub hud: hud::HudUi, pub sheets: sheets::SheetsUi, pub start: start::StartUi, pub touch: touch::TouchUi, out: std::rc::Rc<std::cell::RefCell<Vec<Out>>> }
/// Where handlers leave what they want done.
pub type Sink = std::rc::Rc<std::cell::RefCell<Vec<Out>>>;
impl Ui {
    /// Everything goes under `#ui`.
    pub fn new(root: &web_sys::HtmlElement) -> Self { let out: Sink = Default::default(); Self { hud: hud::HudUi::new(root, out.clone()), sheets: sheets::SheetsUi::new(root, out.clone()), start: start::StartUi::new(root, out.clone()), touch: touch::TouchUi::new(root, out.clone()), out } }
    pub fn drain(&mut self) -> Vec<Out> { std::mem::take(&mut self.out.borrow_mut()) }
    pub fn frame(&mut self, hud: &Hud, events: &[Event], s: &Settings, dt: f32) { self.hud.frame(hud, events, s, dt); self.touch.frame(hud); }
    /// Opens, fills again (after something changed) or shuts the sheet.
    pub fn sheet(&mut self, open: Option<Sheet>, data: Option<&Sheets>, s: &Settings) { self.sheets.show(open, data, s); }
    pub fn over(&mut self, o: Option<&Over>) { self.sheets.over(o); }
}
