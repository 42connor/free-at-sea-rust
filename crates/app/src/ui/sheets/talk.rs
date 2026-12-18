//! Somebody talking, and the cards that are read: over whatever else is open.
use crate::ui::dom::{esc, icon};
use super::pack;
use fas_core::{input::Ask, items::bill_text, progress::Card, village::{Look, Talk}, view::{Over, Sheets}};

const SKIN: [&str; 8] = ["#f7c7a3", "#f2ad80", "#db9166", "#c78c5c", "#ad6e4a", "#855436", "#613d26", "#452b1c"];
const HAIR: [&str; 7] = ["#1b1614", "#3a271b", "#55391f", "#7d3418", "#bd5c21", "#e0b86b", "#a3a39c"];
/// A head and shoulders, drawn plainly from how they look.
pub fn face(l: &Look) -> String {
    let skin = SKIN[l.skin as usize % SKIN.len()]; let hair = HAIR[l.hair_tint as usize % HAIR.len()];
    let [r, g, b] = l.jacket;
    let cap = if l.hair == 7 { format!("rgb({r} {g} {b})") } else { hair.into() };
    // What hangs behind the head, and what sits on it.
    let (behind, on) = match l.hair {
        2 => ("<circle cx=\"50\" cy=\"15\" r=\"9\"/>", "M27 46Q25 20 50 20T73 46Q66 33 50 32T27 46Z"),
        3 => ("<path d=\"M24 46Q22 20 50 19T76 46V74Q68 80 62 74H38Q32 80 24 74Z\"/>", "M27 47Q26 21 50 21T73 47Q70 36 58 31Q44 42 27 47Z"),
        4 => ("<path d=\"M66 40Q80 52 73 66T74 88L67 89Q64 74 66 64T60 46Z\"/>", "M27 46Q25 20 50 20T73 46Q64 35 46 31Q36 38 27 46Z"),
        5 => ("<g><circle cx=\"29\" cy=\"38\" r=\"9\"/><circle cx=\"71\" cy=\"38\" r=\"9\"/><circle cx=\"28\" cy=\"50\" r=\"6\"/><circle cx=\"72\" cy=\"50\" r=\"6\"/></g>", "M27 44Q22 30 33 25Q38 15 50 18Q62 15 67 25Q78 30 73 44Q68 34 60 35T42 34T27 44Z"),
        6 => ("", ""),
        7 => ("", "M26 41Q25 18 50 18T74 41Q50 34 26 41ZM26 41Q50 33 74 41L80 45Q50 38 25 45Z"),
        1 => ("", "M28 42Q28 22 50 22T72 42Q69 33 50 31T28 42Z"),
        _ => ("", "M27 46Q23 20 50 19T73 46Q71 37 66 33Q48 37 38 29Q30 36 27 46Z"),
    };
    let under = if l.hair == 7 && l.female { format!("<path fill=\"{hair}\" d=\"M28 42V66Q32 70 36 66V42ZM72 42V66Q68 70 64 66V42Z\"/>") } else { String::new() };
    format!("<svg class=\"face\" viewBox=\"0 0 100 100\" aria-hidden=\"true\"><g fill=\"{hair}\">{behind}</g><path fill=\"rgb({r} {g} {b})\" d=\"M10 104Q12 80 36 76H64Q88 80 90 104Z\"/><path fill=\"{skin}\" d=\"M42 64H58V78Q50 86 42 78Z\"/><path opacity=\".18\" d=\"M42 70Q50 77 58 70V74Q50 81 42 74Z\"/>{under}<path fill=\"{skin}\" d=\"M28 44Q28 24 50 24T72 44V52Q70 72 50 74Q30 72 28 52Z\"/>{}<path fill=\"{cap}\" d=\"{on}\"/><g class=\"eyes\"><circle cx=\"41\" cy=\"49\" r=\"2.6\"/><circle cx=\"59\" cy=\"49\" r=\"2.6\"/></g><path class=\"pen\" d=\"M36 43Q41 40 45 43M55 43Q59 40 64 43M50 50L48 57H51M43 63Q50 68 57 63\"/></svg>", if l.beard { format!("<path fill=\"{hair}\" d=\"M28 50Q32 60 41 59Q50 56 59 59Q68 60 72 50Q73 78 50 79T28 50ZM43 63Q50 67 57 63Q50 61 43 63Z\" fill-rule=\"evenodd\"/>") } else { String::new() })
}
/// Words that appear letter by letter, by the page's own animation: nothing runs for it, and a press has them all.
pub fn typed(text: &str, done: bool) -> String {
    let all = esc(text);
    if done { return format!("<p class=\"says done\">{all}</p>"); }
    let (mut n, mut o) = (0.0, String::new());
    for w in text.split_inclusive(' ') {
        o.push_str("<span>");
        for c in w.chars() { o += &format!("<i style=\"--n:{n:.0}\">{}</i>", esc(&c.to_string())); n += match c { '.' | '?' | '!' => 9.0, ',' | ';' | ':' => 5.0, _ => 1.0 }; }
        o.push_str("</span>");
    }
    format!("<p class=\"says\"><span class=\"sr\">{all}</span><span aria-hidden=\"true\">{o}</span></p>")
}
fn answers(v: &[(String, String)]) -> String {
    v.iter().enumerate().map(|(n, (say, note))| format!("<li><button type=\"button\" class=\"answer\" data-do=\"answer:{n}\" data-k=\"answer:{n}\"{}><span class=\"key\">{}</span><span><b>{}</b>{}</span></button></li>", if n == 0 { " data-first" } else { "" }, n + 1, esc(say), if note.is_empty() { String::new() } else { format!("<small>{}</small>", esc(note)) })).collect()
}
/// What can be traded here and now, unless the answers are those very trades.
fn trades(t: &Talk, d: Option<&Sheets>) -> String {
    let Some(d) = d.filter(|d| d.village.is_some() && !d.offers.is_empty()) else { return String::new() };
    if d.offers.iter().any(|o| { let said = format!("{} for {}", bill_text(&o.give), bill_text(&o.get)); t.answers.iter().any(|a| a.0 == said) }) { return String::new(); }
    format!("<section class=\"wares\" aria-label=\"To trade here\"><h3>{}To trade here<small>From your bag</small></h3><div data-scroll data-k=\"wares\">{}</div></section>", icon("trade"), pack::offers(d))
}
fn talk(t: &Talk, done: bool, d: Option<&Sheets>) -> String {
    let rows = if t.answers.is_empty() { "<li><button type=\"button\" class=\"answer\" data-do=\"hush\" data-k=\"hush\" data-first><span class=\"key\">Esc</span><span><b>Leave it there</b></span></button></li>".into() } else { answers(&t.answers) };
    format!("<section class=\"talk\" role=\"dialog\" aria-modal=\"true\" aria-labelledby=\"ov-title\" data-k=\"talk:{}\"><span class=\"portrait\">{}</span><div class=\"paper said\" data-do=\"all\"><h2 id=\"ov-title\" class=\"display\">{}</h2><p class=\"from\">{}</p>{}</div><ul class=\"answers\">{rows}</ul>{}<button type=\"button\" class=\"sh-x\" data-do=\"hush\" data-k=\"x\" aria-label=\"Leave\">{}</button></section>", esc(&t.who), face(&t.look), esc(&t.who), esc(&t.trade), typed(&t.says, done), trades(t, d), icon("cross"))
}
fn card(c: &Card) -> String {
    format!("<section class=\"card paper\" role=\"dialog\" aria-modal=\"true\" aria-labelledby=\"ov-title\" data-k=\"card:{}\"><div class=\"card-in\" data-scroll data-k=\"card\"><p class=\"from\">{}</p><h2 id=\"ov-title\" class=\"display\">{}</h2><p class=\"text\">{}</p>{}</div><ul class=\"answers{}\">{}</ul></section>", esc(&c.title), esc(&c.kicker), esc(&c.title), esc(&c.text), if c.recap.is_empty() { String::new() } else { format!("<ul class=\"recap\">{}</ul>", c.recap.iter().map(|r| format!("<li>{}{}</li>", icon("check"), esc(r))).collect::<String>()) }, if c.answers.len() > 1 { " many" } else { "" }, if c.answers.is_empty() { "<li><button type=\"button\" class=\"answer\" data-do=\"hush\" data-k=\"hush\" data-first><span><b>Go on</b></span></button></li>".into() } else { answers(&c.answers) })
}
pub fn html(o: &Over, done: bool, d: Option<&Sheets>) -> String { match o { Over::Talk(t) => talk(t, done, d), Over::Card(c) => card(c) } }
/// Answer `n`, if there is one.
pub fn answer(o: &Over, n: usize) -> Option<Ask> { let of = match o { Over::Talk(t) => t.answers.len(), Over::Card(c) => c.answers.len() }; (n < of).then_some(Ask::Answer(n as u8)) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_face_is_whole() { for hair in 0..9 { for beard in [false, true] { let f = face(&Look { female: hair % 2 == 0, skin: 200, hair, hair_tint: 99, jacket: [1, 2, 3], trousers: 0, beard }); assert!(f.starts_with("<svg") && f.ends_with("</svg>") && !f.contains("NaN")); } } }
    #[test]
    fn words_are_safe_and_whole() { let t = typed("Hold <fast>, now.", false); assert!(t.contains("Hold &lt;fast&gt;, now.") && !t.contains("<fast>")); assert!(typed("a", true).contains("done")); }
    #[test]
    fn only_answers_there_are() { let c = Over::Card(Card { kicker: String::new(), title: "T".into(), text: String::new(), recap: vec![], answers: vec![("Yes".into(), String::new())] }); assert!(matches!(answer(&c, 0), Some(Ask::Answer(0)))); assert!(answer(&c, 1).is_none()); }
}
