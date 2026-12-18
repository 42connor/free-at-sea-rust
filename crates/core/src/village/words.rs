//! What people in the villages say when there is nothing to ask: by the hour, the weather, how well they know you and what you have been doing.
use crate::ids::*;
type Lines = &'static [&'static str];
pub fn hello(k: VillageKind) -> Lines { match k {
    VillageKind::Fishing => &["You came in by the channel. Most do. Mind the piles at low water.", "A boat we do not know. Tie up where you like. The jetty is everybody's."],
    VillageKind::Post => &["If you are buying, I am the one you want. If you are selling, I am still the one you want.", "New face. You will be from the raft that used to be a barge. People talk, and they talk here."],
    VillageKind::Boatyard => &["Mind the slip. It is greased, and it does not care who you are.", "If you have come about a boat, there is a queue. It is a short queue. It is still a queue."],
    VillageKind::Salt => &["Walk on the boards, not the pans. A footprint in a pan is there until the spring.", "You will want to squint. It is the white. We stopped noticing years ago."],
    VillageKind::Pearl => &["Quietly, if you would. There are people under us, working.", "You will have come about pearls. Everybody does. Stay for the soup instead. The soup is better."],
    VillageKind::Light => &["You are the first up the ladder since the supply boat. Wipe your feet. I do not know why I said that.", "A visitor. I will put it in the log. It will be the longest entry this month."],
    VillageKind::Station => &["Please do not touch the yellow cable. Everything else you may touch.", "Are you the relief? No. Nobody is ever the relief."],
} }
pub fn by_day(k: VillageKind) -> Lines { match k {
    VillageKind::Fishing => &["We set the trap on the ebb and lift it on the flood. In between we mend things.", "The boats go out at first light and come back when they are full or when they are tired.", "Salt the fish, hang the fish, turn the fish. Then you can sleep.", "The children swim before they walk. That is why half the walks have no rails."],
    VillageKind::Post => &["Everything here was somewhere else last month and will be somewhere else next month. I only stand in between.", "Fuel, rope, lamp oil, news. The news is free and worth it.", "I take pearls, fish, scrap and promises. I pay least for promises."],
    VillageKind::Boatyard => &["A boat is a hole in the water that you keep the water out of. Everything else is opinion.", "Measure twice, cut once, and then find it was the other plank.", "She will be done when she is done. I say that to everyone, and it has been true every time."],
    VillageKind::Salt => &["Sun and wind do the work. We rake, and take the credit.", "A good day here is one where nothing happens to a great deal of water.", "The first crust is the fine. We keep that. What we sell is what is under it."],
    VillageKind::Pearl => &["Forty breaths a day, each one a little longer than is sensible.", "You open a hundred to find one, and the one is never the one you wanted.", "The bed is leased from nobody. We look after it as if somebody were watching."],
    VillageKind::Light => &["The lamp wants winding at dusk and again at midnight. I do not mind the stairs.", "I keep a log. Nobody reads it. I keep it anyway.", "From the gallery you can see every lamp for twenty miles. There are more than there were, since you came."],
    VillageKind::Station => &["We measure the water every hour. It is slightly different every hour. That is the finding so far.", "The grant says three years. The sea has not been told.", "If it swims past the window it goes in the book. The book is mostly the same six fish."],
} }
pub fn settled(k: VillageKind) -> &'static str { match k {
    VillageKind::Fishing => "The nets are whole, the skiff is home and the tally is paid. I cannot think of a thing to ask you for, and I have tried.",
    VillageKind::Post => "The scales are true and the pump is full. I have run out of complaints, and it is bad for trade.",
    VillageKind::Boatyard => "She is launched and she steers. There is another keel on the slip already. There is always another keel.",
    VillageKind::Salt => "The pans hold and the brine runs clean. Whatever rakes the far pan is still raking it.",
    VillageKind::Pearl => "The string is forty and the light is lit. We dive at dusk again.",
    VillageKind::Light => "She burns clean and the bell is back on the shoal. I have nothing to put in the log but weather.",
    VillageKind::Station => "The count is in and the paper is written. Your name is on it. It is spelled nearly right.",
} }
pub fn why(k: VillageKind) -> Lines { match k {
    VillageKind::Fishing => &["{name} was built over the fish, to save rowing out to them. The first house stood on six piles and the rest came as the families did.", "Four families drove the piles for {name} by hand, one a day through a dry season, where the reef drops into deep water and the shoals turn."],
    VillageKind::Post => &["{name} stands where three boat routes cross, and that is the whole of the reason for it. Everything that goes anywhere out here goes by its jetty.", "{name} began as one drum of fuel and somebody to guard it. The store grew round the drum."],
    VillageKind::Boatyard => &["Every boat on this water was built or mended on the slip at {name}. The yard is older than any of the boats and has outlasted most of them.", "{name} was put where a current brings driftwood in on every tide. The yard has never bought a plank it could wait for."],
    VillageKind::Salt => &["At {name} the sea is let into shallow pans and left to the sun. What is left behind is raked, drained and sold by the sack.", "{name} makes salt from seawater and weather. It was built on the one bank the spring tides only just cover."],
    VillageKind::Pearl => &["Under {name} the bottom shelves away, and oysters grow along the edge of it. The village is a platform to dive from and somewhere to breathe afterwards.", "{name} is built over an oyster bed that five families have dived for longer than anybody has written down."],
    VillageKind::Light => &["The light at {name} was put up on a crib of timber and rock to mark the shoal. The board that built it has forgotten it. The keepers have not.", "{name} marks the one hard thing in forty miles of water. It has been lit every night but two."],
    VillageKind::Station => &["{name} was put here to count what lives in this water. It was funded for three years, some time ago.", "{name} is a laboratory on legs. It measures the sea every hour and sends the numbers to people who have never seen it."],
} }
pub const MORNING: Lines = &["You are early, or still up. Either way there is something in the pot.", "First light is the best of it. After that people start having opinions.", "The boards are wet. It is only dew. Sit on your coat."];
pub const AT_DUSK: Lines = &["We sit out when the light goes. Nobody decided it. It is only what happens.", "The boards are warm until the sun is down. Sit, if you like.", "This is the hour for saying what went wrong today. It does not take long."];
pub const AT_NIGHT: Lines = &["You are up late, or I am. Mind the edge. The dark takes a step off every walk.", "The lamps are lit. If you are going on, go before the moon is down.", "Somebody has to be awake. Tonight it is me. You are welcome to make it two.", "Stay on the boards after dark. Whatever walks the beach does not like a lamp, and we have lamps."];
pub const IN_WIND: Lines = &["Wind is getting up. The boats came in early, and that is all the forecast we have.", "It will blow before it rains. Tie your boat as if you did not trust her."];
pub const IN_STORM: Lines = &["Get under a roof. We talk when it has finished.", "Not now. Everything that can be lashed is lashed, and I am counting the things that cannot."];
pub const GROWN: Lines = &["They say your place has grown. Somebody here saw it from the water and has not stopped describing it.", "Your lamps show from here at night now. We used to be the only ones."];
/// To somebody known a little, to a friend, and to one of their own.
pub fn friendly(level: u8) -> Lines { match level {
    1 => &["Back again. Good. I had half a story left over from last time, and now I have forgotten which half.", "I know your boat by the sound now. I have not decided whether that is a compliment."],
    2 => &["People know your boat when it comes round the point now. They put the kettle on. I am only telling you what I have seen.", "You have been useful up and down this water. It gets about.", "Sit where you like. That one used to be the guest's place, and we have stopped thinking of you as one."],
    3 => &["There is a hook by the door with nothing on it. We have been calling it yours.", "You do not have to bring anything when you come, you know. Though I notice that you do.", "If you ever tire of floating, there are piles enough here for one more hut. I will not say it twice."],
    _ => &["Keep to the walks and shout if you go in."],
} }
/// What they have heard you did lately.
pub fn deed(d: &str) -> Lines { match d {
    "legend" => &["They say you looked one of the old stories in the eye. I will not ask which. I will ask whether it looked back.", "My grandmother told us about such things so that we would come in when it got dark. And you went and found one."],
    "deep" => &["Somebody said how deep you have been. I have let an anchor down less than that.", "You have been further down than the light goes. What is there to see, when there is nothing to see by?"],
    "shark" => &["I heard you turned a shark. I should have liked to see that, from a long way off.", "They say it came at you and thought better of it. I have had customers like that."],
    "dolphin" => &["The children saw you go by behind a dolphin. I have been asked for a dolphin every day since."],
    "sea" => &["So you have been over the edge of the chart and it had more chart behind it. I always thought it might.", "New water on your boots. You can tell. It dries a different white."],
    "lost" => &["We heard you had been fished out. You look well on it. Go slower.", "You came back up. That is the whole of the art. The rest is only fish."],
    "cave" => &["You have been inside the island, they say. I never thought of it as having an inside."],
    "flew" => &["Something went over and it was you. The gulls have not settled since."],
    "helped" => &["You did somebody a good turn down the water. It got here before you did.", "I hear you have been running errands for half the sea. There are worse ways to see it."],
    "chapter" => &["You have the look of somebody who has finished something. Sit down before you start the next thing."],
    "clean" => &["The water is clearer to windward. I know whose doing that is. So do the fish."],
    _ => &["I have not heard much of you lately. I took it for good news."],
} }
pub fn legend(m: MythId) -> &'static str { match m {
    MythId::Kraken => "Over the deep water, far out, at night or when it blows. My uncle had an arm come over the rail as thick as a mast. He struck at it and it went. He sold the boat.",
    MythId::Serpent => "Look to the horizon at dusk and at first light, out on open water. A back, and then another back, and it is all the one animal.",
    MythId::IslandFish => "If you find an island in fair weather far out, and it is warm underfoot, and it is not on the chart, do not light a fire on it.",
    MythId::Selkie => "In cold quiet water, at dusk or under a bright moon, there is a seal that looks at you too long. Do not chase it. Keep still, and look back.",
    MythId::Dutchman => "In a storm far out, or on a night with no moon, there is a ship with her sails full the wrong way. Lay alongside if you dare. Nobody I know has.",
    MythId::StElmo => "In the heart of a storm the masthead lights by itself, blue, and burns nothing. The old hands take their hats off to it.",
    MythId::Leviathan => "There is something under everything else. The deep trench goes quiet before it comes. That is all anybody has come back with: that it goes quiet.",
} }
/// What somebody of a trade says of their work.
pub fn trade(t: &str) -> Lines { match t {
    "Skipper" => &["I can smell weather a day off. I can smell this crew's socks from further."],
    "Net-mender" => &["Every net tells you what went through it. This one was a dolphin. It was sorry about it."],
    "Smoker" => &["Green wood for flavour, dry wood for heat, and never stand where I am standing."],
    "Trap-setter" => &["A trap is only a question with one door."],
    "Deckhand" => &["I do what I am told, and then I do what they meant."],
    "Elder" => &["I was here when this was three planks and an argument.", "The sea took my hat the year I was married. I still look for it."],
    "Fisher" => &["I am not asleep. I am letting them think so."],
    "Fish-wife" => &["Weigh it yourself if you like. I will still be right."],
    "Trader" => &["Nothing has a price until two people want it. I am usually one of them."],
    "Pump-hand" => &["Put that match out. You are not holding one. Good. I say it to everybody."],
    "Postmaster" => &["I have a letter here for a man who sank. I am keeping it. You never know."],
    "Cook" => &["It is fish. It was going to be something else, and then it was fish.", "Stir that for me. The other way."],
    "Porter" => &["It is never the heavy ones. It is the ones with one handle."],
    "Ferryman" => &["I go across and I come back. People think there is more to it, and I let them."],
    "Clerk" => &["I write down what comes in and what goes out. The difference is called Wednesday."],
    "Shipwright" => &["Look along her. No, from here. There. That is the only straight thing I have ever made, and it is curved."],
    "Caulker" => &["You can hear a good seam. It sounds like nobody swearing."],
    "Sawyer" => &["The grain tells you where it wants to part. You only have to be rude enough to agree."],
    "Apprentice" => &["I am allowed to use the adze now. Not near anything."],
    "Sailmaker" => &["A sail is a very large letter to the wind, and the wind never writes back."],
    "Rigger" => &["If it moves and it should not, rope. If it does not move and it should, less rope."],
    "Salt-master" => &["You cannot hurry water into leaving."],
    "Raker" => &["Long strokes, toward you. It is the only exercise that leaves a pattern."],
    "Boiler" => &["My eyebrows will grow back. They have before."],
    "Carrier" => &["A wet sack weighs twice and pays the same."],
    "Pan-hand" => &["When the windpump stops you notice how long it has been squeaking."],
    "Dive-master" => &["Breathe out slower than you want to. Then a little slower than that."],
    "Grader" => &["Hold it to the light and wait. A good one gets closer."],
    "Diver" => &["The first minute is for you. After that you are borrowing."],
    "Tender" => &["I hold the line. Two pulls is up. One pull is a fish being funny."],
    "Shell-opener" => &["The knife goes in at the hinge and the shell sighs. You stop hearing it."],
    "Keeper" => &["I can tell you the weather on any night for eleven years. I cannot tell you what I had for supper."],
    "Under-keeper" => &["A hundred and four stairs. I have tried it with my eyes shut. A hundred and five."],
    "Pilot" => &["The shoal moves a yard a year. I move with it."],
    "Station chief" => &["Officially I have no opinion about the whales. Unofficially there is one I nod to."],
    "Biologist" => &["I found a new worm on Monday. By Wednesday I had found who found it first."],
    "Dive tech" => &["It worked on deck. Everything works on deck."],
    "Radio operator" => &["Mostly it is hiss. Once in a while the hiss says good night."],
    _ => &["It is work. It keeps the water out."],
} }
