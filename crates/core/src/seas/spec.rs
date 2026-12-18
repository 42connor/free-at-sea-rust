//! What each sea is: biomes.ts' table.
use super::{Climate, Family, SeaSpec};
use crate::ids::{SeaId, VillageStyle};
use glam::{Vec3, vec3};

/// The High Seas: every tint and number 1.
pub const HIGH: Climate = Climate { calm: 1.0, zenith: Vec3::ONE, horizon: Vec3::ONE, sun: Vec3::ONE, deep: Vec3::ONE, night_deep: Vec3::ONE, fish: 1.0, mine: 1.0, crops: 1.0, storms: 0.25, light: 1.0, mist: 0.0, murk: 1.0, glow: 0.08, cold: 0.25 };
/// The Tropics.
const WARM: Climate = deep(0.7, 1.9, 1.5, Climate { calm: 0.4, zenith: vec3(0.9, 1.08, 1.05), horizon: vec3(1.02, 1.06, 1.0), sun: vec3(1.05, 1.0, 0.92), fish: 0.8, mine: 0.8, crops: 1.4, storms: 0.15, light: 1.2, murk: 0.8, glow: 0.15, cold: 0.0, ..HIGH });
/// The Arctic.
const NORTH: Climate = deep(0.75, 0.95, 0.8, Climate { calm: 1.55, zenith: vec3(0.62, 0.7, 0.74), horizon: vec3(0.8, 0.84, 0.86), sun: vec3(0.78, 0.84, 0.95), fish: 1.6, mine: 1.7, crops: 0.6, storms: 0.45, light: 0.6, mist: 0.1, murk: 0.9, glow: 0.03, cold: 1.0, ..HIGH });
/// The same water by day and by night: all but the glowing sea's.
const fn deep(r: f32, g: f32, b: f32, mut c: Climate) -> Climate { c.deep = vec3(r, g, b); c.night_deep = c.deep; c }

static CLIMATES: [Climate; SeaId::COUNT] = {
    let mut t = [HIGH; SeaId::COUNT];
    t[SeaId::Isles as usize] = WARM;
    t[SeaId::Blue as usize] = deep(0.52, 1.5, 1.9, Climate { zenith: vec3(0.86, 1.04, 1.1), murk: 0.6, ..WARM });
    t[SeaId::Volcano as usize] = deep(0.6, 1.25, 1.15, Climate { calm: 0.7, zenith: vec3(0.9, 0.95, 0.98), horizon: vec3(1.1, 1.0, 0.88), sun: vec3(1.1, 0.96, 0.82), fish: 0.9, mine: 1.7, crops: 1.5, storms: 0.22, light: 1.05, mist: 0.08, murk: 1.1, ..WARM });
    t[SeaId::Mangrove as usize] = deep(0.8, 1.55, 0.85, Climate { calm: 0.3, zenith: vec3(0.9, 1.04, 0.98), horizon: vec3(1.0, 1.08, 0.95), fish: 1.5, mine: 0.5, crops: 1.3, storms: 0.2, light: 1.05, mist: 0.1, murk: 1.6, glow: 0.3, ..WARM });
    t[SeaId::Lake as usize] = deep(0.75, 1.3, 1.05, Climate { calm: 0.05, zenith: vec3(0.95, 1.02, 1.05), horizon: vec3(1.0, 1.04, 1.04), sun: vec3(1.04, 1.0, 0.95), crops: 1.2, storms: 0.0, light: 1.1, murk: 0.7, glow: 0.0, cold: 0.1, ..HIGH });
    t[SeaId::Kelp as usize] = deep(0.7, 1.2, 0.8, Climate { calm: 1.15, zenith: vec3(0.84, 0.9, 0.95), horizon: vec3(0.92, 0.96, 0.98), sun: vec3(0.92, 0.95, 1.0), fish: 1.5, mine: 1.1, crops: 0.85, storms: 0.32, light: 0.85, mist: 0.16, murk: 1.25, cold: 0.4, ..HIGH });
    t[SeaId::Karst as usize] = deep(0.5, 1.85, 0.88, Climate { calm: 0.25, zenith: vec3(0.88, 1.0, 1.0), horizon: vec3(1.0, 1.06, 1.02), fish: 1.1, mine: 1.3, crops: 1.0, storms: 0.12, light: 0.95, mist: 0.16, murk: 1.2, ..WARM });
    t[SeaId::Ice as usize] = NORTH;
    t[SeaId::Glow as usize] = Climate { night_deep: vec3(0.5, 9.0, 7.5), ..deep(0.6, 1.6, 1.7, Climate { calm: 0.35, zenith: vec3(0.86, 1.0, 1.1), fish: 1.4, storms: 0.08, light: 1.15, murk: 0.7, glow: 1.6, ..WARM }) };
    t[SeaId::Drift as usize] = deep(0.6, 1.5, 1.4, Climate { calm: 0.5, zenith: vec3(0.9, 1.04, 1.08), fish: 1.3, mine: 1.2, crops: 1.6, light: 1.15, mist: 0.05, murk: 0.9, ..WARM });
    t[SeaId::Graveyard as usize] = deep(1.15, 1.45, 0.5, Climate { calm: 0.06, zenith: vec3(0.92, 0.96, 0.9), horizon: vec3(1.04, 1.04, 0.94), sun: vec3(0.9, 0.9, 0.82), fish: 0.7, mine: 1.4, crops: 0.8, storms: 0.0, light: 0.8, mist: 0.6, murk: 1.5, ..WARM });
    t[SeaId::Maelstrom as usize] = deep(0.6, 0.95, 1.0, Climate { calm: 1.2, zenith: vec3(0.6, 0.64, 0.7), horizon: vec3(0.74, 0.78, 0.82), sun: vec3(0.7, 0.74, 0.8), fish: 1.2, mine: 2.0, storms: 0.9, light: 0.6, mist: 0.1, murk: 1.3, cold: 0.3, ..HIGH });
    t[SeaId::Drowned as usize] = deep(0.4, 1.7, 2.3, Climate { calm: 0.3, zenith: vec3(0.82, 1.0, 1.16), horizon: vec3(0.98, 1.06, 1.08), fish: 1.2, mine: 1.6, storms: 0.05, light: 1.3, murk: 0.3, ..WARM });
    t[SeaId::Cathedral as usize] = deep(0.6, 1.25, 1.4, Climate { calm: 0.6, zenith: vec3(0.58, 0.72, 0.86), horizon: vec3(0.82, 0.9, 0.96), sun: vec3(0.8, 0.9, 1.05), fish: 1.2, mine: 1.4, storms: 0.2, light: 0.7, mist: 0.12, murk: 0.5, ..NORTH });
    t
};
pub fn climate(id: SeaId) -> &'static Climate { &CLIMATES[id as usize] }
/// Six seas are found, not charted.
pub fn mythical(id: SeaId) -> bool { matches!(id, SeaId::Glow | SeaId::Drift | SeaId::Graveyard | SeaId::Maelstrom | SeaId::Drowned | SeaId::Cathedral) }
pub fn family(id: SeaId) -> Family {
    match id {
        SeaId::Lake | SeaId::Kelp | SeaId::HighSeas | SeaId::Maelstrom => Family::HighSeas,
        SeaId::Ice | SeaId::Cathedral => Family::North,
        _ => Family::Lagoon,
    }
}

struct Words { label: &'static str, land: &'static str, yields: &'static str, hazards: &'static str, landmark: &'static str, needs: &'static str, found: &'static str, village: Option<VillageStyle>, renown: u32 }
pub fn of(id: SeaId) -> SeaSpec {
    use VillageStyle::*;
    let w = match id {
        SeaId::Isles => Words {
            label: "Coral Isles", village: Some(Stilt), renown: 10, needs: "", found: "",
            land: "Seven wooded islands: twin hills, a sand spit, a ring of sand round a lagoon, a lighthouse rock",
            yields: "Fruit, timber and shells ashore; seagrass and pearls on the shelf",
            hazards: "Gaunts ashore after dark; reef sharks", landmark: "The lighthouse",
        },
        SeaId::Blue => Words {
            label: "Blue Water", village: None, renown: 10, found: "",
            needs: "Nowhere to land: a base the tug can push, or the still and jerrycans",
            land: "No land: a warm gyre, a kilometre deep and clear to the bottom of the light",
            yields: "Tuna and sailfish under the bait balls; whatever drifts",
            hazards: "No shelter, and nothing to stand on", landmark: "None",
        },
        SeaId::Volcano => Words {
            label: "Fire Islands", village: Some(Stilt), renown: 15, found: "",
            needs: "A tug, the pick or the drill for its ore shelf, and the kelp-cloth suit against the vents",
            land: "A cone with a smoking crater, black sand, old lava running into the sea, steam vents on the flanks",
            yields: "Ore and stone thick on the black shelf; the richest soil there is",
            hazards: "Scalding vents; ash squalls", landmark: "The smoke over the crater",
        },
        SeaId::Mangrove => Words {
            label: "Mangrove Coast", village: Some(Boardwalk), renown: 15, found: "", needs: "A tug, to get there and back",
            land: "A low mainland shore: mangroves standing in the shallows on their roots, creeks, mud banks, jungle behind",
            yields: "Fish in the roots: the nursery of the whole sea; timber",
            hazards: "Murky water; afternoon squalls", landmark: "The long green line of the shore",
        },
        SeaId::Lake => Words {
            label: "Lake", village: Some(Harbour), renown: 5, needs: "", found: "",
            land: "Fresh water ringed by wooded hills and snow peaks, a village on the shore, jetties and buoys, a channel out to the sea",
            yields: "Still water to build on and learn in; pine and stone",
            hazards: "None to speak of: no storms and no current", landmark: "The snow peaks",
        },
        SeaId::Kelp => Words {
            label: "Kelp Coast", village: Some(Harbour), renown: 15, found: "", needs: "A tug, to get there and back",
            land: "Cold cliffs and pine headlands, sea stacks and an arch standing off them, kelp forest in every channel",
            yields: "Kelp by the boatload and the fish that live in it; pine",
            hazards: "Swell on the rocks; fog", landmark: "The arch and the tall stack",
        },
        SeaId::HighSeas => Words {
            label: "High Seas", village: None, renown: 10, found: "",
            needs: "The speedboat to outrun the storms, or ballast under the base",
            land: "No land: grey open ocean and a long swell",
            yields: "Wind for turbines; ore on the deep floor; whales",
            hazards: "Storms a quarter of the time, and nowhere to hide from them", landmark: "None",
        },
        SeaId::Karst => Words {
            label: "Stone Forest", village: Some(Stilt), renown: 20, found: "", needs: "A tug, to get there and back",
            land: "Limestone towers straight out of green water, undercut at the tide line, jungle on their tops; an arch, and a lagoon hidden inside a ring of cliff",
            yields: "Stone; sheltered water behind every tower; pearls in the coves",
            hazards: "A maze in the mist", landmark: "The Sentinel, the tallest tower",
        },
        SeaId::Ice => Words {
            label: "Ice Field", village: Some(Ice), renown: 20, found: "", needs: "Cold: the kelp-cloth suit and an ice hull",
            land: "Pack ice and bergs: tabular ones the size of islands, pinnacles, floes to step between",
            yields: "Ore and oil under the cold floor; herring; seals and whales",
            hazards: "The cold kills a swimmer; big seas", landmark: "The great tabular berg",
        },
        SeaId::Glow => Words {
            label: "Glowing Sea", village: Some(Stilt), renown: 40,
            needs: "A long way: the seaplane, or a tug and the still; a bow lamp", found: "Found by night: the sea lights up",
            land: "Open water over pale shoals and standing stones; by night every wave, wake and stroke is lit blue-green",
            yields: "Pearls on the shoals; fish that come to the light",
            hazards: "Whatever else comes to the light", landmark: "The ring of standing stones",
        },
        SeaId::Drift => Words {
            label: "Floating Isles", village: Some(Stilt), renown: 40, needs: "A long way: the seaplane", found: "Found far out, down-current of the volcano",
            land: "Islands that float: rafts of pumice grown over with palms, held together by giant kelp that hangs to the dark",
            yields: "Pumice stone, fruit, and soil that needs no ground",
            hazards: "Nothing under them but the deep", landmark: "The great raft and its trees",
        },
        SeaId::Graveyard => Words {
            label: "Ship Graveyard", village: Some(Boardwalk), renown: 50,
            needs: "The telescope to steer the fog, and a crane arm for the holds", found: "Found in the fog bank beyond Blue Water",
            land: "A becalmed sea choked with weed, and the ships it never let go: hulks, masts and a liner's bow in the fog",
            yields: "Scrap and timber by the hold-full; cargo nobody came back for",
            hazards: "No wind, thick weed, fog that hides the way out", landmark: "The liner's bow standing out of the fog",
        },
        SeaId::Maelstrom => Words {
            label: "Maelstrom", village: None, renown: 60,
            needs: "The speedboat through the storm, or the sub under it", found: "Found through the storm: the eye is calm",
            land: "A storm that never leaves, the sea turning under it round black rock teeth, and at its heart a still eye",
            yields: "In the eye, what the whirl has gathered: ore, scrap, pearls",
            hazards: "The storm, the turning current and the rocks", landmark: "The wall of cloud; the teeth round the eye",
        },
        SeaId::Drowned => Words {
            label: "Drowned City", village: None, renown: 60,
            needs: "The seaplane to get there; an air bottle or the sub for the dive", found: "Found far out, beyond the Glowing Sea",
            land: "Clear deep water over a city: colonnades, a temple, an avenue of statues; a colossus stands head and shoulders out",
            yields: "Marble, and what was left in the temple",
            hazards: "Deep dives; a long way from anywhere", landmark: "The colossus",
        },
        SeaId::Cathedral => Words {
            label: "Ice Cathedral", village: Some(Ice), renown: 60,
            needs: "Cold: an ice hull, the kelp-cloth suit and the oil lamp", found: "Found beyond the Ice Field: its spires shine under a full moon",
            land: "One berg carved hollow: a nave of blue ice open to the sea, arches, spires taller than any mast",
            yields: "Clear ice and the old things frozen into it",
            hazards: "The cold; ice falling", landmark: "The spires: they shine under a full moon",
        },
    };
    SeaSpec { id, label: w.label, mythical: mythical(id), family: family(id), land: w.land, yields: w.yields, hazards: w.hazards, landmark: w.landmark, needs: w.needs, found: w.found, climate: *climate(id), village: w.village, renown: w.renown, start: !mythical(id) }
}
