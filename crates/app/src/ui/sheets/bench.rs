//! The workbench: the tree as a graph (tiers left to right, a band of rows to each branch, a line from what a thing needs),
//! and as a list. The tree itself is the core's; this only lays it out and says how each thing stands.
use super::{State, have, kit::*};
use crate::ui::{Out, dom::{esc, icon, icon_path}};
use fas_core::{input::Ask, progress::*, view::{Sheets, TreeRow}};
use std::collections::{BTreeSet, HashMap};

const W: f64 = 196.0;
const H: f64 = 46.0;
const COL: f64 = 258.0;
const ROW: f64 = 58.0;
const BAND: f64 = 44.0;
pub const LO: f64 = 0.3;
pub const HI: f64 = 1.8;
#[derive(Default)]
pub struct Bench { pub pick: String, /// Chosen by hand; else a list on a small screen.
    pub list: Option<bool>, pub view: View, pub placed: bool }
const BRANCHES: [Branch; 7] = [Branch::Water, Branch::Deep, Branch::Land, Branch::Boat, Branch::Air, Branch::Building, Branch::People];
fn branch(b: Branch) -> (&'static str, &'static str, &'static str) { match b { Branch::Water => ("Water", "water", "#7fd3de"), Branch::Deep => ("Deep", "depth", "#8fb0f2"), Branch::Land => ("Land", "fire", "#a9d98a"), Branch::Boat => ("Boats", "boat", "#f2b376"), Branch::Air => ("Air", "plane", "#c5d4ea"), Branch::Building => ("Building", "build", "#e5c79a"), Branch::People => ("People", "residents", "#f2a7a0") } }

struct Plan { at: Vec<(f64, f64)>, bands: Vec<(Branch, f64, f64)>, size: (f64, f64) }
/// Where everything goes: a thing stands at the middle of what hangs from it, and no two take the same place.
fn plan(rows: &[TreeRow]) -> Plan {
    let tiers: Vec<u8> = rows.iter().map(|r| r.node.tier).collect::<BTreeSet<_>>().into_iter().collect();
    let col = |n: usize| tiers.iter().position(|&t| t == rows[n].node.tier).unwrap_or(0);
    let by: HashMap<&str, usize> = rows.iter().enumerate().map(|(n, r)| (r.node.id, n)).collect();
    let mut kids = vec![vec![]; rows.len()];
    let mut root = vec![true; rows.len()];
    for (n, r) in rows.iter().enumerate() { if let Some(&up) = r.node.needs.iter().filter_map(|w| by.get(w)).find(|&&u| rows[u].node.branch == r.node.branch && col(u) < col(n)) { kids[up].push(n); root[n] = false; } }
    fn place(n: usize, kids: &[Vec<usize>], y: &mut f64, at: &mut [(f64, f64)]) -> f64 {
        at[n].1 = if kids[n].is_empty() { *y += ROW; *y - ROW } else { let v: Vec<f64> = kids[n].iter().map(|&k| place(k, kids, y, at)).collect(); (v[0] + v[v.len() - 1]) * 0.5 };
        at[n].1
    }
    let mut at: Vec<(f64, f64)> = (0..rows.len()).map(|n| (col(n) as f64 * COL, 0.0)).collect();
    let (mut y, mut bands) = (0.0, vec![]);
    for b in BRANCHES {
        let top = y;
        for n in 0..rows.len() { if root[n] && rows[n].node.branch == b { place(n, &kids, &mut y, &mut at); } }
        if y > top { bands.push((b, top, y)); y += BAND; }
    }
    Plan { size: ((tiers.len().max(1) - 1) as f64 * COL + W, (y - BAND).max(H)), at, bands }
}
/// The next thing worth making: what can be paid for now, or what is open and least short; the lowest tier first.
pub fn next(d: &Sheets) -> Option<&TreeRow> {
    let short = |r: &TreeRow| -> u32 { r.node.bill.iter().map(|&(i, n)| (n as u32).saturating_sub(have(d, i))).sum() };
    let opens = |r: &TreeRow| d.tree.iter().filter(|k| k.state != NodeState::Learned && k.node.needs.contains(&r.node.id)).count();
    d.tree.iter().filter(|r| matches!(r.state, NodeState::Open | NodeState::Payable)).min_by_key(|r| (r.state != NodeState::Payable, short(r), r.node.tier, usize::MAX - opens(r)))
}
fn word(s: NodeState) -> &'static str { match s { NodeState::Locked => "Locked", NodeState::Open => "Open", NodeState::Payable => "Ready to make", NodeState::Learned => "Made" } }
fn class(s: NodeState) -> &'static str { match s { NodeState::Locked => "locked", NodeState::Open => "open", NodeState::Payable => "can", NodeState::Learned => "done" } }
/// The small line under a name: what it waits for, what is short, or that it is ready.
fn note(d: &Sheets, r: &TreeRow) -> String {
    match r.state {
        NodeState::Learned => if d.worn.iter().any(|w| w == r.node.id) { "Worn".into() } else { "Made".into() },
        NodeState::Locked => { let w: Vec<&str> = r.node.needs.iter().filter_map(|w| d.tree.iter().find(|t| t.node.id == *w && t.state != NodeState::Learned)).map(|t| t.node.name).collect(); if w.is_empty() { "Locked".into() } else { format!("After {}", w.join(", ")) } }
        NodeState::Payable => "Ready to make".into(),
        NodeState::Open => { let w: Vec<String> = r.node.bill.iter().filter_map(|&(i, n)| { let s = (n as u32).saturating_sub(have(d, i)); (s > 0).then(|| format!("{s} {}", name(i, s).to_lowercase())) }).collect(); if w.is_empty() { "Open".into() } else { format!("Short {}", w.join(", ")) } }
    }
}
fn cut(s: &str, n: usize) -> String { if s.chars().count() <= n { s.into() } else { s.chars().take(n - 1).collect::<String>().trim_end().to_string() + "…" } }
/// What a thing rests on, back to the roots.
fn way<'a>(d: &'a Sheets, id: &'a str) -> Vec<&'a str> { let mut v = vec![id]; let mut k = 0; while k < v.len() { if let Some(r) = d.tree.iter().find(|r| r.node.id == v[k]) { for w in r.node.needs { if !v.contains(w) { v.push(w); } } } k += 1; } v }

fn graph(s: &State, d: &Sheets) -> String {
    let p = plan(&d.tree);
    let road = way(d, &s.bench.pick);
    let best = next(d).map_or("", |r| r.node.id);
    let mut o = String::with_capacity(60_000);
    for (b, y0, y1) in &p.bands { let (said, _, tint) = branch(*b); o += &format!("<g class=\"zone\" style=\"--c:{tint}\"><rect x=\"-22\" y=\"{:.0}\" width=\"{:.0}\" height=\"{:.0}\" rx=\"16\"/><text x=\"-8\" y=\"{:.0}\">{said}</text></g>", y0 - 30.0, p.size.0 + 44.0, y1 - y0 + 32.0, y0 - 11.0); }
    let mut top = String::new();
    for (n, r) in d.tree.iter().enumerate() { for w in r.node.needs {
        let Some(u) = d.tree.iter().position(|t| t.node.id == *w) else { continue };
        let (a, b) = (p.at[u], p.at[n]);
        let (x0, y0, x1, y1) = (a.0 + W, a.1 + H * 0.5, b.0, b.1 + H * 0.5);
        let bend = ((x1 - x0) * 0.5).clamp(26.0, 90.0);
        let on = road.contains(w) && road.contains(&r.node.id);
        let l = format!("<path class=\"link{}{}{}\" d=\"M{x0:.0} {y0:.0}C{:.0} {y0:.0} {:.0} {y1:.0} {x1:.0} {y1:.0}\"/>", match (d.tree[u].state, r.state) { (NodeState::Learned, NodeState::Learned) => " done", (NodeState::Learned, _) => " open", _ => "" }, if d.tree[u].node.branch != r.node.branch { " far" } else { "" }, if on { " on" } else { "" }, x0 + bend, x1 - bend);
        if on { top += &l } else { o += &l }
    } }
    o += &top;
    for (n, r) in d.tree.iter().enumerate() {
        let (x, y) = p.at[n]; let id = r.node.id; let on = s.bench.pick == id; let said = note(d, r);
        o += &format!("<g class=\"node {}{}{}\" style=\"--c:{}\" transform=\"translate({x:.0} {y:.0})\" role=\"button\" tabindex=\"{}\" aria-pressed=\"{on}\" aria-label=\"{}: {}. {}\" data-do=\"b-pick:{id}\" data-k=\"b-pick:{id}\"><rect class=\"plate\" width=\"{W}\" height=\"{H}\" rx=\"12\"/><g class=\"sign\" transform=\"translate(24 23)\"><path d=\"{}\"/></g><text class=\"nm\" x=\"46\" y=\"20\">{}</text><text class=\"nt\" x=\"46\" y=\"35\">{}</text></g>",
            class(r.state), if on { " on" } else { "" }, if id == best { " best" } else { "" }, branch(r.node.branch).2, if on { 0 } else { -1 }, esc(r.node.name), word(r.state), esc(&said), icon_path(&node_icon(id)), esc(&cut(r.node.name, 22)), esc(&cut(&said, 26)));
    }
    let v = s.bench.view;
    format!("<svg class=\"tree\" data-tree role=\"group\" aria-label=\"The tree: the arrow keys walk it, Enter picks\"><g data-world transform=\"translate({:.1} {:.1}) scale({:.4})\">{o}</g></svg>", v.x, v.y, v.k)
}

fn list(s: &State, d: &Sheets) -> String {
    let best = next(d).map_or("", |r| r.node.id);
    BRANCHES.iter().filter_map(|&b| {
        let mut v: Vec<&TreeRow> = d.tree.iter().filter(|r| r.node.branch == b).collect();
        if v.is_empty() { return None; }
        v.sort_by_key(|r| r.node.tier);
        let (said, ic, tint) = branch(b);
        let made = v.iter().filter(|r| r.state == NodeState::Learned).count();
        let rows: String = v.iter().map(|r| {
            let id = r.node.id; let on = s.bench.pick == id;
            format!("<li data-k=\"li-{id}\"><button type=\"button\" class=\"row {}{}\" aria-expanded=\"{on}\" data-do=\"b-pick:{id}\" data-k=\"b-pick:{id}\"><span class=\"row-ic\">{}</span><span class=\"row-t\"><b>{}</b><small>{}</small></span>{}</button>{}</li>", class(r.state), if id == best { " best" } else { "" }, icon(&node_icon(id)), esc(r.node.name), esc(&note(d, r)), match r.state { NodeState::Learned => icon("check"), NodeState::Locked => icon("lock"), _ => String::new() }, if on && s.narrow { format!("<div class=\"row-more\">{}</div>", detail(d, r)) } else { String::new() })
        }).collect();
        Some(format!("<section class=\"twig\" style=\"--c:{tint}\" data-k=\"br-{said}\"><h3>{}{said}<span class=\"num\">{made} of {}</span></h3><ul>{rows}</ul></section>", icon(ic), v.len()))
    }).collect()
}
fn kind(k: NodeKind) -> &'static str { match k { NodeKind::Tool => "A tool for the hand", NodeKind::Gear => "Gear, worn", NodeKind::Fitting => "For your boats", NodeKind::Plan => "A plan to build from", NodeKind::Knack => "A knack, always yours" } }
pub fn slot(s: &str) -> &'static str { match s { "face" => "Face", "feet" => "Feet", "back" => "Back", "body" => "Body", "chest" => "Chest", "head" => "Head", "legs" => "Legs", "belt" => "Belt", _ => "Worn" } }
fn detail(d: &Sheets, r: &TreeRow) -> String {
    let n = r.node; let id = n.id; let worn = d.worn.iter().any(|w| w == id);
    let (said, _, tint) = branch(n.branch);
    let act = match r.state {
        NodeState::Learned if n.kind == NodeKind::Gear => button(if worn { "big" } else { "big main" }, &format!("b-wear:{id}"), if worn { "Take it off" } else { "Put it on" }),
        NodeState::Learned => format!("<p class=\"made\">{}Made</p>", icon("check")),
        NodeState::Payable => button("big main", &format!("b-learn:{id}"), &format!("{}Make it", icon("make"))),
        NodeState::Open => format!("<button type=\"button\" class=\"btn big\" disabled>{}</button>", esc(&note(d, r))),
        NodeState::Locked => format!("<button type=\"button\" class=\"btn big\" disabled>{}{}</button>", icon("lock"), esc(&note(d, r))),
    };
    let chip = |t: &TreeRow, k: &str| format!("<button type=\"button\" class=\"tag {}\" data-do=\"b-pick:{}\" data-k=\"{k}:{}\">{}{}</button>", class(t.state), t.node.id, t.node.id, match t.state { NodeState::Learned => icon("check"), NodeState::Locked => icon("lock"), _ => String::new() }, esc(t.node.name));
    let needs: String = n.needs.iter().filter_map(|w| d.tree.iter().find(|t| t.node.id == *w)).map(|t| chip(t, "need")).collect();
    let then: String = d.tree.iter().filter(|t| t.node.needs.contains(&id)).map(|t| chip(t, "then")).collect();
    format!("<div class=\"detail\" style=\"--c:{tint}\" data-k=\"detail\"><header><span class=\"big-ic\">{}</span><div><h3 class=\"display\">{}</h3><p class=\"quiet\">{}, {said} tier {}</p></div></header><ul class=\"gives\">{}</ul>{}{act}{}{}</div>",
        icon(&node_icon(id)), esc(n.name), if n.slot.is_empty() { kind(n.kind).to_string() } else { format!("Worn: {}", slot(n.slot).to_lowercase()) }, n.tier,
        n.gives.iter().map(|g| format!("<li>{}</li>", esc(g))).collect::<String>(),
        if r.state == NodeState::Learned { String::new() } else { bill(n.bill, |i| have(d, i)) },
        if needs.is_empty() { String::new() } else { format!("<div class=\"chips\"><span>Needs</span>{needs}</div>") },
        if then.is_empty() { String::new() } else { format!("<div class=\"chips\"><span>Leads to</span>{then}</div>") })
}
pub fn as_list(s: &State) -> bool { s.bench.list.unwrap_or(s.narrow) }
pub fn html(s: &State, d: &Sheets) -> String {
    if d.tree.is_empty() { return empty("make", "Nothing to make yet", "The workbench has no plans pinned to it."); }
    let l = as_list(s);
    let chips: String = BRANCHES.iter().filter(|&&b| d.tree.iter().any(|r| r.node.branch == b)).map(|&b| { let (said, ic, tint) = branch(b); let n = d.tree.iter().filter(|r| r.node.branch == b && r.state == NodeState::Payable).count(); format!("<button type=\"button\" class=\"tag br\" style=\"--c:{tint}\" data-do=\"b-go:{said}\" data-k=\"b-go:{said}\">{}{said}{}</button>", icon(ic), if n > 0 { format!("<b class=\"count num\" title=\"Ready to make\">{n}</b>") } else { String::new() }) }).collect();
    let hint = next(d).map_or(String::new(), |r| format!("<button type=\"button\" class=\"btn nextup\" data-do=\"b-next\" data-k=\"b-next\">{}<span><small>{}</small>{}</span></button>", icon(&node_icon(r.node.id)), if r.state == NodeState::Payable { "Ready now" } else { "Nearest" }, esc(r.node.name)));
    let picked = d.tree.iter().find(|r| r.node.id == s.bench.pick);
    let side = if l && s.narrow { String::new() } else { format!("<aside class=\"side\" data-scroll data-k=\"side\" aria-live=\"polite\">{}</aside>", picked.map_or_else(|| empty("make", "Pick something", "It says here what it does and what it takes."), |r| detail(d, r))) };
    let main = if l { format!("<div class=\"twigs\" data-scroll data-k=\"twigs\">{}</div>", list(s, d)) } else { format!("<div class=\"tree-box\" data-k=\"tree\">{}<div class=\"zoomers\">{}{}{}</div></div>", graph(s, d), zoomer("b-zoom:in", "plus", "Closer"), zoomer("b-zoom:out", "minus", "Further out"), zoomer("b-zoom:all", "fit", "All of it")) };
    format!("<div class=\"bench{}\"><div class=\"tools\">{hint}<div class=\"chips scroll-x\">{chips}</div>{}</div><div class=\"bench-main\">{main}{side}</div></div>", if l { " as-list" } else { "" }, choose("Show as", "b-show", if l { "list" } else { "tree" }, &[("tree", "Tree"), ("list", "List")]))
}
/// The thing an arrow key leads to from the one picked.
pub fn walk(d: &Sheets, from: &str, dir: (i32, i32)) -> Option<&'static str> {
    let p = plan(&d.tree);
    let n = d.tree.iter().position(|r| r.node.id == from)?;
    let rest: Vec<usize> = (0..d.tree.len()).filter(|&k| k != n).collect();
    toward(p.at[n], dir, rest.iter().map(|&k| p.at[k])).map(|k| d.tree[rest[k]].node.id)
}
/// The view moved no further than it takes to have a thing in it: `size` is the tree's room.
pub fn look_at(s: &mut State, id: &str, size: (f64, f64)) {
    let Some(d) = &s.data else { return };
    if size.0 < 10.0 { s.bench.placed = false; return; }
    let p = plan(&d.tree);
    let Some(n) = d.tree.iter().position(|r| r.node.id == id) else { return };
    let v = &mut s.bench.view;
    if !s.bench.placed { s.bench.placed = true; v.k = (size.1 / 620.0).clamp(0.8, 1.15); v.put((p.at[n].0 + W * 0.5, p.at[n].1 + H * 0.5), (size.0 * 0.36, size.1 * 0.42)); v.x = v.x.min(44.0); v.y = v.y.min(52.0); }
    let pad = 34.0;
    let (a, b) = (v.to(p.at[n].0, p.at[n].1), v.to(p.at[n].0 + W, p.at[n].1 + H));
    if b.0 > size.0 - pad { v.x -= b.0 - size.0 + pad; } else if a.0 < pad { v.x += pad - a.0; }
    if b.1 > size.1 - pad { v.y -= b.1 - size.1 + pad; } else if a.1 < pad { v.y += pad - a.1; }
}
pub fn bounds(d: &Sheets) -> [f64; 4] { let p = plan(&d.tree); [0.0, 0.0, p.size.0, p.size.1] }
pub fn act(s: &mut State, v: &str, a: &str, size: (f64, f64), out: &mut Vec<Out>) -> bool {
    if !v.starts_with("b-") { return false; }
    let Some(d) = s.data.clone() else { return true };
    match v {
        "b-pick" => if s.bench.pick == a && as_list(s) && s.narrow { s.bench.pick.clear(); } else { s.bench.pick = a.into(); look_at(s, a, size); if as_list(s) && s.narrow { s.scroll_to = Some(format!("li-{a}")); } },
        "b-next" => if let Some(r) = next(&d) { s.bench.pick = r.node.id.into(); look_at(s, r.node.id, size); s.scroll_to = Some(format!("li-{}", r.node.id)); },
        "b-learn" => if d.tree.iter().any(|r| r.node.id == a && r.state == NodeState::Payable) { out.push(Out::Ask(Ask::Learn(a.into()))); },
        "b-wear" => out.push(Out::Ask(Ask::Wear(a.into()))),
        "b-show" => { s.bench.list = Some(a == "list"); s.bench.placed = false; }
        "b-go" => {
            let mine: Vec<&TreeRow> = d.tree.iter().filter(|r| branch(r.node.branch).0 == a).collect();
            if let Some(r) = mine.iter().find(|r| r.state == NodeState::Payable).or_else(|| mine.iter().find(|r| r.state == NodeState::Open)).or(mine.first()) { s.bench.placed = false; if !s.narrow { s.bench.pick = r.node.id.into(); } look_at(s, r.node.id, size); s.scroll_to = Some(format!("br-{a}")); }
        }
        "b-zoom" => { let b = bounds(&d); let w = &mut s.bench.view; match a { "in" => w.zoom(1.3, size.0 * 0.5, size.1 * 0.5, LO, HI), "out" => w.zoom(1.0 / 1.3, size.0 * 0.5, size.1 * 0.5, LO, HI), _ => { w.k = ((size.0 - 70.0) / b[2]).min((size.1 - 90.0) / b[3]).clamp(LO, HI); w.put((b[2] * 0.5, b[3] * 0.5), (size.0 * 0.5, size.1 * 0.5)); } } w.hold(b, size.0, size.1); }
        _ => {}
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use fas_core::items::Item;
    fn rows() -> Vec<TreeRow> {
        let n = |id, branch, tier, needs| -> TreeRow { TreeRow { node: Box::leak(Box::new(Node { id, name: id, branch, tier, needs, bill: &[(Item::Wood, 2)], kind: NodeKind::Tool, gives: &[], slot: "" })), state: NodeState::Open } };
        vec![n("a", Branch::Water, 1, &[]), n("b", Branch::Water, 2, &["a"]), n("c", Branch::Water, 2, &["a"]), n("d", Branch::Water, 3, &["b", "nothing"]), n("e", Branch::Land, 1, &[]), n("f", Branch::Land, 3, &["c"])]
    }
    #[test]
    fn nothing_stands_on_anything_else() {
        for r in [rows(), tree().iter().map(|node| TreeRow { node, state: NodeState::Open }).collect()] {
            let p = plan(&r);
            for a in 0..r.len() { for b in 0..a { let (u, v) = (p.at[a], p.at[b]); assert!((u.0 - v.0).abs() >= W || (u.1 - v.1).abs() >= H, "{} on {}", r[a].node.id, r[b].node.id); } }
            for (n, r) in r.iter().enumerate() { let b = p.bands.iter().find(|b| b.0 == r.node.branch).unwrap(); assert!(p.at[n].1 >= b.1 && p.at[n].1 < b.2, "{} out of its band", r.node.id); }
        }
        assert_eq!(plan(&[]).size.1, H);
    }
    #[test]
    fn everything_can_be_walked_to() {
        let mut d = super::super::tests::sheets();
        for r in [rows(), tree().iter().map(|node| TreeRow { node, state: NodeState::Open }).collect()] {
            if r.is_empty() { continue; }
            d.tree = r;
            let mut seen = vec![d.tree[0].node.id]; let mut k = 0;
            while k < seen.len() { for dir in [(1, 0), (-1, 0), (0, 1), (0, -1)] { if let Some(n) = walk(&d, seen[k], dir) { if !seen.contains(&n) { seen.push(n); } } } k += 1; }
            let lost: Vec<_> = d.tree.iter().map(|r| r.node.id).filter(|i| !seen.contains(i)).collect();
            assert!(lost.is_empty(), "{lost:?}");
        }
    }
    #[test]
    fn what_can_be_paid_for_comes_first() {
        let mut d = super::super::tests::sheets(); d.tree = rows(); d.tree[4].state = NodeState::Payable; d.tree[0].state = NodeState::Learned;
        assert_eq!(next(&d).unwrap().node.id, "e");
        d.tree[4].state = NodeState::Learned;
        assert_eq!(next(&d).unwrap().node.id, "b");
        for r in &mut d.tree { r.state = NodeState::Learned; }
        assert!(next(&d).is_none());
    }
}
