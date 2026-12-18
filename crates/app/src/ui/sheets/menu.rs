//! What is about the game and not in it: the pause, the settings, the keys, the worlds kept.
use super::{State, kit::*};
use fas_core::input::Difficulty;
use crate::settings::{KEYS, Settings};
use crate::ui::{Out, SaveCard, Sheet, dom::{esc, icon, key_name}};

// ── Pause ──
/// (UX) The ways out of the pause to where things are had: what the press asks, its drawing, its name, what is behind
/// it, and its key (an id for `hud::key_word`, or ""). A new sheet (the smelter, the crafting table, spells) gets one
/// line here and its key shows by itself.
pub const WAYS: &[(&str, &str, &str, &str, &str)] = &[
    ("open:bench", "make", "Workbench", "Make tools, gear, boats and plans for parts. Works beside your raft", "bench"),
    ("open:boats", "boat", "Boats", "Every boat and aircraft: build one, or bring one alongside", "boats"),
    ("p-open:tools", "hold", "Tools", "The ones you own, and how each of the others is had", ""),
    ("p-open:bag", "bag", "Bag and gear", "What you carry, what is stowed, what you wear", "pack"),
    ("open:parts", "build", "Parts", "Decks, walls and machines: put them on the bar to build with", "parts"),
    ("open:chart", "chart", "Chart", "The seas, your raft, and a mark to steer for", "chart"),
    ("open:guide", "journal", "Logbook", "The chapters, what was asked of you, the creatures, the pages", "guide"),
    ("open:spells", "legend", "Spells", "The books you have found, what is enchanted, and the spell ready to cast", "spells"),
];
/// (UX) The one thing to do next, as the play screen has it, with how and a way straight to where it is done.
fn next_up(s: &State) -> String {
    let Some(d) = s.data.as_ref() else { return String::new() };
    let (line, how, need, sheet) = &d.next;
    if line.is_empty() { return String::new(); }
    let needs: String = need.iter().map(|&(i, n, have)| format!("<span class=\"{}\">{}{} <b class=\"num\">{}</b> of {n}</span>", if have >= n { "met" } else { "short" }, item(i), name(i, n as u32), have.min(999))).collect();
    let go = match *sheet { "bench" => button("main small", "open:bench", "Open the workbench"), "pack" => button("main small", "p-open:bag", "Open the bag"), "chart" => button("main small", "open:chart", "Open the chart"), "parts" => button("main small", "open:parts", "Open the parts"), "boats" => button("main small", "open:boats", "Open Boats"), _ => String::new() };
    format!("<article class=\"nextup-card\" data-k=\"next\"><p class=\"from\">{}Next</p><h3>{}</h3>{}{}{go}</article>", icon("goal"), esc(line), if how.is_empty() { String::new() } else { format!("<p class=\"how\">{}</p>", crate::ui::hud::keyed_html(&s.set, how)) }, if needs.is_empty() { String::new() } else { format!("<p class=\"needs\">{needs}</p>") })
}
pub fn pause(s: &State) -> String {
    let row = |what: &str, ic: &str, name: &str, about: &str, class: &str| format!("<li><button type=\"button\" class=\"menu-row {class}\" data-do=\"{what}\" data-k=\"{what}\">{}<span><b>{name}</b>{}</span></button></li>", icon(ic), if about.is_empty() { String::new() } else { format!("<small>{about}</small>") });
    let quit = if s.confirm == "quit" { format!("<li class=\"sure\"><p>Leave for the title? Your world is saved first.</p><div class=\"acts\">{}{}</div></li>", button("main", "quit", "Save and leave"), button("", "no", "Stay")) } else { row("sure:quit", "right", "Leave for the title", "", "") };
    let d = s.data.as_ref();
    let creative = d.map_or(String::new(), |d| {
        let on = d.difficulty == Difficulty::Creative;
        if s.confirm == "creative:on" && !on { return format!("<li class=\"sure\"><p>Go over to Creative? Everything you build, make and sail is free and open to you, you can carry anything, and nothing can hurt you. Turn it off and the sea is as hard as before.</p><div class=\"acts\">{}{}</div></li>", button("main", "creative:on", "Go over"), button("", "no", "Stay as it is")); }
        format!("<li><button type=\"button\" class=\"menu-row switch\" role=\"switch\" aria-checked=\"{on}\" data-do=\"{}\" data-k=\"creative\"><i></i><span><b>Creative</b><small>{}</small></span></button></li>", if on { "creative:off" } else { "sure:creative:on" }, if on { "All is free and nothing can hurt you. Off, the sea is as hard as before" } else { "Build, make and sail for nothing, and come to no harm" })
    });
    let now = d.filter(|d| !d.chapters.title.is_empty()).map_or(String::new(), |d| { let c = &d.chapters; format!("<article class=\"paper slim\"><p class=\"from\">Chapter {}</p><h3 class=\"display\">{}</h3><p>{}</p><ul class=\"steps\">{}</ul></article>", roman(c.n as usize), esc(&c.title), esc(&c.goal), c.steps.iter().map(super::guide::goal).collect::<String>()) });
    // (UX) Where things are had, each with its key, before what is about the game and not in it.
    let ways: String = if d.is_none() { String::new() } else { format!("<h3 class=\"menu-h\">Where things are</h3><ul class=\"menu ways\">{}</ul><h3 class=\"menu-h\">The game</h3>", WAYS.iter().map(|&(what, ic, name, about, key)| format!("<li><button type=\"button\" class=\"menu-row\" data-do=\"{what}\" data-k=\"{what}\">{}<span><b>{name}</b><small>{about}</small></span>{}</button></li>", icon(ic), if s.set.hints { crate::ui::hud::key_cap(&s.set, key) } else { String::new() })).collect::<String>()) };
    format!("<div class=\"pane wide\" data-scroll data-k=\"pause\"><ul class=\"menu\">{}</ul>{}{ways}<ul class=\"menu\">{}{}{}{}{}{creative}{quit}</ul>{now}</div>",
        format_args!("<li><button type=\"button\" class=\"menu-row lead\" data-do=\"resume\" data-k=\"resume\" data-first>{}<span><b>Back to the sea</b></span></button></li>", icon("sea")), next_up(s),
        row("save", "save", "Save", if s.set.autosave { "It also saves by itself" } else { "It does not save by itself: you have that off" }, ""), row("open:settings", "settings", "Settings", "Picture, sound, controls, reading", ""), row("open:keys", "keys", "Keys", "See them and change them", ""), row("open:saves", "chest", "Worlds", "Others you have kept", ""), row("photo", "photo", "Take a picture", "The sea without the words", ""))
}

// ── Settings ──
enum Form { Slide(f32, f32, f32, fn(f32) -> String), Switch, Pick(&'static [(&'static str, &'static str)]) }
struct Field { id: &'static str, name: &'static str, about: &'static str, form: Form }
fn pct(v: f32) -> String { format!("{:.0}%", v * 100.0) }
fn times(v: f32) -> String { if v < 0.005 { "Off".into() } else { format!("{v:.2}×") } }
fn loudless(v: f32) -> String { if v < 0.005 { "Off".into() } else { pct(v) } }
fn deg(v: f32) -> String { format!("{v:.0}°") }
fn loud(v: f32) -> String { if v < 0.005 { "Silent".into() } else { pct(v) } }
const FIELDS: &[(&str, &str, &[Field])] = &[
    ("look", "Picture", &[
        Field { id: "quality", name: "Quality", about: "How much care goes into light, water and shadows", form: Form::Pick(&[("-1", "Chosen for you"), ("0", "Low"), ("1", "Medium"), ("2", "High"), ("3", "Ultra")]) },
        Field { id: "scale", name: "Sharpness", about: "Lower draws fewer points and runs faster", form: Form::Slide(0.4, 1.0, 0.05, pct) },
        Field { id: "dynamic", name: "Keep it smooth", about: "Softens the picture for a moment when there is a lot to draw", form: Form::Switch },
        Field { id: "reach", name: "How far you see", about: "Islands, trees and life in the distance", form: Form::Slide(0.5, 2.0, 0.05, pct) },
        Field { id: "fov", name: "Width of view", about: "Wider takes in more; narrower brings it nearer", form: Form::Slide(55.0, 110.0, 1.0, deg) },
        Field { id: "fps", name: "Show the frame rate", about: "A small count in the corner", form: Form::Switch },
    ]),
    ("move", "Moving and looking", &[
        Field { id: "look", name: "Look speed", about: "For the mouse, a finger or a stick", form: Form::Slide(0.2, 3.0, 0.05, times) },
        Field { id: "invert", name: "Turn up and down about", about: "Push forward to look down", form: Form::Switch },
        Field { id: "hold_run", name: "Hold to run", about: "Off: press once to run, and again to stop", form: Form::Switch },
        Field { id: "bob", name: "Head movement", about: "The rise and fall of a step and of the swell", form: Form::Slide(0.0, 1.0, 0.05, loudless) },
        Field { id: "shake", name: "Shaking", about: "When something big lands near you", form: Form::Slide(0.0, 1.0, 0.05, loudless) },
    ]),
    ("sound", "Sound", &[
        Field { id: "master", name: "Everything", about: "", form: Form::Slide(0.0, 1.0, 0.05, loud) },
        Field { id: "effects", name: "Things you do", about: "Tools, splashes, engines", form: Form::Slide(0.0, 1.0, 0.05, loud) },
        Field { id: "ambience", name: "Sea and weather", about: "", form: Form::Slide(0.0, 1.0, 0.05, loud) },
        Field { id: "music", name: "Music", about: "", form: Form::Slide(0.0, 1.0, 0.05, loud) },
    ]),
    ("read", "Reading and comfort", &[
        Field { id: "ui", name: "Size of words", about: "Everything written on the screen", form: Form::Slide(0.8, 1.6, 0.05, pct) },
        Field { id: "contrast", name: "Strong contrast", about: "Solid panels and brighter lines", form: Form::Switch },
        Field { id: "calm", name: "Less movement", about: "Nothing on the page slides or pulses, and talk appears at once", form: Form::Switch },
        Field { id: "hints", name: "Hints", about: "Keys beside what they do, and a word when something is new", form: Form::Switch },
        Field { id: "autosave", name: "Save by itself", about: "Every little while, and when you leave", form: Form::Switch },
    ]),
];
pub fn get(s: &Settings, id: &str) -> f32 { let b = |b: bool| b as u8 as f32; match id { "quality" => s.quality as f32, "scale" => s.scale, "dynamic" => b(s.dynamic), "reach" => s.reach, "fov" => s.fov, "look" => s.look, "invert" => b(s.invert), "bob" => s.bob, "shake" => s.shake, "master" => s.master, "effects" => s.effects, "ambience" => s.ambience, "music" => s.music, "ui" => s.ui, "contrast" => b(s.contrast), "calm" => b(s.calm), "hints" => b(s.hints), "fps" => b(s.fps), "hold_run" => b(s.hold_run), "autosave" => b(s.autosave), _ => 0.0 } }
/// Sets one field, held to what its slider allows. False for a name that is not one, or a number that is not.
pub fn set(s: &mut Settings, id: &str, v: f32) -> bool {
    let Some(f) = FIELDS.iter().flat_map(|g| g.2).find(|f| f.id == id).filter(|_| v.is_finite()) else { return false };
    let v = if let Form::Slide(a, b, _, _) = f.form { v.clamp(a, b) } else { v }; let on = v > 0.5;
    match id { "quality" => s.quality = v.clamp(-1.0, 3.0) as i8, "scale" => s.scale = v, "dynamic" => s.dynamic = on, "reach" => s.reach = v, "fov" => s.fov = v, "look" => s.look = v, "invert" => s.invert = on, "bob" => s.bob = v, "shake" => s.shake = v, "master" => s.master = v, "effects" => s.effects = v, "ambience" => s.ambience = v, "music" => s.music = v, "ui" => s.ui = v, "contrast" => s.contrast = on, "calm" => s.calm = on, "hints" => s.hints = on, "fps" => s.fps = on, "hold_run" => s.hold_run = on, "autosave" => s.autosave = on, _ => return false }
    true
}
fn field(s: &Settings, f: &Field) -> String {
    let (v, id) = (get(s, f.id), f.id);
    let was = get(&Settings::default(), id); let odd = (v - was).abs() > 0.001;
    let about = if f.about.is_empty() { String::new() } else { format!("<small>{}</small>", f.about) };
    let back = if odd { format!("<button type=\"button\" class=\"undo\" data-do=\"s-one:{id}\" data-k=\"s-one:{id}\" aria-label=\"{}: as it was\" title=\"As it was\">{}</button>", f.name, icon("undo")) } else { String::new() };
    match f.form {
        Form::Switch => format!("<li data-k=\"f-{id}\"><button type=\"button\" class=\"switch\" role=\"switch\" aria-checked=\"{}\" data-do=\"s-flip:{id}\" data-k=\"s-flip:{id}\"><i></i><span><b>{}</b>{about}</span></button></li>", v > 0.5, f.name),
        Form::Pick(of) => { let now = format!("{v:.0}"); format!("<li data-k=\"f-{id}\"><div class=\"field\"><span><b>{}</b>{about}</span>{back}</div>{}</li>", f.name, choose(f.name, &format!("s-{id}"), &now, of)) }
        Form::Slide(a, b, step, say) => format!("<li data-k=\"f-{id}\"><label class=\"field\"><span><b>{}</b>{about}</span>{back}<output class=\"num\">{}</output><input type=\"range\" min=\"{a}\" max=\"{b}\" step=\"{step}\" value=\"{v}\" style=\"--f:{:.3}\" aria-valuetext=\"{}\" data-in=\"s-set:{id}\" data-k=\"s-set:{id}\"></label></li>", f.name, say(v), ((v - a) / (b - a)).clamp(0.0, 1.0), say(v)),
    }
}
pub fn settings(s: &State) -> String {
    let t = if s.menu.part.is_empty() { "look" } else { &s.menu.part };
    let of: Vec<(&str, &str, usize)> = FIELDS.iter().map(|g| (g.0, g.1, 0)).collect();
    let rows: String = FIELDS.iter().filter(|g| g.0 == t).flat_map(|g| g.2).map(|f| field(&s.set, f)).collect();
    let show = match t {
        "read" => format!("<div class=\"sample\" aria-hidden=\"true\"><p class=\"display\">Afloat by dark</p><p>This is how words will look. <span class=\"key\">E</span> Board the skiff</p><i class=\"bobber\">{}</i></div>", icon("boat")),
        "look" => format!("<div class=\"sample wide-view\" aria-hidden=\"true\"><svg viewBox=\"-60 -46 120 52\"><path class=\"cone\" d=\"M0 0L{:.1} {:.1}A44 44 0 0 1 {:.1} {:.1}Z\"/><path d=\"M0 0m-3 0a3 3 0 1 0 6 0a3 3 0 1 0-6 0\"/></svg><p>The sea behind this sheet changes as you do.</p></div>", -44.0 * (s.set.fov.to_radians() * 0.5).sin(), -44.0 * (s.set.fov.to_radians() * 0.5).cos(), 44.0 * (s.set.fov.to_radians() * 0.5).sin(), -44.0 * (s.set.fov.to_radians() * 0.5).cos()),
        _ => String::new(),
    };
    // (UX) The first steps are shown once; here they can be asked for again.
    let show = if t == "read" { format!("{show}<div class=\"field steps-again\"><span><b>First steps</b><small>{}</small></span>{}</div>", if s.menu.steps { "They will show when you are back at sea" } else { "Look, move, and where to read what is next: shown once, on a first day" }, button("small", "s-steps", "Show them again")) } else { show };
    let reset = if s.confirm == "reset" { format!("<div class=\"sure\"><p>Put every setting back as it came? Your keys stay.</p><div class=\"acts\">{}{}</div></div>", button("main", "s-reset", "Put them back"), button("", "no", "Keep mine")) } else { button("small", "sure:reset", "Put everything back as it came") };
    format!("<div class=\"settings\">{}<div class=\"pane wide\" data-scroll data-k=\"set-{t}\"><ul class=\"fields\">{rows}</ul>{show}{reset}</div></div>", tabs("Settings", "s-part", t, &of))
}

// ── Keys ──
const GROUPS: [(&str, &[&str]); 5] = [
    ("Getting about", &["ahead", "back", "left", "right", "up", "down", "run", "view", "scope"]),
    ("Hands", &["use", "tool", "light", "fire", "eat", "stow", "grab", "feed"]),
    ("Building", &["turn", "style", "paint", "pass", "remove", "undo", "copy", "upgrade", "empty"]),
    ("Boats", &["horn", "make", "refuel"]),
    ("Sheets", &["bench", "chart", "pack", "guide", "parts"]),
];
pub fn code<'a>(s: &'a Settings, id: &str) -> &'a str { s.keys.get(id).map(String::as_str).or_else(|| KEYS.iter().find(|k| k.0 == id).map(|k| k.2)).unwrap_or("") }
/// What else answers to the same key.
pub fn clash(s: &Settings, id: &str) -> Vec<&'static str> { let c = code(s, id); if c.is_empty() { return vec![]; } KEYS.iter().filter(|k| k.0 != id && code(s, k.0) == c).map(|k| k.1).collect() }
pub fn bind(s: &mut Settings, id: &str, to: &str) { let Some(k) = KEYS.iter().find(|k| k.0 == id) else { return }; if to == k.2 { s.keys.remove(id); } else { s.keys.insert(id.into(), to.into()); } }
pub fn keys(s: &State) -> String {
    let mut rest: Vec<&str> = KEYS.iter().map(|k| k.0).filter(|k| !GROUPS.iter().any(|g| g.1.contains(k))).collect();
    let row = |id: &&str| { let Some(k) = KEYS.iter().find(|k| k.0 == *id) else { return String::new() }; let c = clash(&s.set, id); let hear = s.menu.hear == *id; let odd = s.set.keys.contains_key(*id);
        format!("<li class=\"{}\" data-k=\"k-{id}\"><span>{}{}</span>{}<button type=\"button\" class=\"keycap{}\" data-do=\"k-hear:{id}\" data-k=\"k-hear:{id}\" aria-label=\"{}: {}. Press to change\">{}</button></li>", if c.is_empty() { "" } else { "clash" }, k.1, if c.is_empty() { String::new() } else { format!("<small>{}Also: {}</small>", icon("warn"), c.join(", ").to_lowercase()) }, if odd { format!("<button type=\"button\" class=\"undo\" data-do=\"k-one:{id}\" data-k=\"k-one:{id}\" aria-label=\"{}: as it was\" title=\"As it was\">{}</button>", k.1, icon("undo")) } else { String::new() }, if hear { " hear" } else { "" }, k.1, key_name(code(&s.set, id)), if hear { "Press a key".into() } else { esc(&match key_name(code(&s.set, id)) { n if n.is_empty() => "None".into(), n => n }) }) };
    let part = |t: &str, of: &[&str]| if of.is_empty() { String::new() } else { format!("<section><h3>{t}</h3><ul class=\"keys\">{}</ul></section>", of.iter().map(row).collect::<String>()) };
    rest.sort();
    // (UX) The few that are not bound here, so that every key there is stands on this sheet.
    let fixed = format!("<section><h3>Always the same</h3><ul class=\"keys\">{}</ul></section>", [("keys", "Hold, out at sea: the keys for what you are doing"), ("boats", "Boats"), ("goals", "The chapter's steps"), ("digits", "A part from the bar"), ("wheel", "The next part of the bar"), ("click", "Work, strike, place"), ("rclick", "Take apart, while building"), ("esc", "Pause")].iter().map(|(id, what)| format!("<li><span>{what}</span><span class=\"keycap fixed\">{}</span></li>", esc(&crate::ui::hud::key_word(&s.set, id)))).collect::<String>());
    let n = KEYS.iter().filter(|k| !clash(&s.set, k.0).is_empty()).count();
    format!("<div class=\"pane wide\" data-scroll data-k=\"keys\"><div class=\"tools\"><p class=\"{}\">{}</p>{}</div><div class=\"keysets\">{}{}</div><p class=\"quiet tip\">The mouse looks; its buttons work and take apart; its wheel walks the bar, and 1 to 9 pick from it. Some keys do one thing ashore and another at the helm, so two on one key can be meant.</p></div>", if n > 0 { "warn-line" } else { "quiet" }, if n > 0 { format!("{n} share a key with another.") } else { "Press one to change it. Esc leaves it as it is.".into() }, if s.set.keys.is_empty() { String::new() } else if s.confirm == "keys" { format!("<span class=\"acts\">{}{}</span>", button("main small", "k-reset", "Put them all back"), button("small", "no", "Keep mine")) } else { button("small", "sure:keys", "Put them all back") }, GROUPS.iter().map(|g| part(g.0, g.1)).collect::<String>(), part("And", &rest) + &fixed)
}

// ── Worlds kept ──
pub fn card(c: &SaveCard, confirm: &str, lead: bool) -> String {
    let n = c.slot;
    let words = [if c.sea.is_empty() { String::new() } else { esc(&c.sea) }, format!("day {}", c.day), if c.chapter > 0 { format!("chapter {}", roman(c.chapter as usize)) } else { String::new() }].into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join(", ");
    let name = if c.name.trim().is_empty() { "A world with no name".into() } else { esc(&c.name) };
    let end = if confirm == format!("delete:{n}") { format!("<div class=\"sure\"><p>Let {name} go for good? It cannot be got back.</p><div class=\"acts\">{}{}</div></div>", button("danger", &format!("delete:{n}"), "Delete it"), button("", "no", "Keep it")) } else { format!("<div class=\"acts\">{}{}</div>", button(if lead { "main" } else { "" }, &format!("load:{n}"), "Sail"), button("plain", &format!("sure:delete:{n}"), &format!("Delete<span class=\"sr\"> {name}</span>"))) };
    format!("<li class=\"save\" data-k=\"save-{n}\"><span class=\"shot\">{}</span><div><h3 class=\"display\">{name}</h3><p>{}</p><p class=\"quiet\">{} at sea, renown {}{}</p>{end}</div></li>", if c.picture.starts_with("data:image/") { format!("<img src=\"{}\" alt=\"\" draggable=\"false\">", esc(&c.picture)) } else { icon("sea") }, cap(&words), hours(c.hours), c.renown, when(c.when))
}
/// The day it was last played, as the reader's own calendar writes it. `when` is milliseconds since 1970; "" if it is not known.
fn when(ms: f64) -> String {
    if !ms.is_finite() || ms < 1e11 { return String::new(); }
    #[cfg(target_arch = "wasm32")]
    { let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ms)); format!(", last played {}", String::from(d.to_locale_date_string("en-GB", &wasm_bindgen::JsValue::UNDEFINED))) }
    #[cfg(not(target_arch = "wasm32"))]
    { String::new() }
}
/// Newest first.
pub fn sorted(v: &[SaveCard]) -> Vec<&SaveCard> { let mut l: Vec<_> = v.iter().collect(); l.sort_by(|a, b| b.when.total_cmp(&a.when)); l }
pub const IMPORT: &str = "<button type=\"button\" class=\"btn\" data-do=\"import\" data-k=\"import\">Bring one in from a file</button>";
pub fn saves(s: &State) -> String {
    let v = sorted(&s.saves);
    let list = if v.is_empty() { empty("chest", "No worlds kept yet", "Save this one, and it will be here.") } else { format!("<ul class=\"saves\">{}</ul>", v.iter().map(|c| card(c, &s.confirm, false)).collect::<String>()) };
    format!("<div class=\"pane wide\" data-scroll data-k=\"saves\"><div class=\"tools acts\">{}{}{IMPORT}</div>{}{list}</div>", button("main", "save", &format!("{}Save now", icon("save"))), button("", "export", "Keep a copy as a file"), if s.said.is_empty() { String::new() } else { format!("<p class=\"warn-line\" role=\"alert\">{}</p>", esc(&s.said)) })
}

#[derive(Default)]
pub struct Menu { pub part: String, /// The action waiting for a key.
    pub hear: String, /// (UX) The first steps have just been asked for again.
    pub steps: bool }
pub fn act(s: &mut State, v: &str, a: &str, out: &mut Vec<Out>) -> bool {
    let mut tell = |s: &State| out.push(Out::Settings(s.set.clone()));
    match v {
        "s-part" => s.menu.part = a.into(),
        "s-set" => if let Some((id, n)) = a.split_once(':') { if n.parse().is_ok_and(|n| set(&mut s.set, id, n)) { tell(s); } },
        "s-quality" => if a.parse().is_ok_and(|n| set(&mut s.set, "quality", n)) { tell(s); },
        "s-flip" => { let n = if get(&s.set, a) > 0.5 { 0.0 } else { 1.0 }; if set(&mut s.set, a, n) { tell(s); } }
        "s-one" => { let n = get(&Settings::default(), a); if set(&mut s.set, a, n) { tell(s); } }
        "s-reset" => { s.set = Settings { keys: std::mem::take(&mut s.set.keys), ..Default::default() }; tell(s); }
        "k-hear" => s.menu.hear = if s.menu.hear == a { String::new() } else { a.into() },
        "k-one" => { s.set.keys.remove(a); tell(s); }
        "k-reset" => { s.set.keys.clear(); tell(s); }
        "s-steps" => { crate::ui::hud::set_steps_done(false); s.menu.steps = true; }
        _ => return false,
    }
    true
}
/// The sheet a key opens, by the player's own keys.
pub fn sheet_of(s: &Settings, pressed: &str) -> Option<Sheet> { [("bench", Sheet::Bench), ("chart", Sheet::Chart), ("pack", Sheet::Pack), ("guide", Sheet::Guide), ("parts", Sheet::Parts)].into_iter().find(|k| !pressed.is_empty() && code(s, k.0) == pressed).map(|k| k.1) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_setting_can_be_reached() {
        // What the struct has is what the sheet shows: a field added there and not here fails this.
        let v = serde_json::to_value(Settings::default()).unwrap();
        for k in v.as_object().unwrap().keys().filter(|k| *k != "keys") { assert!(FIELDS.iter().flat_map(|g| g.2).any(|f| f.id == k), "{k} is not on the sheet"); }
        for f in FIELDS.iter().flat_map(|g| g.2) { let mut s = Settings::default(); let was = get(&s, f.id); let to = match f.form { Form::Slide(a, b, ..) => if was > a { a } else { b }, _ => 1.0 - was.clamp(0.0, 1.0) }; assert!(set(&mut s, f.id, to), "{}", f.id); assert_eq!(get(&s, f.id), to, "{}", f.id); }
        let mut s = Settings::default(); assert!(!set(&mut s, "fov", f32::NAN) && !set(&mut s, "nothing", 1.0)); set(&mut s, "fov", 900.0); assert_eq!(s.fov, 110.0);
    }
    #[test]
    fn two_on_one_key_are_told_of() {
        let mut s = Settings::default();
        for k in KEYS { assert!(clash(&s, k.0).is_empty(), "{} from the start", k.0); }
        bind(&mut s, "eat", "KeyE"); assert_eq!(clash(&s, "eat"), ["Use, board, talk"]); assert_eq!(clash(&s, "use"), ["Eat"]);
        bind(&mut s, "eat", "KeyX"); assert!(s.keys.is_empty());
        bind(&mut s, "chart", "KeyN"); assert_eq!(sheet_of(&s, "KeyN"), Some(Sheet::Chart)); assert_eq!(sheet_of(&s, "KeyM"), None);
    }
}
