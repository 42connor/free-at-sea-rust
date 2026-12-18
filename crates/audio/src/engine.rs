//! What drives you, by the craft: the TypeScript game's motorMix (audio.ts), each with its own sums, and the water down
//! the hull. The note climbs by four fifths of itself from idle to flat out.
use crate::dsp::*;
use fas_core::ids::VesselId;

/// Two waves under a low-pass, a roar, a hiss, a thin whine, and a throb over the whole.
#[derive(Clone, Copy)]
struct Tune { square: bool, pitch: f32, under: f32, cutoff: f32, body: f32, roar: f32, roar_hz: f32, roar_q: f32, hiss: f32, hiss_hz: f32, whine: f32, whine_hz: f32, beat: f32, depth: f32, /// How much it knocks, once for each firing: a diesel's thud.
    knock: f32, knock_hz: f32, /// Water down the hull at full speed.
    wash: f32 }
const QUIET: Tune = Tune { square: false, pitch: 50.0, under: 25.0, cutoff: 800.0, body: 0.0, roar: 0.0, roar_hz: 400.0, roar_q: 0.7, hiss: 0.0, hiss_hz: 3200.0, whine: 0.0, whine_hz: 1000.0, beat: 0.0, depth: 0.0, knock: 0.0, knock_hz: 0.0, wash: 0.05 };
fn tune(id: VesselId, on: f32, speed: f32) -> Tune {
    let up = 1.0 + 0.8 * on;
    let old = |base: f32, cutoff: f32, body: f32| Tune { square: true, pitch: base * up, under: base * 0.5 * up * 1.01, cutoff, body: body * on, ..QUIET };
    // What burns is never quite silent while somebody is at the helm.
    let idle = 0.25 + 0.75 * on;
    match id {
        // An electric outboard sings, thin and quiet.
        VesselId::Skiff => Tune { whine: 0.006 * on, whine_hz: 680.0 * up, wash: 0.05, ..old(170.0, 420.0 + 900.0 * on, 0.014) },
        VesselId::Tug => Tune { body: 0.05 * idle, knock: 0.16 * idle, knock_hz: 7.5 + 13.0 * on, roar: 0.012 * on, roar_hz: 260.0, wash: 0.07, ..old(46.0, 420.0 + 900.0 * on, 0.05) },
        // Only the wind and the water: the sails themselves are single sounds.
        VesselId::Sailboat => Tune { wash: 0.085, ..QUIET },
        VesselId::Jetski => Tune { body: 0.034 * idle, roar: 0.022 * on, roar_hz: 1100.0 + 700.0 * on, knock: 0.04 * idle, knock_hz: 24.0 + 40.0 * on, wash: 0.07, ..old(124.0, 700.0 + 1900.0 * on, 0.034) },
        VesselId::Speedboat => Tune { body: 0.045 * idle, roar: 0.018 * on, roar_hz: 320.0 + 300.0 * on, knock: 0.07 * idle, knock_hz: 14.0 + 30.0 * on, wash: 0.09, ..old(72.0, 420.0 + 1300.0 * on, 0.045) },
        VesselId::Sub => Tune { whine: 0.003 * on, whine_hz: 410.0 * up, wash: 0.03, ..old(38.0, 260.0 + 260.0 * on, 0.06) },
        VesselId::Hover => Tune { square: true, pitch: 92.0 * up, under: 46.0 * up * 1.01, cutoff: 500.0 + 900.0 * on, body: 0.03 * idle, roar: 0.03 * idle, roar_hz: 380.0 + 500.0 * on, hiss: 0.022 * idle, beat: 14.0 + 16.0 * on, depth: 0.22, wash: 0.03, ..QUIET },
        VesselId::Srn6 => Tune { square: true, pitch: 64.0 * up, under: 128.0 * up, cutoff: 600.0 + 1000.0 * on, body: 0.03 * idle, roar: 0.04 * idle, roar_hz: 420.0 + 500.0 * on, roar_q: 0.6, hiss: 0.026 * idle, hiss_hz: 3000.0, whine: 0.009 * idle, whine_hz: 1700.0 + 900.0 * on, beat: 9.0 + 6.0 * on, depth: 0.2, wash: 0.03, ..QUIET },
        // A radial: two saws a few cycles apart, and the exhausts' throb quickening as it opens up.
        VesselId::Plane | VesselId::Mbr2 => { let k = if id == VesselId::Plane { 1.0 } else { 0.86 }; Tune { pitch: 58.0 * up * k, under: 58.0 * 1.05 * up * k, cutoff: 380.0 + 900.0 * on, body: 0.045 * idle, roar: 0.02 * on, roar_hz: 300.0 + 300.0 * on, roar_q: 0.8, beat: (7.0 + 9.0 * on) * k, depth: 0.3, knock: 0.05 * idle, knock_hz: (9.0 + 12.0 * on) * k, ..QUIET } }
        VesselId::Be12 => Tune { square: true, pitch: 70.0 * up, under: 70.0 * 2.01 * up, cutoff: 700.0 + 1400.0 * on, body: 0.035 * idle, roar: 0.03 * idle, roar_hz: 900.0 + 700.0 * on, roar_q: 0.6, whine: 0.009 * idle, whine_hz: 1500.0 + 900.0 * on, beat: 3.2, depth: 0.12, ..QUIET },
        VesselId::Be200 => Tune { pitch: 55.0 * up, under: 110.0 * up, cutoff: 300.0 + 500.0 * on, body: 0.012 * idle, roar: 0.15 * idle, roar_hz: 700.0 + 1100.0 * on, roar_q: 0.5, hiss: 0.012 * on, hiss_hz: 4500.0, whine: 0.01 * idle, whine_hz: 2400.0 + 1600.0 * on, ..QUIET },
        // Eight of them, slowly beating against one another.
        VesselId::Lun => Tune { pitch: 45.0 * up, under: 45.0 * 1.5 * up, cutoff: 260.0 + 400.0 * on, body: 0.022 * idle, roar: 0.2 * idle, roar_hz: 450.0 + 800.0 * on, roar_q: 0.35, hiss: 0.016 * on, hiss_hz: 3800.0, whine: 0.006 * idle, whine_hz: 2100.0 + 1300.0 * on, beat: 0.6, depth: 0.08, wash: 0.06, ..QUIET },
        VesselId::Blimp | VesselId::V6 => { let k = if id == VesselId::V6 { 0.85 } else { 1.0 }; Tune { pitch: 40.0 * up * k, under: 60.0 * up * 1.004 * k, cutoff: 240.0 + 260.0 * on, body: 0.04 * idle, roar: 0.012 * on + 0.02 * speed, roar_hz: 220.0, beat: 1.1 + 1.8 * on, depth: 0.3, wash: 0.0, ..QUIET } }
        // On wheels: a four-stroke, small or large, and no water about it.
        VesselId::Rover | VesselId::Quad | VesselId::Truck => { let k = match id { VesselId::Quad => 1.5, VesselId::Truck => 0.62, _ => 1.0 }; Tune { body: 0.045 * idle, roar: 0.016 * on, roar_hz: 280.0 + 260.0 * on, knock: 0.08 * idle, knock_hz: (11.0 + 26.0 * on) * k, wash: 0.0, ..old(64.0 * k, 400.0 + 1200.0 * on, 0.045) } }
        // The burner roars while it burns, and there is no other sound up there.
        VesselId::Balloon => Tune { roar: 0.22 * on, roar_hz: 520.0, roar_q: 0.4, hiss: 0.05 * on, hiss_hz: 2600.0, wash: 0.0, ..QUIET },
    }
}

#[derive(Clone, Copy)]
struct Motor { id: VesselId, on: f32, speed: f32, level: Glide, phase: [f32; 4], body: Glide, roar: Glide, hiss: Glide, whine: Glide, knock: Glide, wash: [Glide; 2], low: Svf, low2: Svf, band: [Svf; 2], high: Svf, hull: [Svf; 2], thud: Svf, ring: f32, lap: Drift }
impl Motor {
    fn new(id: VesselId) -> Self { let g = Glide::default(); Self { id, on: 0.0, speed: 0.0, level: g, phase: [0.5, 0.5, 0.0, 0.0], body: g, roar: g, hiss: g, whine: g, knock: g, wash: [g; 2], low: Svf::ZERO, low2: Svf::ZERO, band: [Svf::ZERO; 2], high: Svf::ZERO, hull: [Svf::ZERO; 2], thud: Svf::ZERO, ring: 0.0, lap: Drift::new(0.5) } }
}
/// The craft at whose helm you are; the last one dies away as the next takes over.
pub struct Engines { slots: [Option<Motor>; 2], rate: f32 }
impl Engines {
    pub fn new(rate: f32) -> Self { Self { slots: [None; 2], rate } }
    pub fn run(&mut self, want: Option<(VesselId, f32, f32)>, rng: &mut Rng, out: &mut [Buf; 2]) {
        let dt = BLOCK as f32 / self.rate;
        if let Some((id, ..)) = want {
            if !self.slots.iter().flatten().any(|m| m.id == id) {
                let free = self.slots.iter().position(|m| m.is_none());
                // Both still dying away: the new one waits a moment for the quieter.
                if let Some(i) = free { self.slots[i] = Some(Motor::new(id)); }
            }
        }
        for slot in &mut self.slots {
            let Some(m) = slot else { continue };
            let mine = want.filter(|w| w.0 == m.id);
            let (on, speed) = mine.map_or((0.0, 0.0), |w| (unit(w.1.abs()), unit(w.2.abs())));
            // Weight: it takes a moment to wind up, and longer to run down.
            m.on += (on - m.on) * share(dt, if on > m.on { 0.45 } else { 0.8 });
            m.speed += (speed - m.speed) * share(dt, 0.6);
            m.level.toward(if mine.is_some() { 1.0 } else { 0.0 }, share(dt, if mine.is_some() { 0.3 } else { 0.5 }));
            if mine.is_none() && m.level.v < 0.0008 { *slot = None; continue; }
            let t = tune(m.id, m.on, m.speed);
            let s = share(dt, 0.08);
            m.body.toward(t.body, s);
            m.roar.toward(t.roar, s);
            m.hiss.toward(t.hiss, s);
            m.whine.toward(t.whine, s);
            m.knock.toward(t.knock, s);
            let lap = 0.7 + 0.5 * m.lap.tick(dt, rng, (0.3, 1.2), 0.4);
            let wash = t.wash * m.speed * m.speed.sqrt();
            m.wash[0].toward(wash * lap, s);
            m.wash[1].toward(wash * (1.75 - lap), s);
            m.low.set(t.cutoff, 0.7, self.rate);
            m.low2.set(t.cutoff * 1.6, 0.6, self.rate);
            for b in &mut m.band { b.set(t.roar_hz, t.roar_q, self.rate); }
            m.high.set(t.hiss_hz, 0.6, self.rate);
            for (c, h) in m.hull.iter_mut().enumerate() { h.set(520.0 + 900.0 * m.speed + 60.0 * c as f32, 0.5, self.rate); }
            m.thud.set(82.0 + 26.0 * m.on, 3.5, self.rate);
            let (d0, d1, dw, db, dk) = (t.pitch / self.rate, t.under / self.rate, t.whine_hz / self.rate, t.beat / self.rate, t.knock_hz / self.rate);
            let die = (-1.0 / (0.014 * self.rate)).exp();
            for i in 0..BLOCK {
                let a = saw(m.phase[0], d0);
                let b = if t.square { square(m.phase[1], d1) } else { saw(m.phase[1], d1) };
                m.phase[0] = wrap(m.phase[0] + d0);
                m.phase[1] = wrap(m.phase[1] + d1);
                let body = m.low.low((a + b) * m.body.next());
                let body = m.low2.low(body);
                let sing = sine(m.phase[2]) * m.whine.next();
                m.phase[2] = wrap(m.phase[2] + dw);
                let throb = if db > 0.0 { let v = 1.0 - t.depth * (0.5 + 0.5 * sine(m.phase[3])); m.phase[3] = wrap(m.phase[3] + db); v } else { 1.0 };
                // Each firing a push on the hull, never quite as hard as the last.
                let mut kick = 0.0;
                if dk > 0.0 { if db <= 0.0 { m.phase[3] += dk; if m.phase[3] >= 1.0 { m.phase[3] -= 1.0; m.ring = 1.0 + 0.3 * rng.white(); } } else if rng.f() < dk { m.ring = 1.0; } kick = m.ring * (0.7 + 0.3 * rng.white()); m.ring *= die; }
                let thud = m.thud.band(kick) * m.knock.next();
                let (wl, wr) = (rng.white(), rng.white());
                let (roar, hiss) = (m.roar.next(), m.hiss.next());
                let mid = (body + thud) * throb + sing;
                let spray = m.high.high(wl) * hiss;
                let lv = m.level.next();
                out[0][i] += lv * (mid + spray + m.band[0].band(wl) * roar * throb + m.hull[0].band(wl) * m.wash[0].next());
                out[1][i] += lv * (mid + spray + m.band[1].band(wr) * roar * throb + m.hull[1].band(wr) * m.wash[1].next());
            }
            if m.ring < 1e-9 { m.ring = 0.0; }
            for f in [&mut m.low, &mut m.low2, &mut m.high, &mut m.thud] { f.rest(); }
            for f in m.band.iter_mut().chain(&mut m.hull) { f.rest(); }
        }
    }
}
