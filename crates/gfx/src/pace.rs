//! Holds the time a frame takes by drawing fewer pixels when it must, and more again when it can.
/// What the GPU may take of a sixtieth of a second, ms: above the first it drops, below the second it climbs.
const FULL: f32 = 12.8;
const EASY: f32 = 8.4;
pub struct Pace { pub scale: f32, gpu: f32, frame: f32, /// Seconds since the last change.
    since: f32, /// How long to hold before trying more pixels, when only the time between frames is known.
    hold: f32, climbed: bool }
impl Default for Pace { fn default() -> Self { Self { scale: 1.0, gpu: 0.0, frame: 16.0, since: 0.0, hold: 4.0, climbed: false } } }
impl Pace {
    pub fn gpu(&mut self, ms: f32) { self.gpu = if self.gpu == 0.0 { ms } else { self.gpu + (ms - self.gpu) * 0.12 }; }
    /// True when the scale has changed.
    pub fn step(&mut self, dt: f32, timed: bool) -> bool {
        // A long gap is a tab put away or a load, not a slow picture.
        if !(dt > 0.0 && dt < 0.25) { self.since = 0.0; return false; }
        self.since += dt; self.frame += (dt * 1e3 - self.frame) * 0.06;
        if self.since < 0.6 { return false; }
        let new = if timed {
            if self.gpu == 0.0 { return false; }
            if self.gpu > FULL { self.scale * (FULL * 0.85 / self.gpu).sqrt() }
            else if self.gpu < EASY && self.since > 2.0 { self.scale * (FULL * 0.8 / self.gpu.max(0.5)).sqrt().min(1.15) } else { return false }
        } else if self.frame > 21.5 {
            // More pixels were tried and were too many: wait longer before the next try.
            if self.climbed && self.since < 8.0 { self.hold = (self.hold * 2.0).min(90.0); }
            self.climbed = false; self.scale * 0.86
        } else if self.frame < 17.8 && self.since > self.hold { self.climbed = true; self.scale * 1.1 } else { return false };
        let new = new.clamp(0.45, 1.0);
        if (new / self.scale - 1.0).abs() < 0.04 && new != 1.0 || new == self.scale { return false; }
        // The time of the next frames is guessed from the pixels until it is known.
        self.gpu *= (new / self.scale).powi(2); self.scale = new; self.since = 0.0;
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settles_and_does_not_hunt() {
        for timed in [true, false] {
            // A GPU that needs 22 ms for all the pixels.
            let mut p = Pace::default(); let (mut changes, mut slow) = (0, 0);
            for i in 0..6000 {
                let ms = 3.0 + 19.0 * p.scale * p.scale; p.gpu(ms);
                // Without GPU times (a browser's canvas) only whole turns of the screen are seen: 20 ms of work shows as 33.
                let shown = if timed { ms.max(16.6) } else { (ms / 16.667).ceil() * 16.667 };
                let changed = p.step(shown * 1e-3, timed);
                if i > 1200 { changes += changed as u32; slow += (ms > 18.0) as u32; }
            }
            assert!(p.scale > 0.5 && changes < 12 && slow < 700, "{timed} {} {changes} {slow}", p.scale);
        }
    }
    /// So untimed frames of 18 to 21 ms are let be: a screen without fixed turns may rest there, short of 60 a second.
    #[test]
    fn a_fifty_hertz_screen_keeps_its_pixels() {
        let mut p = Pace::default();
        for _ in 0..6000 { p.step(0.020, false); }
        assert_eq!(p.scale, 1.0);
    }
}
