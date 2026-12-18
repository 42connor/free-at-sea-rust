//! The logbook: the six chapters and why, what people have asked, every animal (seen, or where to look for it), the pages
//! found, and the legends.
use super::{State, kit::*, pack};
use crate::ui::{Out, dom::{esc, icon}};
use fas_core::{ids::MythId, input::Ask, life, myth, progress, view::Sheets};

#[derive(Default)]
pub struct Guide { pub tab: String, pub pick: String, pub find: String, pub only: String }
pub fn goal(g: &progress::GoalView) -> String {
    format!("<li class=\"{}\"><i class=\"dot\">{}</i><span>{}</span>{}{}</li>", if g.met { "met" } else { "" }, if g.met { icon("check") } else { String::new() }, esc(&g.label), if g.of > 1 { format!("<b class=\"num\">{} of {}</b>", g.done.min(g.of), g.of) } else { String::new() }, if g.reward.is_empty() { String::new() } else { format!("<small>{}</small>", esc(&g.reward)) })
}
fn story(d: &Sheets) -> String {
    let c = &d.chapters; let n = c.n as usize;
    let now = if c.title.is_empty() { empty("check", "The survey is sent", "Nothing out there is waiting on you. The sea is still here for as long as you want it.") } else {
        format!("<article class=\"paper today\"><header><span class=\"roman display\">{}</span><div><h3 class=\"display\">{}</h3><p>{}</p></div></header><p class=\"why\">{}</p><ul class=\"steps\">{}</ul>{}</article>", roman(n), esc(&c.title), esc(&c.goal), esc(&c.why), c.steps.iter().map(goal).collect::<String>(), if c.opens.is_empty() { String::new() } else { format!("<p class=\"opens\"><b>Opens</b> {}</p>", esc(&c.opens)) })
    };
    let road: String = d.arc.iter().enumerate().map(|(k, [t, g, _, opens])| { let k = k + 1; let shut = k <= c.closed as usize; let here = k == n && !shut; format!("<li class=\"{}\"><span class=\"roman display\">{}</span><div><b>{}</b><small>{}</small></div></li>", if shut { "shut" } else if here { "here" } else { "ahead" }, if shut { icon("check") } else { roman(k).into() }, esc(t), if shut { format!("Opened: {}", esc(&lower(opens))) } else { esc(g) }) }).collect();
    format!("<div class=\"story\">{now}<section><h3>{}The whole of it</h3><ol class=\"road\">{road}</ol></section></div>", icon("journal"))
}
fn lower(s: &str) -> String { let mut c = s.chars(); c.next().map_or(String::new(), |f| f.to_lowercase().collect::<String>() + c.as_str()) }
fn missions(d: &Sheets) -> String {
    if d.missions.is_empty() { return empty("mission", "Nobody has asked anything of you", "People out on the water in the villages have small jobs, and pay in what they have. The chart shows the villages you have found."); }
    let part = |title: &str, state: u8| { let v: Vec<_> = d.missions.iter().filter(|m| m.state == state).collect(); if v.is_empty() { return String::new(); } format!("<section><h3>{title}<span class=\"num\">{}</span></h3><ul class=\"jobs\">{}</ul></section>", v.len(), v.iter().map(|m| {
        let way = m.place.map_or(String::new(), |p| { let (x, z) = (p[0] - d.chart.me[0], p[1] - d.chart.me[1]); format!("<small>{}{} {}</small>", icon("mark"), far(x.hypot(z)), bearing(x, z)) });
        format!("<li class=\"{}\" data-k=\"job-{}\"><div><h4>{}</h4><p class=\"quiet\">Asked by {}</p><p>{}</p>{}{}</div><footer><span class=\"pay\">{}{}</span>{way}{}</footer></li>", if m.tracked && state == 1 { "on" } else { "" }, esc(&m.id), esc(&m.title), esc(&m.from), esc(&m.brief),
            if state == 1 && !m.step.is_empty() { format!("<p class=\"step\">{}{}{}</p>", icon("goal"), esc(&m.step), if m.of > 1 { format!(" <b class=\"num\">{} of {}</b>", m.done.min(m.of), m.of) } else { String::new() }) } else { String::new() },
            if state == 1 && m.of > 1 { format!("<i class=\"bar-line\" style=\"--f:{:.2}\"></i>", m.done as f32 / m.of as f32) } else { String::new() },
            if m.reward.is_empty() { String::new() } else { icon("collect") }, esc(&m.reward),
            match state { 0 => button("main", &format!("g-accept:{}", m.id), "Take it on"), 1 if m.tracked => button("", "g-track:", "Stop following"), 1 => button("main", &format!("g-track:{}", m.id), "Follow it"), _ => format!("<span class=\"made\">{}Done</span>", icon("check")) })
    }).collect::<String>()) };
    format!("<div class=\"stack\">{}{}{}</div>", part("Under way", 1), part("Asked of you", 0), part("Done", 2))
}
fn depth(d: (f32, f32)) -> String { if d.1 < 0.0 { "In the air".into() } else if d.0 <= 0.5 && d.1 <= 2.0 { "At the surface".into() } else { format!("{:.0} to {:.0} m down", d.0.max(0.0), d.1) } }
fn species(s: &State, d: &Sheets) -> String {
    let all = life::guide();
    if all.is_empty() { return empty("whale", "No creatures entered yet", "What you see is written up here."); }
    let seen = |g: &life::GuideEntry| d.species.contains(&g.species);
    let find = s.guide.find.trim().to_lowercase();
    let n = all.iter().filter(|g| seen(g)).count();
    let cards: String = all.iter().filter(|g| match s.guide.only.as_str() { "seen" => seen(g), "blank" => !seen(g), _ => true }).filter(|g| find.is_empty() || (seen(g) && g.title.to_lowercase().contains(&find)) || g.habitat.to_lowercase().contains(&find)).map(|g| {
        let id = g.species.id(); let on = s.guide.pick == id;
        if seen(g) { format!("<li class=\"seen\" data-k=\"sp-{id}\"><button type=\"button\" aria-expanded=\"{on}\" data-do=\"g-pick:{id}\" data-k=\"g-pick:{id}\"><span class=\"shot\">{}</span><b>{}</b><i>{}</i></button>{}</li>", if s.pics.contains_key(&format!("life:{id}")) { picture(&s.pics, &format!("life:{id}")) } else { icon(beast(id)) }, esc(g.title), esc(g.latin), if on { format!("<div class=\"entry\"><p>{}</p><p class=\"quiet\">{}. {}.</p></div>", esc(g.text), esc(g.habitat), depth(g.depth)) } else { String::new() }) }
        else { format!("<li class=\"blank\" data-k=\"sp-{id}\"><div><span class=\"shot\">{}</span><b>Not seen yet</b><small>{}. {}</small></div></li>", icon("eyes"), esc(g.habitat), depth(g.depth)) }
    }).collect();
    format!("<div class=\"stack\"><div class=\"tools\"><p class=\"tally\"><b class=\"num\">{n}</b> of {} entered</p><i class=\"bar-line\" style=\"--f:{:.2}\"></i>{}<label class=\"find\">{}<span class=\"sr\">Find</span><input type=\"search\" placeholder=\"Find\" value=\"{}\" data-in=\"g-find\" data-k=\"g-find\"></label></div><ul class=\"beasts\">{}</ul></div>", all.len(), n as f32 / all.len() as f32, choose("Show", "g-only", if s.guide.only.is_empty() { "all" } else { &s.guide.only }, &[("all", "All"), ("seen", "Seen"), ("blank", "Blanks")]), icon("found"), esc(&s.guide.find), if cards.is_empty() { "<li class=\"quiet\">Nothing by that name.</li>".into() } else { cards })
}
fn beast(id: &str) -> &'static str { match id { "whale" | "spermwhale" | "orca" | "beluga" | "narwhal" | "dolphin" => "whale", "shark" | "hammerhead" | "whaleshark" => "shark", "gaunt" => "night", "booby" | "gannet" | "gull" => "altitude", _ => "fish" } }
fn pages(s: &State, d: &Sheets) -> String {
    let all = progress::lore();
    if all.is_empty() { return empty("journal", "No pages yet", "What happened here was written down, and the pages are still about."); }
    let mut places: Vec<&str> = vec![];
    for p in all { if !places.contains(&p.place) { places.push(p.place); } }
    let open = all.iter().find(|p| p.id == s.guide.pick && d.pages.iter().any(|f| f == p.id)).or_else(|| all.iter().find(|p| d.pages.iter().any(|f| f == p.id)));
    let list: String = places.iter().map(|w| { let mine: Vec<_> = all.iter().filter(|p| p.place == *w).collect(); let n = mine.iter().filter(|p| d.pages.iter().any(|f| f == p.id)).count(); format!("<section data-k=\"pl-{}\"><h3>{}<span class=\"num\">{n} of {}</span></h3><ul class=\"rows\">{}</ul></section>", esc(w), esc(w), mine.len(), mine.iter().map(|p| if d.pages.iter().any(|f| f == p.id) { format!("<li><button type=\"button\" class=\"row{}\" data-do=\"g-page:{}\" data-k=\"g-page:{}\"><span class=\"row-ic\">{}</span><span class=\"row-t\"><b>{}</b></span></button></li>", if open.is_some_and(|o| o.id == p.id) { " on" } else { "" }, p.id, p.id, icon("journal"), esc(p.title)) } else { "<li class=\"gap\"><span>A page still missing</span></li>".into() }).collect::<String>()) }).collect();
    format!("<div class=\"split\"><div class=\"pane\" data-scroll data-k=\"pages\">{list}</div><aside class=\"side\" data-scroll data-k=\"side\" aria-live=\"polite\">{}</aside></div>", open.map_or_else(|| empty("journal", "No pages yet", "Look in the wreck, at the old camp and along the tide line."), |p| format!("<article class=\"paper leaf\" data-k=\"leaf-{}\"><h3 class=\"display\">{}</h3><p class=\"from\">{}</p><p>{}</p></article>", p.id, esc(p.title), esc(p.place), esc(p.text))))
}
fn legends(d: &Sheets) -> String {
    let all: String = MythId::ALL.iter().map(|&id| { let m = myth::spec(id); let got = m.relic.and_then(|r| d.relics.iter().find(|q| q.0 == r)); format!("<li class=\"{}\"><span class=\"big-ic\">{}</span><div><h3 class=\"display\">{}</h3><p>{}</p>{}{}</div></li>", if got.is_some() { "on" } else { "" }, icon("legend"), esc(if m.id == id { m.name } else { id.id() }), esc(m.hint), if m.feat.is_empty() { String::new() } else { format!("<p class=\"step\">{}{}</p>", icon("goal"), esc(m.feat)) }, match got { Some((r, _)) => { let (name, _, power) = pack::relic(*r); format!("<p class=\"power\">{}{}. {}</p>", icon("check"), esc(&name), esc(power)) } None if m.relic.is_some() => "<p class=\"quiet\">It leaves something behind, if you see it through.</p>".into(), None => String::new() }) }).collect();
    format!("<ul class=\"relics\">{all}</ul>")
}
pub fn html(s: &State, d: &Sheets) -> String {
    let t = if s.guide.tab.is_empty() { "story" } else { &s.guide.tab };
    let wait = d.missions.iter().filter(|m| m.state == 0).count();
    let body = match t { "jobs" => missions(d), "life" => species(s, d), "pages" => pages(s, d), "legends" => legends(d), _ => story(d) };
    let body = if t == "pages" { body } else { format!("<div class=\"pane wide\" data-scroll data-k=\"g-{t}\">{body}</div>") };
    format!("<div class=\"guide\">{}{body}</div>", tabs("Logbook", "g-tab", t, &[("story", "The survey", 0), ("jobs", "Asked of you", wait), ("life", "Sea life", 0), ("pages", "Pages", d.pages.len()), ("legends", "Legends", 0)]))
}
pub fn act(s: &mut State, v: &str, a: &str, out: &mut Vec<Out>) -> bool {
    match v {
        "g-tab" => { s.guide.tab = a.into(); }
        "g-pick" => s.guide.pick = if s.guide.pick == a { String::new() } else { a.into() },
        "g-page" => { s.guide.pick = a.into(); s.scroll_to = Some(format!("leaf-{a}")); }
        "g-only" => s.guide.only = if a == "all" { String::new() } else { a.into() },
        "g-find" => s.guide.find = a.into(),
        "g-accept" => out.push(Out::Ask(Ask::AcceptMission(a.into()))),
        "g-track" => out.push(Out::Ask(Ask::TrackMission((!a.is_empty()).then(|| a.into())))),
        _ => return false,
    }
    true
}
