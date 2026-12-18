//! The chat line's commands: a line of text in, the real thing done through the game's own rules, a few lines of answer
//! out. Nothing here knows of a page. No text makes it panic. (owner: COMMANDS)
//!
//! `Game::command(line)` does a line and gives what to show; `Game::complete(line)` gives what the word being typed
//! could be; `HELP` is every command. What a command leaves switched on (flight, no harm, a spell of speed) is kept in
//! `Cheats`, in the game and its save, and applied once a step by `Game::cheat_step`.
use crate::{body::Mode, event::*, game::Game, ids::*, input::*, items::Item, kit::{self, BarSlot}, math::*, vessel, weather::Kind};
use glam::{Vec3, Vec3Swizzles, vec3};
use serde::{Deserialize, Serialize};

/// What a command answers: lines for the log, each with how it should look.
pub type Said = Vec<(String, Tone)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Effect { Speed, Jump, Breath, Glow, Haste }
impl Effect {
    pub const ALL: [Effect; 5] = [Effect::Speed, Effect::Jump, Effect::Breath, Effect::Glow, Effect::Haste];
    pub fn id(self) -> &'static str { match self { Effect::Speed => "speed", Effect::Jump => "jump", Effect::Breath => "breath", Effect::Glow => "glow", Effect::Haste => "haste" } }
    pub fn name(self) -> &'static str { match self { Effect::Speed => "Speed", Effect::Jump => "High jumps", Effect::Breath => "Deep breath", Effect::Glow => "Glow", Effect::Haste => "Quick hands" } }
}
/// What commands have switched on. Kept with the world.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Cheats {
    /// Free flight, in Creative only.
    pub fly: bool,
    /// Nothing harms.
    pub god: bool,
    /// How fast the body goes, against its own pace: 1 as it is.
    pub speed: f32,
    /// Which, seconds left, how strong (1 to 5).
    pub effects: Vec<(Effect, f32, f32)>,
    /// That commands are cheats has been said in this world.
    pub told: bool,
    /// Where they wake after the last life, if not at the raft.
    pub spawn: Option<[f32; 3]>,
    /// The page is asked to keep the world: taken by whoever can.
    #[serde(skip)] pub save: bool,
    /// What a command did that the story should hear of: handed on at the next step.
    #[serde(skip)] pub pending: Events,
    #[serde(skip)] kill: bool, #[serde(skip)] at: Option<Vec3>, #[serde(skip)] vy: f32, #[serde(skip)] woke: bool, #[serde(skip)] fitted: bool, #[serde(skip)] work: f32,
}
impl Default for Cheats { fn default() -> Self { Self { fly: false, god: false, speed: 1.0, effects: vec![], told: false, spawn: None, save: false, pending: vec![], kill: false, at: None, vy: 0.0, woke: false, fitted: false, work: 0.0 } } }
impl Cheats {
    /// How strong an effect is now, if it is on.
    pub fn strength(&self, e: Effect) -> Option<f32> { self.effects.iter().find(|x| x.0 == e && x.1 > 0.0).map(|x| if x.2.is_finite() { x.2.clamp(1.0, 5.0) } else { 1.0 }) }
    /// How far a glow lights, metres.
    pub fn glow(&self) -> Option<f32> { self.strength(Effect::Glow).map(|s| 8.0 + 4.0 * s) }
    /// The body's pace against its own.
    pub fn pace(&self) -> f32 { let s = if self.speed.is_finite() { self.speed.clamp(0.25, 8.0) } else { 1.0 }; s * self.strength(Effect::Speed).map_or(1.0, |k| 1.0 + 0.4 * k) }
    /// Whether anything is on at all.
    pub fn any(&self) -> bool { self.fly || self.god || self.pace() != 1.0 || !self.effects.is_empty() }
}

pub struct Cmd { pub name: &'static str, pub usage: &'static str, pub about: &'static str, /// Changes the world in a way play would not.
    pub cheat: bool }
const fn c(name: &'static str, usage: &'static str, about: &'static str, cheat: bool) -> Cmd { Cmd { name, usage, about, cheat } }
/// Every command, in the order /help lists them.
pub const HELP: &[Cmd] = &[
    c("help", "/help [command]", "Lists the commands, or says how one is used", false),
    c("say", "/say <words>", "Says it aloud", false),
    c("stats", "/stats", "Where you are, the day, the sea and what is about", false),
    c("seed", "/seed", "The seed this world grew from", false),
    c("save", "/save", "Keeps the world now", false),
    c("weather", "/weather clear|windy|storm|rain [seconds]", "Sets the weather, for ten minutes or as long as you say", true),
    c("rain", "/rain [seconds]", "Brings rain", true),
    c("time", "/time set dawn|day|noon|dusk|night|midnight|<0..1>, /time add <hours>", "Moves the hour", true),
    c("day", "/day <n>", "Makes it that day", true),
    c("health", "/health [n]", "Says how many lives you have, or sets them", true),
    c("heal", "/heal", "Mends you: lives, breath and warmth", true),
    c("feed", "/feed", "Fills you up", true),
    c("kill", "/kill, /kill @e [metres], /kill <species> [metres]", "Ends you (you wake at home), or clears creatures", true),
    c("spawnboss", "/spawnboss <name>, /spawnboss list", "Brings a boss out in front of you", true),
    c("give", "/give <thing> [n], /give all [n]", "Puts things in your bag, or a tool in your hand", true),
    c("clear", "/clear [thing]", "Empties the bag, or one kind out of it", true),
    c("tp", "/tp <x> <y> <z>, /tp ~ ~10 ~, /tp home|waypoint, /tp village [n], /tp sea <id>", "Puts you somewhere else", true),
    c("setspawn", "/setspawn, /setspawn clear", "You wake here after the last life (clear: at the raft again)", true),
    c("spawnpoint", "/spawnpoint", "The same as /setspawn", true),
    c("gamemode", "/gamemode creative|survival|easy|medium|hard", "Changes how the world is played", true),
    c("difficulty", "/difficulty [easy|medium|hard]", "Says or sets how hard it is", true),
    c("summon", "/summon <creature, vessel or legend> [n] [x y z]", "Brings one here", true),
    c("boat", "/boat <id>, /boat list", "Puts that vessel beside you", true),
    c("enchant", "/enchant <spell>, /enchant list", "Casts a spell on what you look at or hold", true),
    c("xp", "/xp [n]", "Says your Renown, or adds to it", true),
    c("renown", "/renown [n]", "The same as /xp", true),
    c("learn", "/learn <id>, /learn all", "Learns something from the workbench's tree", true),
    c("chapter", "/chapter <n>", "Opens that chapter of the story", true),
    c("effect", "/effect speed|jump|breath|glow|haste [seconds] [strength], /effect clear", "A spell of something, for a minute or as long as you say", true),
    c("fly", "/fly", "Free flight on and off, in Creative", true),
    c("speed", "/speed [x]", "How fast you go: 1 is as you are", true),
    c("god", "/god", "Nothing harms you, on and off", true),
    c("locate", "/locate village|wreck|chest|boss, /locate sea <id>", "Says where the nearest is, and marks it", true),
    c("dig", "/dig [metres]", "Digs out a ball of ground where you look", true),
    c("build", "/build <part> [slot]", "Puts a part in your hand", false),
    c("fire", "/fire", "Lights what you look at", true),
    c("extinguish", "/extinguish [metres]", "Puts out the fires about you", true),
];
const ALIASES: [(&str, &str); 9] = [("?", "help"), ("teleport", "tp"), ("gm", "gamemode"), ("me", "say"), ("spawn", "summon"), ("boss", "spawnboss"), ("where", "stats"), ("douse", "extinguish"), ("ignite", "fire")];
const NOT_YET: &str = "Not in this build yet";
const HOURS: [(&str, f32); 6] = [("dawn", 0.0), ("day", 0.12), ("noon", 0.3), ("dusk", 0.6), ("night", 0.72), ("midnight", 0.825)];
const WEATHERS: [&str; 4] = ["clear", "windy", "storm", "rain"];
const MODES: [&str; 5] = ["creative", "survival", "easy", "medium", "hard"];
const PLACES: [&str; 5] = ["village", "wreck", "chest", "boss", "sea"];
/// The longest line read.
const LONGEST: usize = 240;

// ── Reading words ──
fn key(s: &str) -> String { s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect() }
/// The one of `all` a word names: by any of its names in full, or by the only one that begins so.
fn pick<T: Copy>(all: &[T], word: &str, names: impl Fn(T) -> [&'static str; 3]) -> Option<T> {
    let w = key(word);
    if w.is_empty() { return None; }
    if let Some(t) = all.iter().copied().find(|&t| names(t).iter().any(|n| key(n) == w)) { return Some(t); }
    let mut m = all.iter().copied().filter(|&t| names(t).iter().any(|n| key(n).starts_with(&w)));
    let first = m.next()?;
    if m.next().is_none() { Some(first) } else { None }
}
fn num(s: &str) -> Option<f32> { let v: f32 = s.parse().ok()?; v.is_finite().then_some(v) }
fn whole(s: &str) -> Option<i64> { num(s).map(|v| v.clamp(-1e9, 1e9).round() as i64) }
/// A place along one axis: a number, or `~` and `~4` from where they are.
fn coord(s: &str, now: f32, most: f32) -> Option<f32> {
    let v = match s.strip_prefix('~') { Some("") => now, Some(r) => now + num(r)?, None => num(s)? };
    v.is_finite().then(|| v.clamp(-most, most))
}
fn span(s: f32) -> String { if s < 90.0 { format!("{s:.0} seconds") } else if s < 5400.0 { format!("{:.0} minutes", s / 60.0) } else { format!("{:.1} hours", s / 3600.0) } }
fn far(m: f32) -> String { if m < 995.0 { format!("{m:.0} m") } else { format!("{:.1} km", m / 1000.0) } }
/// How many letters apart two words are.
fn apart(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().take(24).collect(), b.chars().take(24).collect());
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut last = row[0]; row[0] = i + 1;
        for (j, y) in b.iter().enumerate() { let was = row[j + 1]; row[j + 1] = (last + (x != y) as usize).min(was + 1).min(row[j] + 1); last = was; }
    }
    row[b.len()]
}
fn nearest<'a>(word: &str, names: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let w = key(word);
    names.map(|n| (apart(&w, &key(n)), n)).filter(|x| x.0 <= 2.max(w.chars().count() / 3)).min_by_key(|x| x.0).map(|x| x.1)
}
fn cmd(name: &str) -> Option<&'static Cmd> { let n = ALIASES.iter().find(|a| a.0 == name).map_or(name, |a| a.1); HELP.iter().find(|c| c.name == n) }
fn item(word: &str) -> Option<Item> { pick(Item::ALL, word, |i| [i.id(), i.name(), i.plural()]) }
fn tool(word: &str) -> Option<Tool> { pick(Tool::ALL, word, |t| [t.id(), t.id(), t.id()]) }
fn part(word: &str) -> Option<PartId> { pick(PartId::ALL, word, |p| [p.id(), kit::spec(p).label, p.id()]) }
fn boat(word: &str) -> Option<VesselId> { pick(VesselId::ALL, word, |v| [v.id(), vessel::spec(v).name, v.id()]) }
fn legend(word: &str) -> Option<MythId> { pick(MythId::ALL, word, |m| [m.id(), crate::myth::spec(m).name, m.id()]) }
fn sea(word: &str) -> Option<SeaId> { pick(SeaId::ALL, word, |s| [s.id(), s.id(), s.id()]) }
fn title(s: Species) -> &'static str { crate::life::guide().iter().find(|g| g.species == s).map_or(s.id(), |g| g.title) }
fn species(word: &str) -> Option<Species> { pick(Species::ALL, word, |s| [s.id(), title(s), s.id()]) }
fn one(t: impl Into<String>, tone: Tone) -> Said { vec![(t.into(), tone)] }
fn bad(t: impl Into<String>) -> Said { one(t, Tone::Bad) }
fn good(t: impl Into<String>) -> Said { one(t, Tone::Good) }
fn plain(t: impl Into<String>) -> Said { one(t, Tone::Plain) }
fn usage(name: &str) -> Said { bad(cmd(name).map_or("No such command".into(), |c| format!("Like this: {}", c.usage))) }
fn on_off(word: Option<&str>, now: bool) -> bool { match word { Some("on") => true, Some("off") => false, _ => !now } }

impl Game {
    /// Does a line from the chat box. One that does not begin with `/` is only said.
    pub fn command(&mut self, line: &str) -> Said {
        let line: String = line.chars().filter(|c| !c.is_control()).take(LONGEST).collect();
        let line = line.trim();
        if line.is_empty() { return vec![]; }
        let Some(rest) = line.strip_prefix('/') else { return self.said(line) };
        let mut words = rest.split_whitespace();
        let Some(name) = words.next().map(str::to_lowercase) else { return plain("Type /help for the commands") };
        let args: Vec<&str> = words.collect();
        let Some(c) = cmd(&name) else {
            let all = HELP.iter().map(|c| c.name).chain(ALIASES.iter().map(|a| a.0));
            return bad(match nearest(&name, all) { Some(n) => format!("No such command. Did you mean /{n}?"), None => "No such command. /help lists them".into() });
        };
        let tail = rest.split_once(char::is_whitespace).map_or("", |x| x.1.trim());
        let mut out = self.run(c.name, &args, tail);
        // Said once to a world, and lightly: it is their sea.
        if c.cheat && !self.cheats.told && out.iter().any(|l| l.1 != Tone::Bad) { self.cheats.told = true; out.push(("Commands like that are cheats. It is your sea, and nobody is counting.".into(), Tone::Plain)); }
        out
    }
    /// The player's own words, as the log shows them. (With others in the world, this is what would be sent.)
    fn said(&self, words: &str) -> Said { plain(format!("You: {words}")) }

    fn run(&mut self, name: &str, a: &[&str], tail: &str) -> Said {
        let arg = |n: usize| a.get(n).copied();
        let low = |n: usize| a.get(n).map(|s| s.to_lowercase());
        let me = self.body.pos;
        match name {
            "help" => match arg(0).map(|w| w.trim_start_matches('/').to_lowercase()) {
                Some(w) => match cmd(&w) { Some(c) => vec![(c.usage.into(), Tone::Good), (c.about.into(), Tone::Plain)], None => bad("No such command. /help lists them") },
                None => { let mut v = plain("Tab completes a word. /help <command> says how one is used."); for row in HELP.chunks(9) { v.push((row.iter().map(|c| format!("/{}", c.name)).collect::<Vec<_>>().join("  "), Tone::Plain)); } v }
            },
            "say" => if tail.is_empty() { usage(name) } else { self.said(tail) },
            "seed" => plain(format!("Seed: {}", self.world.seed)),
            "save" => { self.cheats.save = true; good("Keeping this world") }
            "stats" => {
                let b = &self.body; let (deg, point) = bearing(ahead(b.yaw));
                vec![
                    (format!("At {:.0}, {:.0}, {:.0}, facing {point} ({deg:03}). {}", b.pos.x, b.pos.y, b.pos.z, crate::seas::spec(self.sea).label), Tone::Plain),
                    (format!("Day {}, {} ({:.2}). {}. {:?}", self.clock.day, self.clock.phase(), self.clock.at, self.weather.kind.name(), self.world.difficulty), Tone::Plain),
                    (format!("{} creatures, {} vessels, {} parts built, {} holes dug, {:.0} minutes played", self.life.animals.len(), self.fleet.boats.len(), self.works.size(), self.land.digs.len(), self.played / 60.0), Tone::Plain),
                ]
            }
            "weather" | "rain" => {
                let (kind, secs) = if name == "rain" { (Some("rain".to_string()), arg(0)) } else { (low(0), arg(1)) };
                let Some(k) = kind.as_deref().and_then(|w| pick(&WEATHERS, w, |n| [n, n, n])) else { return usage(name) };
                let secs = match secs { Some(s) => match num(s) { Some(v) => v.clamp(5.0, 36_000.0), None => return usage(name) }, None => 600.0 };
                let kind = match k { "clear" => Kind::Clear, "windy" => Kind::Windy, _ => Kind::Storm };
                self.weather.set(kind, secs);
                let mut v = good(format!("{}, for {}", match k { "clear" => "Clear skies", "windy" => "Wind", "rain" => "Rain", _ => "A storm" }, span(secs)));
                if self.atlas.held_weather(me.x, me.z).is_some_and(|h| h != kind) { v.push(("This sea keeps its own weather: it will not hold here".into(), Tone::Plain)); }
                v
            }
            "time" => match (low(0).as_deref(), arg(1)) {
                (None, _) => plain(format!("Day {}, {} ({:.2})", self.clock.day, self.clock.phase(), self.clock.at)),
                (Some("set"), Some(w)) => {
                    let at = pick(&HOURS, w, |h| [h.0, h.0, h.0]).map(|h| h.1).or_else(|| num(w).filter(|v| (0.0..=1.0).contains(v)));
                    let Some(at) = at else { return usage(name) };
                    self.clock.at = at.clamp(0.0, 0.999);
                    good(format!("It is {} now", self.clock.phase().to_lowercase()))
                }
                (Some("add"), Some(w)) => {
                    let Some(h) = num(w) else { return usage(name) };
                    let t = self.clock.at as f64 + h.clamp(-24_000.0, 24_000.0) as f64 / 24.0;
                    let days = t.floor();
                    self.clock.day = (self.clock.day as f64 + days).clamp(1.0, 4e9) as u32;
                    self.clock.at = ((t - days) as f32).clamp(0.0, 0.999);
                    good(format!("Day {}, {}", self.clock.day, self.clock.phase().to_lowercase()))
                }
                _ => usage(name),
            },
            "day" => match arg(0).and_then(whole) { Some(n) => { self.clock.day = n.clamp(1, 1_000_000) as u32; good(format!("Day {}", self.clock.day)) } None => usage(name) },
            "health" => match arg(0) {
                None => plain(format!("{} of {} lives", self.body.lives, self.body.fit.lives)),
                Some(w) => match whole(w) { Some(n) => { self.body.lives = n.clamp(1, self.body.fit.lives.max(1) as i64) as u8; good(format!("{} of {} lives", self.body.lives, self.body.fit.lives)) } None => usage(name) },
            },
            "heal" => { let b = &mut self.body; b.lives = b.fit.lives.max(1); b.breath = b.fit.breath; b.warmth = 1.0; b.armour = b.armour.max(b.fit.armour); b.hurt = 0.0; good("Mended") }
            "feed" => { self.body.fed = 100.0; good("Fed") }
            "kill" => match low(0).as_deref() {
                None | Some("@s" | "@p" | "@a" | "me") => { self.cheats.kill = true; plain("So be it") }
                Some(w) => {
                    let which = if matches!(w, "@e" | "all") { None } else { match species(w) { Some(s) => Some(s), None => return bad(match nearest(w, Species::ALL.iter().map(|s| s.id())) { Some(n) => format!("No such creature. Did you mean {n}?"), None => "No such creature".into() }) } };
                    let r = match arg(1) { Some(r) => match num(r) { Some(r) => r.clamp(1.0, 1e6), None => return usage(name) }, None => 1e6 };
                    match life_clear(self, which, me, r) { Some(0) => plain("None about"), Some(n) => good(format!("{n} cleared")), None => bad(NOT_YET) }
                }
            },
            "spawnboss" => {
                let names = boss_names();
                let list = || { let mut all: Vec<&str> = names.clone(); all.extend(MythId::ALL.iter().map(|m| m.id())); format!("Bosses: {}", all.join(", ")) };
                let Some(w) = arg(0).filter(|w| !w.eq_ignore_ascii_case("list")) else { return plain(list()) };
                let at = me + ahead(self.body.yaw) * 30.0;
                if let Some(&n) = names.iter().find(|n| key(n) == key(w)).or_else(|| { let mut m = names.iter().filter(|n| key(n).starts_with(&key(w))); let f = m.next()?; m.next().is_none().then_some(f) }) {
                    return match boss_spawn(self, n, at) { Ok(t) => one(t, Tone::Grand), Err(t) => bad(t) };
                }
                // The legends of the sea are bosses of a kind, and come when called too.
                if let Some(m) = legend(w) { self.myths.force(m, at); return one(format!("{} rises", crate::myth::spec(m).name), Tone::Grand); }
                bad(match nearest(w, names.iter().copied().chain(MythId::ALL.iter().map(|m| m.id()))) { Some(n) => format!("No such boss. Did you mean {n}?"), None => format!("No such boss. {}", list()) })
            }
            "give" => {
                let Some(w) = arg(0) else { return usage(name) };
                let n = match arg(1) { Some(n) => match whole(n) { Some(n) => n.clamp(1, 9999) as u16, None => return usage(name) }, None => 1 };
                if w.eq_ignore_ascii_case("all") { let n = if arg(1).is_some() { n } else { 99 }; for &i in Item::ALL { self.body.bag.add(i, n); } return good(format!("{n} of everything")); }
                if let Some(i) = item(w) { self.body.bag.add(i, n); return good(format!("+{n} {}", if n == 1 { i.name() } else { i.plural() })); }
                if let Some(t) = tool(w) {
                    if !self.progress.tools().contains(&t) { let mut ev = vec![]; if !self.progress.learn(t.id(), &mut ev) { return bad(NOT_YET); } self.cheats.pending.extend(ev); }
                    self.body.tool = t; self.at = -1; self.body.lit = false;
                    return good(format!("The {} is in your hand", t.id()));
                }
                bad(match nearest(w, Item::ALL.iter().map(|i| i.id()).chain(Tool::ALL.iter().map(|t| t.id()))) { Some(n) => format!("No such thing. Did you mean {n}?"), None => "No such thing".into() })
            }
            "clear" => match arg(0) {
                None => { let n = self.body.bag.total(); self.body.bag = Default::default(); plain(format!("{n} things dropped")) }
                Some(w) => match item(w) { Some(i) => { let n = self.body.bag.take(i, u16::MAX); plain(format!("{n} {} dropped", if n == 1 { i.name() } else { i.plural() })) } None => bad("No such thing") },
            },
            "tp" => {
                let to = match (low(0).as_deref(), a.len()) {
                    (Some("home"), _) => self.works.home().map_or(Vec3::Y * 2.0, |s| s.root().transform_point3(vec3(0.0, 0.1, 0.0))),
                    (Some("waypoint" | "mark"), _) => match self.waypoint { Some(w) => self.stand(w[0], w[1]), None => return bad("No mark is set: put one on the chart") },
                    (Some("village"), _) => {
                        let v = match arg(1) {
                            Some(w) => whole(w).and_then(|n| self.villages.list.get((n - 1).clamp(0, 1 << 20) as usize)).or_else(|| self.villages.list.iter().find(|v| key(&v.name).starts_with(&key(w)))),
                            None => self.villages.list.iter().min_by(|x, y| x.pos.distance(me.xz()).total_cmp(&y.pos.distance(me.xz()))),
                        };
                        match v { Some(v) => { let p = v.pos; self.stand(p.x, p.y) } None => return bad(format!("No such village: there are {}", self.villages.list.len())) }
                    }
                    (Some("sea"), _) => match arg(1).and_then(sea).and_then(|s| self.atlas.middle(s)) { Some(m) => self.stand(m.x, m.y), None => return bad(format!("Seas: {}", self.atlas.seas.iter().map(|s| s.0.id()).collect::<Vec<_>>().join(", "))) },
                    (Some(_), 3) => match (coord(a[0], me.x, 3e5), coord(a[1], me.y, 5000.0), coord(a[2], me.z, 3e5)) { (Some(x), Some(y), Some(z)) => vec3(x, y, z), _ => return usage(name) },
                    (Some(_), 2) => match (coord(a[0], me.x, 3e5), coord(a[1], me.z, 3e5)) { (Some(x), Some(z)) => self.stand(x, z), _ => return usage(name) },
                    _ => return usage(name),
                };
                self.put(to);
                good(format!("At {:.0}, {:.0}, {:.0}", to.x, to.y, to.z))
            }
            "setspawn" | "spawnpoint" => match low(0).as_deref() {
                Some("clear" | "home" | "off") => { self.cheats.spawn = None; good("You wake at your raft again") }
                None => { self.cheats.spawn = Some(me.to_array()); good("You will wake here") }
                _ => usage(name),
            },
            "gamemode" | "difficulty" => {
                let Some(w) = low(0) else { return plain(format!("{:?}", self.world.difficulty)) };
                let Some(m) = pick(&MODES, &w, |n| [n, n, n]).filter(|m| name == "gamemode" || !matches!(*m, "creative" | "survival")) else { return usage(name) };
                match m {
                    "creative" => self.ask(Ask::Creative(true)),
                    "survival" => self.ask(Ask::Creative(false)),
                    _ => { self.before = None; self.world.difficulty = match m { "easy" => Difficulty::Easy, "hard" => Difficulty::Hard, _ => Difficulty::Medium }; }
                }
                // Heard at the next step, so that what the body can bear is worked out again.
                self.cheats.pending.push(Event::Sound(Cue::Click, None, 0.3));
                good(format!("{:?} now", self.world.difficulty))
            }
            "summon" => {
                let Some(w) = arg(0) else { return usage(name) };
                let (n, rest) = match arg(1).and_then(whole) { Some(n) if a.len() != 4 => (n.clamp(1, 50) as u32, 2), _ => (1, 1) };
                let at = match a.get(rest..rest + 3) { Some(p) => match (coord(p[0], me.x, 3e5), coord(p[1], me.y, 5000.0), coord(p[2], me.z, 3e5)) { (Some(x), Some(y), Some(z)) => vec3(x, y, z), _ => return usage(name) }, None if a.len() > rest => return usage(name), None => me + ahead(self.body.yaw) * 8.0 };
                if let Some(s) = species(w) {
                    let mut made = 0;
                    for k in 0..n { let off = vec3((k % 5) as f32 * 1.5 - 3.0, 0.0, (k / 5) as f32 * 1.5); match life_summon(self, s, at + if n > 1 { off } else { Vec3::ZERO }) { Some(true) => made += 1, Some(false) => {} None => return bad(NOT_YET) } }
                    return if made > 0 { good(format!("{made} {} here", title(s))) } else { bad("It will not live here") };
                }
                if let Some(v) = boat(w) { self.fleet.call(v, at); return good(format!("{} here", vessel::spec(v).name)); }
                if let Some(m) = legend(w) { self.myths.force(m, at + ahead(self.body.yaw) * 30.0); return one(format!("{} rises", crate::myth::spec(m).name), Tone::Grand); }
                if boss_names().iter().any(|b| key(b) == key(w)) { return match boss_spawn(self, w, at + ahead(self.body.yaw) * 22.0) { Ok(t) => one(t, Tone::Grand), Err(t) => bad(t) }; }
                let all = Species::ALL.iter().map(|s| s.id()).chain(VesselId::ALL.iter().map(|v| v.id())).chain(MythId::ALL.iter().map(|m| m.id()));
                bad(match nearest(w, all) { Some(n) => format!("Nothing by that name. Did you mean {n}?"), None => "Nothing by that name".into() })
            }
            "boat" => {
                let list = || format!("Vessels: {}", VesselId::ALL.iter().map(|v| v.id()).collect::<Vec<_>>().join(", "));
                let Some(w) = arg(0).filter(|w| !w.eq_ignore_ascii_case("list")) else { return plain(list()) };
                let Some(v) = boat(w) else { return bad(match nearest(w, VesselId::ALL.iter().map(|v| v.id())) { Some(n) => format!("No such vessel. Did you mean {n}?"), None => list() }) };
                let yaw = self.body.yaw; let side = vec3(-yaw.sin(), 0.0, yaw.cos());
                let n = self.fleet.call(v, me + side * (3.0 + vessel::spec(v).beam));
                if self.helm().is_some() { self.body.mode = Mode::Helm(n); }
                good(format!("{} alongside", vessel::spec(v).name))
            }
            "enchant" => {
                let spells = spell_list();
                let list = || if spells.is_empty() { NOT_YET.to_string() } else { format!("Spells: {}", spells.iter().map(|s| s.0).collect::<Vec<_>>().join(", ")) };
                let Some(w) = arg(0).filter(|w| !w.eq_ignore_ascii_case("list")) else { return plain(list()) };
                let id = spells.iter().find(|s| key(s.0) == key(w) || key(s.1) == key(w)).map_or(w, |s| s.0);
                match spell_cast(self, id) { Ok(t) => one(t, Tone::Grand), Err(t) => bad(t) }
            }
            "xp" | "renown" => match arg(0) {
                None => { let (rank, next) = self.progress.rank(); plain(match next { Some(n) => format!("{} Renown: {rank}. {n} for the next", self.progress.renown), None => format!("{} Renown: {rank}", self.progress.renown) }) }
                Some(w) => match whole(w) { Some(n) => { self.progress.renown = (self.progress.renown as i64 + n).clamp(0, 1_000_000_000) as u32; self.cheats.pending.push(Event::Sound(Cue::Coin, None, 0.5)); good(format!("{} Renown", self.progress.renown)) } None => usage(name) },
            },
            "learn" => {
                let Some(w) = arg(0) else { return usage(name) };
                let tree = crate::progress::tree(); let mut ev = vec![];
                let out = if w.eq_ignore_ascii_case("all") { let n = tree.iter().filter(|n| self.progress.learn(n.id, &mut ev)).count(); good(format!("{n} things learned")) }
                else {
                    match tree.iter().find(|n| key(n.id) == key(w) || key(n.name) == key(w)) {
                        Some(n) => if self.progress.learn(n.id, &mut ev) { good(format!("{} learned", n.name)) } else { plain(format!("{} is known already", n.name)) },
                        None => bad(match nearest(w, tree.iter().map(|n| n.id)) { Some(n) => format!("Nothing by that name. Did you mean {n}?"), None => "Nothing by that name on the tree".into() }),
                    }
                };
                self.cheats.pending.extend(ev);
                out
            }
            "chapter" => { let most = crate::progress::arc_words().len().max(1) as i64; match arg(0).and_then(whole) { Some(n) => { self.progress.chapter = (n.clamp(1, most) - 1) as u8; self.cheats.pending.push(Event::Sound(Cue::Chapter, None, 0.6)); good(format!("Chapter {}: {}", self.progress.chapter + 1, self.progress.chapter().title)) } None => usage(name) } }
            "effect" => {
                let Some(w) = low(0) else { return plain(if self.cheats.effects.is_empty() { "No effects on you".into() } else { self.cheats.effects.iter().map(|e| format!("{} for {}", e.0.name(), span(e.1))).collect::<Vec<_>>().join(". ") }) };
                if w == "clear" { self.cheats.effects.clear(); return good("Effects gone"); }
                let Some(e) = pick(&Effect::ALL, &w, |e| [e.id(), e.id(), e.id()]) else { return usage(name) };
                let secs = match arg(1) { Some(s) => match num(s) { Some(v) => v.clamp(1.0, 86_400.0), None => return usage(name) }, None => 60.0 };
                let strength = match arg(2) { Some(s) => match num(s) { Some(v) => v.clamp(1.0, 5.0), None => return usage(name) }, None => 1.0 };
                self.cheats.effects.retain(|x| x.0 != e); self.cheats.effects.push((e, secs, strength));
                good(format!("{} for {}", e.name(), span(secs)))
            }
            "fly" => {
                let on = on_off(low(0).as_deref(), self.cheats.fly);
                if on && !self.creative() { return bad("Free flight is for Creative: /gamemode creative"); }
                self.cheats.fly = on;
                good(if on { "Flying: move as you look, jump to rise, crouch to sink, run to go fast" } else { "Feet on the ground" })
            }
            "speed" => match arg(0) {
                None => plain(format!("Speed {:.2}", self.cheats.speed)),
                Some(w) => match num(w) { Some(v) => { self.cheats.speed = v.clamp(0.25, 8.0); good(format!("Speed {:.2}", self.cheats.speed)) } None => usage(name) },
            },
            "god" => { self.cheats.god = on_off(low(0).as_deref(), self.cheats.god); good(if self.cheats.god { "Nothing can harm you" } else { "You can be hurt again" }) }
            "locate" => {
                let Some(w) = low(0).and_then(|w| pick(&PLACES, &w, |n| [n, n, n])) else { return usage(name) };
                let found: Option<(String, f32, f32)> = match w {
                    "village" => self.villages.list.iter().min_by(|x, y| x.pos.distance(me.xz()).total_cmp(&y.pos.distance(me.xz()))).map(|v| (v.name.clone(), v.pos.x, v.pos.y)),
                    "sea" => match arg(1).and_then(sea).and_then(|s| Some((s, self.atlas.middle(s)?))) { Some((s, m)) => Some((crate::seas::spec(s).label.to_string(), m.x, m.y)), None => return bad(format!("Seas: {}", self.atlas.seas.iter().map(|s| s.0.id()).collect::<Vec<_>>().join(", "))) },
                    "wreck" => self.near_wreck().map(|p| ("A wreck".into(), p.x, p.z)),
                    "chest" => self.near_chest().map(|p| ("A chest".into(), p.x, p.z)),
                    _ => boss_at(self).or_else(|| self.myths.now.and_then(|m| Some((crate::myth::spec(m).name.to_string(), self.myths.limbs.first()?.pos)))).map(|(n, p)| (n, p.x, p.z)),
                };
                match found {
                    Some((what, x, z)) if x.is_finite() && z.is_finite() => { self.waypoint = Some([x, z]); let d = vec3(x - me.x, 0.0, z - me.z); let (deg, point) = bearing(d); good(format!("{what}: {} {point} ({deg:03}). Marked", far(d.length()))) }
                    _ => bad(match w { "boss" => "No boss is about", "wreck" => "No wreck within half a kilometre", "chest" => "No chest within a few hundred metres", _ => "None found" }),
                }
            }
            "dig" => {
                let r = match arg(0) { Some(w) => match num(w) { Some(v) => v.clamp(0.5, 6.0), None => return usage(name) }, None => 2.0 };
                let (eye, dir) = (self.body.eye(), self.body.look());
                let Some((t, _)) = self.land.raycast(eye, dir, 80.0) else { return bad("Look at the ground") };
                match self.land.dig(eye + dir * t, r, 2, &mut self.rng) {
                    Ok(got) => { for &(i, n) in &got { self.body.bag.add(i, n); } self.cheats.pending.push(Event::Sound(Cue::Dig, Some(eye + dir * t), 0.9)); good(if got.is_empty() { "Dug".to_string() } else { format!("Dug: {}", crate::items::bill_text(&got)) }) }
                    Err(why) => bad(why),
                }
            }
            "build" => {
                let Some(p) = arg(0).and_then(part) else { return bad(match arg(0).and_then(|w| nearest(w, PartId::ALL.iter().map(|p| p.id()))) { Some(n) => format!("No such part. Did you mean {n}?"), None => "Like this: /build <part> [slot]".into() }) };
                let slot = match arg(1) { Some(w) => match whole(w) { Some(n) if (1..=9).contains(&n) => n as u8 - 1, _ => return bad("Slots are 1 to 9") }, None => self.at.clamp(0, 8) as u8 };
                self.ask(Ask::SetBar(slot, Some(BarSlot { id: p, style: 0, paint: 0 })));
                good(format!("{} in hand, slot {}", kit::spec(p).label, slot + 1))
            }
            "fire" => {
                let (eye, dir) = (self.body.eye(), self.body.look());
                let Some(t) = self.solid().raycast(eye, dir, 60.0) else { return bad("Look at something to light") };
                if fire_light(self, eye + dir * t) { good("Alight") } else { bad("It will not take") }
            }
            "extinguish" => { let r = match arg(0) { Some(w) => match num(w) { Some(v) => v.clamp(1.0, 5000.0), None => return usage(name) }, None => 60.0 }; if fire_out(self, me, r) > 0 { good("The fires are out") } else { plain("Nothing is burning near") } }
            _ => bad(NOT_YET),
        }
    }
    /// Somewhere to stand at a place on the chart: the highest floor there, or the water.
    fn stand(&self, x: f32, z: f32) -> Vec3 {
        let top = vec3(x, 400.0, z);
        match self.solid().floor(top, 0.0, 900.0) { Some(f) if f.y > -0.5 => vec3(x, f.y + 0.1, z), _ => vec3(x, 0.2, z) }
    }
    /// Puts the body somewhere at a stroke, off whatever it held.
    fn put(&mut self, to: Vec3) {
        if !to.is_finite() { return; }
        if self.body.mode == Mode::Tow { self.life.held = None; }
        let b = &mut self.body; b.pos = to; b.vel = Vec3::ZERO; b.floor = None; b.mode = Mode::Foot;
        self.cheats.at = None; self.talk = None;
    }
    fn near_wreck(&self) -> Option<Vec3> {
        use Scatter::*;
        let c = crate::land::CHUNK; let me = self.body.pos; let (cx, cz) = ((me.x / c).floor() as i32, (me.z / c).floor() as i32);
        let mut best: Option<Vec3> = None;
        for x in -8..=8 { for z in -8..=8 { for p in self.land.scatter(cx + x, cz + z) {
            if matches!(p.kind, HulkBow | HulkMid | LinerBow | MastWreck | Barge) && best.is_none_or(|b| p.pos.distance_squared(me) < b.distance_squared(me)) { best = Some(p.pos); }
        } } }
        best
    }
    fn near_chest(&self) -> Option<Vec3> {
        let is = |k: FindKind| k == FindKind::Cache || k.id().contains("chest");
        let me = self.body.pos; let near = |a: &Vec3, b: &Vec3| a.distance_squared(me).total_cmp(&b.distance_squared(me));
        if let Some(p) = chest_near(self) { return Some(p); }
        if let Some(p) = self.finds_now().filter(|f| is(f.kind)).map(|f| f.pos).min_by(near) { return Some(p); }
        let c = crate::land::CHUNK; let (cx, cz) = ((me.x / c).floor() as i32, (me.z / c).floor() as i32);
        (-6..=6).flat_map(|x| (-6..=6).map(move |z| (cx + x, cz + z))).filter(|k| !self.finds.contains_key(k)).flat_map(|k| self.land.finds(k.0, k.1)).filter(|f| is(f.kind) && !self.taken.contains_key(&f.id)).map(|f| f.pos).min_by(near)
    }

    /// What the word being typed could be: for the first word the commands (with their slash), after it what that
    /// command takes there. In the order they should be walked through.
    pub fn complete(&self, line: &str) -> Vec<String> {
        let line: String = line.chars().take(LONGEST).collect();
        let Some(rest) = line.trim_start().strip_prefix('/') else { return vec![] };
        let mut words: Vec<&str> = rest.split_whitespace().collect();
        if rest.is_empty() || rest.ends_with(char::is_whitespace) { words.push(""); }
        let last = words.pop().unwrap_or("").to_lowercase();
        if words.is_empty() { return HELP.iter().map(|c| c.name).filter(|n| n.starts_with(&last)).map(|n| format!("/{n}")).collect(); }
        let name = words[0].to_lowercase(); let Some(c) = cmd(&name) else { return vec![] };
        let first = words.get(1).map(|w| w.to_lowercase());
        let ids = |v: Vec<&str>| v.into_iter().map(String::from).collect::<Vec<_>>();
        let seas = || self.atlas.seas.iter().map(|s| s.0.id().to_string()).collect::<Vec<_>>();
        let all: Vec<String> = match (c.name, words.len(), first.as_deref()) {
            ("help", 1, _) => ids(HELP.iter().map(|c| c.name).collect()),
            ("weather", 1, _) => ids(WEATHERS.to_vec()),
            ("time", 1, _) => ids(vec!["set", "add"]),
            ("time", 2, Some("set")) => ids(HOURS.iter().map(|h| h.0).collect()),
            ("kill", 1, _) => ids(std::iter::once("@e").chain(Species::ALL.iter().map(|s| s.id())).collect()),
            ("spawnboss", 1, _) => ids(std::iter::once("list").chain(boss_names()).chain(MythId::ALL.iter().map(|m| m.id())).collect()),
            ("give", 1, _) => ids(Item::ALL.iter().map(|i| i.id()).chain(Tool::ALL.iter().map(|t| t.id())).chain(std::iter::once("all")).collect()),
            ("clear", 1, _) => ids(Item::ALL.iter().map(|i| i.id()).collect()),
            ("tp", 1, _) => ids(vec!["home", "village", "sea", "waypoint", "~"]),
            ("tp", 2, Some("sea")) | ("locate", 2, Some("sea")) => seas(),
            ("tp", 2, Some("village")) => (1..=self.villages.list.len()).map(|n| n.to_string()).collect(),
            ("tp", 2 | 3, Some(w)) if w.starts_with('~') || num(w).is_some() => ids(vec!["~"]),
            ("setspawn" | "spawnpoint", 1, _) => ids(vec!["clear"]),
            ("gamemode", 1, _) => ids(MODES.to_vec()),
            ("difficulty", 1, _) => ids(MODES[2..].to_vec()),
            ("summon", 1, _) => ids(Species::ALL.iter().map(|s| s.id()).chain(VesselId::ALL.iter().map(|v| v.id())).chain(MythId::ALL.iter().map(|m| m.id())).chain(boss_names()).collect()),
            ("boat", 1, _) => ids(std::iter::once("list").chain(VesselId::ALL.iter().map(|v| v.id())).collect()),
            ("enchant", 1, _) => ids(std::iter::once("list").chain(spell_list().into_iter().map(|s| s.0)).collect()),
            ("learn", 1, _) => ids(std::iter::once("all").chain(crate::progress::tree().iter().map(|n| n.id)).collect()),
            ("effect", 1, _) => ids(Effect::ALL.iter().map(|e| e.id()).chain(std::iter::once("clear")).collect()),
            ("fly" | "god", 1, _) => ids(vec!["on", "off"]),
            ("locate", 1, _) => ids(PLACES.to_vec()),
            ("build", 1, _) => ids(PartId::ALL.iter().map(|p| p.id()).collect()),
            _ => vec![],
        };
        all.into_iter().filter(|w| w.to_lowercase().starts_with(&last)).collect()
    }

    /// Once a step, after the body has moved: what commands have switched on is applied, and what they did is handed to
    /// the story. `events` is the step's own list.
    pub(crate) fn cheat_step(&mut self, dt: f32, input: &Input, events: &mut Events) {
        if !self.cheats.pending.is_empty() { events.append(&mut self.cheats.pending); }
        // Woken at the raft by the last life's end: on to where they asked to wake.
        if std::mem::take(&mut self.cheats.woke) { if let Some(s) = self.cheats.spawn.map(Vec3::from).filter(|s| s.is_finite()) { self.body.pos = s; self.body.vel = Vec3::ZERO; self.body.floor = None; } }
        let work = std::mem::replace(&mut self.cheats.work, self.work);
        if !self.cheats.any() && !self.cheats.kill && !self.cheats.fitted { self.cheats.at = None; if self.body.lives == 0 { self.cheats.woke = true; } return; }
        let dt = if dt.is_finite() { dt.clamp(0.0, 0.25) } else { 0.0 };
        if !self.cheats.effects.is_empty() { for e in &mut self.cheats.effects { e.1 -= dt; } self.cheats.effects.retain(|e| e.1 > 0.0 && e.1.is_finite()); }
        // Pace: the body's own, as gear and learning make it, times what was asked. Put back when it is over.
        let pace = self.cheats.pace();
        if pace != 1.0 || self.cheats.fitted { let f = self.progress.fit(self.world.difficulty); self.body.fit.walk = f.walk * pace; self.body.fit.swim = f.swim * pace; self.cheats.fitted = pace != 1.0; }
        if self.cheats.strength(Effect::Breath).is_some() { self.body.breath = self.body.fit.breath; }
        // Quick hands: the work of the hand since the last step, again for each step of strength.
        if let Some(s) = self.cheats.strength(Effect::Haste) { let done = self.work - work; if done > 0.0 && done < 0.5 && self.work < 1.0 { self.work = (self.work + done * s).min(0.999); self.cheats.work = self.work; } }
        // A leap: the moment the feet leave the ground it is made a higher one.
        let vy = self.body.vel.y;
        if let Some(s) = self.cheats.strength(Effect::Jump) { if self.body.mode == Mode::Foot && self.cheats.vy < 1.0 && (4.0..6.0).contains(&vy) { self.body.vel.y = vy * (1.0 + 0.2 * s); } }
        self.cheats.vy = self.body.vel.y;
        if self.cheats.god { let b = &mut self.body; b.lives = b.lives.max(b.fit.lives).max(1); b.breath = b.fit.breath; b.warmth = 1.0; b.fed = b.fed.max(60.0); b.armour = b.armour.max(b.fit.armour); }
        // Free flight: the body goes where the eye looks, through nothing solid, and does not fall.
        if self.cheats.fly && self.creative() && matches!(self.body.mode, Mode::Foot | Mode::Swim) {
            let from = self.cheats.at.filter(|a| a.distance(self.body.pos) < 4.0).unwrap_or(self.body.pos);
            let walk = if input.walk.is_finite() { input.walk.clamp_length_max(1.0) } else { glam::Vec2::ZERO };
            let (yaw, pitch) = (if input.yaw.is_finite() { input.yaw } else { self.body.yaw }, if input.pitch.is_finite() { input.pitch.clamp(-1.55, 1.55) } else { 0.0 });
            let go = look(yaw, pitch) * walk.y + vec3(-yaw.sin(), 0.0, yaw.cos()) * walk.x + Vec3::Y * (input.up as i8 - input.down as i8) as f32;
            let to = from + go.clamp_length_max(1.0) * if input.run { 42.0 } else { 14.0 } * pace.min(4.0) * dt;
            let to = if to.is_finite() && !self.land.solid(to + Vec3::Y * 0.9) && !self.land.solid(to + Vec3::Y * 0.1) { to } else { from };
            self.body.pos = to; self.body.vel = Vec3::ZERO; self.cheats.at = Some(to);
        } else { self.cheats.at = None; }
        if std::mem::take(&mut self.cheats.kill) { self.body.lives = 0; events.push(Event::LostLife("Your own hand".into())); }
        if self.body.lives == 0 { self.cheats.woke = true; }
    }
}

// ── CONTRACT HOOKS ── One line each, where this meets what the other agents wrote. A hook that answers `None`, an
// empty list or NOT_YET is still waiting for its contract; the call that goes there is written beside it.
/// bosses (boss.rs).
fn boss_names() -> Vec<&'static str> { crate::boss::Bosses::NAMES.to_vec() }
fn boss_spawn(g: &mut Game, name: &str, at: Vec3) -> Result<String, String> { let mut ev = vec![]; let r = g.bosses.spawn(name, at, &mut ev); g.cheats.pending.extend(ev); r }
fn boss_at(g: &Game) -> Option<(String, Vec3)> { g.bosses.locate(g.body.pos) }
/// animals (life/fight.rs).
fn life_summon(g: &mut Game, s: Species, at: Vec3) -> Option<bool> { Some(g.life.summon(s, at)) }
fn life_clear(g: &mut Game, s: Option<Species>, near: Vec3, r: f32) -> Option<u32> { Some(g.life.clear(s, near, r)) }
/// spells (enchant.rs).
fn spell_list() -> Vec<(&'static str, &'static str)> { crate::enchant::SPELLS.iter().map(|s| (s.id, s.name)).collect() }
fn spell_cast(g: &mut Game, spell: &str) -> Result<String, String> { g.cast(spell) }
/// Buried chests not yet opened (enchant.rs), nearest first.
fn chest_near(g: &Game) -> Option<Vec3> { let me = g.body.pos; g.charms.chests().filter(|c| c.1 != crate::enchant::Stage::Open).map(|c| c.0.top).min_by(|a, b| a.distance_squared(me).total_cmp(&b.distance_squared(me))) }
/// fire (fire.rs): what burns nearest the place looked at; where nothing there can burn, a fire is laid as the fire key lays one.
fn fire_light(g: &mut Game, at: Vec3) -> bool {
    if !at.is_finite() { return false; }
    let mut ev = vec![]; let lit = crate::fire::ignite(g, at, 3.0, &mut ev); g.cheats.pending.extend(ev);
    if lit { return true; }
    if g.solid().wet(at) { return false; }
    g.fires.push((at, 90.0)); g.cheats.pending.push(Event::Sound(Cue::FireLit, Some(at), 0.9)); true
}
fn fire_out(g: &mut Game, at: Vec3, r: f32) -> u32 { let mut ev = vec![]; let any = crate::fire::douse(g, at, r, &mut ev); g.cheats.pending.extend(ev); let n = g.fires.len(); g.fires.retain(|f| f.0.distance(at) > r); (n - g.fires.len()) as u32 + any as u32 }

#[cfg(test)]
mod tests;
