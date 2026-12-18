//! Missions in hand: taken, moved on by what happens and where the player is, paid, lost; and how they read in the journal.
use super::{Facts, Held, LINE, MissionState, MissionView, PropAt, REACH, SLIPS, THERE, Villages, plan::flat, quest::*, quests::QUESTS};
use crate::{event::*, ids::*, items::*, math::*};
use glam::{Vec2, Vec3, vec2, vec3};

/// This many known altogether is as good as so many new ones: nobody is asked for animals there are no more of.
const ENOUGH: usize = 34;
const ENOUGH_BOTTOM: usize = 18;

pub fn number(n: u32) -> String { const W: [&str; 21] = ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen", "twenty"]; W.get(n as usize).map_or(n.to_string(), |w| w.to_string()) }
/// What a mission pays, in a few words.
pub fn pays(q: &Quest) -> String { if q.items.is_empty() { "Renown".into() } else { format!("Renown · {}", bill_text(&q.items)) } }

impl Villages {
    /// A mission by its id: one that is written, or a village's job.
    pub(super) fn quest(&self, id: &str) -> Option<Quest> { QUESTS.iter().find(|q| q.id == id).cloned().or_else(|| job(id, self.seed, &self.list)) }
    pub(super) fn day(&self) -> u32 { self.clock.map_or(1, |c| c.day) }
    /// The story's village of a kind, by its place in the list.
    pub(super) fn story(&self, k: VillageKind) -> Option<usize> { self.list.iter().zip(&self.sites).position(|(v, s)| s.story && v.kind == k) }
    fn find(&self, w: Where) -> Option<usize> { match w { Where::Kind(k) => self.story(k), Where::Id(id) => self.list.iter().position(|v| v.id == id), Where::Any => None } }
    fn at_place(&self, w: Where, n: usize) -> bool { match w { Where::Any => true, _ => self.find(w) == Some(n) } }
    /// Which village somewhere is in, if it is in one.
    fn village_at(&self, p: Vec2) -> Option<usize> { self.list.iter().position(|v| { let r = v.radius + THERE; v.pos.distance_squared(p) < r * r }) }
    /// Minutes a run against the clock is given: four, or as many as the distance wants in a small boat.
    fn minutes(&self, q: &Quest) -> u32 {
        let from = match q.giver { Giver::Trade(k, _) => self.story(k), Giver::Board(v) => self.find(Where::Id(v)), Giver::Own => None };
        q.steps.iter().find_map(|s| if let Want::ReachBy(w) = s.want { let (a, b) = (self.list.get(from?)?, self.list.get(self.find(w)?)?); Some((a.pos.distance(b.pos) / 6.5 / 60.0).ceil() as u32 + 1) } else { None }).unwrap_or(4).max(4)
    }
    pub(super) fn fill(&self, q: &Quest, text: &str) -> String {
        if !text.contains('{') { return text.to_string(); }
        let n = number(self.minutes(q)); let big = n.chars().next().map_or(String::new(), |c| c.to_uppercase().collect::<String>() + &n[c.len_utf8()..]);
        text.replace("{minutes}", &n).replace("{Minutes}", &big)
    }
    pub(super) fn has(&self, id: &str) -> bool { self.held.iter().any(|h| h.id == id) }
    /// Whether a mission can be taken: not in hand, not done for good, what comes before it done, and everywhere it speaks of there to go to.
    pub(super) fn open(&self, q: &Quest) -> bool {
        if self.has(&q.id) || !q.repeat && self.finished.iter().any(|f| *f == q.id) || !q.after.is_empty() && !self.finished.iter().any(|f| f == q.after) { return false; }
        if let Some((_, day, _)) = job_parts(&q.id) && (day > self.day() || day + 1 < self.day() || self.jobs.iter().any(|j| *j == q.id)) { return false; }
        if let Giver::Trade(k, _) = q.giver && self.story(k).is_none() { return false; }
        q.steps.iter().all(|s| match s.want { Want::Reach(w) | Want::ReachBy(w) | Want::Night(w) => if w == Where::Any { !self.list.is_empty() } else { self.find(w).is_some() }, Want::Speak(k, _) => self.story(k).is_some(), Want::Fetch(n) | Want::Tow(n) => THINGS.get(n as usize).is_some_and(|t| self.story(t.near).is_some()), _ => true })
    }
    /// Keeps the journal's list and what is known of each mission in step: the page may have put one in the list itself.
    pub(super) fn sync(&mut self) {
        let mut k = 0;
        while k < self.missions.len() {
            let id = self.missions[k].id.clone();
            if self.missions[..k].iter().any(|m| m.id == id) { self.missions.remove(k); continue; }
            if !self.has(&id) { match self.quest(&id) { Some(q) if self.open(&q) => self.begin(&q), _ => { self.missions.remove(k); continue; } } }
            k += 1;
        }
        let missions = &self.missions; self.held.retain(|h| missions.iter().any(|m| m.id == h.id));
        for n in 0..self.held.len() { if self.held[n].quest.is_none() { match self.quest(&self.held[n].id) { Some(q) => { self.held[n].p.resize(q.steps.len(), 0); self.held[n].quest = Some(Box::new(q)); } None => { let id = self.held[n].id.clone(); self.missions.retain(|m| m.id != id); } } } }
        self.held.retain(|h| h.quest.is_some());
        // One is followed at a time: the last taken.
        if let Some(last) = self.missions.iter().rposition(|m| m.tracked) { for (n, m) in self.missions.iter_mut().enumerate() { m.tracked = n == last; } }
        let aboard = self.held.iter().filter_map(|h| h.quest.as_ref()).find_map(|q| if let (true, Giver::Trade(k, t)) = (q.passenger, q.giver) { self.who(k, t) } else { None });
        if aboard != self.aboard { self.aboard = aboard; for (p, m) in self.people.iter().zip(&mut self.minds) { m.away = Some(p.id) == aboard; } }
        self.lay_things();
    }
    /// Somebody of a trade in the story's village of a kind.
    pub(super) fn who(&self, k: VillageKind, trade: &str) -> Option<u32> { let s = self.sites.get(self.story(k)?)?; self.people.get(s.folk.0..s.folk.1)?.iter().find(|p| p.trade == trade).map(|p| p.id) }
    fn begin(&mut self, q: &Quest) {
        self.later.retain(|l| *l != q.id);
        let tow = q.steps.iter().find_map(|s| if let Want::Tow(n) = s.want { let at = self.sites.get(self.story(THINGS.get(n as usize)?.near)?)?.drift; Some(at.to_array()) } else { None });
        self.held.push(Held { id: q.id.to_string(), p: vec![0; q.steps.len()], at: self.age, tow, on: false, quest: Some(Box::new(q.clone())) });
    }
    /// Takes a mission on.
    pub(super) fn take(&mut self, id: &str, events: &mut Events) -> bool {
        let Some(q) = self.quest(id).filter(|q| self.open(q)) else { return false };
        for m in &mut self.missions { m.tracked = false; }
        self.begin(&q); self.missions.push(MissionState { id: id.into(), step: 0, done: 0, tracked: true });
        events.push(Event::News(format!("Mission: {}", q.title), Tone::Good)); self.sync(); true
    }
    pub(super) fn drop_mission(&mut self, id: &str) { self.held.retain(|h| h.id != id); self.missions.retain(|m| m.id != id); self.sync(); self.track_next(); }
    fn track_next(&mut self) { if !self.missions.iter().any(|m| m.tracked) && let Some(m) = self.missions.last_mut() { m.tracked = true; } }
    /// How far a step has got.
    fn got(&self, h: &Held, q: &Quest, n: usize, bag: Option<&Stock>) -> u16 {
        let p = h.p.get(n).copied().unwrap_or(0); let f: &Facts = &self.facts;
        match q.steps[n].want {
            Want::Deliver(i, _) => bag.map_or(0, |b| b.get(i)), Want::Built(id) => f.built.contains(&id) as u16, Want::Size(_) => f.size.min(u16::MAX as u32) as u16,
            Want::See(s) => f.species.contains(&s) as u16, Want::Shoal => p.max(f.species.iter().any(|&s| is_shoal(s)) as u16),
            Want::Species(of, bottom) => if f.species.iter().filter(|&&s| !bottom || is_bottom(s)).count() >= if bottom { ENOUGH_BOTTOM } else { ENOUGH } { of } else { p },
            _ => p,
        }
    }
    /// The first step not yet done, if any.
    fn next_step(&self, h: &Held, q: &Quest, bag: Option<&Stock>) -> Option<usize> { (0..q.steps.len()).find(|&n| self.got(h, q, n, bag) < q.steps[n].want.of()) }
    pub(super) fn ready(&self, id: &str, bag: &Stock) -> bool { self.held.iter().find(|h| h.id == id).and_then(|h| h.quest.as_ref().map(|q| self.next_step(h, q, Some(bag)).is_none())).unwrap_or(false) }
    /// "2 of 6 · Bring 6 kelp to the net-mender".
    pub(super) fn progress_note(&self, id: &str, bag: &Stock) -> String {
        let Some((h, q)) = self.held.iter().find(|h| h.id == id).and_then(|h| Some((h, h.quest.as_ref()?))) else { return String::new() };
        match self.next_step(h, q, Some(bag)) { None => "Done".into(), Some(n) => { let of = q.steps[n].want.of(); let l = self.fill(q, &q.steps[n].label); if of > 1 { format!("{l}: {} of {of}", self.got(h, q, n, Some(bag)).min(of)) } else { l } } }
    }
    /// Pays a mission and closes it. Without a bag at hand what it pays is kept until there is one.
    pub(super) fn finish(&mut self, id: &str, bag: Option<&mut Stock>, events: &mut Events) -> bool {
        let Some(q) = self.held.iter().find(|h| h.id == id).and_then(|h| h.quest.clone()) else { return false };
        match bag {
            Some(b) => {
                if !self.ready(id, b) { return false; }
                // Two steps may ask for the same thing: both must be there.
                let bill: Vec<(Item, u16)> = q.steps.iter().filter_map(|s| if let Want::Deliver(i, n) = s.want { Some((i, n)) } else { None }).collect();
                if !pay(&bill, b, None) { return false; }
                for &(i, n) in q.items.iter() { b.add(i, n); }
            }
            None => for &(i, n) in q.items.iter() { self.owed.add(i, n); },
        }
        self.held.retain(|h| h.id != id); self.missions.retain(|m| m.id != id); self.track_next();
        let from = match q.giver { Giver::Trade(k, _) => self.story(k).map(|n| self.list[n].id), Giver::Board(v) => Some(v), Giver::Own => None };
        if let Some(v) = from { self.warm(v, if job_parts(id).is_some() { 4 } else { 8 }); }
        if job_parts(id).is_some() { let today = self.day(); self.jobs.push(id.into()); self.jobs.retain(|j| job_parts(j).is_some_and(|p| p.1 + 2 >= today)); } else if !self.finished.iter().any(|f| f == id) { self.finished.push(id.into()); }
        self.facts.deed = "helped".into(); self.facts.deed_at = self.age;
        events.push(Event::MissionDone(id.into())); events.push(Event::Sound(Cue::Coin, None, 0.8)); events.push(Event::News(format!("Done: {} · {}", q.title, pays(&q)), Tone::Good));
        self.sync(); true
    }
    /// A word had with somebody: any mission that was waiting for it. Which one.
    pub(super) fn spoken(&mut self, village: usize, trade: &str) -> Option<String> {
        let story = self.sites.get(village)?.story; let kind = self.list.get(village)?.kind; if !story { return None; }
        let mut hit = None;
        for h in &mut self.held { let Some(q) = &h.quest else { continue }; for (n, s) in q.steps.iter().enumerate() { if matches!(s.want, Want::Speak(k, t) if k == kind && t == trade) && let Some(p) = h.p.get_mut(n) && *p == 0 { *p = 1; hit = Some(h.id.clone()); } } }
        hit
    }
    /// Something that counts has happened: `f` says how much of a step it is.
    fn note(&mut self, f: impl Fn(&Self, &Want) -> u16) {
        for k in 0..self.held.len() {
            let Some(q) = self.held[k].quest.take() else { continue };
            for (n, s) in q.steps.iter().enumerate() {
                let add = f(self, &s.want); let h = &mut self.held[k];
                if let Some(p) = h.p.get_mut(n) { *p = p.saturating_add(add).min(s.want.of()); if q.ordered && *p < s.want.of() { break; } }
            }
            self.held[k].quest = Some(q);
        }
    }
    /// What happened, as the villages hear of it.
    pub(super) fn listen(&mut self, seen: &Events) {
        for e in seen {
            let mut deed = "";
            match e {
                Event::SawSpecies(s) => if !self.facts.species.contains(s) { self.facts.species.push(*s); let s = *s; self.note(|_, w| matches!(w, Want::Species(_, b) if !b || is_bottom(s)) as u16); }
                Event::Took(Item::Fish, n, _) => { let n = *n; self.note(|_, w| match w { Want::Fish(_) => n, Want::Shoal => 1, _ => 0 }); }
                Event::ClearedTrash(n) => { let n = (*n).min(999) as u16; self.note(|_, w| if let Want::Trash(_) = w { n } else { 0 }); deed = "clean"; }
                Event::Built(p) => if !self.facts.built.contains(p) { self.facts.built.push(*p); },
                Event::SizeReached(n) => self.facts.size = self.facts.size.max(*n),
                Event::Dawn(_) => if let Some(at) = self.village_at(flat(self.player)) { self.note(|me, w| matches!(w, Want::Night(p) if me.at_place(*p, at)) as u16); let id = self.list[at].id; self.warm(id, 2); },
                Event::MythMet(m) | Event::MythDone(m) => { if !self.facts.legends.contains(m) { self.facts.legends.push(*m); } deed = "legend"; }
                Event::Depth(d) => if *d > 20.0 && *d > self.facts.depth * 1.2 { self.facts.depth = *d; deed = "deep"; },
                Event::EnteredSea(s) => { if !self.facts.seas.contains(s) { self.facts.seas.push(*s); } deed = "sea"; }
                Event::SharkTurned => deed = "shark", Event::RodeDolphin => deed = "dolphin", Event::LostLife(_) => deed = "lost", Event::Flew => deed = "flew", Event::ChapterClosed(_) => deed = "chapter",
                Event::InCave => if self.facts.deed != "cave" { deed = "cave"; },
                Event::Sound(Cue::Thunder, ..) => self.storm = 28.0,
                _ => {}
            }
            if !deed.is_empty() { self.facts.deed = deed.into(); self.facts.deed_at = self.age; }
        }
    }
    /// Now and then: villages come to, places reached, missions done wherever that is, and those the clock has beaten.
    pub(super) fn look_round(&mut self, events: &mut Events) {
        self.sync();
        if let Some(at) = self.village_at(flat(self.player)) {
            let v = &self.list[at]; let id = v.id;
            if !self.found.contains(&id) { self.found.push(id); events.push(Event::FoundVillage(id)); events.push(Event::Banner(v.name.clone(), super::kind_label(v.kind).into())); events.push(Event::Sound(Cue::Discover, None, 0.8)); }
            self.note(|me, w| matches!(w, Want::Reach(p) | Want::ReachBy(p) if me.at_place(*p, at)) as u16);
        }
        let mut late = vec![]; let mut done = vec![];
        for h in &self.held {
            let Some(q) = &h.quest else { continue };
            if q.steps.iter().enumerate().any(|(k, s)| matches!(s.want, Want::ReachBy(_)) && h.p.get(k) == Some(&0)) && self.age - h.at > self.minutes(q) as f64 * 60.0 { late.push(h.id.clone()); }
            else if q.auto && self.next_step(h, q, None).is_none() && !q.steps.iter().any(|s| matches!(s.want, Want::Speak(..))) { done.push(h.id.clone()); }
            if let Some(m) = self.missions.iter().position(|m| m.id == h.id) { let (s, d) = match self.next_step(h, q, self.bag.as_ref()) { Some(k) => (k, self.got(h, q, k, self.bag.as_ref())), None => (q.steps.len(), 0) }; self.missions[m].step = s as u8; self.missions[m].done = d; }
        }
        for id in late { if let Some(q) = self.quest(&id) { events.push(Event::News(format!("{}: too late. It can be taken again", q.title), Tone::Bad)); } self.drop_mission(&id); }
        for id in done { if let Some(q) = self.quest(&id) { let t = self.fill(&q, &q.thanks); if self.finish(&id, None, events) { events.push(Event::News(t, Tone::Plain)); } } }
    }
    /// Lost things: what lies on the bottom is picked up by going down to it; what is adrift follows the boat once she is close, home to the jetty.
    pub(super) fn haul(&mut self, dt: f32, events: &mut Events) {
        let mut moved = false;
        for k in 0..self.held.len() {
            let Some(q) = self.held[k].quest.take() else { continue };
            for (n, s) in q.steps.iter().enumerate() {
                if self.held[k].p.get(n) != Some(&0) { continue; }
                match s.want {
                    Want::Fetch(t) => if let (Some(th), Some(at)) = (THINGS.get(t as usize), THINGS.get(t as usize).and_then(|t| self.story(t.near))) && self.sites[at].dive.distance(self.player) < 2.3 {
                        self.held[k].p[n] = 1; moved = true; events.push(Event::Sound(Cue::Take, None, 0.8)); events.push(Event::News(format!("Brought up: {}", th.label.to_lowercase()), Tone::Good));
                    },
                    Want::Tow(t) => if let (Some(th), Some(at), Some(p)) = (THINGS.get(t as usize), THINGS.get(t as usize).and_then(|t| self.story(t.near)), self.held[k].tow) {
                        let mut p = Vec2::from_array(p); let to = flat(self.player) - p; let d = to.length(); let h = &mut self.held[k];
                        if !h.on { if d < REACH && self.player.y < 4.0 { h.on = true; events.push(Event::Sound(Cue::Take, None, 0.6)); events.push(Event::News(format!("A line is on {}", th.label.to_lowercase()), Tone::Good)); } }
                        else if d > SLIPS { h.on = false; events.push(Event::News("The line has slipped. Go back for her".into(), Tone::Bad)); }
                        else if d > LINE { p += to / d * ((d - LINE) * ease(dt, 0.35)); h.tow = Some(p.to_array()); moved = true; }
                        if h.on && p.distance(flat(self.list[at].jetty)) < 22.0 { h.p[n] = 1; h.on = false; moved = true; events.push(Event::Sound(Cue::Bell, None, 0.6)); events.push(Event::News(format!("{} is home", th.label), Tone::Good)); }
                    },
                    _ => {}
                }
            }
            self.held[k].quest = Some(q);
        }
        if moved { self.lay_things(); }
    }
    /// Sets what missions have put in the water among the village's props, after its own.
    fn lay_things(&mut self) {
        for (v, s) in self.list.iter_mut().zip(&self.sites) { if v.props.len() > s.base { v.props.truncate(s.base); } }
        for k in 0..self.held.len() {
            let Some(q) = &self.held[k].quest else { continue };
            for (n, s) in q.steps.iter().enumerate() {
                let (Want::Fetch(t) | Want::Tow(t)) = s.want else { continue }; if self.held[k].p.get(n) != Some(&0) { continue; }
                let Some(th) = THINGS.get(t as usize) else { continue }; let Some(at) = self.story(th.near) else { continue };
                let mut put = |kind: VillageProp, pos: Vec3, yaw: f32, scale: f32, tint: Vec3, afloat: bool| self.list[at].props.push(PropAt { kind, pos, yaw, scale: Vec3::splat(scale), tint, afloat });
                if let (true, Some([x, z])) = (th.afloat, self.held[k].tow) { let a = if self.held[k].on { let d = flat(self.player) - vec2(x, z); d.y.atan2(d.x) } else { 0.8 }; put(th.prop, vec3(x, 0.0, z), a, th.scale, Vec3::ONE, true); }
                else { let p = self.sites[at].dive; put(th.prop, p, 0.6, th.scale, vec3(1.3, 1.1, 0.5), false); put(VillageProp::Buoy, vec3(p.x, 0.0, p.z), 0.0, 0.45, vec3(1.2, 0.9, 0.3), true); }
            }
        }
    }
    /// Where a step sends you.
    fn place(&self, h: &Held, q: &Quest, n: Option<usize>) -> Option<[f32; 2]> {
        let jetty = |v: usize| self.list.get(v).map(|v| [v.jetty.x, v.jetty.z]);
        let giver = match q.giver { Giver::Trade(k, _) => self.story(k), Giver::Board(v) => self.find(Where::Id(v)), Giver::Own => None };
        let Some(n) = n else { return giver.and_then(jetty) };
        match q.steps[n].want {
            Want::Reach(w) | Want::ReachBy(w) | Want::Night(w) => { let p = flat(self.player); let v = if w == Where::Any { (0..self.list.len()).min_by(|&a, &b| self.list[a].pos.distance_squared(p).total_cmp(&self.list[b].pos.distance_squared(p))) } else { self.find(w) }; jetty(v?) }
            Want::Speak(k, _) => jetty(self.story(k)?),
            Want::Fetch(t) => { let d = self.sites.get(self.story(THINGS.get(t as usize)?.near)?)?.dive; Some([d.x, d.z]) }
            Want::Tow(t) => if h.on { jetty(self.story(THINGS.get(t as usize)?.near)?) } else { h.tow },
            _ => giver.and_then(jetty),
        }
    }
    fn from(&self, q: &Quest) -> String { match q.giver { Giver::Own => "Your notebook".into(), Giver::Trade(k, t) => format!("The {}, {}", t.to_lowercase(), self.story(k).map_or(super::kind_label(k), |v| self.list[v].name.as_str())), Giver::Board(v) => self.find(Where::Id(v)).map_or(String::new(), |v| format!("The board at {}", self.list[v].name)) } }
    /// Every mission in hand (the followed one first), then those that could be taken up, then those done.
    pub fn missions(&self) -> Vec<MissionView> {
        let mut out = vec![];
        for m in &self.missions {
            let Some((h, q)) = self.held.iter().find(|h| h.id == m.id).and_then(|h| Some((h, h.quest.as_ref()?))) else { continue };
            let n = self.next_step(h, q, self.bag.as_ref());
            let (mut step, mut done, mut of) = match n {
                Some(n) => (self.fill(q, &q.steps[n].label), self.got(h, q, n, self.bag.as_ref()), q.steps[n].want.of()),
                None => (match q.giver { Giver::Own => "Done".into(), Giver::Trade(_, t) => format!("Go back to the {}", t.to_lowercase()), Giver::Board(v) => format!("Hand it in at {}", self.find(Where::Id(v)).map_or("", |v| &self.list[v].name)) }, 1, 1),
            };
            // What is in the bag is only known once somebody has said (`watch`).
            if let (Some(n), None) = (n, &self.bag) && matches!(q.steps[n].want, Want::Deliver(..)) { done = 0; of = 1; }
            if let Some(n) = n && matches!(q.steps[n].want, Want::ReachBy(_)) { let left = (self.minutes(q) as f64 * 60.0 - (self.age - h.at)).max(0.0) as u32; step = format!("{step} · {}:{:02}", left / 60, left % 60); }
            out.push(MissionView { id: m.id.clone(), title: q.title.to_string(), from: self.from(q), brief: self.fill(q, &q.ask), step, done: done.min(of), of, reward: pays(q), place: self.place(h, q, n), tracked: m.tracked, state: 1 });
        }
        out.sort_by_key(|m| !m.tracked);
        let blank = Held::default();
        let offered = |q: &Quest| MissionView { id: q.id.to_string(), title: q.title.to_string(), from: self.from(q), brief: self.fill(q, &q.ask), step: q.steps.first().map_or(String::new(), |s| self.fill(q, &s.label)), done: 0, of: q.steps.first().map_or(1, |s| s.want.of()), reward: pays(q), place: self.place(&blank, q, Some(0)), tracked: false, state: 0 };
        for q in QUESTS.iter().filter(|q| q.giver == Giver::Own && self.open(q)).take(2) { out.push(offered(q)); }
        for q in self.later.iter().filter_map(|id| self.quest(id)).filter(|q| self.open(q)) { out.push(offered(&q)); }
        for q in QUESTS.iter().filter(|q| self.finished.iter().any(|f| *f == q.id) && !self.has(&q.id) && !(q.repeat && self.open(q))) { out.push(MissionView { id: q.id.to_string(), title: q.title.to_string(), from: self.from(q), brief: self.fill(q, &q.thanks), step: "Done".into(), done: 1, of: 1, reward: pays(q), place: None, tracked: false, state: 2 }); }
        out
    }
}
/// The Renown a mission was worth in the original, for whoever pays it.
pub fn renown_of(id: &str) -> u32 { if job_parts(id).is_some() { return 5; } QUESTS.iter().find(|q| q.id == id).map_or(0, |q| q.renown as u32) }
