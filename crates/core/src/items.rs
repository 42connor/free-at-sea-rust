//! What is gathered, carried and spent.
use serde::{Deserialize, Serialize};
ids! {
    pub enum Item { Wood = "wood", Scrap = "scrap", Stone = "stone", Shell = "shell", Kelp = "kelp", Ore = "ore", Pearl = "pearl", Gem = "gem", Fish = "fish", Fruit = "fruit", Seed = "seed" }
}
impl Item {
    pub fn name(self) -> &'static str { match self { Item::Wood => "Driftwood", Item::Scrap => "Scrap", Item::Stone => "Stone", Item::Shell => "Shell", Item::Kelp => "Kelp", Item::Ore => "Ore", Item::Pearl => "Pearl", Item::Gem => "Aquamarine", Item::Fish => "Fish", Item::Fruit => "Fruit", Item::Seed => "Seed" } }
    pub fn plural(self) -> &'static str { match self { Item::Shell => "Shells", Item::Pearl => "Pearls", Item::Gem => "Aquamarines", Item::Seed => "Seeds", _ => self.name() } }
    /// What one is worth in a trade.
    pub fn value(self) -> u32 { match self { Item::Shell | Item::Kelp | Item::Seed => 1, Item::Wood | Item::Stone | Item::Fish | Item::Fruit => 2, Item::Scrap => 3, Item::Ore => 4, Item::Pearl => 25, Item::Gem => 40 } }
    /// Hunger one takes off, eaten (hunger runs 100 fed to 0).
    pub fn food(self) -> f32 { match self { Item::Fish => 25.0, Item::Fruit => 15.0, _ => 0.0 } }
    pub fn note(self) -> &'static str { match self {
        Item::Wood => "Along the tide line and adrift. Take it by day", Item::Scrap => "Off wrecks: plate, drums and wire", Item::Stone => "Loose on beaches; cut from the rock with a pick",
        Item::Shell => "On the sand in the shallows. Ground down, it makes glass", Item::Kelp => "Cut from the weed beds. Rope, nets and mulch", Item::Ore => "Nodules on the deep floor, and the ore rock under the stone",
        Item::Pearl => "In oysters on the reef shelf, about one shell in twenty", Item::Gem => "Sea-blue beryl in the deep ore rock above bedrock", Item::Fish => "Swim through a shoal with the net. Eat it or feed it",
        Item::Fruit => "From the trees behind the beach", Item::Seed => "Out of fruit and off the ground: plant it ashore or on the seabed" } }
}
pub type Bill = [(Item, u16)];
/// A count of each thing.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Stock { pub n: [u16; Item::COUNT] }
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
