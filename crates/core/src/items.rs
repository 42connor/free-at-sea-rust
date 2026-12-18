//! What is gathered, carried and spent.
use serde::{Deserialize, Serialize};
ids! {
    pub enum Item { Wood = "wood", Scrap = "scrap", Stone = "stone", Shell = "shell", Kelp = "kelp", Ore = "ore", Pearl = "pearl", Gem = "gem", Fish = "fish", Fruit = "fruit", Seed = "seed",
        // What is made of those, at the smelter and the benches (make.rs).
        Iron = "iron", Copper = "copper", Plastic = "plastic", Glass = "glass", Rope = "rope", Cloth = "cloth", Charcoal = "charcoal", Sand = "sand", Clay = "clay", Brick = "brick",
        Plank = "plank", Cog = "gear", Wire = "wire", Circuit = "circuit", CookedFish = "cookedfish", Trash = "trash", Stew = "stew",
        // What the bow and the crossbow shoot (fight.rs).
        Arrow = "arrow", Bolt = "bolt",
        // What hunted animals give (life/fight.rs).
        Meat = "meat", Hide = "hide", Feather = "feather", Egg = "egg" }
}
impl Item {
    pub fn name(self) -> &'static str { match self { Item::Wood => "Driftwood", Item::Scrap => "Scrap", Item::Stone => "Stone", Item::Shell => "Shell", Item::Kelp => "Kelp", Item::Ore => "Ore", Item::Pearl => "Pearl", Item::Gem => "Aquamarine", Item::Fish => "Fish", Item::Fruit => "Fruit", Item::Seed => "Seed",
        Item::Iron => "Iron", Item::Copper => "Copper", Item::Plastic => "Plastic", Item::Glass => "Glass", Item::Rope => "Rope", Item::Cloth => "Cloth", Item::Charcoal => "Charcoal", Item::Sand => "Sand", Item::Clay => "Clay", Item::Brick => "Brick",
        Item::Plank => "Plank", Item::Cog => "Gear", Item::Wire => "Wire", Item::Circuit => "Circuit", Item::CookedFish => "Cooked fish", Item::Trash => "Rubbish", Item::Stew => "Fish stew", Item::Arrow => "Arrow", Item::Bolt => "Bolt", Item::Meat => "Meat", Item::Hide => "Hide", Item::Feather => "Feather", Item::Egg => "Egg" } }
    pub fn plural(self) -> &'static str { match self { Item::Shell => "Shells", Item::Pearl => "Pearls", Item::Gem => "Aquamarines", Item::Seed => "Seeds", Item::Brick => "Bricks", Item::Plank => "Planks", Item::Cog => "Gears", Item::Circuit => "Circuits", Item::Arrow => "Arrows", Item::Bolt => "Bolts", Item::Hide => "Hides", Item::Feather => "Feathers", Item::Egg => "Eggs", _ => self.name() } }
    /// What one is worth in a trade.
    pub fn value(self) -> u32 { match self { Item::Shell | Item::Kelp | Item::Seed => 1, Item::Wood | Item::Stone | Item::Fish | Item::Fruit => 2, Item::Scrap => 3, Item::Ore => 4, Item::Pearl => 25, Item::Gem => 40,
        Item::Sand | Item::Clay | Item::Trash => 1, Item::Charcoal | Item::Rope | Item::Plank | Item::Brick => 3, Item::Plastic | Item::Glass | Item::Cloth | Item::CookedFish => 4, Item::Iron => 5, Item::Copper | Item::Wire => 6, Item::Cog | Item::Stew => 8, Item::Circuit => 20, Item::Arrow => 1, Item::Bolt => 2, Item::Feather => 1, Item::Egg => 2, Item::Meat => 3, Item::Hide => 6 } }
    /// Hunger one takes off, eaten (hunger runs 100 fed to 0).
    pub fn food(self) -> f32 { match self { Item::Fish => 25.0, Item::Fruit => 15.0, Item::CookedFish => 45.0, Item::Stew => 80.0, Item::Meat => 30.0, Item::Egg => 12.0, _ => 0.0 } }
    pub fn note(self) -> &'static str { match self {
        Item::Wood => "Along the tide line and adrift. Take it by day", Item::Scrap => "Off wrecks: plate, drums and wire", Item::Stone => "Loose on beaches; cut from the rock with a pick",
        Item::Shell => "On the sand in the shallows. Ground down, it makes glass", Item::Kelp => "Cut from the weed beds. Rope, nets and mulch", Item::Ore => "Nodules on the deep floor, and the ore rock under the stone",
        Item::Pearl => "In oysters on the reef shelf, about one shell in twenty", Item::Gem => "Sea-blue beryl in the deep ore rock above bedrock", Item::Fish => "Swim through a shoal with the net. Eat it or feed it",
        Item::Fruit => "From the trees behind the beach", Item::Seed => "Out of fruit and off the ground: plant it ashore or on the seabed",
        Item::Iron => "Smelted out of scrap and ore. Tools, rails and machines", Item::Copper => "Smelted out of scrap and ore, less often than iron. Wire and lamps", Item::Plastic => "Melted down from rubbish, and now and then out of scrap",
        Item::Glass => "Sand or shell through the smelter, two for a pane's worth", Item::Rope => "Twisted from kelp by hand, anywhere", Item::Cloth => "Woven from kelp at the workbench. Villages trade it too",
        Item::Charcoal => "Driftwood burnt slowly in the smelter. It burns far longer than wood", Item::Sand => "Dug with the shovel on a beach or the shallows' floor", Item::Clay => "Dug with the shovel where the ground is clay or mud: river mouths and mangrove",
        Item::Brick => "Clay fired in the smelter", Item::Plank => "Driftwood sawn square, by hand or at a bench", Item::Cog => "Cut from iron at the crafting table. What turns in every machine",
        Item::Wire => "Copper drawn thin at the crafting table", Item::Circuit => "Wire on a plastic board, with a sliver of glass", Item::CookedFish => "Fish off the stove or out of the smelter. It feeds nearly twice what raw fish does",
        Item::Trash => "Fished out of the drift. The smelter melts it down to plastic", Item::Stew => "Cooked fish, fruit and kelp in one pot on the stove: a whole day's eating",
        Item::Arrow => "Made with the bow in hand, of driftwood and a stone or a shell. Taken up again where it lands", Item::Bolt => "Made with the crossbow in hand, of scrap. Taken up again where it lands",
        Item::Meat => "Off goats, deer, boar and the like, hunted ashore with a spear, a bow or a shovel. Eat it", Item::Hide => "The skin of what was hunted ashore. Villages pay well for it",
        Item::Feather => "Off the birds: parrots, herons, gulls", Item::Egg => "From the chickens that scratch about camps and villages. Eat it" } }
}
pub type Bill = [(Item, u16)];
/// A count of each thing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stock { #[serde(with = "padded")] pub n: [u16; Item::COUNT] }
impl Default for Stock { fn default() -> Self { Self { n: [0; Item::COUNT] } } }
/// The counts as a plain list, however many kinds there were when it was written: a save from before a kind was added
/// reads with none of it, and one with more than are known now drops the rest.
mod padded {
    use super::Item;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    pub fn serialize<S: Serializer>(n: &[u16; Item::COUNT], s: S) -> Result<S::Ok, S::Error> { n.as_slice().serialize(s) }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<[u16; Item::COUNT], D::Error> { let v = Vec::<u16>::deserialize(d)?; let mut n = [0; Item::COUNT]; for (to, from) in n.iter_mut().zip(v) { *to = from; } Ok(n) }
}
impl Stock {
    pub fn get(&self, i: Item) -> u16 { self.n[i.n()] }
    pub fn total(&self) -> u32 { self.n.iter().map(|&v| v as u32).sum() }
    pub fn add(&mut self, i: Item, n: u16) { self.n[i.n()] = self.n[i.n()].saturating_add(n); }
    pub fn take(&mut self, i: Item, n: u16) -> u16 { let t = n.min(self.n[i.n()]); self.n[i.n()] -= t; t }
    pub fn has(&self, bill: &Bill) -> bool { bill.iter().all(|&(i, n)| self.get(i) >= n) }
    pub fn iter(&self) -> impl Iterator<Item = (Item, u16)> + '_ { Item::ALL.iter().map(|&i| (i, self.get(i))).filter(|&(_, n)| n > 0) }
}
/// Pays a bill from the bag first, then the store; nothing is taken if it cannot be paid in full.
pub fn pay(bill: &Bill, bag: &mut Stock, store: Option<&mut Stock>) -> bool {
    let empty = Stock::default();
    { let s: &Stock = store.as_deref().unwrap_or(&empty); if bill.iter().any(|&(i, n)| bag.get(i) as u32 + (s.get(i) as u32) < n as u32) { return false; } }
    let mut store = store;
    for &(i, n) in bill { let left = n - bag.take(i, n); if left > 0 { if let Some(s) = store.as_deref_mut() { s.take(i, left); } } }
    true
}
pub fn bill_text(bill: &Bill) -> String { bill.iter().map(|&(i, n)| format!("{n} {}", if n == 1 { i.name() } else { i.plural() })).collect::<Vec<_>>().join(" · ") }
