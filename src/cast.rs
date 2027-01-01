//! What each look of `dj.rs` is about, how much there is to see in it, what a room grows out of, and which ones were there lately.
use crate::dj::LOOKS;
use serde_json::{json, Value};
use std::sync::OnceLock;

const N: usize = LOOKS.len();
/// Looks of one family are alike, so two of them do not follow each other if it can be helped.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Family {
    Light,
    Nature,
    Space,
    Water,
    Sound,
    Tunnel,
    Force,
    Ink,
    Haunt,
    Drive,
    Engine,
    Lab,
    Haze,
    Glass,
    Shape,
    Fractal,
    India,
    Game,
    Anime,
}
use Family::*;
impl Family {
    /// Whether it goes with a certain kind of song above all.
    pub fn themed(self) -> bool {
        matches!(self, India | Game | Anime)
    }
}
const FAMILIES: [(Family, &[&str]); 19] = [
    (Light, &["silk", "aurora", "beams", "pillars", "prism", "ribbons", "rays", "lasers", "lanterns", "lamps", "disco", "skylamps", "mirrors", "geode"]),
    (Nature, &["petals", "woods", "peaks", "garden", "swamp", "snow", "lake", "tree", "clouds", "flight", "dunes", "cave", "monoliths", "thunder"]),
    (Space, &["motes", "space", "orbit", "planet", "nebula", "gyro", "trench"]),
    (Water, &["tide", "ripples", "rain", "mercury", "coral", "cells", "papercut", "reef", "jelly", "koi"]),
    (Sound, &["scope", "radar", "cassette", "vinyl", "stacks", "ring", "clocks", "tube", "ridges", "sets", "dial", "pile"]),
    (Tunnel, &["tunnel", "wormhole", "hyper", "warp", "vortex", "hypno", "turbo", "hall", "twist"]),
    (Force, &["volt", "embers", "storm", "plasma", "burst", "fireworks", "core", "fire", "eruption", "boom", "shards", "glitch"]),
    (Ink, &["web", "eyes", "slash", "jaws", "ruff", "clown", "hands", "scrawl", "billboard", "crowd", "drip", "worms", "brain", "masks", "tentacles", "barbed", "inktown", "stare", "fingers"]),
    (Haunt, &["moths", "crows", "candles", "ghosts", "graves", "hearts", "skulls", "spiders", "saucers", "suburb", "cellar", "maw", "bigtop", "ossuary", "widow", "carousel", "mall"]),
    (Drive, &["racer", "purge", "road", "drift", "wipers", "aero", "circuit", "skyline", "grid", "city", "rainbow", "boost", "traffic", "skid", "hotrod", "canyon", "underpass", "overpass", "chase", "alley", "launch"]),
    (Engine, &["pistons", "exhaust", "shift", "burnout", "staging", "motor", "grinder", "rims", "garage", "burner", "gears", "engine", "tyres", "stage", "clockwork"]),
    (Lab, &["flask", "bottles", "labor", "molecule", "coils", "globe", "reactor", "helix", "tank", "rack", "distil"]),
    (Haze, &["smoke", "joint", "acid", "puff", "leaves", "shrooms"]),
    (Glass, &["soap", "orbs", "chrome", "neon", "crystal", "foil", "facets", "knot", "linked"]),
    (Shape, &["hive", "deco", "moire", "quasi", "pipework", "cubes", "lattice", "gates", "blocks", "pyramids", "truchet", "mosaic", "flips", "spiro", "weave", "kaleido", "basalt", "popcity"]),
    (Fractal, &["julia", "mandala", "gasket", "relic", "bulb", "shaft", "temple", "gyroid", "sponge", "bubbles", "apollo"]),
    (India, &["rangoli", "paisley", "jali", "diyas", "peacock", "lotus", "chakra", "bandhani", "lorry", "henna", "yantra", "kolam", "palace", "stepwell", "garlands", "sheesh", "vimana"]),
    (Game, &["invaders", "falling", "maze", "platform", "barrage", "pixelfire", "highway", "pinball", "dungeon", "voxels", "trails", "asteroids", "coaster", "arcade", "slices"]),
    (Anime, &["speed", "sakura", "aura", "sigil", "blades", "summer", "wave", "clash", "comet", "cockpit", "panels", "spirits", "shrine", "isles", "dragon", "nightrail"]),
];
/// These take one's breath away more than how fierce they are would tell.
const RICH: [&str; 84] = [
    "clockwork", "popcity", "thunder", "sheesh", "slices", "geode", "vimana", "launch",
    "asteroids", "coaster", "dragon", "mirrors", "apollo", "twist", "trench", "maw", "bigtop", "engine", "widow", "ossuary", "inktown", "carousel", "chase", "tyres", "stage", "garlands",
    "volt", "jaws", "glitch", "lasers", "fireworks", "storm", "shards", "warp", "plasma", "burst", "hyper", "acid", "disco", "rainbow", "crystal", "tunnel", "speed", "aura", "blades", "clash", "wave", "barrage", "pixelfire", "highway", "pinball", "eruption", "boom", "stacks", "vortex", "hypno", "kaleido", "yantra",
    "chakra", "lorry", "peacock", "rangoli", "coils", "burnout", "grinder", "boost", "burner", "hotrod", "traffic", "skulls", "masks", "brain", "tentacles", "core", "shaft", "temple", "gates", "blocks", "trails", "sponge", "wormhole", "underpass", "canyon", "palace",
];
/// A room can only be seen on the whole screen. This is what it grows out of along the edges, and what it leaves there.
const OUT_OF: [(&str, &str); 76] = [
    ("koi", "lotus"), ("clockwork", "gears"), ("popcity", "mosaic"), ("thunder", "storm"), ("sheesh", "chakra"), ("nightrail", "comet"), ("slices", "falling"), ("alley", "neon"), ("geode", "crystal"), ("vimana", "yantra"), ("mall", "tube"), ("launch", "burner"),
    ("stepwell", "kolam"), ("garlands", "bandhani"), ("asteroids", "barrage"), ("coaster", "pinball"), ("arcade", "invaders"), ("shrine", "sakura"), ("isles", "summer"), ("dragon", "aura"), ("basalt", "flips"),
    ("gyro", "orbit"), ("reef", "silk"), ("mirrors", "disco"), ("apollo", "bubbles"), ("skylamps", "lanterns"), ("jelly", "cells"), ("twist", "speed"), ("monoliths", "lamps"), ("trench", "lasers"),
    ("cellar", "graves"), ("maw", "eruption"), ("bigtop", "kaleido"), ("engine", "motor"), ("overpass", "traffic"), ("tank", "reactor"),
    ("suburb", "woods"), ("fingers", "hands"), ("stare", "eyes"), ("pile", "sets"), ("inktown", "clown"), ("ossuary", "skulls"), ("widow", "spiders"), ("carousel", "saucers"),
    ("chase", "purge"), ("rack", "bottles"), ("stage", "aero"), ("tyres", "burnout"), ("distil", "labor"),
    ("flight", "lake"), ("hall", "deco"), ("mercury", "soap"), ("city", "skyline"), ("wormhole", "tunnel"), ("temple", "vortex"), ("relic", "mandala"), ("bulb", "julia"), ("shaft", "warp"),
    ("gates", "boost"), ("lattice", "pipework"), ("gyroid", "moire"), ("blocks", "cubes"), ("knot", "chrome"), ("nebula", "motes"), ("core", "burst"), ("pyramids", "ridges"), ("palace", "rangoli"),
    ("dungeon", "maze"), ("voxels", "platform"), ("trails", "highway"), ("sponge", "gasket"), ("linked", "truchet"), ("cave", "coral"), ("dunes", "planet"), ("canyon", "road"), ("underpass", "drift"),
];

pub struct Part {
    pub family: Family,
    /// How much there is to see and how it moves one, 0 to 1.
    pub wow: f32,
    /// What it grows out of, or for the desktop: the room that grows out of it.
    pub other: Option<usize>,
}
pub fn find(name: &str) -> Option<usize> {
    LOOKS.iter().position(|l| l.0 == name)
}
pub fn part(i: usize) -> &'static Part {
    static ALL: OnceLock<Vec<Part>> = OnceLock::new();
    &ALL.get_or_init(|| {
        (0..N).map(|i| {
            let (name, is) = LOOKS[i];
            let mix = crate::mixes::of(i);
            let rich = if RICH.contains(&name) || mix.as_ref().is_some_and(|m| m.great()) { 0.24 } else { 0.0 };
            Part {
                family: mix.map_or_else(|| FAMILIES.iter().find(|f| f.1.contains(&name)).map_or(Light, |f| f.0), |m| m.family),
                wow: (0.72 * is[0] + rich + if crate::dj::deep(i) { 0.08 } else { 0.0 }).clamp(0.0, 1.0),
                other: OUT_OF.iter().find_map(|(room, edge)| if *room == name { find(edge) } else if *edge == name { find(room) } else { None }),
            }
        }).collect()
    })[i]
}

/// Which look was there how long ago, counted in looks. It is kept, or every evening would begin with the same ones.
#[derive(Clone)]
pub struct Seen {
    count: u32,
    when: [u32; N],
    /// The families of the last few, the latest first.
    pub lately: [Option<Family>; 4],
}
impl Seen {
    pub const NOTHING: Seen = Seen { count: 1000, when: [0; N], lately: [None; 4] };
    pub fn note(&mut self, i: usize) {
        self.count += 1;
        self.when[i] = self.count;
        self.lately.rotate_right(1);
        self.lately[0] = Some(part(i).family);
    }
    /// How many others came since.
    pub fn ago(&self, i: usize) -> f32 {
        (self.count - self.when[i]) as f32
    }
    fn file() -> std::path::PathBuf {
        crate::state::dir().join("seen.json")
    }
    fn read(v: &Value) -> Seen {
        let mut s = Seen::NOTHING;
        // Names, as there may be more looks or others some day. The last one comes first.
        for (ago, name) in v.as_array().into_iter().flatten().enumerate() {
            if let Some(i) = name.as_str().and_then(find) {
                s.when[i] = s.count.saturating_sub(ago as u32 + 1);
            }
        }
        s
    }
    fn told(&self) -> Value {
        let mut all: Vec<usize> = (0..N).filter(|i| self.when[*i] > 0).collect();
        all.sort_by_key(|i| std::cmp::Reverse(self.when[*i]));
        json!(all.into_iter().map(|i| LOOKS[i].0).collect::<Vec<_>>())
    }
    pub fn load() -> Seen {
        std::fs::read_to_string(Seen::file()).ok().and_then(|t| serde_json::from_str(&t).ok()).map_or(Seen::NOTHING, |v| Seen::read(&v))
    }
    pub fn save(&self) {
        let _ = std::fs::write(Seen::file(), self.told().to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_look_is_in_one_family() {
        let drawn = &LOOKS[..crate::mixes::FIRST];
        for (name, _) in drawn {
            assert_eq!(FAMILIES.iter().filter(|f| f.1.contains(name)).count(), 1, "{name}");
        }
        assert_eq!(FAMILIES.iter().map(|f| f.1.len()).sum::<usize>(), drawn.len());
        for name in RICH.iter().chain(OUT_OF.iter().flat_map(|(a, b)| [a, b])) {
            assert!(find(name).is_some(), "{name}");
        }
    }
    /// So many as there should be, and so many of them in the manner of each of the two.
    #[test]
    fn there_are_enough_of_each() {
        let of = |f: &dyn Fn(usize) -> bool| (0..N).filter(|i| f(*i)).count();
        let (games, anime) = (of(&|i| part(i).family == Game), of(&|i| part(i).family == Anime));
        let (his, race) = (of(&|i| crate::dj::akin(1, i)), of(&|i| crate::dj::akin(2, i)));
        println!("LOOKS {N}: games {games}, anime {anime}, others {}, of which {his} his and {race} that album's", N - games - anime);
        // Only what is a picture of its own counts, so these grow with every new one.
        assert!(games >= 40 && anime >= 40 && N - games - anime >= 250 && his + race >= 100);
    }
    /// Each room has its light along the edges, which is for everybody and suits about the same music, and leads back to it.
    #[test]
    fn every_room_grows_out_of_a_light() {
        for i in (0..N).filter(|i| crate::dj::room(*i)) {
            let o = part(i).other.unwrap_or_else(|| panic!("{} grows out of nothing", LOOKS[i].0));
            // Some are for everybody although their light is only for his songs.
            for set in (0..crate::dj::SETS).filter(|s| crate::dj::of(*s, true).any(|l| l == i) && (crate::dj::akin(*s, i) || !crate::dj::akin(1, i) && !crate::dj::akin(2, i))) {
                assert!(crate::dj::of(set, false).any(|l| l == o), "{} cannot be seen on the desktop", LOOKS[o].0);
            }
            assert!((LOOKS[i].1[0] - LOOKS[o].1[0]).abs() < 0.25, "{} and {}", LOOKS[i].0, LOOKS[o].0);
            assert_eq!(part(o).other, Some(i), "{}", LOOKS[o].0);
        }
    }
    #[test]
    fn what_was_seen_is_known_the_next_day() {
        let mut s = Seen::NOTHING;
        [5, 9, 5, 120, 7].into_iter().for_each(|i| s.note(i));
        let t = Seen::read(&s.told());
        assert!(t.ago(7) < t.ago(120) && t.ago(120) < t.ago(5) && t.ago(5) < t.ago(9) && t.ago(9) < 10.0 && t.ago(0) > 900.0);
        for bad in [json!(null), json!({"a": 1}), json!([1, "nothing", null])] {
            assert!(Seen::read(&bad).ago(0) > 900.0);
        }
    }
}
