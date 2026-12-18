//! What a mission is, and the small jobs every village makes up from the seed, day by day.
use super::Village;
use crate::{ids::*, items::Item, math::{Rng, hash_str}};
use std::borrow::Cow;

/// A place a mission speaks of: the story's village of a kind, any village at all, or one by its number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Where { Kind(VillageKind), Any, Id(u32) }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Giver { /// The player's own notebook: taken from the journal, done wherever they are.
    Own, Trade(VillageKind, &'static str), /// Anybody in the village it was put up in.
    Board(u32) }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Want {
    Deliver(Item, u16), Built(PartId), Size(u16), Reach(Where), /// Against the clock: how long follows from how far it is.
    ReachBy(Where),
    /// New to the Field Guide since it was taken; true: off the seabed only.
    Species(u16, bool), See(Species), Shoal, Fish(u16), Trash(u16), /// Lost things, by their row in `THINGS`.
    Fetch(u8), Tow(u8), Night(Where), Speak(VillageKind, &'static str),
}
#[derive(Clone, Debug, PartialEq)]
pub struct Step { pub want: Want, pub label: Cow<'static, str> }
#[derive(Clone, Debug, PartialEq)]
pub struct Quest {
    pub id: Cow<'static, str>, pub title: Cow<'static, str>, pub giver: Giver, pub ask: Cow<'static, str>, pub waiting: Cow<'static, str>, pub thanks: Cow<'static, str>,
    /// What the person it ends with says, where it ends with a word to somebody else.
    pub reply: &'static str,
    pub steps: Cow<'static, [Step]>, pub ordered: bool, pub renown: u16, pub items: Cow<'static, [(Item, u16)]>, pub after: &'static str,
    /// Done as soon as its steps are, wherever that is.
    pub auto: bool, pub repeat: bool, /// Whoever gave it comes along, and is not at home till it is done.
    pub passenger: bool,
}
impl Want {
    pub fn of(&self) -> u16 { match *self { Want::Deliver(_, n) | Want::Size(n) | Want::Species(n, _) | Want::Fish(n) | Want::Trash(n) => n, _ => 1 } }
}
/// Something lost: what it is called, the model it is drawn as and how big, whether it drifts (else it lies on the bottom), and whose water it is in.
pub struct Thing { pub label: &'static str, pub prop: VillageProp, pub scale: f32, pub afloat: bool, pub near: VillageKind }
pub static THINGS: [Thing; 7] = [
    Thing { label: "The skiff adrift", prop: VillageProp::Canoe, scale: 1.0, afloat: true, near: VillageKind::Fishing },
    Thing { label: "The smoker's knife", prop: VillageProp::Crates, scale: 0.3, afloat: false, near: VillageKind::Fishing },
    Thing { label: "The string of drums", prop: VillageProp::Barrel, scale: 1.2, afloat: true, near: VillageKind::Post },
    Thing { label: "The hull off the bar", prop: VillageProp::BoatFrame, scale: 1.0, afloat: true, near: VillageKind::Boatyard },
    Thing { label: "The weight belt", prop: VillageProp::Crates, scale: 0.3, afloat: false, near: VillageKind::Pearl },
    Thing { label: "The bell buoy", prop: VillageProp::Buoy, scale: 1.2, afloat: true, near: VillageKind::Light },
    Thing { label: "The instrument string", prop: VillageProp::Crates, scale: 0.45, afloat: false, near: VillageKind::Station },
];
pub fn is_shoal(s: Species) -> bool { use Species::*; matches!(s, Sardine | Herring | Silverside | FlyingFish | Tuna | Anthias | Chromis | Pollock | Barracuda) }
pub fn is_bottom(s: Species) -> bool { use Species::*; matches!(s, Tang | Parrotfish | Wrasse | Chromis | Sergeant | Clownfish | Butterflyfish | Grouper | Snapper | Clam | ReefCrab | SpinyLobster | Octopus | Stingray | Moray | GardenEel | Seahorse | Cucumber | Anthias | Silverside | RockCrab | Seastar | Urchin | Cod | Pollock | CuckooWrasse | Ballan | Lumpsucker | KingCrab | Lobster | CurledOctopus) }

/// How many jobs a village has up at a time.
pub const JOBS: u32 = 3;
pub fn job_id(village: u32, day: u32, slot: u32) -> String { format!("job:{village}:{day}:{slot}") }
/// The village, day and slot of a job's id.
pub fn job_parts(id: &str) -> Option<(u32, u32, u32)> {
    let mut p = id.strip_prefix("job:")?.split(':').map(|s| s.parse::<u32>().ok());
    let r = (p.next()??, p.next()??, p.next()??);
    (p.next().is_none() && r.2 < JOBS).then_some(r)
}
struct Row(&'static str, &'static str, Want, &'static str, &'static str, u16, &'static [(Item, u16)]);
/// The original's notice board, word for word.
static BOARD: [Row; 9] = [
    Row("Fish for the smokehouse", "Wanted: 5 fish, fresh, for the smokehouse. Paid on the day.", Want::Deliver(Item::Fish, 5), "Bring 5 fish", "Taken down and paid.", 4, &[(Item::Scrap, 4)]),
    Row("Planking", "Wanted: 6 wood for the long walk. Two boards are through and a third is thinking about it.", Want::Deliver(Item::Wood, 6), "Bring 6 wood", "Taken down and paid.", 4, &[(Item::Scrap, 5)]),
    Row("Kelp for twine", "Wanted: 5 kelp for twine. Any length.", Want::Deliver(Item::Kelp, 5), "Bring 5 kelp", "Taken down and paid.", 3, &[(Item::Scrap, 3)]),
    Row("Iron for the forge", "Wanted: 5 scrap. Rust is no objection.", Want::Deliver(Item::Scrap, 5), "Bring 5 scrap", "Taken down and paid.", 4, &[(Item::Wood, 9)]),
    Row("Shell for lime", "Wanted: 4 shell, to burn for lime. Empty ones.", Want::Deliver(Item::Shell, 4), "Bring 4 shell", "Taken down and paid.", 3, &[(Item::Scrap, 2)]),
    Row("Ballast", "Wanted: 5 stone for ballast. The new skiff sits like a cork.", Want::Deliver(Item::Stone, 5), "Bring 5 stone", "Taken down and paid.", 3, &[(Item::Scrap, 4)]),
    Row("Clear the channel", "The channel wants clearing. 5 pieces of rubbish out of the water, any water. Paid by the piece, near enough.", Want::Trash(5), "Clear 5 pieces of rubbish", "Clear through. Paid, near enough.", 5, &[(Item::Scrap, 3)]),
    Row("One for the wall", "The children keep a wall of every animal anybody has seen. It wants a new one. Enter something in your Field Guide and come and draw it.", Want::Species(1, false), "Enter 1 new animal in the Field Guide", "Drawn on the wall. It has too many fins. Nobody minds.", 6, &[(Item::Scrap, 3)]),
    Row("A pearl for a wedding", "Wanted: 1 pearl, for a wedding. It need not be round. Neither of them is.", Want::Deliver(Item::Pearl, 1), "Bring 1 pearl", "Taken down and paid.", 6, &[(Item::Scrap, 12)]),
];
/// What each kind of village runs short of: what, from how many to how many, a title, and how it is put. `{n}` is the number.
type Short = (Item, u16, u16, &'static str, &'static str);
fn shorts(kind: VillageKind) -> [Short; 4] {
    use Item::*;
    match kind {
        VillageKind::Fishing => [(Kelp, 4, 8, "Green for the smoke", "The smokehouse is drawing badly. {n} kelp, damp, and it will smoke like a chapel."), (Wood, 4, 7, "A thwart short", "Somebody stood on a thwart that was only ever for sitting on. {n} wood puts it right."), (Stone, 3, 6, "Net weights", "The nets float, which is the opposite of the idea. {n} stone to weigh them."), (Shell, 4, 7, "Lures", "Shell flashes in the water and fish are fools for it. {n} of them, and I will cut lures all winter.")],
        VillageKind::Post => [(Fruit, 3, 6, "Something fresh", "We have tins. We have had tins since the spring. {n} fruit, and I will not ask what they cost you."), (Wood, 5, 8, "Crates", "Everything comes in a crate and nobody sends the crate back. {n} wood."), (Scrap, 3, 6, "Drum hoops", "Three drums have burst their hoops and the rest have seen it done. {n} scrap."), (Fish, 3, 6, "Supper for the round", "Two boats due and one fish in the store. {n} more would spare me a conversation.")],
        VillageKind::Boatyard => [(Wood, 6, 10, "Trenails", "A boat is held together with pegs and optimism. I have the optimism. {n} wood."), (Scrap, 4, 7, "Rivets", "{n} scrap for rivets. They all come out the same once they have been hit."), (Kelp, 5, 8, "Oakum", "The seams want packing and the packing has gone. {n} kelp."), (Stone, 3, 6, "Something to hold her down", "She sits light on the slip and the wind gets under her. {n} stone, in the bottom of her.")],
        VillageKind::Salt => [(Wood, 4, 7, "Fire under the boiler", "The boiling house eats wood. {n} and it will be fed till tomorrow."), (Stone, 4, 8, "A low place in the wall", "There is a low place in the pan wall and the sea has noticed. {n} stone."), (Kelp, 3, 6, "Sacking", "We weave the sacks from kelp. They hold salt, and they smell of what they are. {n}, if you would."), (Fish, 3, 6, "Something to salt", "It is a poor sort of salt works with nothing to salt. {n} fish.")],
        VillageKind::Pearl => [(Fish, 3, 6, "Soup", "There is soup for the divers when they come up. Today there is hot water. {n} fish."), (Kelp, 4, 7, "A new line", "The down line is worn where everybody holds it. {n} kelp to lay another."), (Stone, 3, 5, "Drop stones", "You go down holding a stone and you leave it there. We have left them all there. {n} more."), (Wood, 4, 6, "The raft", "The resting raft has stopped resting on the water. {n} wood.")],
        VillageKind::Light => [(Fish, 3, 5, "Oil for the lamp", "She will burn fish oil if she must. {n} fish, and nobody need know."), (Wood, 4, 7, "The ninth stair", "The ninth stair has gone soft. I know to step over it. The next keeper may not. {n} wood."), (Scrap, 3, 5, "Shackles", "Chain is only as good as the shackle. {n} scrap makes two I would trust."), (Fruit, 2, 4, "Not fish", "I have eaten fish every day since the thaw. {n} fruit. I would pay for the smell alone.")],
        VillageKind::Station => [(Shell, 4, 7, "Thickness", "We measure how thick the shells are. It tells you about the water. {n} more and it will tell us twice."), (Kelp, 3, 6, "Drying racks", "{n} kelp, whole, for pressing. The last lot went mouldy, which was also a finding."), (Ore, 2, 4, "A lump of the bottom", "Nobody has sent home a piece of the deep floor. {n} ore, and please do not wash it."), (Scrap, 3, 6, "A bracket", "The thing that holds the other thing up has fallen down. {n} scrap.")],
    }
}
fn pay_item(kind: VillageKind) -> Item { match kind { VillageKind::Fishing => Item::Fish, VillageKind::Post | VillageKind::Light => Item::Scrap, VillageKind::Boatyard => Item::Wood, VillageKind::Salt => Item::Stone, VillageKind::Pearl => Item::Shell, VillageKind::Station => Item::Fruit } }
/// So much of `what` as comes to `worth`, between 1 and 14 of it.
fn in_kind(what: Item, worth: f32) -> (Item, u16) { (what, (worth / what.value().max(1) as f32).ceil().clamp(1.0, 14.0) as u16) }

/// The job of an id: the same for the same id, always. None if it is nobody's.
pub fn job(id: &str, seed: u64, list: &[Village]) -> Option<Quest> {
    let (vid, day, slot) = job_parts(id)?;
    let v = list.iter().find(|v| v.id == vid)?;
    let mut r = Rng::new(hash_str(id) ^ seed);
    let quest = |title: &'static str, ask: String, want: Want, label: String, thanks: String, renown: u16, items: Vec<(Item, u16)>, auto: bool| Quest {
        id: Cow::Owned(id.to_string()), title: Cow::Borrowed(title), giver: Giver::Board(vid), ask: Cow::Owned(ask), waiting: Cow::Borrowed("It is still up on the board with your name under it."), thanks: Cow::Owned(thanks), reply: "",
        steps: Cow::Owned(vec![Step { want, label: Cow::Owned(label) }]), ordered: false, renown, items: Cow::Owned(items), after: "", auto, repeat: true, passenger: false,
    };
    Some(match slot {
        0 => {
            // Each day another of them, all nine before any comes round again.
            let at = (hash_str(&format!("board:{vid}")) % 9 + day as u64 * 4) % 9;
            let b = &BOARD[at as usize];
            quest(b.0, b.1.into(), b.2, b.3.into(), b.4.into(), b.5, b.6.to_vec(), false)
        }
        1 => {
            let s = shorts(v.kind);
            let (item, lo, hi, title, ask) = *r.pick(&s);
            let n = lo + r.below((hi - lo + 1) as usize) as u16;
            let usual = pay_item(v.kind);
            let pay = if usual != item { usual } else if item == Item::Scrap { Item::Wood } else { Item::Scrap };
            let worth = n as f32 * item.value() as f32 * r.range(1.35, 1.7) + 2.0;
            let name = if n == 1 { item.name() } else { item.plural() }.to_lowercase();
            let thanks = *r.pick(&["That is it exactly. Here.", "Good. That is one thing fewer to lie awake over.", "More than I hoped for and no more than I asked. Here is yours.", "You did not count it. I did, and it is right."]);
            quest(title, ask.replace("{n}", &n.to_string()), Want::Deliver(item, n), format!("Bring {n} {name} to {}", v.name), thanks.into(), 5, vec![in_kind(pay, worth)], false)
        }
        _ => {
            let near = list.iter().filter(|w| w.id != vid).min_by(|a, b| a.pos.distance_squared(v.pos).total_cmp(&b.pos.distance_squared(v.pos)));
            match (r.below(4), near) {
                (0 | 1, Some(w)) => {
                    let what = *r.pick(&["that the Tuesday boat is the Thursday boat now", "that her nephew is well, and is not coming home", "that we still have their ladder", "that the answer is yes, and to bring chairs", "that it was a seal", "that the price is the price"]);
                    let far = w.pos.distance(v.pos);
                    let pay = if r.chance(0.5) { Item::Fruit } else { Item::Scrap };
                    quest("A word to carry", format!("If you are going by {}, tell them {what}. They will know. You will be seen right for it.", w.name), Want::Reach(Where::Id(w.id)), format!("Carry word to {}", w.name), format!("They had heard already at {}, and were glad to be told.", w.name), 6, vec![in_kind(pay, 6.0 + (far / 220.0).min(20.0))], true)
                }
                (2, _) => {
                    let n = 3 + r.below(4) as u16;
                    quest("What came in on the tide", format!("The tide left us {n} things we did not order. Out of the water with as many, here or anywhere. It is all the one sea."), Want::Trash(n), format!("Clear {n} pieces of rubbish from the water"), "It looks like somewhere people live again.".into(), 6, vec![in_kind(Item::Scrap, n as f32 * 2.5)], false)
                }
                _ => quest("Somebody awake", "Our night watch has a cold, and coughs, and it carries. Stay till it is light and be the one who is awake.".into(), Want::Night(Where::Id(vid)), format!("See a night through at {}", v.name), "Not a cough all night. People have remarked on it.".into(), 8, vec![(Item::Fruit, 3), (Item::Fish, 3)], false),
            }
        }
    })
}
