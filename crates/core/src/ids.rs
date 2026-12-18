//! Names for every kind of thing, as dense enums: each knows its own id (for saves), and all of its kind.
#[macro_export]
macro_rules! ids {
    ($(#[$m:meta])* $v:vis enum $name:ident { $($(#[$vm:meta])* $var:ident = $id:literal),* $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
        #[repr(u8)]
        $v enum $name { $($(#[$vm])* #[serde(rename = $id)] $var),* }
        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$var),*];
            pub const COUNT: usize = Self::ALL.len();
            pub fn id(self) -> &'static str { match self { $($name::$var => $id),* } }
            pub fn from_id(id: &str) -> Option<Self> { match id { $($id => Some($name::$var),)* _ => None } }
            pub fn n(self) -> usize { self as usize }
        }
    };
}

ids! {
    /// The parts of the kit (blocks.ts PARTS).
    pub enum PartId {
        Floor = "floor", Wall = "wall", Window = "window", Door = "door", Rail = "rail", Roof = "roof", Stair = "stair", Float = "float",
        Ballast = "ballast", Leg = "leg", Hull = "hull", Glass = "glass", Lock = "lock", Post = "post", Lamp = "lamp", Awning = "awning",
        Bunk = "bunk", Table = "table", Planter = "planter", Solar = "solar", Wind = "wind", Wave = "wave", Battery = "battery", Desal = "desal",
        Tank = "tank", Bed = "bed", Mussel = "mussel", Kelp = "kelp", Dock = "dock", Pen = "pen", Workbench = "workbench", Fueltank = "fueltank",
        Cleat = "cleat", Stall = "stall", Mast = "mast", Beacon = "beacon", Cot = "cot", Desk = "desk", Labbench = "labbench", Dredge = "dredge",
        Crane = "crane", Pane = "pane", Glassblock = "glassblock", Glassfloor = "glassfloor", Ladder = "ladder", Gate = "gate", Bench = "bench",
        Palm = "palm", Flowers = "flowers", Herbs = "herbs", Vines = "vines", Pump = "pump",
        /// New here: holds what is stowed, anywhere (replaces Enter's chest).
        Chest = "chest",
        /// New here: a trophy stand that shows a legend's relic and lends its power to the base.
        Plinth = "plinth",
        /// MAKING's (make.rs): a brick furnace, the better bench, a stove that cooks, a rain barrel, a signal fire, and two looks in brick and iron.
        Smelter = "smelter", Craftbench = "craftbench", Stove = "stove", Barrel = "barrel", Signal = "signal", Brickwall = "brickwall", Ironrail = "ironrail",
        /// KIT's: a post-and-rail fence of timber for the earth or a deck's edge; laid on itself it stands a rail higher (its `mark` is how many high).
        Fence = "fence",
    }
}
ids! {
    pub enum VesselId {
        Skiff = "skiff", Tug = "tug", Sailboat = "dinghy", Jetski = "jetski", Speedboat = "speedboat", Sub = "sub", Hover = "hover", Srn6 = "srn6",
        Plane = "plane", Mbr2 = "mbr2", Be12 = "be12", Be200 = "be200", Lun = "lun", Blimp = "blimp", V6 = "v6",
        Rover = "rover", Quad = "quad", Truck = "truck", Balloon = "balloon",
    }
}
ids! {
    /// Every animal the field guide knows that moves about the world, and the growths it enters.
    pub enum Species {
        Humpback = "whale", Dolphin = "dolphin", Orca = "orca", Whitetip = "shark", Turtle = "turtle", Manta = "ray",
        MoonJelly = "moonjelly", Stinger = "stinger", LionsMane = "lionsmane", Sardine = "sardine", Herring = "herring", Tuna = "tuna", Sailfish = "sailfish",
        FlyingFish = "flyingfish", Barracuda = "barracuda", WhaleShark = "whaleshark", Hammerhead = "hammerhead", Squid = "squid", SpermWhale = "spermwhale",
        Booby = "booby", Gannet = "gannet", Gull = "gull", Beluga = "beluga", Narwhal = "narwhal", HarpSeal = "harpseal",
        Tang = "tang", Parrotfish = "parrotfish", Wrasse = "wrasse", Chromis = "chromis", Sergeant = "sergeant", Clownfish = "clownfish", Butterflyfish = "butterflyfish",
        Grouper = "grouper", Snapper = "snapper", Clam = "clam", ReefCrab = "reefcrab", SpinyLobster = "spinylobster", Octopus = "octopus", Stingray = "stingray", Moray = "moray",
        GardenEel = "gardeneel", Seahorse = "seahorse", Cucumber = "cucumber", Anthias = "anthias", Silverside = "silverside", RockCrab = "rockcrab", Seastar = "seastar", Urchin = "urchin",
        Cod = "cod", Pollock = "pollock", CuckooWrasse = "cuckoo", Ballan = "ballan", Lumpsucker = "lumpsucker", KingCrab = "kingcrab", Lobster = "lobster", CurledOctopus = "curledoctopus",
        /// What walks the land after dark.
        Gaunt = "gaunt",
        // Second round: what lives on the land, and more of the sea.
        BeachCrab = "beachcrab", Goat = "goat", Boar = "boar", Deer = "deer", Monkey = "monkey", Lizard = "lizard", Monitor = "monitor", Tortoise = "tortoise", Rabbit = "rabbit", Rat = "rat", Snake = "snake",
        Penguin = "penguin", ArcticFox = "arcticfox", PolarBear = "polarbear", Walrus = "walrus", Heron = "heron", Chicken = "chicken", Parrot = "parrot", Bat = "bat",
        GreatWhite = "greatwhite", TigerShark = "tigershark", GiantGrouper = "giantgrouper", SeaSnake = "seasnake", Swordfish = "swordfish", Sunfish = "sunfish", Anglerfish = "anglerfish", Lanternfish = "lanternfish",
        GiantSquid = "giantsquid", CombJelly = "combjelly", Otter = "otter", PilotWhale = "pilotwhale", BlueWhale = "bluewhale", Puffin = "puffin", Pelican = "pelican", Albatross = "albatross", Frigatebird = "frigatebird",
    }
}
ids! {
    pub enum MythId { Kraken = "kraken", Serpent = "serpent", IslandFish = "aspidochelone", Selkie = "selkie", Dutchman = "dutchman", StElmo = "stelmo", Leviathan = "leviathan" }
}
ids! {
    pub enum SeaId {
        Isles = "isles", Blue = "blue", Volcano = "volcano", Mangrove = "mangrove", Lake = "lake", Kelp = "kelp", HighSeas = "seas", Karst = "karst", Ice = "ice",
        Glow = "glow", Drift = "drift", Graveyard = "graveyard", Maelstrom = "maelstrom", Drowned = "drowned", Cathedral = "cathedral",
    }
}
ids! {
    /// What stands, grows or lies on the ground, placed from the seed (land/scatter). Growths on the seabed too.
    pub enum Scatter {
        Grass = "grass", Fern = "fern", Pebbles = "pebbles", Shrub = "shrub", Boulder = "boulder", Driftwood = "driftwood",
        PalmTree = "palmtree", Broadleaf = "broadleaf", Pine = "pine", Mangrove = "mangrovetree", DeadTree = "deadtree", Bamboo = "bamboo", Cactus = "cactus", FlowerPatch = "flowerpatch",
        IceShard = "iceshard", IceBlock = "iceblock", Basalt = "basalt", Vent = "vent", StandingStone = "standingstone",
        KelpPlant = "kelpplant", Seagrass = "seagrass", Staghorn = "staghorn", BrainCoral = "braincoral", TableCoral = "tablecoral", FanCoral = "fancoral", TubeSponge = "tubesponge", Anemone = "anemone",
        SeaRock = "searock", Mussels = "mussels", Barnacles = "barnacles",
        /// Landmarks: one or a few to a sea.
        Lighthouse = "lighthouse", Camp = "camp", Column = "column", BrokenColumn = "brokencolumn", Statue = "statue", Colossus = "colossus", Temple = "temple",
        HulkBow = "hulkbow", HulkMid = "hulkmid", LinerBow = "linerbow", MastWreck = "mastwreck", Barge = "barge", IceSpire = "icespire", IceArch = "icearch",
    }
}
ids! {
    /// What a hand or a claw can take, lying about the world (harvest).
    pub enum FindKind { Driftwood = "driftwood", Crate = "crate", ScrapPlate = "scrapplate", Drum = "drum", Stone = "stone", Shells = "shells", Oyster = "oyster", Kelp = "kelp", OreNodule = "orenodule", Fruit = "fruit", Page = "page", Bottle = "bottle", Trash = "trash", Cache = "cache" }
}
ids! {
    pub enum Tool { Hand = "hand", Knife = "knife", Spear = "spear", Net = "net", Telescope = "telescope", Torch = "torch", Lamp = "lamp", Shovel = "shovel", Pick = "pick", Drill = "drill", Dredge = "dredgehose", Horn = "horn", Bow = "bow", Crossbow = "crossbow", Axe = "axe" }
}
ids! {
    pub enum VillageKind { Fishing = "fishing", Post = "post", Boatyard = "boatyard", Salt = "salt", Pearl = "pearl", Light = "light", Station = "station" }
}
ids! {
    pub enum VillageStyle { Stilt = "stilt", Boardwalk = "boardwalk", Harbour = "harbour", Ice = "ice" }
}
ids! {
    /// What a village is built of, as models.
    pub enum VillageProp {
        Platform = "platform", Walk = "walk", Pile = "pile", Jetty = "jetty", HutThatch = "hutthatch", HutRound = "hutround", HutGable = "hutgable", HutShed = "hutshed", HutCabin = "hutcabin", HutTent = "huttent",
        Lamp = "lamp", Flag = "flag", Board = "board", Hearth = "hearth", Bench = "bench", Crates = "crates", Barrel = "barrel", Washing = "washing", Rack = "rack", Nets = "nets", Pots = "pots",
        Slip = "slip", BoatFrame = "boatframe", SaltPan = "saltpan", SaltHeap = "saltheap", Windpump = "windpump", ShellTable = "shelltable", Pump = "pump", Crane = "crane", Tower = "tower", Bell = "bell", Mast = "mast", Canoe = "canoe", Buoy = "buoy",
    }
}
ids! {
    pub enum Relic { SuckerRing = "kraken-ring", SerpentScale = "serpent-scale", BackMoss = "island-moss", SternLantern = "dutchman-lantern", SealSkin = "selkie-skin", StormGlass = "stelmo-glass", DeepTooth = "leviathan-tooth",
        /// (BOSSES) What each of the eight leaves: trophies for the plinth.
        KrakenBeak = "boss-kraken", ScarJaw = "boss-oldscar", CaptainSabre = "boss-captain", ColossusEye = "boss-colossus", MotherClaw = "boss-mother", RocFeather = "boss-roc", WyrmFang = "boss-wyrm", SpawnLure = "boss-spawn" }
}
