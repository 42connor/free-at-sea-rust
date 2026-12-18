//! The ground's height by rule, after terrain/field.ts: everything is a profile of how far inland a point is, and noise.
//! Plain sums of the place and the plan, quick enough to ask at every corner of a mesh.
use super::{hash::*, plan::*};
use crate::ids::SeaId;

/// What the top is of, where it is not what height and slope alone would make it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stuff { Plain, Lava, Crater, Marble, Ice, Lime, Basalt, Granite, Pumice }
/// What one look at the ground found out.
#[derive(Clone, Copy, Debug)]
pub struct Probe {
    pub h: f32,
    /// Metres inland (under 0: out to sea), and whose coast it is.
    pub e: f32, pub isle: i16,
    /// 0 a beach to 1 a cliffed coast, how much of it is reef, how still the water is behind one, how wide the beach.
    pub cliff: f32, pub reef: f32, pub still: f32, pub beach: f32,
    pub stuff: Stuff, pub much: f32,
    /// Ground afloat over the ground: its top and its underside (the same where there is none).
    pub slab: bool, pub top: f32, pub under: f32,
}
/// Where an edge of floating ground is drawn in to.
pub const PINCH: f32 = -0.6;
struct In { i: u16, e: f32, lx: f32, lz: f32, q: f32, tn: f32, cf: f32, inner: bool }

impl Tower {
    /// How far inside its wall a point is (metres, under 0 outside), and how tall it stands there.
    #[inline] pub fn inland(&self, x: f32, z: f32) -> (f32, f32) {
        let (dx, dz) = (x - self.x, z - self.z);
        let (ax, az) = ((dx * self.cos + dz * self.sin) / self.stretch, -dx * self.sin + dz * self.cos);
        let d = (ax * ax + az * az).sqrt(); let k = 1.0 / self.r.max(7.0);
        let lobes = 1.0 + vn(x * k * 1.5, z * k * 1.5, self.seed) * 0.15 + vn(x * 0.36, z * 0.36, self.seed + 1) * (0.7 / self.r).min(0.09);
        if self.ring > 0.0 { let tall = 0.62 + 0.5 * vn(x * 0.03, z * 0.03, self.seed + 5).abs().min(1.0) + 0.2 * vn(x * 0.09, z * 0.09, self.seed + 6); (self.r * lobes - (d - self.ring).abs(), self.h * tall) } else { (self.r * lobes - d, self.h) }
    }
    /// Its height at a point, if it is there at all.
    #[inline] fn top(&self, x: f32, z: f32) -> Option<f32> {
        let (dx, dz) = (x - self.x, z - self.z); let b = self.bound() + 30.0;
        if dx * dx + dz * dz > b * b { return None; }
        let (e, tall) = self.inland(x, z);
        if e <= 0.0 { return Some(-3.0 + e * if self.rock == Rock::Ice { 2.6 } else { 1.5 } + if e < -2.0 { vn(x * 0.3, z * 0.3, self.seed + 2) * 1.1 } else { 0.0 }); }
        let spire = self.cap < -0.6; let w = (1.6 + tall * 0.085).min(self.r * if spire { 0.3 } else { 0.55 }); let share = if spire { 0.34 } else { 0.64 + 0.2 * self.cap };
        let mut h = if e < w { let t = e / w; mix(-3.0, tall * share, t * (1.2 - 0.2 * t)) } else {
            let t = c01((e - w) / (self.r - w).max(0.5)); let u = 1.0 - t;
            let dome = 1.0 - u * u; let table = 1.0 - u * u * u * u * u; let cap = if self.cap < 0.0 { mix(dome, t, -self.cap) } else { mix(dome, table, self.cap) };
            tall * (share + (1.0 - share) * cap)
        };
        // Joints down the walls, ledges along the beds, and a broken crown.
        if self.rock != Rock::Ice {
            let joint = smooth(0.86, 0.98, 1.0 - vn(x * 0.16, z * 0.16, self.seed + 3).abs()); h -= joint * tall * 0.1 * smooth(0.0, w, e);
            h = mix(h, terrace(h, 5.0 + (self.seed % 5) as f32, 0.35), 0.42 * smooth(4.0, 14.0, h));
            h += (vn(x * 0.19, z * 0.19, self.seed + 4) * 2.6 + vn(x * 0.5, z * 0.5, self.seed + 7) * 0.7) * smooth(w * 0.6, w * 1.8, e) * (tall * 0.03).min(1.0);
        } else { h += vn(x * 0.22, z * 0.22, self.seed + 4) * tall * 0.05 * smooth(0.0, w, e); }
        Some(h)
    }
}

impl Sea {
    #[inline] fn inland(&self, i: u16, x: f32, z: f32) -> In {
        let s = &self.isles[i as usize]; let (dx, dz) = (x - s.x, z - s.z);
        let (lx, lz) = ((dx * s.cos + dz * s.sin) / s.stretch, -dx * s.sin + dz * s.cos);
        let d = (lx * lx + lz * lz).sqrt(); let tn = turn(lz, lx);
        let k = tn * 128.0; let n = (k as usize).min(127); let cf = mix(s.coast[n], s.coast[n + 1], k - n as f32); let rad = s.r * cf;
        let (mut e, mut inner) = (rad - d, false);
        if s.ringed() {
            let mut w = s.ring * (1.0 + 0.3 * vn(lx * 0.016, lz * 0.016, s.seed + 41)); inner = d < rad;
            for g in &s.gaps { let a = wrapped(tn - g[0]) / g[1]; w -= (s.ring * 1.2 + 20.0) / (1.0 + a * a * a * a) * g[2]; }
            e = w - (d - rad).abs();
            // The lake's way out to the sea.
            if s.style == Style::Wall && lx > 0.0 { e = e.min((lz + vn(lx * 0.008, 3.0, s.seed + 43) * 46.0).abs() - 40.0); }
        }
        In { i, e, lx: lx / s.r, lz: lz / s.r, q: d / rad.max(1.0), tn, cf: cf - 1.0, inner }
    }
    /// How cliffed a coast is here.
    fn cliffed(&self, a: &In, x: f32, z: f32) -> f32 {
        let s = &self.isles[a.i as usize];
        let mut c = match s.style {
            Style::Cay | Style::Atoll | Style::Coast | Style::Mud | Style::Bank | Style::Floe | Style::Raft => return 0.0,
            Style::Berg => return 1.0,
            Style::Crescent => if a.inner { 0.95 } else { 0.25 + 0.5 * vn(x * 0.011, z * 0.011, s.seed + 9) },
            Style::Cone => 0.0,
            Style::Rock => 0.62 + 0.6 * vn(x * 0.02, z * 0.02, s.seed + 9),
            Style::Wall => smooth(0.1, 0.6, vn(x * 0.009, z * 0.009, s.seed + 9)),
            Style::Hill => { let (dx, dz) = (x - s.x, z - s.z); let l = (dx * dx + dz * dz).sqrt().max(1.0); let open = smooth(0.0, 0.8, -(dx * self.wind.x + dz * self.wind.y) / l);
                (smooth(0.4, 0.95, s.rug) * (0.35 + 0.35 * open + 1.6 * a.cf + 0.5 * vn(x * 0.0075, z * 0.0075, s.seed + 9))) * 1.9 - 0.45 }
        };
        for k in &s.cliffs { let d = wrapped(a.tn - k[0]) / k[1]; c += k[2] * 1.3 / (1.0 + d * d * d * d); }
        c01(c - 1.4 * smooth(0.04, 0.22, -a.cf))
    }
    /// The land `e` metres in from its coast.
    #[allow(clippy::too_many_arguments)]
    fn land(&self, a: &In, e: f32, cliff: f32, beach: f32, x: f32, z: f32, pr: &mut Probe) -> f32 {
        let s = &self.isles[a.i as usize]; let sd = s.seed;
        let detail = (vn(x * 0.11, z * 0.11, sd + 19) * 0.4 + vn(x * 0.31, z * 0.31, sd + 23) * 0.13) * smooth(0.0, 18.0, e);
        let t0 = c01(e / beach.max(5.0)); let berm = 1.75 * (1.0 - (1.0 - t0) * (1.0 - t0));
        let creek = |from: f32, to: f32| { let c = crease(x * 0.0125, z * 0.0125, sd + 29); smooth(0.9, 0.975, c) * (1.0 - smooth(from, to, e)) };
        match s.style {
            Style::Mud => { let t = c01(e / 34.0); return 1.15 * (1.0 - (1.0 - t) * (1.0 - t)) * (0.75 + 0.4 * vn(x * 0.05, z * 0.05, sd + 3)) + detail * 0.7 - creek(1e5, 2e5) * 3.6 * smooth(0.0, 12.0, e) + 0.05; }
            Style::Berg => return berg(s, e, x, z),
            Style::Cone => {
                // The fire mountain: a cone that steepens upward, valleys down its sides, a crater, and old lava run to the sea.
                let u = 1.0 - a.q.min(1.0); let rc = s.ring; let (ux, uz) = (a.lx / a.q.max(0.02), a.lz / a.q.max(0.02));
                let cone = |u: f32| s.peak * u * (0.22 + 0.93 * u * u.sqrt());
                let rim = cone(1.0 - rc); let mut h = cone(u);
                let valley = crease(ux * 3.6, uz * 3.6, sd + 3); let fine = crease(ux * 8.5, uz * 8.5, sd + 4);
                let mid = smooth(0.03, 0.3, u) * (1.0 - smooth(0.55, 1.0 - rc, u));
                h -= mid * s.peak * (0.1 * smooth(0.55, 1.0, valley) + 0.045 * smooth(0.5, 1.0, fine));
                h += eroded(x * 0.02, z * 0.02, sd + 5, 4) * (h * 0.2).min(7.0);
                let notch = 0.1 * vn(ux * 1.4 + 7.0, uz * 1.4, sd + 6);
                if a.q < rc * 1.02 { let k = a.q / rc; h = rim * (0.8 + 0.2 * k * k * k) - s.peak * 0.13 * (1.0 - k * k) + rim * notch * k; pr.stuff = Stuff::Crater; pr.much = smooth(0.75, 0.35, k); } else if a.q < 0.5 { h += rim * notch * smooth(0.5, rc, a.q); }
                if s.peak > 100.0 { for k in &s.cliffs { let wide = k[1] * (1.0 + 0.9 * a.q * a.q); let d = (wrapped(a.tn - k[0]) + 0.012 * vn(a.q * 7.0, k[0] * 9.0, sd + 8)) / wide; let l = smooth(1.0, 0.72, d.abs()) * smooth(rc, rc + 0.12, a.q); if l > 0.0 { h += l * (2.6 + 1.6 * vn(x * 0.06, z * 0.06, sd + 10)); pr.stuff = Stuff::Lava; pr.much = l; } } }
                let ramp = mix(smooth(beach * 0.5, beach + 22.0, e), smooth(0.0, 5.0, e), cliff);
                return (berm * (1.0 - cliff * 0.6)).max(h * ramp + cliff * 4.0 * smooth(0.0, 4.0, e)) + detail + 0.03;
            }
            _ => {}
        }
        let half = if s.ringed() { s.ring } else { s.r * 0.75 };
        let t = c01(e / half); let round = 1.0 - (1.0 - t) * (1.0 - t); let sharp = t * t.sqrt();
        let low = matches!(s.style, Style::Cay | Style::Atoll);
        let mut body = s.peak * mix(round, sharp, s.rug) * if s.hills.is_empty() { 0.95 } else { 0.3 };
        for k in &s.hills { let (hx, hz) = ((a.lx - k[0]) / k[3], (a.lz - k[1]) / k[3]); let d = hx * hx + hz * hz; if d < 1.0 { let u = 1.0 - d; body += k[2] * u * u * (0.55 + 0.45 * u) * smooth(0.0, s.r * 0.3, e); } }
        if s.style == Style::Coast { body *= smooth(50.0, 190.0, e); body += 0.6 * smooth(5.0, 60.0, e); }
        if !low {
            if s.style == Style::Wall { let ridge = ridged(x * 0.0085, z * 0.0085, sd + 3); body *= (0.3 + 0.95 * ridge * ridge) * (1.0 + 0.3 * vn(a.tn * 9.0, 1.0, sd + 4)); body += body * 0.16 * vn(x * 0.03, z * 0.03, sd + 6); }
            else { body *= 0.74 + 0.42 * ridged(x * (0.9 / s.r) + 3.0, z * (0.9 / s.r), sd + 3); }
            body += eroded(x * 0.017, z * 0.017, sd + 5, 4) * (body * 0.34).min(9.0);
            let gully = smooth(0.8, 0.98, crease(x * 0.0105 + 3.1, z * 0.0105 - 1.7, sd + 9)); body -= gully * (0.35 + 0.65 * s.rug) * (body * 0.34).min(12.0) * smooth(8.0, 50.0, e);
            let beds = s.rug * 0.6 * smooth(16.0, 40.0, body); if beds > 0.02 { body = mix(body, terrace(body + vn(x * 0.013, z * 0.013, sd + 15) * 4.0, 7.0 + s.rug * 4.0, 0.45), beds); }
        }
        let mut h = {
            let ramp = mix(smooth(beach * 0.4, beach + 14.0 + s.r * 0.16, e), smooth(0.0, 6.0, e), cliff);
            // A cliff lifts the land behind it, less and less inland: a headland, not a table.
            let high = (s.peak * 0.55).min(6.0 + s.rug * 30.0) * (0.75 + 0.45 * vn(x * 0.011, z * 0.011, sd + 11)); let face = 2.2 + high * 0.14 * (1.0 + 0.5 * vn(x * 0.09, z * 0.09, sd + 13));
            let lift = if cliff > 0.0 { let l = cliff * high * smooth(0.0, 1.0, e / face * 0.8 + 0.1) * (1.0 - 0.7 * smooth(15.0, (half * 0.8).max(40.0), e)); mix(l, terrace(l, 4.5, 0.4), 0.35) } else { 0.0 };
            (berm * (1.0 - cliff * 0.6)).max(body * ramp + lift * smooth(0.0, 1.5, e))
        };
        if low || s.rug < 0.35 { h += (1.0 - cliff) * smooth(beach * 0.5, beach + 8.0, e) * (1.0 - smooth(beach + 30.0, beach + 90.0, e)) * (ridged(x * 0.028, z * 0.019, sd + 17) * 2.6 - 0.7); }
        if s.style == Style::Coast { h -= creek(70.0, 230.0) * 4.2 * smooth(-4.0, 14.0, e); }
        h + detail + 0.03
    }
    /// The ground under the water, `o` metres out from the land.
    fn seaward(&self, o: f32, cliff: f32, x: f32, z: f32, floor: f32) -> f32 {
        let d = &self.dial; let sd = self.seed; let far = (o - d.shelf_w * 1.3).max(0.0);
        if o > 60.0 && far > 0.0 && -o * 0.12 < floor && -4.2 - (o - 35.0) * mix(0.42, 1.4, cliff) < floor && 9.0 - d.shelf - o * 0.03 - far * d.drop < floor { return floor; }
        let coast = (-o * mix(0.12, 1.1, cliff)).min(-4.2 - (o - 35.0) * mix(0.42, 1.4, cliff));
        let edge = d.shelf_w * (0.85 + 0.45 * vn(x * 0.0062, z * 0.0062, sd + 29)) * (1.0 - 0.5 * cliff);
        let past = (o - edge).max(0.0);
        let mut shelf = -d.shelf + vn(x * 0.019, z * 0.019, sd + 31) * 2.3 + vn(x * 0.07, z * 0.07, sd + 32) * 0.6 - o * 0.03 - past * d.drop;
        if past > 0.0 && d.rug > 0.25 { shelf = mix(shelf, terrace(shelf, 8.0, 0.3), 0.6 * smooth(-0.1, 0.6, vn(x * 0.018, z * 0.018, sd + 34))) + vn(x * 0.045, z * 0.045, sd + 33) * 2.4 * smooth(0.0, 14.0, past); }
        coast.max(shelf).max(floor)
    }
    /// A lagoon behind a reef: its flat and crest, the passes through it, and the drop outside.
    fn reefed(&self, o: f32, x: f32, z: f32, base: f32, pr: &mut Probe) -> f32 {
        let (k, sd) = (self.dial.reef, self.seed); if k <= 0.01 || o > 260.0 { return base; }
        let wide = k * (20.0 + 34.0 * (1.0 - self.dial.rug)) * (0.9 + 0.5 * vn(x * 0.0058, z * 0.0058, sd + 37)); let crest = 36.0 + wide; let flat = 12.0 + 12.0 * k;
        let pass = smooth(0.82, 0.95, crease(x * 0.0085 + 5.3, z * 0.0085 + 2.1, sd + 41));
        let high = -1.0 - pass * 8.5 + vn(x * 0.09, z * 0.09, sd + 43) * 0.45; let d = o - crest; let mut h = base;
        let mut reef = if d < -flat { high - 1.8 - (-flat - d) * 0.55 } else if d < 0.0 { high - 1.8 * (-d / flat) } else { high - d * 0.75 };
        if d > 0.0 { reef -= vn(x * 0.13, z * 0.13, sd + 47).max(0.0) * (d / 10.0).min(1.0) * 4.0; }
        if o < crest - flat {
            let bommie = heads(x, z, sd + 59, 0.4) * smooth(24.0, 36.0, o);
            h = h.max(mix(-7.4 + vn(x * 0.035, z * 0.035, sd + 53) * 1.1, -1.6, bommie)); let still = smooth(0.0, 12.0, o) * k; pr.still = still; pr.reef = bommie;
        }
        if reef > h { h = reef; pr.reef = smooth(-17.0, -5.0, reef) * (1.0 - pass * 0.8) * k.sqrt(); }
        h
    }
    /// Everything about the ground at a point of this sea (its own metres), over an open floor at `floor`.
    pub fn probe(&self, x: f32, z: f32, floor: f32) -> Probe {
        let d2 = x * x + z * z; let mut floor = floor;
        let mut pr = Probe { h: floor, e: -1e3, isle: -1, cliff: 0.0, reef: 0.0, still: 0.0, beach: 0.0, stuff: Stuff::Plain, much: 0.0, slab: false, top: PINCH, under: PINCH };
        if d2 > 1450.0 * 1450.0 { return pr; }
        match self.id { SeaId::Maelstrom => { floor -= 120.0 * smooth(260.0, 40.0, d2.sqrt()); pr.h = floor; } SeaId::Drowned => city(self, x, z, floor, &mut pr), _ => {} }
        let cell = self.cell(x, z); if cell.isles.is_empty() && cell.towers.is_empty() { return pr; }
        if !cell.isles.is_empty() {
            // Warped a little, so no coast runs true.
            let sd = self.seed; let (wx, wz) = (x + vn(x * 0.0078, z * 0.0078, sd + 1) * 15.0 + vn(x * 0.034, z * 0.034, sd + 4) * 3.4, z + vn(x * 0.0078 + 9.2, z * 0.0078 - 4.4, sd + 2) * 15.0 + vn(x * 0.034 + 5.1, z * 0.034, sd + 6) * 3.4);
            let mut had: [In; 6] = [const { In { i: 0, e: -1e9, lx: 0.0, lz: 0.0, q: 0.0, tn: 0.0, cf: 0.0, inner: false } }; 6]; let mut n = 0; let (mut best, mut at, mut all) = (-1e9f32, 0, -1e9f32);
            for &i in &cell.isles {
                let s = &self.isles[i as usize];
                match s.style {
                    Style::Floe | Style::Raft => { if pr.slab { continue; } let b = s.r * s.stretch * 1.6 + 8.0; let (dx, dz) = (x - s.x, z - s.z); if dx * dx + dz * dz < b * b { let a = if s.style == Style::Floe { self.inland(i, x, z) } else { self.inland(i, wx, wz) }; self.afloat(&a, wx, wz, &mut pr); } }
                    Style::Berg if self.dial.slabs => { if !pr.slab { let a = self.inland(i, wx, wz); self.afloat(&a, x, z, &mut pr); } }
                    Style::Bank => { let a = self.inland(i, wx, wz); self.bank(&a, x, z, floor, &mut pr); }
                    _ => { let a = self.inland(i, wx, wz); if n < 6 && (n == 0 || a.e > best - 90.0) { all = if n == 0 { a.e } else { smax(all, a.e, 24.0) }; if a.e > best { best = a.e; at = n; } had[n] = a; n += 1; } }
                }
            }
            if n > 0 {
                let a = &had[at]; let s = &self.isles[a.i as usize]; let cliff = self.cliffed(a, x, z); let cove = smooth(0.02, 0.2, -a.cf);
                pr.e = all; pr.isle = a.i as i16; pr.cliff = cliff;
                let beach = (s.beach * (1.0 + 0.5 * cove) + vn(x * 0.016, z * 0.016, sd + 5) * 5.0) * (1.0 - cliff); pr.beach = beach;
                let mut h;
                if all > 0.0 {
                    h = -1e9; let lift = all - best;
                    for (k, b) in had[..n].iter().enumerate() { let e = b.e + lift; if e <= 0.0 { continue; } let c = if k == at { cliff } else { self.cliffed(b, x, z) }; let v = self.land(b, e, c, beach, x, z, &mut pr); h = if h < -1e8 { v } else { smax(h, v, 3.0) }; }
                    if s.style == Style::Crescent { pr.stuff = Stuff::Basalt; }
                } else {
                    let o = -all; h = if s.style == Style::Berg { (-3.0 - o * 2.4).max(-60.0 - (o - 24.0) * 0.8).max(floor) } else { self.seaward(o, cliff, x, z, floor) };
                    if a.inner { h = h.max(match s.style { Style::Atoll => -8.0, Style::Crescent => -(s.r * 0.11).clamp(7.0, 18.0), _ => floor } + vn(x * 0.04, z * 0.04, sd + 7) * 0.8); if s.style == Style::Atoll { pr.still = smooth(0.0, 10.0, o); let b = heads(x, z, sd + 59, 0.4) * smooth(14.0, 24.0, o); if b > 0.0 { h = h.max(mix(h, -1.7, b)); pr.reef = b; } } else { pr.still = 0.7; } }
                    else if s.style != Style::Berg { h = self.reefed(o, x, z, h, &mut pr); }
                    if o > 1.0 { let w = vn(x * 0.11, z * 0.11, sd + 8); h += (w * 0.22 + (x * 0.9 + z * 0.5 + w * 4.0).sin() * 0.05) * smooth(1.0, 9.0, o); }
                }
                if h > pr.h { pr.h = h; if s.style == Style::Berg { pr.stuff = Stuff::Ice; pr.much = 1.0; } } else { pr.reef = 0.0; }
            }
        }
        for &i in &cell.towers {
            let t = &self.towers[i as usize];
            if let Some(h) = t.top(x, z) && h > pr.h { let m = smooth(0.0, 1.0, h - pr.h); pr.h = h; pr.stuff = match t.rock { Rock::Lime => Stuff::Lime, Rock::Basalt => Stuff::Basalt, Rock::Granite => Stuff::Granite, Rock::Ice => Stuff::Ice }; pr.much = m; pr.reef *= 1.0 - m; }
        }
        if d2 > 1250.0 * 1250.0 { pr.h = mix(pr.h, floor, smooth(1250.0, 1450.0, d2.sqrt())); }
        pr
    }
    /// Ground afloat: a floe, a raft of pumice, a berg.
    fn afloat(&self, a: &In, x: f32, z: f32, pr: &mut Probe) {
        let e = a.e; if e <= 0.0 { if e > -60.0 { pr.e = pr.e.max(e); } return; }
        let s = &self.isles[a.i as usize]; let sd = s.seed; pr.slab = true; pr.e = e; pr.isle = a.i as i16; pr.cliff = 1.0;
        match s.style {
            Style::Floe => { pr.top = 0.85 + vn(x * 0.12, z * 0.12, sd) * 0.25 + 0.5 * smooth(0.9, 0.99, crease(x * 0.07, z * 0.07, sd + 1)); pr.top = pr.top.min(PINCH + e * 1.1); pr.under = (-2.6f32).max(PINCH - e * 1.5); pr.stuff = Stuff::Ice; pr.much = 1.0; }
            Style::Berg => { pr.top = berg(s, e, x, z).max(PINCH + e.min(1.4)); pr.under = -4.0 - s.peak * 1.7 * smooth(0.0, 34.0, e) + vn(x * 0.03, z * 0.03, sd + 2) * 3.0; pr.stuff = Stuff::Ice; pr.much = 1.0; }
            _ => {
                let mut h = 0.5 + 1.4 * smooth(0.0, 9.0, e); let mut hill = 0.0; for k in &s.hills { let (hx, hz) = ((a.lx - k[0]) / k[3], (a.lz - k[1]) / k[3]); let d = hx * hx + hz * hz; if d < 1.0 { hill += k[2] * (1.0 - d) * (1.0 - d); } }
                h += (hill * (0.8 + 0.3 * ridged(x * 0.012, z * 0.012, sd + 3)) + s.peak * 0.16) * smooth(6.0, 12.0 + s.r * 0.5, e) + (vn(x * 0.05, z * 0.05, sd + 4) * 0.7 + vn(x * 0.17, z * 0.17, sd + 5) * 0.25) * smooth(2.0, 14.0, e);
                pr.top = h.min(PINCH + e * 0.62); pr.under = -2.4 - (4.0 + s.peak * 0.8) * smooth(0.0, 30.0, e) - ridged(x * 0.045, z * 0.045, sd + 6) * 3.4 * smooth(1.0, 14.0, e); pr.under = pr.under.max(PINCH - e * 1.4); pr.beach = 9.0; pr.cliff = 0.0; pr.stuff = Stuff::Pumice; pr.much = smooth(11.0, 4.0, e);
            }
        }
    }
    /// A drowned hill with a flat top.
    fn bank(&self, a: &In, x: f32, z: f32, floor: f32, pr: &mut Probe) {
        let s = &self.isles[a.i as usize]; let sd = s.seed; let o = -a.e;
        // Too far down its side to come through the floor, whatever the noise says.
        if o > 14.0 && 5.0 - s.peak - o * 0.16 - (o - 14.0) * self.dial.drop * 0.8 + 2.0 < pr.h.max(floor) { return; }
        let mut h = -s.peak + vn(x * 0.03, z * 0.03, sd + 3) * (0.8 + 1.2 * s.rug).min(s.peak * 0.3);
        if o > 0.0 { h -= o * 0.16 + (o - 14.0).max(0.0) * self.dial.drop * 0.8; if o > 14.0 { h = mix(h, terrace(h, 9.0, 0.35), 0.5 * smooth(-0.1, 0.6, vn(x * 0.021, z * 0.021, sd + 6))) + vn(x * 0.04, z * 0.04, sd + 4) * 2.0 * smooth(14.0, 30.0, o); } }
        if h <= pr.h.max(floor) { return; }
        let heads = if s.peak > 5.0 && a.e > -30.0 && self.id != SeaId::Graveyard { heads(x, z, sd + 5, 0.45) * smooth(-30.0, -2.0, a.e) } else { 0.0 };
        pr.h = h + heads * (s.peak * 0.4).min(4.5); pr.e = pr.e.max(-12.0 - o.max(0.0)); pr.isle = a.i as i16; pr.stuff = Stuff::Plain; pr.much = 0.0;
        pr.reef = if matches!(self.id, SeaId::Blue | SeaId::HighSeas) { (0.35 + 0.65 * heads) * smooth(40.0, 0.0, o) * smooth(-45.0, -22.0, pr.h) } else { heads };
    }
}
#[inline] fn wrapped(t: f32) -> f32 { if t > 0.5 { t - 1.0 } else if t < -0.5 { t + 1.0 } else { t } }
/// A tabular berg: a sheer side, a top with a lean to it, and crevasses.
fn berg(s: &Isle, e: f32, x: f32, z: f32) -> f32 {
    let face = 2.5 + s.peak * 0.09; let top = s.peak * (0.9 + 0.12 * vn(x * 0.008, z * 0.008, s.seed + 3)) + vn(x * 0.035, z * 0.035, s.seed + 4) * 1.2 + ((x - s.x) * s.cos + (z - s.z) * s.sin) * s.peak * 0.18 / s.r;
    let crack = smooth(0.965, 0.995, crease(x * 0.011, z * 0.011, s.seed + 5)); let t = c01(e / face);
    mix(-3.0, top, t * (1.25 - 0.25 * t)) - crack * s.peak * 0.4 * smooth(face, face + 8.0, e) + smooth(face, face + 20.0, e) * 1.2
}
/// The drowned city: a temple mount, terraces going down from it, an avenue, and blocks of roofless houses.
fn city(sea: &Sea, x: f32, z: f32, floor: f32, pr: &mut Probe) {
    let (cx, cz) = (x - sea.face.x * CITY, z - sea.face.y * CITY); let (u, v) = (cx * sea.face.x + cz * sea.face.y, -cx * sea.face.y + cz * sea.face.x);
    let sd = sea.seed; let m = u.abs().max(v.abs()) + vn(u * 0.02, v * 0.02, sd + 3) * 2.0 * smooth(60.0, 200.0, u.abs().max(v.abs())); if m > 330.0 { return; }
    const STEPS: [(f32, f32); 4] = [(34.0, -8.0), (84.0, -14.0), (160.0, -20.0), (262.0, -27.0)];
    let mut h = STEPS[0].1; for k in 1..4 { h = mix(h, STEPS[k].1, smooth(STEPS[k - 1].0, STEPS[k - 1].0 + 1.6, m)); }
    h = mix(h, floor, smooth(262.0, 300.0, m)); let mut marble = 1.0 - smooth(255.0, 285.0, m);
    let avenue = v.abs() < 9.0 && u < 0.0;
    if avenue { let mut y = STEPS[0].1; for k in 1..4 { y = mix(y, STEPS[k].1, c01((m - STEPS[k - 1].0 + 1.0) / 17.0)); } if m < 262.0 { h = terrace(y, 0.5, 0.5).max(h.min(y)); } }
    else if m > 92.0 && m < 256.0 && !(0.0..10.0).contains(&(m - 152.0)) {
        // Streets a few metres wide between blocks; each house a plinth and what is left of its walls.
        let p = 27.0; let (bu, bv) = (fl(u / p), fl(v / p)); let (fu, fv) = (u - bu as f32 * p, v - bv as f32 * p); let r = unit(bu, bv, sd + 5);
        let mu = u.abs().max(v.abs()); let whole = (fu - 13.5).abs().max((fv - 13.5).abs()); let edge = ((mu - 160.0).abs()).min((mu - 84.0).abs());
        if r > 0.16 && whole < 9.5 && edge > 20.0 { h += 0.9; let cross = r > 0.6 && (fu - 13.5).abs() < 1.2; let door = (fv - 13.5).abs() < 2.0 && fu < 13.5; if (whole > 7.4 || cross) && !door { h += (1.5 + 6.5 * unit(bu, bv, sd + 6)) * c01(0.75 + 0.7 * vn(x * 0.11, z * 0.11, sd + 7)); } }
        else if whole < 12.0 && r <= 0.16 { h -= 1.2; }
    }
    // Sand has come in over it, more toward the edge.
    let sand = STEPS[3].1 + 1.2 + vn(x * 0.016, z * 0.016, sd + 8) * 3.0; let h = h + vn(x * 0.2, z * 0.2, sd + 9) * 0.1; if m > 190.0 && sand > h && sand - h < 4.0 && !avenue { marble *= 1.0 - smooth(0.2, 1.2, sand - h); pr.h = sand; } else { pr.h = h; }
    if pr.h < floor { pr.h = floor; marble = 0.0; }
    pr.stuff = Stuff::Marble; pr.much = marble; pr.e = -40.0; pr.still = 0.4;
}
