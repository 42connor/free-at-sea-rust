//! The bag and the gear: what is carried, what is stowed, what is worn, what the legends left, what the raft holds, and what
//! the people here would trade.
use super::{State, bench::slot, kit::*};
use crate::ui::{Out, dom::{esc, icon}};
use fas_core::{ids::Relic, input::{Act, Ask, Difficulty}, items::Item, myth, progress::{self, NodeKind}, view::Sheets};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum From { Bag, Store }
#[derive(Default)]
pub struct Pack { pub tab: String, pub pick: Option<(From, Item)> }

pub fn relic(r: Relic) -> (String, &'static str, &'static str) {
    match fas_core::ids::MythId::ALL.iter().map(|&m| myth::spec(m)).find(|m| m.relic == Some(r)) { Some(m) => (m.relic_name.into(), m.relic_text, m.power), None => (cap(&r.id().replace('-', " ")), "", "") }
}
fn tile(s: &State, from: From, i: Item, n: u16) -> String {
    let f = if from == From::Bag { "bag" } else { "store" };
    format!("<button type=\"button\" class=\"tile\" style=\"--c:{}\" aria-pressed=\"{}\" aria-label=\"{}: {n}\" data-do=\"p-{f}:{}\" data-k=\"{f}:{}\">{}<span>{}</span><b class=\"num\">{n}</b></button>", tint(i), s.pack.pick == Some((from, i)), i.name(), i.id(), i.id(), icon(&format!("item:{}", i.id())), i.name())
}
fn picked(s: &State, d: &Sheets) -> String {
    let Some((from, i)) = s.pack.pick else { return "<p class=\"quiet tip\">Pick something to eat it, drop it, plant it or move it.</p>".into() };
    let n = if from == From::Bag { d.bag.iter() } else { d.store.iter() }.find(|x| x.0 == i).map_or(0, |x| x.1);
    let id = i.id();
    let mut acts = String::new();
    match from {
        From::Bag => {
            if i.food() > 0.0 { acts += &button("main", &format!("p-eat:{id}"), &format!("{}Eat one", icon("eat"))); }
            if i == Item::Seed { acts += &button("main", "p-plant", &format!("{}Plant one here", icon("part:planter"))); }
            acts += &button("", &format!("p-drop:{id}:1"), "Drop one");
            if n > 1 { acts += &button("", &format!("p-drop:{id}:{n}"), &format!("Drop all {n}")); }
        }
        From::Store if !d.at_home => acts += "<p class=\"quiet\">Come back to the raft to take it.</p>",
        From::Store if room(d) == 0 => acts += "<p class=\"quiet\">The bag is full: stow or drop something first.</p>",
        From::Store => {
            acts += &button("main", &format!("p-take:{id}:1"), "Take one");
            if n > 5 { acts += &button("", &format!("p-take:{id}:5"), "Take 5"); }
            if n > 1 { acts += &button("", &format!("p-take:{id}:{n}"), &format!("Take all {n}")); }
        }
    }
    format!("<div class=\"detail\" data-k=\"picked\" style=\"--c:{}\"><header><span class=\"big-ic\">{}</span><div><h3 class=\"display\">{}</h3><p class=\"quiet\">{n} {}</p></div></header><p>{}.</p>{}<div class=\"acts\">{acts}</div></div>", tint(i), icon(&format!("item:{id}")), i.name(), if from == From::Bag { "in the bag" } else { "stowed on the raft" }, i.note(), if i.food() > 0.0 { format!("<p class=\"quiet\">One takes off {:.0} in a hundred of your hunger.</p>", i.food()) } else { String::new() })
}
/// How much more the bag will take.
fn room(d: &Sheets) -> u32 { d.carry.saturating_sub(d.bag.iter().map(|b| b.1 as u32).sum()) }
fn carried(s: &State, d: &Sheets) -> String {
    let n: u32 = d.bag.iter().map(|b| b.1 as u32).sum();
    let m: u32 = d.store.iter().map(|b| b.1 as u32).sum();
    let bag = if d.bag.is_empty() { "<p class=\"quiet none\">Empty. Take what floats past.</p>".into() } else { format!("<div class=\"tiles\">{}</div>", d.bag.iter().map(|&(i, n)| tile(s, From::Bag, i, n)).collect::<String>()) };
    let store = if d.store.is_empty() { "<p class=\"quiet none\">Nothing stowed yet. What is stowed is never lost with a life.</p>".into() } else { format!("<div class=\"tiles\">{}</div>", d.store.iter().map(|&(i, n)| tile(s, From::Store, i, n)).collect::<String>()) };
    format!("<div class=\"split\"><div class=\"pane\" data-scroll data-k=\"things\"><section><h3>{}In the bag<span class=\"num{}\">{n}{}</span>{}</h3>{bag}</section><section><h3>{}On the raft<span class=\"num\">{m}</span></h3>{store}</section></div><aside class=\"side\" data-scroll data-k=\"side\" aria-live=\"polite\">{}{}</aside></div>", icon("bag"), if room(d) == 0 { " full" } else { "" }, if d.difficulty == Difficulty::Creative { String::new() } else { format!(" of {}", d.carry) }, if n > 0 && d.at_home { button("small", "p-stow", &format!("{}Stow it all", icon("stow"))) } else { String::new() }, icon("chest"), picked(s, d), raft(d))
}
fn raft(d: &Sheets) -> String {
    let f = d.flow;
    let row = |ic: &str, said: &str, made: f32, used: f32, unit: &str, held: String| format!("<li class=\"{}\">{}<span><b>{said}</b><small>{held}</small></span><span class=\"num\">{made:.1}<em>made</em></span><span class=\"num\">{used:.1}<em>used</em></span><small class=\"unit\">{unit}</small></li>", if made + 0.05 < used { "short" } else { "" }, icon(ic));
    format!("<section class=\"raft\"><h3>{}The raft, a day</h3><ul class=\"sums\">{}{}{}</ul><p class=\"fuel\">{}<span>Fuel ashore: <b class=\"num\">{:.0} L</b> oil, <b class=\"num\">{:.0} L</b> bio</span></p><button type=\"button\" class=\"switch\" role=\"switch\" aria-checked=\"{}\" data-do=\"p-anchor:{}\" data-k=\"p-anchor\"><i></i><span><b>Anchored</b><small>{}</small></span></button></section>", icon("home"),
        row("power", "Power", f.power, f.draw, "kWh", format!("{:.1} of {:.0} kWh held", d.charge.max(0.0), f.bank.max(0.0))), row("water", "Water", f.water, f.thirst, "m³", format!("{:.1} m³ in the tank", d.fresh.max(0.0))), row("food", "Food", f.food, f.hunger, "kg", format!("{} {}", f.beds, if f.beds == 1 { "bed" } else { "beds" })),
        icon("fuel"), d.oil.max(0.0), d.bio.max(0.0), d.anchored, if d.anchored { "up" } else { "down" }, if d.anchored { "She holds where she is" } else { "She drifts, and a tug can push her" })
}
const SLOTS: [&str; 8] = ["head", "face", "body", "chest", "back", "belt", "legs", "feet"];
fn worn(d: &Sheets) -> String {
    let have: Vec<_> = d.tree.iter().filter(|r| r.node.kind == NodeKind::Gear && r.state == progress::NodeState::Learned).map(|r| r.node).collect();
    let on = |id: &str| d.worn.iter().any(|w| w == id);
    let body: String = SLOTS.iter().map(|&w| { let mine: Vec<_> = have.iter().filter(|n| n.slot == w).collect(); format!("<li><span class=\"worn-at\">{}</span><div>{}</div></li>", slot(w), if mine.is_empty() { "<p class=\"quiet none\">Nothing made for it</p>".into() } else { mine.iter().map(|n| format!("<button type=\"button\" class=\"gear\" aria-pressed=\"{}\" data-do=\"p-wear:{}\" data-k=\"p-wear:{}\">{}<span><b>{}</b><small>{}</small></span><em>{}</em></button>", on(n.id), n.id, n.id, icon(&node_icon(n.id)), esc(n.name), esc(n.gives.first().copied().unwrap_or("")), if on(n.id) { "Worn" } else { "Wear" })).collect::<String>() }) }).collect();
    let tools: String = d.tree.iter().filter(|r| r.node.kind == NodeKind::Tool && r.state == progress::NodeState::Learned).filter_map(|r| fas_core::ids::Tool::from_id(r.node.id).map(|t| (t, r.node.name))).map(|(t, name)| format!("<button type=\"button\" class=\"tag\" data-do=\"p-hold:{}\" data-k=\"p-hold:{}\">{}{}</button>", t.id(), t.id(), icon(&format!("tool:{}", t.id())), esc(name))).collect();
    format!("<div class=\"pane wide\" data-scroll data-k=\"worn\"><ul class=\"slots\">{body}</ul>{}</div>", if tools.is_empty() { String::new() } else { format!("<section><h3>{}Take in hand</h3><div class=\"chips wrap\">{tools}</div></section>", icon("hold")) })
}
/// (UX) Every tool there is, owned or not: what it is for, and for the ones not yet owned what they take and what comes
/// first, with a button that makes it or leads to it.
fn tools(s: &State, d: &Sheets) -> String {
    use fas_core::{ids::Tool, progress::NodeState};
    let knows = |id: &str| d.tree.iter().any(|r| r.node.id == id && r.state == NodeState::Learned);
    let near = d.at_home || d.difficulty == Difficulty::Creative;
    let mut all: Vec<(Tool, Option<NodeState>)> = Tool::ALL.iter().filter(|t| **t != Tool::Hand).map(|&t| (t, if t == Tool::Shovel { Some(NodeState::Learned) } else { d.tree.iter().find(|r| r.node.id == t.id()).map(|r| r.state) })).collect();
    all.sort_by_key(|t| match t.1 { Some(NodeState::Learned) => 0, Some(NodeState::Payable) => 1, Some(NodeState::Open) => 2, _ => 3 });
    let rows: String = all.iter().map(|&(t, state)| {
        let id = t.id(); let (_, does) = progress::tool_about(t); let node = progress::node(id);
        let how = progress::tool_getting(t, knows);
        let foot = match state {
            Some(NodeState::Learned) => format!("<p class=\"made\">{}Yours</p>{}", icon("check"), button("small", &format!("p-hold:{id}"), &format!("{}Take in hand", icon("hold")))),
            Some(NodeState::Payable) if near => format!("<p class=\"prices\">{}</p>{}", node.map_or(String::new(), |n| price(n.bill, |i| super::have(d, i))), button("main small", &format!("p-make:{id}"), &format!("{}Make it", icon("make")))),
            Some(NodeState::Payable) => format!("<p class=\"prices\">{}</p><p class=\"quiet\">You have what it takes. It is made at the workbench on your raft.</p>", node.map_or(String::new(), |n| price(n.bill, |i| super::have(d, i)))),
            Some(_) => format!("<p class=\"prices\">{}</p><p class=\"quiet\">{}{}.</p>{}", node.map_or(String::new(), |n| price(n.bill, |i| super::have(d, i))), icon("lock"), esc(&how), button("small", &format!("t-node:{id}"), "Show me at the workbench")),
            None => format!("<p class=\"quiet\">{}{}.</p>", icon("lock"), esc(&how)),
        };
        format!("<li class=\"{}\" data-k=\"tool-{id}\"><span class=\"big-ic\">{}</span><div><h3 class=\"display\">{}</h3><p>{}</p><div class=\"acts\">{foot}</div></div></li>", if state == Some(NodeState::Learned) { "on" } else { "" }, icon(&format!("tool:{id}")), esc(&crate::ui::hud::tool_name(t)), esc(does))
    }).collect();
    format!("<div class=\"pane wide\" data-scroll data-k=\"tools\"><p class=\"quiet tip\">{}</p><ul class=\"relics toolkit\">{rows}</ul></div>", crate::ui::hud::keyed_html(&s.set, "Out at sea, {tool} goes round the tools you own, and holding the mouse button works with the one in hand. Bare hands take, open and build."))
}
pub fn relics(d: &Sheets, gear: bool) -> String {
    if d.relics.is_empty() && gear { return empty("legend", "No relics yet", "The sea's legends each leave something behind, if you see them through. The logbook says where they are met."); }
    format!("<ul class=\"relics\">{}</ul>", d.relics.iter().map(|&(r, on)| { let (name, text, power) = relic(r); format!("<li class=\"{}\"><span class=\"big-ic\">{}</span><div><h3 class=\"display\">{}</h3><p>{}</p>{}{}</div></li>", if on { "on" } else { "" }, icon("legend"), esc(&name), esc(text), if power.is_empty() { String::new() } else { format!("<p class=\"power\">{}{}</p>", icon("power"), esc(power)) }, if gear { button(if on { "" } else { "main" }, &format!("p-relic:{}:{}", r.id(), !on), if on { "Put it away" } else { "Carry it" }) } else { String::new() }) }).collect::<String>())
}
fn trade(d: &Sheets) -> String {
    let Some(v) = d.village else { return String::new() };
    let name = d.chart.villages.iter().find(|q| q.0 == v).map_or("the village", |q| q.1.as_str());
    if d.offers.is_empty() { return empty("trade", &format!("Nothing to trade at {name}"), "They have what they need today. Ask again tomorrow."); }
    format!("<div class=\"pane wide\" data-scroll data-k=\"trade\"><p class=\"quiet\">They take what is in your bag, not what is on the raft.</p>{}</div>", offers(d))
}
/// What the village near by would trade, each with its button: here, and under what its people say.
pub fn offers(d: &Sheets) -> String {
    let Some(v) = d.village else { return String::new() };
    let bag = |i: Item| d.bag.iter().find(|b| b.0 == i).map_or(0, |b| b.1 as u32);
    format!("<ul class=\"offers\">{}</ul>", d.offers.iter().enumerate().map(|(n, o)| { let can = o.give.iter().all(|&(i, n)| bag(i) >= n as u32); format!("<li class=\"{}\" data-k=\"offer-{n}\"><div class=\"swap\"><span>{}</span>{}<span>{}</span></div><p>{}</p><button type=\"button\" class=\"btn {}\" data-do=\"p-trade:{v}:{n}\" data-k=\"p-trade:{n}\"{}>{}</button></li>", if can { "can" } else { "" }, price(&o.give, bag), icon("right"), price(&o.get, |_| u32::MAX), esc(&o.note), if can { "main" } else { "" }, if can { "" } else { " disabled" }, if can { "Trade" } else { "Not enough in the bag" }) }).collect::<String>())
}
pub fn html(s: &State, d: &Sheets) -> String {
    let t = tab(s, d);
    let mut of = vec![("bag", "Carried", 0), ("gear", "Worn", 0), ("tools", "Tools", 0), ("relics", "Relics", d.relics.len())];
    if d.village.is_some() { of.push(("trade", "Trade", d.offers.len())); }
    format!("<div class=\"pack\">{}{}</div>", tabs("Bag and gear", "p-tab", t, &of), match t { "gear" => worn(d), "tools" => tools(s, d), "relics" => format!("<div class=\"pane wide\" data-scroll data-k=\"relics\">{}</div>", relics(d, true)), "trade" => trade(d), _ => carried(s, d) })
}
fn tab<'a>(s: &'a State, d: &Sheets) -> &'a str { match s.pack.tab.as_str() { "trade" if d.village.is_none() => "bag", "" => if d.village.is_some() && !d.offers.is_empty() { "trade" } else { "bag" }, t => t } }
pub fn act(s: &mut State, v: &str, a: &str, out: &mut Vec<Out>) -> bool {
    if !v.starts_with("p-") { return false; }
    let mut w = a.split(':');
    let one = w.next().unwrap_or(""); let two = w.next().unwrap_or("");
    let n = two.parse::<u16>().unwrap_or(1);
    let it = Item::from_id(one);
    let mut ask = |a| out.push(Out::Ask(a));
    match (v, it) {
        ("p-tab", _) => s.pack.tab = a.into(),
        // (UX) Straight to one of its tabs from another sheet; and a tool made from the list of them.
        ("p-open", _) => { s.pack.tab = one.into(); out.push(Out::Open(crate::ui::Sheet::Pack)); }
        ("p-make", _) => ask(Ask::Learn(one.into())),
        ("p-bag", Some(i)) => s.pack.pick = Some((From::Bag, i)),
        ("p-store", Some(i)) => s.pack.pick = Some((From::Store, i)),
        ("p-eat", Some(i)) => ask(Ask::EatItem(i)),
        ("p-drop", Some(i)) => ask(Ask::DropItem(i, n)),
        ("p-take", Some(i)) => ask(Ask::TakeFromStore(i, n)),
        ("p-plant", _) => ask(Ask::PlantSeed),
        ("p-stow", _) => ask(Ask::StowAll),
        ("p-wear", _) => ask(Ask::Wear(one.into())),
        ("p-anchor", _) => ask(Ask::Anchor(one == "down")),
        ("p-relic", _) => if let Some(r) = Relic::from_id(one) { ask(Ask::SetGear(r, two == "true")); },
        ("p-trade", _) => if let (Ok(village), Ok(offer)) = (one.parse(), two.parse()) { ask(Ask::Trade { village, offer }); },
        ("p-hold", _) => if let Some(t) = fas_core::ids::Tool::from_id(one) { out.push(Out::Act(Act::Hold(t))); out.push(Out::Close); },
        _ => {}
    }
    true
}
