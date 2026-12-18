use super::*;
use crate::game::Save;

fn world(d: Difficulty) -> Game { Game::new(NewWorld { seed: "commands".into(), sea: SeaId::Isles, difficulty: d, name: "A".into(), look: 0, site: 0 }) }
fn game() -> Game { world(Difficulty::Medium) }
fn run(g: &mut Game, seconds: f32, i: &Input) { for _ in 0..(seconds * 30.0) as u32 { g.tick(1.0 / 30.0, i); } }
/// The first line of the answer, and that it was not a refusal.
fn ok(g: &mut Game, line: &str) -> String { let out = g.command(line); assert!(!out.is_empty() && out[0].1 != Tone::Bad, "{line}: {out:?}"); out[0].0.clone() }
fn no(g: &mut Game, line: &str) -> String { let out = g.command(line); assert!(out.len() == 1 && out[0].1 == Tone::Bad, "{line}: {out:?}"); out[0].0.clone() }

#[test]
fn words_are_said_and_commands_are_found() {
    let mut g = game();
    assert_eq!(g.command("  hello there "), vec![("You: hello there".to_string(), Tone::Plain)]);
    assert_eq!(ok(&mut g, "/say all well"), "You: all well");
    assert!(g.command("").is_empty() && g.command("   ").is_empty());
    assert_eq!(no(&mut g, "/wether storm"), "No such command. Did you mean /weather?");
    assert_eq!(no(&mut g, "/qqqqqqqqq"), "No such command. /help lists them");
    assert!(ok(&mut g, "/HELP").starts_with("Tab completes"));
    let help = g.command("/help");
    for c in HELP { assert!(help.iter().any(|l| l.0.split("  ").any(|w| w == format!("/{}", c.name))), "{}", c.name); }
    assert_eq!(g.command("/help tp")[0].0, cmd("tp").unwrap().usage);
    assert_eq!(g.command("/? /weather")[0].0, cmd("weather").unwrap().usage);
    assert_eq!(ok(&mut g, "/seed"), "Seed: commands");
    assert!(ok(&mut g, "/stats").starts_with("At "));
    assert!(!g.cheats.save); ok(&mut g, "/save"); assert!(g.cheats.save);
}
#[test]
fn every_command_has_its_words_and_answers_anything() {
    let mut names: Vec<&str> = HELP.iter().map(|c| c.name).collect(); names.sort(); names.dedup();
    assert_eq!(names.len(), HELP.len());
    for a in ALIASES { assert!(cmd(a.0).is_some() && !HELP.iter().any(|c| c.name == a.0), "{}", a.0); }
    let mut g = world(Difficulty::Creative);
    let junk = ["", "x", "0", "-1", "1e30", "nan", "inf", "~", "~~", "~nan", "list", "all", "@e", "clear", "set", "add", "sea", "village", "999999999999999999999", "é😀", "set nan", "add inf", "1 2 3", "~ ~ ~", "a b c d e f g", "wood -5", "wood 1e9", "sea nowhere", "village 0", "village 99999", "speed 1e30 1e30", "dolphin 5000 1 2 3", "skiff"];
    for c in HELP {
        for j in junk {
            let line = format!("/{} {j}", c.name);
            let out = g.command(&line);
            assert!(!out.is_empty(), "{line}");
            for (t, _) in &out { assert!(!t.is_empty() && !t.contains('!') && !t.contains('\u{2014}') && !t.contains("NaN") && (j.contains("inf") || !t.contains("inf")), "{line}: {t}"); }
            let _ = g.complete(&line);
            g.tick(1.0 / 30.0, &Input::default());
            let b = &g.body; assert!(b.pos.is_finite() && b.vel.is_finite() && g.clock.at >= 0.0 && g.clock.at < 1.0 && g.cheats.speed.is_finite(), "{line}");
        }
        assert!(!c.usage.is_empty() && c.usage.starts_with(&format!("/{}", c.name)) && !c.about.is_empty(), "{}", c.name);
    }
}
#[test]
fn no_text_at_all_breaks_it() {
    let mut g = game(); let mut r = Rng::new(7);
    let bits = ["/", " ", "~", "-", "1", "9e99", "nan", "tp", "give", "kill", "summon", "effect", "time", "set", "add", "@e", "é", "\u{0}", "\n", "\t", "/weather", "wood", "all", "sea", "village", "😀", "\u{202e}", "0", ".", "locate", "chest", "wreck", "learn", "chapter", "dig", "build", "floor"];
    for _ in 0..3000 {
        let line: String = (0..r.below(9)).map(|_| *r.pick(&bits)).collect::<Vec<_>>().join(if r.chance(0.7) { " " } else { "" });
        let _ = g.command(&line); let _ = g.complete(&line);
        if r.chance(0.05) { g.tick(1.0 / 30.0, &Input::default()); assert!(g.body.pos.is_finite()); }
    }
    let long = "/give ".to_string() + &"wood ".repeat(5000);
    let _ = g.command(&long); let _ = g.complete(&long);
}
#[test]
fn the_weather_and_the_hour_do_as_told() {
    let mut g = game();
    ok(&mut g, "/weather storm 90"); assert_eq!((g.weather.kind, g.weather.left), (Kind::Storm, 90.0));
    ok(&mut g, "/weather clear"); assert_eq!((g.weather.kind, g.weather.left), (Kind::Clear, 600.0));
    ok(&mut g, "/weather WINDY 1e9"); assert_eq!((g.weather.kind, g.weather.left), (Kind::Windy, 36_000.0));
    ok(&mut g, "/rain 30"); assert_eq!((g.weather.kind, g.weather.left), (Kind::Storm, 30.0));
    ok(&mut g, "/weather rain"); assert_eq!(g.weather.kind, Kind::Storm);
    no(&mut g, "/weather"); no(&mut g, "/weather snow"); no(&mut g, "/weather storm soon");
    for (w, at) in HOURS { ok(&mut g, &format!("/time set {w}")); assert_eq!(g.clock.at, at); }
    ok(&mut g, "/time set night"); assert!(g.clock.is_night());
    ok(&mut g, "/time set 0.5"); assert_eq!(g.clock.at, 0.5);
    ok(&mut g, "/time set 1"); assert!(g.clock.at < 1.0);
    no(&mut g, "/time set 7"); no(&mut g, "/time set teatime"); no(&mut g, "/time add"); no(&mut g, "/time sideways 3");
    g.clock.at = 0.5; g.clock.day = 3;
    ok(&mut g, "/time add 6"); assert!((g.clock.at - 0.75).abs() < 1e-4 && g.clock.day == 3);
    ok(&mut g, "/time add 12"); assert!((g.clock.at - 0.25).abs() < 1e-4 && g.clock.day == 4);
    ok(&mut g, "/time add -24"); assert!((g.clock.at - 0.25).abs() < 1e-4 && g.clock.day == 3);
    ok(&mut g, "/time add -9999"); assert_eq!(g.clock.day, 1);
    assert!(ok(&mut g, "/time").starts_with("Day 1"));
    ok(&mut g, "/day 12"); assert_eq!(g.clock.day, 12);
    ok(&mut g, "/day -4"); assert_eq!(g.clock.day, 1);
    no(&mut g, "/day"); no(&mut g, "/day soon");
}
#[test]
fn the_body_is_mended_fed_and_ended() {
    let mut g = game(); let most = g.body.fit.lives;
    assert_eq!(ok(&mut g, "/health"), format!("{most} of {most} lives"));
    ok(&mut g, "/health 1"); assert_eq!(g.body.lives, 1);
    ok(&mut g, "/health 99"); assert_eq!(g.body.lives, most);
    ok(&mut g, "/health 0"); assert_eq!(g.body.lives, 1);
    g.body.breath = 1.0; g.body.warmth = 0.2; g.body.fed = 5.0;
    ok(&mut g, "/heal"); assert_eq!((g.body.lives, g.body.breath, g.body.warmth), (most, g.body.fit.breath, 1.0));
    ok(&mut g, "/feed"); assert_eq!(g.body.fed, 100.0);
    // The end is the game's own: half the bag gone, home on the deck, whole again.
    ok(&mut g, "/give wood 10"); ok(&mut g, "/tp ~200 ~ ~");
    let home = g.home();
    ok(&mut g, "/kill"); g.events.clear();
    run(&mut g, 0.1, &Input::default());
    assert!(g.events.iter().any(|e| matches!(e, Event::Fade(t, _) if t.starts_with("You wake"))) && g.events.iter().any(|e| matches!(e, Event::LostLife(_))));
    assert!(g.body.pos.distance(home) < 12.0 && g.body.lives == most && g.body.bag.get(Item::Wood) == 5, "{:?}", g.body.pos);
    // And they wake where they said they would.
    ok(&mut g, "/tp ~60 ~ ~"); let there = g.body.pos; ok(&mut g, "/setspawn"); ok(&mut g, "/tp home"); ok(&mut g, "/kill");
    run(&mut g, 0.1, &Input::default());
    assert!(g.body.pos.distance(there) < 6.0, "{:?} for {there:?}", g.body.pos);
    ok(&mut g, "/spawnpoint clear"); ok(&mut g, "/kill @s"); run(&mut g, 0.1, &Input::default());
    assert!(g.body.pos.distance(home) < 12.0);
    // No harm, even from the end of breath; but /kill still ends them.
    ok(&mut g, "/god"); g.body.lives = 1; g.body.breath = 0.0; g.body.warmth = 0.01;
    run(&mut g, 1.0, &Input::default());
    assert_eq!((g.body.lives, g.body.warmth), (most, 1.0));
    ok(&mut g, "/god off"); assert!(!g.cheats.god);
}
#[test]
fn things_are_given_and_taken() {
    let mut g = game();
    assert_eq!(ok(&mut g, "/give wood 5"), "+5 Driftwood"); assert_eq!(g.body.bag.get(Item::Wood), 5);
    ok(&mut g, "/give Shells 2"); ok(&mut g, "/give aquamarine"); assert_eq!((g.body.bag.get(Item::Shell), g.body.bag.get(Item::Gem)), (2, 1));
    ok(&mut g, "/give wood 99999999"); assert_eq!(g.body.bag.get(Item::Wood), 5 + 9999);
    for &i in Item::ALL { let was = g.body.bag.get(i); ok(&mut g, &format!("/give {} 3", i.id())); assert_eq!(g.body.bag.get(i), was + 3, "{i:?}"); let was = g.body.bag.get(i); ok(&mut g, &format!("/give {}", i.name().replace(' ', ""))); assert_eq!(g.body.bag.get(i), was + 1, "{i:?}"); }
    assert!(no(&mut g, "/give wod").contains("wood")); no(&mut g, "/give"); no(&mut g, "/give wood lots");
    ok(&mut g, "/clear wood"); assert_eq!(g.body.bag.get(Item::Wood), 0); assert!(g.body.bag.total() > 0);
    ok(&mut g, "/clear"); assert_eq!(g.body.bag.total(), 0);
    ok(&mut g, "/give all"); assert!(Item::ALL.iter().all(|&i| g.body.bag.get(i) == 99));
    // A tool is learned and held.
    assert!(!g.progress.tools().contains(&Tool::Pick));
    ok(&mut g, "/give pick"); assert!(g.progress.knows("pick") && g.body.tool == Tool::Pick);
    g.events.clear(); run(&mut g, 0.1, &Input::default());
    assert!(g.events.iter().any(|e| matches!(e, Event::Learned(id) if id == "pick")));
    ok(&mut g, "/give shovel"); assert_eq!(g.body.tool, Tool::Shovel);
}
#[test]
fn they_are_put_where_they_ask() {
    let mut g = game(); let was = g.body.pos;
    ok(&mut g, "/tp 100 50 -20"); assert_eq!(g.body.pos, vec3(100.0, 50.0, -20.0));
    ok(&mut g, "/tp ~ ~10 ~-5"); assert_eq!(g.body.pos, vec3(100.0, 60.0, -25.0));
    ok(&mut g, "/tp 1e30 0 0"); assert_eq!(g.body.pos.x, 3e5);
    ok(&mut g, "/tp home"); assert!(g.body.pos.distance(was) < 12.0, "{:?} {was:?}", g.body.pos);
    run(&mut g, 1.0, &Input::default()); assert!(g.body.pos.distance(was) < 12.0 && g.body.floor.is_some());
    no(&mut g, "/tp"); no(&mut g, "/tp 1"); no(&mut g, "/tp a b c"); no(&mut g, "/tp waypoint");
    g.waypoint = Some([300.0, 40.0]); ok(&mut g, "/tp waypoint"); assert_eq!((g.body.pos.x, g.body.pos.z), (300.0, 40.0));
    ok(&mut g, "/tp 10 20"); assert_eq!((g.body.pos.x, g.body.pos.z), (10.0, 20.0)); assert!(g.body.pos.y >= g.land.height(10.0, 20.0).min(0.0));
    if let Some(v) = g.villages.list.first().map(|v| v.pos) {
        ok(&mut g, "/tp village 1"); assert!(g.body.pos.xz().distance(v) < 1.0);
        ok(&mut g, "/tp home"); let name = ok(&mut g, "/locate village"); assert!(name.ends_with("Marked") && g.waypoint.is_some(), "{name}");
        ok(&mut g, "/tp village"); assert!(g.villages.list.iter().any(|v| v.pos.distance(g.body.pos.xz()) < 1.0));
    }
    no(&mut g, "/tp village 9999"); no(&mut g, "/tp sea nowhere");
    let far = g.atlas.seas.iter().find(|s| s.0 != SeaId::Isles).map(|s| (s.0, s.1)).unwrap();
    ok(&mut g, &format!("/tp sea {}", far.0.id())); assert!(g.body.pos.xz().distance(far.1) < 1.0);
    run(&mut g, 0.5, &Input::default()); assert_eq!(g.sea, far.0);
    assert!(ok(&mut g, "/locate sea isles").contains("Marked")); assert_eq!(g.waypoint, Some([0.0, 0.0]));
    no(&mut g, "/locate"); no(&mut g, "/locate sea");
    // From the helm: off it, and there.
    ok(&mut g, "/tp home"); ok(&mut g, "/boat skiff"); g.body.mode = Mode::Helm(0);
    ok(&mut g, "/tp ~ ~ ~30"); assert_eq!(g.body.mode, Mode::Foot);
}
#[test]
fn wrecks_and_chests_are_found_if_they_are_near() {
    let mut g = game();
    for line in ["/locate wreck", "/locate chest"] { let out = g.command(line); assert!(out[0].1 == Tone::Bad || out[0].0.contains("Marked"), "{out:?}"); }
    // Where the scan finds one, it is a wreck that is there.
    if let Some(p) = g.near_wreck() { assert!(p.distance(g.body.pos) < 900.0); }
}
#[test]
fn the_mode_of_play_changes_and_goes_back() {
    let mut g = game();
    ok(&mut g, "/gamemode creative"); assert!(g.creative() && g.before == Some(Difficulty::Medium));
    run(&mut g, 0.1, &Input::default()); assert!(g.body.fit.carry >= 999);
    ok(&mut g, "/gamemode survival"); assert_eq!(g.world.difficulty, Difficulty::Medium);
    run(&mut g, 0.1, &Input::default()); assert!(g.body.fit.carry < 999);
    ok(&mut g, "/gm creative"); ok(&mut g, "/difficulty hard"); assert_eq!((g.world.difficulty, g.before), (Difficulty::Hard, None));
    ok(&mut g, "/gamemode easy"); assert_eq!(g.world.difficulty, Difficulty::Easy);
    assert_eq!(ok(&mut g, "/difficulty"), "Easy"); no(&mut g, "/difficulty creative"); no(&mut g, "/gamemode spectator");
}
#[test]
fn boats_legends_and_parts_come_when_called() {
    let mut g = game();
    assert!(ok(&mut g, "/boat list").contains("skiff") && ok(&mut g, "/boat").contains("tug"));
    for &v in VesselId::ALL {
        ok(&mut g, &format!("/boat {}", v.id()));
        let b = g.fleet.boats.iter().find(|b| b.id == v).expect("she is there"); assert!(b.pos.distance(g.body.pos) < 60.0, "{v:?}");
    }
    assert_eq!(g.fleet.boats.len(), VesselId::COUNT);
    assert!(no(&mut g, "/boat tugg").contains("tug"));
    ok(&mut g, "/summon tug ~ ~ ~40"); let tug = g.fleet.boats.iter().find(|b| b.id == VesselId::Tug).unwrap(); assert!((tug.pos.z - g.body.pos.z - 40.0).abs() < 1.0);
    assert_eq!(g.command("/summon kraken")[0].1, Tone::Grand); assert_eq!(g.myths.now, Some(MythId::Kraken));
    assert_eq!(g.command("/spawnboss serpent")[0].1, Tone::Grand); assert_eq!(g.myths.now, Some(MythId::Serpent));
    assert!(ok(&mut g, "/spawnboss list").contains("kraken") && ok(&mut g, "/spawnboss").contains("leviathan"));
    no(&mut g, "/spawnboss nobody"); no(&mut g, "/summon"); no(&mut g, "/summon nothing"); no(&mut g, "/summon tug here");
    run(&mut g, 0.5, &Input::default());
    assert!(ok(&mut g, "/locate boss").contains("Marked"));
    // A part in the hand, by its id or its name.
    ok(&mut g, "/build wall 3"); assert_eq!((g.at, g.bar[2].map(|s| s.id)), (2, Some(PartId::Wall)));
    ok(&mut g, &format!("/build {}", kit::spec(PartId::Lamp).label.replace(' ', ""))); assert_eq!(g.hand_part().map(|s| s.id), Some(PartId::Lamp));
    no(&mut g, "/build"); no(&mut g, "/build nothing"); no(&mut g, "/build wall 12");
}
#[test]
fn renown_learning_and_the_story_move() {
    let mut g = game();
    ok(&mut g, "/xp 500"); assert_eq!(g.progress.renown, 500);
    ok(&mut g, "/renown -9999"); assert_eq!(g.progress.renown, 0);
    assert!(ok(&mut g, "/xp").starts_with("0 Renown")); no(&mut g, "/xp lots");
    let n = &crate::progress::tree()[0];
    assert!(!g.progress.knows(n.id)); assert_eq!(ok(&mut g, &format!("/learn {}", n.id)), format!("{} learned", n.name)); assert!(g.progress.knows(n.id));
    assert!(ok(&mut g, &format!("/learn {}", n.id)).ends_with("known already"));
    no(&mut g, "/learn"); no(&mut g, "/learn zzzzzzzzzz");
    ok(&mut g, "/learn all"); assert!(crate::progress::tree().iter().all(|n| g.progress.knows(n.id)));
    run(&mut g, 0.2, &Input::default());
    assert!(g.progress.tools().len() >= 10 && g.body.fit.carry > 16);
    ok(&mut g, "/chapter 3"); assert_eq!((g.progress.chapter, g.progress.chapter().n), (2, 3));
    ok(&mut g, "/chapter 99"); assert_eq!(g.progress.chapter as usize, crate::progress::arc_words().len() - 1);
    ok(&mut g, "/chapter 0"); assert_eq!(g.progress.chapter, 0); no(&mut g, "/chapter");
    run(&mut g, 0.5, &Input::default());
}
#[test]
fn effects_last_their_time_and_no_longer() {
    let mut g = game(); let still = Input::default();
    run(&mut g, 0.5, &still); let (walk, swim) = (g.body.fit.walk, g.body.fit.swim);
    ok(&mut g, "/effect speed 2 3"); run(&mut g, 1.0, &still);
    assert!((g.body.fit.walk - walk * 2.2).abs() < 1e-3 && (g.body.fit.swim - swim * 2.2).abs() < 1e-3);
    run(&mut g, 1.5, &still); assert_eq!((g.body.fit.walk, g.body.fit.swim), (walk, swim)); assert!(g.cheats.effects.is_empty());
    ok(&mut g, "/speed 2"); run(&mut g, 0.1, &still); assert_eq!(g.body.fit.walk, walk * 2.0);
    ok(&mut g, "/speed 99"); assert_eq!(g.cheats.speed, 8.0); ok(&mut g, "/speed 0"); assert_eq!(g.cheats.speed, 0.25);
    ok(&mut g, "/speed 1"); run(&mut g, 0.1, &still); assert_eq!(g.body.fit.walk, walk); no(&mut g, "/speed fast");
    assert_eq!(g.lights().len(), 0); ok(&mut g, "/effect glow"); assert_eq!(g.lights().len(), 1); assert_eq!(g.cheats.effects[0].1, 60.0);
    ok(&mut g, "/effect breath 5"); g.body.breath = 2.0; run(&mut g, 0.1, &still); assert_eq!(g.body.breath, g.body.fit.breath);
    assert!(ok(&mut g, "/effect").contains("Glow")); ok(&mut g, "/effect clear"); assert!(g.cheats.effects.is_empty() && g.lights().is_empty());
    no(&mut g, "/effect wings"); no(&mut g, "/effect speed long");
    // A leap goes higher with the spell on it.
    let top = |g: &mut Game| { run(g, 1.0, &still); let y = g.body.pos.y; g.act(Act::Jump); let mut most = 0.0f32; for _ in 0..60 { g.tick(1.0 / 30.0, &still); most = most.max(g.body.pos.y - y); } most };
    let plain = top(&mut g); ok(&mut g, "/effect jump 30 2"); let high = top(&mut g);
    assert!(plain > 0.6 && high > plain * 1.5, "{plain} then {high}");
}
#[test]
fn flight_is_for_creative_and_goes_where_it_is_looked() {
    let mut g = game();
    assert!(no(&mut g, "/fly").contains("Creative")); assert!(!g.cheats.fly);
    ok(&mut g, "/gamemode creative"); ok(&mut g, "/fly"); assert!(g.cheats.fly);
    let from = g.body.pos;
    run(&mut g, 2.0, &Input { up: true, ..Default::default() });
    assert!((g.body.pos.y - from.y - 28.0).abs() < 1.0, "{}", g.body.pos.y - from.y);
    let high = g.body.pos; run(&mut g, 1.0, &Input::default()); assert!(g.body.pos.distance(high) < 1e-3, "it hangs there");
    run(&mut g, 1.0, &Input { walk: glam::vec2(0.0, 1.0), run: true, ..Default::default() });
    assert!((g.body.pos.x - high.x - 42.0).abs() < 1.5 && (g.body.pos.y - high.y).abs() < 0.1, "{:?}", g.body.pos - high);
    // Down into the ground it does not go.
    run(&mut g, 6.0, &Input { down: true, ..Default::default() });
    assert!(!g.land.solid(g.body.pos + Vec3::Y * 0.9));
    ok(&mut g, "/fly"); assert!(!g.cheats.fly);
    // Out of Creative the wings are folded, though the switch is kept.
    ok(&mut g, "/fly on"); ok(&mut g, "/tp ~ 40 ~"); ok(&mut g, "/gamemode survival");
    run(&mut g, 1.0, &Input::default()); assert!(g.body.pos.y < 39.0);
}
#[test]
fn the_ground_is_dug_and_fires_are_lit_and_put_out() {
    let mut g = world(Difficulty::Creative);
    // Ashore, looking down at the ground.
    let site = g.land.sites()[0].pos; let mut at = None;
    'find: for r in 1..60 { for k in 0..16 { let a = k as f32 * 0.4; let (x, z) = (site.x + a.cos() * r as f32 * 6.0, site.z + a.sin() * r as f32 * 6.0); if g.land.height(x, z) > 1.5 { at = Some((x, z)); break 'find; } } }
    let Some((x, z)) = at else { return };
    ok(&mut g, &format!("/tp {x} {z}")); g.body.pitch = -1.4; g.body.pos.y += 1.0;
    let digs = g.land.digs.len();
    let out = g.command("/dig 3");
    if out[0].1 != Tone::Bad { assert!(g.land.digs.len() > digs); }
    no(&mut g, "/dig deep");
    ok(&mut g, "/fire"); run(&mut g, 0.1, &Input::default()); assert!(g.fires.len() == 1 && g.fires[0].0.distance(g.body.pos) < 8.0 || !g.blaze.flames.is_empty());
    assert_eq!(ok(&mut g, "/extinguish 1000"), "The fires are out"); assert!(g.fires.is_empty());
    assert!(g.blaze.flames.is_empty()); assert_eq!(ok(&mut g, "/extinguish"), "Nothing is burning near");
    g.body.pitch = 1.5; no(&mut g, "/fire");
}
#[test]
fn cheats_are_owned_up_to_once_and_kept_with_the_world() {
    let mut g = game();
    assert_eq!(g.command("/seed").len(), 1); assert!(!g.cheats.told);
    assert_eq!(no(&mut g, "/weather"), "Like this: /weather clear|windy|storm|rain [seconds]"); assert!(!g.cheats.told);
    let out = g.command("/feed"); assert!(out.len() == 2 && out[1].0.contains("cheats") && g.cheats.told);
    assert_eq!(g.command("/feed").len(), 1);
    ok(&mut g, "/god"); ok(&mut g, "/speed 2"); ok(&mut g, "/effect glow 100 2"); ok(&mut g, "/setspawn");
    let text = serde_json::to_string(&g.save()).unwrap();
    let g2 = Game::load(serde_json::from_str(&text).unwrap());
    assert!(g2.cheats.god && g2.cheats.told && g2.cheats.speed == 2.0 && g2.cheats.spawn.is_some() && g2.cheats.glow() == Some(16.0));
    // A world kept before there were commands still loads.
    let mut v: serde_json::Value = serde_json::from_str(&text).unwrap();
    v.as_object_mut().unwrap().remove("cheats");
    let old: Save = serde_json::from_value(v).unwrap();
    let g3 = Game::load(old); assert!(!g3.cheats.any() && g3.cheats.speed == 1.0);
}
#[test]
fn the_word_being_typed_is_finished() {
    let g = game();
    assert_eq!(g.complete("/we"), ["/weather"]);
    let s = g.complete("/s"); assert!(s.len() >= 8 && s.iter().all(|n| n.starts_with("/s")) && s.contains(&"/summon".to_string()) && s[0] == "/say");
    assert_eq!(g.complete("/").len(), HELP.len());
    assert_eq!(g.complete("/weather "), WEATHERS); assert_eq!(g.complete("/weather s"), ["storm"]); assert_eq!(g.complete("/WEATHER ST"), ["storm"]);
    assert_eq!(g.complete("/time "), ["set", "add"]); assert_eq!(g.complete("/time set d"), ["dawn", "day", "dusk"]);
    assert_eq!(g.complete("/give wo"), ["wood"]); assert!(g.complete("/give ").len() == Item::COUNT + Tool::COUNT + 1);
    assert_eq!(g.complete("/kill ")[0], "@e"); assert_eq!(g.complete("/kill dol"), ["dolphin"]);
    assert_eq!(g.complete("/tp s"), ["sea"]); assert!(g.complete("/tp sea ").contains(&"isles".to_string())); assert!(g.complete("/locate sea i").contains(&"isles".to_string()));
    assert_eq!(g.complete("/gamemode c"), ["creative"]); assert_eq!(g.complete("/difficulty "), ["easy", "medium", "hard"]);
    assert_eq!(g.complete("/boat sk"), ["skiff"]); assert!(g.complete("/summon kr").contains(&"kraken".to_string())); assert!(g.complete("/spawnboss ").contains(&"list".to_string()));
    assert_eq!(g.complete("/effect h"), ["haste"]); assert_eq!(g.complete("/build wal"), ["wall"]); assert_eq!(g.complete("/help wea"), ["weather"]); assert_eq!(g.complete("/fly "), ["on", "off"]);
    assert!(g.complete("/learn ").len() > 10 && g.complete("/learn ")[0] == "all");
    assert!(g.complete("hello").is_empty() && g.complete("").is_empty() && g.complete("/nothing x").is_empty() && g.complete("/weather storm 5 ").is_empty());
}
#[test]
fn words_are_told_apart() {
    assert_eq!((apart("weather", "wether"), apart("", "abc"), apart("tp", "tp")), (1, 3, 0));
    assert_eq!(nearest("gvie", HELP.iter().map(|c| c.name)), Some("give")); assert_eq!(nearest("zzzz", HELP.iter().map(|c| c.name)), None);
    assert_eq!((item("wood"), item("Driftwood"), item("pearls"), item("aqua"), item("s"), item("")), (Some(Item::Wood), Some(Item::Wood), Some(Item::Pearl), Some(Item::Gem), None, None));
    assert_eq!((coord("~", 5.0, 100.0), coord("~-2", 5.0, 100.0), coord("400", 5.0, 100.0), coord("~x", 5.0, 100.0), coord("nan", 5.0, 100.0)), (Some(5.0), Some(3.0), Some(100.0), None, None));
    assert_eq!((span(30.0), span(600.0), span(7200.0)), ("30 seconds".into(), "10 minutes".into(), "2.0 hours".into()));
}
#[test]
fn bosses_creatures_and_spells_answer_to_their_names() {
    let mut g = world(Difficulty::Creative);
    for &n in crate::boss::Bosses::NAMES {
        let out = g.command(&format!("/spawnboss {n}")); assert_eq!(out[0].1, Tone::Grand, "{n}: {out:?}"); assert!(g.bosses.awake.is_some(), "{n}");
        g.events.clear(); run(&mut g, 0.2, &Input::default()); assert!(g.events.iter().any(|e| matches!(e, Event::Banner(..))), "{n}");
        assert!(ok(&mut g, "/locate boss").contains("Marked"));
    }
    assert!(ok(&mut g, "/spawnboss list").contains("oldscar") && g.complete("/spawnboss old") == ["oldscar"]);
    assert_eq!(g.command("/boss OldScar")[0].1, Tone::Grand);
    assert!(no(&mut g, "/spawnboss oldscra").contains("oldscar"));
    // Creatures come, and go.
    let dolphins = |g: &Game| g.life.animals.iter().filter(|a| a.species == Species::Dolphin).count();
    ok(&mut g, "/kill @e"); run(&mut g, 0.1, &Input::default());
    ok(&mut g, "/kill dolphin"); let was = dolphins(&g);
    let out = g.command("/summon dolphin 3");
    if out[0].1 != Tone::Bad { run(&mut g, 1.0, &Input::default()); assert!(dolphins(&g) > was, "{out:?}"); ok(&mut g, "/kill dolphin 5000"); assert_eq!(dolphins(&g), 0); }
    assert!(no(&mut g, "/kill dolfin").contains("dolphin")); no(&mut g, "/kill dolphin far");
    for &s in Species::ALL { let out = g.command(&format!("/summon {}", s.id())); assert!(!out.is_empty(), "{s:?}"); }
    run(&mut g, 1.0, &Input::default());
    // Spells: each one answers, cast or not.
    assert!(ok(&mut g, "/enchant list").starts_with("Spells: ") && ok(&mut g, "/enchant").contains(crate::enchant::SPELLS[0].id));
    for s in crate::enchant::SPELLS { let out = g.command(&format!("/enchant {}", s.id)); assert!(out.len() >= 1 && !out[0].0.is_empty(), "{}", s.id); }
    no(&mut g, "/enchant nothing at all");
    assert!(g.complete("/enchant ").len() == crate::enchant::SPELLS.len() + 1);
}
