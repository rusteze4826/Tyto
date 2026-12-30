//! What kind of music somebody makes, from MusicBrainz, a free and open music database.
//!
//! Only when it has been switched on, and once for each artist: the answer is kept beside the settings. What is sent is the name
//! of the artist and that it is this program that asks. How the music feels is still up to the ear; the kind only helps `dj.rs`
//! to choose among looks that suit it about equally.
use crate::dj::LOOKS;
use crate::{app, state, sys, update};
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
}
use Kind::*;
#[cfg(test)]
const KINDS: [Kind; 9] = [Electric, Retro, Rap, Rock, Heavy, Calm, Groove, Trippy, Pop];
/// How a word of a genre begins, and what it is then. The first that fits counts, so the narrower ones come first.
const WORDS: &[(&str, Kind)] = &[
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
    ("pop", Pop), ("k pop", Pop), ("j pop", Pop), ("latin", Pop), ("reggaeton", Pop), ("afrobeats", Pop), ("bollywood", Pop),
];
/// The looks that go with each, from calm to wild, so that there is one for every song.
fn looks(k: Kind) -> &'static [&'static str] {
    match k {
        Electric => &["orbs", "orbit", "chrome", "grid", "neon", "pillars", "ring", "prism", "beams", "disco", "wormhole", "gasket", "tunnel", "shards", "lasers", "shaft", "helix", "scope", "moire", "hyper", "cubes", "gyroid", "gates", "plasma", "blocks", "warp", "core"],
        Retro => &["planet", "radar", "cassette", "ridges", "scope", "deco", "pyramids", "cubes", "gates", "warp", "flight", "lamps", "aero", "road", "skyline", "chrome", "neon", "grid", "city", "shift", "turbo", "drift", "exhaust"],
        Rap => &["cassette", "radar", "pipework", "knot", "blocks", "plasma", "core", "puff", "lamps", "joint", "skyline", "smoke", "leaves", "city", "hive", "pistons", "embers", "exhaust", "volt", "storm"],
        Rock => &["cells", "ridges", "scope", "lattice", "plasma", "warp", "lanterns", "rain", "orbit", "skyline", "ripples", "ribbons", "pillars", "hive", "beams", "embers", "burst", "fireworks", "volt", "storm"],
        Heavy => &["radar", "pipework", "lattice", "gyroid", "plasma", "core", "warp", "rain", "smoke", "hall", "hive", "pistons", "embers", "tunnel", "volt", "temple", "storm", "burst", "glitch", "lasers", "shaft"],
        Calm => &["nebula", "planet", "foil", "cells", "helix", "facets", "soap", "mercury", "snow", "tree", "silk", "lanterns", "rain", "lake", "aurora", "motes", "petals", "tide", "hall", "ribbons"],
        Groove => &["foil", "cassette", "deco", "facets", "knot", "pyramids", "cubes", "mercury", "silk", "wipers", "lamps", "orbs", "smoke", "ribbons", "dial", "neon", "ring", "disco", "fireworks"],
        Trippy => &["nebula", "foil", "cells", "helix", "quasi", "moire", "hyper", "gyroid", "soap", "aurora", "puff", "orbs", "tide", "shrooms", "leaves", "julia", "bulb", "mandala", "relic", "prism", "acid", "wormhole", "gasket", "tunnel"],
        Pop => &["foil", "facets", "knot", "deco", "quasi", "cubes", "gates", "blocks", "lanterns", "petals", "orbs", "aero", "chrome", "ribbons", "neon", "grid", "crystal", "disco", "rainbow", "shards", "fireworks", "burst"],
    }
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
        for (_, to) in LOOKS.iter().zip(&mut to).filter(|(l, _)| looks(k).contains(&l.0)) {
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
fn names(name: &str) -> Vec<&str> {
    let first = [", ", "; ", " & ", " / ", " x ", " feat. ", " ft. ", " with "].iter().filter_map(|s| name.find(s)).min().map(|i| name[..i].trim());
    [Some(name), first.filter(|f| !f.is_empty())].into_iter().flatten().collect()
}
fn plain(name: &str) -> String {
    let p: String = name.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect();
    if p.is_empty() { name.trim().to_lowercase() } else { p }
}
fn question(name: &str) -> String {
    let quoted = name.replace('\\', "\\\\").replace('"', "\\\"");
    let q = format!("artist:\"{quoted}\" OR alias:\"{quoted}\"");
    let safe: String = q.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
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
    KINDS.iter().map(|k| (format!("{k:?}"), std::array::from_fn(|i| looks(*k).contains(&LOOKS[i].0) as u8 as f32))).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    fn g(all: &[(&str, u64)]) -> Vec<(String, u64)> {
        all.iter().map(|(a, n)| (a.to_string(), *n)).collect()
    }
    #[test]
    fn genres_are_what_they_sound_like() {
        for (name, k) in [("hip hop", Rap), ("Trap", Rap), ("lo-fi hip hop", Calm), ("trip hop", Trippy), ("synth-pop", Retro), ("synthwave", Retro), ("french house", Electric), ("drum and bass", Electric), ("death metal", Heavy), ("hardcore punk", Heavy), ("trap metal", Heavy), ("hardcore hip hop", Rap), ("indie rock", Rock), ("post-punk", Rock), ("classic rock", Rock), ("contemporary r&b", Groove), ("reggae", Groove), ("reggaeton", Pop), ("k-pop", Pop), ("dub", Trippy), ("dance-pop", Electric), ("ambient", Calm)] {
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
