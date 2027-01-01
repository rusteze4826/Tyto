//! What kind of music somebody makes, from MusicBrainz, a free and open music database.
//!
//! Only when it has been switched on, and once for each artist: the answer is kept beside the settings. What is sent is the name
//! of the artist and that it is this program that asks. How the music feels is still up to the ear; the kind only helps `dj.rs`
//! to choose among looks that suit it about equally.
use crate::cast::{find, Family};
use crate::dj::LOOKS;
use crate::{app, mixes, state, sys, update};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

/// Off until somebody wants it.
pub const SWITCH: &str = "MusicGenre";
/// How much each look goes with the artist, 0 to 1.
pub type Likes = [f32; LOOKS.len()];
pub const NONE: Likes = [0.0; LOOKS.len()];

/// So long an artist has to stay: nobody is asked about songs that are skipped.
const SETTLE: Duration = Duration::from_secs(3);
/// They want no more than one question a second.
const APART: Duration = Duration::from_millis(1300);
/// How long to wait after no answer, how often to try, and how long to leave it then.
const AGAIN: Duration = Duration::from_secs(20);
const TRIES: u32 = 3;
const REST: Duration = Duration::from_secs(900);
/// So many artists are kept. One nobody knew is asked for again after two months.
const MOST: usize = 500;
const UNKNOWN: u64 = 60 * 24 * 3600 * 10_000_000;

// ---- What goes with what ----
#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Electric,
    Retro,
    Rap,
    Rock,
    Heavy,
    Calm,
    Groove,
    Trippy,
    Pop,
    Desi,
    Anime,
    Game,
}
use Kind::*;
#[cfg(test)]
const KINDS: [Kind; 12] = [Electric, Retro, Rap, Rock, Heavy, Calm, Groove, Trippy, Pop, Desi, Anime, Game];
/// How a word of a genre begins, and what it is then. The first that fits counts, so the narrower ones come first.
const WORDS: &[(&str, Kind)] = &[
    ("bollywood", Desi), ("desi ", Desi), ("filmi", Desi), ("bhangra", Desi), ("punjabi", Desi), ("hindi", Desi), ("tamil", Desi), ("telugu", Desi), ("indian", Desi), ("hindustani", Desi), ("carnatic", Desi), ("qawwali", Desi), ("ghazal", Desi), ("sufi", Desi), ("indi pop", Desi), ("raga ", Desi),
    ("anime", Anime), ("j pop", Anime), ("jpop", Anime), ("j rock", Anime), ("vocaloid", Anime), ("anison", Anime), ("kawaii", Anime), ("denpa", Anime), ("touhou", Anime), ("city pop", Anime),
    ("chiptune", Game), ("8 bit", Game), ("8bit", Game), ("bitpop", Game), ("nintendocore", Game), ("video game", Game), ("videogame", Game), ("game music", Game), ("vgm", Game),
    ("lo fi", Calm), ("lofi", Calm), ("chill", Calm), ("downtempo", Calm),
    ("trip hop", Trippy), ("dream pop", Trippy), ("shoegaze", Trippy), ("blackgaze", Trippy), ("psychedel", Trippy), ("neo psychedel", Trippy), ("psytrance", Trippy), ("space rock", Trippy), ("stoner", Trippy), ("dub ", Trippy),
    ("synthwave", Retro), ("vaporwave", Retro), ("retrowave", Retro), ("outrun", Retro), ("synth pop", Retro), ("synthpop", Retro), ("new wave", Retro), ("darkwave", Retro), ("coldwave", Retro), ("italo disco", Retro), ("future funk", Retro),
    ("trap metal", Heavy), ("rap metal", Heavy), ("rap rock", Heavy), ("nu metal", Heavy), ("drumstep", Electric), ("trap edm", Electric),
    ("hip hop", Rap), ("hiphop", Rap), ("rap", Rap), ("trap", Rap), ("drill", Rap), ("grime", Rap), ("phonk", Rap), ("horrorcore", Rap), ("boom bap", Rap),
    ("pop punk", Rock), ("post punk", Rock), ("post rock", Rock), ("garage rock", Rock), ("folk rock", Rock), ("pop rock", Rock), ("electronic rock", Rock), ("blues rock", Rock), ("indie", Rock), ("alternative", Rock), ("grunge", Rock), ("emo", Rock), ("britpop", Rock),
    ("metal", Heavy), ("punk", Heavy), ("hardcore", Heavy), ("deathcore", Heavy), ("grindcore", Heavy), ("mathcore", Heavy), ("industrial", Heavy), ("screamo", Heavy), ("noise", Heavy), ("djent", Heavy), ("hard rock", Heavy),
    ("electro", Electric), ("house", Electric), ("techno", Electric), ("trance", Electric), ("dubstep", Electric), ("drum and bass", Electric), ("drum n bass", Electric), ("jungle", Electric), ("edm", Electric), ("eurodance", Electric), ("dance", Electric), ("rave", Electric), ("idm", Electric), ("hardstyle", Electric), ("breakbeat", Electric), ("big beat", Electric), ("future bass", Electric), ("uk garage", Electric), ("hyperpop", Electric), ("glitch", Electric),
    ("disco", Groove), ("funk", Groove), ("soul", Groove), ("neo soul", Groove), ("r&b", Groove), ("rnb", Groove), ("rhythm and blues", Groove), ("jazz", Groove), ("blues", Groove), ("reggae ", Groove), ("ska", Groove), ("swing", Groove), ("bossa nova", Groove),
    ("ambient", Calm), ("classical", Calm), ("modern classical", Calm), ("neoclassical", Calm), ("piano", Calm), ("acoustic", Calm), ("singer songwriter", Calm), ("soundtrack", Calm), ("film score", Calm), ("new age", Calm), ("baroque", Calm), ("romantic", Calm), ("opera", Calm), ("choral", Calm), ("folk", Calm), ("country", Calm), ("ballad", Calm), ("slowcore", Calm),
    ("rock", Rock),
    ("pop", Pop), ("k pop", Pop), ("latin", Pop), ("reggaeton", Pop), ("afrobeats", Pop),
];
/// The looks that go with each, from calm to wild, so that there is one for every song.
fn looks(k: Kind) -> &'static [&'static str] {
    match k {
        Electric => &["orbs", "orbit", "chrome", "grid", "neon", "pillars", "ring", "prism", "beams", "disco", "wormhole", "gasket", "tunnel", "shards", "lasers", "shaft", "helix", "scope", "moire", "hyper", "cubes", "gyroid", "gates", "plasma", "blocks", "warp", "core", "truchet", "kaleido", "vortex", "mosaic", "bubbles", "mirrors", "twist", "gyro", "coils", "sigil", "hypno", "spiro", "slices", "alley", "clockwork"],
        Retro => &["highway", "trails", "underpass", "staging", "overpass", "alley", "nightrail", "planet", "radar", "cassette", "ridges", "scope", "deco", "pyramids", "cubes", "gates", "warp", "flight", "lamps", "aero", "road", "skyline", "chrome", "neon", "grid", "city", "shift", "turbo", "drift", "exhaust"],
        Rap => &["stacks", "crows", "candles", "traffic", "garage", "rims", "boom", "underpass", "alley", "cellar", "engine", "boost", "moths", "cassette", "radar", "pipework", "knot", "blocks", "plasma", "core", "puff", "lamps", "joint", "skyline", "smoke", "leaves", "city", "hive", "pistons", "embers", "exhaust", "volt", "storm"],
        Rock => &["crows", "eruption", "comet", "canyon", "grinder", "stacks", "basalt", "thunder", "boom", "monoliths", "hearts", "skid", "cells", "ridges", "scope", "lattice", "plasma", "warp", "lanterns", "rain", "orbit", "skyline", "ripples", "ribbons", "pillars", "hive", "beams", "embers", "burst", "fireworks", "volt", "storm"],
        Heavy => &["graves", "eruption", "grinder", "burner", "gears", "engine", "trench", "maw", "coils", "thunder", "clockwork", "basalt", "motor", "radar", "pipework", "lattice", "gyroid", "plasma", "core", "warp", "rain", "smoke", "hall", "hive", "pistons", "embers", "tunnel", "volt", "temple", "storm", "burst", "glitch", "lasers", "shaft"],
        Calm => &["lotus", "kolam", "papercut", "coral", "comet", "spiro", "dunes", "reef", "skylamps", "isles", "koi", "monoliths", "jelly", "ghosts", "spirits", "cave", "nebula", "planet", "foil", "cells", "helix", "facets", "soap", "mercury", "snow", "tree", "silk", "lanterns", "rain", "lake", "aurora", "motes", "petals", "tide", "hall", "ribbons"],
        Groove => &["weave", "flips", "bubbles", "rims", "hearts", "kaleido", "hypno", "mosaic", "mirrors", "papercut", "tank", "geode", "gyro", "foil", "cassette", "deco", "facets", "knot", "pyramids", "cubes", "mercury", "silk", "wipers", "lamps", "orbs", "smoke", "ribbons", "dial", "neon", "ring", "disco", "fireworks"],
        Trippy => &["hypno", "kaleido", "vortex", "coral", "bubbles", "spiro", "jelly", "apollo", "moths", "globe", "bigtop", "geode", "truchet", "molecule", "sponge", "nebula", "foil", "cells", "helix", "quasi", "moire", "hyper", "gyroid", "soap", "aurora", "puff", "orbs", "tide", "shrooms", "leaves", "julia", "bulb", "mandala", "relic", "prism", "acid", "wormhole", "gasket", "tunnel"],
        Pop => &["hearts", "papercut", "flips", "bubbles", "kaleido", "coaster", "popcity", "stacks", "weave", "skylamps", "slices", "bandhani", "foil", "facets", "knot", "deco", "quasi", "cubes", "gates", "blocks", "lanterns", "petals", "orbs", "aero", "chrome", "ribbons", "neon", "grid", "crystal", "disco", "rainbow", "shards", "fireworks", "burst"],
        Desi => &["rangoli", "paisley", "jali", "diyas", "peacock", "lotus", "chakra", "bandhani", "lorry", "henna", "yantra", "kolam", "palace", "stepwell", "garlands", "sheesh", "vimana", "koi", "lanterns", "fireworks", "mandala"],
        Anime => &["speed", "sakura", "aura", "sigil", "blades", "summer", "wave", "clash", "comet", "cockpit", "panels", "spirits", "shrine", "isles", "dragon", "nightrail", "skylamps", "petals", "neon", "crystal"],
        Game => &["invaders", "falling", "maze", "platform", "barrage", "pixelfire", "highway", "pinball", "dungeon", "voxels", "trails", "asteroids", "coaster", "arcade", "slices", "rainbow", "planet", "snow", "cubes", "blocks"],
    }
}
/// And which themes of `mixes.rs`.
fn themes(k: Kind) -> &'static [&'static str] {
    match k {
        Electric => &["concert", "nightdrive", "orbitstation", "neonarcade", "neonmoon"],
        Retro => &["nightdrive", "vinylroom", "palmracer", "neonarcade", "pixelquest"],
        Rap => &["rooftop", "nightdrive", "mushroomwood", "garagebay", "streetrun"],
        Rock => &["concert", "desert", "highsea", "hellforge"],
        Heavy => &["concert", "inkcarnival", "gravehill", "hellforge", "bloodalley"],
        Calm => &["alpinelake", "bamboo", "reef", "snowvillage", "canal", "greenhouse", "riverbridge", "campfire"],
        Groove => &["vinylroom", "rooftop", "canal", "funfair"],
        Trippy => &["mushroomwood", "reef", "orbitstation", "slimejungle", "endlessstair"],
        Pop => &["balloons", "lighthouse", "concert", "canal", "skyisland"],
        Desi => &["ghats"],
        Anime | Game => &[],
    }
}
fn goes(k: Kind, look: usize) -> bool {
    looks(k).contains(&LOOKS[look].0) || mixes::theme_of(look).is_some_and(|t| match mixes::about(t) {
        Family::Game if k == Game => true,
        Family::Anime if k == Anime => true,
        _ => themes(k).contains(&mixes::called(t)),
    })
}
/// What the songs of somebody are about, if that has looks of its own. Each of these goes with one kind only.
pub fn theme(likes: &Likes) -> Option<Family> {
    let much = |n: &str| find(n).map_or(0.0, |i| likes[i]);
    [(much("diyas"), Family::India), (much("sakura"), Family::Anime), (much("platform"), Family::Game)].into_iter().filter(|x| x.0 >= 0.5).max_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
}
/// What a song is about as far as its own words tell. Nobody is asked for this.
pub fn hint(title: &str, artist: &str, album: &str) -> Option<Family> {
    let all = format!("{title}\n{artist}\n{album}");
    let of = |from: u32, to: u32| all.chars().any(|c| (from..=to).contains(&(c as u32)));
    // The scripts of India, from Devanagari to Malayalam, and the two that only Japanese has.
    if of(0x0900, 0x0D7F) {
        return Some(Family::India);
    }
    let plain = |t: &str| format!(" {} ", t.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" "));
    let (low, who) = (plain(&all), plain(artist));
    let says = |words: &[&str]| words.iter().any(|w| low.contains(&format!(" {w} ")));
    let is_by = |names: &[&str]| names.iter().any(|w| who.contains(&format!(" {w} ")));
    if says(&["chiptune", "8 bit", "8bit", "16 bit", "game soundtrack", "game ost", "video game", "videogame", "boss theme", "boss battle", "arcade mix", "nintendo", "minecraft", "undertale", "deltarune", "terraria", "hollow knight", "zelda", "pokemon", "sonic the hedgehog", "super mario", "doom eternal", "geometry dash", "cuphead", "stardew valley", "hotline miami", "cyberpunk 2077", "valorant", "league of legends", "genshin impact"]) {
        return Some(Family::Game);
    }
    if says(&["anime", "anison", "vocaloid", "hatsune miku", "nightcore", "opening theme", "ending theme", "naruto", "one piece", "attack on titan", "jujutsu kaisen", "demon slayer", "chainsaw man", "evangelion", "tokyo ghoul", "studio ghibli", "ghibli", "touhou"]) || is_by(&["joe hisaishi", "yoasobi", "radwimps", "kenshi yonezu"]) || of(0x3041, 0x30FF) {
        return Some(Family::Anime);
    }
    let sung = says(&["bollywood", "bhangra", "punjabi", "hindi", "desi", "tamil", "telugu", "malayalam", "kannada", "marathi", "bengali", "qawwali", "ghazal", "raag", "sitar", "tabla", "coke studio"]);
    (sung || is_by(&["t series", "arijit singh", "a r rahman", "ar rahman", "pritam", "shreya ghoshal", "atif aslam", "diljit dosanjh", "ap dhillon", "sidhu moose wala", "karan aujla", "badshah", "honey singh", "yo yo honey singh", "divine", "seedhe maut", "kr na", "raftaar", "emiway bantai", "prateek kuhad", "anuv jain", "nucleya", "kishore kumar", "lata mangeshkar", "mohammed rafi", "nusrat fateh ali khan", "sonu nigam", "anirudh ravichander", "vishal shekhar", "shankar ehsaan loy", "amit trivedi", "mohit chauhan", "kk"])).then_some(Family::India)
}
fn kind(genre: &str) -> Option<Kind> {
    let g = format!(" {} ", genre.to_lowercase().replace(['-', '_', '/'], " "));
    WORDS.iter().find(|w| g.contains(&format!(" {}", w.0))).map(|w| w.1)
}
fn likes(genres: &[(String, u64)]) -> Likes {
    let mut all: Vec<(Kind, u64)> = vec![];
    for (g, n) in genres {
        let Some(k) = kind(g) else { continue };
        match all.iter_mut().find(|a| a.0 == k) {
            Some(a) => a.1 += n,
            None => all.push((k, *n)),
        }
    }
    let most = all.iter().map(|a| a.1).max().unwrap_or(1).max(1) as f32;
    let mut to = NONE;
    for (k, n) in all {
        for (_, to) in to.iter_mut().enumerate().filter(|(l, _)| goes(k, *l)) {
            *to = to.max(n as f32 / most);
        }
    }
    to
}

// ---- Whom to ask about ----
/// The artist of a song, or nobody if it may not be music: only songs say which album they are from. Videos do not, except in
/// the channels that YouTube makes of albums, and what else somebody watches is nobody's business.
pub fn artist(artist: &str, album: &str) -> Option<String> {
    let topic = artist.strip_suffix(" - Topic");
    let name = topic.unwrap_or(artist).trim();
    let nobody = ["", "unknown artist", "various artists", "unknown", "spotify", "advertisement"].contains(&name.to_lowercase().as_str());
    (!nobody && name.chars().count() <= 100 && (topic.is_some() || !album.trim().is_empty())).then(|| name.into())
}
/// The name as it is, and the first of several if nobody has that one.
pub fn names(name: &str) -> Vec<&str> {
    let first = [", ", "; ", " & ", " / ", " x ", " feat. ", " ft. ", " with "].iter().filter_map(|s| name.find(s)).min().map(|i| name[..i].trim());
    [Some(name), first.filter(|f| !f.is_empty())].into_iter().flatten().collect()
}
pub fn plain(name: &str) -> String {
    let p: String = name.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect();
    if p.is_empty() { name.trim().to_lowercase() } else { p }
}
fn question(name: &str) -> String {
    let quoted = name.replace('\\', "\\\\").replace('"', "\\\"");
    let q = format!("artist:\"{quoted}\" OR alias:\"{quoted}\"");
    let safe = update::safe(&q);
    #[cfg(feature = "shots")]
    if let Ok(at) = std::env::var("TYTO_GENRES") {
        return format!("{at}/artist?query={safe}&limit=5&fmt=json");
    }
    format!("https://musicbrainz.org/ws/2/artist?query={safe}&limit=5&fmt=json")
}
/// The genres of the artist who has this very name. Of several with the same one it has to be clear who is meant.
/// `None`: that was not an answer.
fn genres(answer: &[u8], name: &str) -> Option<Vec<(String, u64)>> {
    let v: Value = serde_json::from_slice(answer).ok()?;
    let is = |v: &Value| v["name"].as_str().is_some_and(|n| plain(n) == plain(name));
    let all = v["artists"].as_array()?;
    let found = |named: &dyn Fn(&Value) -> bool| -> Vec<Vec<(String, u64)>> {
        all.iter().filter(|a| named(a)).map(|a| {
            let mut t: Vec<(String, u64)> = a["tags"].as_array().into_iter().flatten().filter_map(|t| Some((t["name"].as_str()?.to_lowercase(), t["count"].as_u64().filter(|n| *n > 0)?))).filter(|t| kind(&t.0).is_some()).collect();
            t.sort_by_key(|t| std::cmp::Reverse(t.1));
            t.truncate(10);
            t
        }).collect()
    };
    let mut same = found(&is);
    if same.is_empty() {
        same = found(&|a| a["aliases"].as_array().is_some_and(|l| l.iter().any(is)));
    }
    let sum = |t: &Vec<(String, u64)>| t.iter().map(|t| t.1).sum::<u64>();
    same.sort_by_key(|t| std::cmp::Reverse(sum(t)));
    let clear = same.len() < 2 || sum(&same[0]) >= 3 * sum(&same[1]);
    Some(if clear { same.into_iter().next().unwrap_or_default() } else { vec![] })
}
fn look_up(name: &str) -> Option<Vec<(String, u64)>> {
    let me = format!("{}/{} ( https://github.com/{} )", app::NAME.replace(' ', "-"), app::VERSION, app::HOME.trim());
    let mut found = vec![];
    for (i, n) in names(name).into_iter().enumerate() {
        if i > 0 {
            std::thread::sleep(APART);
        }
        let (status, answer) = update::get_as(&me, &question(n), 1 << 20).ok()?;
        found = genres(&answer, n).filter(|_| status == 200)?;
        if !found.is_empty() {
            break;
        }
    }
    Some(found)
}

// ---- What is known ----
fn file() -> PathBuf {
    state::dir().join("genres.json")
}
fn read() -> Value {
    std::fs::read_to_string(file()).ok().and_then(|t| serde_json::from_str(&t).ok()).filter(Value::is_object).unwrap_or(json!({}))
}
fn known(all: &Value, name: &str, now: u64) -> Option<Vec<(String, u64)>> {
    let a = &all[plain(name)];
    let g: Vec<(String, u64)> = a["Genres"].as_array()?.iter().filter_map(|g| Some((g[0].as_str()?.into(), g[1].as_u64()?))).collect();
    (!g.is_empty() || now.saturating_sub(a["When"].as_u64()?) < UNKNOWN).then_some(g)
}
fn keep(all: &mut Value, name: &str, genres: &[(String, u64)], now: u64) {
    let Some(m) = all.as_object_mut() else { return };
    // The one asked about last stands last, and the oldest goes.
    m.shift_remove(&plain(name));
    while m.len() >= MOST {
        let Some(k) = m.keys().next().cloned() else { break };
        m.shift_remove(&k);
    }
    m.insert(plain(name), json!({ "Genres": genres, "When": now }));
}
/// Whether it is wanted has changed. What was kept goes when it is not.
pub fn switched(on: bool) {
    state::set(SWITCH, on);
    if !on {
        let _ = std::fs::remove_file(file());
    }
}
fn wanted() -> bool {
    state::on(&state::read(), SWITCH)
}

/// Finds out about one artist after the other and tells of each. Of several that come quickly only the last one counts.
pub fn follow(rx: Receiver<String>, tell: impl Fn(String, Likes)) {
    let mut rest: Option<Instant> = None;
    'next: while let Ok(mut name) = rx.recv() {
        let (mut wait, mut tries) = (SETTLE, 0);
        loop {
            if let Some(g) = known(&read(), &name, sys::now()) {
                tell(name, likes(&g));
                continue 'next;
            }
            match rx.recv_timeout(wait) {
                Ok(n) => {
                    (name, wait, tries) = (n, SETTLE, 0);
                    continue;
                }
                Err(RecvTimeoutError::Disconnected) => return,
                Err(RecvTimeoutError::Timeout) => {}
            }
            if rest.is_some_and(|r| r > Instant::now()) || !wanted() {
                continue 'next;
            }
            match look_up(&name) {
                // It may have been switched off meanwhile.
                Some(_) if !wanted() => continue 'next,
                Some(g) => {
                    let mut all = read();
                    keep(&mut all, &name, &g, sys::now());
                    let _ = std::fs::write(file(), all.to_string());
                    tell(name, likes(&g));
                    continue 'next;
                }
                None => {
                    tries += 1;
                    if tries == TRIES {
                        rest = Some(Instant::now() + REST);
                        continue 'next;
                    }
                    wait = AGAIN * tries;
                }
            }
        }
    }
}

#[cfg(test)]
pub fn all_kinds() -> Vec<(String, Likes)> {
    KINDS.iter().map(|k| (format!("{k:?}"), std::array::from_fn(|i| goes(*k, i) as u8 as f32))).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    fn g(all: &[(&str, u64)]) -> Vec<(String, u64)> {
        all.iter().map(|(a, n)| (a.to_string(), *n)).collect()
    }
    #[test]
    fn genres_are_what_they_sound_like() {
        for (name, k) in [("hip hop", Rap), ("Trap", Rap), ("lo-fi hip hop", Calm), ("trip hop", Trippy), ("synth-pop", Retro), ("synthwave", Retro), ("french house", Electric), ("drum and bass", Electric), ("death metal", Heavy), ("hardcore punk", Heavy), ("trap metal", Heavy), ("hardcore hip hop", Rap), ("indie rock", Rock), ("post-punk", Rock), ("classic rock", Rock), ("contemporary r&b", Groove), ("reggae", Groove), ("reggaeton", Pop), ("k-pop", Pop), ("Bollywood", Desi), ("indian classical", Desi), ("J-Pop", Anime), ("8-bit", Game), ("video game music", Game), ("dub", Trippy), ("dance-pop", Electric), ("ambient", Calm)] {
            assert_eq!(kind(name), Some(k), "{name}");
        }
        for name in ["french", "seen live", "2008 universal fire victim", "american", "producer", "demo", ""] {
            assert_eq!(kind(name), None, "{name}");
        }
    }
    /// Every one of them exists, is for everybody, and there is one near every song, on the desktop as well.
    #[test]
    fn every_kind_has_looks_for_calm_and_for_wild_songs() {
        let free: Vec<usize> = crate::dj::of(0, false).collect();
        for k in KINDS {
            assert!(themes(k).iter().all(|n| (0..mixes::THEMED).any(|t| mixes::called(t) == *n)), "{k:?}");
            for l in looks(k) {
                let i = LOOKS.iter().position(|x| x.0 == *l).unwrap_or_else(|| panic!("{l} does not exist"));
                assert!(crate::dj::of(0, true).any(|x| x == i), "{l} is only for one artist");
            }
            // A calm artist has no wild looks; should a song be wild after all, the ear decides alone.
            for e in [0.2, 0.4, 0.6, 0.8].into_iter().filter(|e| k != Calm || *e < 0.7) {
                assert!(free.iter().any(|i| looks(k).contains(&LOOKS[*i].0) && (LOOKS[*i].1[0] - e).abs() < 0.15), "{k:?} has nothing at {e}");
            }
        }
    }
    #[test]
    fn some_songs_tell_what_they_are_about() {
        for (title, by, album, is) in [("तुम ही हो", "", "", Some(Family::India)), ("Tum Hi Ho", "Arijit Singh", "Aashiqui 2", Some(Family::India)), ("Kal Ho Naa Ho", "Shankar-Ehsaan-Loy", "", Some(Family::India)), ("夜に駆ける", "YOASOBI", "", Some(Family::Anime)), ("Blue Bird (From \"Naruto\")", "", "", Some(Family::Anime)), ("Boss Theme", "", "Night Ferry (Game Soundtrack)", Some(Family::Game)),
            // Words within words, and Chinese, say nothing.
            ("Marion", "Hindia", "Desire", None), ("晴天", "", "", None), ("GOOP", "Lil Darkie", "", None), ("Divine", "Night Ferry", "Mario", None), ("", "", "", None)] {
            assert_eq!(hint(title, by, album), is, "{title}, {by}, {album}");
        }
        assert_eq!(theme(&likes(&g(&[("bollywood", 9), ("pop", 4)]))), Some(Family::India));
        assert_eq!((theme(&likes(&g(&[("house", 9), ("j-pop", 2)]))), theme(&NONE)), (None, None));
    }
    #[test]
    fn what_is_said_most_counts_most() {
        let l = likes(&g(&[("house", 20), ("electronic", 20), ("disco", 10), ("french", 90)]));
        let of = |n: &str| l[LOOKS.iter().position(|x| x.0 == n).unwrap()];
        assert_eq!((of("lasers"), of("mercury"), of("disco"), of("rain")), (1.0, 0.25, 1.0, 0.0));
        assert!(likes(&[]) == NONE && likes(&g(&[("french", 9)])) == NONE);
    }
    #[test]
    fn only_music_is_asked_about() {
        assert_eq!(artist("Night Ferry", "Harbour").as_deref(), Some("Night Ferry"));
        assert_eq!(artist("Night Ferry - Topic", "").as_deref(), Some("Night Ferry"));
        for (a, album) in [("Somebody's channel", ""), ("", "Harbour"), ("Various Artists", "Hits"), ("Unknown artist", "x")] {
            assert_eq!(artist(a, album), None, "{a}");
        }
        assert_eq!(names("Simon & Garfunkel"), ["Simon & Garfunkel", "Simon"]);
        assert_eq!(names("Night Ferry"), ["Night Ferry"]);
        assert_eq!(names("A, B & C"), ["A, B & C", "A"]);
    }
    #[test]
    fn a_name_cannot_change_the_question() {
        let q = question("AC/DC \"x\" & y?z=1");
        let q = q.split_once("query=").unwrap().1;
        assert_eq!(q.matches('&').count(), 2, "{q}");
        assert!(q.contains("AC%2FDC%20%5C%22x%5C%22%20%26%20y%3Fz%3D1") && question("Björk").contains("Bj%C3%B6rk"), "{q}");
    }
    #[test]
    fn it_has_to_be_clear_who_is_meant() {
        let one = |n: &str, t: &str| format!(r#"{{"name":"{n}","score":100,"tags":[{t}]}}"#);
        let all = |l: &[String]| format!(r#"{{"artists":[{}]}}"#, l.join(","));
        let (rock, house, few) = (r#"{"name":"rock","count":9},{"name":"seen live","count":50}"#, r#"{"name":"house","count":8}"#, r#"{"name":"jazz","count":1},{"name":"pop","count":0}"#);
        let ask = |t: String, n: &str| genres(t.as_bytes(), n);
        assert_eq!(ask(all(&[one("Lamp", rock), one("Lamp Post", house)]), "lamp"), Some(g(&[("rock", 9)])));
        assert_eq!(ask(all(&[one("Lamp", few), one("LAMP", rock)]), "Lamp"), Some(g(&[("rock", 9)])), "the one everybody means");
        assert_eq!(ask(all(&[one("Lamp", rock), one("Lamp", house)]), "Lamp"), Some(vec![]), "either");
        assert_eq!(ask(all(&[one("Other", rock)]), "Lamp"), Some(vec![]));
        assert_eq!(ask(r#"{"artists":[{"name":"Lamp & Co","aliases":[{"name":"Lamp"}],"tags":[{"name":"funk","count":2}]}]}"#.into(), "Lamp"), Some(g(&[("funk", 2)])));
        assert_eq!(ask(r#"{"artists":[{"name":"Lamp"}]}"#.into(), "Lamp"), Some(vec![]), "without any");
        for bad in ["", "<html>", r#"{"error":"busy"}"#] {
            assert_eq!(ask(bad.into(), "Lamp"), None);
        }
    }
    #[test]
    fn it_is_asked_once_and_not_kept_for_ever() {
        let mut all = json!({});
        keep(&mut all, "Night Ferry", &g(&[("house", 3)]), 5);
        keep(&mut all, "Nobody", &[], 5);
        assert_eq!(known(&all, "NIGHT  FERRY", u64::MAX), Some(g(&[("house", 3)])));
        assert_eq!((known(&all, "Nobody", 6), known(&all, "Nobody", 6 + UNKNOWN), known(&all, "Else", 6)), (Some(vec![]), None, None));
        for i in 0..MOST {
            keep(&mut all, &format!("a{i}"), &[], 7);
        }
        assert!(all.as_object().unwrap().len() == MOST && known(&all, "Night Ferry", 7).is_none() && known(&all, "a0", 7).is_some());
    }
}
