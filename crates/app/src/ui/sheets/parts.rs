//! Every part that can be built, to find and put on the bar; and the boats, to have one brought alongside.
use super::{State, have, kit::*};
use crate::ui::{Out, dom::{esc, icon}};
use fas_core::{ids::*, input::{Ask, Difficulty}, kit::{self, BarSlot, Group, PAINTS}, vessel::{self, Drive}, view::{PartRow, Sheets}};

/// How many places the bar has.
pub const BAR: usize = 9;
#[derive(Default)]
pub struct Parts { pub find: String, pub group: String, pub pick: Option<PartId>, pub style: u8, pub paint: u8, /// A card being dragged, and where the finger is.
    pub drag: Option<(PartId, f64, f64)> }
fn group(g: Group) -> (&'static str, &'static str, &'static str) { match g { Group::Build => ("build", "Build", "Decks, walls and what holds them up"), Group::Fit => ("fit", "Machines", "Power, water, food and work"), Group::Live => ("live", "Living", "Somewhere to sleep, sit and grow things") } }
fn needs(n: &str) -> &'static str { match n { "sky" => "Open sky over it", "under" => "Goes under the water", "waterline" => "Goes at the waterline", _ => "" } }
fn matches(s: &State, r: &PartRow) -> bool {
    let p = part(r.id); let f = s.parts.find.trim().to_lowercase();
    (s.parts.group.is_empty() || (s.parts.group == "can" && r.locked.is_none() && r.can > 0) || group(p.group).0 == s.parts.group) && (f.is_empty() || f.split_whitespace().all(|w| p.label.to_lowercase().contains(w) || p.about.to_lowercase().contains(w) || r.id.id().contains(w)))
}
fn card(s: &State, d: &Sheets, r: &PartRow) -> String {
    let p = part(r.id); let id = r.id.id();
    format!("<li data-k=\"pt-{id}\"><button type=\"button\" class=\"part{}\" aria-pressed=\"{}\" data-do=\"t-pick:{id}\" data-k=\"t-pick:{id}\"{}><span class=\"shot\">{}</span><b>{}</b>{}</button></li>", if r.locked.is_some() { " locked" } else if r.can > 0 { " can" } else { "" }, s.parts.pick == Some(r.id), if r.locked.is_none() { format!(" data-drag=\"{id}\"") } else { String::new() }, picture(&s.pics, &format!("part:{id}")), esc(p.label), match r.locked { Some(w) => format!("<small>{}{}</small>", icon("lock"), esc(&fas_core::progress::tree().iter().find(|n| n.id == w).map_or("Locked".into(), |n| n.name.to_string()))), None => format!("<span class=\"prices\">{}</span>", price(&kit::cost(r.id, 0), |i| have(d, i))) })
}
fn detail(s: &State, d: &Sheets, r: &PartRow) -> String {
    let p = part(r.id); let id = r.id.id();
    let style = s.parts.style.min(p.styles.len().saturating_sub(1) as u8);
    let signed = |v: f32, made: &str, used: &str, unit: &str| if v.abs() < 0.001 { String::new() } else { format!("<li class=\"{}\">{}<b class=\"num\">{:.1} {unit}</b> a day</li>", if v > 0.0 { "good" } else { "" }, if v > 0.0 { made } else { used }, v.abs()) };
    let does = [signed(p.power, "Makes ", "Draws ", "kWh"), signed(p.water, "Makes ", "Uses ", "m³"), signed(p.food, "Grows ", "Uses ", "kg"), if p.sleeps > 0 { format!("<li class=\"good\">Sleeps {}</li>", p.sleeps) } else { String::new() }, if needs(p.needs).is_empty() { String::new() } else { format!("<li>{}</li>", needs(p.needs)) }, if kit::marks(r.id).len() > 1 { format!("<li>Can be raised to Mk {}</li>", kit::marks(r.id).len()) } else { String::new() }, if p.kg > 0.0 { format!("<li>{:.0} kg, {}</li>", p.kg, if p.m3 * 1025.0 > p.kg { "and it floats" } else { "and it sinks" }) } else { String::new() }].concat();
    let styles = if p.styles.len() > 1 { format!("<div class=\"pickline\"><span>Style</span><div class=\"chips wrap\" role=\"radiogroup\" aria-label=\"Style\">{}</div></div>", p.styles.iter().enumerate().map(|(n, t)| format!("<button type=\"button\" class=\"tag\" role=\"radio\" aria-checked=\"{}\" data-do=\"t-style:{n}\" data-k=\"t-style:{n}\">{}</button>", n as u8 == style, esc(t))).collect::<String>()) } else { String::new() };
    let paints = format!("<div class=\"pickline\"><span>Paint</span><div class=\"paints\" role=\"radiogroup\" aria-label=\"Paint\">{}</div></div>", PAINTS.iter().enumerate().map(|(n, (t, c))| format!("<button type=\"button\" class=\"paint{}\" role=\"radio\" aria-checked=\"{}\" aria-label=\"{t}\" title=\"{t}\" style=\"--c:{}\" data-do=\"t-paint:{n}\" data-k=\"t-paint:{n}\"></button>", if c.is_none() { " own" } else { "" }, n as u8 == s.parts.paint, c.map_or("transparent".into(), |c| format!("rgb({:.0} {:.0} {:.0})", c[0] * 255.0, c[1] * 255.0, c[2] * 255.0)))).collect::<String>());
    let bar = match r.locked {
        Some(w) => format!("<div class=\"why-not\">{}<p>{}</p>{}</div>", icon("lock"), esc(&how_had(d, w)), button("main", &format!("t-node:{w}"), "Show me at the workbench")),
        None => format!("{styles}{paints}{}<p class=\"pickline\"><span>Put it on the bar</span></p>", bill(&kit::cost(r.id, style), |i| have(d, i))),
    };
    format!("<div class=\"detail\" data-k=\"detail\"><header><span class=\"shot big\">{}</span><div><h3 class=\"display\">{}</h3><p>{}</p></div></header><ul class=\"does\">{does}</ul>{bar}</div>", picture(&s.pics, &format!("part:{id}")), esc(p.label), esc(p.about))
}
fn bar(s: &State, d: &Sheets, live: bool) -> String {
    format!("<div class=\"mybar\" role=\"group\" aria-label=\"Your bar\">{}</div>", (0..BAR).map(|n| { let on = d.bar[n]; format!("<button type=\"button\" class=\"spot{}\" data-do=\"t-put:{n}\" data-k=\"t-put:{n}\" data-spot=\"{n}\" aria-label=\"Place {} of the bar{}\"{}>{}<b class=\"num\">{}</b></button>", if on.is_some() { " full" } else { "" }, n + 1, on.map_or(String::new(), |b| format!(", {}", part(b.id).label)), if live || on.is_some() { "" } else { " disabled" }, on.map_or_else(String::new, |b| picture(&s.pics, &format!("part:{}", b.id.id()))), n + 1) }).collect::<String>())
}
/// (UX) In a line, how the thing a node opens is had: its name, what comes first, what it takes.
fn how_had(d: &Sheets, node: &str) -> String {
    use fas_core::progress::{self, NodeState};
    match progress::node(node) { Some(n) => format!("{}. {}", n.name, progress::getting(n, |id| d.tree.iter().any(|r| r.node.id == id && r.state == NodeState::Learned))), None => waits(node) }
}
pub fn html(s: &State, d: &Sheets) -> String {
    let rows: Vec<&PartRow> = d.parts.iter().filter(|r| matches(s, r)).collect();
    let list: String = [Group::Build, Group::Fit, Group::Live].iter().filter_map(|&g| { let mut v: Vec<_> = rows.iter().filter(|r| part(r.id).group == g).collect(); if v.is_empty() { return None; } v.sort_by_key(|r| r.locked.is_some()); let (k, t, about) = group(g); Some(format!("<section data-k=\"gr-{k}\"><h3>{t}<small>{about}</small></h3><ul class=\"cards\">{}</ul></section>", v.iter().map(|r| card(s, d, r)).collect::<String>())) }).collect();
    let picked = s.parts.pick.and_then(|p| d.parts.iter().find(|r| r.id == p));
    let ready = picked.is_some_and(|r| r.locked.is_none());
    let g = if s.parts.group.is_empty() { "all" } else { &s.parts.group };
    format!("<div class=\"parts\"><div class=\"tools\"><label class=\"find\">{}<span class=\"sr\">Find a part</span><input type=\"search\" placeholder=\"Find a part\" value=\"{}\" data-in=\"t-find\" data-k=\"t-find\" data-first></label>{}</div><div class=\"split\"><div class=\"pane\" data-scroll data-k=\"parts\">{}</div><aside class=\"side\" data-scroll data-k=\"side\" aria-live=\"polite\">{}</aside></div><footer class=\"barline\"><p>{}</p>{}</footer></div>",
        icon("found"), esc(&s.parts.find), choose("Group", "t-group", g, &[("all", "All"), ("can", "Can build now"), ("build", "Build"), ("fit", "Machines"), ("live", "Living")]),
        if list.is_empty() { empty("build", "Nothing like that", "Try another word, or look in all of them.") } else { list },
        picked.map_or_else(|| empty("build", "Pick a part", "It says here what it does and costs. Drag one onto the bar, or pick it and press a place."), |r| detail(s, d, r)),
        match picked { Some(r) if d.bar.iter().flatten().any(|b| *b == chosen(s, r.id)) => format!("The <b>{}</b> is on the bar. Press it there to take it off.", esc(&part(r.id).label.to_lowercase())),
            Some(r) if ready => format!("Press a place for the <b>{}</b>, or a number key.", esc(&part(r.id).label.to_lowercase())), _ if d.bar.iter().any(|b| b.is_some()) => "Drag a part here, or press one to look at it.".into(), _ => "Drag a part here.".into() }, bar(s, d, ready))
}
/// The part as it is picked now, with its style and paint.
fn chosen(s: &State, id: PartId) -> BarSlot { let (style, paint) = if s.parts.pick == Some(id) { (s.parts.style, s.parts.paint) } else { (0, 0) }; BarSlot { id, style: style.min(part(id).styles.len().saturating_sub(1) as u8), paint } }
pub fn put(s: &State, n: usize, id: PartId, out: &mut Vec<Out>) {
    if n >= BAR || !s.data.as_ref().is_some_and(|d| d.parts.iter().any(|r| r.id == id && r.locked.is_none())) { return; }
    let b = chosen(s, id);
    out.push(Out::Ask(Ask::SetBar(n as u8, Some(b))));
}
pub fn act(s: &mut State, v: &str, a: &str, out: &mut Vec<Out>) -> bool {
    if !v.starts_with("t-") { return false; }
    match v {
        "t-pick" => { let p = PartId::from_id(a); if s.parts.pick != p { s.parts.style = 0; s.parts.paint = 0; } s.parts.pick = p; s.scroll_to = Some("detail".into()); }
        "t-find" => s.parts.find = a.into(),
        "t-group" => s.parts.group = if a == "all" { String::new() } else { a.into() },
        "t-style" => s.parts.style = a.parse().unwrap_or(0),
        "t-paint" => s.parts.paint = a.parse().unwrap_or(0),
        "t-put" => if let Some((n, on)) = a.parse::<usize>().ok().and_then(|n| Some((n, *s.data.as_ref()?.bar.get(n)?))) { match (s.parts.pick, on) {
            (Some(p), Some(b)) if b == chosen(s, p) => out.push(Out::Ask(Ask::SetBar(n as u8, None))),
            (Some(p), _) if s.data.as_ref().is_some_and(|d| d.parts.iter().any(|r| r.id == p && r.locked.is_none())) => put(s, n, p, out),
            (_, Some(b)) => { s.parts.pick = Some(b.id); s.parts.style = b.style; s.parts.paint = b.paint; s.scroll_to = Some("detail".into()); }
            _ => {}
        } },
        "t-node" => { s.bench.pick = a.into(); s.bench.placed = false; s.scroll_to = Some(format!("li-{a}")); out.push(Out::Open(crate::ui::Sheet::Bench)); }
        _ => {}
    }
    true
}

// ── Boats ──
pub fn boats(s: &State, d: &Sheets) -> String {
    let near = d.at_home || d.difficulty == Difficulty::Creative;
    let mut v = d.fleet.clone();
    v.sort_by_key(|b| (b.1.is_some(), b.2 < 0.0));
    let cards: String = v.iter().map(|&(id, locked, fuel)| {
        let p = vessel::spec(id); let k = id.id();
        let traits: Vec<&str> = [(p.sails, "Sails"), (p.dives, "Dives"), (p.flies, "Flies"), (p.hovers, "Goes up the beach"), (p.floats && !p.flies, "Floats")].iter().filter(|t| t.0).map(|t| t.1).collect();
        let drive = match p.drive { Drive::Electric => "Electric", Drive::Liquid => "Fuel", Drive::Wind => "Wind" };
        format!("<li class=\"boat{}\" data-k=\"bo-{k}\"><span class=\"shot\">{}</span><div><h3 class=\"display\">{}</h3><p>{}</p><ul class=\"does\"><li><b class=\"num\">{:.0} kn</b> flat out</li><li><b class=\"num\">{:.0} m</b> long</li><li>{drive}</li>{}</ul>{}{}</div></li>", if locked.is_some() { " locked" } else if fuel >= 0.0 { " mine" } else { "" }, picture(&s.pics, &format!("boat:{k}")), esc(p.name), esc(p.about), p.speed * 1.944, p.length, traits.iter().map(|t| format!("<li>{t}</li>")).collect::<String>(),
            if fuel >= 0.0 && p.drive != Drive::Wind { format!("<p class=\"tank\">{}<i class=\"bar-line\" style=\"--f:{:.2}\"></i><span class=\"num\">{:.0}%</span></p>", icon(if p.drive == Drive::Electric { "battery" } else { "fuel" }), fuel.clamp(0.0, 1.0), fuel.clamp(0.0, 1.0) * 100.0) } else { String::new() },
            match locked {
                // (UX) Not yet had: what she takes, with what is short in red; built from here when it can be paid, else the way to it.
                Some(w) => { let row = d.tree.iter().find(|r| r.node.id == w); let cost = row.map_or(String::new(), |r| format!("<p class=\"prices\">{}</p>", price(r.node.bill, |i| have(d, i))));
                    match row.map(|r| r.state) {
                        Some(fas_core::progress::NodeState::Payable) if near => format!("{cost}{}<p class=\"quiet\">She will lie beside your raft.</p>", button("main", &format!("boat-make:{w}:{k}"), &format!("{}Build her", icon("make")))),
                        Some(fas_core::progress::NodeState::Payable) => format!("{cost}<p class=\"quiet\">You have what she takes. She is built beside your raft.</p>"),
                        _ => format!("{cost}<div class=\"why-not\">{}<p>{}</p>{}</div>", icon("lock"), esc(&how_had(d, w)), button("small", &format!("t-node:{w}"), "Show me at the workbench")),
                    } }
                None if near => format!("{}<p class=\"quiet\">{}</p>", button("main", &format!("boat:{k}"), &format!("{}Bring her alongside", icon("boat"))), if fuel >= 0.0 { "She is out on the water now" } else { "Yours: she will lie beside your raft" }),
                None => "<p class=\"quiet\">Yours. Come within a swim of your raft to have her brought alongside.</p>".into(),
            })
    }).collect();
    format!("<div class=\"pane wide\" data-scroll data-k=\"boats\"><p class=\"fuel\">{}<span>At the raft: <b class=\"num\">{:.0} L</b> oil and <b class=\"num\">{:.0} L</b> of bio-fuel to fill from.{}{}</span></p><ul class=\"boats\">{cards}</ul></div>", icon("fuel"), d.oil.max(0.0), d.bio.max(0.0), if near { "" } else { " Come within a swim of it to change boats." }, if s.set.hints { format!(" Out at sea, {} opens this sheet.", crate::ui::hud::key_cap(&s.set, "boats")) } else { String::new() })
}
