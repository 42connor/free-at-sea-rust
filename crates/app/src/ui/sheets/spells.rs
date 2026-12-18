//! (ENCHANT) The spells: the books found and those still buried, what each spell does, costs and is cast on, the one made
//! ready for the cast key, and everything that has a spell on it, with a way to lift it again.
//!
//! Verbs: `sp-pick:<spell>` makes a spell ready (again, puts it away), `sp-lift:<n>:<spell>` asks whether to lift one,
//! `sp-lift-yes` lifts it, `sp-lift-no` lets it be. It borrows the look of the Boats sheet (a list of cards) and has no
//! styles of its own.
use super::{State, have, kit::*};
use crate::ui::{Out, dom::{esc, icon, key_name}};
use fas_core::{enchant::{Kind, MOST, SpellRow}, input::Ask, view::Sheets};

#[derive(Default)]
pub struct Spells { /// A spell about to be lifted, as `<n>:<spell>`, waiting for its yes.
    pub lift: String }

fn cost(d: &Sheets, r: &SpellRow) -> String { format!("<p class=\"prices\">{}</p>", price(&[r.spell.cost], |i| have(d, i))) }
fn card(s: &State, d: &Sheets, r: &SpellRow, key: &str) -> String {
    let sp = r.spell; let ready = d.spells.chosen == sp.id;
    let foot = if !r.known { format!("<div class=\"why-not\">{}<p>Its book is not found yet. Books lie in chests buried about these seas: dig where the shovel pulls.</p></div>", icon("lock")) }
        else if ready { format!("{}<p class=\"quiet\">Ready. {}</p>{}", cost(d, r), esc(&how(sp.kind, key)), button("", &format!("sp-pick:{}", sp.id), "Put it away")) }
        else { format!("{}{}{}", cost(d, r), button("main", &format!("sp-pick:{}", sp.id), &format!("{}Make it ready", icon("legend"))), if r.can_pay { String::new() } else { "<p class=\"quiet\">You have not what a cast of it costs yet.</p>".into() }) };
    let _ = s;
    format!("<li class=\"boat{}\" data-k=\"sp-{}\"><span class=\"shot\">{}</span><div><h3 class=\"display\">{}</h3><p>{}</p><ul class=\"does\"><li>Cast on: {}</li></ul>{foot}</div></li>", if !r.known { " locked" } else if ready { " mine" } else { "" }, sp.id, icon(if r.known { "journal" } else { "lock" }), esc(sp.name), esc(sp.does), esc(&lower(sp.on)))
}
fn lower(t: &str) -> String { let mut c = t.chars(); c.next().map_or(String::new(), |f| f.to_lowercase().collect::<String>() + c.as_str()) }
fn how(k: Kind, key: &str) -> String {
    match k { Kind::Tool => format!("Take the tool in your hand and hold {key}"), Kind::Vessel => format!("Look at the boat, or sit at her helm, and hold {key}"), Kind::Part => format!("Look at the part of your home and hold {key}"), Kind::Body => format!("Hold {key}: it is cast on yourself") }
}

pub fn html(s: &State, d: &Sheets) -> String {
    let sp = &d.spells; let key = key_name(super::menu::code(&s.set, "cast"));
    let known = sp.rows.iter().filter(|r| r.known).count();
    // What the cast key would do now, the books, the chests, and what is said of chests not yet found.
    let now = if sp.now.is_empty() { format!("No spell is ready. Make one ready below, then hold {key} out at sea to cast it.") } else { format!("{}.", sp.now.trim_end_matches('.')) };
    let clues: String = if sp.clues.is_empty() { "<p class=\"quiet\">Nobody has told you of a chest yet. Pages found lying about sometimes have a torn map in them, and people in the villages hear things. With the shovel in your hand you feel one from forty metres off.</p>".into() } else { format!("<ul class=\"does\">{}</ul>", sp.clues.iter().map(|c| format!("<li>{}{}</li>", icon("mark"), esc(c))).collect::<String>()) };
    let head = format!("<article class=\"paper slim\"><p class=\"from\">{}The cast key is {key}</p><h3 class=\"display\">{}</h3><p>{}</p><p class=\"quiet\">{} of {} found. {} dug up and opened. Every chest has a book in it while there is one you have not read.</p>{clues}</article>", icon("legend"), esc(&now), "A thing holds two enchantments. Each cast costs what the spell says, and a spell can be lifted again, though nothing comes back for it.", many(known, "book", "books"), sp.rows.len(), many(sp.opened as usize, "chest", "chests"));
    // What is enchanted, and lifting.
    let on: String = if sp.on.is_empty() { "<p class=\"quiet\">Nothing has a spell on it yet.</p>".into() } else { format!("<ul class=\"boats\">{}</ul>", sp.on.iter().map(|(n, name, list)| {
        let rows: String = list.iter().map(|(id, spell)| {
            let k = format!("{n}:{id}"); let does = sp.rows.iter().find(|r| r.spell.id == *id).map_or("", |r| r.spell.does);
            if s.spells.lift == k { format!("<li class=\"sure\"><p>Lift {} from the {}? Nothing comes back for it.</p><div class=\"acts\">{}{}</div></li>", esc(spell), esc(&lower(name)), button("main", "sp-lift-yes", "Lift it"), button("", "sp-lift-no", "Let it be")) }
            else { format!("<li><b>{}</b> {} {}</li>", esc(spell), esc(&lower(does)), button("small", &format!("sp-lift:{k}"), "Lift")) }
        }).collect();
        format!("<li class=\"boat mine\" data-k=\"on-{n}\"><span class=\"shot\">{}</span><div><h3 class=\"display\">{}</h3><p class=\"quiet\">{} of {} enchantments</p><ul class=\"does\">{rows}</ul></div></li>", icon("legend"), esc(name), list.len(), MOST)
    }).collect::<String>()) };
    // The spells, by what they go on.
    let part = |title: &str, k: Kind| { let cards: String = sp.rows.iter().filter(|r| r.spell.kind == k).map(|r| card(s, d, r, &key)).collect(); if cards.is_empty() { String::new() } else { format!("<h3 class=\"menu-h\">{title}</h3><ul class=\"boats\">{cards}</ul>") } };
    format!("<div class=\"pane wide\" data-scroll data-k=\"spells\">{head}<h3 class=\"menu-h\">Enchanted now</h3>{on}{}{}{}{}</div>", part("On a tool in your hand", Kind::Tool), part("On a boat or a craft", Kind::Vessel), part("On a part of your home", Kind::Part), part("On yourself", Kind::Body))
}

pub fn act(s: &mut State, v: &str, a: &str, out: &mut Vec<Out>) -> bool {
    match v {
        "sp-pick" => { s.spells.lift.clear(); out.push(Out::Ask(Ask::Spell(a.into()))); }
        "sp-lift" => s.spells.lift = a.into(),
        "sp-lift-no" => s.spells.lift.clear(),
        "sp-lift-yes" => { let k = std::mem::take(&mut s.spells.lift); if let Some((n, id)) = k.split_once(':').and_then(|(n, id)| Some((n.parse::<u8>().ok()?, id))) { out.push(Out::Ask(Ask::Lift(n, id.into()))); } }
        _ => return false,
    }
    true
}
