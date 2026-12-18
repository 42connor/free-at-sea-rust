//! The fence: split posts and three rails of weathered timber, a metre high, and the same again for each time it has been
//! laid on itself (its mark: 0 one high, 2 and 3). Its posts stand on the very ends of its line and go down into the
//! earth, so fences in a row share a post, a corner has one, and a line over uneven ground shows no gap under it.
use super::*;
/// Which step of the ladder each takes at each distance.
const STEPS: &Steps = &[[0, 4, 9], [0, 4, 9], [0, 4, 9]];
/// How far the posts go into the ground.
pub const SUNK: f32 = 0.5;
pub fn add(l: &mut Library) { make(l, jobs(), STEPS); }
fn jobs() -> Vec<Job> {
    [0u8, 2, 3].into_iter().map(|m| Job { names: vec![Name::Part(PartId::Fence, 0, m)], far: [12.0, 40.0, 260.0], most: [260 * m.max(1) as usize, 90 * m.max(1) as usize, 60], unit: 1.0, ground: true, draw: Box::new(move |p| p.at(spin(90.0), |p| fence(p, m.max(1)))) }).collect()
}
fn fence(p: &mut P, high: u8) {
    let (top, z) = (high as f32, E);
    let post = wood(c::DRIFT_DK);
    p.keep(|p| p.both(|p, s| p.block(vec3(s * E, (top + 0.1 - SUNK) / 2.0, z), vec3(0.14, top + 0.1 + SUNK, 0.14), 0.02, post.tone(0.9))));
    if p.lod > 1 {
        // From far off: the rails of each metre as one board.
        for k in 0..high { p.keep(|p| p.span(vec3(-E, k as f32 + 0.22, z - 0.02), vec3(E, k as f32 + 0.9, z + 0.02), 0.0, wood(c::DRIFT).tone(0.86))); }
        return;
    }
    for k in 0..high as usize { for (n, y) in [0.25f32, 0.55, 0.85].into_iter().enumerate() {
        // Split rails: none quite level, none quite the colour of the next.
        let i = k * 3 + n;
        let dip = (chance(i, 7) - 0.5) * 0.04;
        let (a, b) = (vec3(-E + 0.05, k as f32 + y + dip, z), vec3(E - 0.05, k as f32 + y - dip, z));
        p.keep(|p| p.beam(a, b, 0.05, 0.1, 0.012, wood(c::DRIFT).tone(grain(i + 3, 0.8, 1.04))));
    } }
    // A cap on each post, and a peg through at each rail.
    p.both(|p, s| p.block(vec3(s * E, top + 0.13, z), vec3(0.18, 0.05, 0.18), 0.015, wood(c::DRIFT).tone(1.05)));
    if p.lod == 0 { for k in 0..high { for y in [0.25f32, 0.55, 0.85] { p.both(|p, s| p.near(|p| p.block(vec3(s * (E - 0.01), k as f32 + y, z + 0.075), vec3(0.03, 0.03, 0.02), 0.0, wood(c::LARCH_DK)))); } } }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn lib() -> Library { let mut l = Library::default(); add(&mut l); l }
    #[test]
    fn sound() { let l = lib(); look::sound(&jobs(), STEPS, &l, |_| false); }
    #[test] #[ignore]
    fn steps() { look::steps("FENCE", &jobs()); }
    /// It stands on its edge, reaches both ends of it and its top is as high as it was laid.
    #[test]
    fn as_high_as_laid() {
        let l = lib();
        for (m, high) in [(0u8, 1.0f32), (2, 2.0), (3, 3.0)] {
            for (mesh, _) in &l.models[l.get(Name::Part(PartId::Fence, 0, m)).0 as usize].lods {
                let (lo, hi) = mesh.bounds();
                assert!((hi.x - E).abs() < 0.1 && lo.x > E - 0.1 && (lo.z + E).abs() < 0.12 && (hi.z - E).abs() < 0.12, "{m}: {lo} {hi}");
                assert!(hi.y > high - 0.2 && hi.y < high + 0.25 && lo.y < -0.3, "{m}: {lo} {hi}");
            }
        }
    }
}
