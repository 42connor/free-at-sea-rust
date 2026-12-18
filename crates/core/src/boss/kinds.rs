//! Who they are: names, words, health, what each leaves, and where each lies.
use super::{BossId, Ctx};
use crate::{event::Cue, ids::*, items::Item, land::Land, math::*, seas::Atlas};
use glam::{Vec3, vec3};

pub struct Spec {
    pub id: BossId, pub title: &'static str, /// A line of what it is.
    pub lore: &'static str, /// How it is fought, said when it wakes.
    pub how: &'static str, pub health: f32, /// How far off the fight is still on, and how near its lair wakes it, metres.
    pub leash: f32, pub wake: f32, /// A word for each of its three phases.
    pub words: [&'static str; 3], /// What is said of it in a village, and what is seen near its lair.
    pub rumour: &'static str, pub sign: &'static str, pub fall: &'static str, pub roar: Cue, /// The colour of what flies off it when it is struck.
    pub blood: Vec3, pub relic: Relic, pub trophy: &'static str, pub trophy_text: &'static str, pub loot: &'static [(Item, u16)],
}
/// In the order of `BossId`.
static SPECS: [Spec; BossId::COUNT] = [
    Spec { id: BossId::Kraken, title: "The Kraken", lore: "It has pulled down bigger boats than yours, and it remembers every one", how: "Cut at the arms as they lie on the water. When three hang limp it must look at you: strike the eye",
        health: 480.0, leash: 120.0, wake: 45.0, words: ["The arms", "The eye opens", "Frenzy"],
        rumour: "Out over the deep the dead fish lie in a ring, and no gull will touch them.", sign: "Dead fish lie in a wide ring on the water ahead. Something under it is awake",
        fall: "The arms let go, one after another", roar: Cue::Whale, blood: vec3(0.35, 0.05, 0.08), relic: Relic::KrakenBeak, trophy: "Kraken's beak", trophy_text: "Black horn, hooked like a parrot's, and as long as your arm. It bit through keels.", loot: &[(Item::Pearl, 6), (Item::Gem, 2), (Item::Scrap, 12)] },
    Spec { id: BossId::OldScar, title: "Old Scar", lore: "A white shark as long as a boat, with one eye and a long memory", how: "It shows where it will come: be out of the ring, and strike as it goes by. The head is where it feels it",
        health: 320.0, leash: 110.0, wake: 40.0, words: ["Circling", "Breaching", "Blood in the water"],
        rumour: "There is a shark off the reef that took a skiff's bow clean away. They call it Old Scar.", sign: "A buoy rides ahead, bitten half through. One tall fin is going round it",
        fall: "It rolls belly up, and the sea is quiet", roar: Cue::Breach, blood: vec3(0.5, 0.04, 0.05), relic: Relic::ScarJaw, trophy: "Old Scar's jaw", trophy_text: "Three rows of teeth in a hoop of bone you could step through.", loot: &[(Item::Pearl, 3), (Item::Fish, 8), (Item::Scrap, 6)] },
    Spec { id: BossId::Captain, title: "The Drowned Captain", lore: "He walks the water beside his ship, and has not been paid in three hundred years", how: "While his lanterns burn nothing touches him. Put them out, then cross blades with him before they light again",
        health: 300.0, leash: 90.0, wake: 34.0, words: ["The duel", "Powder and steel", "The last watch"],
        rumour: "A ship lies at anchor where no ship should, with green lanterns, and her captain walks the water round her.", sign: "A ship of fog lies at anchor ahead, and three green lanterns hang in the air beside her",
        fall: "He salutes, and goes down with his ship", roar: Cue::Bell, blood: vec3(0.3, 0.9, 0.6), relic: Relic::CaptainSabre, trophy: "Captain's sabre", trophy_text: "The hilt is green with the sea and the edge is still good. It hums in fog.", loot: &[(Item::Pearl, 5), (Item::Gem, 1), (Item::Scrap, 10)] },
    Spec { id: BossId::Colossus, title: "The Colossus", lore: "The standing stones were set up round it, to keep it asleep", how: "Stone turns a blow. Break both knees to bring it down, then strike the eye. Keep out of the rings, and jump when it stamps",
        health: 600.0, leash: 110.0, wake: 30.0, words: ["Waking", "Wrath", "Crumbling"],
        rumour: "Up among the standing stones a giant of rock kneels with its head bowed. Do not go near it.", sign: "A giant of stone kneels on the hill ahead, moss on its shoulders. Its eye is shut",
        fall: "It comes apart, and is a hill again", roar: Cue::Thunder, blood: vec3(0.5, 0.5, 0.52), relic: Relic::ColossusEye, trophy: "Colossus eye", trophy_text: "A ball of amber the size of a helmet, warm to the hand. Something in it still turns to look.", loot: &[(Item::Gem, 4), (Item::Ore, 14), (Item::Stone, 20)] },
    Spec { id: BossId::Mother, title: "The Gaunt Mother", lore: "Every Gaunt on the land came out of her, and she counts them at night", how: "She cannot bear a light, and fire burns her. Fight her by a fire, and mind what she calls",
        health: 260.0, leash: 80.0, wake: 32.0, words: ["Hunting", "The brood", "Cornered"],
        rumour: "The Gaunts have a mother. She keeps to one hollow, among bones, and only comes out after dark.", sign: "Bones are heaped in the hollow ahead, picked white. After dark, whatever heaped them is at home",
        fall: "She folds up like a dead spider, and the land is quieter", roar: Cue::GauntCall, blood: vec3(0.12, 0.1, 0.14), relic: Relic::MotherClaw, trophy: "Mother's claw", trophy_text: "A hooked finger as long as a forearm. It curls shut when a light is brought near.", loot: &[(Item::Gem, 2), (Item::Pearl, 2), (Item::Ore, 8)] },
    Spec { id: BossId::Roc, title: "The Storm Roc", lore: "The storm does not bring it. It brings the storm", how: "It shows where it will stoop and where the lightning will fall. Shoot it on the wing, or strike as it skims low after a stoop",
        health: 380.0, leash: 260.0, wake: 90.0, words: ["On the wing", "Thunder", "The heart of the storm"],
        rumour: "A bird as wide as a ship is long hunts the open water, and the weather turns wherever it goes.", sign: "Feathers as long as oars are floating ahead, and the sky over them is going dark",
        fall: "It folds its wings and falls, and the sky clears behind it", roar: Cue::GullCry, blood: vec3(0.25, 0.3, 0.45), relic: Relic::RocFeather, trophy: "Roc's feather", trophy_text: "As long as an oar and the colour of a thundercloud. It lifts in any wind.", loot: &[(Item::Gem, 3), (Item::Pearl, 4), (Item::Wood, 10)] },
    Spec { id: BossId::Wyrm, title: "The Ice Wyrm", lore: "It has been under the ice since the ice was made, and it is hungry", how: "It comes up where the ring shows, and goes over in an arc: strike it while it is in the air. Its breath is cold enough to kill",
        health: 420.0, leash: 110.0, wake: 40.0, words: ["Under the ice", "Frost breath", "Thrashing"],
        rumour: "In the cold water the ice is broken upward from below, in a ring, as if something came through it.", sign: "Shards of ice stand in a ring ahead, pushed up from below. There is a blue light under them",
        fall: "It freezes where it lies, and cracks, and goes under", roar: Cue::Crack, blood: vec3(0.7, 0.9, 1.0), relic: Relic::WyrmFang, trophy: "Wyrm's fang", trophy_text: "Clear as glass and colder than the sea. It has never melted.", loot: &[(Item::Gem, 4), (Item::Pearl, 3), (Item::Ore, 8)] },
    Spec { id: BossId::Spawn, title: "The Deepling", lore: "The Leviathan's own young: small, for its kind, and nothing like as patient", how: "Its lure brightens before it comes for you. Be out of its road, and strike the lure. A sub can ram it",
        health: 360.0, leash: 110.0, wake: 45.0, words: ["The lure", "The lash", "The dark"],
        rumour: "Divers speak of a light in deep water that comes toward you. Do not swim to it.", sign: "A cold light hangs in the water ahead, a little way down, and does not move with the swell",
        fall: "Its light goes out, and it sinks toward its mother", roar: Cue::Whale, blood: vec3(0.2, 0.7, 0.8), relic: Relic::SpawnLure, trophy: "Deepling's lure", trophy_text: "A bulb of cold light on a stalk of gristle. It still glows, a little, in the dark.", loot: &[(Item::Pearl, 6), (Item::Gem, 2), (Item::Ore, 10)] },
];
pub fn spec(id: BossId) -> &'static Spec { &SPECS[id.n().min(SPECS.len() - 1)] }

/// Whether a place suits one, 0 not at all to 1.
fn suits(id: BossId, land: &Land, p: Vec3) -> f32 {
    let h = land.height(p.x, p.z); let deep = -h;
    let level = |r: f32| { let a = [land.height(p.x + r, p.z), land.height(p.x - r, p.z), land.height(p.x, p.z + r), land.height(p.x, p.z - r)]; a.iter().map(|v| (v - h).abs()).fold(0.0, f32::max) };
    match id {
        BossId::Kraken => smoothstep(12.0, 30.0, deep), BossId::Spawn => smoothstep(15.0, 45.0, deep), BossId::Roc => smoothstep(4.0, 10.0, deep), BossId::Captain => smoothstep(2.0, 6.0, deep),
        BossId::OldScar => smoothstep(3.0, 7.0, deep) * (1.0 - 0.5 * smoothstep(30.0, 60.0, deep)),
        BossId::Wyrm => 1.0 - smoothstep(4.0, 14.0, h.abs()),
        BossId::Colossus => if h > 3.0 && level(7.0) < 3.0 { 1.0 } else if h > 1.0 { 0.3 } else { 0.0 },
        BossId::Mother => if h > 2.0 && level(4.0) < 2.0 { 1.0 } else if h > 0.8 { 0.3 } else { 0.0 },
    }
}
/// Where one lies, from the seed: in a sea of its kind, at the first place that suits it going out from that sea's middle.
pub(crate) fn lair(id: BossId, atlas: &Atlas, land: &Land, rng: &mut Rng) -> Vec3 {
    use SeaId::*;
    let seas: &[SeaId] = match id {
        BossId::Kraken => &[Blue, HighSeas], BossId::OldScar => &[], BossId::Captain => &[Graveyard, HighSeas, Blue], BossId::Colossus => &[Karst, Volcano, Isles], BossId::Mother => &[Volcano, Mangrove, Karst, Isles],
        BossId::Roc => &[HighSeas, Maelstrom, Blue], BossId::Wyrm => &[Ice, Cathedral, Kelp], BossId::Spawn => &[Drowned, Drift, Blue, HighSeas],
    };
    let mid = seas.iter().find_map(|s| atlas.middle(*s)).or_else(|| atlas.middle(atlas.home)).unwrap_or_default();
    let turn = rng.range(0.0, TAU); let mut best = (vec3(mid.x + 400.0, 0.0, mid.y), -1.0);
    // Old Scar keeps near home; the rest lie well out from the middle of their own sea, where a first landing will not wake them.
    let rings: &[f32] = if id == BossId::OldScar { &[420.0, 560.0, 700.0, 300.0, 850.0] } else { &[260.0, 380.0, 520.0, 680.0, 850.0, 1050.0, 1300.0, 160.0] };
    'all: for (n, r) in rings.iter().enumerate() { for k in 0..10 {
        let a = turn + k as f32 * TAU / 10.0 + n as f32 * 0.37; let p = vec3(mid.x + a.cos() * r, 0.0, mid.y + a.sin() * r); let s = suits(id, land, p);
        if s > best.1 { best = (p, s); } if s >= 0.99 { break 'all; }
    } }
    let p = best.0; p.with_y(land.height(p.x, p.z).max(0.0))
}
/// Where one called by a command is set down: before the player, in the nearest place of its kind.
/// Where one that was called up comes to be: where it was asked for, but never nearer the player than it has room for, and on ground or water that suits it.
pub(crate) fn settle(id: BossId, asked: Vec3, at: Vec3, yaw: f32, c: &Ctx) -> Vec3 {
    let (out, need): (f32, f32) = match id { BossId::Kraken => (6.0, 8.0), BossId::OldScar => (20.0, 3.0), BossId::Spawn => (20.0, 6.0), BossId::Wyrm => (14.0, -1e9), BossId::Roc => (40.0, -1e9), BossId::Captain => (9.0, -1e9), BossId::Colossus => (16.0, 0.0), BossId::Mother => (10.0, 0.0) };
    let wet = matches!(id, BossId::Kraken | BossId::OldScar | BossId::Spawn); let dry = matches!(id, BossId::Colossus | BossId::Mother);
    let d = (asked - at).with_y(0.0); let first = at + if d.length() > 1.0 { d.normalize() } else { ahead(yaw) } * d.length().max(out); let mut q = first;
    let good = |p: Vec3| { let h = c.land.height(p.x, p.z); if wet { -h >= need } else if dry { h > 0.2 } else { true } };
    if !good(q) { 'all: for n in 1..14 { for k in 0..10 { let p = first + ahead(k as f32 * TAU / 10.0 + n as f32 * 0.5) * (n as f32 * 14.0); if good(p) { q = p; break 'all; } } } }
    let top = c.surface(q.x, q.z);
    q.with_y(match id { BossId::Kraken => 0.0, BossId::OldScar => -1.3, BossId::Spawn => -3.0, BossId::Roc => top + 30.0, BossId::Wyrm => top - 5.0, BossId::Colossus => c.land.height(q.x, q.z), _ => top })
}
