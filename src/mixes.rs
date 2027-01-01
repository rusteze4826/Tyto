//! Places: three kinds of scenes, for everybody, as in games and as in anime. Each place is painted by a program of its own and has up to three
//! views, as many as are pictures in their own right. The light in them goes from mist over day and dusk to night while one looks, and a storm comes up
//! when a fierce song gets loud. All of it is drawn for Tyto: moods and places that such games and films have in common, nobody's figures, names or signs.
use crate::cast::Family;

/// So many looks are not places; the programs of the places come after theirs, the bar and the edges.
pub const FIRST: usize = 253;
const VIEWS: usize = 3;
const HOURS: usize = 5;
const BY_VIEW: [[f32; 3]; VIEWS] = [[-0.02, 0.0, 0.02], [0.05, 0.02, -0.03], [-0.03, -0.02, 0.03]];
/// How many hours pass in a second of a song that goes at its usual pace.
const PASSES: f32 = 0.055;

/// What the air is full of.
mod air {
    pub const NOTHING: u8 = 0;
    pub const RAIN: u8 = 1;
    pub const SNOW: u8 = 2;
    pub const PETALS: u8 = 3;
    pub const EMBERS: u8 = 4;
    pub const FIREFLIES: u8 = 5;
    pub const DUST: u8 = 6;
    pub const LEAVES: u8 = 7;
}
use air::*;
/// How it is finished: as it is, as on a console of the nineties, in large dots, with ink, or with water and paint.
const CLEAN: u8 = 0;
const NINETIES: u8 = 1;
const DOTS: u8 = 2;
const INKED: u8 = 3;
const PAINTED: u8 = 4;

struct Place {
    name: &'static str,
    /// What it is about, and for whom: everybody, or 1 and 2 as `dj.rs` counts them.
    family: Family,
    whose: u8,
    mood: [f32; 3],
    /// By the hour: mist, day, dusk, night and storm.
    air: [u8; HOURS],
    /// Which of its views there are, a bit for each, and between which hours the light goes to and fro; from 0 to 4 it goes round.
    views: u8,
    light: (f32, f32),
    made: u8,
    /// Whether one looks into the depth, and whether one flies through it.
    deep: bool,
    rush: bool,
}
const fn place(name: &'static str, family: Family, mood: [f32; 3], air: [u8; HOURS]) -> Place {
    Place { name, family, whose: 0, mood, air, made: CLEAN, deep: false, rush: false, views: 7, light: (0.0, 4.0) }
}
impl Place {
    const fn made(self, made: u8) -> Place {
        Place { made, ..self }
    }
    const fn of(self, whose: u8) -> Place {
        Place { whose, ..self }
    }
    const fn seen(self, views: u8) -> Place {
        Place { views, ..self }
    }
    const fn light(self, from: f32, to: f32) -> Place {
        Place { light: (from, to), ..self }
    }
    const fn deep(self) -> Place {
        Place { deep: true, ..self }
    }
    const fn rush(self) -> Place {
        Place { deep: true, rush: true, ..self }
    }
}
/// In the order of their programs.
const PLACES: [Place; 94] = [
    place("rooftop", Family::Light, [0.46, 0.56, 0.62], [DUST, NOTHING, NOTHING, NOTHING, RAIN]),
    place("lighthouse", Family::Water, [0.40, 0.58, 0.72], [DUST, NOTHING, NOTHING, NOTHING, RAIN]).seen(6),
    place("concert", Family::Sound, [0.84, 0.66, 0.42], [DUST, LEAVES, EMBERS, DUST, RAIN]).seen(3).light(1.5, 3.3),
    place("alpinelake", Family::Nature, [0.24, 0.62, 0.84], [DUST, NOTHING, LEAVES, FIREFLIES, SNOW]),
    place("bamboo", Family::Nature, [0.22, 0.56, 0.86], [DUST, LEAVES, LEAVES, FIREFLIES, RAIN]).seen(1),
    place("reef", Family::Water, [0.32, 0.66, 0.78], [DUST, NOTHING, NOTHING, DUST, NOTHING]).seen(6),
    place("desert", Family::Nature, [0.38, 0.70, 0.66], [DUST, NOTHING, DUST, NOTHING, DUST]).seen(6),
    place("greenhouse", Family::Nature, [0.30, 0.74, 0.76], [DUST, LEAVES, PETALS, FIREFLIES, RAIN]).seen(2),
    place("orbitstation", Family::Space, [0.42, 0.46, 0.74], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(3),
    place("balloons", Family::Light, [0.36, 0.82, 0.74], [DUST, NOTHING, PETALS, FIREFLIES, RAIN]).seen(2),
    place("snowvillage", Family::Nature, [0.20, 0.64, 0.84], [SNOW, SNOW, SNOW, SNOW, SNOW]).seen(4),
    place("ghats", Family::India, [0.46, 0.78, 0.66], [DUST, PETALS, PETALS, FIREFLIES, RAIN]).seen(2),
    place("canal", Family::Light, [0.34, 0.58, 0.74], [DUST, LEAVES, LEAVES, NOTHING, RAIN]).seen(1),
    place("mushroomwood", Family::Haze, [0.50, 0.72, 0.66], [DUST, DUST, DUST, FIREFLIES, EMBERS]).seen(2),
    place("vinylroom", Family::Sound, [0.38, 0.52, 0.66], [DUST, NOTHING, NOTHING, NOTHING, NOTHING]).seen(6),
    place("nightdrive", Family::Drive, [0.62, 0.58, 0.58], [DUST, NOTHING, NOTHING, NOTHING, RAIN]).rush().light(1.5, 3.6).seen(6),
    place("inkcarnival", Family::Ink, [0.78, 0.34, 0.34], [DUST, NOTHING, EMBERS, NOTHING, RAIN]).of(1).made(INKED).seen(2).light(1.8, 3.6),
    place("gravehill", Family::Haunt, [0.58, 0.20, 0.50], [DUST, LEAVES, EMBERS, FIREFLIES, RAIN]).of(1).made(NINETIES).deep().seen(4).light(2.0, 4.0),
    place("streetrun", Family::Drive, [0.90, 0.56, 0.32], [DUST, NOTHING, EMBERS, NOTHING, RAIN]).of(2).rush().light(1.6, 3.4).seen(5),
    place("garagebay", Family::Engine, [0.74, 0.46, 0.38], [DUST, NOTHING, EMBERS, EMBERS, NOTHING]).of(2).seen(5).light(1.4, 3.4),
    place("funfair", Family::Game, [0.66, 0.78, 0.50], [DUST, LEAVES, EMBERS, NOTHING, RAIN]).seen(5),
    place("moontower", Family::Game, [0.58, 0.40, 0.56], [DUST, NOTHING, NOTHING, NOTHING, RAIN]).light(2.0, 3.8).seen(2),
    place("whaleport", Family::Game, [0.40, 0.32, 0.66], [DUST, NOTHING, NOTHING, NOTHING, RAIN]).seen(1),
    place("royalroad", Family::Game, [0.64, 0.76, 0.50], [DUST, PETALS, LEAVES, FIREFLIES, RAIN]).seen(1),
    place("noirstreet", Family::Game, [0.48, 0.36, 0.56], [DUST, NOTHING, NOTHING, NOTHING, RAIN]).made(INKED).seen(6).light(2.0, 4.0),
    place("slimejungle", Family::Game, [0.60, 0.80, 0.56], [DUST, DUST, DUST, FIREFLIES, RAIN]).seen(2),
    place("neonarcade", Family::Game, [0.80, 0.74, 0.40], [DUST, NOTHING, NOTHING, NOTHING, NOTHING]).rush().seen(5),
    place("pixelquest", Family::Game, [0.70, 0.84, 0.48], [DUST, NOTHING, LEAVES, FIREFLIES, SNOW]).made(DOTS).seen(2),
    place("torchkeep", Family::Game, [0.52, 0.28, 0.54], [DUST, DUST, EMBERS, EMBERS, EMBERS]).made(NINETIES).rush().seen(4),
    place("bonfire", Family::Game, [0.24, 0.26, 0.78], [DUST, DUST, EMBERS, EMBERS, RAIN]).seen(2).light(1.7, 4.0),
    place("starfighter", Family::Game, [0.92, 0.52, 0.30], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).rush().seen(1),
    place("palmracer", Family::Game, [0.84, 0.82, 0.38], [DUST, NOTHING, NOTHING, NOTHING, RAIN]).rush().seen(1),
    place("cosyfarm", Family::Game, [0.16, 0.84, 0.84], [DUST, PETALS, LEAVES, FIREFLIES, RAIN]).seen(1),
    place("staticfog", Family::Game, [0.34, 0.14, 0.64], [DUST, DUST, DUST, DUST, RAIN]).made(NINETIES).deep().seen(4).light(2.6, 4.0),
    place("voxelisle", Family::Game, [0.38, 0.86, 0.68], [DUST, NOTHING, NOTHING, NOTHING, SNOW]).deep().seen(1),
    place("mechbay", Family::Game, [0.76, 0.48, 0.40], [DUST, NOTHING, EMBERS, EMBERS, RAIN]).seen(2),
    place("colossus", Family::Game, [0.50, 0.50, 0.64], [DUST, DUST, LEAVES, NOTHING, RAIN]).seen(2),
    place("crystalcave", Family::Game, [0.28, 0.56, 0.78], [DUST, DUST, DUST, FIREFLIES, EMBERS]).seen(1),
    place("hellforge", Family::Game, [0.88, 0.45, 0.25], [EMBERS, EMBERS, EMBERS, EMBERS, EMBERS]).light(1.9, 3.4).seen(2),
    place("overgrown", Family::Game, [0.44, 0.60, 0.68], [DUST, LEAVES, LEAVES, FIREFLIES, RAIN]).seen(2),
    place("powerlines", Family::Anime, [0.40, 0.72, 0.66], [DUST, NOTHING, PETALS, FIREFLIES, RAIN]).seen(2),
    place("highsea", Family::Anime, [0.66, 0.78, 0.56], [DUST, NOTHING, NOTHING, NOTHING, RAIN]).seen(2),
    place("redsea", Family::Anime, [0.56, 0.36, 0.60], [DUST, NOTHING, NOTHING, NOTHING, RAIN]).seen(6).light(1.4, 3.5),
    place("endlessstair", Family::Anime, [0.54, 0.66, 0.50], [DUST, NOTHING, PETALS, NOTHING, NOTHING]).deep().seen(3),
    place("tatamimaze", Family::Anime, [0.60, 0.74, 0.54], [DUST, PETALS, LEAVES, FIREFLIES, NOTHING]).deep().seen(3),
    place("undercity", Family::Anime, [0.72, 0.48, 0.44], [DUST, NOTHING, EMBERS, DUST, RAIN]).seen(1).light(1.5, 3.6),
    place("campfire", Family::Anime, [0.18, 0.56, 0.86], [DUST, LEAVES, LEAVES, FIREFLIES, RAIN]).made(PAINTED).seen(2).light(1.6, 3.5),
    place("riverbridge", Family::Anime, [0.26, 0.64, 0.82], [DUST, PETALS, PETALS, FIREFLIES, SNOW]).made(PAINTED).seen(2),
    place("neonmoon", Family::Anime, [0.86, 0.60, 0.36], [DUST, NOTHING, NOTHING, NOTHING, RAIN]).deep().seen(3).light(1.8, 3.4),
    place("bloodalley", Family::Anime, [0.94, 0.32, 0.20], [DUST, NOTHING, EMBERS, NOTHING, RAIN]).seen(1).light(1.9, 3.5),
    place("nightshrine", Family::Anime, [0.70, 0.26, 0.42], [DUST, LEAVES, EMBERS, EMBERS, RAIN]).light(1.7, 3.8),
    place("greatwave", Family::Anime, [0.78, 0.66, 0.48], [DUST, NOTHING, PETALS, NOTHING, RAIN]).made(PAINTED).seen(1),
    place("greatwall", Family::Anime, [0.86, 0.38, 0.30], [DUST, LEAVES, EMBERS, NOTHING, RAIN]).seen(2),
    place("leafroofs", Family::Anime, [0.74, 0.74, 0.44], [LEAVES, LEAVES, LEAVES, LEAVES, RAIN]).seen(4),
    place("whitedesert", Family::Anime, [0.64, 0.22, 0.46], [DUST, NOTHING, NOTHING, NOTHING, DUST]).seen(2).light(2.2, 4.0),
    place("blacksun", Family::Anime, [0.82, 0.14, 0.34], [EMBERS, EMBERS, EMBERS, EMBERS, RAIN]).made(INKED).seen(2).light(1.8, 3.4),
    place("powerup", Family::Anime, [0.96, 0.72, 0.20], [DUST, EMBERS, EMBERS, EMBERS, EMBERS]).seen(2),
    place("belltower", Family::Anime, [0.48, 0.16, 0.56], [DUST, LEAVES, LEAVES, NOTHING, RAIN]).seen(4).light(1.6, 4.0),
    place("sunsettrain", Family::Anime, [0.32, 0.68, 0.76], [DUST, NOTHING, NOTHING, NOTHING, RAIN]).deep().seen(3),
    place("skyisland", Family::Anime, [0.44, 0.84, 0.72], [DUST, PETALS, LEAVES, FIREFLIES, RAIN]).seen(1),
    place("slashmenu", Family::Game, [0.78, 0.62, 0.42], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1),
    place("hackspace", Family::Game, [0.70, 0.60, 0.50], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1).deep(),
    place("filmreel", Family::Game, [0.62, 0.84, 0.44], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1),
    place("moonwine", Family::Game, [0.56, 0.60, 0.74], [DUST, PETALS, PETALS, FIREFLIES, RAIN]).seen(1).light(1.4, 4.0),
    place("hollowbench", Family::Game, [0.20, 0.26, 0.82], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1),
    place("blockfall", Family::Game, [0.66, 0.66, 0.48], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1),
    place("testroom", Family::Game, [0.48, 0.56, 0.60], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1),
    place("tinyplanets", Family::Game, [0.30, 0.66, 0.80], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1),
    place("neonfloor", Family::Game, [0.86, 0.54, 0.36], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1),
    place("isotown", Family::Game, [0.44, 0.80, 0.62], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1),
    place("notehighway", Family::Game, [0.88, 0.68, 0.36], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1).rush(),
    place("pinball", Family::Game, [0.74, 0.78, 0.40], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1),
    place("versus", Family::Game, [0.90, 0.46, 0.28], [DUST, PETALS, EMBERS, EMBERS, RAIN]).seen(1),
    place("mangapage", Family::Anime, [0.72, 0.62, 0.44], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1),
    place("shogiwater", Family::Anime, [0.16, 0.44, 0.86], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1),
    place("hexbarrier", Family::Anime, [0.86, 0.36, 0.34], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1),
    place("glassrose", Family::Anime, [0.40, 0.42, 0.72], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1),
    place("koiink", Family::Anime, [0.18, 0.66, 0.88], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1),
    place("walkinghouse", Family::Anime, [0.44, 0.78, 0.70], [DUST, PETALS, LEAVES, FIREFLIES, RAIN]).seen(1),
    place("jazzframes", Family::Anime, [0.56, 0.66, 0.52], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1),
    place("cockpit", Family::Anime, [0.80, 0.50, 0.40], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1),
    place("lighttrail", Family::Anime, [0.90, 0.46, 0.34], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1).rush(),
    place("redlilies", Family::Anime, [0.34, 0.40, 0.78], [DUST, PETALS, PETALS, FIREFLIES, RAIN]).seen(1).light(1.3, 4.0),
    place("ribbonburst", Family::Anime, [0.74, 0.92, 0.50], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1),
    place("noodlebowl", Family::Anime, [0.24, 0.76, 0.76], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1),
    place("spiraldrill", Family::Anime, [0.94, 0.70, 0.36], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1),
    place("cardtable", Family::Game, [0.60, 0.56, 0.56], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1),
    place("clawmachine", Family::Game, [0.56, 0.90, 0.50], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1),
    place("mapquest", Family::Game, [0.36, 0.70, 0.72], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1),
    place("blueprintmech", Family::Anime, [0.62, 0.46, 0.50], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1),
    place("origamicranes", Family::Anime, [0.28, 0.82, 0.86], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1),
    place("umbrellarain", Family::Light, [0.34, 0.50, 0.74], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1),
    place("subwaymap", Family::Shape, [0.58, 0.64, 0.58], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1),
    place("laundromat", Family::Sound, [0.42, 0.84, 0.60], [NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).seen(1),
];
/// How many programs there are for all of them.
pub const PROGRAMS: usize = PLACES.len();
/// How many scenes there are.
pub const COUNT: usize = {
    let (mut n, mut i) = (0, 0);
    while i < PLACES.len() {
        n += PLACES[i].views.count_ones() as usize;
        i += 1;
    }
    n
};
/// Place and view of each scene.
const SCENES: [(u8, u8); COUNT] = {
    let (mut all, mut n, mut i) = ([(0, 0); COUNT], 0, 0);
    while i < PLACES.len() {
        let mut v = 0;
        while v < VIEWS {
            if PLACES[i].views >> v & 1 == 1 {
                all[n] = (i as u8, v as u8);
                n += 1;
            }
            v += 1;
        }
        i += 1;
    }
    all
};
/// How many places there are.
pub const THEMED: usize = PLACES.len();

pub struct Mix {
    pub place: usize,
    pub family: Family,
    pub view: usize,
}
const fn mix(n: usize) -> Mix {
    let (place, view) = (SCENES[n].0 as usize, SCENES[n].1 as usize);
    Mix { place, family: PLACES[place].family, view }
}
const fn held(v: f32, from: f32, to: f32) -> f32 {
    if v < from { from } else if v > to { to } else { v }
}
const fn mood_of(n: usize) -> [f32; 3] {
    let m = mix(n);
    let (p, v) = (PLACES[m.place].mood, BY_VIEW[m.view]);
    [held(p[0] + v[0], 0.06, 1.0), held(p[1] + v[1], 0.0, 1.0), held(p[2] + v[2], 0.06, 0.95)]
}
/// Which place and which of its scenes a look is, if it is one.
pub fn of(look: usize) -> Option<Mix> {
    (FIRST..FIRST + COUNT).contains(&look).then(|| mix(look - FIRST))
}
impl Mix {
    /// What hour it is after it has gone for so many seconds of the song.
    fn hour(&self, since: f32) -> f32 {
        let (from, to) = PLACES[self.place].light;
        // Each begins somewhere else.
        let first = ((self.place * 7 + self.view * 5) % 16) as f32 / 16.0;
        if to - from >= 4.0 {
            return (first * 4.0 + since * PASSES).rem_euclid(4.0);
        }
        let way = (first * 2.0 + since * PASSES / (to - from)).rem_euclid(2.0);
        from + (to - from) * if way > 1.0 { 2.0 - way } else { way }
    }
    /// As the programs want it, after so many seconds of the song and with so much of a storm.
    pub fn rows(&self, since: f32, storm: f32) -> [[f32; 4]; 3] {
        let p = &PLACES[self.place];
        let air = p.air.iter().rev().fold(0, |n, a| n * 8 + *a as u32);
        let (hour, storm) = told().unwrap_or((self.hour(since), storm));
        [[self.view as f32, 0.0, storm, hour], [air as f32, p.made as f32, 0.0, ((self.place * 5 + self.view * 7) % 23) as f32], [0.0, 0.0, 0.0, ((self.place + self.view) % 4) as f32]]
    }
    /// Whether it shows the most there is to see, which is kept for the great moments.
    pub fn great(&self) -> bool {
        self.view == 1
    }
}

/// For looking at them at an hour of one's own choice: 0 to 3, and 4 for a storm.
fn told() -> Option<(f32, f32)> {
    #[cfg(feature = "shots")]
    if let Some(h) = std::env::var("TYTO_HOUR").ok().and_then(|h| h.parse::<f32>().ok()) {
        return Some(if h > 3.9 { (2.6, 1.0) } else { (h, 0.0) });
    }
    None
}

// ---- Their names ----
const ROOM: usize = 20;
const LETTERS: [[u8; ROOM]; COUNT] = {
    let (mut all, mut n) = ([[0; ROOM]; COUNT], 0);
    while n < COUNT {
        let (name, k, mut i) = (PLACES[SCENES[n].0 as usize].name.as_bytes(), SCENES[n].1, 0);
        while i < name.len() {
            all[n][i] = name[i];
            i += 1;
        }
        (all[n][i], all[n][i + 1]) = (b'-', b'1' + k);
        n += 1;
    }
    all
};
/// Name and mood of one, as `dj.rs` lists them.
pub const fn listed(n: usize) -> (&'static str, [f32; 3]) {
    let all: &'static [[u8; ROOM]; COUNT] = &LETTERS;
    let (name, _) = all[n].split_at(PLACES[SCENES[n].0 as usize].name.len() + 2);
    match std::str::from_utf8(name) {
        Ok(name) => (name, mood_of(n)),
        Err(_) => panic!(),
    }
}
/// Which place a look belongs to.
pub fn theme_of(look: usize) -> Option<usize> {
    look.checked_sub(FIRST).and_then(|n| SCENES.get(n)).map(|s| s.0 as usize)
}
/// The looks of a place.
pub fn looks(place: usize) -> std::ops::Range<usize> {
    let at = |p: usize| FIRST + SCENES.partition_point(|s| (s.0 as usize) < p);
    at(place)..at(place + 1)
}
pub fn called(place: usize) -> &'static str {
    PLACES[place].name
}
pub fn about(place: usize) -> Family {
    PLACES[place].family
}
/// In whose manner it is, 0 for nobody's.
pub fn whose(place: usize) -> usize {
    PLACES[place].whose as usize
}
pub fn mood(place: usize) -> [f32; 3] {
    PLACES[place].mood
}
/// Whether a look is seen into the depth, and whether one flies through it.
pub fn round(look: usize) -> bool {
    theme_of(look).is_some_and(|t| PLACES[t].deep)
}
pub fn rushes(look: usize) -> bool {
    theme_of(look).is_some_and(|t| PLACES[t].rush)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dj::LOOKS;
    #[test]
    fn no_two_are_alike() {
        let mut seen = std::collections::HashSet::new();
        for n in 0..COUNT {
            let m = mix(n);
            assert!(seen.insert((m.place, m.view)), "{} is there twice", LOOKS[FIRST + n].0);
        }
        let names: std::collections::HashSet<_> = LOOKS.iter().map(|l| l.0).collect();
        assert_eq!(names.len(), LOOKS.len());
    }
    #[test]
    fn the_light_goes_on_without_a_jump() {
        for n in 0..COUNT {
            let m = mix(n);
            let mut was = m.hour(0.0);
            for i in 1..4000 {
                let is = m.hour(i as f32 * 0.1);
                let d = (is - was).abs();
                assert!((0.0..=4.0).contains(&is) && d.min(4.0 - d) < 0.02, "{} {was} {is}", LOOKS[FIRST + n].0);
                was = is;
            }
        }
    }
    #[test]
    fn everybody_gets_their_share() {
        let count = |f: &dyn Fn(usize) -> bool| (0..LOOKS.len()).filter(|i| f(*i)).count();
        let of = |is: Family| count(&|i| i >= FIRST && mix(i - FIRST).family == is);
        let (games, anime) = (of(Family::Game), of(Family::Anime));
        let (his, race) = (count(&|i| crate::dj::akin(1, i)), count(&|i| crate::dj::akin(2, i)));
        let n = [LOOKS.len() - games - anime, games, anime, his, race];
        eprintln!("normal, games, anime, one artist, one album: {n:?}");
        assert!(n[0] >= 280 && games >= 36 && anime >= 40 && his + race >= 100, "{n:?}");
    }
}
