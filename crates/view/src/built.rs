//! What is built: each structure's finished parts and each village's houses as sets the renderer keeps, moved whole by their roots.
use crate::{grow::gather, things::Put};
use fas_core::{game::Game, ids::PartId, kit::{CELL, PAINTS, Part, RISE, Structure}, math::PI};
use fas_draw::{GHOST, Instance, ModelId, NO_SHADOW, REFUSED, SetKey, Upload, turn};
use fas_models::{Library, Name};
use glam::{Mat4, Vec3, vec2, vec3};
use std::{collections::HashMap, sync::OnceLock};

/// How far off a village is kept, metres.
const VILLAGE: f32 = 2000.0;
pub fn structure_key(id: u32) -> SetKey { SetKey(2 << 56 | id as u64) }
fn village_key(id: u32) -> SetKey { SetKey(3 << 56 | id as u64) }

/// A part's place in its structure's own metres: at its cell's foot-centre, turned by quarters.
pub fn part_at(p: &Part) -> Mat4 {
    let c = p.cell.as_vec3();
    Mat4::from_rotation_translation(turn(p.turn as f32 * PI * 0.5), vec3((c.x + 0.5) * CELL, c.y * RISE, (c.z + 0.5) * CELL))
}
/// The same, with what is drawn set the way the rules mean it. A roof's slope climbs the way it faces; its model has been
/// drawn climbing the other way, so it is looked at which, once, and turned about if need be.
fn part_stands(lib: &Library, p: &Part) -> Mat4 {
    static BACK: OnceLock<bool> = OnceLock::new();
    let back = p.id == PartId::Roof && *BACK.get_or_init(|| {
        let Some(m) = lib.mesh(lib.get(Name::Part(PartId::Roof, 0, 0))) else { return false };
        let high = m.verts.iter().map(|v| v.pos[1]).fold(0.0, f32::max) * 0.8;
        m.verts.iter().filter(|v| v.pos[1] > high).map(|v| v.pos[0]).sum::<f32>() < 0.0
    });
    if back { part_at(p) * Mat4::from_rotation_y(PI) } else { part_at(p) }
}
pub fn part_model(lib: &Library, p: &Part) -> ModelId { lib.get(Name::Part(p.id, p.style, p.mark)) }
pub fn paint(p: &Part) -> Vec3 { PAINTS.get(p.paint as usize).and_then(|q| q.1).map_or(Vec3::ONE, Vec3::from) }
fn instance(lib: &Library, p: &Part) -> Instance { Instance::new(part_stands(lib, p)).tinted(paint(p)) }

/// What a set was made from: if any of it differs the set is made again.
#[derive(Clone, Copy, PartialEq)]
struct Made { rev: u32, parts: u32, done: u32 }
fn made(s: &Structure) -> Made { Made { rev: s.rev, parts: s.parts.len() as u32, done: s.parts.iter().filter(|p| p.built >= 1.0).count() as u32 } }

#[derive(Default)]
pub struct Built { sets: HashMap<u32, Made>, villages: HashMap<u32, usize> }
impl Built {
    pub fn update(&mut self, g: &Game, lib: &Library, eye: Vec3, roots: &mut Vec<(SetKey, Mat4)>, up: &mut Vec<Upload>) {
        self.sets.retain(|id, _| { let keep = g.works.get(*id).is_some(); if !keep { up.push(Upload::DropSet(structure_key(*id))); } keep });
        for s in &g.works.list {
            let now = made(s);
            if self.sets.get(&s.id) != Some(&now) {
                let mut set = vec![];
                for p in s.parts.iter().filter(|p| p.built >= 1.0) { gather(&mut set, part_model(lib, p), instance(lib, p)); }
                up.push(Upload::Set(structure_key(s.id), set));
                self.sets.insert(s.id, now);
            }
            roots.push((structure_key(s.id), s.root()));
        }
        let mid = vec2(eye.x, eye.z);
        let list = &g.villages.list;
        self.villages.retain(|id, _| { let keep = list.iter().any(|v| v.id == *id && v.pos.distance(mid) < VILLAGE * 1.15); if !keep { up.push(Upload::DropSet(village_key(*id))); } keep });
        for v in list {
            if v.pos.distance(mid) > VILLAGE || self.villages.get(&v.id) == Some(&v.props.len()) { continue; }
            let mut set = vec![];
            for p in v.props.iter().filter(|p| !p.afloat) { gather(&mut set, lib.get(Name::Prop(v.style, p.kind)), Instance::new(Mat4::from_scale_rotation_translation(p.scale, turn(p.yaw), p.pos)).tinted(p.tint)); }
            up.push(Upload::Set(village_key(v.id), set));
            self.villages.insert(v.id, v.props.len());
            // One a frame: a village is a good deal to gather.
            break;
        }
    }
    /// All that should be here is.
    pub fn settled(&self, g: &Game, eye: Vec3) -> bool { g.works.list.iter().all(|s| self.sets.contains_key(&s.id)) && g.villages.list.iter().all(|v| v.pos.distance(vec2(eye.x, eye.z)) > VILLAGE || self.villages.contains_key(&v.id)) }
    pub fn forget(&mut self, up: &mut Vec<Upload>) {
        for id in self.sets.keys() { up.push(Upload::DropSet(structure_key(*id))); }
        for id in self.villages.keys() { up.push(Upload::DropSet(village_key(*id))); }
        *self = Self::default();
    }
}

/// What moves or changes of what is built: parts only marked or under a drone's arms, the part in hand, the relics on their plinths.
pub fn loose(g: &Game, put: &mut Put) {
    let mut relic = 0;
    for s in &g.works.list {
        if !s.parts.iter().any(|p| p.built < 1.0 || p.id == PartId::Plinth) { continue; }
        let root = s.root();
        for p in &s.parts {
            if p.built < 1.0 {
                // It grows up into its place out of the mark.
                let at = root * part_stands(put.lib, p);
                let b = p.built.clamp(0.0, 1.0);
                put.all(part_model(put.lib, p), Instance::new(at).tinted(paint(p)).alpha(0.35).flag(GHOST | NO_SHADOW));
                if b > 0.02 { put.all(part_model(put.lib, p), Instance::new(at * Mat4::from_scale(vec3(0.995, b, 0.995))).tinted(paint(p))); }
            } else if p.id == PartId::Plinth {
                // The relics won stand on the plinths in the order they were won.
                if let Some(&r) = g.progress.relics.get(relic) {
                    let t = g.time.rem_euclid(3600.0) as f32;
                    let at = root * part_at(p) * Mat4::from_translation(Vec3::Y * (fas_models::kit::PLINTH + 0.05 + 0.03 * (t * 1.1).sin())) * Mat4::from_rotation_y(t * 0.35);
                    put.all(put.lib.get(Name::Relic(r)), Instance::new(at));
                }
                relic += 1;
            }
        }
    }
    if let Some(h) = &g.ghost {
        let f = NO_SHADOW | if h.refusal.is_empty() { GHOST } else { REFUSED };
        put.all(part_model(put.lib, &h.part), Instance::new(h.root * part_stands(put.lib, &h.part) * Mat4::from_scale(Vec3::splat(1.002))).tinted(paint(&h.part)).alpha(0.55).flag(f));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::IVec3;
    #[test]
    fn an_edge_part_stands_on_its_own_edge() {
        let p = |turn| Part { id: PartId::Wall, cell: IVec3::ZERO, turn, style: 0, paint: 0, mark: 0, pass: false, built: 1.0, stock: 0.0 };
        let mid = vec3(CELL / 2.0, 0.0, CELL / 2.0);
        for (t, d) in [(0, Vec3::X), (1, Vec3::Z), (2, -Vec3::X), (3, -Vec3::Z)] {
            let e = part_at(&p(t)).transform_point3(vec3(CELL / 2.0, 0.0, 0.0));
            assert!((e - mid - d * CELL / 2.0).length() < 1e-4, "turn {t}: {e}");
        }
    }
}
