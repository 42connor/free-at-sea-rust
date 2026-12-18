//! The workbench's tree (tech.ts), with the gates of loop.md: what can be learned, what each thing needs first, what it is
//! made of and what it gives. A plan carries the id of the part it lets be built, a boat the id of the boat.
use super::{Branch::{self, *}, Node, NodeKind::{self, *}};
use crate::items::Item::{self, *};

#[allow(clippy::too_many_arguments)]
const fn n(id: &'static str, name: &'static str, branch: Branch, tier: u8, needs: &'static [&'static str], bill: &'static [(Item, u16)], kind: NodeKind, slot: &'static str, gives: &'static [&'static str]) -> Node {
    Node { id, name, branch, tier, needs, bill, kind, gives, slot }
}

pub(super) static TREE: &[Node] = &[
    // ── Water: the first tools, and what a swimmer wears ──
    n("knife", "Shell knife", Water, 1, &[], &[(Shell, 2), (Wood, 1)], Tool, "", &["Cuts kelp in a third of the time, and one more comes up", "Opens oysters faster", "A shark turns sooner"]),
    n("telescope", "Telescope", Water, 1, &[], &[(Scrap, 2), (Shell, 1), (Wood, 1)], Tool, "", &["Raised to the eye, it names what is at the middle of its round", "Animals are entered in the Field Guide from 400 m off, not 25"]),
    n("net", "Hand net", Water, 2, &["knife"], &[(Kelp, 3), (Wood, 1)], Tool, "", &["Takes fish from a shoal in the water"]),
    n("mask", "Shell-glass mask", Water, 2, &["knife"], &[(Shell, 3), (Kelp, 1)], Gear, "face", &["8 seconds more breath", "The reef shelf, from 10 m down, comes within reach"]),
    n("spear", "Fish spear", Water, 2, &["knife"], &[(Wood, 2), (Scrap, 1), (Kelp, 1)], Tool, "", &["Takes fish from a shoal with hardly a wait", "One good thrust turns a shark"]),
    n("ropebag", "Kelp-rope bag", Water, 2, &["knife"], &[(Kelp, 4), (Wood, 1)], Knack, "", &["Carry 8 more"]),
    n("fins", "Drum-plate fins", Water, 3, &["mask"], &[(Scrap, 3), (Kelp, 2)], Gear, "feet", &["Swim a quarter faster"]),
    n("vest", "Plate vest", Water, 3, &["spear"], &[(Scrap, 4), (Kelp, 2)], Gear, "chest", &["Takes two bites that would have cost a life", "Hammered straight again overnight"]),
    n("netsack", "Net sack", Water, 3, &["ropebag"], &[(Kelp, 6), (Shell, 2)], Knack, "", &["Carry 12 more"]),
    n("horn", "Conch horn", Water, 3, &["net", "mask"], &[(Shell, 4), (Pearl, 1)], Knack, "", &["Blow it in the water and the pod comes"]),
    n("trust", "The pod's trust", Water, 4, &["horn"], &[(Fish, 6)], Knack, "", &["Swimming with the pod has taught you: swim a twentieth faster", "4 seconds more breath"]),
    n("longfins", "Long fins", Water, 5, &["fins", "tank"], &[(Scrap, 4), (Ore, 1), (Kelp, 2)], Gear, "feet", &["Swim two fifths faster", "Worn in place of the drum-plate fins"]),
    // ── Deep: pressure, the cold, and the ground under the sea ──
    n("pick", "Pick", Deep, 2, &["knife"], &[(Wood, 2), (Scrap, 2), (Stone, 1)], Tool, "", &["Breaks stone, from 8 m under the ground", "The shovel stops where the stone starts"]),
    n("wetsuit", "Kelp-cloth suit", Deep, 3, &["mask"], &[(Kelp, 6), (Scrap, 1)], Gear, "body", &["Cold water takes three times as long to chill you", "Breath goes a tenth further"]),
    n("tank", "Air bottle", Deep, 4, &["fins"], &[(Scrap, 4), (Kelp, 2), (Pearl, 1)], Gear, "back", &["25 seconds more breath", "The deep floor and its ore come within reach"]),
    n("belt", "Weight belt", Deep, 4, &["fins"], &[(Stone, 3), (Kelp, 2)], Gear, "belt", &["Go down half as fast again"]),
    n("dredgehose", "Dredge hose", Deep, 3, &["battery"], &[(Scrap, 4), (Kelp, 2)], Tool, "", &["Takes sand and clay far faster than the shovel"]),
    n("hull", "Hull plating", Deep, 5, &["tank"], &[(Scrap, 4), (Ore, 2)], Plan, "", &["Hull walls, thick glass and lock doors: a dry room under the water", "Built from here on"]),
    n("drill", "Rock drill", Deep, 5, &["pick", "battery", "tank"], &[(Scrap, 6), (Ore, 3), (Pearl, 1)], Tool, "", &["Cuts the ore rock, from 24 m under the ground", "The sea-blue aquamarine lies in it"]),
    n("twintank", "Twin bottles", Deep, 5, &["tank"], &[(Scrap, 6), (Ore, 3), (Pearl, 1)], Gear, "back", &["45 seconds more breath", "Worn in place of the air bottle"]),
    n("basket", "Diver's basket", Deep, 5, &["netsack", "tank"], &[(Scrap, 3), (Ore, 2), (Kelp, 3)], Knack, "", &["Carry 16 more"]),
    n("pump", "Sump pump", Deep, 6, &["hull"], &[(Scrap, 3), (Ore, 1)], Plan, "", &["The sea out of a room that is shut in under the water", "Built from here on"]),
    n("sub", "Mini-sub", Deep, 6, &["engine", "tank"], &[(Scrap, 8), (Ore, 3), (Pearl, 1)], Fitting, "", &["Down to the deep floor and back, dry", "Charged at your raft"]),
    // ── Land ──
    n("torch", "Torch", Land, 1, &[], &[(Wood, 1), (Kelp, 1)], Tool, "", &["Burns a minute and a half once lit", "The Gaunts keep off its light", "It gutters before it dies, and drowns in a swim"]),
    n("fire", "Fire ring", Land, 2, &["torch"], &[(Stone, 2)], Knack, "", &["Lay a campfire ashore for 3 driftwood, and feed it", "The Gaunts keep well off, and it warms you"]),
    n("boots", "Rope sandals", Land, 2, &["torch"], &[(Kelp, 3), (Wood, 1)], Gear, "feet", &["Walk and run a fifth faster on land and deck", "Worn in place of fins"]),
    n("smoke", "Smoking rack", Land, 3, &["fire"], &[(Wood, 3), (Stone, 2)], Knack, "", &["Every meal feeds half as much again"]),
    n("cache", "Beach cache", Land, 3, &["fire"], &[(Wood, 4), (Stone, 2)], Knack, "", &["Carry 4 more: the heavy things wait at the tide line"]),
    n("framepack", "Scrap-frame pack", Land, 3, &["boots", "ropebag"], &[(Scrap, 4), (Wood, 2), (Kelp, 2)], Knack, "", &["Carry 12 more"]),
    n("helmet", "Drum-lid helmet", Land, 3, &["fire"], &[(Scrap, 3), (Kelp, 1)], Gear, "head", &["Takes one blow that would have cost a life", "Hammered straight again overnight"]),
    n("lamp", "Oil lamp", Land, 3, &["fire", "net"], &[(Scrap, 2), (Shell, 1), (Fish, 2)], Tool, "", &["Sees out the night on one fill, steady to the last", "One fish fills it again"]),
    n("greaves", "Shin plates", Land, 4, &["helmet"], &[(Scrap, 3), (Kelp, 2)], Gear, "legs", &["Take one blow that would have cost a life", "Hammered straight again overnight"]),
    // ── Boat ──
    n("locker", "Deck locker", Boat, 1, &[], &[(Wood, 3), (Scrap, 1)], Fitting, "", &["Carry 4 more", "The first step to a bigger boat"]),
    n("tug", "Harbour tug", Boat, 2, &["locker"], &[(Scrap, 5), (Wood, 4)], Fitting, "", &["There and back to a neighbouring sea on one tank", "Carries the trawl and the crane arm"]),
    n("dinghy", "Sailboat", Boat, 2, &["locker"], &[(Wood, 4), (Kelp, 3)], Fitting, "", &["Sails on the wind: no engine, no noise, no fuel", "Fastest on a reach; head to wind she stops"]),
    n("boatLamp", "Bow lamp", Boat, 3, &["locker", "net"], &[(Scrap, 2), (Shell, 1), (Fish, 1)], Fitting, "", &["A light on your boat's bow after dark"]),
    n("still", "Fuel still", Boat, 3, &["tug"], &[(Scrap, 3), (Stone, 2)], Knack, "", &["At your raft's fuel tank, 3 kelp and a fish make 20 litres of bio-fuel", "Bio-fuel takes a boat nearly as far as oil"]),
    n("boatNet", "Trawl net", Boat, 3, &["tug"], &[(Kelp, 6), (Wood, 2)], Fitting, "", &["Drag it behind the tug through a shoal"]),
    n("jetski", "Jet ski", Boat, 3, &["tug"], &[(Scrap, 5), (Kelp, 2)], Fitting, "", &["Small, quick and the quickest to turn"]),
    n("boatArm", "Crane arm", Boat, 4, &["boatNet"], &[(Scrap, 5), (Wood, 2)], Fitting, "", &["Lifts what lies under or beside the tug"]),
    n("engine", "Tuned engine", Boat, 5, &["boatNet", "tank"], &[(Scrap, 4), (Ore, 2)], Fitting, "", &["The tug is a fifth faster, and burns a fifth more"]),
    n("icehull", "Ice-strengthened hull", Boat, 5, &["tug", "tank"], &[(Scrap, 6), (Ore, 4)], Fitting, "", &["Your boat can work through ice", "The Ice Field and the Ice Cathedral open"]),
    n("speedboat", "Speedboat", Boat, 4, &["jetski"], &[(Scrap, 6), (Wood, 2)], Fitting, "", &["Over twice the tug's speed: fast enough to outrun a storm"]),
    n("hover", "Hovercraft", Boat, 4, &["jetski"], &[(Scrap, 6), (Kelp, 4), (Wood, 1)], Fitting, "", &["Rides over water, sand and ice alike: up the beach and on", "It slides: its way follows the bow only slowly"]),
    n("srn6", "SR.N6 hover ferry", Boat, 6, &["hover", "engine"], &[(Scrap, 10), (Ore, 4), (Kelp, 4)], Fitting, "", &["The hover ferry: over water and onto the land, steadier than the little one"]),
    // ── Air ──
    n("plane", "Seaplane", Air, 5, &["speedboat", "tank"], &[(Scrap, 9), (Ore, 3), (Wood, 3)], Fitting, "", &["Gather speed on the water and she lifts off", "The far seas come within reach"]),
    n("mbr2", "Beriev MBR-2", Air, 6, &["plane"], &[(Scrap, 8), (Wood, 6), (Ore, 2)], Fitting, "", &["The first Soviet flying boat: wooden, slow and steady, one engine pushing"]),
    n("blimp", "Blimp", Air, 6, &["plane"], &[(Kelp, 8), (Scrap, 5), (Ore, 1)], Fitting, "", &["Rises and sinks at any speed or none: it hangs where it is", "The wind carries it"]),
    n("be12", "Be-12 Chayka", Air, 7, &["mbr2"], &[(Scrap, 12), (Ore, 5), (Pearl, 1)], Fitting, "", &["The gull-winged rescue amphibian: twin turboprops, quick on the climb"]),
    n("v6", "SSSR-V6 airship", Air, 7, &["blimp"], &[(Kelp, 14), (Scrap, 10), (Ore, 4)], Fitting, "", &["The largest Soviet airship, and ponderous on the helm"]),
    n("be200", "Be-200 water bomber", Air, 8, &["be12"], &[(Scrap, 16), (Ore, 8), (Pearl, 2)], Fitting, "", &["A jet amphibian, and the fastest way anywhere"]),
    n("lun", "Lun ekranoplan", Air, 9, &["be200"], &[(Scrap, 24), (Ore, 12), (Pearl, 3)], Fitting, "", &["The Caspian Sea Monster: skims a few metres over the sea on its own cushion of air", "Turns as wide as a ship"]),
    // ── Building ──
    n("wind", "Marine turbine", Building, 1, &[], &[(Scrap, 3), (Wood, 1)], Plan, "", &["Power from the wind, more in a storm", "Built from here on"]),
    n("bed", "Hydroponic bed", Building, 1, &[], &[(Wood, 2), (Kelp, 1)], Plan, "", &["Greens under cover, on power", "Built from here on"]),
    n("battery", "Battery bank", Building, 2, &["wind"], &[(Scrap, 3), (Shell, 1)], Plan, "", &["Carries the day's power through the night", "Built from here on"]),
    n("desal", "Reverse osmosis", Building, 2, &["wind"], &[(Scrap, 3), (Shell, 2)], Plan, "", &["Fresh water from the sea, on power", "Built from here on"]),
    n("pen", "Fish pen", Building, 2, &["bed"], &[(Kelp, 3), (Wood, 1)], Plan, "", &["A pen under the water: a catch that piles up to collect", "Built from here on"]),
    n("wave", "Wave float", Building, 5, &["battery", "tank"], &[(Scrap, 5), (Ore, 1)], Plan, "", &["Power from the swell, day and night", "Built from here on"]),
    n("dock", "Drone dock", Building, 3, &["battery", "mask"], &[(Scrap, 4), (Pearl, 1)], Plan, "", &["Houses the builder drones that build under the water", "Built from here on"]),
    n("habitat", "Fish habitat", Building, 3, &["pen"], &[(Stone, 3), (Shell, 2)], Knack, "", &["Mussels and crabs off your own reef: hunger comes on a tenth slower"]),
    n("coral", "Coral nursery", Building, 4, &["habitat"], &[(Shell, 4), (Stone, 2)], Knack, "", &["You know the reef's life by its young: 3 more Renown for each creature entered"]),
    n("rovRack", "Drone racks", Building, 4, &["dock"], &[(Scrap, 3), (Wood, 2)], Knack, "", &["Each builder drone carries 5 parts a trip, not 3"]),
    n("rovLamps", "Drone floodlights", Building, 5, &["rovRack"], &[(Scrap, 3), (Shell, 2)], Knack, "", &["Brighter lamps on every builder drone", "Squid come half as often"]),
    n("rovThrust", "Tuned drone thrusters", Building, 5, &["rovRack", "tank"], &[(Scrap, 5), (Ore, 1)], Knack, "", &["Builder drones swim two fifths faster"]),
    n("rovShock", "Shock plates", Building, 6, &["rovLamps"], &[(Scrap, 5), (Pearl, 1)], Knack, "", &["A drone a squid takes hold of throws it off six times in ten"]),
    n("foundation", "Foundations", Building, 5, &["dock", "tank"], &[(Stone, 5), (Ore, 2)], Plan, "", &["Piles to the seabed, for the heavy works", "Opens the dredge and the oil rig"]),
    n("rig", "Oil rig", Building, 6, &["foundation", "drill"], &[(Ore, 8), (Scrap, 6)], Plan, "", &["Oil from under the seabed"]),
    n("dredge", "Dredge", Building, 6, &["foundation"], &[(Scrap, 5), (Ore, 3)], Plan, "", &["Ore up from the seabed into a hopper", "Built from here on"]),
    // ── People: keeping body and soul together, and the survey ──
    n("mast", "Radio mast", People, 2, &[], &[(Scrap, 3), (Shell, 1)], Plan, "", &["Hears the night's radio, and can send the survey home", "Built from here on"]),
    n("galley", "Galley", People, 2, &[], &[(Stone, 3), (Scrap, 2)], Knack, "", &["One more life", "Hunger comes on a quarter slower"]),
    n("desk", "Schoolroom desk", People, 3, &["mast"], &[(Wood, 4), (Shell, 2)], Plan, "", &["A desk and a lamp to write the survey at", "Built from here on"]),
    n("cot", "Sick-bay cot", People, 4, &["galley", "mask"], &[(Kelp, 4), (Pearl, 1)], Plan, "", &["One more life", "A lost life mends at dawn once the cot stands", "Built from here on"]),
    n("beacon", "Beacon", People, 4, &["mast"], &[(Stone, 4), (Shell, 3)], Plan, "", &["High on a tower: waves take less", "Built from here on"]),
    n("labbench", "Lab bench", People, 5, &["cot", "desk"], &[(Scrap, 4), (Pearl, 2)], Plan, "", &["3 more Renown for each creature entered in the Field Guide", "Built from here on"]),
    n("medchest", "Medicine chest", People, 6, &["cot", "drill"], &[(Fish, 4), (Kelp, 4), (Gem, 1)], Knack, "", &["One more life"]),
];
