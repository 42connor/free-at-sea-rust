//! How the next thing is done: the line says what and why (`Progress::line`), this says how, with the keys, what it
//! takes, where it is, and something more exact when it has stood for two minutes. Also: how every tool and every node
//! is come by, for the sheets that list them. (owner: UX)
//!
//! A key is written `{id}`, an id of the player's bindings (`{use}`, `{bench}`); `keyed` puts the key in. Three are not
//! bindings and are for the interface to name: `{boats}`, `{keys}` and `{goals}`.
use super::{arc::HOW, *};
pub use super::arc::Seek;

/// How the next thing is done.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Coach {
    pub how: String,
    /// Gentler and more exact: shown once `Progress::stuck` says so.
    pub hint: String,
    /// What it takes: the thing, how many, how many there are (bag and raft together).
    pub need: Vec<(Item, u16, u16)>,
    pub seek: Seek,
    /// The sheet it is done on ("bench", "pack", "chart", "parts", "boats"), or "".
    pub sheet: &'static str,
}
/// Seconds on one thing before the hint is given.
pub const STUCK: f32 = 120.0;
/// How long one thing has been the thing to do. Never saved.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Lingered { tag: (u8, usize), pub secs: f32, wait: f32 }

/// Puts keys into words: every `{id}` becomes what `key` says of it. An id nobody knows is left out, with its braces.
pub fn keyed(text: &str, key: impl Fn(&str) -> String) -> String {
    let mut out = String::with_capacity(text.len() + 8); let mut rest = text;
    while let Some(a) = rest.find('{') {
        out.push_str(&rest[..a]);
        match rest[a..].find('}') { Some(b) => { out.push_str(&key(&rest[a + 1..a + b])); rest = &rest[a + b + 1..]; } None => { rest = &rest[a..]; break; } }
    }
    out.push_str(rest); out
}
/// The ids of the keys a text names, in order.
pub fn keys_in(text: &str) -> Vec<&str> { let mut v = vec![]; let mut rest = text; while let Some(a) = rest.find('{') { match rest[a..].find('}') { Some(b) => { v.push(&rest[a + 1..a + b]); rest = &rest[a + b + 1..]; } None => break } } v }

/// Where a thing is found and how it is taken, and the more exact word.
fn found(i: Item) -> (&'static str, &'static str, &'static str) {
    match i {
        Item::Wood => ("Driftwood floats round your raft and lies on the tide line. Swim to a plank, look at it and press {use}", "More drifts in all the time, and a crate often holds some. The mark on the compass is the nearest", "Driftwood"),
        Item::Scrap => ("Scrap is plate and drums adrift near your raft, and whatever lies about a wreck. Look at a piece and hold the mouse button to prise it off", "Drums give two. Crates may hold some. The mark on the compass is the nearest", "Scrap"),
        Item::Stone => ("Stone lies loose on the beach, by day. Walk the tide line, look at one and press {use}", "Your skiff is the quick way to the island: board her with {use}. Be off the land by dusk", "Stone"),
        Item::Shell => ("Shells lie on the sand where the water is shallow, off the beach. Swim in toward the island, look down, and take them with {use}", "Hold {down} to go under and {up} to come up. Oysters on the reef shelf give a shell each as well", "Shells"),
        Item::Kelp => ("Kelp grows up from the seabed in green beds. Dive with {down}, look at a stalk and hold the mouse button to cut it", "With the knife it cuts in a third of the time, and one more comes up. Come up for breath between stalks", "Kelp"),
        Item::Ore => ("Ore lies in dark nodules on the deep floor, past the reef shelf. Dive to one and hold the mouse button to work it loose", "It is a long way down: the air bottle, or the mini-sub, is what gets you there and back", "Ore"),
        Item::Pearl => ("Pearls are in the oysters on the reef shelf, 10 to 25 m down. Dive to one and hold the mouse button to pry it open", "Not every oyster has one, but each empty one makes the next more likely", "Oysters"),
        Item::Gem => ("Aquamarine is drilled out of the ore rock, between 24 m and 50 m under the ground, and out of cave walls", "Take the rock drill in hand with {tool} and hold the mouse button on the rock", ""),
        Item::Fish => ("Take the net or the spear in hand with {tool}, swim into a shoal and hold the mouse button", "Shoals show as a flicker of silver under the surface, often near the reef. The spear hardly waits between fish", ""),
        Item::Fruit => ("Fruit hangs on the trees behind the beach, by day. Go ashore, look at one and press {use}", "Your skiff is the quick way there: board her with {use}. Be off the land by dusk", "Fruit trees"),
        Item::Seed => ("Seeds come out of fruit, about one in two. Pick fruit ashore with {use}, by day", "The trees stand behind the beach. Be off the land by dusk", "Fruit trees"),
        // What is made of those, and what is hunted or mined with the newer tools: the thing's own note says where.
        _ => (i.note(), "Look it up in the bag, {pack}, or at the workbench, {bench}: each says what it is made of", ""),
    }
}
/// What a lesson of the first day says of how.
fn lesson(line: &str) -> (&'static str, &'static str, Seek) {
    if line.contains("skiff") { ("Your skiff lies beside the raft. Look at her and press {use} to board. {ahead} and {back} are the throttle, {left} and {right} turn her, and {use} steps off", "She is the small boat moored at the raft's edge. Swim up to her if you cannot reach from the deck", Seek::Home) }
    else if line.contains("deck") { ("Press 1 to take the deck from the bar at the foot of the screen. Aim at the edge of your raft until the outline turns green, and click. {empty} puts it away", "A red outline says why it will not go there. A deck takes driftwood: what it costs is shown over the bar", Seek::Home) }
    else if line.contains("side") { ("Walk off the edge of the raft with {ahead}. In the water, swim to a plank, look at it and press {use}", "The mouse looks about. The dot in the middle of the screen is your hand", Seek::Find(Item::Wood, "Driftwood")) }
    else { ("Swim round the raft and take what floats: look at it and press {use}. When the bag fills, stand on the raft and press {stow}", "The dial at the top left is the day. When the dot reaches the orange, go to your bunk", Seek::Find(Item::Wood, "Driftwood")) }
}

/// The name of a tool in the hand, and what it is for. A tool with no node of its own in the tree says so itself.
pub fn tool_about(t: Tool) -> (&'static str, &'static str) {
    match (t, node(t.id())) {
        (Tool::Hand, _) => ("Bare hands", "Take, open, board and build"),
        (Tool::Shovel, _) => ("Shovel", "Digs sand and clay, down to the stone at 8 m"),
        (_, Some(n)) => (n.name, n.gives.first().copied().unwrap_or("")),
        _ => ("", ""),
    }
}
/// In one line, how a node is come by: what is learned first, and what it takes.
pub fn getting(n: &Node, knows: impl Fn(&str) -> bool) -> String {
    let first: Vec<String> = n.needs.iter().filter(|w| !knows(w)).filter_map(|w| node(w)).map(the).collect();
    let bill = n.bill.iter().map(|&(i, k)| many(i, k)).collect::<Vec<_>>().join(", ");
    if first.is_empty() { format!("Make it at the workbench on your raft: {bill}") } else { format!("First make {}. Then it takes {bill}", first.join(" and ")) }
}
/// The same for a tool: the shovel and bare hands are there from the start.
pub fn tool_getting(t: Tool, knows: impl Fn(&str) -> bool) -> String {
    match (t, node(t.id())) { (Tool::Hand | Tool::Shovel, _) => "Yours from the start".into(), (_, Some(n)) => getting(n, knows), _ => "Made at the workbench on your raft".into() }
}

fn tag(d: &Do) -> (u8, usize) {
    match *d {
        Do::Warm => (1, 0), Do::OffLand => (2, 0), Do::Stow => (3, 0), Do::Eat => (4, 0),
        Do::Gather(i, _, to) => (5, i.n() * 4096 + to.map_or(0, |n| 1 + tree().iter().position(|m| m.id == n.id).unwrap_or(0))),
        Do::Make(n) => (6, tree().iter().position(|m| m.id == n.id).unwrap_or(0)),
        Do::Step(s) => (7, s as *const Step as usize), Do::Lesson(l, _) => (8, l.as_ptr() as usize), Do::Sleep(_) => (9, 0), Do::Choose => (10, 0), Do::Rest => (11, 0),
    }
}

impl Progress {
    /// Counts how long one thing has been the thing to do. Looked at twice a second: the line is not cheap.
    pub(super) fn linger(&mut self, dt: f32) {
        let mut l = self.lingered; l.wait -= dt; l.secs += dt;
        if l.wait <= 0.0 { l.wait = 0.5; let t = tag(&self.next()); if t != l.tag { l.tag = t; l.secs = 0.0; } }
        self.lingered = l;
    }
    /// The same thing has been asked for two minutes: time for the hint.
    pub fn stuck(&self) -> bool { self.lingered.secs >= STUCK && self.ending.is_none() }
    /// Says each step of the open chapter once, as it is met: a word and a sound.
    pub(super) fn tick_off(&mut self, out: &mut Events) {
        let Some(c) = self.at() else { self.ticked = None; return };
        let mask = c.steps.iter().enumerate().fold(0u8, |m, (k, s)| m | (self.met(s) as u8) << (k as u8 & 7));
        if let Some((ch, was)) = self.ticked { if ch == self.chapter { for (k, s) in c.steps.iter().enumerate() { let b = 1u8 << (k as u8 & 7); if mask & b != 0 && was & b == 0 { out.push(Event::News(format!("Done: {}", s.label), Tone::Good)); out.push(Event::Sound(Cue::Coin, None, 0.8)); } } } }
        self.ticked = Some((self.chapter, mask));
    }
    fn bill_now(&self, b: &Bill) -> Vec<(Item, u16, u16)> { b.iter().map(|&(i, n)| (i, n, self.now.have.get(i))).collect() }
    /// How the thing the line asks for is done.
    pub fn coach(&self) -> Coach {
        let c = |how: &str, hint: &str, seek: Seek| Coach { how: how.into(), hint: hint.into(), need: vec![], seek, sheet: "" };
        match self.next() {
            Do::Warm => c("Swim to your raft or a beach and get out of the water. A lit fire warms you faster", "Home is marked on the compass at the top. The blue at the edges of the screen goes as you warm", Seek::Home),
            Do::OffLand => c("Walk down the beach into the sea, or board your boat with {use}, and make for the raft", "Home is marked on the compass at the top. They do not follow into the water", Seek::Home),
            Do::Stow => c("Stand on your raft and press {stow}: the whole bag goes into the raft's store", "What is stowed still pays for what you make and build while you are at the raft", Seek::Home),
            Do::Eat => if self.now.in_bag { c("Press {eat}", "Or open the bag with {pack}, pick the fish or the fruit and press Eat one", Seek::Nothing) } else { Coach { sheet: "pack", ..c("At your raft, open the bag with {pack}, pick the fish or the fruit under On the raft and press Take one. Then {eat}", "The store is only in reach beside the raft", Seek::Home) } },
            Do::Gather(i, n, to) => {
                let (how, hint, label) = found(i); let have = self.now.have.get(i);
                Coach { need: to.map_or_else(|| vec![(i, have.saturating_add(n), have)], |t| self.bill_now(t.bill)), ..c(how, hint, if label.is_empty() { Seek::Nothing } else { Seek::Find(i, label) }) }
            }
            Do::Make(n) => Coach { how: format!("Stand on your raft and press {{bench}} for the workbench. Pick {} and press Make it", the(n)), need: self.bill_now(n.bill), sheet: "bench", ..c("", "The workbench stands on your raft, and works only from there. Ready now, at its top left, goes straight to what you can make", Seek::Home) },
            Do::Step(s) => {
                let k = self.at().and_then(|ch| ch.steps.iter().position(|t| std::ptr::eq(t, s)));
                match k.and_then(|k| HOW.get(self.chapter as usize)?.get(k)) { Some(&(how, hint, seek)) => c(how, hint, seek), None => c(s.act, s.why, Seek::Nothing) }
            }
            Do::Lesson(l, _) => { let (how, hint, seek) = lesson(l); c(how, hint, seek) }
            Do::Sleep(_) => c("Stand on your raft after dusk, look at the bunk and press {use}", "The bunk will not have you before dusk. The dial at the top left is the day: wait for the dot to reach the orange", Seek::Home),
            Do::Choose => c("At first light a card asks. Close it and you are asked again the next dawn", "Sleep in your bunk to bring the dawn", Seek::Home),
            Do::Rest => c("", "", Seek::Nothing),
        }
    }
}

/// Where what is sought lies nearest, and what to call it. The raft has its own mark on the compass already.
pub fn mark(g: &crate::game::Game, seek: Seek) -> Option<(glam::Vec3, &'static str)> {
    let gives = |k: FindKind, i: Item| match i {
        Item::Wood => k == FindKind::Driftwood, Item::Scrap => matches!(k, FindKind::ScrapPlate | FindKind::Drum | FindKind::Crate), Item::Stone => k == FindKind::Stone, Item::Shell => k == FindKind::Shells,
        Item::Kelp => k == FindKind::Kelp, Item::Ore => k == FindKind::OreNodule, Item::Pearl => k == FindKind::Oyster, Item::Fruit | Item::Seed => k == FindKind::Fruit, _ => false,
    };
    let at = g.body.pos;
    let near = |ok: &dyn Fn(FindKind) -> bool| g.finds_now().filter(|f| ok(f.kind)).map(|f| (f.pos, f.pos.distance_squared(at))).filter(|f| f.1.is_finite()).min_by(|a, b| a.1.total_cmp(&b.1)).map(|f| f.0);
    match seek {
        Seek::Find(i, label) => near(&|k| gives(k, i)).filter(|p| p.distance(at) > 3.0).map(|p| (p, label)),
        Seek::Page => near(&|k| matches!(k, FindKind::Page | FindKind::Bottle)).map(|p| (p, "A page")),
        Seek::Home | Seek::Nothing => None,
    }
}
