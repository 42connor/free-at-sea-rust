//! Where the chests lie buried. Pure from the seed: a chunk either has one or has none, and it is always in the same place,
//! whatever has been dug since. One chunk in `ODDS` is looked at; it gets a chest if it has somewhere to hide one: the foot
//! of a statue or a standing stone, a cave floor, the seabed by a wreck, a ruin, or a beach.
use crate::{ids::*, land::{CHUNK, Ground, Land}, math::TAU};
use glam::{Vec3, vec3};

/// One chunk in this many gets a chest for no better reason than a beach, soft ground or a shallow seabed to put it in;
/// and something worth burying one beside (a statue, a standing stone, a wreck, a cave's cache) has one this often.
pub const ODDS: u64 = 10;
pub const BESIDE: u64 = 2;
/// How far under the ground the lid is.
pub const DEEP: f32 = 0.7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place { Beach, Stone, Statue, Cave, Wreck, Ruin, Ground, Seabed }
impl Place {
    /// As a clue says it.
    pub fn words(self) -> &'static str { match self { Place::Beach => "under the sand of a beach", Place::Stone => "at the foot of a standing stone", Place::Statue => "at the feet of an old statue", Place::Cave => "on the floor of a cave", Place::Wreck => "in the seabed beside a wreck", Place::Ruin => "among the old stones", Place::Ground => "in soft ground a little above the shore", Place::Seabed => "in the seabed, in shallow water" } }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chest { pub id: u64, /// The ground right over it, as it was before anybody dug.
    pub top: Vec3, pub yaw: f32, pub place: Place }
impl Chest {
    /// The middle of the lid.
    pub fn lid(&self) -> Vec3 { self.top - Vec3::Y * DEEP }
    pub fn chunk(&self) -> (i32, i32) { ((self.top.x / CHUNK).floor() as i32, (self.top.z / CHUNK).floor() as i32) }
}

pub fn mix(a: u64, b: u64) -> u64 { let mut h = (a ^ b.wrapping_mul(0x9E37_79B9_7F4A_7C15)).wrapping_add(0x9E37_79B9_7F4A_7C15); h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9); h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB); h ^ (h >> 31) }
fn unit(h: u64, k: u64) -> f32 { (mix(h, k) >> 40) as f32 / 16_777_216.0 }
/// The chunk's own number, if it is one of those worth looking at: `in_chunk` finds no chest in any other.
pub fn candidate(seed: u64, cx: i32, cz: i32) -> Option<u64> { let k = number(seed, cx, cz); (k % ODDS == 0 || (k >> 24) % BESIDE == 0).then_some(k | 1) }
fn number(seed: u64, cx: i32, cz: i32) -> u64 { mix(mix(seed ^ 0xc4e5_7000, cx as u32 as u64), cz as u32 as u64) }
/// What a shovel goes into.
pub fn soft(g: Ground) -> bool { matches!(g, Ground::Sand | Ground::Soil | Ground::Grass | Ground::Mud | Ground::Clay | Ground::Coral | Ground::Snow) }

/// The land as it was made, with nothing dug: a chest does not move because somebody dug beside it.
fn bare(land: &Land) -> Land { let mut l = land.clone(); l.digs.clear(); l }

/// Somewhere a chest can lie and be got at: soft ground a shovel takes (beside a statue, a wreck or in a cave, `hard`,
/// rock a pick takes will do), whole above the lid, open air (or water) over it.
fn good(l: &Land, top: Vec3, open: bool, hard: bool) -> bool {
    let soft = |g: Ground| soft(g) || hard && matches!(g, Ground::Stone | Ground::Marble | Ground::Ice);
    if !top.is_finite() || top.y < -30.0 { return false; }
    let down = |d: f32| top - Vec3::Y * d;
    soft(l.ground_at(down(0.25))) && soft(l.ground_at(down(DEEP))) && l.solid(down(0.3)) && l.solid(down(DEEP)) && l.solid(down(DEEP + 0.4))
        && !l.solid(top + Vec3::Y * 0.5) && !l.solid(top + Vec3::Y * 1.3) && (!open || l.normal(top.x, top.z).y > 0.82)
}

/// The chest of a chunk, if it has one.
pub fn in_chunk(land: &Land, cx: i32, cz: i32) -> Option<Chest> {
    let key = candidate(land.atlas.seed, cx, cz)?;
    if cx.abs().max(cz.abs()) > 6000 { return None; }
    let (lucky, by) = (number(land.atlas.seed, cx, cz) % ODDS == 0, (key >> 24) % BESIDE == 0);
    let l = &bare(land); let (x0, z0) = (cx as f32 * CHUNK, cz as f32 * CHUNK);
    // Is any of it within a walker's or a diver's reach at all.
    let (mut high, mut dry) = (f32::MIN, false);
    for j in 0..4 { for i in 0..4 { let h = l.height(x0 + (i as f32 + 0.5) * 16.0, z0 + (j as f32 + 0.5) * 16.0); high = high.max(h); dry |= h > 0.3; } }
    if high < -28.0 { return None; }
    let inside = |p: Vec3| p.x >= x0 && p.x < x0 + CHUNK && p.z >= z0 && p.z < z0 + CHUNK;
    let chest = |top: Vec3, place: Place, n: u64| Chest { id: key, top, yaw: unit(key, 900 + n) * TAU, place };
    // Beside something: a few paces off it, the first place round it that will do.
    let beside = |at: Vec3, off: f32, place: Place, n: u64| -> Option<Chest> {
        (0..16u64).find_map(|k| {
            let a = unit(key, n * 32 + k) * TAU; let r = off + 0.5 + 1.6 * unit(key, n * 32 + k + 16); let (x, z) = (at.x + a.cos() * r, at.z + a.sin() * r);
            let y = if place == Place::Cave { l.floor_under(vec3(x, at.y + 1.2, z), 3.5)? } else { l.height(x, z) };
            let top = vec3(x, y, z);
            ((y - at.y).abs() < 3.0 && inside(top) && good(l, top, place != Place::Cave, true)).then(|| chest(top, place, n))
        })
    };
    if by {
        let mut found: [Option<Chest>; 4] = [None; 4];
        // What was put by in the caves and spilled from the wrecks marks them.
        for (n, f) in l.finds(cx, cz).iter().filter(|f| f.kind == FindKind::Cache).enumerate().take(4) {
            let (slot, place) = if l.in_cave(f.pos + Vec3::Y * 0.6) { (2, Place::Cave) } else if f.pos.y < -1.0 { (3, Place::Wreck) } else { (0, Place::Ruin) };
            if found[slot].is_none() { found[slot] = beside(f.pos, 1.2, place, 10 + n as u64); }
        }
        for (n, s) in l.scatter(cx, cz).iter().enumerate() {
            let (slot, place) = match s.kind {
                Scatter::StandingStone => (1, Place::Stone), Scatter::Statue | Scatter::Colossus | Scatter::Column | Scatter::BrokenColumn => (0, Place::Statue), Scatter::Temple => (0, Place::Ruin),
                Scatter::HulkBow | Scatter::HulkMid | Scatter::LinerBow | Scatter::MastWreck | Scatter::Barge => (3, Place::Wreck), _ => continue };
            if found[slot].is_none() { found[slot] = beside(s.pos, s.solid.max(0.4), place, 40 + (n as u64 & 31)); }
        }
        // Which of them this chunk likes best is its own; the rest in turn.
        let first = (key >> 8) as usize % 4;
        if let Some(c) = (0..4).find_map(|k| found[(first + k) % 4]) { return Some(c); }
    }
    if !lucky { return None; }
    // Nothing to bury it beside: a beach, or soft ground above the shore, or the sand under shallow water.
    let spot = |k: u64| { let (x, z) = (x0 + unit(key, 200 + k) * CHUNK, z0 + unit(key, 300 + k) * CHUNK); vec3(x, l.height(x, z), z) };
    let tops: Vec<Vec3> = (0..40).map(spot).collect();
    let pick = |place: Place, fits: &dyn Fn(Vec3) -> bool| tops.iter().copied().find(|t| fits(*t) && good(l, *t, true, false)).map(|t| chest(t, place, 3));
    if dry { if let Some(c) = pick(Place::Beach, &|t| t.y > 0.45 && t.y < 2.8 && l.ground_at(t - Vec3::Y * 0.25) == Ground::Sand).or_else(|| pick(Place::Ground, &|t| t.y > 0.45 && t.y < 7.0)) { return Some(c); } }
    // Under water only one such chunk in three has one: the sea is wide, and a chest there is a long look.
    if (key >> 32) % 3 != 0 { return None; }
    pick(Place::Seabed, &|t| t.y < -1.2 && t.y > -9.0).or_else(|| pick(Place::Seabed, &|t| t.y <= -9.0 && t.y > -22.0))
}
