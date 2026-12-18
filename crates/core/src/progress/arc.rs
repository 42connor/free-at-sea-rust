//! The arc (purpose.ts): six chapters, each one goal reached by a few steps, and two endings; and the standing goals
//! (todo.ts). Every step is counted from what happened, ever: something done early is not asked for again.
use super::Progress;

/// What a step is counted by.
#[derive(Clone, Copy)]
pub(super) enum By { Count(&'static str), Owns(&'static [&'static str]), Pages, Species, NewSeas }
/// Where a step is done: what is done on the land waits for day.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Where { Sea, Land }
pub(super) struct Step {
    pub label: &'static str, pub by: By, pub of: u32,
    /// What must be learned before it can be done, and what is worth learning on the way if it can be paid for now.
    pub via: &'static [&'static str], pub helps: &'static [&'static str], pub on: Where,
    /// What to do, and why, once nothing at the workbench stands in the way.
    pub act: &'static str, pub why: &'static str,
}
pub(super) struct Chapter { pub n: &'static str, pub title: &'static str, pub goal: &'static str, pub why: &'static str, pub opens: &'static str, pub steps: &'static [Step] }

#[allow(clippy::too_many_arguments)]
const fn s(label: &'static str, by: By, of: u32, via: &'static [&'static str], helps: &'static [&'static str], on: Where, act: &'static str, why: &'static str) -> Step { Step { label, by, of, via, helps, on, act, why } }
use By::*;
use Where::*;

pub(super) static CHAPTERS: [Chapter; 6] = [
    Chapter { n: "I", title: "Afloat", goal: "Get through the first night afloat",
        why: "The barge struck a shoal that was not on the chart, and the island it found is not safe after dark. The raft is the one place they do not come. Gather what the water gives, make a first tool, eat, and see one night through on the decks: everything after starts from there.",
        opens: "The workbench's tree, and the reef shelf under the raft",
        steps: &[
            s("Take 3 things", Count("took"), 3, &[], &[], Sea, "Look at driftwood or scrap in the water, and take it", "Everything you make is made of what the sea gives"),
            s("Make the first tool", Count("made"), 1, &["knife"], &[], Sea, "Make something at your workbench", "A tool opens what bare hands cannot"),
            s("Eat a fish or a fruit", Count("ate"), 1, &[], &[], Sea, "Eat something", "Hunger slows you, in the water and out of it"),
            s("Sleep a night afloat", Count("nights"), 1, &[], &[], Sea, "Sleep in your bunk till dawn", "They do not cross the water. The raft is safe"),
        ] },
    Chapter { n: "II", title: "The Shelf", goal: "Bring a pearl up from the reef shelf",
        why: "The barge's log sounded four fathoms where the chart said forty: the bottom here has come up. Under the raft the shelf runs down from 10 m to 25 m, and on it lie the pearls the survey meant to grind its lenses from. Go down and see what the sea is now. A mask buys the breath to stay.",
        opens: "The shelf's life in the Field Guide, pearls for the air bottle, and the land by day",
        steps: &[
            s("Make the shell-glass mask", Owns(&["mask"]), 1, &["mask"], &[], Sea, "Make the mask at your workbench", "It buys the breath to reach the shelf"),
            s("Dive past 10 m", Count("depth"), 10, &[], &["fins"], Sea, "Dive past 10 m, and come straight up", "Breath runs out twice as fast down there: go for one thing at a time"),
            s("Bring up a pearl", Count("pearl"), 1, &["mask"], &["fins", "ropebag"], Sea, "Pry the oysters on the reef shelf, 10 to 25 m down", "A pearl is sooner or later in one of them, and the air bottle needs it"),
        ] },
    Chapter { n: "III", title: "Ashore", goal: "Make a footing on the land, and be afloat by dark",
        why: "The survey camp lived ashore and did not come back. Their notes say what the land is good for: timber, stone, soil and fruit, by day. Plant there and build there, but be on the water by dusk: the Gaunts stop where the sea has been.",
        opens: "Building and planting on the land, and stone for the pick",
        steps: &[
            s("Go ashore and be afloat again by dark", Count("trips"), 1, &[], &[], Land, "Go ashore, and be back on the water by dusk", "Stone, timber and fruit are there by day. The Gaunts are there by night"),
            s("Plant 3 things", Count("planted"), 3, &[], &[], Land, "Plant a seed ashore", "What grows there feeds you, and shows the land can be used"),
            s("Make a light against the dark", Owns(&["torch", "lamp", "fire"]), 1, &["torch"], &[], Sea, "Make a light at your workbench", "The Gaunts keep off a light"),
        ] },
    Chapter { n: "IV", title: "Under the Stone", goal: "Bring up an aquamarine from the ore rock",
        why: "Whatever lifted the island lifted the seabed with it. Under the sand there is clay, then stone at 8 m, ore rock at 24 m and bedrock at 50 m. The survey wanted to know what the island stands on. The deep rock is cut through with caves, and in it lies the sea-blue aquamarine.",
        opens: "Ore and gems for the best machines, and the caves",
        steps: &[
            s("Dig down to the stone, 8 m", Count("dug"), 8, &[], &["pick"], Land, "Dig down to the stone, 8 m under the ground", "Your shovel takes sand and clay, and there are old things in both"),
            s("Cut down to the ore rock, 24 m", Count("dug"), 24, &["pick"], &["fire", "lamp"], Land, "Cut down through the stone to the ore rock, 24 m under", "The pick breaks stone, and the ore starts where the stone ends"),
            s("Find a cave in the rock", Count("cave"), 1, &[], &["lamp"], Land, "Look for a cave mouth in a rock face, or dig into one", "The deep rock is cut through with them. A lamp lives where a torch drowns"),
            s("Bring up an aquamarine", Count("gem"), 1, &["drill"], &["twintank"], Land, "Drill the ore rock just over the bedrock, or a cave wall", "The aquamarine lies there, and the best machines are made with it"),
        ] },
    Chapter { n: "V", title: "Beyond", goal: "Chart three seas past your own",
        why: "The survey never got past the island. Out past the horizon lie other seas: mangrove, kelp, ice, fire, and stranger water found only by night, fog or storm. Each is a page nobody has written. The tug takes you to the next one; the far ones are reached by air.",
        opens: "The far seas, their islands and their legends",
        steps: &[
            s("Learn the tug", Owns(&["tug"]), 1, &["tug"], &[], Sea, "Make the tug at your workbench", "She goes there and back on one tank"),
            s("Reach a new sea", NewSeas, 1, &["tug"], &["still"], Sea, "Fill the tug, pick a sea on the chart and go", "The chart says what each one holds and what it needs"),
            s("Take to the air", Count("flew"), 1, &["plane"], &["still"], Sea, "Call the seaplane beside your raft and lift her off", "From up there you can see where to go next"),
            s("Chart three new seas", NewSeas, 3, &["plane"], &["still", "icehull", "wetsuit"], Sea, "Go on to a sea you have not charted", "Some show themselves only by night, in fog, or in a storm"),
        ] },
    Chapter { n: "VI", title: "The Survey", goal: "Send the survey home to Port Laurel",
        why: "Port Laurel thinks the barge was lost with all hands, and the yard still sends people to live ashore. Read back what happened here, put what lives in the sea in the Field Guide, put up a radio mast and send the survey. Then the choice is yours: go home with it, or stay.",
        opens: "The ending",
        steps: &[
            s("Find 6 pages of what happened here", Pages, 6, &[], &[], Sea, "Look for pages: in wrecks, at old camps, in bottles on the tide line", "Port Laurel should know what happened to the survey party"),
            s("Enter 20 creatures in the Field Guide", Species, 20, &["telescope"], &[], Sea, "Look closely at something living you have not entered yet", "The survey is of the sea, and this is who lives in it"),
            s("Put up a radio mast", Count("part:mast"), 1, &["mast"], &[], Sea, "Set the radio mast on your raft, under open sky", "It will carry the survey home"),
        ] },
];

pub(super) struct Ending { pub title: &'static str, pub choice: &'static str, pub note: &'static str, pub text: &'static str }
pub(super) static ENDINGS: [Ending; 2] = [
    Ending { title: "Home", choice: "Go home with it", note: "A boat comes for you. The raft stays, to look at again", text: "The survey went out on the weather band at two in the morning, and Port Laurel answered. The yard stopped sending people ashore. A boat came on the fourth day, and you went home with the notebook. The raft is still out there, riding to its anchor, whenever you want to look at it again." },
    Ending { title: "Free at Sea", choice: "Stay", note: "You tell them not to send a boat", text: "The survey went out, Port Laurel answered, and you told them not to send a boat. The yard stopped sending people ashore. You stayed: a home that floats and dives, and the whole sea to look at. Nothing out there is waiting on you." },
];

/// A standing goal: each is offered once, when it can be done, and pays a little Renown.
pub(super) struct Goal { pub id: &'static str, pub label: &'static str, pub key: &'static str, pub of: u32, pub renown: u32, pub when: fn(&Progress) -> bool }
const fn g(id: &'static str, label: &'static str, key: &'static str, of: u32, renown: u32, when: fn(&Progress) -> bool) -> Goal { Goal { id, label, key, of, renown, when } }
/// How many stand at a time.
pub(super) const STANDING: usize = 3;
pub(super) static GOALS: &[Goal] = &[
    g("fish", "Land 5 fish", "fish", 5, 4, |p| p.knows("net") || p.knows("spear")),
    g("deck", "Set down 6 parts", "built", 6, 4, |_| true),
    g("pearls", "Bring up 3 pearls", "pearl", 3, 8, |p| p.knows("mask")),
    g("gather", "Gather 12 things", "took", 12, 4, |_| true),
    g("boat", "Learn a fitting or a new boat", "boat", 1, 6, |_| true),
    g("guide", "Enter 5 creatures in the Field Guide", "species", 5, 6, |_| true),
    g("nights", "Sleep 3 nights afloat", "nights", 3, 8, |_| true),
    g("trip", "Go ashore and be afloat again by dark", "trips", 1, 5, |_| true),
    g("trash", "Clear 5 pieces of rubbish from the water", "trash", 5, 6, |_| true),
    g("shark", "Turn a shark", "turned", 1, 8, |p| p.knows("knife") || p.knows("spear")),
    g("raise", "Raise a machine a mark", "raised", 1, 6, |p| p.count("built") > 0 && p.chapter >= 2),
    g("plant", "Plant 5 things", "planted", 5, 5, |p| p.count("planted") > 0),
    g("dolphin", "Ride with a dolphin", "rode", 1, 8, |p| p.knows("horn")),
    g("village", "Find a village", "villages", 1, 6, |p| p.seas.len() > 1),
    g("favour", "Do somebody a favour", "favours", 1, 10, |p| p.count("villages") > 0),
    g("room", "Pump a room dry under the water", "drained", 1, 12, |p| p.knows("hull") && p.knows("pump")),
    g("legend", "See a legend through", "legends", 1, 20, |p| p.count("sighted") > 0),
];
/// Renown's names, and where each begins. A record of what has been done: it opens nothing and is never spent.
pub(super) static RANKS: [(u32, &str); 8] = [(0, "Castaway"), (25, "Deckhand"), (75, "Able hand"), (150, "Boatswain"), (300, "Mate"), (600, "Skipper"), (1000, "Pilot"), (1600, "Surveyor of the sea")];
