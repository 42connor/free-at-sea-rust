//! Finds how fine a picture this machine can keep up with, by how long its frames take. Goes down soon, and up only slowly and
//! never back to what was too much.
pub const SLOW: f32 = 1.0 / 47.0;
pub struct Governor { pub level: i8, most: i8, sum: f32, n: u32, best: f32, easy: f32, rest: f32 }
impl Governor {
    pub fn new(level: i8) -> Self { Self { level: level.clamp(0, 3), most: 3, sum: 0.0, n: 0, best: 1.0, easy: 0.0, rest: 4.0 } }
    /// Nothing is judged for a while: something is being made ready.
    pub fn wait(&mut self, seconds: f32) { self.rest = self.rest.max(seconds); self.sum = 0.0; self.n = 0; self.easy = 0.0; }
    /// One frame: the time since the last, and the work in it (seconds; the greater of the two processors'). True if the level changed.
    /// A frame the browser kept back says nothing: a very long one, or (when both processors' times are `known`) one that
    /// was long with little to do in it.
    pub fn frame(&mut self, dt: f32, work: f32, known: bool) -> bool {
        if !(dt <= 0.1) || known && dt > SLOW && work < dt * 0.5 { return false; }
        if self.rest > 0.0 { self.rest -= dt; return false; }
        self.sum += dt; self.n += 1;
        if self.sum < 3.0 { return false; }
        let mean = self.sum / self.n as f32; self.sum = 0.0; self.n = 0; self.best = self.best.min(mean);
        if mean > SLOW && self.level > 0 { self.most = self.level - 1; self.level -= 1; self.wait(3.0); return true; }
        // Keeps the screen's own pace with most of each frame to spare, for half a minute on end.
        if work > 0.0 && mean < self.best * 1.08 && work < mean * 0.4 { self.easy += 3.0; } else { self.easy = 0.0; }
        if self.easy >= 30.0 && self.level < self.most { self.level += 1; self.wait(4.0); return true; }
        false
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn run(g: &mut Governor, seconds: f32, dt: f32, work: f32) { for _ in 0..(seconds / dt) as u32 { g.frame(dt, work, true); } }
    #[test]
    fn slow_goes_down_and_stays_down() { let mut g = Governor::new(2); run(&mut g, 9.0, 1.0 / 25.0, 0.03); assert_eq!(g.level, 1); run(&mut g, 120.0, 1.0 / 60.0, 0.002); assert_eq!(g.level, 1); }
    #[test]
    fn easy_goes_up_once_it_is_sure() { let mut g = Governor::new(1); run(&mut g, 20.0, 1.0 / 60.0, 0.003); assert_eq!(g.level, 1); run(&mut g, 30.0, 1.0 / 60.0, 0.003); assert_eq!(g.level, 2); }
    #[test]
    fn one_long_frame_is_no_matter() { let mut g = Governor::new(2); run(&mut g, 6.0, 1.0 / 60.0, 0.012); g.frame(3.0, 3.0, true); run(&mut g, 6.0, 1.0 / 60.0, 0.012); assert_eq!(g.level, 2); }
    #[test]
    fn a_page_held_back_keeps_its_picture() { let mut g = Governor::new(2); run(&mut g, 60.0, 1.0 / 11.0, 0.004); run(&mut g, 60.0, 0.5, 0.004); assert_eq!(g.level, 2); }
}
