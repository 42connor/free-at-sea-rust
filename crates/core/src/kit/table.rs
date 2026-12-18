//! What every part is, weighs, makes and costs (blocks.ts PARTS and COSTS, machines.ts).
use super::{Group, PartSpec, Slot, Walk};
use crate::{ids::PartId, items::Item};

/// One to a part, in the order of `PartId`.
pub static SPECS: [PartSpec; PartId::COUNT] = [
    PartSpec { id: PartId::Floor, label: "Deck", about: "Larch boards on joists: a floor, and the roof of the room under it", slot: Slot::Floor, walk: Walk::Stand, group: Group::Build, kg: 190.0, m3: 0.35, seals: true, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Boards","Grating","Concrete","Tiles"], plan: "" },
    PartSpec { id: PartId::Wall, label: "Wall", about: "Lapped boards on a frame, 3 m to the plate", slot: Slot::Edge, walk: Walk::Stop, group: Group::Build, kg: 230.0, m3: 0.3, seals: true, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Boards","Shingles","Render","Corrugated"], plan: "" },
    PartSpec { id: PartId::Window, label: "Window", about: "A sash window with shutters, in a boarded wall", slot: Slot::Edge, walk: Walk::Stop, group: Group::Build, kg: 210.0, m3: 0.3, seals: true, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Boards","Shingles","Render","Corrugated"], plan: "" },
    PartSpec { id: PartId::Door, label: "Door", about: "A panelled door: shut behind whoever goes through", slot: Slot::Edge, walk: Walk::Door, group: Group::Build, kg: 200.0, m3: 0.3, seals: true, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Boards","Shingles","Render","Corrugated"], plan: "" },
    PartSpec { id: PartId::Rail, label: "Rail", about: "A hand rail on turned posts, a metre high", slot: Slot::Edge, walk: Walk::Stop, group: Group::Build, kg: 30.0, m3: 0.02, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Timber","Steel","Rope","Half wall"], plan: "" },
    PartSpec { id: PartId::Roof, label: "Roof", about: "Clay tile on battens: one slope, rising away from whoever lays it", slot: Slot::Fill, walk: Walk::Stop, group: Group::Build, kg: 260.0, m3: 0.4, seals: true, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Clay tile","Slate","Corrugated","Palm thatch","Solar tiles"], plan: "" },
    PartSpec { id: PartId::Stair, label: "Stair", about: "A ship's stair: up a storey in a cell's length", slot: Slot::Fill, walk: Walk::Stair, group: Group::Build, kg: 160.0, m3: 0.2, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Timber","Steel"], plan: "" },
    PartSpec { id: PartId::Float, label: "Pontoon", about: "Foam in a moulded skin: 380 kg, and lifts 6 tonnes when it is under", slot: Slot::Fill, walk: Walk::Stand, group: Group::Build, kg: 380.0, m3: 6.2, seals: true, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Foam pontoon","Steel drums","Concrete caisson"], plan: "" },
    PartSpec { id: PartId::Ballast, label: "Ballast", about: "Cast concrete, 14 tonnes: low down, it steadies what stands over it", slot: Slot::Fill, walk: Walk::Stand, group: Group::Build, kg: 14000.0, m3: 6.2, seals: true, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Standard"], plan: "" },
    PartSpec { id: PartId::Leg, label: "Steel leg", about: "Galvanised tube with a flange at each end: the sea runs past it", slot: Slot::Fill, walk: Walk::None, group: Group::Build, kg: 120.0, m3: 0.05, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Standard"], plan: "" },
    PartSpec { id: PartId::Hull, label: "Hull wall", about: "Steel plate between frames, with a port of thick glass: for rooms under the water", slot: Slot::Edge, walk: Walk::Stop, group: Group::Build, kg: 900.0, m3: 0.4, seals: true, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["With a port","Plain plate"], plan: "hull" },
    PartSpec { id: PartId::Glass, label: "Glass wall", about: "Cast acrylic in a steel frame, as an aquarium's: for looking out from under the water", slot: Slot::Edge, walk: Walk::Stop, group: Group::Build, kg: 700.0, m3: 0.4, seals: true, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Framed","One sheet"], plan: "hull" },
    PartSpec { id: PartId::Lock, label: "Lock door", about: "A round pressure door in a steel wall: the way into a dry room from the sea", slot: Slot::Edge, walk: Walk::Door, group: Group::Build, kg: 800.0, m3: 0.4, seals: true, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Standard"], plan: "hull" },
    PartSpec { id: PartId::Post, label: "Post", about: "A post or a column in the middle of a cell: walked round, not stopped by", slot: Slot::Fill, walk: Walk::Post, group: Group::Fit, kg: 70.0, m3: 0.03, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Timber","Steel column"], plan: "" },
    PartSpec { id: PartId::Lamp, label: "Lamp", about: "A lamp on a post, lit after dark while there is charge", slot: Slot::Fill, walk: Walk::Post, group: Group::Fit, kg: 25.0, m3: 0.01, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Lantern","Street lamp"], plan: "" },
    PartSpec { id: PartId::Awning, label: "Awning", about: "Striped canvas on a frame, over the cell outside a wall: turn it to face the wall", slot: Slot::Fill, walk: Walk::None, group: Group::Fit, kg: 20.0, m3: 0.0, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Striped","Plain"], plan: "" },
    PartSpec { id: PartId::Bunk, label: "Bunk", about: "Two berths, one over the other: sleeps two", slot: Slot::Fill, walk: Walk::Stop, group: Group::Fit, kg: 90.0, m3: 0.1, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 2, styles: &["Standard"], plan: "" },
    PartSpec { id: PartId::Table, label: "Table", about: "A table and two chairs", slot: Slot::Fill, walk: Walk::Stop, group: Group::Fit, kg: 40.0, m3: 0.05, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Standard"], plan: "" },
    PartSpec { id: PartId::Planter, label: "Planter", about: "A raised bed of herbs and greens, 10 kg a year from 2 m² of soil: 0.03 kg a day, under open sky", slot: Slot::Fill, walk: Walk::Stop, group: Group::Fit, kg: 300.0, m3: 0.2, seals: false, power: 0.0, water: 0.0, food: 0.03, needs: "sky", sleeps: 0, styles: &["Standard"], plan: "" },
    PartSpec { id: PartId::Solar, label: "Solar panel", about: "220 W/m² at peak, 15% of that round the clock: 1.8 kWh a day, under open sky", slot: Slot::Fill, walk: Walk::Stop, group: Group::Live, kg: 60.0, m3: 0.05, seals: false, power: 1.8, water: 0.0, food: 0.0, needs: "sky", sleeps: 0, styles: &["Standard"], plan: "" },
    PartSpec { id: PartId::Wind, label: "Marine turbine", about: "400 W in a 24-knot wind, a quarter of that on the average day: 2.4 kWh a day, under open sky", slot: Slot::Fill, walk: Walk::Stop, group: Group::Live, kg: 90.0, m3: 0.05, seals: false, power: 2.4, water: 0.0, food: 0.0, needs: "sky", sleeps: 0, styles: &["Standard"], plan: "wind" },
    PartSpec { id: PartId::Wave, label: "Wave float", about: "A 10 kW floater on an arm, a fifth of that on the average sea: 48 kWh a day, at the waterline", slot: Slot::Fill, walk: Walk::Stop, group: Group::Live, kg: 1800.0, m3: 4.0, seals: false, power: 48.0, water: 0.0, food: 0.0, needs: "waterline", sleeps: 0, styles: &["Standard"], plan: "wave" },
    PartSpec { id: PartId::Battery, label: "Battery bank", about: "Carries the night for the panels: 20 kWh, half its 40 kWh of lead-acid", slot: Slot::Fill, walk: Walk::Stop, group: Group::Live, kg: 1200.0, m3: 1.5, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Standard"], plan: "battery" },
    PartSpec { id: PartId::Desal, label: "Reverse osmosis", about: "Sea water through a membrane: 1 m³ of fresh a day for 4.5 kWh", slot: Slot::Fill, walk: Walk::Stop, group: Group::Live, kg: 400.0, m3: 0.8, seals: false, power: -4.5, water: 1.0, food: 0.0, needs: "", sleeps: 0, styles: &["Standard"], plan: "desal" },
    PartSpec { id: PartId::Tank, label: "Water tank", about: "3 m³ of fresh water, and the rain off whatever roof drains to it", slot: Slot::Fill, walk: Walk::Stop, group: Group::Live, kg: 250.0, m3: 3.2, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Standard"], plan: "" },
    PartSpec { id: PartId::Bed, label: "Hydroponic bed", about: "Lettuce under cover, 32 kg per m² a year: 0.2 kg a day, for 0.6 kWh of pumps and light", slot: Slot::Fill, walk: Walk::Stop, group: Group::Live, kg: 180.0, m3: 0.3, seals: false, power: -0.6, water: 0.0, food: 0.2, needs: "", sleeps: 0, styles: &["Standard"], plan: "bed" },
    PartSpec { id: PartId::Mussel, label: "Mussel line", about: "Rope under the water, 11 kg of mussels a metre a year: 0.25 kg a day, and shells to collect", slot: Slot::Fill, walk: Walk::None, group: Group::Live, kg: 60.0, m3: 0.05, seals: false, power: 0.0, water: 0.0, food: 0.25, needs: "under", sleeps: 0, styles: &["Standard"], plan: "" },
    PartSpec { id: PartId::Kelp, label: "Kelp line", about: "Sugar kelp, 6 to 9 kg a metre of line a year: 0.18 kg a day, and kelp to cut, under the water", slot: Slot::Fill, walk: Walk::None, group: Group::Live, kg: 40.0, m3: 0.05, seals: false, power: 0.0, water: 0.0, food: 0.18, needs: "under", sleeps: 0, styles: &["Standard"], plan: "" },
    PartSpec { id: PartId::Dock, label: "Drone dock", about: "A gantry and cradle at the water's edge: houses four builder drones and charges them, 2 kWh a day; they build what is marked under the water", slot: Slot::Fill, walk: Walk::Stop, group: Group::Live, kg: 650.0, m3: 0.4, seals: false, power: -2.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Standard"], plan: "dock" },
    PartSpec { id: PartId::Pen, label: "Fish pen", about: "A net hung under the water from a ring of floats: two fish a day, piling up in it to be collected", slot: Slot::Fill, walk: Walk::None, group: Group::Live, kg: 150.0, m3: 0.1, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "under", sleeps: 0, styles: &["Standard"], plan: "pen" },
    PartSpec { id: PartId::Workbench, label: "Workbench", about: "A timber bench with a vice and the tools hung over it: where things are made", slot: Slot::Fill, walk: Walk::Stop, group: Group::Fit, kg: 120.0, m3: 0.1, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Standard"], plan: "" },
    PartSpec { id: PartId::Fueltank, label: "Fuel tank", about: "A bunded steel tank and a pump with its hose: the base's fuel, and a boat moored near is filled from it", slot: Slot::Fill, walk: Walk::Stop, group: Group::Fit, kg: 420.0, m3: 0.6, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Standard"], plan: "" },
    PartSpec { id: PartId::Cleat, label: "Mooring cleat", about: "A cast cleat on a fender board at a deck's edge: boats berth against it", slot: Slot::Edge, walk: Walk::None, group: Group::Fit, kg: 15.0, m3: 0.01, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Standard"], plan: "" },
    PartSpec { id: PartId::Stall, label: "Trade stall", about: "A counter under a striped awning, to lay things out on", slot: Slot::Fill, walk: Walk::Stop, group: Group::Fit, kg: 140.0, m3: 0.1, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Standard"], plan: "" },
    PartSpec { id: PartId::Mast, label: "Radio mast", about: "A guyed aerial and a set in a box: hears the weather coming; 0.5 kWh a day, under open sky", slot: Slot::Fill, walk: Walk::Stop, group: Group::Live, kg: 90.0, m3: 0.05, seals: false, power: -0.5, water: 0.0, food: 0.0, needs: "sky", sleeps: 0, styles: &["Standard"], plan: "mast" },
    PartSpec { id: PartId::Beacon, label: "Beacon", about: "A lantern room on a stone base: seen from far off, and it halves what a storm takes", slot: Slot::Fill, walk: Walk::Stop, group: Group::Live, kg: 220.0, m3: 0.1, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "sky", sleeps: 0, styles: &["Standard"], plan: "beacon" },
    PartSpec { id: PartId::Cot, label: "Sick-bay cot", about: "A cot and a cabinet of dressings: sleeps one, and a life lost mends here at dawn", slot: Slot::Fill, walk: Walk::Stop, group: Group::Fit, kg: 60.0, m3: 0.05, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 1, styles: &["Standard"], plan: "cot" },
    PartSpec { id: PartId::Desk, label: "Desk", about: "A schoolroom desk and its bench, a slate and a lamp: somewhere to write it all down", slot: Slot::Fill, walk: Walk::Stop, group: Group::Fit, kg: 45.0, m3: 0.05, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Standard"], plan: "desk" },
    PartSpec { id: PartId::Labbench, label: "Lab bench", about: "A bench of glassware, a microscope and a fume hood, for 1.5 kWh a day", slot: Slot::Fill, walk: Walk::Stop, group: Group::Live, kg: 200.0, m3: 0.15, seals: false, power: -1.5, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Standard"], plan: "labbench" },
    PartSpec { id: PartId::Dredge, label: "Dredge", about: "A suction head on a boom, and a hopper: ore up off the seabed, for 3 kWh a day, under the water", slot: Slot::Fill, walk: Walk::Stop, group: Group::Live, kg: 2200.0, m3: 1.2, seals: false, power: -3.0, water: 0.0, food: 0.0, needs: "under", sleeps: 0, styles: &["Standard"], plan: "dredge" },
    PartSpec { id: PartId::Crane, label: "Crane", about: "A slewing jib on a post, out over the deck's edge: it swings what is stowed or sold between the deck and a boat alongside", slot: Slot::Fill, walk: Walk::Stop, group: Group::Fit, kg: 320.0, m3: 0.15, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Standard"], plan: "" },
    PartSpec { id: PartId::Pane, label: "Glass pane", about: "A storey of float glass in a slim frame, or butt-jointed with no frame at all: a wall to see through, above the water", slot: Slot::Edge, walk: Walk::Stop, group: Group::Build, kg: 60.0, m3: 0.05, seals: true, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Framed","Frameless"], plan: "" },
    PartSpec { id: PartId::Glassblock, label: "Glass block", about: "Hollow blocks of pressed glass laid in mortar: a cell of solid wall that lets the light through", slot: Slot::Fill, walk: Walk::Stop, group: Group::Build, kg: 1100.0, m3: 2.4, seals: true, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Standard"], plan: "" },
    PartSpec { id: PartId::Glassfloor, label: "Glass floor", about: "Laminated glass on a steel frame: a floor to stand on and see the sea under", slot: Slot::Floor, walk: Walk::Stand, group: Group::Build, kg: 240.0, m3: 0.3, seals: true, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Framed","One sheet"], plan: "" },
    PartSpec { id: PartId::Ladder, label: "Ladder", about: "A steep ladder up a storey, where a stair will not fit", slot: Slot::Fill, walk: Walk::Stair, group: Group::Build, kg: 30.0, m3: 0.03, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Timber","Steel"], plan: "" },
    PartSpec { id: PartId::Gate, label: "Gate", about: "A rail with a gate in it, standing open: walked through in its middle", slot: Slot::Edge, walk: Walk::Door, group: Group::Build, kg: 35.0, m3: 0.02, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Timber","Steel"], plan: "" },
    PartSpec { id: PartId::Bench, label: "Bench", about: "A slatted bench to sit and look at the sea from", slot: Slot::Fill, walk: Walk::Stop, group: Group::Fit, kg: 35.0, m3: 0.04, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Standard"], plan: "" },
    PartSpec { id: PartId::Palm, label: "Potted palm", about: "A young coconut palm in a glazed pot: walked round", slot: Slot::Fill, walk: Walk::Post, group: Group::Fit, kg: 80.0, m3: 0.05, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Standard"], plan: "" },
    PartSpec { id: PartId::Flowers, label: "Flower box", about: "A timber box of flowers along a deck's edge", slot: Slot::Edge, walk: Walk::Stop, group: Group::Fit, kg: 45.0, m3: 0.03, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Geraniums","Marigolds","Lavender"], plan: "" },
    PartSpec { id: PartId::Herbs, label: "Herb pots", about: "Basil, mint and thyme in clay pots: a handful a day for the pot, under open sky", slot: Slot::Fill, walk: Walk::Stop, group: Group::Fit, kg: 30.0, m3: 0.02, seals: false, power: 0.0, water: 0.0, food: 0.01, needs: "sky", sleeps: 0, styles: &["Standard"], plan: "" },
    PartSpec { id: PartId::Vines, label: "Hanging vines", about: "Ivy and bougainvillea trailing from a beam along a cell's edge", slot: Slot::Edge, walk: Walk::None, group: Group::Fit, kg: 12.0, m3: 0.0, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Ivy","Bougainvillea"], plan: "" },
    PartSpec { id: PartId::Pump, label: "Sump pump", about: "An electric pump on a room's floor, its hose out through the wall: the sea out of a room shut in under the water, 2 m³ a second, for 1 kWh a day", slot: Slot::Fill, walk: Walk::Stop, group: Group::Live, kg: 140.0, m3: 0.15, seals: false, power: -1.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Standard"], plan: "pump" },
    PartSpec { id: PartId::Chest, label: "Chest", about: "A lidded sea chest: what is stowed in one is to hand at them all", slot: Slot::Fill, walk: Walk::Stop, group: Group::Fit, kg: 60.0, m3: 0.2, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Standard"], plan: "" },
    PartSpec { id: PartId::Plinth, label: "Plinth", about: "A stone stand for what a legend leaves behind: shown here, it lends its power to the base", slot: Slot::Fill, walk: Walk::Stop, group: Group::Fit, kg: 260.0, m3: 0.12, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Standard"], plan: "" },
    PartSpec { id: PartId::Smelter, label: "Smelter", about: "A small furnace of stone and fired sand: load it, feed it wood or charcoal, and it works on while you are away. Scrap and ore to iron and copper, sand to glass, clay to brick", slot: Slot::Fill, walk: Walk::Stop, group: Group::Fit, kg: 900.0, m3: 0.6, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Standard"], plan: "" },
    PartSpec { id: PartId::Craftbench, label: "Crafting table", about: "An iron-topped bench with a vice, a lathe and a rack of files: everything the workbench makes, and what wants metal, glass and gears", slot: Slot::Fill, walk: Walk::Stop, group: Group::Fit, kg: 180.0, m3: 0.12, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Standard"], plan: "" },
    PartSpec { id: PartId::Stove, label: "Stove", about: "A brick range with an iron plate and a flue: fish cooked on it feeds nearly twice as much, and it warms whoever stands by", slot: Slot::Fill, walk: Walk::Stop, group: Group::Fit, kg: 420.0, m3: 0.3, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Standard"], plan: "" },
    PartSpec { id: PartId::Barrel, label: "Rain barrel", about: "A coopered barrel under a funnel of plank: 40 litres of rain on the average day, under open sky", slot: Slot::Fill, walk: Walk::Stop, group: Group::Live, kg: 70.0, m3: 0.25, seals: false, power: 0.0, water: 0.04, food: 0.0, needs: "sky", sleeps: 0, styles: &["Standard"], plan: "" },
    PartSpec { id: PartId::Signal, label: "Signal fire", about: "An iron basket of charcoal on a stone foot: lit from dusk, seen from far off, and nothing that walks the dark comes near", slot: Slot::Fill, walk: Walk::Stop, group: Group::Fit, kg: 160.0, m3: 0.08, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "sky", sleeps: 0, styles: &["Standard"], plan: "" },
    PartSpec { id: PartId::Brickwall, label: "Brick wall", about: "Fired brick laid in courses, 3 m to the plate: it stands where boards would go in a storm", slot: Slot::Edge, walk: Walk::Stop, group: Group::Build, kg: 640.0, m3: 0.35, seals: true, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Red brick","Whitewashed"], plan: "" },
    PartSpec { id: PartId::Ironrail, label: "Iron rail", about: "Wrought bars between cast posts, a metre high", slot: Slot::Edge, walk: Walk::Stop, group: Group::Build, kg: 45.0, m3: 0.02, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Standard"], plan: "" },
    PartSpec { id: PartId::Fence, label: "Fence", about: "Split posts and three rails of timber, a metre high: set it on the earth or along a deck, and lay another on it to raise it", slot: Slot::Edge, walk: Walk::Stop, group: Group::Build, kg: 28.0, m3: 0.02, seals: false, power: 0.0, water: 0.0, food: 0.0, needs: "", sleeps: 0, styles: &["Post and rail"], plan: "" },
];

/// One bill a style, in the order of the part's styles; a single one is for them all.
pub fn prices(id: PartId) -> &'static [&'static [(Item, u16)]] {
    match id {
        PartId::Floor => &[&[(Item::Wood, 3)], &[(Item::Scrap, 2)], &[(Item::Stone, 3), (Item::Scrap, 1)], &[(Item::Wood, 2), (Item::Stone, 1)]],
        PartId::Wall => &[&[(Item::Wood, 3)], &[(Item::Wood, 3)], &[(Item::Wood, 2), (Item::Stone, 2)], &[(Item::Wood, 2), (Item::Scrap, 1)]],
        PartId::Window => &[&[(Item::Wood, 2), (Item::Shell, 2), (Item::Stone, 1)]],
        PartId::Door => &[&[(Item::Wood, 3), (Item::Scrap, 1)]],
        PartId::Rail => &[&[(Item::Wood, 1)], &[(Item::Scrap, 1)], &[(Item::Wood, 1), (Item::Kelp, 1)], &[(Item::Wood, 2)]],
        PartId::Roof => &[&[(Item::Wood, 2), (Item::Stone, 2)], &[(Item::Wood, 2), (Item::Stone, 2)], &[(Item::Wood, 2), (Item::Scrap, 2)], &[(Item::Wood, 2), (Item::Kelp, 3)], &[(Item::Wood, 2), (Item::Shell, 2), (Item::Stone, 1), (Item::Ore, 1)]],
        PartId::Stair => &[&[(Item::Wood, 2)], &[(Item::Scrap, 2)]],
        PartId::Float => &[&[(Item::Kelp, 4), (Item::Wood, 1)], &[(Item::Scrap, 4)], &[(Item::Stone, 5), (Item::Scrap, 1)]],
        PartId::Ballast => &[&[(Item::Stone, 10), (Item::Shell, 2)]],
        PartId::Leg => &[&[(Item::Scrap, 2)]],
        PartId::Hull => &[&[(Item::Scrap, 4), (Item::Ore, 2)], &[(Item::Scrap, 5), (Item::Ore, 2)]],
        PartId::Glass => &[&[(Item::Scrap, 2), (Item::Shell, 4), (Item::Stone, 2)], &[(Item::Scrap, 1), (Item::Shell, 5), (Item::Stone, 3)]],
        PartId::Lock => &[&[(Item::Scrap, 4), (Item::Ore, 3)]],
        PartId::Post => &[&[(Item::Wood, 1)], &[(Item::Scrap, 1)]],
        PartId::Lamp => &[&[(Item::Scrap, 1), (Item::Shell, 1)], &[(Item::Scrap, 2), (Item::Shell, 1)]],
        PartId::Awning => &[&[(Item::Wood, 1), (Item::Kelp, 2)]],
        PartId::Bunk => &[&[(Item::Wood, 2), (Item::Kelp, 2)]],
        PartId::Table => &[&[(Item::Wood, 1)]],
        PartId::Planter => &[&[(Item::Wood, 2), (Item::Kelp, 3)]],
        PartId::Solar => &[&[(Item::Scrap, 2), (Item::Ore, 1), (Item::Shell, 2), (Item::Stone, 1)]],
        PartId::Wind => &[&[(Item::Scrap, 3), (Item::Ore, 2), (Item::Wood, 1)]],
        PartId::Wave => &[&[(Item::Scrap, 8), (Item::Ore, 5), (Item::Pearl, 1)]],
        PartId::Battery => &[&[(Item::Scrap, 2), (Item::Ore, 4), (Item::Pearl, 1)]],
        PartId::Desal => &[&[(Item::Scrap, 3), (Item::Ore, 2), (Item::Shell, 1)]],
        PartId::Tank => &[&[(Item::Scrap, 3)]],
        PartId::Bed => &[&[(Item::Wood, 1), (Item::Scrap, 2), (Item::Kelp, 2)]],
        PartId::Mussel => &[&[(Item::Kelp, 3), (Item::Stone, 1)]],
        PartId::Kelp => &[&[(Item::Kelp, 2), (Item::Stone, 1)]],
        PartId::Dock => &[&[(Item::Scrap, 8), (Item::Ore, 3)]],
        PartId::Pen => &[&[(Item::Kelp, 3), (Item::Wood, 2), (Item::Scrap, 1)]],
        PartId::Workbench => &[&[(Item::Wood, 3), (Item::Scrap, 1)]],
        PartId::Fueltank => &[&[(Item::Scrap, 4), (Item::Ore, 1)]],
        PartId::Cleat => &[&[(Item::Wood, 2), (Item::Scrap, 1)]],
        PartId::Stall => &[&[(Item::Wood, 4), (Item::Kelp, 1)]],
        PartId::Mast => &[&[(Item::Scrap, 3), (Item::Ore, 2)]],
        PartId::Beacon => &[&[(Item::Stone, 3), (Item::Scrap, 2), (Item::Ore, 1)]],
        PartId::Cot => &[&[(Item::Wood, 2), (Item::Kelp, 4)]],
        PartId::Desk => &[&[(Item::Wood, 2)]],
        PartId::Labbench => &[&[(Item::Scrap, 3), (Item::Ore, 2)]],
        PartId::Dredge => &[&[(Item::Scrap, 6), (Item::Ore, 3)]],
        PartId::Crane => &[&[(Item::Scrap, 4), (Item::Wood, 1)]],
        PartId::Pane => &[&[(Item::Scrap, 1), (Item::Shell, 2), (Item::Stone, 1)], &[(Item::Shell, 2), (Item::Stone, 1)]],
        PartId::Glassblock => &[&[(Item::Stone, 2), (Item::Shell, 3)]],
        PartId::Glassfloor => &[&[(Item::Scrap, 2), (Item::Shell, 3), (Item::Stone, 1)], &[(Item::Scrap, 1), (Item::Shell, 4), (Item::Stone, 2)]],
        PartId::Ladder => &[&[(Item::Wood, 1)], &[(Item::Scrap, 1)]],
        PartId::Gate => &[&[(Item::Wood, 2), (Item::Scrap, 1)], &[(Item::Scrap, 2)]],
        PartId::Bench => &[&[(Item::Wood, 2)]],
        PartId::Palm => &[&[(Item::Stone, 1), (Item::Kelp, 2), (Item::Wood, 1)]],
        PartId::Flowers => &[&[(Item::Wood, 1), (Item::Kelp, 2)]],
        PartId::Herbs => &[&[(Item::Stone, 1), (Item::Kelp, 1)]],
        PartId::Vines => &[&[(Item::Kelp, 2)]],
        PartId::Pump => &[&[(Item::Scrap, 2), (Item::Ore, 1)]],
        PartId::Chest => &[&[(Item::Wood, 3)]],
        PartId::Plinth => &[&[(Item::Stone, 4), (Item::Shell, 2)]],
        PartId::Smelter => &[&[(Item::Stone, 6), (Item::Sand, 4)]],
        PartId::Craftbench => &[&[(Item::Plank, 4), (Item::Iron, 3), (Item::Rope, 1)]],
        PartId::Stove => &[&[(Item::Brick, 4), (Item::Iron, 2)]],
        PartId::Barrel => &[&[(Item::Plank, 4), (Item::Iron, 1)]],
        PartId::Signal => &[&[(Item::Stone, 3), (Item::Iron, 2), (Item::Charcoal, 2)]],
        PartId::Brickwall => &[&[(Item::Brick, 4)], &[(Item::Brick, 4), (Item::Shell, 1)]],
        PartId::Ironrail => &[&[(Item::Iron, 1)]],
        PartId::Fence => &[&[(Item::Wood, 1)]],
    }
}

/// A machine's marks by name, from Mk I.
pub fn marks(id: PartId) -> &'static [&'static str] {
    match id {
        PartId::Solar => &["Polycrystalline", "Monocrystalline", "Bifacial"],
        PartId::Wind => &["Two-blade", "Three-blade", "Vertical axis"],
        PartId::Wave => &["Point float", "Twin float", "Attenuator"],
        PartId::Battery => &["Lead-acid", "LiFePO4", "LiFePO4 stack"],
        PartId::Desal => &["Single membrane", "Energy recovery", "Pressure exchanger"],
        PartId::Bed => &["Trough", "Nutrient film", "Vertical tower"],
        PartId::Mussel | PartId::Kelp => &["Long line", "Double line", "Raft of lines"],
        PartId::Pen => &["Net pen", "Double net", "Offshore cage"],
        PartId::Dock => &["Gantry", "Twin gantry", "Hangar"],
        PartId::Mast => &["Whip aerial", "Lattice mast", "Dish"],
        PartId::Beacon => &["Lantern", "Fresnel lens", "Rotating beam"],
        _ => &[],
    }
}

/// What a machine at a mark makes, against Mk I.
pub fn worth(id: PartId, mark: u8) -> f32 {
    let by: [f32; 3] = match id {
        PartId::Solar => [1.0, 1.3, 1.6],
        PartId::Wind => [1.0, 1.5, 2.2],
        PartId::Wave => [1.0, 1.4, 2.0],
        PartId::Battery => [1.0, 2.0, 4.0],
        PartId::Desal => [1.0, 1.5, 2.5],
        PartId::Bed => [1.0, 1.6, 2.5],
        PartId::Mussel | PartId::Kelp | PartId::Pen | PartId::Dock => [1.0, 1.5, 2.0],
        _ => [1.0; 3],
    };
    by[(mark.max(1) as usize - 1).min(2)]
}

/// What a machine draws in a day at a mark, kWh: more made takes more, but a better membrane takes less for each litre.
pub fn draw(id: PartId, mark: u8) -> f32 {
    match id {
        PartId::Desal => [4.5, 3.5, 3.0][(mark.max(1) as usize - 1).min(2)] * worth(id, mark),
        // Not counted in the original, where every lamp burned for nothing.
        PartId::Lamp => 0.3,
        PartId::Beacon => 0.6,
        PartId::Bed => 0.6 * worth(id, mark),
        _ => (-SPECS[id.n()].power).max(0.0),
    }
}

/// What piles up in a part to be collected: the thing, how many a day, and the most it holds.
pub fn yields(id: PartId) -> Option<(Item, f32, f32)> {
    match id {
        PartId::Pen => Some((Item::Fish, 2.0, 8.0)),
        PartId::Dredge => Some((Item::Ore, 3.0, 12.0)),
        PartId::Planter => Some((Item::Fruit, 1.0, 4.0)),
        PartId::Bed => Some((Item::Fruit, 1.5, 6.0)),
        PartId::Mussel => Some((Item::Shell, 2.0, 8.0)),
        PartId::Kelp => Some((Item::Kelp, 3.0, 12.0)),
        _ => None,
    }
}

/// What counts as a machine toward the size of a base (size.ts).
pub fn machine(id: PartId) -> bool {
    use PartId::*;
    matches!(id, Solar | Wind | Wave | Battery | Desal | Bed | Mussel | Kelp | Dock | Planter | Pen | Fueltank | Stall | Mast | Beacon | Labbench | Dredge)
}
