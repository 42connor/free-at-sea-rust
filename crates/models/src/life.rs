//! Everything that lives: `Name::Species` for every kind, an adult at its real size in metres at scale 1. Swimmers go toward
//! +x with their middle at the origin, and bend by `motion`; what keeps to the bottom (`grounded`) stands on y = 0, as does
//! the Gaunt. Jellies hang about the middle of their bells and are partly `Mat::Glass`: give their instances an alpha of
//! about 0.5. Wings and flippers lie along z.
use crate::{Library, Name};
use fas_core::ids::Species;
use fas_draw::{Anim, Model};
mod air;
pub(crate) mod clay;
mod fish;
mod land;
mod more;
mod sharks;
mod shell;
mod soft;
mod whales;
#[cfg(test)]
pub(crate) mod sheet;

pub use land::{Limbs, limbs};
pub fn add(l: &mut Library) { for s in Species::ALL { if let Some(m) = make(*s) { l.add(Name::Species(*s), m); } for k in 0..2 { if let Some(m) = land::piece(*s, k) { l.add(Name::Beast(*s, k), m); } } } }
fn make(s: Species) -> Option<Model> { fish::make(s).or_else(|| whales::make(s)).or_else(|| sharks::make(s)).or_else(|| soft::make(s)).or_else(|| shell::make(s)).or_else(|| air::make(s)).or_else(|| more::make(s)).or_else(|| land::make(s)) }

/// Whether its y = 0 is the ground it stands on, not its middle.
pub fn grounded(s: Species) -> bool { use Species::*; matches!(s, Clam | ReefCrab | SpinyLobster | Octopus | Stingray | Moray | GardenEel | Seahorse | Cucumber | RockCrab | Seastar | Urchin | KingCrab | Lobster | CurledOctopus | Gaunt | BeachCrab | Goat | Boar | Deer | Monkey | Lizard | Monitor | Tortoise | Rabbit | Rat | Snake | Penguin | ArcticFox | PolarBear | Walrus | Heron | Chicken) }

/// Which animation an animal of this kind is drawn with, and how far it goes at a full stroke (0..1, for `Instance::anim`;
/// multiply by `Animal::stroke`). What walks, sits or grows does not bend.
pub fn motion(s: Species) -> (Anim, f32) {
    use Species::*;
    match s {
        Humpback | SpermWhale => (Anim::Fluke, 0.45),
        Beluga | Narwhal => (Anim::Fluke, 0.5),
        Dolphin | Orca => (Anim::Fluke, 0.55),
        HarpSeal => (Anim::Swim, 0.45),
        Whitetip | Hammerhead => (Anim::Swim, 0.6),
        WhaleShark => (Anim::Swim, 0.45),
        Tuna | Sailfish | FlyingFish => (Anim::Swim, 0.35),
        Barracuda => (Anim::Swim, 0.4),
        Moray => (Anim::Swim, 0.3),
        Sardine | Herring | Silverside | Pollock | Cod => (Anim::Swim, 0.5),
        Tang | Parrotfish | Wrasse | Chromis | Sergeant | Clownfish | Butterflyfish | Anthias | CuckooWrasse | Ballan => (Anim::Swim, 0.35),
        Grouper | Snapper => (Anim::Swim, 0.4),
        Lumpsucker => (Anim::Swim, 0.2),
        Manta => (Anim::Flap, 0.5),
        Stingray => (Anim::Flap, 0.12),
        Turtle => (Anim::Flap, 0.5),
        Booby | Gannet => (Anim::Flap, 0.55),
        Gull => (Anim::Flap, 0.6),
        MoonJelly | Stinger => (Anim::Pulse, 0.6),
        LionsMane => (Anim::Pulse, 0.45),
        Squid => (Anim::Swim, 0.12),
        Octopus | CurledOctopus => (Anim::Pulse, 0.1),
        GreatWhite | TigerShark => (Anim::Swim, 0.6),
        GiantGrouper => (Anim::Swim, 0.35),
        Swordfish => (Anim::Swim, 0.35),
        SeaSnake => (Anim::Swim, 0.4),
        Snake => (Anim::Swim, 0.3),
        Sunfish => (Anim::Swim, 0.12),
        Anglerfish => (Anim::Swim, 0.2),
        Lanternfish => (Anim::Swim, 0.5),
        GiantSquid => (Anim::Swim, 0.1),
        CombJelly => (Anim::Pulse, 0.25),
        Otter => (Anim::Swim, 0.4),
        PilotWhale => (Anim::Fluke, 0.5),
        BlueWhale => (Anim::Fluke, 0.4),
        Puffin => (Anim::Flap, 0.7),
        Pelican | Frigatebird => (Anim::Flap, 0.5),
        Albatross => (Anim::Flap, 0.3),
        Parrot | Bat => (Anim::Flap, 0.75),
        BeachCrab | Goat | Boar | Deer | Monkey | Lizard | Monitor | Tortoise | Rabbit | Rat | Penguin | ArcticFox | PolarBear | Walrus | Heron | Chicken => (Anim::None, 0.0),
        GardenEel | Seahorse | Clam | ReefCrab | SpinyLobster | Cucumber | RockCrab | Seastar | Urchin | KingCrab | Lobster | Gaunt => (Anim::None, 0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_species_is_made_and_sound() {
        let mut bad = Vec::new(); for s in Species::ALL { let m = make(*s).unwrap_or_else(|| panic!("{s:?} is not made")); bad.extend(sheet::sound(&format!("{s:?}"), &m)); } assert!(bad.is_empty(), "{bad:#?}");
    }
    #[test]
    fn sizes_and_standing() {
        let mut bad: Vec<String> = Vec::new();
        for s in Species::ALL {
            let m = make(*s).unwrap(); let (lo, hi) = m.lods[0].0.bounds();
            if grounded(*s) && limbs(*s).is_none() { assert!(lo.y > -0.12 * (hi.y - lo.y) && lo.y < 0.05 * (hi.y - lo.y).max(0.05), "{s:?} stands at {}", lo.y); }
            let n = [0, 1, 2].map(|q| m.lods[q].0.triangles()); println!("{:14} {:?} tris {n:?} size {:.2?} far {:?}", format!("{s:?}"), motion(*s).0, (hi - lo).to_array(), m.lods.iter().map(|l| l.1 as i32).collect::<Vec<_>>());
            if !(n[0] <= 4600 && n[1] <= n[0] && n[2] <= n[1]) { bad.push(format!("{s:?} {n:?}")); }
            if !matches!(s, Species::SpinyLobster | Species::Stingray | Species::Monkey | Species::Lizard | Species::Rat | Species::Monitor) && (lo + hi).x.abs() > 0.4 * (hi - lo).max_element() { bad.push(format!("{s:?} off its middle")); }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
    #[test]
    fn quick_to_build() { let t = std::time::Instant::now(); let mut l = Library::default(); add(&mut l); println!("life built in {:?}", t.elapsed()); let t = std::time::Instant::now(); crate::myth::add(&mut l); println!("myth built in {:?}", t.elapsed()); }
    #[test]
    #[ignore = "paints pictures"]
    fn paint() {
        sheet::portrait("gaunt", &make(Species::Gaunt).unwrap().lods[0].0);
        let all: Vec<(String, Model, (Anim, f32))> = Species::ALL.iter().map(|s| (s.id().into(), make(*s).unwrap(), motion(*s))).collect();
        // What walks, whole: its legs hung where `limbs` says.
        let mut all = all; for (id, m, _) in &mut all { let s = *Species::ALL.iter().find(|s| s.id() == id.as_str()).unwrap(); if let (Some(l), Some(leg)) = (limbs(s), land::piece(s, 0)) { for q in 0..3 { for at in &l.at[..l.n] { let t = glam::Mat4::from_translation(glam::Vec3::from(*at)) * glam::Mat4::from_rotation_x(-at[2].signum() * l.splay); let from = m.lods[q].0.verts.len() as u32; let part = &leg.lods[q].0; for v in &part.verts { let mut v = *v; let p = t.transform_point3(glam::Vec3::from(v.pos)); v.pos = p.to_array(); m.lods[q].0.verts.push(v); } let ix: Vec<u32> = part.indices.iter().map(|i| i + from).collect(); m.lods[q].0.indices.extend(ix); } } } }
        for (i, page) in all.chunks(6).enumerate() { sheet::page(&format!("life{i:02}"), page); }
        sheet::lods("lods", &all);
    }
}
