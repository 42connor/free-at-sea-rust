//! The hand before the eyes and what it holds, in the eye's own space: +x ahead, +y up, +z right.
use crate::eye::{AT_EYE, Eye, bob};
use fas_core::{body::Mode, game::Game, ids::Tool, math::{PI, ease, lerp, smoothstep}, village::Look};
use fas_draw::{DrawList, Instance, NO_SHADOW};
use fas_models::{Library, Name, people};
use glam::{Mat4, Quat, Vec3, vec3};

/// How each thing is carried: where the fist is, how far the tool is tipped up from straight ahead, and turned in.
fn held(t: Tool) -> (Vec3, f32, f32) {
    match t {
        Tool::Hand => (vec3(0.42, -0.30, 0.26), 0.0, 0.0),
        Tool::Knife => (vec3(0.44, -0.25, 0.22), 0.35, 0.25),
        Tool::Spear => (vec3(0.36, -0.24, 0.25), 0.06, 0.06),
        Tool::Net => (vec3(0.52, -0.16, 0.27), 0.0, 0.2),
        Tool::Telescope => (vec3(0.42, -0.28, 0.22), 0.5, 0.35),
        Tool::Torch => (vec3(0.50, -0.26, 0.28), 1.25, 0.1),
        Tool::Lamp => (vec3(0.50, -0.16, 0.27), 0.0, 0.1),
        Tool::Shovel | Tool::Pick => (vec3(0.48, -0.30, 0.22), 0.62, 0.22),
        Tool::Drill | Tool::Dredge => (vec3(0.48, -0.27, 0.20), 0.02, 0.06),
        Tool::Horn => (vec3(0.44, -0.27, 0.22), 0.6, 0.5),
        Tool::Bow => (vec3(0.56, -0.17, 0.20), 0.0, 0.12),
        Tool::Crossbow => (vec3(0.42, -0.23, 0.17), 0.03, 0.05),
        // (CHARACTER) Anything newer is carried as a pick is, until its maker says otherwise.
        #[allow(unreachable_patterns)] _ => (vec3(0.48, -0.30, 0.22), 0.62, 0.22),
    }
}

/// Things with a long handle take the other hand too: how far along it from the fist, metres.
fn second(t: Tool) -> Option<f32> {
    match t {
        Tool::Spear => Some(0.34),
        Tool::Shovel | Tool::Pick => Some(0.3),
        Tool::Drill | Tool::Dredge => Some(0.24),
        _ => (t.id() == "axe").then_some(0.26),
    }
}
/// A torch's flame: the fire's own, small, never still.
pub fn flame(t: f32) -> Mat4 {
    let h = 0.40 + 0.04 * (t * 13.0).sin() + 0.03 * (t * 23.7).sin();
    Mat4::from_rotation_y(t * 2.1) * Mat4::from_scale(vec3(0.36, h, 0.36))
}

#[derive(Default)]
pub struct Hand {
    swing: f32,
    shown: f32,
    tool: Option<Tool>,
    /// 1 as something is taken, to 0: the fist goes out and comes back.
    reach: f32,
    wet: f32,
    /// How far up an empty hand is.
    busy: f32,
    clock: f32,
    /// Where the light in the hand burns, in the eye's space.
    pub flame: Option<Vec3>,
    /// On hands and feet on a steep face: 0 to 1.
    crawl: f32,
}
impl Hand {
    /// The hand goes out for something.
    pub fn take(&mut self) { self.reach = 1.0; }
    pub fn tick(&mut self, g: &Game, dt: f32) {
        self.clock = (self.clock + dt) % 3600.0;
        self.swing += (g.body.swing.clamp(0.0, 1.0) - self.swing) * ease(dt, 0.035);
        self.reach = (self.reach - dt * 2.4).max(0.0);
        self.wet += (if g.body.wet { 1.0 } else { 0.0 } - self.wet) * ease(dt, 0.2);
        // Put down and taken up: the old goes below the view before the new comes.
        // On all fours the hands are on the ground: what was in them is put by.
        let away = matches!(g.body.mode, Mode::Helm(_) | Mode::Asleep) || g.third || g.body.climbing();
        self.crawl += (if g.body.climbing() && !g.third { 1.0 } else { 0.0 } - self.crawl) * ease(dt, 0.15);
        let want = if g.at >= 0 { Tool::Hand } else { g.body.tool };
        if self.tool != Some(want) || away {
            self.shown = (self.shown - dt * 6.0).max(0.0);
            if self.shown <= 0.0 { self.tool = Some(want); }
        } else { self.shown = (self.shown + dt * 4.5).min(1.0); }
    }
    pub fn draw(&mut self, g: &Game, e: &Eye, o: &crate::Options, lib: &Library, look: &Look, to: &mut DrawList) {
        self.flame = None;
        // Climbing on all fours: a hand, then the other, put up on the face before the eyes.
        if self.crawl > 0.02 && e.back < 0.3 {
            for (k, side) in [1.0f32, -1.0].into_iter().enumerate() {
                let a = g.body.stride + PI * k as f32;
                let at = vec3(0.40 + 0.05 * a.cos(), -0.30 + 0.10 * a.cos() + 0.04 * (-a.sin()).max(0.0) - 0.4 * (1.0 - self.crawl), 0.25 * side * (o.aspect / 1.5).clamp(0.45, 1.0));
                let fist = Quat::from_rotation_y(-0.5 * side) * Quat::from_rotation_z(1.0) * Quat::from_rotation_x(-0.5 * side);
                to.push(lib.get(Name::Hand), Instance::new(Mat4::from_rotation_translation(fist, at)).tinted(people::skin(look)).flag(NO_SHADOW));
            }
        }
        let Some(tool) = self.tool else { return };
        if self.shown <= 0.0 || e.back > 0.3 || g.scope > AT_EYE { return; }
        let b = &g.body;
        let (mut at, mut tip, mut turned) = held(tool);
        let mut roll = 0.0;
        let s = self.swing;
        match tool {
            Tool::Spear => at += vec3(0.34, 0.07, -0.06) * s,
            Tool::Drill | Tool::Dredge => {
                at += vec3(0.04, 0.07, -0.06) * s;
                if s > 0.05 { at += vec3((self.clock * 71.0).sin(), (self.clock * 83.0).sin(), 0.0) * 0.004; }
            }
            Tool::Knife => { at += vec3(0.10, 0.05, -0.16) * s; turned += 0.9 * s; }
            Tool::Net => { at += vec3(0.16, 0.10, -0.14) * s; turned += 0.5 * s; }
            Tool::Shovel => { at += vec3(0.16, -0.03, -0.07) * s; tip -= 1.15 * s; }
            Tool::Pick => { at += vec3(0.02, 0.16, -0.05) * s; tip += 0.75 * s; }
            // A light swung at something goes out and down across the view; the fist turns over with it.
            Tool::Torch => { let beat = (s * PI).sin(); at += vec3(0.20, 0.02, -0.20) * beat; tip -= 0.9 * beat; turned += 0.5 * beat; }
            Tool::Horn => { at += vec3(-0.06, 0.20, -0.16) * s; tip += 0.3 * s; }
            _ if tool.id() == "axe" => { let beat = (s * PI).sin(); at += vec3(0.04, 0.20, -0.06) * s + vec3(0.14, -0.10, -0.06) * beat; tip += 0.9 * s - 0.6 * beat; }
            _ => { at += vec3(0.16, 0.08, -0.12) * s; tip -= 0.3 * s; }
        }
        // An empty hand hangs out of sight, and comes up only for something to do.
        if tool == Tool::Hand {
            let busy = s.max((self.reach * PI).sin()).clamp(0.0, 1.0);
            self.busy += (busy - self.busy) * 0.2;
            if self.busy < 0.02 { return; }
            at += vec3(0.10, -0.30 * (1.0 - self.busy), 0.04);
        }
        at += vec3(0.16, 0.06, -0.10) * (self.reach * PI).sin().max(0.0);
        // Raised to the eye, and drawn out on the way.
        let up = smoothstep(0.0, AT_EYE, g.scope);
        if tool == Tool::Telescope { at = at.lerp(vec3(0.36, -0.03, 0.02), up); tip = lerp(tip, 0.0, up); turned *= 1.0 - up; } else { at.y -= 0.5 * up; }
        // The stride, the lag behind a turn, the breath; and in the water a slow float and the stroke.
        let (rise, side) = bob(b.stride);
        let k = e.sway * o.bob;
        at += vec3(0.0, rise * 0.010, side * 0.013) * k;
        at += vec3(0.0, -e.turning.1 * 0.010, -e.turning.0 * 0.013);
        roll += e.turning.0 * 0.03;
        at.y += 0.003 * (self.clock * 1.3).sin() + 0.015 * self.wet * (self.clock * 1.1).sin();
        if b.mode == Mode::Swim && b.pace > 0.2 && s < 0.05 {
            let (a, k) = (b.stride, if tool == Tool::Hand { 1.0 } else { 0.35 });
            at += vec3(0.16 * a.cos(), 0.10 * a.sin(), 0.05 * a.sin()) * k;
            roll += 0.5 * a.cos() * k;
        }
        at.y -= 0.45 * (1.0 - self.shown) * (1.0 - self.shown);
        // On a narrow screen the hand comes in from the side.
        at.z *= (o.aspect / 1.5).clamp(0.45, 1.0);
        let fist = Quat::from_rotation_y(turned * 0.5 + 0.18) * Quat::from_rotation_z(0.30 + 0.35 * tip.min(0.7)) * Quat::from_rotation_x(roll);
        to.push(lib.get(Name::Hand), Instance::new(Mat4::from_rotation_translation(fist, at)).tinted(people::skin(look)).flag(NO_SHADOW));
        if tool == Tool::Hand { return; }
        // What hangs from the fist hangs plumb, whatever the eye does.
        let q = if matches!(tool, Tool::Lamp | Tool::Net) { Quat::from_rotation_z(-b.pitch + 0.05 * (self.clock * 1.7).sin()) * Quat::from_rotation_x(0.1 * k * side + roll) } else { Quat::from_rotation_y(turned) * Quat::from_rotation_z(tip) * Quat::from_rotation_x(roll) };
        to.push(lib.get(Name::Tool(tool)), Instance::new(Mat4::from_rotation_translation(q, at)).flag(NO_SHADOW));
        // The other hand, further along the handle.
        if let Some(far) = second(tool) && !b.wet {
            let p = at + q * Vec3::X * far + vec3(0.0, -0.012, -0.03);
            to.push(lib.get(Name::Hand), Instance::new(Mat4::from_rotation_translation(Quat::from_rotation_y(turned * 0.5 - 0.5) * Quat::from_rotation_z(0.30 + 0.35 * tip.min(0.7)) * Quat::from_rotation_x(roll - 0.5), p)).tinted(people::skin(look)).flag(NO_SHADOW));
        }
        if b.lit { self.flame = Some(at + q * match tool { Tool::Torch => Vec3::X * 0.45, _ => Vec3::Y * -0.15 }); }
        // The flame stands up whichever way the torch leans.
        if b.lit && tool == Tool::Torch {
            let root = Mat4::from_rotation_translation(Quat::from_rotation_z(-b.pitch), at + q * Vec3::X * 0.33);
            to.push(lib.get(Name::Fire), Instance::new(root * flame(self.clock)).flag(NO_SHADOW));
        }
    }
}
