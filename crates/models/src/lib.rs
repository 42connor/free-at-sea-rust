//! Every model in the game, made in code: no files to load. `Library::build` makes them all once; everything else asks it
//! for the number of the model it wants. Models face +x, stand on y = 0 unless their file says otherwise, and are in metres.
//! Owners: shapes.rs (shared, add only), kit.rs + props.rs + finds.rs (KIT-MODELS), craft.rs (CRAFT-MODELS),
//! life.rs + myth.rs (LIFE-MODELS), flora.rs + people.rs (FLORA-MODELS). Each file only fills its own names.
use fas_core::ids::*;
use fas_draw::{MeshData, Model, ModelId};
use glam::Vec3;
use std::collections::HashMap;
pub mod pack;
pub mod shapes;
pub mod kit;
pub mod props;
pub mod finds;
pub mod craft;
pub mod life;
pub mod myth;
pub mod flora;
pub mod people;
pub mod arms;
pub mod works;
pub mod magic;
pub mod boss;

/// What a model is of. `u8`s count variants (styles, marks, pieces): a lookup for a variant that was not made gives variant 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Name {
    /// A kit part: style, mark (0 for what has no marks). In its cell: foot-centre at the origin; an edge part stands on the +x edge (x = CELL/2), running along z.
    Part(PartId, u8, u8),
    /// A hull without its moving pieces: waterline at y = 0.
    Vessel(VesselId),
    /// A moving piece of a vessel: see `craft::pieces`.
    VesselPiece(VesselId, u8),
    Drone, DroneRotor,
    /// Middle of the body at the origin.
    Species(Species),
    Scatter(Scatter, u8),
    Find(FindKind),
    /// As held: the grip at the origin, pointing along +x.
    Tool(Tool),
    /// The player's own forearm and hand, grip at the origin (skin is tinted).
    Hand,
    Prop(VillageStyle, VillageProp),
    /// A piece of a legend, as `fas_core::myth::Limb` numbers them.
    Limb(MythId, u8),
    Relic(Relic),
    /// A piece of a person: see `people::pose`.
    Body(u8),
    Fire, Sapling, CoralFrag, Marker,
    /// (COMBAT) A shot along +x about its middle: 0 an arrow, 1 a bolt.
    Shot(u8),
    /// (ENCHANT) A buried chest, its lid, a book, the ring of a spell, the signs over a chest: numbered in `magic`.
    Magic(u8),
    /// (ANIMALS) A piece of a land animal: 0 one leg, hung from its top at the origin; 1 its other shape. See `life::limbs`.
    Beast(Species, u8),
    /// (BOSSES) A piece of a boss, as `fas_core::boss::pose` numbers them; the ring (0) and disc (1) that show where a blow will fall; the sign at a lair.
    Boss(fas_core::boss::BossId, u8), BossMark(u8), BossSign(fas_core::boss::BossId),
}
/// A piece that moves against what it belongs to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Moves { /// Turns about its own x by the propeller's phase.
    Prop, /// Turns about y by the rudder.
    Rudder, /// Turns about y by the boom.
    Boom, /// Turns about z by the pitch asked.
    Elevator, /// Rotor about y.
    Rotor,
    /// (VEHICLES) A wheel, a tiller or a pair of bars in the hand: turns about this axis through its pivot by the helm, so many radians hard over.
    Wheel(Vec3, f32),
    /// (VEHICLES) A throttle lever: about this axis by the throttle, so many radians flat out.
    Throttle(Vec3, f32),
    /// (VEHICLES) A stick or a lever for climb and dive: about this axis by what is asked, so many radians.
    Stick(Vec3, f32),
    /// (VEHICLES) A road wheel (0 front right, 1 front left, 2 rear right, 3 rear left): up and down on its spring, turned by the helm if it is a front one, and rolling about z.
    Road(u8),
    /// (VEHICLES) A burner's flame, standing up from its pivot: as tall as the burner is open, and not drawn when it is shut.
    Flame }
#[derive(Clone, Copy, Debug)]
pub struct Piece { pub n: u8, pub pivot: Vec3, pub moves: Moves }

const MAKERS: [fn(&mut Library); PARTS] = [kit::add, props::add, finds::add, craft::add, life::add, myth::add, flora::add, people::add, arms::add, works::add, magic::add, boss::add];
pub const PARTS: usize = 12;

#[derive(Default)]
pub struct Library { pub models: Vec<Model>, names: HashMap<Name, ModelId> }
impl Library {
    pub fn build() -> Self { Self::of((0..PARTS).map(Self::part)) }
    /// The whole, out of its parts in their order: the same library however many made them.
    pub fn of(parts: impl IntoIterator<Item = Self>) -> Self {
        let mut l = Self::default();
        l.add(Name::Marker, Model::single(shapes::Build::new().cube(Vec3::ZERO, Vec3::splat(0.5), 0.04, shapes::Ink::matte(0xff00ff)).mesh(), 300.0));
        for p in parts { let n = l.models.len() as u16; l.models.extend(p.models); l.names.extend(p.names.into_iter().map(|(k, id)| (k, ModelId(id.0 + n)))); }
        l
    }
    /// One of PARTS pieces of the work, about evenly heavy: for several workers to make at once.
    pub fn part(k: usize) -> Self { let mut l = Self::default(); if let Some(f) = MAKERS.get(k) { f(&mut l); } l }
    pub fn add(&mut self, n: Name, m: Model) -> ModelId { let id = ModelId(self.models.len() as u16); self.models.push(m); self.names.insert(n, id); id }
    pub fn has(&self, n: Name) -> bool { self.names.contains_key(&n) }
    /// The model of a name; its variant 0 if that variant was not made; the loud pink marker if there is none at all.
    pub fn get(&self, n: Name) -> ModelId {
        let plain = match n { Name::Part(p, _, _) => Name::Part(p, 0, 0), Name::Scatter(s, _) => Name::Scatter(s, 0), Name::Prop(_, p) => Name::Prop(VillageStyle::Stilt, p), n => n };
        let mid = if let Name::Part(p, s, _) = n { Name::Part(p, s, 0) } else { plain };
        self.names.get(&n).or_else(|| self.names.get(&mid)).or_else(|| self.names.get(&plain)).copied().unwrap_or(ModelId(0))
    }
    pub fn mesh(&self, id: ModelId) -> Option<&MeshData> { self.models.get(id.0 as usize)?.lods.first().map(|l| &l.0) }
}
