//! Decides what is seen to the music. `ear.rs` says how it feels, where the beat lies, and when a new part begins; this picks
//! the look that fits, changes it where the song changes, and drives the light with the beat.
//!
//! Every look has its place among the moods. The nearest one wins, but not one that was only just there, and never one that
//! is much fiercer or calmer than the music. A change is done on a beat: it is under way before, as the beat is known beforehand.
//! Where no beat can be made out it starts on a hit instead, and when the bass drops at once.
//!
//! Among those that fit, it keeps things exciting: what was not there for long goes first, one kind does not follow itself, flat
//! ones and rooms take turns, the greatest are kept for the great moments and stay longer, and nothing changes while a song holds
//! its breath. `cast.rs` knows what each is about.
use crate::cast::{part, Family, Seen};
use crate::ear::{Heard, BANDS, BARS};
use crate::focus::RANGES;
use crate::mixes;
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
/// And from here on they come in the same order again: what is for everybody, his, that album's, and rooms.
const MORE: usize = 114;
/// The first ten of his here are for everybody too, and so are those of the album but for the first two.
const HIS_TOO: usize = 156;
const HIS_ONLY: usize = 166;
const RACE_ONLY: usize = 176;
const RACE_TOO: usize = 178;
const ROOMS_TOO: usize = 194;
/// The two rooms in the manner of that album.
const RACE_ROOMS: usize = 202;
/// Eighteen more for everybody, three each in his manner and that album's, and the rooms that are his alone and that album's.
const EVEN_MORE: usize = 204;
const HIS_ROOMS: usize = 222;
const RACE_ROOMS_TOO: usize = 225;
const HIS_DEEP: usize = 228;
const RACE_DEEP: usize = 236;
/// Ten more for everybody, then one that is his and one that is that album's.
const MOST: usize = 241;
const HIS_LAST: usize = 251;
const RACE_LAST: usize = 252;
/// Whether it is only for the whole screen.
pub fn room(i: usize) -> bool {
    (DEEP..MORE).contains(&i) || (ROOMS_TOO..DRAWN.len()).contains(&i)
}
/// Whether one looks into the depth there on the whole screen, whatever it is on the desktop.
pub fn deep(i: usize) -> bool {
    room(i) || crate::mixes::round(i)
}
/// What there is to choose from: 0 for everybody, 1 with those for the artist, 2 with those for the album. `whole`: on the
/// whole screen.
#[cfg(test)]
pub const SETS: usize = 3;
pub fn of(set: usize, whole: bool) -> impl Iterator<Item = usize> + Clone {
    (0..LOOKS.len()).filter(move |i| match *i {
        i if room(i) && !whole => false,
        HIS..RACE | HIS_ONLY..RACE_ONLY | HIS_LAST => set == 1,
        RACE..SHARED | RACE_ONLY..RACE_TOO | RACE_LAST => set == 2,
        _ => true,
    })
}
/// Whether it was made for such songs, or in their manner.
pub fn akin(set: usize, i: usize) -> bool {
    match i {
        HIS..RACE | ALBUM..HAZY | HIS_TOO..RACE_ONLY | HIS_ROOMS..RACE_ROOMS_TOO | HIS_DEEP..RACE_DEEP | HIS_LAST => set == 1,
        RACE..ALBUM | RAINBOW | RACE_ONLY..ROOMS_TOO | RACE_ROOMS..EVEN_MORE | RACE_ROOMS_TOO..HIS_DEEP | RACE_DEEP..MOST | RACE_LAST => set == 2,
        _ => set > 0 && mixes::theme_of(i).is_some_and(|t| mixes::whose(t) == set),
    }
}
const DRAWN: [(&str, [f32; 3]); 253] = [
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
    ("rangoli", [0.46, 0.85, 0.55]),
    ("paisley", [0.38, 0.75, 0.65]),
    ("jali", [0.30, 0.70, 0.60]),
    ("diyas", [0.20, 0.75, 0.75]),
    ("peacock", [0.42, 0.70, 0.65]),
    ("lotus", [0.28, 0.85, 0.75]),
    ("chakra", [0.62, 0.70, 0.45]),
    ("bandhani", [0.54, 0.80, 0.50]),
    ("lorry", [0.72, 0.95, 0.45]),
    ("henna", [0.34, 0.60, 0.70]),
    ("yantra", [0.80, 0.60, 0.40]),
    ("kolam", [0.24, 0.65, 0.70]),
    ("invaders", [0.66, 0.60, 0.30]),
    ("falling", [0.58, 0.75, 0.35]),
    ("maze", [0.50, 0.65, 0.35]),
    ("platform", [0.44, 0.90, 0.50]),
    ("barrage", [0.86, 0.65, 0.35]),
    ("pixelfire", [0.90, 0.35, 0.40]),
    ("highway", [0.74, 0.80, 0.35]),
    ("pinball", [0.76, 0.85, 0.30]),
    ("speed", [0.92, 0.60, 0.30]),
    ("sakura", [0.22, 0.85, 0.80]),
    ("aura", [0.88, 0.65, 0.45]),
    ("sigil", [0.60, 0.60, 0.50]),
    ("blades", [0.94, 0.50, 0.20]),
    ("summer", [0.16, 0.90, 0.80]),
    ("wave", [0.56, 0.55, 0.70]),
    ("clash", [0.96, 0.70, 0.30]),
    ("comet", [0.30, 0.55, 0.80]),
    ("cockpit", [0.78, 0.50, 0.30]),
    ("panels", [0.72, 0.70, 0.35]),
    ("spirits", [0.14, 0.60, 0.85]),
    ("truchet", [0.48, 0.65, 0.50]),
    ("mosaic", [0.64, 0.60, 0.40]),
    ("flips", [0.52, 0.75, 0.40]),
    ("spiro", [0.34, 0.70, 0.70]),
    ("papercut", [0.40, 0.60, 0.85]),
    ("coral", [0.30, 0.50, 0.70]),
    ("weave", [0.44, 0.75, 0.55]),
    ("kaleido", [0.70, 0.90, 0.50]),
    ("bubbles", [0.58, 0.60, 0.60]),
    ("vortex", [0.90, 0.70, 0.35]),
    ("moths", [0.30, 0.55, 0.50]),
    ("crows", [0.52, 0.35, 0.45]),
    ("candles", [0.20, 0.40, 0.55]),
    ("stacks", [0.86, 0.55, 0.25]),
    ("ghosts", [0.28, 0.65, 0.70]),
    ("graves", [0.42, 0.25, 0.50]),
    ("eruption", [0.90, 0.60, 0.40]),
    ("hypno", [0.66, 0.65, 0.55]),
    ("boom", [0.94, 0.75, 0.25]),
    ("hearts", [0.48, 0.80, 0.45]),
    ("skulls", [0.82, 0.45, 0.25]),
    ("spiders", [0.46, 0.30, 0.35]),
    ("drip", [0.36, 0.75, 0.60]),
    ("worms", [0.60, 0.35, 0.60]),
    ("sets", [0.54, 0.50, 0.30]),
    ("barbed", [0.76, 0.35, 0.25]),
    ("brain", [0.68, 0.65, 0.50]),
    ("masks", [0.72, 0.60, 0.40]),
    ("tentacles", [0.58, 0.45, 0.65]),
    ("saucers", [0.34, 0.55, 0.60]),
    ("bottles", [0.56, 0.60, 0.50]),
    ("labor", [0.32, 0.60, 0.60]),
    ("burnout", [0.80, 0.55, 0.55]),
    ("staging", [0.66, 0.55, 0.30]),
    ("motor", [0.74, 0.45, 0.35]),
    ("grinder", [0.92, 0.50, 0.35]),
    ("rims", [0.50, 0.75, 0.50]),
    ("molecule", [0.26, 0.65, 0.75]),
    ("coils", [0.88, 0.45, 0.30]),
    ("globe", [0.60, 0.55, 0.55]),
    ("reactor", [0.44, 0.65, 0.60]),
    ("boost", [0.84, 0.70, 0.40]),
    ("traffic", [0.54, 0.45, 0.65]),
    ("garage", [0.38, 0.50, 0.45]),
    ("skid", [0.64, 0.65, 0.55]),
    ("burner", [0.94, 0.55, 0.35]),
    ("gears", [0.48, 0.60, 0.35]),
    ("hotrod", [0.78, 0.80, 0.55]),
    ("palace", [0.52, 0.75, 0.60]),
    ("dungeon", [0.70, 0.40, 0.45]),
    ("voxels", [0.40, 0.80, 0.60]),
    ("trails", [0.82, 0.65, 0.30]),
    ("sponge", [0.80, 0.50, 0.40]),
    ("linked", [0.54, 0.70, 0.65]),
    ("cave", [0.36, 0.60, 0.65]),
    ("dunes", [0.12, 0.70, 0.85]),
    ("canyon", [0.46, 0.45, 0.60]),
    ("underpass", [0.86, 0.60, 0.45]),
    ("stepwell", [0.30, 0.65, 0.60]),
    ("garlands", [0.44, 0.90, 0.55]),
    ("asteroids", [0.90, 0.45, 0.35]),
    ("coaster", [0.76, 0.85, 0.40]),
    ("arcade", [0.56, 0.75, 0.40]),
    ("shrine", [0.24, 0.80, 0.70]),
    ("isles", [0.16, 0.90, 0.85]),
    ("dragon", [0.86, 0.60, 0.50]),
    ("basalt", [0.60, 0.55, 0.35]),
    ("gyro", [0.50, 0.65, 0.55]),
    ("reef", [0.10, 0.60, 0.90]),
    ("mirrors", [0.70, 0.85, 0.40]),
    ("apollo", [0.78, 0.55, 0.55]),
    ("skylamps", [0.22, 0.65, 0.80]),
    ("jelly", [0.32, 0.55, 0.80]),
    ("twist", [0.88, 0.70, 0.35]),
    ("monoliths", [0.30, 0.45, 0.65]),
    ("trench", [0.96, 0.50, 0.30]),
    ("cellar", [0.48, 0.45, 0.50]),
    ("maw", [0.92, 0.50, 0.35]),
    ("bigtop", [0.72, 0.80, 0.45]),
    ("engine", [0.74, 0.50, 0.35]),
    ("overpass", [0.54, 0.55, 0.60]),
    ("tank", [0.34, 0.70, 0.70]),
    ("suburb", [0.42, 0.35, 0.55]),
    ("fingers", [0.60, 0.45, 0.50]),
    ("stare", [0.52, 0.65, 0.50]),
    ("pile", [0.56, 0.50, 0.40]),
    ("inktown", [0.74, 0.60, 0.35]),
    ("ossuary", [0.82, 0.40, 0.30]),
    ("widow", [0.66, 0.35, 0.40]),
    ("carousel", [0.32, 0.65, 0.60]),
    ("chase", [0.86, 0.70, 0.45]),
    ("rack", [0.52, 0.65, 0.50]),
    ("stage", [0.38, 0.75, 0.65]),
    ("tyres", [0.74, 0.55, 0.40]),
    ("distil", [0.32, 0.60, 0.65]),
    ("koi", [0.26, 0.65, 0.80]),
    ("clockwork", [0.62, 0.60, 0.45]),
    ("popcity", [0.68, 0.85, 0.45]),
    ("thunder", [0.94, 0.35, 0.40]),
    ("sheesh", [0.58, 0.80, 0.55]),
    ("nightrail", [0.36, 0.60, 0.75]),
    ("slices", [0.64, 0.85, 0.35]),
    ("alley", [0.48, 0.50, 0.50]),
    ("geode", [0.46, 0.70, 0.55]),
    ("vimana", [0.82, 0.75, 0.45]),
    ("mall", [0.46, 0.50, 0.50]),
    ("launch", [0.90, 0.60, 0.35]),
];
/// Those that are drawn one by one, and then those that `mixes.rs` puts together.
pub const LOOKS: [(&str, [f32; 3]); DRAWN.len() + crate::mixes::COUNT] = {
    let (mut all, mut i) = ([("", [0.0; 3]); DRAWN.len() + crate::mixes::COUNT], 0);
    while i < all.len() {
        all[i] = if i < DRAWN.len() { DRAWN[i] } else { crate::mixes::listed(i - DRAWN.len()) };
        i += 1;
    }
    all
};
/// Where real music lies on these scales, from the calmest fiftieth of a library of 250 songs to the wildest: energy, brightness
/// and flow. It is spread over all of them, or half of the looks would never be seen.
const REAL: [(f32, f32); 3] = [(0.05, 0.90), (0.32, 0.62), (0.46, 0.84)];
/// One that suits the music by so much less than what is there does not take its place. After a minute and a half it may be
/// twice as much, or steady music would never see anything else.
const NEAR: f32 = 0.08;
/// As close together as this they suit the music equally. If that leaves fewer than `CHOICE` it may be a little more, but never
/// more than `MOSTLY`, nor `WIDER` with a drop: that the music is suited comes before that there is something new.
const EQUAL: f32 = 0.045;
const MOSTLY: f32 = 0.10;
const WIDER: f32 = 0.16;
const CHOICE: usize = 9;
const ENOUGH: f32 = 90.0;
/// Twelve songs were felt to be this much brighter than they were heard to be.
const BRIGHTER: f32 = 0.21;
/// What was made for such songs comes more often, and nearly always when one begins: so that it is there for about this part of
/// the time, the more eagerly the longer it was not.
const AKIN: f32 = 0.085;
const AT_FIRST: f32 = 0.25;
const OWN: f32 = 0.92;
/// Songs from India, of games and of anime have looks that go with them. Those of the others fit less then.
const THEME: f32 = 0.12;
const OTHER: f32 = 0.04;
/// What goes with the kind of music the artist makes comes more often as well, but only among what suits the song about equally.
const LIKED: f32 = 0.045;
/// And how much better for a fast song what was made for those.
const FAST: f32 = 0.12;
/// One that suits it by so much more takes its place before long. More than recency can ever weigh, or two would take turns.
const OUTGROWN: f32 = 0.18;
/// No look is further from the music than this.
const FAR: f32 = 0.3;
/// So many themes of `mixes.rs` are invited to a song, so that what is seen during one belongs together. They are asked when it has
/// been heard for a moment, and others after so many seconds or when the music has moved on by so much.
const GUESTS: usize = 12;
/// Which scenes there are to see; 3 is all of them.
const NORMAL: usize = 0;
const GAMES: usize = 1;
const ANIME: usize = 2;
const GREET: f32 = 2.2;
const VISIT: f32 = 170.0;
const ELSEWHERE: f32 = 0.24;
/// How much of the time belongs to them.
const MIXED: f32 = 0.58;
/// And where there is hardly anything else.
const MIXED_MOST: f32 = 0.66;
/// And for the two that have drawings of their own.
const MIXED_TOO: f32 = 0.18;
/// The least time one stays, in seconds; from when on it may go although nothing in the song asks for it; and how long it
/// may be wrong.
const STAY: f32 = 12.0;
const LONG: f32 = 36.0;
/// His drawings say more at once, so they take turns sooner.
const LONG_HIS: f32 = 27.0;
/// Before a drop a song holds back by so much; until it lets go what is there stays, but not for ever.
const BREATH: f32 = -0.3;
/// The same where the ear hears it coming: from so much on nothing new is begun, but only for so long, in seconds.
const DUE: f32 = 0.42;
const WAITS: f32 = 7.0;
const WRONG: f32 = 2.5;
/// So long a new song is listened to before it gets its own.
const LISTEN: f32 = 3.5;
/// How long a change takes when everything sets in. Most of it is there within a tenth.
const SUDDEN: f32 = 0.42;
/// A beat that is known beforehand is shown so much earlier than it is due, in seconds: that is how long a picture takes to get
/// to the screen. One that does not come after all within the second time was none, and the next is only hinted at.
const LEAD: f32 = 0.024 + 1.5 * SNAP + SEEN;
/// From the moment it is drawn until it is on the screen.
const SEEN: f32 = 0.010;
/// How long each of the two halves of a beat's rise takes, in seconds.
const RISE: f32 = 0.013;
/// One that stands alone is there sooner: nothing can tremble then.
const SNAP: f32 = 0.0085;
/// How much of the five bands belongs to what leads, and how low the others are while something does.
const LEADS: [[f32; BANDS]; RANGES] = [[1.0, 0.25, 0.0, 0.0, 0.0], [1.0, 0.6, 0.0, 0.0, 0.0], [0.0, 0.4, 0.6, 1.0, 0.7], [0.0, 0.0, 0.0, 0.4, 1.0], [0.0, 0.6, 1.0, 1.0, 0.3]];
const REST: f32 = 0.5;
const MISSED: f32 = 0.14;

/// These rush towards one or away, besides all tunnels.
const RUSHES: [&str; 14] = ["acid", "rays", "gasket", "mandala", "burst", "rainbow", "purge", "speed", "highway", "boost", "kaleido", "yantra", "core", "gates"];
/// And these can run backwards as well as forwards: they turn, swing or breathe. Nothing falls in them, rises or drives.
const TURNS: [&str; 58] = [
    "silk", "ribbons", "prism", "beams", "ring", "hive", "tunnel", "orbit", "volt", "clocks", "web", "eyes", "tube", "rays", "clown", "ruff", "dial", "turbo", "acid", "orbs", "neon", "crystal", "disco", "lasers", "julia", "mandala", "gasket", "scope", "moire", "facets", "quasi", "radar", "cubes", "cassette", "helix", "rangoli", "chakra", "henna", "yantra", "kolam", "lotus",
    "sigil", "aura", "truchet", "mosaic", "flips", "spiro", "weave", "kaleido", "hypno", "vortex", "rims", "molecule", "globe", "gears", "gyro", "slices", "carousel",
];

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
/// What the graphics chip gets to know, as `light.hlsl` has it.
pub type Sheet = [[f32; 4]; 27];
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
        // The rooms and patterns that came later.
        "twist" => (0.56, 1.0),
        "trench" => (0.64, 0.85),
        "tyres" => (0.62, 0.75),
        "underpass" => (0.60, 1.0),
        "sponge" => (0.72, 1.3),
        "bigtop" => (0.75, 1.0),
        "maw" | "engine" => (0.80, 0.95),
        "aura" => (0.70, 1.0),
        "garlands" => (0.70, 1.2),
        "clockwork" | "sheesh" => (0.85, 1.15),
        "summer" | "arcade" | "traffic" => (1.0, 1.5),
        "isles" | "coaster" | "highway" | "comet" | "graves" | "suburb" | "alley" => (1.0, 1.4),
        "saucers" | "falling" | "staging" | "motor" | "moths" | "diyas" | "slices" | "canyon" | "papercut" | "cockpit" | "maze" => (1.0, 1.28),
        "hypno" | "hearts" | "henna" => (1.0, 0.78),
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
/// Then those that go with what comes: a flower that opens, blocks, lines of speed, honeycombs, ink that bleeds, a scribble, a
/// boost, clouds of exhaust, petals in the wind, slanted panels, the blades of a lens, and a broad brush.
#[cfg(any(test, feature = "shots"))]
pub const WAYS: usize = 24;
/// Which of these belong to a family.
fn ways(f: Family) -> &'static [usize] {
    match f {
        Family::India => &[12, 20],
        Family::Game => &[13, 15, 21, 22],
        Family::Anime => &[21, 23, 20, 14, 16],
        Family::Shape | Family::Glass => &[15, 13],
        Family::Fractal => &[12, 15],
        Family::Ink => &[16, 17, 23],
        Family::Haunt => &[16, 19, 17, 22],
        Family::Drive => &[18, 14],
        Family::Engine => &[18, 19],
        Family::Lab | Family::Haze => &[19, 16],
        Family::Nature => &[20, 16],
        Family::Water => &[16],
        Family::Tunnel | Family::Force | Family::Space => &[14, 18],
        Family::Sound => &[13, 17, 21],
        Family::Light => &[12],
    }
}
/// These rush and are for lively music, those are soft enough for quiet music, and these may come with a drop.
const RUSHING: [usize; 4] = [14, 17, 18, 21];
const HUSHED: [usize; 5] = [12, 16, 19, 20, 23];
const DROPPING: [usize; 6] = [12, 13, 14, 18, 21, 22];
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
    /// How long it has been going at full speed, 0 to 1, and which way it goes: back only now and then, from 1 to -1.
    tired: f32,
    turn: f32,
    aim: f32,
    pub bands: [f32; BANDS],
    pub bars: [f32; BARS],
    /// How fast the song is, from 0 for up to 130 beats a minute to 1 for 150.
    fast: f32,
    /// Runs with the music, runs evenly.
    pub run: f64,
    pub clock: f32,
    /// The clock the scenes go by, which somebody may have made faster or slower.
    time: f64,
    /// What `run` and `time` were for the look that goes and for the one that comes when it began. Each counts from there: after
    /// hours of music the numbers would be so large that the smallest steps get lost, and all would stutter.
    begins: [(f64, f64); 2],
    /// What somebody wants otherwise than usual.
    pub feel: crate::music::Feel,
    phase: f32,
    sure: f32,
    /// The last beat and the last drop, dying away.
    pub pulse: f32,
    drop: f32,
    /// The beat again, but nothing about it is sudden: this is for what moves.
    pub bump: f32,
    soft: f32,
    /// How quickly the last beat is to rise.
    rise: f32,
    sung: f32,
    /// How much of each band is let through, for what leads.
    lets: [f32; BANDS],
    kick: f32,
    /// How long ago the last beat was shown, and how many of them were not in a roll.
    gap: f32,
    /// How much energy there was over the last quarter of a minute.
    usual: f32,
    picks: u32,
    /// The same, gliding from one number to the next; the first runs ahead of the second.
    strides: [f64; 2],
    #[cfg(feature = "shots")]
    stuck: bool,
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
    /// How much a great moment is due.
    tense: f32,
    /// What came with a drop dies away slowly; until `hold` nothing with less energy than `floor` may come, unless the music
    /// falls back from what it was `then`.
    surge: f32,
    /// How much of a storm there is in the places: it comes up when a fierce song gets loud, and takes its time to go.
    storm: f32,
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
    /// Whether games and anime are not wanted among the scenes.
    /// Which scenes there are to see.
    pub world: usize,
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
    /// Which were there lately.
    pub seen: Seen,
    /// What the song is about, if that is known.
    pub theme: Option<Family>,
    /// How much of the time lately belonged to what was made for such songs, and how much to rooms.
    own: f32,
    deep: f32,
    /// How much of it to what is mixed, which themes are invited, until when, and how fierce the song was then.
    mixed: f32,
    guests: [u8; GUESTS],
    leave: f32,
    met: f32,
    seed: u32,
}
impl Dj {
    pub fn new(seed: u32) -> Dj {
        let mut d = Dj {
            energy: 0.35, usual: 0.35, warm: 0.5, flow: 0.6, lift: 0.0, tired: 0.0, turn: 1.0, aim: 1.0, bands: [0.0; BANDS], bars: [0.0; BARS], fast: 0.0, run: 0.0, clock: 0.0, time: 0.0, begins: [(0.0, 0.0); 2], feel: crate::music::Feel::USUAL, phase: 0.0, sure: 0.0, pulse: 0.0, drop: 0.0, bump: 0.0, soft: 0.0, rise: RISE, sung: 0.0, lets: [1.0; BANDS], kick: 0.0, gap: 1.0, picks: 0, strides: [0.0; 2], #[cfg(feature = "shots")] stuck: false, hope: 0.0, ahead: None, four: [0.0; 4], shown: 0, loud: 0.3, rate: 0.6, best: 0.0, tense: 0.0, surge: 0.0, storm: 0.0, floor: 0.0, hold: 0.0, then: 0.0,
            mixed: 0.3, guests: [0; GUESTS], leave: 0.0, met: 0.0, rings: [[0.0, 0.0, 9.0, 0.0]; 4], ring: 0, beats: 0, parts: 0, drops: 0, set: 0, likes: crate::genre::NONE, whole: false, weak: false, world: NORMAL, late: [false; LOOKS.len()], from: 0, to: 0, mix: 1.0, way: Way::Fade(1.0), kind: 0, odd: 0.0, since: 0.0, came: 0.0, until: 0.0, wrong: 0.0, due: None, seen: Seen::NOTHING, theme: None, own: 0.6, deep: 0.5, seed: seed | 1,
        };
        d.invite();
        d.to = d.pick(false);
        d.from = d.to;
        d
    }
    /// Asks the themes that suit the song: some about games, some about anime and some of the others, more of what the song is about,
    /// and those that were not there for long.
    fn invite(&mut self) {
        let is = self.place();
        let mut all: Vec<(f32, usize)> = (0..mixes::THEMED).map(|t| {
            let ago = mixes::looks(t).map(|l| self.seen.ago(l)).fold(f32::MAX, f32::min);
            let liked = mixes::looks(t).map(|l| self.likes[l]).fold(0.0, f32::max);
            let m = mixes::mood(t);
            // Each has some for its quieter and some for its louder moments.
            let off = 7.0 * ((m[0] - is[0]).abs() - 0.13).max(0.0).powi(2) + 0.7 * (m[1] - is[1]).powi(2) + 0.7 * (m[2] - is[2]).powi(2);
            (off + 0.6 * 90.0 / (90.0 + ago) + 0.08 * self.chance() - 0.12 * liked, t)
        }).collect();
        all.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let own = |t: usize| self.set > 0 && mixes::whose(t) == self.set;
        all.retain(|x| self.wanted(mixes::about(x.1)));
        // How many of each, at the most.
        let (games, anime) = match (self.world, self.theme) {
            (GAMES | ANIME, _) => (GUESTS, GUESTS),
            (_, Some(Family::Game)) => (4, 0),
            (_, Some(Family::Anime)) => (0, 4),
            (_, Some(Family::India)) => (0, 0),
            _ if self.set > 0 => (1, 1),
            _ => (2, 1 + (self.seed >> 9 & 1) as usize),
        };
        let mut guests = [u8::MAX; GUESTS];
        let (mut n, mut g, mut a, mut b) = (0, 0, 0, 0);
        for t in all.iter().map(|x| x.1).filter(|t| own(*t)).chain(all.iter().map(|x| x.1).filter(|t| !own(*t))) {
            let room = match mixes::about(t) {
                Family::Game => { g += 1; g <= games }
                Family::Anime => { a += 1; a <= anime }
                _ if self.set > 0 && !own(t) => { b += 1; b <= 1 }
                _ => true,
            };
            if room && n < GUESTS {
                guests[n] = t as u8;
                n += 1;
            }
        }
        (self.guests, self.leave, self.met) = (guests, self.clock + VISIT, is[0]);
    }
    fn wanted(&self, f: Family) -> bool {
        match self.world {
            NORMAL => !matches!(f, Family::Game | Family::Anime),
            GAMES => f == Family::Game,
            ANIME => f == Family::Anime,
            _ => true,
        }
    }
    /// Whether it may come during this song.
    fn asked(&self, i: usize) -> bool {
        match mixes::theme_of(i) {
            // Where there is only one kind nobody has to wait for an invitation, or too few would be left that suit the song.
            Some(t) if !matches!(self.world, GAMES | ANIME) => self.guests.contains(&(t as u8)),
            _ => self.wanted(part(i).family),
        }
    }
    /// What is wanted has changed: others are invited, and what is there goes if it is not wanted any more.
    pub fn stay_with(&mut self, kind: usize) {
        if std::mem::replace(&mut self.world, kind) != kind {
            self.invite();
            if !self.wanted(part(self.to).family) {
                self.due = self.due.or(Some(self.clock));
            }
        }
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
        let far = OUTGROWN * self.few();
        now > far && of(self.set, self.whole).filter(|i| self.asked(*i)).any(|i| Dj::fits(i, is) + far < now)
    }
    /// How much further it may look where there are fewer to choose from.
    fn few(&self) -> f32 {
        if matches!(self.world, GAMES | ANIME) { 4.0 } else { 1.0 }
    }
    /// All that could be chosen soon: what suits it now, then what a drop would bring, then the rooms of the whole screen.
    pub fn likely(&self) -> impl Iterator<Item = usize> + use<> {
        let is = self.place()[0];
        let (weak, guests) = (self.weak, self.guests);
        let near = move |up: f32| move |i: &usize| !(weak && deep(*i)) && (-FAR - 0.05..=FAR + up).contains(&(LOOKS[*i].1[0] - is)) && mixes::theme_of(*i).is_none_or(|t| guests.contains(&(t as u8)));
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
        let now = part(self.to);
        let begun = self.clock > 0.0;
        let hunger = (1.0 + 2.2 * (OWN - self.own)).clamp(0.6, 2.2);
        // A few livelier bars do not make a calm song a fierce one. Only when it really grows loud is it taken at its word.
        let usual = (self.usual - REAL[0].0) / (REAL[0].1 - REAL[0].0);
        let calm = if usual < 0.5 && is[0] < 0.62 { usual + 0.20 } else { f32::MAX };
        let mut all = [(f32::MAX, 0); LOOKS.len()];
        let (mut n, mut stays, mut best) = (0, f32::MAX, f32::MAX);
        for i in of(self.set, self.whole).filter(|i| self.asked(*i) && !(self.weak && if self.whole { deep(*i) } else { room(*i) })) {
            // Something fiercer than a calm song is further from it than the numbers say.
            let up = LOOKS[i].1[0] - is[0];
            let off = if up > 0.0 { up * lerp(1.5, 1.0, ((is[0] - 0.45) / 0.15).clamp(0.0, 1.0)) } else { -up };
            // How well it suits the music comes first, by far.
            let fits = Dj::fits(i, is);
            if i == self.to && self.clock > 0.0 {
                // A room has no place on the desktop.
                stays = if off > FAR || room(i) && !self.whole { f32::MAX } else { fits };
                continue;
            }
            if off > FAR || !self.strong(i) || self.late[i] || !drops && LOOKS[i].1[0] > calm {
                continue;
            }
            let kin = if i == RAINBOW { FAST * self.fast } else { 0.0 } + if !akin(self.set, i) { 0.0 } else if self.clock < self.until { AT_FIRST } else { AKIN * hunger };
            let family = part(i).family;
            let about = match self.theme {
                Some(t) if family == t => THEME,
                Some(_) if family.themed() => -OTHER,
                _ => 0.0,
            };
            all[n] = (fits - kin.max(LIKED * self.likes[i]) - about, i);
            // What is made for such songs is let in more easily, but does not push out the others; only when one begins.
            best = best.min(if self.clock < self.until { all[n].0 } else { fits - about });
            n += 1;
        }
        let all = &mut all[..n];
        all.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        if all.is_empty() {
            return self.to;
        }
        let first = best;
        // Off the whole screen a room leaves what it grew out of there, if that suits the music as well.
        if begun && !self.whole && room(self.to) {
            if let Some(x) = all.iter().find(|x| now.other == Some(x.1) && x.0 < first + WIDER) {
                return x.1;
            }
        }
        // Those that suit it about equally, and more of them if they are few; on the whole screen some of each kind.
        // Rather the same for longer than one that suits it clearly less.
        // Where there are fewer to choose from, one that suits it a little less is better than the same again.
        let few = self.few();
        let slack = few * (if drops { 2.0 * NEAR } else { 0.0 } + NEAR * (1.0 + ((self.clock - self.came) / ENOUGH).clamp(0.0, 1.0)));
        let (mut wide, mut near) = (EQUAL, 0);
        while wide <= few * if drops { WIDER } else { MOSTLY } {
            near = all.iter().take_while(|x| x.0 <= (first + wide).min(stays + slack)).count();
            let rooms = all[..near].iter().filter(|x| deep(x.1)).count();
            if near >= CHOICE && (!self.whole || self.weak || rooms.min(near - rooms) * 2 > CHOICE) {
                break;
            }
            wide += 0.015;
        }
        let quiet = !drops && self.lift < 0.3 && self.surge < 0.3;
        let mut best = (f32::MIN, self.to);
        for (fits, i) in all[..near].iter().copied() {
            let (p, ago, own) = (part(i), self.seen.ago(i), akin(self.set, i));
            // What was not there for long, above all; and whatever it is that keeps one back, its turn comes some day.
            let mut s = 2.0 * ago / (ago + near as f32) + 0.18 * (ago / 60.0).ln().max(0.0) - 0.3 * ((fits - first) / wide).max(0.0) + 0.15 * self.chance();
            // His and that album's are all of a few kinds.
            if self.theme == Some(p.family) {
                s += 0.5;
            } else if !own {
                s += if begun && p.family == now.family { -0.5 } else if self.seen.lately[..3].contains(&Some(p.family)) { 0.0 } else { 0.35 };
            } else {
                s += 0.26 + 0.55 * (hunger - 1.0);
            }
            // It was only just there.
            if ago < 9.0 {
                s -= 1.0;
            }
            // After something great something else, the greatest for the great moments.
            s += 0.2 * (p.wow - now.wow).abs() + if drops { 0.8 * p.wow } else if quiet { -0.3 * ((p.wow - 0.75) / 0.25).max(0.0) } else { 0.0 };
            if self.whole && !self.weak {
                s += 3.0 / self.few() * (0.53 - self.deep) * if deep(i) { 1.0 } else { -1.0 } + if now.other == Some(i) { 0.5 } else { 0.0 };
            }
            // For those with drawings of their own only what is in their manner counts as invited.
            s += 2.2 * (if matches!(self.world, GAMES | ANIME) { MIXED_MOST } else if self.set > 0 { MIXED_TOO } else { MIXED } - self.mixed) * if mixes::theme_of(i).is_some() { 1.0 } else { -1.0 } - if self.set > 0 && !own && mixes::theme_of(i).is_some() { 0.7 } else { 0.0 };
            if s > best.0 {
                best = (s, i);
            }
        }
        best.1
    }
    /// How one passes into the next: the way that belongs to what comes, or else to what goes, if it suits the moment. Now and then
    /// one of the others, and never the same twice running.
    fn way(&mut self, next: usize, way: Way) -> usize {
        let e = self.energy;
        let suits = |w: usize| w != self.kind && match way {
            Way::Fade(_) => HUSHED.contains(&w),
            Way::Off(t) if t < SUDDEN + 0.01 => DROPPING.contains(&w),
            _ => if e < 0.32 { HUSHED.contains(&w) } else { e > 0.45 || !RUSHING.contains(&w) },
        };
        let own: Vec<usize> = [next, self.to].into_iter().map(|l| ways(part(l).family).iter().copied().filter(|w| suits(*w)).collect::<Vec<_>>()).find(|w| !w.is_empty()).unwrap_or_default();
        let ways: &[usize] = if !own.is_empty() && self.chance() < 0.58 {
            &own
        } else {
            match way {
                Way::Fade(_) => &GENTLE,
                Way::Off(t) if t < SUDDEN + 0.01 => &AT_ONCE,
                _ if e < 0.32 => &GENTLE,
                _ if self.whole && (deep(self.to) || deep(next)) => &ROOMS,
                _ if e < 0.6 => &LIVELY,
                _ => &WILD,
            }
        };
        let n = (self.chance() * ways.len() as f32) as usize % ways.len();
        if ways[n] == self.kind { ways[(n + 1) % ways.len()] } else { ways[n] }
    }
    /// Shows a beat: everything jumps, and a ring sets out.
    fn strike(&mut self, kick: f32, full: f32) {
        self.shown = self.shown.wrapping_add(1);
        // Hits in quick succession only lift it a little again: up and down all the way, that often, would be trembling. And what
        // is chosen anew with a beat stays for so long.
        let gap = std::mem::replace(&mut self.gap, 0.0);
        self.pulse = self.pulse.max(lerp(self.pulse, kick, lerp(0.45, 1.0, ((gap - 0.12) / 0.26).clamp(0.0, 1.0))));
        // A voice swells, so the light does as well.
        self.rise = lerp(RISE, SNAP, ((gap - 0.30) / 0.12).clamp(0.0, 1.0)) * (1.0 + 0.8 * self.sung);
        if gap > 0.3 {
            self.picks = self.picks.wrapping_add(1);
        }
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
        #[cfg(feature = "shots")]
        if self.stuck {
            return;
        }
        let next = self.pick(drops);
        (self.due, self.wrong) = (None, 0.0);
        if next == self.to {
            self.since = 0.0;
        } else {
            self.kind = self.way(next, way);
            // What goes was there until now, and what comes counts as well from here on.
            self.seen.note(self.to);
            self.seen.note(next);
            self.own += 0.3 * (akin(self.set, next) as u8 as f32 - self.own);
            if self.whole {
                self.deep += 0.3 * (deep(next) as u8 as f32 - self.deep);
            }
            self.mixed += 0.2 * (mixes::theme_of(next).is_some() as u8 as f32 - self.mixed);
            self.came = self.clock;
            self.odd = self.chance();
            // Not always at the same place.
            let at = 20.0 + 90.0 * self.odd as f64;
            self.begins = [self.begins[1], (self.run - at, self.time - at)];
            (self.from, self.to, self.mix, self.way, self.since) = (self.to, next, 0.0, way, 0.0);
        }
    }
    /// For looking at one alone: it stays.
    #[cfg(feature = "shots")]
    pub fn stay(&mut self, look: usize) {
        (self.from, self.to, self.mix, self.stuck, self.begins) = (look, look, 1.0, true, [(self.run - 20.0, self.time - 20.0); 2]);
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
        (self.best, self.hold, self.leave) = (0.0, 0.0, self.clock + GREET);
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
        self.time += (dt * self.feel.speed) as f64;
        // For the same reason.
        if self.clock > 4096.0 {
            let by = std::mem::take(&mut self.clock);
            [&mut self.until, &mut self.hold, &mut self.came, &mut self.leave].into_iter().chain(&mut self.due).for_each(|t| *t -= by);
        }
        // Not while something is just changing, nor while a drop is held.
        if self.mix >= 1.0 && (self.clock > self.leave || self.clock > self.hold && self.clock > self.leave - VISIT + 20.0 && (self.place()[0] - self.met).abs() > ELSEWHERE) {
            self.invite();
        }
        self.since += dt;
        to(&mut self.energy, h.energy, 0.8);
        to(&mut self.usual, h.energy, 15.0);
        to(&mut self.warm, h.warm, 1.5);
        to(&mut self.flow, h.flow, 1.5);
        to(&mut self.lift, h.lift, 0.5);
        to(&mut self.sure, h.sure, 0.5);
        let e = self.energy;
        // Between two times it is listened to there are one or two of these: quickly up, gently down.
        let (up, down) = (lerp(0.060, 0.024, e), lerp(0.34, 0.105, e));
        // What leads is let through, the rest steps back.
        let led = h.focus.iter().sum::<f32>().min(1.0);
        self.sung = h.focus[crate::focus::VOICE];
        for (b, v) in self.lets.iter_mut().enumerate() {
            let own = (0..RANGES).map(|r| h.focus[r] * LEADS[r][b]).sum::<f32>().min(1.0);
            to(v, 1.0 - led * (1.0 - REST) * (1.0 - own), 0.15);
        }
        let lets = self.lets;
        let bars = h.bars.iter().enumerate().map(|(i, v)| v * lets[match i { 0..=4 => 0, 5..=8 => 1, 9..=12 => 2, 13..=17 => 3, _ => 4 }].sqrt());
        for (v, now) in self.bands.iter_mut().zip(h.bands.iter().zip(lets).map(|(v, l)| v * l)).chain(self.bars.iter_mut().zip(bars)) {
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
        self.gap += dt;
        self.drop *= (-dt / 0.55).exp();
        self.surge *= (-dt / 7.0).exp();
        let dark = ((self.energy + 0.3 * self.surge - 0.74) / 0.18).clamp(0.0, 1.0) * ((0.66 - self.warm) / 0.22).clamp(0.0, 1.0);
        self.storm += (dark - self.storm) * (1.0 - (-dt / if dark > self.storm { 1.6 } else { 6.0 }).exp());
        // It is let go at once.
        let slow = if h.tension > self.tense { 0.35 } else { 0.09 };
        self.tense += (h.tension - self.tense) * (1.0 - (-dt / slow).exp());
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
            self.kick = h.kick;
            let now = &mut self.four[(self.shown.wrapping_sub(1) % 4) as usize];
            *now = lerp(*now, h.kick + 0.5 * h.bands[0], 0.25);
        } else if self.ahead.is_some_and(|t| t > MISSED) {
            (self.ahead, self.hope) = (None, self.hope * 0.4);
        } else {
            // The next is due, and it can be told how hard it will be.
            let lead = LEAD / h.every.max(0.2);
            // Nor is one expected that has only just been heard, a little early.
            if self.ahead.is_none() && self.gap > 0.6 * h.every && self.sure > 0.55 && self.hope > 0.25 && was < 1.0 - lead && was > 0.5 && !(0.5..1.0 - lead).contains(&self.phase) {
                self.strike(self.hope * 0.92, full);
                self.ahead = Some(0.0);
            }
        }
        // Heard at once, and only now it is known how hard it was.
        if !heard && h.kick > self.kick && self.gap < 0.09 {
            self.pulse = self.pulse.max(h.kick * (-self.gap / lerp(0.42, 0.15, e)).exp());
            self.kick = h.kick;
        }
        let beat = self.shown != before;
        self.rings.iter_mut().for_each(|r| r[2] += dt * lerp(0.55, 1.05, e));
        // The music itself pushes it on, so that it never merely runs along beside it.
        // Slow where the song is quiet, fast where it is not, and a push with each beat. But never a jerk: what one flies through
        // would stumble.
        to(&mut self.loud, self.bands.iter().sum::<f32>() / lets.iter().sum::<f32>(), 0.3);
        // Within a few pictures, not from one to the next, and round at both ends.
        let k = 1.0 - (-dt / self.rise).exp();
        self.soft += (self.pulse - self.soft) * k;
        self.bump += (self.soft - self.bump) * k;
        // What turns or hops by the beat glides from one to the next: off within a picture or two, and there well before the one after.
        let k = 1.0 - (-dt / (h.every * 0.16).clamp(0.045, 0.085)).exp() as f64;
        self.strides[0] += (self.picks as f64 - self.strides[0]) * k;
        self.strides[1] += (self.strides[0] - self.strides[1]) * k;
        // Between the beats it slows down and with each it sets off again. What rushes past one does so for a moment and then goes
        // on at ease, or it would be nothing but fast: only what carries it is less then, not the push.
        let rushes = part(self.to).family == Family::Tunnel || mixes::rushes(self.to) || RUSHES.contains(&LOOKS[self.to].0);
        let most = lerp(0.36, 1.45, e) * (1.0 + 0.35 * self.lift + 0.35 * self.surge);
        let going = most * (0.32 + 0.70 * self.loud);
        let full_ = ((going - 0.66) / 0.45).clamp(0.0, 1.0) * (1.0 - self.surge).max(0.0);
        let slow = if full_ > self.tired { 4.0 } else { 2.5 };
        to(&mut self.tired, full_, slow);
        let now = going * (1.0 - if rushes { 0.55 } else { 0.22 } * self.tired) + most * 1.75 * self.bump * lerp(0.4, 1.0, e);
        to(&mut self.rate, now.max(0.12), if deep(self.to) { 0.12 } else { 0.06 });
        // Where a hard beat and a soft one take turns some sway along: on with the hard one, back a little with the soft one. For
        // two bars, and then two bars straight on.
        if beat {
            let [a, b, c, d] = self.four;
            let (one, two) = (a + c, b + d);
            let sways = self.sure > 0.5 && self.gap < 0.01 + dt && (0.3..0.92).contains(&e) && (one - two).abs() > 0.14 * (one + two) && TURNS.contains(&LOOKS[self.to].0);
            let hard = (self.shown.wrapping_sub(1) % 2 == 0) == (one > two);
            self.aim = if sways && self.shown / 8 % 2 == 1 && !hard { -0.6 } else { 1.0 };
        }
        // Before a drop it hardly moves, and draws back a little.
        let held = (((BREATH - self.lift) / 0.25).clamp(0.0, 1.0) * ((self.best - e) / 0.12).clamp(0.0, 1.0)).max(self.tense);
        let aim = if self.mix < 1.0 { 1.0 } else { self.aim };
        to(&mut self.turn, aim * (1.0 - 0.6 * held), 0.10);
        self.run += (dt * self.feel.speed * self.rate * self.turn * lerp(pace(self.from), pace(self.to), self.mix)) as f64;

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
            } else if room(self.to) {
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
        // The more there is to see the longer it stays, the more goes on in the song the sooner the next one comes, and what has
        // been rushing on for long goes earlier. While a song holds its breath nothing changes.
        let wow = 1.0 + 0.5 * part(self.to).wow;
        let stay = self.feel.stay * wow;
        let long = if self.set > 0 { LONG_HIS } else { LONG } * stay * (1.25 - 0.5 * e) * (1.0 - 0.25 * self.tired * rushes as u8 as f32) * if self.lift < BREATH || self.tense > DUE { 1.6 } else { 1.0 };
        if self.due.is_none() && (new && self.since > STAY * stay && self.lift > BREATH && self.tense < DUE || self.since > long || self.wrong > WRONG) {
            self.due = Some(self.clock);
        }
        if let Some(late) = self.due.map(|d| self.clock - d).filter(|l| *l >= 0.0 && self.mix >= 1.0 && (self.tense < DUE || *l > WAITS)) {
            if self.sure >= 0.4 {
                // Done on the next beat that leaves it enough time; the calmer the song, the more it takes.
                let (every, least) = (h.every.max(0.2), lerp(1.45, 0.5, e) * self.feel.blend);
                let left = 1.0 - self.phase;
                let mut left = left + (least / every - left).max(0.0).ceil();
                // Best of all where a bar begins, if one can tell and it is not far.
                if let Some(bar) = self.bar() {
                    let more = (bar as f32 + 4.0 - (left - 1.0 + self.phase).round().rem_euclid(4.0)).rem_euclid(4.0);
                    left += if more * every < 0.95 && late < 0.1 { more } else { 0.0 };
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
    /// Goes round once in half a minute, for the colours of the bar.
    pub fn round(&self) -> f32 {
        (self.time * 0.03).fract() as f32
    }
    /// All of it for the graphics chip. `strong`: how far the light has come on.
    pub fn sheet(&self, (w, h): (f32, f32), full: f32, strong: f32) -> Sheet {
        let b = &self.bands;
        let mut s: Sheet = [[0.0; 4]; 27];
        s[0] = [w, h, w / h, full];
        let [was, is] = self.begins.map(|b| [(self.run - b.0) as f32, (self.time - b.1) as f32]);
        s[1] = [is[0], is[1], self.phase, self.sure];
        s[22] = [0.0, 0.0, was[0], was[1]];
        s[2] = [(self.energy + 0.18 * self.surge).min(1.0), self.warm, self.flow, self.lift];
        // Harder or softer than usual, but the quiet stays quiet and the loudest is still the loudest.
        let push = |v: f32| if self.feel.power <= 1.0 { v * self.feel.power } else { 1.0 - (1.0 - v.min(1.0)).powf(self.feel.power) };
        s[3] = [push(self.bump), push(self.drop), strong, (self.picks % 4096) as f32];
        s[4] = [push(b[0]), push(b[1]), push(b[2]), push(b[3])];
        (s[5][0], s[5][3]) = (push(b[4]), self.tense);
        for (i, v) in self.bars.iter().enumerate() {
            s[6 + i / 4][i % 4] = *v;
        }
        s[12..16].copy_from_slice(&self.rings);
        // How far this one jumps with the beat is laid in with its colours.
        s[21] = [0.0, self.surge, push(self.bump), push(self.loud)];
        (s[26][0], s[26][1]) = ((self.strides[1] % 4096.0) as f32, self.storm);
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
    /// What has to be asked for to see it.
    fn kind_of(l: usize) -> usize {
        match part(l).family {
            Family::Game => GAMES,
            Family::Anime => ANIME,
            _ => NORMAL,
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
            // Of what is mixed only a few themes are there for a song, so they may be better than this, but not worse.
            let (own, mixed): (Vec<usize>, Vec<usize>) = of(set, false).filter(|l| kind_of(*l) == NORMAL).partition(|l| mixes::theme_of(*l).is_none());
            for i in 0..75 {
                let is = [(i % 5) as f32 / 4.0, (i / 5 % 5) as f32 / 4.0, (i / 25) as f32 / 2.0];
                let best = own.iter().copied().filter(|l| (LOOKS[*l].1[0] - is[0]).abs() <= FAR).map(|l| Dj::fits(l, is)).fold(f32::MAX, f32::min);
                let all = play(set, 240.0, |t| at(t, is));
                assert!(all.iter().all(|x| own.contains(&x.1) || mixed.contains(&x.1)), "{set} {is:?}");
                for (t, l) in all.iter().filter(|x| x.0 > 8.0) {
                    assert!(Dj::fits(*l, is) <= best + 2.0 * NEAR + 0.02 + if set > 0 { 2.2 * AKIN } else { 0.0 }, "{set} {is:?} at {t}: {} {:.2}, best {best:.2}", LOOKS[*l].0, Dj::fits(*l, is));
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
                assert!(at[0] <= 0.58 && name != "web", "soft, {t:.0} s, seed {seed}: {name}");
            }
            let (_, (name, at)) = *run(WILD, seed).last().unwrap();
            assert!(at[0] >= 0.72, "wild: {name}");
            let (_, (name, at)) = *run(BETWEEN, seed).last().unwrap();
            assert!(at[0] <= 0.46, "in between, at its soft end: {name}");
        }
    }
    #[test]
    fn every_look_comes_for_the_music_it_was_made_for() {
        // One long evening of such music after the other, until it was there. What is mixed comes in turns, so it takes longer.
        let all: Vec<(usize, usize)> = (0..SETS).flat_map(|s| of(s, false).filter(move |l| s == 0 || akin(s, *l)).map(move |l| (s, l))).collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let (most, late) = (std::sync::Mutex::new((0, 0)), std::sync::Mutex::new(vec![]));
        std::thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| while let Some((set, l)) = all.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    let (mut d, mut songs) = (Dj::new(*l as u32 * 5 + 1), 0);
                    d.world = kind_of(*l);
                    while songs < 400 && d.to != *l {
                        d.anew(*set);
                        for i in 0..20 * 240 {
                            let t = i as f32 / 20.0;
                            // The greatest wait for a great moment, so every other song has some.
                            d.step(&Heard { parts: (t / 23.0) as u32, drops: if songs % 2 == 1 { ((t + 20.0) / 50.0) as u32 } else { 0 }, ..at(t, LOOKS[*l].1) }, 0.05, 0.0);
                            if d.to == *l { break }
                        }
                        songs += 1;
                    }
                    assert!(songs < 400, "{} never came in {set}", LOOKS[*l].0);
                    let mut m = most.lock().unwrap();
                    late.lock().unwrap().push(songs);
                    *m = (*m).max((songs, *l));
                });
            }
        });
        let (songs, l) = *most.lock().unwrap();
        let mut late = late.into_inner().unwrap();
        late.sort_unstable();
        println!("COMES each within {songs} songs that suit it, half of them within {}, nine of ten within {}, the last was {}", late[late.len() / 2], late[late.len() * 9 / 10], LOOKS[l].0);
    }
    /// The themes take turns, so that nobody sees the same ones song after song, and each song is about few of them.
    #[test]
    fn themes_take_turns() {
        for theme in [None, Some(Family::Game), Some(Family::Anime)] {
            let (mut d, mut seen, mut per) = (Dj::new(8), std::collections::HashSet::new(), 0);
            (d.theme, d.world) = (theme, 3);
            for song in 0..60 {
                d.anew(0);
                let mut now = std::collections::HashSet::new();
                let is = [0.15 + 0.8 * (song * 7 % 10) as f32 / 9.0, 0.3 + 0.6 * (song * 3 % 7) as f32 / 6.0, 0.7 - 0.5 * (song * 7 % 10) as f32 / 9.0];
                for i in 0..20 * 200 {
                    let t = i as f32 / 20.0;
                    d.step(&Heard { parts: (t / 23.0) as u32, ..at(t, is) }, 0.05, 1.0);
                    if t > 8.0 {
                        now.extend(mixes::theme_of(d.to));
                    }
                }
                assert!(now.len() <= 2 * GUESTS);
                per += now.len();
                seen.extend(now);
            }
            println!("GUESTS {theme:?}: {} of {} themes in 60 songs, {:.1} a song", seen.len(), mixes::THEMED, per as f32 / 60.0);
            assert!(theme.is_some() || seen.len() * 10 > mixes::THEMED * 8, "{}", seen.len());
        }
    }
    /// After three days of music it moves as evenly as in the first minute, and still changes.
    #[test]
    fn it_does_not_wear_out() {
        let mut d = Dj::new(9);
        let is = |t: f32| at(t, [0.5, 0.6, 0.5]);
        for i in 0..75 * 30 {
            d.step(&is(i as f32 / 75.0), 1.0 / 75.0, 1.0);
        }
        (d.run, d.time) = (d.run + 260_000.0, d.time + 260_000.0);
        let _ = d.begins.each_mut().map(|b| *b = (b.0 + 260_000.0, b.1 + 260_000.0));
        d.clock += 4090.0;
        let (mut looks, mut worst, mut largest, mut was) = (std::collections::HashSet::new(), 0f32, 0f32, (d.to, d.sheet((1.0, 1.0), 1.0, 1.0)));
        for i in 0..75 * 240 {
            d.step(&Heard { parts: i / 1600, ..is(30.0 + i as f32 / 75.0) }, 1.0 / 75.0, 1.0);
            let s = d.sheet((1.0, 1.0), 1.0, 1.0);
            looks.insert(d.to);
            if d.to == was.0 {
                worst = worst.max((s[1][1] - was.1[1][1] - 1.0 / 75.0).abs());
            } else {
                // What goes on goes on where it was.
                worst = worst.max((s[22][3] - was.1[1][1] - 1.0 / 75.0).abs());
                assert!((s[22][2] - was.1[1][0]).abs() < 0.1, "{} {}", s[22][2], was.1[1][0]);
            }
            largest = largest.max(s[1][0].abs().max(s[1][1].abs()));
            was = (d.to, s);
        }
        println!("WEAR {} looks, off by {:.6} s at most, {largest:.0} at most", looks.len(), worst);
        assert!(looks.len() > 4 && worst < 0.0002 && largest < 400.0 && d.clock < 4096.0);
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
            assert!((0.58..0.85).contains(&(own / all)), "{set}: {:.2}", own / all);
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
        for l in (0..LOOKS.len()).filter(|l| room(*l)) {
            let set = (0..SETS).find(|s| of(*s, true).any(|x| x == l)).unwrap();
            let mut there = false;
            // There are many by now, so not every one comes on every evening; but what was there lately waits, and that is remembered.
            let mut d = Dj::new(l as u32);
            d.world = kind_of(l);
            for _ in 0..200 {
                d.anew(set);
                for i in 0..30 * 160 {
                    let t = i as f32 / 30.0;
                    d.step(&at(t, LOOKS[l].1), 1.0 / 30.0, (t > 10.0 && t < 150.0) as u8 as f32);
                    there |= d.to == l;
                    assert!(!room(d.to) || (10.0..150.1).contains(&t), "{} at {t}", LOOKS[d.to].0);
                }
                if there { break }
            }
            assert!(there, "{} never came", LOOKS[l].0);
        }
    }
    #[test]
    fn after_him_everything_is_as_it_was() {
        let mut d = Dj::new(4);
        d.anew(1);
        assert!(akin(1, d.to), "it begins with one of his");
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
        let all = show(45.0, |t| Heard { parts: (t > 28.1) as u32 + (t > 32.0) as u32, ..at(t, [0.52, 0.5, 0.35]) });
        assert!((all[0].0 - 28.1).abs() < 0.06 && all.len() == 1, "it sets out at once: {all:?}");
        let all = show(30.0, |t| Heard { drops: (t > 20.1) as u32, ..at(t, [0.52, 0.5, 0.35]) });
        assert!((all[0].0 - 20.1).abs() < 0.05, "a drop does not wait: {}", all[0].0);
    }
    /// Of those that suit a song about equally most have their turn before one comes again, and hardly ever two of a family in a row.
    #[test]
    fn there_is_always_something_new() {
        for (set, world) in (0..SETS).map(|s| (s, NORMAL)).chain([(0, GAMES), (0, ANIME)]) {
            for whole in [0.0, 1.0] {
                for is in [[0.2, 0.7, 0.7], [0.5, 0.6, 0.5], [0.85, 0.6, 0.35]] {
                    let (mut d, mut all) = (Dj::new(7), vec![]);
                    d.world = world;
                    d.anew(set);
                    for i in 0..75 * 1500 {
                        let t = i as f32 / 75.0;
                        d.step(&Heard { parts: (t / 21.0) as u32, ..at(t, is) }, 1.0 / 75.0, whole);
                        if t > 10.0 && all.last() != Some(&d.to) {
                            all.push(d.to);
                        }
                    }
                    let kinds = all.iter().collect::<std::collections::HashSet<_>>().len();
                    let again = (0..all.len()).filter_map(|i| all[i + 1..].iter().position(|x| *x == all[i])).min().unwrap_or(99);
                    let alike = all.windows(2).filter(|w| part(w[0]).family == part(w[1]).family).count();
                    println!("VARIETY {set}/{world} {whole} {is:?}: {kinds} looks in {} changes, the same again after {again}, alike {alike}", all.len());
                    assert!(kinds >= if world == NORMAL { 9 } else { 6 } && again >= 4 && (set > 0 || world != NORMAL || alike * 5 < all.len()), "{set}/{world} {whole} {is:?}: {kinds} {again} {alike}: {:?}", all.iter().map(|l| LOOKS[*l].0).collect::<Vec<_>>());
                }
            }
        }
    }
    /// On the whole screen flat ones and rooms share the time evenly, whatever the music is like.
    #[test]
    fn half_of_the_time_belongs_to_rooms() {
        for set in 0..SETS {
            let (mut sum, mut n) = (0.0, 0.0);
            for i in 0..15 {
                let is = [0.1 + 0.2 * (i % 5) as f32, 0.4 + 0.2 * (i / 5) as f32, 0.7 - 0.09 * (i % 5) as f32];
                let (mut d, mut deep) = (Dj::new(11 + i), 0);
                d.anew(set);
                for k in 0..50 * 900 {
                    let t = k as f32 / 50.0;
                    d.step(&Heard { parts: (t / 23.0) as u32, ..at(t, is) }, 0.02, 1.0);
                    deep += super::deep(d.to) as u32;
                }
                let share = deep as f32 / (50.0 * 900.0);
                (sum, n) = (sum + share, n + 1.0);
                assert!((0.25..0.75).contains(&share), "{set} {is:?}: {share:.2}");
            }
            println!("ROOMS {set}: {:.2} of the time", sum / n);
            assert!((0.42..0.60).contains(&(sum / n)), "{set}: {:.2}", sum / n);
        }
    }
    /// Songs that are about something get what goes with it, and still only what suits them.
    #[test]
    fn themes_come_for_their_songs() {
        for theme in [Family::India, Family::Game, Family::Anime] {
            let share = |t0: Option<Family>| {
                let mut n = 0;
                for i in 0..5 {
                    let is = [0.15 + 0.18 * i as f32, 0.7, 0.6 - 0.06 * i as f32];
                    let best = of(0, false).filter(|l| (LOOKS[*l].1[0] - is[0]).abs() <= FAR).map(|l| Dj::fits(l, is)).fold(f32::MAX, f32::min);
                    let mut d = Dj::new(21 + i);
                    (d.theme, d.world) = (t0, 3);
                    for k in 0..50 * 600 {
                        let t = k as f32 / 50.0;
                        d.step(&Heard { parts: (t / 23.0) as u32, ..at(t, is) }, 0.02, 0.0);
                        n += (part(d.to).family == theme) as u32;
                        assert!(t < 8.0 || Dj::fits(d.to, is) <= best + 2.0 * NEAR + 0.02 + THEME, "{} for {is:?}", LOOKS[d.to].0);
                    }
                }
                n as f32 / (5.0 * 50.0 * 600.0)
            };
            let (with, without) = (share(Some(theme)), share(None));
            println!("THEME {theme:?}: {with:.2}, otherwise {without:.2}");
            assert!((0.35..0.92).contains(&with) && with > 2.0 * without, "{theme:?}: {with:.2} {without:.2}");
        }
    }
    /// The greatest are kept for when the bass drops, and stay longer than the others.
    #[test]
    fn great_ones_come_with_a_drop_and_stay() {
        let (mut fell, mut usual) = (vec![], vec![]);
        for seed in 0..60 {
            let mut d = Dj::new(seed * 31 + 1);
            let mut was = 0;
            for i in 0..75 * 60 {
                let t = i as f32 / 75.0;
                let before = d.to;
                d.step(&Heard { drops: (t > 40.0) as u32, parts: (t / 13.0) as u32, ..at(t, [0.72, 0.6, 0.4]) }, 1.0 / 75.0, 1.0);
                if d.to != before {
                    if t > 40.0 && t < 40.1 { fell.push(part(d.to).wow) } else if t > 8.0 && t < 40.0 { usual.push(part(d.to).wow) }
                    was = i;
                }
            }
            assert!(was > 0);
        }
        let mean = |v: &[f32]| v.iter().sum::<f32>() / v.len() as f32;
        println!("WOW with a drop {:.2}, otherwise {:.2}", mean(&fell), mean(&usual));
        assert!(fell.len() > 50 && mean(&fell) > mean(&usual) + 0.08);
        let stays = |look: usize| {
            let mut d = Dj::new(1);
            (d.from, d.to) = (look, look);
            (0..).map(|i| i as f32 / 75.0).find(|t| { d.step(&at(*t, LOOKS[look].1), 1.0 / 75.0, 0.0); d.to != look }).unwrap()
        };
        let named = |n: &str| crate::cast::find(n).unwrap();
        assert!(stays(named("kaleido")) > stays(named("beams")), "{} {}", stays(named("kaleido")), stays(named("beams")));
    }
    /// A song that swings between hard and soft beats takes some looks along, one that does not never runs backwards; and on the
    /// whole it always goes on.
    #[test]
    fn it_sways_only_when_the_beat_does() {
        let run = |look: &str, soft: f32| {
            let mut d = Dj::new(5);
            let l = crate::cast::find(look).unwrap();
            let (mut back, mut quick, mut slow) = (0, 0.0f32, 9.0f32);
            for i in 0..75 * 60 {
                let t = i as f32 / 75.0;
                let was = d.run;
                let n = (t / 0.5) as u32;
                d.step(&Heard { kick: if n % 2 == 0 { 0.9 } else { soft }, bands: [0.6; BANDS], ..at(t, [0.6, 0.5, 0.5]) }, 1.0 / 75.0, 0.0);
                (d.from, d.to, d.mix, d.due) = (l, l, 1.0, None);
                let v = (d.run - was) as f32 * 75.0;
                back += (v < 0.0) as u32;
                if t > 10.0 { (quick, slow) = (quick.max(v), slow.min(v)); }
            }
            (back as f32 / (75.0 * 60.0), d.run as f32 / 60.0, quick, slow)
        };
        let (sways, still, drives) = (run("mandala", 0.35), run("mandala", 0.9), run("road", 0.35));
        println!("SWAY {sways:?}, even {still:?}, road {drives:?}");
        assert!((0.08..0.35).contains(&sways.0) && sways.1 > 0.25 && still.0 == 0.0 && drives.0 == 0.0);
        assert!(still.2 > 1.6 * still.3, "it hardly changes its speed with the beat: {still:?}");
    }
    /// What rushes past does so in bursts: after a while of full speed it goes at ease, and at a drop it is off again.
    #[test]
    fn rushing_is_for_moments() {
        let l = crate::cast::find("acid").unwrap();
        let mut d = Dj::new(5);
        let mut speed = vec![0.0f32; 40];
        for i in 0..75 * 40 {
            let t = i as f32 / 75.0;
            let was = d.run;
            d.step(&Heard { bands: [0.9; BANDS], drops: (t > 30.0) as u32, ..at(t, [0.9, 0.5, 0.5]) }, 1.0 / 75.0, 0.0);
            (d.from, d.to, d.mix, d.due) = (l, l, 1.0, None);
            speed[t as usize] += (d.run - was) as f32 / pace(l);
        }
        println!("RUSH {speed:.2?}");
        assert!(speed[3] > 1.25 * speed[25] && speed[31] > 1.3 * speed[25], "{speed:.2?}");
    }
    /// What nobody wants never comes, whatever the song, and what is there of it goes.
    #[test]
    fn only_what_is_wanted_is_shown() {
        for kind in [NORMAL, GAMES, ANIME, 3, GAMES, NORMAL] {
            for theme in [None, Some(Family::Game), Some(Family::Anime)] {
                let mut d = Dj::new(77 + kind as u32);
                d.world = (kind + 1) % 4;
                let (mut seen, mut was) = (std::collections::HashSet::new(), usize::MAX);
                d.theme = theme;
                for i in 0..75 * 700 {
                    let t = i as f32 / 75.0;
                    if i == 75 * 60 {
                        d.stay_with(kind);
                    }
                    d.step(&Heard { parts: (t / 14.0) as u32, ..at(t, [0.2 + 0.7 * (t / 90.0).fract(), 0.6, 0.5]) }, 1.0 / 75.0, 1.0);
                    let f = part(d.to).family;
                    assert!(t < 75.0 || match kind { NORMAL => !matches!(f, Family::Game | Family::Anime), GAMES => f == Family::Game, ANIME => f == Family::Anime, _ => true }, "{} at {t}", LOOKS[d.to].0);
                    if t > 75.0 && d.to != was {
                        was = d.to;
                        seen.insert(was);
                    }
                }
                // And hardly anything twice within ten minutes.
                assert!(seen.len() >= 12, "{kind}: {}", seen.len());
            }
        }
    }
    /// While a great moment is due nothing new begins, and all of it draws in; with it everything is let go.
    #[test]
    fn it_holds_its_breath_before_a_great_moment() {
        let mut held = 0;
        for seed in 0..30 {
            let mut d = Dj::new(seed * 31 + 5);
            let (mut was, mut slow, mut fast) = (0, 0.0, 0.0);
            for i in 0..75 * 50 {
                let t = i as f32 / 75.0;
                let due = if (30.0..36.0).contains(&t) { (t - 30.0) / 4.0 } else { 0.0 };
                // A new part right in the middle of it.
                d.step(&Heard { parts: (t > 33.0) as u32 + (t > 36.0) as u32, drops: (t > 36.0) as u32, tension: due.min(1.0), ..at(t, [0.6, 0.6, 0.5]) }, 1.0 / 75.0, 1.0);
                if (32.5..35.9).contains(&t) {
                    held += (d.to != was) as u32;
                    slow += d.rate * d.turn;
                }
                if (36.1..39.5).contains(&t) {
                    fast += d.rate * d.turn;
                }
                if t > 35.8 && t < 35.9 { assert!(d.sheet((16.0, 9.0), 1.0, 1.0)[5][3] > 0.8) }
                if t > 36.5 && t < 36.6 { assert!(d.sheet((16.0, 9.0), 1.0, 1.0)[5][3] < 0.05) }
                was = d.to;
            }
            assert!(fast > 1.6 * slow, "{slow} {fast}");
        }
        assert!(held <= 2, "{held} of 30 changed before it");
    }
    /// What comes may bring its own way with it, but nothing rushes in while the music is quiet.
    #[test]
    fn the_ways_go_with_what_comes_and_with_the_moment() {
        let (mut all, mut own) = (0, 0);
        for seed in 0..60 {
            for e in [0.1, 0.4, 0.7, 0.95] {
                let (mut d, mut last) = (Dj::new(seed * 7 + 1), 99);
                for i in 0..75 * 120 {
                    let t = i as f32 / 75.0;
                    let was = d.to;
                    d.step(&Heard { parts: (t / 15.0) as u32, ..at(t, [e, 0.6, 0.5]) }, 1.0 / 75.0, (seed % 2) as f32);
                    if d.to != was {
                        assert!(d.kind < WAYS && d.kind != last, "{} twice", d.kind);
                        assert!(e > 0.2 || !RUSHING.contains(&d.kind), "{} at {e}", d.kind);
                        last = d.kind;
                        all += 1;
                        own += (d.kind > 11) as u32;
                    }
                }
            }
        }
        println!("WAYS {own} of {all} belong to what they lead to");
        assert!((0.3..0.7).contains(&(own as f32 / all as f32)));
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
        let all = play(0, 60.0, |t| Heard { sure: 0.1, parts: (t > 28.0) as u32, beats: (t / 4.0) as u32 * 6 + hits.iter().filter(|h| **h <= t % 4.0).count() as u32, ..mood(t, 0.8, 0.5, 0.5) });
        let t = all.iter().find(|x| x.0 >= 28.0).unwrap().0;
        assert!((t - 28.3).abs() < 0.04, "{t}");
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
                        d.step(&Heard { parts: (t / 9.5) as u32, drops: (t >= when) as u32, ..mood(t, energy, 0.4 + 0.02 * (seed % 10) as f32, 0.6) }, 1.0 / 75.0, whole);
                        if t < when {
                            was = d.to;
                        }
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
                let v = (d.run - on) as f32 * 75.0;
                if i > 300 {
                    most = most.max((v - was).abs() / v);
                }
                if i == 300 {
                    from = d.run;
                }
                was = v;
            }
            ((d.run - from) as f32 / 6.0, most)
        };
        for look in [0, DEEP] {
            let ((slow, a), (fast, b)) = (speed(look, 0.1, 0.25), speed(look, 0.9, 0.9));
            println!("SPEED {look}: {slow:.2} to {fast:.2}, at most {:.0} and {:.0} percent from one picture to the next", a * 100.0, b * 100.0);
            assert!(fast > 5.0 * slow && a < 0.16 && b < 0.16, "{look}: {slow} {fast} {a} {b}");
        }
    }
    /// Hits that come quickly and unevenly, some of them known beforehand and some not. Nothing that has a size jumps from one
    /// picture to the next, and yet every hit can be seen at once.
    #[test]
    fn quick_beats_do_not_jitter() {
        for (what, every, energy) in [("rolls", 0.21f32, 0.9), ("fast", 0.33, 0.8), ("usual", 0.5, 0.5), ("slow", 0.9, 0.15)] {
            for rate in [60.0f32, 75.0, 150.0] {
                let mut d = Dj::new(5);
                let at = |n: u32| every * (n as f32 + 0.16 * (n as f32 * 2.4).sin());
                let (mut beats, mut was, mut most, mut turns, mut way, mut swing, mut low, mut late) = (0u32, 0f32, 0f32, 0, 0f32, 0f32, 1f32, 0f32);
                for i in 0..(30.0 * rate) as usize {
                    let t = i as f32 / rate;
                    // Heard fifty times a second.
                    let t50 = (t * 50.0).floor() / 50.0;
                    while at(beats + 1) <= t50 { beats += 1 }
                    let kick = 0.55 + 0.4 * ((beats * 7 % 5) as f32 / 4.0);
                    d.step(&Heard { beats, kick, every, phase: (t / every).fract(), bands: [0.4 + 0.5 * (-(t - at(beats)).max(0.0) * 9.0).exp(); BANDS], ..mood(t, energy, 0.5, 0.3) }, 1.0 / rate, 1.0);
                    let v = d.sheet((960.0, 540.0), 1.0, 1.0)[3][0];
                    if t > 10.0 {
                        let step = v - was;
                        most = most.max(step.abs() * rate / 75.0);
                        if step * way < 0.0 && step.abs() > 0.002 { turns += 1; if step < 0.0 { swing = swing.max(was - low); } else { low = was; } }
                        if step.abs() > 0.002 { way = step }
                        let since = t - at(beats);
                        if v > 0.5 && since < 0.2 && was <= 0.5 { late = late.max(since) }
                    }
                    was = v;
                }
                println!("JITTER {what} at {rate}: at most {most:.2} of its height in 1/75 s, turns {:.1} times a second ({:.1} hits), swings {swing:.2}, half way up after {:.0} ms", turns as f32 / 20.0, 1.0 / every, late * 1000.0);
                // What stands alone may be there at once.
                assert!(most < if every < 0.4 { 0.36 } else { 0.55 } && (what == "rolls" || late < 0.065), "{what} at {rate}: {most} {late}");
                assert!(what != "rolls" || swing < 0.6, "it trembles: {swing}");
            }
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
