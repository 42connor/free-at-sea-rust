//! Everything that moves about the world and is drawn afresh each frame: boats, drones, finds, people, animals, legends, what is planted, fires.
use fas_core::{body::{EYE, Mode}, game::{Game, Target}, ids::*, math::{TAU, smoothstep}, vessel::{Vessel, spec}, village::{Look, Pose}};
use fas_draw::{Anim, DrawList, GHOST, Instance, LIT, ModelId, NO_SHADOW, turn};
use fas_models::{Library, Moves, Name, craft, flora, kit, life, people};
use glam::{Mat4, Quat, Vec3, vec2, vec3};

/// How far off a person is still posed, metres.
const PEOPLE: f32 = 160.0;

/// Numbers asked for over and over, looked up once.
pub struct Ids { species: Vec<ModelId>, finds: Vec<ModelId>, body: Vec<ModelId>, drone: ModelId, rotor: ModelId }
impl Ids {
    pub fn new(lib: &Library) -> Self {
        Self {
            species: Species::ALL.iter().map(|&s| lib.get(Name::Species(s))).collect(),
            finds: FindKind::ALL.iter().map(|&f| lib.get(Name::Find(f))).collect(),
            body: (0..64).map(|n| lib.get(Name::Body(n))).collect(),
            drone: lib.get(Name::Drone),
            rotor: lib.get(Name::DroneRotor),
        }
    }
}
/// Puts copies in the list, leaving out what is too far off to be drawn at all.
pub struct Put<'a> { pub lib: &'a Library, pub to: &'a mut DrawList, pub eye: Vec3, pub reach: f32 }
impl Put<'_> {
    pub fn all(&mut self, m: ModelId, i: Instance) { if i.pos().is_finite() { self.to.push(m, i); } }
    /// With its size, for how far it is drawn.
    pub fn near(&mut self, m: ModelId, i: Instance, scale: f32) {
        let far = self.lib.models.get(m.0 as usize).and_then(|m| m.lods.last()).map_or(0.0, |l| l.1) * scale.max(0.05) * self.reach * 1.1;
        if i.pos().distance_squared(self.eye) < far * far { self.to.push(m, i); }
    }
}

pub fn all(g: &Game, ids: &Ids, look: &Look, show_me: bool, put: &mut Put) {
    let t = g.time.rem_euclid(3600.0) as f32;
    let water = g.water();
    // ── Boats ──
    let lit = match &g.target { Some(Target::Boat(n)) => Some(*n as usize), _ => None };
    for (n, b) in g.fleet.boats.iter().enumerate() { vessel(b, lit == Some(n), put); }
    // ── Drones ──
    for (n, d) in g.works.drones.iter().enumerate() {
        let under = d.pos.y < water.height(d.pos.x, d.pos.z);
        let s = t * 1.7 + n as f32 * 2.1;
        let (tip, lean) = if d.working { (0.10 * (s * 5.0).sin(), 0.05 * (s * 4.1).sin()) } else { (0.04 * s.sin(), 0.03 * (s * 0.8).sin()) };
        let at = Mat4::from_rotation_translation(turn(d.yaw) * Quat::from_rotation_z(tip) * Quat::from_rotation_x(lean), d.pos + Vec3::Y * 0.04 * s.sin());
        put.near(ids.drone, Instance::new(at), 1.0);
        for r in kit::ROTORS { put.near(ids.rotor, Instance::new(at * Mat4::from_translation(r)).anim(Anim::SpinY, if under { 0.2 } else { 0.9 }, s), 1.0); }
    }
    // ── Finds ──
    let lit = match &g.target { Some(Target::Find(f)) => Some(f.id), _ => None };
    for f in g.finds_now() {
        if f.pos.distance_squared(put.eye) > 170.0 * 170.0 * put.reach { continue; }
        let a = ((f.id ^ f.id >> 17) as u32 & 1023) as f32 / 163.0;
        let i = if f.afloat {
            let (_, slope) = water.at(f.pos.x, f.pos.z);
            let lean = Quat::from_rotation_arc(Vec3::Y, fas_core::swell::normal(slope)) * Quat::from_rotation_x(0.07 * (t * 1.1 + a).sin());
            Instance::new(Mat4::from_rotation_translation(lean * turn(f.yaw + 0.25 * (t * 0.13 + a).sin()), f.pos + Vec3::Y * 0.02 * (t * 1.9 + a).sin()))
        } else { Instance::at(f.pos, f.yaw, 1.0) };
        let i = if lit == Some(f.id) { i.flag(LIT) } else { i };
        put.near(ids.finds[f.kind.n()], i, 1.0);
    }
    // ── People ──
    for p in &g.villages.people {
        if p.pos.distance_squared(put.eye) < PEOPLE * PEOPLE { person(ids, &p.look, p.pose, p.phase, Mat4::from_rotation_translation(turn(p.yaw), p.pos), put); }
    }
    if show_me { me(g, ids, look, t, put); }
    // What floats by the villages.
    for v in &g.villages.list {
        if v.pos.distance(vec2(put.eye.x, put.eye.z)) > 700.0 + v.radius { continue; }
        for p in v.props.iter().filter(|p| p.afloat) {
            let (h, slope) = water.at(p.pos.x, p.pos.z);
            let q = Quat::from_rotation_arc(Vec3::Y, fas_core::swell::normal(slope)) * turn(p.yaw);
            put.near(put.lib.get(Name::Prop(v.style, p.kind)), Instance::new(Mat4::from_scale_rotation_translation(p.scale, q, p.pos + Vec3::Y * h)).tinted(p.tint), p.scale.max_element());
        }
    }
    // ── Animals ──
    for a in &g.life.animals {
        let (kind, amp) = life::motion(a.species);
        let q = turn(a.yaw) * Quat::from_rotation_z(a.pitch) * Quat::from_rotation_x(a.roll);
        let i = Instance::new(Mat4::from_scale_rotation_translation(Vec3::splat(a.scale), q, a.pos)).anim(kind, amp * a.stroke.clamp(0.0, 1.0), a.phase.rem_euclid(TAU));
        // A jelly is glass: the water shows through it.
        let i = if matches!(a.species, Species::MoonJelly | Species::Stinger | Species::LionsMane) { i.alpha(0.5) } else { i };
        put.near(ids.species[a.species.n()], i, a.scale);
    }
    // ── Legends ──
    for l in &g.myths.limbs {
        let mut i = Instance::new(Mat4::from_scale_rotation_translation(Vec3::splat(l.scale), l.rot, l.pos));
        i.phase = l.phase;
        match (l.id, l.part) {
            (MythId::Selkie, 0) => i = i.anim(Anim::Swim, 0.5, l.phase),
            (MythId::Leviathan, 2) => i = i.anim(Anim::Fluke, 0.4, l.phase),
            (MythId::Dutchman, _) => i = i.alpha(0.85).flag(GHOST | NO_SHADOW),
            (MythId::StElmo, _) => i = i.flag(NO_SHADOW),
            _ => {}
        }
        put.all(put.lib.get(Name::Limb(l.id, l.part)), i);
    }
    // ── What was planted ──
    for (n, p) in g.planted.iter().enumerate() {
        let (yaw, k) = (n as f32 * 2.4, p.grown.clamp(0.0, 1.0));
        // A seedling for its first fifth, then the thing itself, small to full.
        let (name, s) = if k < 0.2 { (if p.under { Name::CoralFrag } else { Name::Sapling }, 0.6 + 2.0 * k) } else {
            let kind = match (p.under, p.kind % 3) { (false, 0) => Scatter::PalmTree, (false, 1) => Scatter::Broadleaf, (false, _) => Scatter::Shrub, (true, 0) => Scatter::Staghorn, (true, 1) => Scatter::FanCoral, (true, _) => Scatter::KelpPlant };
            (Name::Scatter(kind, (n % flora::variants(kind).max(1) as usize) as u8), 0.25 + 0.75 * smoothstep(0.2, 1.0, k))
        };
        put.near(put.lib.get(name), Instance::at(p.pos, yaw, s), s);
    }
    for f in &g.fires {
        let k = (f.1 / 15.0).clamp(0.4, 1.0);
        put.near(put.lib.get(Name::Fire), Instance::at(f.0, f.0.x * 3.1, 0.85 + 0.15 * k), 1.0);
    }
}

pub fn vessel(b: &Vessel, lit: bool, put: &mut Put) {
    let hull = Mat4::from_rotation_translation(b.rotation(), b.pos);
    let mark = |i: Instance| if lit { i.flag(LIT) } else { i };
    put.all(put.lib.get(Name::Vessel(b.id)), mark(Instance::new(hull)));
    for p in craft::pieces(b.id) {
        let q = match p.moves {
            Moves::Prop => Quat::from_rotation_x(b.prop),
            Moves::Rotor => Quat::from_rotation_y(b.prop),
            Moves::Rudder => Quat::from_rotation_y(b.rudder * 0.55),
            Moves::Boom => Quat::from_rotation_y(b.boom),
            Moves::Elevator => Quat::from_rotation_z((b.pitch * 1.4).clamp(-0.4, 0.4)),
        };
        put.all(put.lib.get(Name::VesselPiece(b.id, p.n)), mark(Instance::new(hull * Mat4::from_rotation_translation(q, p.pivot))));
    }
}
/// The pieces of a body that are its right hand, open and shut, as `people` numbers them.
const RIGHT: [u8; 2] = [18, 24];
/// Draws somebody; gives where their right hand has hold, against their feet.
fn person(ids: &Ids, look: &Look, pose: Pose, phase: f32, at: Mat4, put: &mut Put) -> Vec3 {
    let mut hold = vec3(0.3, 1.0, 0.25);
    for (n, m, tint) in people::pose(look, pose, phase) {
        if RIGHT.contains(&n) { hold = m.transform_point3(vec3(0.0, -0.07, 0.0)); }
        if let Some(&id) = ids.body.get(n as usize) { put.all(id, Instance::new(at * m).tinted(tint)); }
    }
    hold
}
/// The player, seen from outside.
fn me(g: &Game, ids: &Ids, look: &Look, t: f32, put: &mut Put) {
    let b = &g.body;
    let (pose, phase) = match b.mode {
        Mode::Helm(_) => (Pose::Helm, t),
        Mode::Asleep => (Pose::Lie, t),
        Mode::Tow => (Pose::Swim, t * 2.0),
        Mode::Swim => (Pose::Swim, if b.pace > 0.15 { b.stride } else { t * 1.4 }),
        Mode::Foot if b.swing > 0.05 => (Pose::Work, b.swing * std::f32::consts::PI),
        Mode::Foot if b.pace > 0.15 => (Pose::Walk, b.stride),
        Mode::Foot => (Pose::Stand, t),
    };
    let mut pose = pose;
    let mut at = Mat4::from_rotation_translation(turn(b.yaw), b.pos);
    if let Some((v, n)) = g.helm().and_then(|n| Some((g.fleet.boats.get(n as usize)?, n))) && let Some((e, q)) = g.fleet.helm_eye(n) {
        // With the hull however she lies; in a low seat they sit in it.
        let sat = !v.capsized && spec(v.id).seat.y < spec(v.id).deck - 0.25;
        if sat { pose = Pose::Sit; }
        at = Mat4::from_rotation_translation(q, e - q * Vec3::Y * if sat { 1.2 } else { EYE });
    }
    let hold = person(ids, look, pose, phase, at, put);
    if b.lit && b.tool == Tool::Torch && b.mode == Mode::Foot {
        let top = at.transform_point3(hold + Quat::from_rotation_z(1.2 - b.swing) * Vec3::X * 0.33);
        put.all(put.lib.get(Name::Fire), Instance::new(Mat4::from_translation(top) * crate::hand::flame(t)).flag(NO_SHADOW));
    }
    if b.tool != Tool::Hand && b.mode == Mode::Foot {
        put.all(put.lib.get(Name::Tool(b.tool)), Instance::new(at * Mat4::from_rotation_translation(Quat::from_rotation_z(match b.tool {
            Tool::Lamp | Tool::Net => 0.0,
            Tool::Torch => 1.2 - b.swing,
            _ if pose == Pose::Work => 1.0 - 1.5 * b.swing,
            _ => 0.35,
        }), hold)));
    }
}
