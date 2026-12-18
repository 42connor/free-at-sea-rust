//! Where the seas lie, from the world's seed. The map is a grid of hexagons SEA_APART across with the home sea in the
//! middle one and every other in one near it, each nudged off its centre a little. The seas are dealt out at random and
//! then moved about until they make sense (a search that only ever counts in whole numbers, so that every machine
//! makes the same map of a seed):
//!  - waters that meet are never more than a step apart in warmth (ice, cool, warm, the volcano);
//!  - it grows colder to the north: the Ice Field lies north of every other charted sea;
//!  - a mythical sea is never next to home, and lies against the sea its finding is told by (if that is home, one beyond);
//!  - and the whole is as close round home as that allows.
use super::{Family, SEA_APART, spec};
use crate::{ids::SeaId, math::Rng};
use glam::{Vec2, vec2};

const N: usize = SeaId::COUNT;
const RINGS: i32 = 4;
const SIDE: i32 = 2 * RINGS + 1;
const CELLS: usize = (SIDE * SIDE) as usize;
const NUDGE: i32 = 90;
/// What breaking a rule costs: more than all the wants together.
const RULE: i32 = 4000;
const EMPTY: u8 = u8::MAX;
/// The sea each mythical one lies against, as the line it is found by tells it.
pub const ANCHOR: [(SeaId, SeaId); 4] = [(SeaId::Cathedral, SeaId::Ice), (SeaId::Graveyard, SeaId::Blue), (SeaId::Drift, SeaId::Volcano), (SeaId::Drowned, SeaId::Glow)];
type Cell = (i32, i32);
pub fn warmth(id: SeaId) -> i32 { match (id, spec::family(id)) { (SeaId::Volcano, _) => 3, (_, Family::Lagoon) => 2, (_, Family::HighSeas) => 1, (_, Family::North) => 0 } }
fn steps(a: Cell, b: Cell) -> i32 { let (q, r) = (a.0 - b.0, a.1 - b.1); (q.abs() + r.abs() + (q + r).abs()) / 2 }
fn slot(c: Cell) -> Option<usize> { (c.0.abs() <= RINGS && c.1.abs() <= RINGS).then(|| ((c.0 + RINGS) * SIDE + c.1 + RINGS) as usize) }

struct Table { on: [u8; CELLS], at: [Cell; N] }
impl Table {
    /// Whether two seas' waters meet: no third's middle is nearer the point half way between theirs than they are,
    /// however much empty sea there is between them.
    fn meet(&self, a: Cell, b: Cell) -> bool {
        // The square of a way across the grid, in cells.
        let long = |q: i32, r: i32| q * q + q * r + r * r;
        let across = long(a.0 - b.0, a.1 - b.1);
        across == 1 || !self.at.iter().any(|c| long(2 * c.0 - a.0 - b.0, 2 * c.1 - a.1 - b.1) < across)
    }
    fn cost(&self, home: SeaId, lean: &[i32; N]) -> i32 {
        let mut sum = 0;
        let mut touched = [false; N];
        for (i, &a) in SeaId::ALL.iter().enumerate() {
            let (ca, wa) = (self.at[i], warmth(a));
            let out = steps(ca, (0, 0));
            sum += out * out * if spec::mythical(a) { 4 } else { 9 } + lean[i] * (2 * ca.0 + ca.1);
            if spec::mythical(a) && a != home && out < 2 { sum += RULE; }
            for (j, &b) in SeaId::ALL.iter().enumerate().skip(i + 1) {
                let (cb, wb) = (self.at[j], warmth(b));
                if steps(ca, cb) == 1 { touched[i] = true; touched[j] = true; }
                if (wa - wb).abs() > 1 && self.meet(ca, cb) { sum += RULE; }
                // How many rows the colder of the two lies too far south.
                let south = if wa < wb { ca.1 - cb.1 } else { cb.1 - ca.1 };
                if wa != wb { sum += (south + 1).max(0) * 6 * (wa - wb).abs(); }
            }
        }
        let ice = self.at[SeaId::Ice as usize].1;
        for &s in SeaId::ALL {
            let row = self.at[s as usize].1;
            let wrong = match s { SeaId::Ice => false, SeaId::Cathedral => row > ice, _ if spec::mythical(s) => false, _ if warmth(s) > 1 => row <= ice, _ => row < ice };
            if wrong { sum += RULE; }
        }
        // Against home itself would be too near: two off, then.
        for (a, b) in ANCHOR { if steps(self.at[a as usize], self.at[b as usize]) != if b == home { 2 } else { 1 } { sum += RULE; } }
        sum + touched.iter().filter(|t| !**t).count() as i32 * RULE
    }
}

/// One deal of the seas, moved about until it settles, and how many rules it still breaks.
fn deal(home: SeaId, rng: &mut Rng) -> (Table, i32) {
    let mut cells: Vec<Cell> = (-RINGS..=RINGS).flat_map(|q| (-RINGS..=RINGS).map(move |r| (q, r))).filter(|&c| c != (0, 0) && steps(c, (0, 0)) <= RINGS).collect();
    for i in (1..cells.len()).rev() { cells.swap(i, rng.below(i + 1)); }
    let mut t = Table { on: [EMPTY; CELLS], at: [(0, 0); N] };
    let others: Vec<SeaId> = SeaId::ALL.iter().copied().filter(|&s| s != home).collect();
    for (&s, &c) in others.iter().zip(&cells) { t.at[s as usize] = c; if let Some(n) = slot(c) { t.on[n] = s as u8; } }
    if let Some(n) = slot((0, 0)) { t.on[n] = home as u8; }
    // Which way each sea would rather lie, so that no two seeds settle alike.
    let mut lean = [0; N];
    for l in &mut lean { *l = rng.below(13) as i32 - 6; }
    let mut cost = t.cost(home, &lean);
    const TURNS: i32 = 9000;
    for n in 0..TURNS {
        let a = *rng.pick(&others) as u8;
        let to = *rng.pick(&cells);
        let from = t.at[a as usize];
        let (Some(i), Some(j)) = (slot(from), slot(to)) else { continue };
        let there = t.on[j];
        if there == a { continue; }
        let put = |t: &mut Table, here: u8, away: u8| {
            t.on[i] = here; t.on[j] = away;
            if here != EMPTY { t.at[here as usize] = from; }
            if away != EMPTY { t.at[away as usize] = to; }
        };
        put(&mut t, there, a);
        let new = t.cost(home, &lean);
        // Worse is borne at first, a little (and a rule broken now and then), and not at all by the end.
        let left = TURNS * 4 / 5 - n;
        let bear = if left > 0 { 160 * left / TURNS + if rng.below(60) == 0 { RULE } else { 0 } } else { 0 };
        if new - cost <= rng.below(bear as usize + 1) as i32 { cost = new; } else { put(&mut t, a, there); }
    }
    (t, (cost + RULE / 2) / RULE)
}

pub fn lay(seed: u64, home: SeaId) -> Vec<(SeaId, Vec2)> {
    let mut rng = Rng::new(seed ^ 0xa71a5 ^ ((home as u64) << 40));
    let (mut best, mut broken) = deal(home, &mut rng);
    for _ in 0..12 {
        if broken <= 0 { break; }
        let (t, b) = deal(home, &mut rng);
        if b < broken { (best, broken) = (t, b); }
    }
    let mut out: Vec<(SeaId, Vec2)> = SeaId::ALL.iter().map(|&s| {
        let (q, r) = best.at[s as usize];
        let mut nudge = || (rng.below(2 * NUDGE as usize + 1) as i32 - NUDGE) as f32;
        let off = vec2(nudge(), nudge());
        (s, if s == home { Vec2::ZERO } else { vec2(SEA_APART * (q as f32 + r as f32 * 0.5), SEA_APART * 0.866_025_4 * r as f32).round() + off })
    }).collect();
    out.sort_by(|a, b| a.1.length_squared().total_cmp(&b.1.length_squared()));
    out
}
