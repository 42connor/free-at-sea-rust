//! Talk: what somebody says, what can be answered, and what comes of it: missions asked, moved on and handed in, trades, jobs and news.
use super::{Offer, Talk, Villages, errand::pays, quest::*, quests::QUESTS, words};
use crate::{event::*, ids::*, items::*, math::hash_str};

/// What an answer does.
#[derive(Clone, Debug, PartialEq)]
pub enum Act { Bye, /// Back to the beginning of the talk, without asking again.
    Menu, Take(String), Later(String), /// Hands a mission in, and hears the thanks.
    Finish(String), Drop(String), Trade, Buy(u8), Board, Read(String), News }
/// The talk going on.
#[derive(Clone, Debug, Default)]
pub struct Chat { pub person: u32, acts: Vec<Act>, turn: u32 }
#[cfg(test)]
impl Chat { pub fn at(person: u32, turn: u32) -> Self { Self { person, acts: vec![], turn } } }
type Answers = Vec<(String, String, Act)>;
fn a(label: &str, note: impl Into<String>, act: Act) -> (String, String, Act) { (label.into(), note.into(), act) }

/// Each kind's trades to a stranger: what they take, what they give, a word on it, and how well they must know you first.
type Deal = (&'static [(Item, u16)], &'static [(Item, u16)], &'static str, u8);
fn deals(k: VillageKind) -> &'static [Deal] {
    use Item::*;
    match k {
        VillageKind::Fishing => &[(&[(Kelp, 4)], &[(Fish, 3)], "Smoked this morning", 0), (&[(Wood, 3)], &[(Fish, 4)], "The smokehouse eats wood", 0), (&[(Shell, 6)], &[(Fish, 4)], "Shell for lures", 0), (&[(Fish, 10)], &[(Pearl, 1)], "It was in a cod. Do not ask", 2)],
        VillageKind::Post => &[(&[(Fish, 4)], &[(Scrap, 3)], "Fresh for iron", 0), (&[(Kelp, 8)], &[(Scrap, 3)], "Twine always sells", 0), (&[(Scrap, 3)], &[(Wood, 5)], "Planks, mostly straight", 0), (&[(Pearl, 1)], &[(Scrap, 10)], "I pay over the odds for pearls", 0), (&[(Pearl, 2)], &[(Gem, 1), (Wood, 6)], "From under the counter", 2)],
        VillageKind::Boatyard => &[(&[(Scrap, 3)], &[(Wood, 6)], "Offcuts, and good ones", 0), (&[(Kelp, 6)], &[(Wood, 4)], "Kelp for caulking", 0), (&[(Shell, 8)], &[(Wood, 5)], "Burnt shell seals a seam", 0), (&[(Wood, 10)], &[(Ore, 6)], "Old ballast. It is ore, if you look", 2)],
        VillageKind::Salt => &[(&[(Stone, 4)], &[(Fish, 5)], "Salt fish. It keeps for ever", 0), (&[(Wood, 4)], &[(Stone, 5)], "Wood for the boiler", 0), (&[(Kelp, 5)], &[(Stone, 3)], "Kelp for sacking", 0), (&[(Fish, 10)], &[(Scrap, 8)], "A barrel's worth, for the old pans", 2)],
        VillageKind::Pearl => &[(&[(Fish, 4)], &[(Shell, 10)], "Soup is made of fish", 0), (&[(Kelp, 6)], &[(Shell, 8)], "Kelp for the down lines", 0), (&[(Scrap, 8)], &[(Pearl, 1), (Shell, 2)], "Iron for weights", 0), (&[(Fruit, 12)], &[(Pearl, 1), (Shell, 4)], "Nobody here has seen a tree since spring", 2)],
        VillageKind::Light => &[(&[(Fish, 4)], &[(Scrap, 3)], "Oil for the lamp", 0), (&[(Wood, 6)], &[(Scrap, 5)], "For the stairs", 0), (&[(Ore, 2)], &[(Scrap, 3)], "Ore for a new burner", 0), (&[(Scrap, 8)], &[(Pearl, 1)], "A captain left it, for a light on a bad night", 2)],
        VillageKind::Station => &[(&[(Shell, 8)], &[(Fruit, 5)], "Samples, for stores", 0), (&[(Kelp, 6)], &[(Seed, 8)], "We have more seed than soil", 0), (&[(Fish, 5)], &[(Ore, 3)], "Cores we have finished with", 0), (&[(Pearl, 2)], &[(Gem, 1), (Scrap, 5)], "It is only a sample to us", 2)],
    }
}
pub(super) fn offers(k: VillageKind, level: u8) -> Vec<Offer> {
    deals(k).iter().filter(|d| d.3 <= level).map(|&(give, get, note, _)| {
        // A friend is given more; where it is a single pearl that is given, he is asked for less.
        let l = level as u16; let few = get.iter().all(|g| g.1 < 3);
        let give = give.iter().map(|&(i, n)| (i, if few || get[0].1 == 1 { (n - n * l / 10).max(1) } else { n })).collect();
        let get = get.iter().map(|&(i, n)| (i, if n > 1 { n + (n * l).div_ceil(8) } else { n })).collect();
        Offer { give, get, note: note.into() }
    }).collect()
}

impl Villages {
    pub fn offers(&self, village: u32) -> Vec<Offer> { self.list.iter().find(|v| v.id == village).map_or(vec![], |v| offers(v.kind, self.friendship(village))) }
    pub fn talk(&mut self, person: u32, bag: &Stock) -> Option<Talk> {
        let n = self.people.iter().position(|p| p.id == person)?; if self.minds.get(n)?.inside { return None; }
        self.sync(); let day = self.day(); let village = self.people[n].village; let trade = self.people[n].trade;
        let (times, last) = self.met.iter().find(|m| m.0 == person).map_or((0, 0), |m| (m.1, m.2));
        if last != day { self.warm(village, 1); }
        match self.met.iter_mut().find(|m| m.0 == person) { Some(m) => { m.1 = m.1.saturating_add(1); m.2 = day; } None => self.met.push((person, 1, day)) }
        self.chat = Some(Chat { person, acts: vec![], turn: times as u32 + (hash_str(&self.people[n].name) % 7) as u32 });
        let v = self.list.iter().position(|v| v.id == village)?;
        // Word brought from somebody else comes first.
        if let Some(id) = self.spoken(v, trade) { if let Some(q) = self.quest(&id) { if q.auto { return self.say(q.reply.into(), vec![a("I will tell them", pays(&q), Act::Finish(id))]); } return self.say(q.reply.into(), vec![a("Good", "", Act::Menu)]); } }
        // Somebody who was spoken to and left before the thanks: they are still owed them.
        if let Some(q) = self.held.iter().filter_map(|h| h.quest.as_ref()).find(|q| q.auto && q.steps.iter().any(|s| matches!(s.want, Want::Speak(k, t) if k == self.list[v].kind && t == trade)) && self.ready(&q.id, bag)).cloned() && self.sites[v].story { return self.say(q.reply.into(), vec![a("I will tell them", pays(&q), Act::Finish(q.id.to_string()))]); }
        // A job done for the village is taken in by anybody in it.
        if let Some(q) = self.job_in_hand(village).filter(|q| self.ready(&q.id, bag)) { return self.in_hand(&q, bag); }
        if let Some(q) = self.theirs(v, trade, true) { return self.in_hand(&q, bag); }
        if times > 0 && self.storm <= 0.0 && let Some(q) = self.theirs(v, trade, false) && !self.later.iter().any(|l| *l == q.id) { return self.ask(&q); }
        let says = self.small_talk(n, v, times, last == day); self.menu(says, n, v)
    }
    /// Somebody's own mission: the one in hand, or the next they would ask.
    fn theirs(&self, v: usize, trade: &str, held: bool) -> Option<Quest> {
        if !self.sites.get(v)?.story { return None; } let kind = self.list[v].kind;
        QUESTS.iter().find(|q| q.giver == Giver::Trade(kind, trade_of(trade)) && if held { self.has(&q.id) } else { self.open(q) }).cloned()
    }
    fn say(&mut self, says: String, answers: Answers) -> Option<Talk> {
        let c = self.chat.as_mut()?; let p = self.people.iter().find(|p| p.id == c.person)?; let v = self.list.iter().find(|v| v.id == p.village)?;
        c.acts = answers.iter().map(|x| x.2.clone()).collect();
        Some(Talk { who: p.name.clone(), trade: format!("{} · {}", p.trade, v.name), look: p.look, says, answers: answers.into_iter().map(|x| (x.0, x.1)).collect() })
    }
    fn ask(&mut self, q: &Quest) -> Option<Talk> { let t = self.fill(q, &q.ask); self.say(t, vec![a("I will do it", format!("{} · {}", q.title, pays(q)), Act::Take(q.id.to_string())), a("Not now", "", Act::Later(q.id.to_string()))]) }
    /// A mission in hand, spoken of to whoever gave it.
    fn in_hand(&mut self, q: &Quest, bag: &Stock) -> Option<Talk> {
        let id = q.id.to_string(); let bill: Vec<(Item, u16)> = q.steps.iter().filter_map(|s| if let Want::Deliver(i, n) = s.want { Some((i, n)) } else { None }).collect();
        let wait = self.fill(q, &q.waiting);
        if self.ready(&q.id, bag) { return if bill.is_empty() { let t = self.fill(q, &q.thanks); self.say(t, vec![a("Good", pays(q), Act::Finish(id))]) } else { self.say(wait, vec![a("Here it is", bill_text(&bill), Act::Finish(id)), a("Not yet", "", Act::Menu)]) }; }
        let note = self.progress_note(&q.id, bag);
        self.say(wait, vec![a("I am on it", note, Act::Menu), a("I cannot do it", "Give it up. It can be taken again", Act::Drop(id))])
    }
    fn menu(&mut self, says: String, n: usize, v: usize) -> Option<Talk> {
        let mut l: Answers = vec![]; let (id, trade) = (self.list[v].id, self.people[n].trade);
        if let Some(q) = self.theirs(v, trade, false) { l.push(a("Is there something you need?", q.title.to_string(), Act::Read(q.id.to_string()))); }
        l.push(a("What will you trade?", "", Act::Trade));
        if self.job_in_hand(id).is_some() || !self.jobs_up(id).is_empty() { l.push(a("Is there any work?", "", Act::Board)); }
        l.push(a("What is the news?", "", Act::News)); l.push(a("Good day", "", Act::Bye));
        self.say(says, l)
    }
    fn jobs_up(&self, village: u32) -> Vec<Quest> { let d = self.day(); (0..JOBS).filter_map(|s| self.quest(&job_id(village, d, s))).filter(|q| self.open(q)).collect() }
    fn job_in_hand(&self, village: u32) -> Option<Quest> { self.held.iter().filter_map(|h| h.quest.as_ref()).find(|q| q.giver == Giver::Board(village)).map(|q| (**q).clone()) }
    fn board(&mut self, village: u32, bag: &Stock) -> Option<Talk> {
        if let Some(q) = self.job_in_hand(village) { return self.in_hand(&q, bag); }
        let up = self.jobs_up(village); if up.is_empty() { return self.say("The board is bare till the morning. You have seen to that.".into(), vec![a("Good", "", Act::Menu)]); }
        let mut l: Answers = up.iter().map(|q| a(&q.title, pays(q), Act::Read(q.id.to_string()))).collect(); l.push(a("Leave it", "", Act::Menu));
        self.say(match up.len() { 1 => "One notice is left up. A new one goes up each morning.", 2 => "Two notices are pinned up. New ones go up each morning.", _ => "Three notices are pinned up. New ones go up each morning." }.into(), l)
    }
    fn shop(&mut self, village: u32, bag: &Stock) -> Option<Talk> {
        let mut l: Answers = self.offers(village).iter().enumerate().take(5).map(|(n, o)| a(&format!("{} for {}", bill_text(&o.give), bill_text(&o.get)), if bag.has(&o.give) { o.note.clone() } else { format!("You have not enough: {}", o.give.iter().map(|&(i, _)| format!("{} {}", bag.get(i), i.name())).collect::<Vec<_>>().join(", ")) }, Act::Buy(n as u8))).collect();
        l.push(a("That is all", "", Act::Menu)); let warm = self.friendship(village);
        self.say(if warm >= 2 { "What will it be? You get the price we give each other." } else { "What will it be? I take things for things." }.into(), l)
    }
    /// An answer picked. Some(next thing said) or None when it is over.
    pub fn answer(&mut self, n: u8, bag: &mut Stock, events: &mut Events) -> Option<Talk> {
        // What was earned away from here is paid as soon as there is a bag to put it in.
        let owed = self.collect(); if !owed.is_empty() { for &(i, n) in &owed { bag.add(i, n); } events.push(Event::News(format!("Kept for you: {}", bill_text(&owed)), Tone::Good)); }
        let Some(act) = self.chat.as_ref().and_then(|c| c.acts.get(n as usize)).cloned() else { self.chat = None; return None; };
        let person = self.chat.as_ref()?.person; let Some(p) = self.people.iter().position(|p| p.id == person) else { self.chat = None; return None; };
        let village = self.people[p].village; let v = self.list.iter().position(|v| v.id == village)?;
        match act {
            Act::Bye => { self.chat = None; None }
            Act::Menu => self.menu("What else?".into(), p, v),
            Act::Take(id) => { let Some(q) = self.quest(&id) else { self.chat = None; return None; }; if self.take(&id, events) { events.push(Event::Sound(Cue::Page, None, 0.6)); if self.aboard == Some(person) { self.chat = None; return None; } let t = self.fill(&q, if matches!(q.giver, Giver::Board(_)) { "Then I will put your name to it." } else { &q.waiting }); self.say(t, vec![a("Good day", "", Act::Bye), a("One more thing", "", Act::Menu)]) } else { self.menu("That has been seen to.".into(), p, v) } }
            Act::Later(id) => { if !self.later.contains(&id) { self.later.push(id); } self.menu("It will keep. Most things do.".into(), p, v) }
            Act::Finish(id) => {
                let Some(q) = self.quest(&id) else { self.chat = None; return None; };
                if !self.finish(&id, Some(bag), events) { return self.menu("That is not all of it yet.".into(), p, v); }
                let handed = q.steps.iter().any(|s| matches!(s.want, Want::Deliver(..)));
                if handed { let t = self.fill(&q, &q.thanks); self.say(t, vec![a("Good day", pays(&q), Act::Bye), a("What else?", "", Act::Menu)]) } else if q.steps.iter().any(|s| matches!(s.want, Want::Speak(..))) { self.menu("Safe water to you. Was there anything else?".into(), p, v) } else { self.menu("Is there anything you want while you are here?".into(), p, v) }
            }
            Act::Drop(id) => { self.drop_mission(&id); self.menu("Then leave it. It has waited before.".into(), p, v) }
            Act::Trade => self.shop(village, bag),
            Act::Buy(k) => {
                let Some(o) = self.offers(village).get(k as usize).cloned() else { return self.shop(village, bag) };
                if pay(&o.give, bag, None) { for &(i, n) in &o.get { bag.add(i, n); } self.warm(village, 1); events.push(Event::Sound(Cue::Coin, None, 0.7)); events.push(Event::News(format!("Traded: {} for {}", bill_text(&o.give), bill_text(&o.get)), Tone::Good)); }
                else { events.push(Event::Sound(Cue::Deny, None, 0.5)); events.push(Event::News("Not enough to trade".into(), Tone::Bad)); }
                self.shop(village, bag)
            }
            Act::Board => self.board(village, bag),
            Act::Read(id) => { let Some(q) = self.quest(&id) else { return self.board(village, bag) }; if matches!(q.giver, Giver::Trade(..)) { return self.ask(&q); } let t = q.ask.to_string(); self.say(t, vec![a("Put my name to it", pays(&q), Act::Take(id)), a("Back", "", Act::Board)]) }
            Act::News => { let t = self.news(v); if let Some(c) = &mut self.chat { c.turn += 1; } self.say(t, vec![a("What else do they say?", "", Act::News), a("Thank you", "", Act::Menu)]) }
        }
    }
    /// What is said up and down the water: an old story not yet met, a sea over the horizon, or this place's own beginning.
    pub(super) fn news(&self, v: usize) -> String {
        let t = self.chat.as_ref().map_or(0, |c| c.turn) as usize + self.day() as usize; let s = &self.sites[v];
        let legends: Vec<MythId> = MythId::ALL.iter().copied().filter(|m| !self.facts.legends.contains(m)).collect();
        let seas: Vec<_> = s.near.iter().filter(|n| !self.facts.seas.contains(&n.0)).collect();
        match t % 3 {
            0 if !legends.is_empty() => words::legend(legends[(t / 3 + v) % legends.len()]).into(),
            1 if !seas.is_empty() => {
                let &&(id, way, km, rumour) = &seas[(t / 3) % seas.len()]; let sp = crate::seas::spec(id);
                let way = match way { "N" => "north", "NE" => "north-east", "E" => "east", "SE" => "south-east", "S" => "south", "SW" => "south-west", "W" => "west", _ => "north-west" };
                let end = |t: &str| if t.is_empty() { String::new() } else { format!(" {}.", t.trim_end_matches('.')) };
                if rumour { format!("There is water off to the {way} that nobody has put on a chart. They call it the {}.{}", sp.label, end(sp.found)) } else {
                    let far = match km.round() as u32 { 0 | 1 => "A kilometre".into(), n => { let n = super::errand::number(n); format!("{}{} kilometres", n[..1].to_uppercase(), &n[1..]) } };
                    let want = if sp.needs.starts_with("A ") { format!("You will want a {}", &sp.needs[2..]) } else { sp.needs.to_string() };
                    format!("{far} to the {way} and you are in the {}.{}{}", sp.label, end(sp.land), end(&want))
                }
            }
            _ => self.lore(self.list[v].id),
        }
    }
    /// What somebody says when they have nothing to ask: by the weather, the hour, how well they know you, and what you have been doing.
    pub(super) fn small_talk(&self, n: usize, v: usize, times: u16, today: bool) -> String {
        let p = &self.people[n]; let vil = &self.list[v]; let turn = self.chat.as_ref().map_or(0, |c| c.turn) as usize; let at = self.clock.map_or(0.3, |c| c.at);
        let pick = |l: &'static [&'static str]| l[turn % l.len()].to_string(); let level = self.friendship(vil.id);
        if self.storm > 0.0 { return pick(words::IN_STORM); }
        if self.clock.is_some_and(|c| c.is_dark()) { return pick(words::AT_NIGHT); }
        if times == 0 { return if level == 0 { pick(words::hello(vil.kind)) } else { pick(words::trade(p.trade)) }; }
        // One line in three is about the player, once there is something to say of them.
        if turn % 3 == 2 {
            if !self.facts.deed.is_empty() && self.age - self.facts.deed_at < 900.0 { return pick(words::deed(&self.facts.deed)); }
            if self.sites[v].story && QUESTS.iter().filter(|q| matches!(q.giver, Giver::Trade(k, _) if k == vil.kind)).all(|q| self.finished.iter().any(|f| *f == q.id)) { return words::settled(vil.kind).into(); }
            if self.facts.size >= 60 && turn % 2 == 0 { return pick(words::GROWN); }
            return pick(words::friendly(level));
        }
        if self.calm > 2.0 && turn % 2 == 1 { return pick(words::IN_WIND); }
        if !today && at < 0.1 { return pick(words::MORNING); }
        if at > 0.58 { return pick(words::AT_DUSK); }
        if turn % 3 == 1 { pick(words::trade(p.trade)) } else { pick(words::by_day(vil.kind)) }
    }
}
/// A trade's own word, as the missions are written with it.
fn trade_of(t: &str) -> &'static str { QUESTS.iter().find_map(|q| if let Giver::Trade(_, w) = q.giver && w == t { Some(w) } else { None }).unwrap_or("") }
