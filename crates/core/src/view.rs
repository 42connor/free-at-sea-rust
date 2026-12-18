//! What the screen says: one plain value made from the game, read by the interface. The interface keeps no rules.
use crate::{event::Tone, ids::*, items::*, kit::BarSlot, life::Attack, progress::*, vessel::Dials, village::{MissionView, Offer, Talk}};
#[derive(Clone, Debug, PartialEq)]
pub struct Prompt { /// The press it does, so a tap can do it.
    pub act: crate::input::Act, pub text: String, /// Work under way on it, 0..1.
    pub work: f32, /// Cannot just now (no room, nothing to pay with): greyed, and why.
    pub no: String }
#[derive(Clone, Debug, PartialEq)]
pub struct BarView { pub slots: Vec<Option<(BarSlot, u16, bool)>>, /// -1 an empty hand.
    pub at: i8, pub turn: u8, pub refusal: &'static str, pub cost: Vec<(Item, u16, u16)> /* need, have */, pub label: String }
#[derive(Clone, Debug, PartialEq)]
pub struct Meter { pub id: &'static str, pub label: &'static str, pub value: f32, pub tone: Tone }
#[derive(Clone, Debug, PartialEq)]
pub struct Blip { /// Bearing from where the player looks, radians (0 ahead, + right), and metres off.
    pub angle: f32, pub far: f32, pub icon: &'static str, pub label: String, pub strong: bool }
/// Said every frame: small and cheap.
#[derive(Clone, Debug, Default)]
pub struct Hud {
    pub lives: u8, pub lives_most: u8, pub armour: u8, pub breath: Option<(f32, f32)>, pub fed: f32, pub warmth: Option<f32>, pub bag: (u32, u32),
    pub day: u32, pub phase: &'static str, pub at: f32, pub weather: &'static str, pub renown: u32, pub size: u32,
    pub tool: Option<Tool>, pub prompts: Vec<Prompt>, pub bar: Option<BarView>, pub meters: Vec<Meter>, pub blips: Vec<Blip>,
    pub dials: Option<Dials>, pub chapter: u8, pub line: String, pub why: String, pub goals: Vec<GoalView>, pub mission: Option<(String, String, String)>,
    pub power: (f32, f32), pub water: (f32, f32), pub food: (f32, f32), pub depth: Option<f32>, pub layer: &'static str,
    pub attack: Option<(f32, f32, f32)>, pub myth: Option<(String, f32)>, pub scope: Option<(String, f32, f32)>, pub yaw: f32, pub sea: &'static str, pub warn: String, pub work: f32, pub can_build: bool, pub first_person: bool, /// By the raft: the store is in reach.
    pub at_home: bool, pub swimming: bool,
    /// (UX) How the line is done, with keys as `{id}` (progress::keyed); a more exact word once it has stood two minutes, else ""; what it takes (thing, need, have); the sheet it is done on, or "".
    pub how: String, pub hint: String, pub need: Vec<(Item, u16, u16)>, pub sheet: &'static str,
    /// (UX) What the hand can hold, in the order the tool key goes round them; and how fast the body is going, m/s.
    pub tools: Vec<Tool>, pub pace: f32,
    /// (UX draws it, BOSSES fill it) A boss in the fight: its name, its health 0 to 1, and a word for its phase.
    pub boss: Option<(String, f32, String)>,
    /// (COMBAT) A bow or a crossbow in hand: how far it is drawn or wound, 0 to 1.
    pub aim: Option<f32>,
}
/// Said when a sheet that shows it is open.
#[derive(Clone, Debug)]
pub struct TreeRow { pub node: &'static Node, pub state: NodeState }
#[derive(Clone, Debug)]
pub struct PartRow { pub id: PartId, pub locked: Option<&'static str>, pub can: u16 }
#[derive(Clone, Debug)]
pub struct Chart { /// The player, and the world's square shown.
    pub me: [f32; 2], pub yaw: f32, pub seas: Vec<(SeaId, [f32; 2], bool /* known */, bool /* hinted */)>, pub villages: Vec<(u32, String, &'static str, [f32; 2])>, pub home: [f32; 2], pub boats: Vec<(String, [f32; 2])>, pub waypoint: Option<[f32; 2]>, pub missions: Vec<(String, [f32; 2])>, pub reach_m: f32, pub moon: String, pub rumour: String }
#[derive(Clone, Debug)]
pub struct Sheets { /// How much the bag holds; what is on the bar now; by the raft.
    pub carry: u32, pub bar: [Option<BarSlot>; 9], pub difficulty: crate::input::Difficulty, pub at_home: bool, /// The six chapters: title, goal, why, what it opens.
    pub arc: Vec<[&'static str; 4]>, pub bag: Vec<(Item, u16)>, pub store: Vec<(Item, u16)>, pub tree: Vec<TreeRow>, pub worn: Vec<String>, pub parts: Vec<PartRow>, pub chapters: ChapterView, pub missions: Vec<MissionView>, pub species: Vec<Species>, pub pages: Vec<String>, pub relics: Vec<(Relic, bool)>, pub fleet: Vec<(VesselId, Option<&'static str>, f32)>, pub chart: Chart, pub offers: Vec<Offer>, pub village: Option<u32>, pub flow: crate::kit::Flow, pub charge: f32, pub fresh: f32, pub oil: f32, pub bio: f32, pub anchored: bool,
    /// (UX) The one thing to do next, as the play screen says it: the line, how (keys as `{id}`), what it takes (thing, need, have), and the sheet it is done on or "".
    pub next: (String, String, Vec<(Item, u16, u16)>, &'static str),
    /// (MAKING) The recipe book as it stands, the benches in reach and the smelter at hand.
    pub make: crate::make::MakeView,
    /// (ENCHANT) Spells known and to be found, the one chosen, what is enchanted.
    pub spells: crate::enchant::SpellSheet }
/// What is up over the scene and waits for an answer.
#[derive(Clone, Debug, PartialEq)]
pub enum Over { Talk(Talk), Card(Card) }
impl PartialEq for Attack { fn eq(&self, o: &Self) -> bool { self.ring == o.ring } }
impl std::fmt::Debug for Node { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "Node({})", self.id) } }
