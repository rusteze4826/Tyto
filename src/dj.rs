//! Decides what is seen to the music. `ear.rs` says how it feels, where the beat lies, and when a new part begins; this picks
//! the look that fits, changes it where the song changes, and drives the light with the beat.
//!
//! Every look has its place among the moods. The nearest one wins, but not one that was only just there, and never one that
//! is much fiercer or calmer than the music. A change is done on a beat: it is under way before, as the beat is known beforehand.
//! Where no beat can be made out it starts on a hit instead, and when the bass drops at once.
use crate::ear::{Heard, BANDS, BARS};
use smooth_shapes::color::Color;

/// What the looks of `light.hlsl` are for: how much energy, how bright, how much it flows, each 0 to 1. From `HIS` on they are
/// drawings: up to `RACE` for one artist only, the two after that for one album, those up to `ALBUM` in the manner of that
/// album but for everybody, and the last ones for everybody. Those from `DEEP` on are only for the whole screen.
pub const HIS: usize = 22;
pub const RACE: usize = 43;
const SHARED: usize = 45;
pub const ALBUM: usize = 57;
/// From `ALBUM` up to here they are about smoke and what it does. They are for everybody too, and come more often for the artist.
pub const HAZY: usize = 62;
/// This one is for songs that are fast.
const RAINBOW: usize = 62;
pub const DEEP: usize = 97;
/// What there is to choose from: 0 for everybody, 1 with those for the artist, 2 with those for the album. `whole`: on the
/// whole screen.
#[cfg(test)]
pub const SETS: usize = 3;
pub fn of(set: usize, whole: bool) -> impl Iterator<Item = usize> + Clone {
    (0..LOOKS.len()).filter(move |i| match set {
        _ if *i < HIS || *i >= SHARED => whole || *i < DEEP,
        1 => *i < RACE,
        2 => *i >= RACE,
        _ => false,
    })
}
/// Whether it was made for such songs, or in their manner.
fn akin(set: usize, i: usize) -> bool {
    set == 1 && ((HIS..RACE).contains(&i) || (ALBUM..HAZY).contains(&i)) || set == 2 && ((RACE..ALBUM).contains(&i) || i == RAINBOW)
}
pub const LOOKS: [(&str, [f32; 3]); 114] = [
    ("silk", [0.15, 0.50, 0.90]),
    ("aurora", [0.22, 0.40, 0.80]),
    ("motes", [0.26, 0.70, 0.60]),
    ("petals", [0.30, 0.80, 0.55]),
    ("rain", [0.20, 0.20, 0.50]),
    ("tide", [0.36, 0.45, 0.85]),
    ("smoke", [0.46, 0.20, 0.60]),
    ("ribbons", [0.52, 0.60, 0.65]),
    ("ripples", [0.50, 0.50, 0.25]),
    ("pillars", [0.60, 0.70, 0.20]),
    ("prism", [0.68, 0.45, 0.50]),
    ("beams", [0.74, 0.60, 0.30]),
    ("embers", [0.80, 0.30, 0.35]),
    ("volt", [0.90, 0.20, 0.10]),
    ("lanterns", [0.18, 0.75, 0.70]),
    ("orbit", [0.34, 0.35, 0.60]),
    ("skyline", [0.44, 0.40, 0.40]),
    ("grid", [0.58, 0.75, 0.45]),
    ("ring", [0.64, 0.55, 0.35]),
    ("hive", [0.72, 0.30, 0.25]),
    ("tunnel", [0.84, 0.60, 0.40]),
    ("glitch", [0.94, 0.45, 0.20]),
    ("clocks", [0.26, 0.50, 0.75]),
    ("woods", [0.40, 0.50, 0.65]),
    ("space", [0.32, 0.40, 0.75]),
    ("peaks", [0.18, 0.25, 0.45]),
    ("web", [0.50, 0.15, 0.35]),
    ("eyes", [0.56, 0.60, 0.40]),
    ("tube", [0.50, 0.45, 0.25]),
    ("rays", [0.66, 0.80, 0.50]),
    ("fire", [0.76, 0.35, 0.55]),
    ("slash", [0.84, 0.55, 0.20]),
    ("jaws", [0.92, 0.20, 0.10]),
    ("ruff", [0.80, 0.75, 0.30]),
    ("clown", [0.72, 0.55, 0.40]),
    ("clouds", [0.12, 0.85, 0.70]),
    ("swamp", [0.38, 0.20, 0.65]),
    ("vinyl", [0.36, 0.70, 0.45]),
    ("crowd", [0.48, 0.70, 0.60]),
    ("hands", [0.64, 0.45, 0.25]),
    ("scrawl", [0.90, 0.60, 0.40]),
    ("billboard", [0.40, 0.75, 0.60]),
    ("garden", [0.24, 0.80, 0.60]),
    ("racer", [0.62, 0.70, 0.55]),
    ("purge", [0.82, 0.75, 0.50]),
    ("flask", [0.16, 0.55, 0.80]),
    ("lamps", [0.30, 0.40, 0.75]),
    ("road", [0.42, 0.50, 0.60]),
    ("dial", [0.52, 0.55, 0.40]),
    ("pistons", [0.72, 0.35, 0.25]),
    ("exhaust", [0.92, 0.50, 0.20]),
    ("shift", [0.60, 0.75, 0.30]),
    ("turbo", [0.70, 0.65, 0.35]),
    ("circuit", [0.46, 0.70, 0.55]),
    ("wipers", [0.24, 0.60, 0.70]),
    ("drift", [0.82, 0.65, 0.45]),
    ("aero", [0.36, 0.75, 0.75]),
    ("leaves", [0.50, 0.75, 0.55]),
    ("joint", [0.34, 0.60, 0.70]),
    ("shrooms", [0.44, 0.85, 0.60]),
    ("acid", [0.74, 0.85, 0.55]),
    ("puff", [0.24, 0.55, 0.80]),
    ("rainbow", [0.80, 0.85, 0.50]),
    ("lake", [0.22, 0.90, 0.85]),
    ("soap", [0.10, 0.85, 0.75]),
    ("orbs", [0.34, 0.80, 0.70]),
    ("chrome", [0.46, 0.85, 0.80]),
    ("neon", [0.56, 0.80, 0.50]),
    ("crystal", [0.66, 0.90, 0.45]),
    ("disco", [0.78, 0.90, 0.40]),
    ("fireworks", [0.86, 0.80, 0.30]),
    ("lasers", [0.96, 0.75, 0.25]),
    ("snow", [0.20, 0.75, 0.70]),
    ("julia", [0.42, 0.55, 0.75]),
    ("tree", [0.28, 0.65, 0.65]),
    ("mandala", [0.58, 0.60, 0.55]),
    ("gasket", [0.80, 0.65, 0.35]),
    ("burst", [0.88, 0.70, 0.35]),
    ("storm", [0.93, 0.25, 0.30]),
    ("shards", [0.85, 0.80, 0.25]),
    ("scope", [0.52, 0.45, 0.60]),
    ("moire", [0.64, 0.60, 0.55]),
    ("pipework", [0.56, 0.65, 0.40]),
    ("facets", [0.44, 0.70, 0.65]),
    ("quasi", [0.60, 0.75, 0.70]),
    ("radar", [0.40, 0.35, 0.40]),
    ("foil", [0.30, 0.90, 0.70]),
    ("deco", [0.50, 0.80, 0.45]),
    ("hyper", [0.70, 0.55, 0.50]),
    ("ridges", [0.46, 0.55, 0.50]),
    ("cubes", [0.66, 0.80, 0.30]),
    ("cassette", [0.36, 0.60, 0.50]),
    ("plasma", [0.86, 0.50, 0.40]),
    ("warp", [0.95, 0.65, 0.30]),
    ("planet", [0.26, 0.60, 0.75]),
    ("helix", [0.38, 0.70, 0.70]),
    ("cells", [0.32, 0.55, 0.60]),
    ("flight", [0.28, 0.75, 0.80]),
    ("hall", [0.48, 0.70, 0.55]),
    ("mercury", [0.14, 0.70, 0.90]),
    ("city", [0.60, 0.65, 0.55]),
    ("wormhole", [0.76, 0.70, 0.45]),
    ("temple", [0.90, 0.65, 0.30]),
    ("relic", [0.68, 0.55, 0.45]),
    ("bulb", [0.38, 0.60, 0.65]),
    ("shaft", [0.95, 0.60, 0.30]),
    ("gates", [0.84, 0.75, 0.40]),
    ("lattice", [0.58, 0.65, 0.50]),
    ("gyroid", [0.74, 0.60, 0.50]),
    ("blocks", [0.88, 0.75, 0.30]),
    ("knot", [0.44, 0.75, 0.60]),
    ("nebula", [0.20, 0.55, 0.85]),
    ("core", [0.96, 0.70, 0.25]),
    ("pyramids", [0.50, 0.80, 0.55]),
];
/// Where real music lies on these scales, from the calmest fiftieth of a library of 250 songs to the wildest: energy, brightness
/// and flow. It is spread over all of them, or half of the looks would never be seen.
const REAL: [(f32, f32); 3] = [(0.05, 0.90), (0.32, 0.62), (0.46, 0.84)];
/// One that suits the music by so much less than what is there does not take its place. After a minute and a half it may be
/// twice as much, or steady music would never see anything else.
const NEAR: f32 = 0.08;
/// As close together as this they suit the music equally, and the one unseen for longest is taken.
const EQUAL: f32 = 0.045;
const ENOUGH: f32 = 90.0;
/// Twelve songs were felt to be this much brighter than they were heard to be.
const BRIGHTER: f32 = 0.21;
/// On the whole screen the rooms go first among those that suit about equally.
const ROOMY: f32 = 0.05;
/// What was made for such songs comes more often, and nearly always when one begins.
const AKIN: f32 = 0.065;
const AT_FIRST: f32 = 0.25;
/// What goes with the kind of music the artist makes comes more often as well, but only among what suits the song about equally.
const LIKED: f32 = 0.045;
/// And how much better for a fast song what was made for those.
const FAST: f32 = 0.12;
/// One that suits it by so much more takes its place before long. More than recency can ever weigh, or two would take turns.
const OUTGROWN: f32 = 0.18;
/// No look is further from the music than this.
const FAR: f32 = 0.3;
/// The least time one stays, in seconds; from when on it may go although nothing in the song asks for it; and how long it
/// may be wrong.
const STAY: f32 = 14.0;
const LONG: f32 = 48.0;
/// His drawings say more at once, so they take turns sooner.
const LONG_HIS: f32 = 30.0;
const WRONG: f32 = 2.5;
/// So long a new song is listened to before it gets its own.
const LISTEN: f32 = 3.5;
/// How long a change takes when everything sets in. Most of it is there within a tenth.
const SUDDEN: f32 = 0.42;
/// A beat that is known beforehand is shown so much earlier than it is due, in seconds: that is how long a picture takes to get
/// to the screen. One that does not come after all within the second time was none, and the next is only hinted at.
const LEAD: f32 = 0.022;
const MISSED: f32 = 0.14;

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
/// What the graphics chip gets to know, as `light.hlsl` has it.
pub type Sheet = [[f32; 4]; 22];
/// After the bass has dropped nothing calmer than what came then is shown for so long, in seconds, unless the music itself
/// falls back by so much.
const HOLD: f32 = 18.0;
const FALLS: f32 = 0.16;
/// Some move faster by nature than others and some hardly notice a beat. This evens it out: how fast each runs, and how far it
/// jumps with the beat.
fn temper(name: &str) -> (f32, f32) {
    match name {
        // One flies through these, and most flew too fast.
        "wormhole" => (0.42, 1.5),
        "temple" => (0.60, 1.0),
        "gasket" => (0.62, 0.7),
        "relic" | "shaft" => (0.85, 1.4),
        "hall" => (0.60, 1.4),
        "city" => (0.60, 1.3),
        "flight" => (0.90, 1.5),
        "tunnel" => (0.62, 1.0),
        "turbo" => (0.58, 1.1),
        "drift" => (0.60, 1.1),
        "purge" => (0.70, 0.9),
        "exhaust" => (0.72, 1.0),
        "leaves" | "puff" => (0.75, 0.9),
        "acid" => (0.75, 0.7),
        "joint" | "fire" => (0.85, 0.9),
        "beams" => (0.85, 1.0),
        // These hardly moved at all.
        "aurora" | "tide" | "motes" | "space" | "swamp" => (1.35, 1.4),
        "woods" | "garden" | "crowd" => (1.4, 1.5),
        "tree" => (1.9, 1.5),
        "mandala" => (1.6, 1.0),
        "lake" | "soap" | "orbit" => (1.2, 1.6),
        "nebula" | "cells" | "deco" => (1.4, 1.1),
        "planet" | "radar" | "ridges" | "cassette" => (1.5, 1.35),
        "facets" | "knot" => (1.3, 1.25),
        // Through these one flies too.
        "gates" => (0.48, 1.1),
        "gyroid" => (0.60, 1.3),
        "lattice" => (0.72, 1.3),
        "blocks" | "core" | "pyramids" => (0.88, 1.25),
        "julia" | "storm" => (1.0, 1.5),
        // And these let the beat go by.
        "slash" | "mercury" | "lamps" => (1.0, 1.7),
        "chrome" | "crystal" | "hive" | "neon" | "orbs" | "ripples" | "vinyl" | "flask" | "racer" | "road" | "peaks" | "clouds" | "billboard" => (1.0, 1.45),
        "eyes" | "jaws" | "scrawl" | "ruff" | "glitch" => (1.0, 0.6),
        "clocks" | "circuit" | "shrooms" => (1.0, 0.8),
        _ => (1.0, 1.0),
    }
}
pub fn pace(look: usize) -> f32 {
    LOOKS.get(look).map_or(1.0, |l| temper(l.0).0)
}
pub fn punch(look: usize) -> f32 {
    LOOKS.get(look).map_or(0.0, |l| temper(l.0).1)
}

/// The ways from one look to the next that `light.hlsl` knows: fading, melting, from the middle, slanting across, swirling, rushing
/// through, like mist, along a ripple, light first, drifting, along the arms of a spiral, and in waves. None has an edge.
#[cfg(any(test, feature = "shots"))]
pub const WAYS: usize = 12;
const GENTLE: [usize; 6] = [0, 1, 6, 8, 3, 11];
const LIVELY: [usize; 8] = [1, 2, 3, 4, 8, 9, 10, 11];
const WILD: [usize; 6] = [1, 4, 5, 7, 9, 10];
const AT_ONCE: [usize; 4] = [5, 7, 8, 10];
/// Into a room and out of it one goes forward.
const ROOMS: [usize; 4] = [5, 2, 7, 10];
/// How long one look passes into the next.
#[derive(Clone, Copy)]
enum Way {
    /// So that it is done on a beat: how many beats are left, and how many there were.
    Onto(f32, f32),
    /// Off from a hit, in so many seconds.
    Off(f32),
    /// Evenly, in so many seconds.
    Fade(f32),
}
pub struct Dj {
    pub energy: f32,
    pub warm: f32,
    pub flow: f32,
    lift: f32,
    pub bands: [f32; BANDS],
    pub bars: [f32; BARS],
    /// How fast the song is, from 0 for up to 130 beats a minute to 1 for 150.
    fast: f32,
    /// Runs with the music, runs evenly.
    pub run: f32,
    pub clock: f32,
    /// The clock the scenes go by, which somebody may have made faster or slower.
    time: f32,
    /// What somebody wants otherwise than usual.
    pub feel: crate::music::Feel,
    phase: f32,
    sure: f32,
    /// The last beat and the last drop, dying away.
    pub pulse: f32,
    drop: f32,
    /// The beat again, but nothing about it is sudden: this is for what moves.
    pub bump: f32,
    /// How hard the next beat will likely be, and how long ago one was shown that has not been heard yet.
    hope: f32,
    ahead: Option<f32>,
    /// How hard the four beats of a bar are, which tells where it begins.
    four: [f32; 4],
    /// How loud it has been for a moment, and how fast everything runs now.
    loud: f32,
    rate: f32,
    /// The fiercest the song has been, slowly forgotten.
    best: f32,
    /// What came with a drop dies away slowly; until `hold` nothing with less energy than `floor` may come, unless the music
    /// falls back from what it was `then`.
    surge: f32,
    floor: f32,
    hold: f32,
    then: f32,
    rings: [[f32; 4]; 4],
    ring: usize,
    /// How many have been heard and how many shown.
    beats: u32,
    shown: u32,
    parts: u32,
    drops: u32,
    /// Which set it chooses from, see `of`.
    pub set: usize,
    /// How well each goes with what the artist is known for, 0 to 1, see `genre.rs`. Mostly nothing is known.
    pub likes: crate::genre::Likes,
    /// It fills the whole screen.
    whole: bool,
    /// The graphics chip is too small for rooms.
    pub weak: bool,
    /// Which looks cannot be drawn at once yet. None of them is chosen: better another one in time than the best too late.
    pub late: [bool; LOOKS.len()],
    /// What goes, what comes, how far that is and how fast.
    pub from: usize,
    pub to: usize,
    pub mix: f32,
    way: Way,
    /// Which of the `WAYS` it takes, and a number of its own, 0 to 1.
    pub kind: usize,
    pub odd: f32,
    since: f32,
    /// When it came.
    came: f32,
    wrong: f32,
    /// So long a song counts as only just begun.
    until: f32,
    /// At the next beat, but not before this time.
    due: Option<f32>,
    /// When each was last there.
    last: [f32; LOOKS.len()],
    seed: u32,
}
impl Dj {
    pub fn new(seed: u32) -> Dj {
        let mut d = Dj {
            energy: 0.35, warm: 0.5, flow: 0.6, lift: 0.0, bands: [0.0; BANDS], bars: [0.0; BARS], fast: 0.0, run: 0.0, clock: 0.0, time: 0.0, feel: crate::music::Feel::USUAL, phase: 0.0, sure: 0.0, pulse: 0.0, drop: 0.0, bump: 0.0, hope: 0.0, ahead: None, four: [0.0; 4], shown: 0, loud: 0.3, rate: 0.6, best: 0.0, surge: 0.0, floor: 0.0, hold: 0.0, then: 0.0,
            rings: [[0.0, 0.0, 9.0, 0.0]; 4], ring: 0, beats: 0, parts: 0, drops: 0, set: 0, likes: crate::genre::NONE, whole: false, weak: false, late: [false; LOOKS.len()], from: 0, to: 0, mix: 1.0, way: Way::Fade(1.0), kind: 0, odd: 0.0, since: 0.0, came: 0.0, until: 0.0, wrong: 0.0, due: None, last: [-999.0; LOOKS.len()], seed: seed | 1,
        };
        d.to = d.pick(false);
        d.from = d.to;
        d
    }
    fn chance(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / (1 << 24) as f32
    }
    /// Where the music lies among the looks, a good deal brighter than it is: that is how it is liked here.
    fn place(&self) -> [f32; 3] {
        let is = [self.energy, self.warm, self.flow];
        std::array::from_fn(|k| ((is[k] - REAL[k].0) / (REAL[k].1 - REAL[k].0) + if k == 1 { BRIGHTER } else { 0.0 }).clamp(0.0, 1.0))
    }
    /// How well a look suits music that lies there; less is better. One that is brighter than the music is easier to like than
    /// one that is darker.
    fn fits(l: usize, is: [f32; 3]) -> f32 {
        let d: [f32; 3] = std::array::from_fn(|k| LOOKS[l].1[k] - is[k]);
        7.0 * d[0] * d[0] + if d[1] > 0.0 { 1.0 } else { 2.0 } * d[1] * d[1] + 1.4 * d[2] * d[2]
    }
    /// The song has moved on: something else would suit it far better by now than what is there.
    fn stale(&self) -> bool {
        let is = self.place();
        let now = Dj::fits(self.to, is);
        now > OUTGROWN && of(self.set, self.whole).any(|i| Dj::fits(i, is) + OUTGROWN < now)
    }
    /// All that could be chosen soon: what suits it now, then what a drop would bring, then the rooms of the whole screen.
    pub fn likely(&self) -> impl Iterator<Item = usize> + use<> {
        let is = self.place()[0];
        let most = if self.weak { DEEP } else { LOOKS.len() };
        let near = move |up: f32| move |i: &usize| *i < most && (-FAR - 0.05..=FAR + up).contains(&(LOOKS[*i].1[0] - is));
        std::iter::once(self.to).chain(of(self.set, self.whole).filter(near(0.05))).chain(of(self.set, self.whole).filter(near(0.34))).chain(of(self.set, true).filter(near(0.05)))
    }
    /// Whether one has the strength that a drop asks for, as long as it lasts.
    fn strong(&self, i: usize) -> bool {
        self.clock >= self.hold || LOOKS[i].1[0] + 0.001 >= self.floor
    }
    /// The look that fits best now, other than the one that is there. With a drop anything as strong is better than what
    /// has been there already.
    fn pick(&mut self, drops: bool) -> usize {
        let is = self.place();
        let mut all = [(f32::MAX, 0); LOOKS.len()];
        let (mut n, mut stays) = (0, f32::MAX);
        for i in of(self.set, self.whole).filter(|i| !self.weak || *i < DEEP) {
            let off = (LOOKS[i].1[0] - is[0]).abs();
            // How well it suits the music comes first, by far.
            let fits = Dj::fits(i, is);
            if i == self.to && self.clock > 0.0 {
                // A room has no place on the desktop.
                stays = if off > FAR || i >= DEEP && !self.whole { f32::MAX } else { fits };
                continue;
            }
            if off > FAR || !self.strong(i) || self.late[i] {
                continue;
            }
            let kin = if i == RAINBOW { FAST * self.fast } else { 0.0 } + if !akin(self.set, i) { 0.0 } else if self.clock < self.until { AT_FIRST } else { AKIN };
            let kin = kin.max(LIKED * self.likes[i]);
            all[n] = (fits - if i >= DEEP { ROOMY } else { 0.0 } - kin, i);
            n += 1;
        }
        // Among those that suit it about equally the one goes that was not there for longest, and of those that never were, any.
        // Rather the same for longer than one that suits it clearly less.
        let slack = if drops { 2.0 * NEAR } else { 0.0 } + NEAR * (1.0 + ((self.clock - self.came) / ENOUGH).clamp(0.0, 1.0));
        let near = (all[..n].iter().fold(f32::MAX, |b, x| b.min(x.0)) + EQUAL).min(stays + slack);
        let mut best = (f32::MAX, self.to);
        for (_, i) in all[..n].iter().filter(|x| x.0 <= near) {
            let when = self.last[*i] + self.chance();
            if when < best.0 {
                best = (when, *i);
            }
        }
        best.1
    }
    /// Shows a beat: everything jumps, and a ring sets out.
    fn strike(&mut self, kick: f32, full: f32) {
        self.shown = self.shown.wrapping_add(1);
        self.pulse = self.pulse.max(kick);
        if kick > 0.3 && self.rings[(self.ring + 3) % 4][2] > 0.22 {
            // On the desktop they come from the edges, on the whole screen from its middle.
            let (a, b) = (self.chance(), self.chance());
            let at = if full > 0.5 { [0.0, 0.0] } else if a < 0.5 { [(b * 2.0 - 1.0) * 1.7, 1.05] } else { [if a < 0.75 { -1.8 } else { 1.8 }, b * 1.6 - 0.6] };
            self.rings[self.ring] = [at[0], at[1], 0.0, kick * lerp(0.6, 1.1, self.energy)];
            self.ring = (self.ring + 1) % 4;
        }
    }
    /// How many beats after the next one a bar begins, if that can be told at all.
    fn bar(&self) -> Option<u32> {
        let (at, most) = self.four.iter().copied().enumerate().fold((0, 0.0), |b, x| if x.1 > b.1 { x } else { b });
        let rest = (self.four.iter().sum::<f32>() - most) / 3.0;
        (most > 0.3 && most > 1.12 * rest).then(|| (at as u32 + 4 - self.shown % 4) % 4)
    }
    fn change(&mut self, way: Way, drops: bool) {
        let next = self.pick(drops);
        (self.due, self.wrong) = (None, 0.0);
        if next == self.to {
            self.since = 0.0;
        } else {
            self.last[self.to] = self.clock;
            self.came = self.clock;
            // Never the same way twice running.
            let ways: &[usize] = match way {
                Way::Fade(_) => &GENTLE,
                Way::Off(t) if t < SUDDEN + 0.01 => &AT_ONCE,
                _ if self.energy < 0.32 => &GENTLE,
                _ if self.whole && self.to.max(next) >= DEEP => &ROOMS,
                _ if self.energy < 0.6 => &LIVELY,
                _ => &WILD,
            };
            let n = (self.chance() * ways.len() as f32) as usize % ways.len();
            self.kind = if ways[n] == self.kind { ways[(n + 1) % ways.len()] } else { ways[n] };
            self.odd = self.chance();
            (self.from, self.to, self.mix, self.way, self.since) = (self.to, next, 0.0, way, 0.0);
        }
    }
    /// How much of what comes is seen by now. Onto a beat it gathers speed, off a hit it loses it.
    pub fn shown(&self) -> f32 {
        let m = self.mix;
        match self.way {
            Way::Onto(..) => m.powf(lerp(1.5, 1.9, self.energy)),
            Way::Off(_) => 1.0 - (1.0 - m).powi(3),
            Way::Fade(_) => m * m * (3.0 - 2.0 * m),
        }
    }
    /// Another song has begun, which gets its looks from this set.
    pub fn anew(&mut self, set: usize) {
        self.due = Some(self.clock + LISTEN);
        // What the last song was like counts no more.
        (self.best, self.hold) = (0.0, 0.0);
        if std::mem::replace(&mut self.set, set) != set {
            self.until = self.clock + LISTEN + 3.0;
            self.change(Way::Fade(1.2), false);
            // What was chosen before anything was heard may go soon.
            self.due = Some(self.clock + LISTEN);
        }
    }
    /// The light comes on: one wave runs in from the edges.
    pub fn enter(&mut self) {
        self.drop = self.drop.max(0.8);
    }
    /// Returns whether there was a beat. `full`: the light fills the screen, 0 to 1.
    pub fn step(&mut self, h: &Heard, dt: f32, full: f32) -> bool {
        let to = |v: &mut f32, now: f32, slow: f32| *v += (now - *v) * (1.0 - (-dt / slow).exp());
        self.clock += dt;
        self.time += dt * self.feel.speed;
        self.since += dt;
        to(&mut self.energy, h.energy, 0.8);
        to(&mut self.warm, h.warm, 1.5);
        to(&mut self.flow, h.flow, 1.5);
        to(&mut self.lift, h.lift, 0.5);
        to(&mut self.sure, h.sure, 0.5);
        let e = self.energy;
        // Between two times it is listened to there are one or two of these: quickly up, gently down.
        let (up, down) = (lerp(0.060, 0.016, e), lerp(0.34, 0.105, e));
        for (v, now) in self.bands.iter_mut().zip(h.bands).chain(self.bars.iter_mut().zip(h.bars)) {
            let slow = if now > *v { up } else { down };
            *v += (now - *v) * (1.0 - (-dt / slow).exp());
        }
        // The beat goes on evenly and is only led to where it is heard.
        let was = self.phase;
        self.phase = (self.phase + dt / h.every.max(0.2)).fract();
        let fast = if h.sure > 0.5 { ((60.0 / h.every.max(0.2) - 130.0) / 20.0).clamp(0.0, 1.0) } else { 0.0 };
        self.fast += (fast - self.fast) * (dt / 3.0).min(1.0);
        let miss = (h.phase - self.phase + 1.5).fract() - 0.5;
        self.phase = (self.phase + miss * (1.0 - (-dt / 0.15).exp())).rem_euclid(1.0);
        let ahead = (self.phase - was + 1.5).fract() - 0.5;
        self.pulse *= (-dt / lerp(0.42, 0.15, e)).exp();
        self.drop *= (-dt / 0.55).exp();
        self.surge *= (-dt / 7.0).exp();
        self.best = (self.best - dt / 150.0).max(h.energy);
        // The music has fallen back: it is over sooner.
        if self.clock < self.hold && h.energy < self.then - FALLS && self.since > 3.0 {
            self.hold = self.clock;
        }
        let heard = std::mem::replace(&mut self.beats, h.beats) != h.beats;
        let before = self.shown;
        self.ahead = self.ahead.map(|t| t + dt);
        if heard {
            self.hope = lerp(self.hope, h.kick, 0.6);
            match self.ahead.take() {
                // It is there already, and only grows to what it really is.
                Some(t) => self.pulse = self.pulse.max(h.kick * (-t / lerp(0.42, 0.15, e)).exp()),
                None => self.strike(h.kick, full),
            }
            let now = &mut self.four[(self.shown.wrapping_sub(1) % 4) as usize];
            *now = lerp(*now, h.kick + 0.5 * h.bands[0], 0.25);
        } else if self.ahead.is_some_and(|t| t > MISSED) {
            (self.ahead, self.hope) = (None, self.hope * 0.4);
        } else {
            // The next is due, and it can be told how hard it will be.
            let lead = LEAD / h.every.max(0.2);
            if self.ahead.is_none() && self.sure > 0.55 && self.hope > 0.25 && was < 1.0 - lead && was > 0.5 && !(0.5..1.0 - lead).contains(&self.phase) {
                self.strike(self.hope * 0.92, full);
                self.ahead = Some(0.0);
            }
        }
        let beat = self.shown != before;
        self.rings.iter_mut().for_each(|r| r[2] += dt * lerp(0.55, 1.05, e));
        // The music itself pushes it on, so that it never merely runs along beside it.
        // Slow where the song is quiet, fast where it is not, and a push with each beat. But never a jerk: what one flies through
        // would stumble.
        to(&mut self.loud, self.bands.iter().sum::<f32>() / BANDS as f32, 0.3);
        self.bump = if self.pulse > self.bump { self.bump + (self.pulse - self.bump) * (1.0 - (-dt / 0.035).exp()) } else { self.pulse };
        let now = lerp(0.36, 1.45, e) * (1.0 + 0.35 * self.lift + 0.35 * self.surge) * (0.55 + 0.75 * self.loud + 1.0 * self.bump * lerp(0.4, 1.0, e));
        to(&mut self.rate, now.max(0.12), if self.to >= DEEP { 0.16 } else { 0.07 });
        self.run += dt * self.feel.speed * self.rate * lerp(pace(self.from), pace(self.to), self.mix);

        if self.mix < 1.0 {
            self.mix = match &mut self.way {
                Way::Onto(left, all) => {
                    // The beat may be moved while it is under way, but there is no standing still.
                    *left -= ahead.max(0.25 * dt / h.every.max(0.2));
                    if *left < 0.01 { 1.0 } else { self.mix.max(1.0 - *left / *all) }
                }
                Way::Off(time) | Way::Fade(time) => (self.mix + dt / *time).min(1.0),
            };
        }
        if std::mem::replace(&mut self.whole, full > 0.5) != self.whole {
            if self.whole {
                self.due = self.due.or(Some(self.clock + 1.0));
            } else if self.to >= DEEP {
                self.change(Way::Fade(0.3), false);
            }
        }
        let new = std::mem::replace(&mut self.parts, h.parts) != h.parts;
        if std::mem::replace(&mut self.drops, h.drops) != h.drops {
            (self.drop, self.surge) = (1.0, 1.0);
            // It has only just begun to be fierce, so what comes is chosen for where it is going: more than now, and about as much
            // as the song has had already. Calmer than what is there it never gets.
            let goal = (e + 0.14).max(h.energy).max(self.best - 0.04).min(e + 0.32);
            let is = std::mem::replace(&mut self.energy, goal);
            let there = LOOKS[self.to].1[0];
            (self.floor, self.hold, self.then) = (there, self.clock + HOLD, h.energy);
            // What has only just come stays, unless it is far too tame for this.
            if self.since > 6.0 || self.mix >= 1.0 && there + 0.12 < self.place()[0] {
                self.change(Way::Off(SUDDEN), true);
                self.floor = LOOKS[self.to].1[0].min(self.place()[0]).max(there);
            } else if there + 0.12 < self.place()[0] {
                self.due = Some(self.clock);
            }
            self.energy = is;
            return beat;
        }
        // Far off, it goes at once; outgrown, after twice as long.
        self.wrong = if self.clock < self.hold && LOOKS[self.to].1[0] > self.place()[0] {
            0.0
        } else if (LOOKS[self.to].1[0] - self.place()[0]).abs() > FAR {
            self.wrong + dt
        } else if self.stale() {
            self.wrong + dt * 0.5
        } else {
            0.0
        };
        let stay = self.feel.stay;
        if self.due.is_none() && (new && self.since > STAY * stay || self.since > if self.set > 0 { LONG_HIS } else { LONG } * stay || self.wrong > WRONG) {
            self.due = Some(self.clock);
        }
        if let Some(late) = self.due.map(|d| self.clock - d).filter(|l| *l >= 0.0 && self.mix >= 1.0) {
            if self.sure >= 0.4 {
                // Done on the next beat that leaves it enough time; the calmer the song, the more it takes.
                let (every, least) = (h.every.max(0.2), lerp(1.45, 0.5, e) * self.feel.blend);
                let left = 1.0 - self.phase;
                let mut left = left + (least / every - left).max(0.0).ceil();
                // Best of all where a bar begins, if one can tell and it is not far.
                if let Some(bar) = self.bar() {
                    let more = (bar as f32 + 4.0 - (left - 1.0 + self.phase).round().rem_euclid(4.0)).rem_euclid(4.0);
                    left += if more * every < 1.3 && late < 0.1 { more } else { 0.0 };
                }
                self.change(Way::Onto(left, left), false);
            } else if beat && h.kick > 0.4 {
                self.change(Way::Off(lerp(1.0, 0.42, e) * self.feel.blend), false);
            } else if late > 1.5 {
                self.change(Way::Fade(lerp(2.0, 0.8, e) * self.feel.blend), false);
            }
        }
        beat
    }
    /// All of it for the graphics chip. `strong`: how far the light has come on.
    pub fn sheet(&self, (w, h): (f32, f32), full: f32, strong: f32) -> Sheet {
        let b = &self.bands;
        let mut s = [[0.0; 4]; 22];
        s[0] = [w, h, w / h, full];
        s[1] = [self.run, self.time, self.phase, self.sure];
        s[2] = [(self.energy + 0.18 * self.surge).min(1.0), self.warm, self.flow, self.lift];
        // Harder or softer than usual, but the quiet stays quiet and the loudest is still the loudest.
        let push = |v: f32| if self.feel.power <= 1.0 { v * self.feel.power } else { 1.0 - (1.0 - v.min(1.0)).powf(self.feel.power) };
        s[3] = [push(self.pulse), push(self.drop), strong, (self.shown % 4096) as f32];
        s[4] = [push(b[0]), push(b[1]), push(b[2]), push(b[3])];
        s[5][0] = push(b[4]);
        for (i, v) in self.bars.iter().enumerate() {
            s[6 + i / 4][i % 4] = *v;
        }
        s[12..16].copy_from_slice(&self.rings);
        // How far this one jumps with the beat is laid in with its colours.
        s[21] = [0.0, self.surge, push(self.bump), push(self.loud)];
        s
    }
}
/// Lays the colours into it.
pub fn wear(s: &mut Sheet, tones: &[Color; 5]) {
    for (to, c) in s[16..21].iter_mut().zip(tones) {
        *to = [c.r, c.g, c.b, 0.0];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Lets it play for a while and writes down when what was shown.
    fn show(seconds: f32, h: impl Fn(f32) -> Heard) -> Vec<(f32, usize)> {
        play(0, seconds, h)
    }
    fn play(set: usize, seconds: f32, h: impl Fn(f32) -> Heard) -> Vec<(f32, usize)> {
        let (mut d, mut all) = (Dj::new(3), vec![]);
        // A new song by itself brings a new look, so one is only announced where that is wanted.
        if set > 0 {
            d.anew(set);
        }
        all.push((0.0, d.to));
        for i in 0..(seconds * 75.0) as usize {
            let t = i as f32 / 75.0;
            d.step(&h(t), 1.0 / 75.0, 0.0);
            if all.last().unwrap().1 != d.to {
                all.push((t, d.to));
            }
        }
        all
    }
    fn mood(t: f32, energy: f32, warm: f32, flow: f32) -> Heard {
        Heard { energy, warm, flow, sure: 0.9, every: 0.5, phase: (t / 0.5).fract(), beats: (t / 0.5) as u32, kick: 0.7, ..Heard::REST }
    }
    #[test]
    fn calm_songs_never_get_a_fierce_look_nor_the_other_way() {
        for (energy, from, to) in [(0.1, 0.0, 0.41), (0.25, 0.0, 0.56), (0.8, 0.49, 1.0), (0.95, 0.64, 1.0)] {
            let all = show(600.0, |t| mood(t, energy, 0.5, 0.5));
            for (t, l) in all.iter().filter(|x| x.0 > 8.0) {
                assert!((from..=to).contains(&LOOKS[*l].1[0]), "{} at {t} for {energy}", LOOKS[*l].0);
            }
        }
    }
    /// Music that lies just there.
    fn at(t: f32, is: [f32; 3]) -> Heard {
        let v: [f32; 3] = std::array::from_fn(|k| REAL[k].0 + (is[k] - if k == 1 { BRIGHTER } else { 0.0 }) * (REAL[k].1 - REAL[k].0));
        mood(t, v[0], v[1], v[2])
    }
    /// Whatever is shown suits the music about as well as the best there is, however often that may be the same.
    #[test]
    fn what_is_shown_always_suits_the_music() {
        for set in 0..SETS {
            let own: Vec<usize> = of(set, false).collect();
            for i in 0..75 {
                let is = [(i % 5) as f32 / 4.0, (i / 5 % 5) as f32 / 4.0, (i / 25) as f32 / 2.0];
                let best = own.iter().copied().filter(|l| (LOOKS[*l].1[0] - is[0]).abs() <= FAR).map(|l| Dj::fits(l, is)).fold(f32::MAX, f32::min);
                let all = play(set, 240.0, |t| at(t, is));
                assert!(all.iter().all(|x| own.contains(&x.1)), "{set} {is:?}");
                for (t, l) in all.iter().filter(|x| x.0 > 8.0) {
                    assert!(Dj::fits(*l, is) <= best + 2.0 * NEAR + 0.02 + if set > 0 { AKIN } else { 0.0 }, "{set} {is:?} at {t}: {} {:.2}, best {best:.2}", LOOKS[*l].0, Dj::fits(*l, is));
                }
            }
        }
    }
    /// As GOOP and "i can see clearly" were heard: one grows fiercer, one softer, and what is there goes along.
    #[test]
    fn it_moves_on_when_the_song_does() {
        for set in 0..SETS {
            for (from, to) in [(0.57, 0.77), (0.58, 0.33)] {
                let all = play(set, 60.0, |t| mood(t, if t < 25.0 { from } else { to }, 0.4, 0.6));
                let then = all.iter().rfind(|x| x.0 <= 36.0).unwrap().1;
                let goal = (to - REAL[0].0) / (REAL[0].1 - REAL[0].0);
                assert!((LOOKS[then].1[0] - goal).abs() < 0.17, "{set} {from} to {to}: {} after 11 s", LOOKS[then].0);
                // But it does not flutter.
                assert!(all.iter().filter(|x| x.0 > 25.0).count() <= 3, "{all:?}");
            }
        }
    }
    /// Three of his songs as they were heard through the speakers: energy, brightness, flow and drops, every two seconds.
    #[test]
    fn three_songs_he_was_tried_with() {
        const SOFT: &[(f32, f32, f32, u32)] = &[(0.38, 0.51, 0.62, 0), (0.40, 0.51, 0.67, 0), (0.42, 0.48, 0.68, 0), (0.40, 0.45, 0.67, 0), (0.38, 0.43, 0.68, 0), (0.32, 0.42, 0.71, 0), (0.40, 0.44, 0.72, 0), (0.46, 0.46, 0.71, 0), (0.53, 0.46, 0.71, 0), (0.54, 0.44, 0.71, 0), (0.51, 0.44, 0.72, 0), (0.50, 0.44, 0.69, 0), (0.47, 0.44, 0.67, 0), (0.48, 0.44, 0.66, 0), (0.48, 0.43, 0.68, 0), (0.50, 0.43, 0.67, 0), (0.43, 0.42, 0.65, 0), (0.43, 0.43, 0.65, 0), (0.41, 0.44, 0.65, 0), (0.41, 0.46, 0.69, 0), (0.44, 0.47, 0.73, 0), (0.49, 0.48, 0.74, 0), (0.44, 0.50, 0.74, 0), (0.48, 0.53, 0.71, 0)];
        const WILD: &[(f32, f32, f32, u32)] = &[(0.51, 0.48, 0.62, 0), (0.59, 0.45, 0.64, 0), (0.58, 0.43, 0.63, 0), (0.57, 0.42, 0.64, 0), (0.52, 0.41, 0.63, 0), (0.53, 0.41, 0.64, 0), (0.45, 0.41, 0.66, 0), (0.47, 0.41, 0.66, 1), (0.56, 0.41, 0.61, 1), (0.48, 0.40, 0.63, 1), (0.50, 0.40, 0.64, 1), (0.48, 0.39, 0.65, 1), (0.51, 0.39, 0.68, 1), (0.68, 0.38, 0.65, 2), (0.76, 0.36, 0.62, 2), (0.78, 0.35, 0.59, 2), (0.78, 0.34, 0.59, 2), (0.79, 0.33, 0.57, 2), (0.78, 0.32, 0.56, 2), (0.75, 0.32, 0.57, 2), (0.75, 0.31, 0.56, 2), (0.76, 0.30, 0.57, 2), (0.75, 0.30, 0.55, 2), (0.73, 0.29, 0.56, 2)];
        const BETWEEN: &[(f32, f32, f32, u32)] = &[(0.52, 0.48, 0.61, 0), (0.52, 0.48, 0.65, 0), (0.53, 0.47, 0.65, 0), (0.47, 0.46, 0.66, 0), (0.45, 0.46, 0.66, 1), (0.58, 0.47, 0.67, 1), (0.62, 0.48, 0.70, 1), (0.59, 0.48, 0.70, 1), (0.54, 0.47, 0.70, 1), (0.50, 0.48, 0.69, 1), (0.49, 0.47, 0.66, 1), (0.48, 0.47, 0.66, 1), (0.42, 0.47, 0.67, 1), (0.40, 0.45, 0.69, 1), (0.36, 0.45, 0.70, 1), (0.36, 0.46, 0.68, 1), (0.41, 0.48, 0.69, 1), (0.37, 0.49, 0.67, 1), (0.35, 0.48, 0.65, 1), (0.32, 0.48, 0.65, 1), (0.29, 0.46, 0.64, 1), (0.29, 0.47, 0.64, 1), (0.28, 0.49, 0.64, 1), (0.31, 0.49, 0.62, 1)];
        let run = |song: &[(f32, f32, f32, u32)], seed: u32| {
            let (mut d, mut all) = (Dj::new(seed), vec![]);
            d.anew(1);
            for i in 0..song.len() * 150 {
                let (t, h) = (i as f32 / 75.0, song[i / 150]);
                d.step(&Heard { drops: h.3, ..mood(t, h.0, h.1, h.2) }, 1.0 / 75.0, 0.0);
                all.push((t, LOOKS[d.to]));
            }
            all
        };
        for seed in 0..40 {
            for (t, (name, at)) in run(SOFT, seed).into_iter().filter(|x| x.0 > 8.0) {
                assert!(at[0] <= 0.52 && name != "web", "soft, {t:.0} s, seed {seed}: {name}");
            }
            let (_, (name, at)) = *run(WILD, seed).last().unwrap();
            assert!(at[0] >= 0.72, "wild: {name}");
            let (_, (name, at)) = *run(BETWEEN, seed).last().unwrap();
            assert!(at[0] <= 0.46, "in between, at its soft end: {name}");
        }
    }
    #[test]
    fn every_look_comes_for_the_music_it_was_made_for() {
        for (set, l) in (0..SETS).flat_map(|s| of(s, false).filter(move |l| s == 0 || akin(s, *l)).map(move |l| (s, l))) {
            let all = play(set, 480.0, |t| at(t, LOOKS[l].1));
            assert!(all.iter().any(|x| x.1 == l), "{} never came in {set}: {:?}", LOOKS[l].0, all.iter().map(|x| LOOKS[x.1].0).collect::<Vec<_>>());
        }
    }
    /// Songs with drawings of their own see those more often, but everything else that suits them as well.
    #[test]
    fn its_own_come_more_often_but_not_alone() {
        for set in 1..SETS {
            let (mut own, mut all, mut usual) = (0.0, 0.0, 0.0);
            for i in 0..27 {
                let is = [0.2 + 0.3 * (i % 3) as f32, 0.45 + 0.2 * (i / 3 % 3) as f32, 0.3 + 0.2 * (i / 9) as f32];
                let time = |set: usize, own: &dyn Fn(usize) -> bool| {
                    let l = play(set, 600.0, |t| Heard { parts: (t / 25.0) as u32, ..at(t, is) });
                    (0..l.len()).filter(|k| own(l[*k].1)).map(|k| l.get(k + 1).map_or(600.0, |n| n.0) - l[k].0).sum::<f32>()
                };
                own += time(set, &|l| akin(set, l));
                usual += time(0, &|l| (RACE..ALBUM).contains(&l));
                all += 600.0;
            }
            println!("SHARE {set}: {:.2}, for everybody {:.2}", own / all, usual / all);
            assert!((0.45..0.8).contains(&(own / all)), "{set}: {:.2}", own / all);
        }
    }
    /// What goes with the artist comes more often, never alone, and never to music it does not suit.
    #[test]
    fn the_kind_of_music_only_tips_the_scales() {
        // How long each look is there in nine hours of all sorts of music.
        let time = |likes: crate::genre::Likes| {
            let mut all = [0.0; LOOKS.len()];
            for i in 0..27 {
                let is = [0.2 + 0.3 * (i % 3) as f32, 0.45 + 0.2 * (i / 3 % 3) as f32, 0.3 + 0.2 * (i / 9) as f32];
                let best = of(0, false).filter(|l| (LOOKS[*l].1[0] - is[0]).abs() <= FAR).map(|l| Dj::fits(l, is)).fold(f32::MAX, f32::min);
                let (mut d, mut was) = (Dj::new(3 + i), usize::MAX);
                d.likes = likes;
                for k in 0..50 * 600 {
                    let t = k as f32 / 50.0;
                    d.step(&Heard { parts: (t / 25.0) as u32, ..at(t, is) }, 0.02, 0.0);
                    all[d.to] += 1.0 / (27.0 * 50.0 * 600.0);
                    if t > 8.0 && std::mem::replace(&mut was, d.to) != d.to {
                        assert!(Dj::fits(d.to, is) <= best + 2.0 * NEAR + 0.02 + LIKED, "{is:?}: {}", LOOKS[d.to].0);
                    }
                }
            }
            all
        };
        let unknown = time(crate::genre::NONE);
        std::thread::scope(|s| {
            for (name, goes) in crate::genre::all_kinds() {
                s.spawn(move || {
                    let share = |all: [f32; LOOKS.len()]| all.iter().zip(goes).map(|(t, g)| t * g).sum::<f32>();
                    let (before, after) = (share(unknown), share(time(goes)));
                    println!("KIND {name}: {after:.2}, unknown {before:.2}");
                    assert!(after > 1.15 * before && after < 0.85, "{name}: {after:.2} and {before:.2}");
                });
            }
        });
    }
    /// The faster the song, the more often it is on the road of all colours.
    #[test]
    fn fast_songs_take_the_rainbow_road() {
        let time = |every: f32| -> f32 { (0..12).map(|i| {
            let is = [0.62 + 0.03 * (i % 6) as f32, 0.6 + 0.2 * (i / 6) as f32, 0.45];
            let l = play(0, 600.0, |t| Heard { parts: (t / 25.0) as u32, every, phase: (t / every).fract(), beats: (t / every) as u32, ..at(t, is) });
            (0..l.len()).filter(|k| l[*k].1 == RAINBOW).map(|k| l.get(k + 1).map_or(600.0, |n| n.0) - l[k].0).sum::<f32>()
        }).sum::<f32>() / 7200.0 };
        let (slow, fast) = (time(0.55), time(0.38));
        println!("RAINBOW slow {slow:.3}, fast {fast:.3}");
        assert!(LOOKS[RAINBOW].0 == "rainbow" && fast > 1.3 * slow && fast < 0.35, "{slow} {fast}");
    }
    /// The rooms come on the whole screen, each to its music, and go when it ends.
    #[test]
    fn rooms_are_only_for_the_whole_screen() {
        for l in DEEP..LOOKS.len() {
            let (mut d, mut there) = (Dj::new(l as u32), false);
            for i in 0..75 * 160 {
                let t = i as f32 / 75.0;
                d.step(&at(t, LOOKS[l].1), 1.0 / 75.0, (t > 10.0 && t < 150.0) as u8 as f32);
                there |= d.to == l;
                assert!(d.to < DEEP || (10.0..150.1).contains(&t), "{} at {t}", LOOKS[d.to].0);
            }
            assert!(there, "{} never came", LOOKS[l].0);
        }
    }
    #[test]
    fn after_him_everything_is_as_it_was() {
        let mut d = Dj::new(4);
        d.anew(1);
        assert!((HIS..RACE).contains(&d.to), "it begins with one of his");
        for i in 0..300 {
            d.step(&mood(i as f32 / 75.0, 0.4, 0.5, 0.5), 1.0 / 75.0, 0.0);
        }
        d.anew(0);
        assert!(of(0, false).any(|l| l == d.to) && akin(1, d.from) && d.mix == 0.0);
    }
    #[test]
    fn it_changes_with_the_song_and_on_the_beat() {
        // What it opens with may be given up soon. Then: a new part after 20 seconds, and one after 24, which is too soon.
        let show = |long: f32, h: fn(f32) -> Heard| show(long, h).into_iter().filter(|x| x.0 > 8.0).collect::<Vec<_>>();
        let all = show(40.0, |t| Heard { parts: (t > 20.1) as u32 + (t > 24.0) as u32, ..at(t, [0.52, 0.5, 0.35]) });
        assert_eq!(all.len(), 1, "{all:?}");
        assert!((all[0].0 - 20.1).abs() < 0.06, "it sets out at once: {}", all[0].0);
        let all = show(30.0, |t| Heard { drops: (t > 20.1) as u32, ..at(t, [0.52, 0.5, 0.35]) });
        assert!((all[0].0 - 20.1).abs() < 0.05, "a drop does not wait: {}", all[0].0);
    }
    /// Of those that suit a song about equally each has its turn before one comes again.
    #[test]
    fn the_longest_unseen_goes_first() {
        let is = [0.55, 0.6, 0.3];
        let all = play(0, 900.0, |t| Heard { parts: (t / 20.0) as u32, ..at(t, is) });
        let all: Vec<usize> = all.into_iter().filter(|x| x.0 > 8.0).map(|x| x.1).collect();
        let kinds = all.iter().collect::<std::collections::HashSet<_>>().len();
        assert!(kinds >= 4, "{kinds}");
        for (i, l) in all.iter().enumerate() {
            let again = all[i + 1..].iter().position(|x| x == l).unwrap_or(usize::MAX);
            assert!(again >= kinds - 2, "{} came again after {again} of {kinds}", LOOKS[*l].0);
        }
    }
    /// Whatever the song asks for and whenever: what is new is there on a beat, and hardly anything of it is seen long before.
    #[test]
    fn a_change_is_done_on_the_beat() {
        for (energy, every) in [(0.1, 0.8), (0.3, 0.62), (0.5, 0.5), (0.7, 0.43), (0.95, 0.33)] {
            let (mut d, mut was, mut n, mut half) = (Dj::new(6), 1.0, 0, 0.0);
            for i in 0..75 * 360 {
                let t = i as f32 / 75.0;
                d.step(&Heard { every, phase: (t / every).fract(), beats: (t / every) as u32, parts: ((t + 3.1) / 16.7) as u32, ..mood(t, energy, 0.5, 0.5) }, 1.0 / 75.0, 0.0);
                if d.shown() < 0.5 {
                    half = t;
                }
                if d.mix >= 1.0 && was < 1.0 && t > 5.0 {
                    let off = ((t / every + 0.5).fract() - 0.5) * every;
                    assert!(off.abs() < 0.03, "{energy}: done at {t:.2}, {off:.3} s off the beat");
                    assert!(t - half < lerp(1.1, 0.4, energy), "{energy}: half of it was there {:.2} s before", t - half);
                    n += 1;
                }
                was = d.mix;
            }
            assert!(n >= 5, "{energy}: {n}");
        }
    }
    /// Where the beat is lost, it goes off with a hit and is quick.
    #[test]
    fn without_a_beat_it_goes_with_a_hit() {
        let hits = [0.3f32, 0.9, 1.7, 2.0, 2.9, 3.3];
        let all = play(0, 60.0, |t| Heard { sure: 0.1, parts: (t > 20.0) as u32, beats: (t / 4.0) as u32 * 6 + hits.iter().filter(|h| **h <= t % 4.0).count() as u32, ..mood(t, 0.8, 0.5, 0.5) });
        let t = all.iter().find(|x| x.0 >= 20.0).unwrap().0;
        assert!((t - 20.3).abs() < 0.03, "{t}");
    }
    /// Whenever the bass drops, and however the ear judges the song just then: what comes is never tamer than what was there, and
    /// it stays strong for a good while.
    #[test]
    fn a_drop_never_leads_to_something_calmer() {
        let (mut stronger, mut all) = (0, 0);
        for seed in 0..60u32 {
            for (before, after) in [(0.30, 0.45), (0.45, 0.62), (0.55, 0.60), (0.70, 0.80), (0.62, 0.50), (0.85, 0.85)] {
                for when in [14.0, 21.5, 33.0] {
                    let (mut d, set) = (Dj::new(seed * 77 + 5), seed as usize % SETS);
                    d.anew(set);
                    let mut was = 0;
                    for i in 0..(75.0 * (when + HOLD - 1.0)) as usize {
                        let t = i as f32 / 75.0;
                        // The song had its great moment before, and a quiet part right before the drop.
                        let energy = if t < 6.0 { after } else if t < when { before } else { before + (after - before) * ((t - when) / 5.0).min(1.0) };
                        let whole = (seed % 2) as f32;
                        if t < when {
                            was = d.to;
                        }
                        d.step(&Heard { parts: (t / 9.5) as u32, drops: (t >= when) as u32, ..mood(t, energy, 0.4 + 0.02 * (seed % 10) as f32, 0.6) }, 1.0 / 75.0, whole);
                        if t > when {
                            assert!(LOOKS[d.to].1[0] + 0.001 >= LOOKS[was].1[0], "{before} to {after} in {set} after {:.1} s: {} was followed by {}", t - when, LOOKS[was].0, LOOKS[d.to].0);
                        }
                        if t > when + 1.0 && t < when + 1.0 + 1.0 / 75.0 {
                            all += 1;
                            stronger += (LOOKS[d.to].1[0] > LOOKS[was].1[0] + 0.03) as u32;
                        }
                    }
                }
            }
        }
        println!("DROPS {stronger} of {all} got a stronger one at once");
        assert!(stronger * 10 > all * 6, "{stronger} of {all}");
    }
    /// What moves with the music does so without a jerk, and a quiet passage is much slower than a loud one.
    #[test]
    fn it_runs_smoothly_and_at_very_different_speeds() {
        let speed = |look: usize, energy: f32, loud: f32| {
            let (mut d, mut was, mut most, mut from) = (Dj::new(1), 0.0, 0.0f32, 0.0);
            (d.from, d.to) = (look, look);
            for i in 0..750 {
                let t = i as f32 / 75.0;
                let on = d.run;
                d.step(&Heard { bands: [loud * (1.0 - 0.7 * (t / 0.5).fract()); BANDS], lift: loud * 1.4 - 0.8, ..mood(t, energy, 0.5, 0.5) }, 1.0 / 75.0, 1.0);
                (d.from, d.to, d.mix, d.due) = (look, look, 1.0, None);
                let v = (d.run - on) * 75.0;
                if i > 300 {
                    most = most.max((v - was).abs() / v);
                }
                if i == 300 {
                    from = d.run;
                }
                was = v;
            }
            ((d.run - from) / 6.0, most)
        };
        for look in [0, DEEP] {
            let ((slow, a), (fast, b)) = (speed(look, 0.1, 0.25), speed(look, 0.9, 0.9));
            println!("SPEED {look}: {slow:.2} to {fast:.2}, at most {:.0} and {:.0} percent from one picture to the next", a * 100.0, b * 100.0);
            assert!(fast > 5.0 * slow && a < 0.16 && b < 0.16, "{look}: {slow} {fast} {a} {b}");
        }
    }
    #[test]
    fn a_song_that_turns_wild_gets_another_look_soon() {
        let all = show(40.0, |t| mood(t, if t < 20.0 { 0.15 } else { 0.9 }, 0.5, 0.5));
        let (t, l) = *all.iter().find(|x| x.0 > 20.0).unwrap();
        assert!(t < 26.0 && LOOKS[l].1[0] >= 0.55, "{t} {}", LOOKS[l].0);
    }
    #[test]
    fn what_the_chip_gets_stays_within_bounds() {
        let mut d = Dj::new(9);
        for i in 0..20000 {
            let t = i as f32 / 75.0;
            d.step(&Heard { bands: [1.0; BANDS], bars: [1.0; BARS], drops: (t / 20.0) as u32, ..mood(t, 0.9, 0.5, 0.5) }, 1.0 / 75.0, (i / 5000 % 2) as f32);
            let s = d.sheet((960.0, 540.0), 0.0, 1.0);
            assert!(s.iter().flatten().all(|v| v.is_finite()) && s[4..12].iter().flatten().all(|v| (0.0..=1.0).contains(v)));
            assert!((0.0..=1.0).contains(&s[1][2]) && (0.0..=1.0).contains(&s[3][0]) && (0.0..=1.0).contains(&s[3][1]));
        }
    }
}
