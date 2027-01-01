//! Understands music, from the sound alone: how much energy is in it, whether it is bright or dark, whether it flows or hits,
//! where the beat falls and will fall next, and when a new part of the song begins or the bass drops.
//!
//! No list of songs, words or genres. How loud a song was mastered or how lo-fi it was recorded says nothing about its mood,
//! so none of it goes by a single sign: fourteen of them are weighed by a small net (`brain.rs`) that has learned from real
//! songs, each also in a distorted and in a worn-out copy that had to give the same answer. What changes within a song is
//! measured against the song itself.
//!
//! The sound comes in 50 times a second; the finer look at it, for chords and tempo, is taken five times and twice a second.
use crate::brain;
use crate::focus::{levels, Focus, Quick, RANGES, VOICE};
use crate::swell::Swell;
use std::f32::consts::TAU;
use std::sync::Mutex;

pub const BANDS: usize = 5;
pub const BARS: usize = 24;
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Heard {
    /// How high each band stands, 0 to 1: five wide ones, and all of them finely.
    pub bands: [f32; BANDS],
    pub bars: [f32; BARS],
    /// Counts the beats, and how hard the last one was, 0 to 1.
    pub beats: u32,
    pub kick: f32,
    /// 0 is calm, 1 is fierce.
    pub energy: f32,
    /// 0 is dark, 1 is bright.
    pub warm: f32,
    /// 0 hits, 1 flows.
    pub flow: f32,
    /// How this moment compares with the rest of the song, -1 to 1.
    pub lift: f32,
    /// Seconds from beat to beat, where between two of them we are, and how sure that is, 0 to 1.
    pub every: f32,
    pub phase: f32,
    pub sure: f32,
    /// Count the new parts of the song, and the moments when everything sets in at once.
    pub parts: u32,
    pub drops: u32,
    /// How much a great moment is due, 0 to 1.
    pub tension: f32,
    /// How much the deep bass, the kick, the snare, the hats and the voice lead, all 0 while nothing does, see `focus.rs`.
    pub focus: [f32; RANGES],
}
impl Heard {
    pub const REST: Heard = Heard { bands: [0.0; BANDS], bars: [0.0; BARS], beats: 0, kick: 0.0, energy: 0.35, warm: 0.5, flow: 0.6, lift: 0.0, every: 0.5, phase: 0.0, sure: 0.0, parts: 0, drops: 0, tension: 0.0, focus: [0.0; RANGES] };
}
pub static HEARD: Mutex<Heard> = Mutex::new(Heard::REST);

/// What the swell has been told, to tune it by.
#[cfg(feature = "shots")]
pub static SWELLS: Mutex<Vec<f32>> = Mutex::new(Vec::new());
/// Where `v` lies between two marks, 0 to 1.
pub fn between(v: f32, from: f32, to: f32) -> f32 {
    ((v - from) / (to - from)).clamp(0.0, 1.0)
}
fn db(power: f32) -> f32 {
    10.0 * power.max(1e-12).log10()
}

/// How strong every frequency is. The tables and the room to work in are made once.
pub struct Spectrum {
    n: usize,
    window: Vec<f32>,
    turns: Vec<(f32, f32)>,
    re: Vec<f32>,
    im: Vec<f32>,
    pub mag: Vec<f32>,
}
impl Spectrum {
    pub fn new(n: usize) -> Spectrum {
        let at = |i: usize| TAU * i as f32 / n as f32;
        Spectrum { n, window: (0..n).map(|i| 0.5 - 0.5 * at(i).cos()).collect(), turns: (0..n / 2).map(|i| (at(i).cos(), -at(i).sin())).collect(), re: vec![0.0; n], im: vec![0.0; n], mag: vec![0.0; n / 2] }
    }
    /// Of a ring of `n` samples, the oldest of which is at `at`.
    pub fn of(&mut self, ring: &[f32], at: usize) -> &[f32] {
        let n = self.n;
        let bits = n.trailing_zeros();
        for i in 0..n {
            let j = i.reverse_bits() >> (usize::BITS - bits);
            self.re[j] = ring[(at + i) & (n - 1)] * self.window[i];
        }
        self.im.fill(0.0);
        let mut len = 2;
        while len <= n {
            let (half, step) = (len / 2, n / len);
            for s in (0..n).step_by(len) {
                for k in 0..half {
                    let ((c, d), a, b) = (self.turns[k * step], s + k, s + k + half);
                    let (tr, ti) = (self.re[b] * c - self.im[b] * d, self.re[b] * d + self.im[b] * c);
                    (self.re[b], self.im[b]) = (self.re[a] - tr, self.im[a] - ti);
                    self.re[a] += tr;
                    self.im[a] += ti;
                }
            }
            len <<= 1;
        }
        for i in 0..n / 2 {
            self.mag[i] = (self.re[i] * self.re[i] + self.im[i] * self.im[i]).sqrt() / (n as f32 / 4.0);
        }
        &self.mag
    }
}

pub const N: usize = 1024;
/// So far something has to rise against its loudest of the last seconds to be a beat.
const FAR: f32 = 0.21;
/// What was found out in every step, for as long as somebody wants to know. Levels only, never the sound.
#[cfg(feature = "shots")]
pub static TRACE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
/// Every fourth sample goes into the finer look, which so tells one note from the next.
const EVERY: usize = 4;
const FINE: usize = 4096;
const LOOK: f32 = 0.2;
/// Between two looks at the peaks, in seconds, and how many are kept.
const PEAK: f32 = 0.1;
const PEAKS: usize = 20;
/// The news of the last eight seconds, for the tempo.
const STEP: f32 = 0.02;
const NEWS: usize = 400;
/// What the song was like lately, twice a second for half a minute.
const PAGE: f32 = 0.5;
const PAGES: usize = 60;
const TALL: usize = 9;

/// What the signs are, in the order the net knows them.
pub const SIGNS: usize = 14 + 8 + 6 + 3;

pub struct Ear {
    fast: Spectrum,
    /// Takes the beats out of it. What kind of music it is is still judged by all of it. `all` leaves the singing in, for tests.
    drums: crate::drums::Drums,
    pub all: bool,
    /// How long ago the last beat was in all of it.
    any_since: f32,
    pub focus: Focus,
    quick: Quick,
    /// How hard the beats usually are here.
    hard: f32,
    fine: Spectrum,
    was: [f32; BARS],
    /// The loudest part lately: everything counts in relation to it.
    top: f32,
    /// How much new comes in on average: in the bass for the beat, over all, and in the treble.
    bass: f32,
    news: f32,
    high: f32,
    flat: f32,
    share: f32,
    centre: f32,
    hits: f32,
    /// The colour of the sound in eight parts, how much new there is in six, and in the range of the voice how often something
    /// new is said, how much it swells and falls, and how much it glides.
    colour: [f32; 8],
    stirs: [f32; 6],
    voice: (f32, f32, f32),
    said: (f32, f32, bool),
    /// Peak and power of the last two seconds.
    peaks: [(f32, f32); PEAKS],
    at: usize,
    now: (f32, f32, f32),
    // The finer look.
    low: Vec<f32>,
    low_at: usize,
    sum: (f32, usize),
    seen: Vec<f32>,
    tonal: f32,
    steady: f32,
    chords: [f32; 12],
    clear: f32,
    look: f32,
    // The tempo.
    env: [f32; NEWS],
    env_at: usize,
    step: (f32, f32),
    every: f32,
    phase: f32,
    sure: f32,
    tempo: f32,
    // The song so far.
    pages: Vec<[f32; TALL]>,
    page: ([f32; TALL], f32),
    usual: Option<f32>,
    lift: f32,
    parts: u32,
    drops: u32,
    since_part: f32,
    since_drop: f32,
    swell: Swell,
    resting: bool,
    novel: (f32, f32),
    heard: f32,
    since: f32,
    energy: f32,
    warm: f32,
    flow: f32,
    pub beats: u32,
    pub kick: f32,
}
impl Default for Ear {
    fn default() -> Ear {
        Ear {
            fast: Spectrum::new(N), all: false, drums: Default::default(), any_since: 1.0, focus: Default::default(), quick: Default::default(), hard: 0.6, fine: Spectrum::new(FINE), was: [0.0; BARS], top: 1e-4, bass: 0.0, news: 0.0, high: 0.0, flat: -22.0, share: 0.0, centre: 10.0, hits: 1.0, colour: [0.0; 8], stirs: [0.0; 6], voice: (3.0, 0.3, 0.1), said: (0.0, 0.0, false), peaks: [(0.0, 0.0); PEAKS], at: 0, now: (0.0, 0.0, 0.0),
            low: vec![0.0; FINE], low_at: 0, sum: (0.0, 0), seen: vec![], tonal: -20.0, steady: 0.8, chords: [0.0; 12], clear: 2.0, look: 0.0,
            env: [0.0; NEWS], env_at: 0, step: (0.0, 0.0), every: 0.5, phase: 0.0, sure: 0.0, tempo: 0.0,
            pages: vec![], page: ([0.0; TALL], 0.0), usual: None, lift: 0.0, parts: 0, drops: 0, since_part: 0.0, since_drop: 9.0, swell: Swell::default(), resting: false, novel: (0.0, 0.0), heard: 0.0, since: 1.0, energy: 0.35, warm: 0.5, flow: 0.6, beats: 0, kick: 0.0,
        }
    }
}
impl Ear {
    /// The same as `step`, but only listens for a hit, and tells whether there was one. Called as soon as there is any sound;
    /// what `step` finds out about it comes after.
    pub fn quick(&mut self, ring: &[f32], at: usize, new: usize, rate: f32) -> bool {
        let new = new.min(N);
        let hit = self.quick.step((N - new..N).map(|i| ring[(at + i) & (N - 1)]), rate, self.focus.leads) && self.since > 0.2;
        if hit {
            self.beats = self.beats.wrapping_add(1);
            // As hard as they are here, more or less: how hard this one is can only be told when it is over.
            (self.kick, self.since) = ((0.9 * self.hard).max(0.4), 0.0);
        }
        hit
    }
    /// `ring` holds the last `N` samples, the oldest at `at`; the last `new` of them have not been here before.
    pub fn step(&mut self, ring: &[f32], at: usize, new: usize, rate: f32) {
        let dt = new as f32 / rate;
        if new == 0 {
            return;
        }
        let (mut peak, mut power) = (0f32, 0f32);
        for i in N - new.min(N)..N {
            let v = ring[(at + i) & (N - 1)];
            (peak, power) = (peak.max(v.abs()), power + v * v);
            self.sum = (self.sum.0 + v, self.sum.1 + 1);
            if self.sum.1 == EVERY {
                self.low[self.low_at] = self.sum.0 / EVERY as f32;
                (self.low_at, self.sum) = ((self.low_at + 1) % FINE, (0.0, 0));
            }
        }
        let power = power / new.min(N) as f32;
        self.since += dt;
        self.any_since += dt;
        // The beat goes on in the pauses.
        self.phase = (self.phase + dt / self.every).fract();
        if peak < 1e-4 {
            self.was = [0.0; BARS];
            self.sure *= 1.0 - (dt / 2.0).min(1.0);
            return;
        }
        self.heard += dt;
        (self.since_part, self.since_drop) = (self.since_part + dt, self.since_drop + dt);
        let hz = rate / N as f32;
        let mag = self.fast.of(ring, at);
        let part = parts(mag, rate);
        let power_of = |r: std::ops::Range<usize>| db(part[r].iter().map(|m| m * m).sum());
        let (deep, bright) = (power_of(0..5), power_of(14..BARS));
        self.drums.step(mag, rate, dt, if self.all { 1.0 } else { self.focus.share[VOICE] });
        #[cfg(feature = "shots")]
        SWELLS.lock().unwrap().extend([deep, bright, db(power)]);
        let falls = self.swell.step(deep, bright, db(power), dt);
        let level = levels(|i| self.drums.both(i, mag), rate);
        self.top = part.iter().copied().fold(self.top * (1.0 - 0.08 * dt), f32::max).max(1e-6);
        let tall = part.map(|m| (1.0 + 60.0 * m / self.top).ln());
        let was = self.was;
        let fresh = |r: std::ops::Range<usize>| r.clone().map(|i| (tall[i] - was[i]).max(0.0)).sum::<f32>() / r.len() as f32;
        let (bass, all, high) = (fresh(0..7), fresh(0..BARS), fresh(16..BARS));
        self.was = tall;
        // A beat stands out from what has come lately, and two never lie closer together than a fifth of a second.
        let to = |v: &mut f32, now: f32, slow: f32| *v += (now - *v) * (dt / slow).min(1.0);
        let stands_out = |now: f32, usual: f32, since: f32| now > usual * 1.9 + 0.16 && since > 0.2;
        let hit = stands_out(bass, self.bass, self.any_since);
        if hit {
            self.any_since = 0.0;
        }
        to(&mut self.hits, if hit { 1.0 / dt } else { 0.0 }, 4.0);
        let (struck, usual, rises) = self.focus.step(level, dt, (self.parts, self.drops), self.drums.there);
        #[cfg(feature = "shots")]
        if let Some(t) = TRACE.lock().unwrap().as_mut() {
            let (jump, like) = self.drums.told();
            let row = [self.heard, self.beats as f32, self.kick, self.sure, self.every, self.phase, self.focus.leads.map_or(-1.0, |l| l as f32), like, self.drums.there, struck, usual, self.parts as f32, self.drops as f32, self.energy];
            let all = row.iter().chain(&level).chain(&self.focus.hits).chain(&part).copied().chain(parts(jump, rate));
            *t += &all.map(|v| format!("{v:.5}")).collect::<Vec<_>>().join(";");
            t.push('\n');
        }
        // A held bass wavers, and a low voice sways: that jumps as well, but not far.
        if stands_out(struck, usual, self.since) && rises > FAR {
            self.beats = self.beats.wrapping_add(1);
            self.kick = (between(struck - usual, 0.0, 1.1) * between(rises, 0.0, 0.5)).max(0.35);
            self.hard += (self.kick - self.hard) * 0.3;
            self.since = 0.0;
        } else if self.since < 0.07 && struck > usual * 1.9 + 0.16 {
            // It has been told already, and was harder than it seemed at first.
            let kick = between(struck - usual, 0.0, 1.1).max(0.35);
            self.hard += (kick - self.hard) * 0.3;
            self.kick = self.kick.max(kick);
        }
        to(&mut self.bass, bass, 0.9);
        to(&mut self.news, all, 2.5);
        to(&mut self.high, high, 2.5);
        for (i, v) in self.stirs.iter_mut().enumerate() {
            to(v, fresh(4 * i..4 * i + 4), 2.5);
        }
        let level: [f32; 8] = std::array::from_fn(|i| db(part[3 * i..3 * i + 3].iter().map(|m| m * m).sum()));
        let middle = level.iter().sum::<f32>() / 8.0;
        for (v, l) in self.colour.iter_mut().zip(level) {
            to(v, (l - middle).clamp(-40.0, 40.0), 3.0);
        }
        // Between 400 and 3500 Hz: words come quicker than notes, and shouting never lets up.
        let loud = tall[9..19].iter().sum::<f32>() / 10.0;
        let (fast, slow, up) = self.said;
        let (fast, slow) = (fast + (loud - fast) * (dt / 0.03).min(1.0), slow + (loud - slow) * (dt / 0.16).min(1.0));
        let now = if up { fast > slow - 0.04 } else { fast > slow + 0.10 };
        to(&mut self.voice.0, if now && !up { 1.0 / dt } else { 0.0 }, 4.0);
        to(&mut self.voice.1, (fast - slow).abs(), 3.0);
        to(&mut self.voice.2, (9..19).map(|i| (tall[i] - was[i]).abs()).sum::<f32>() / 10.0 - (9..19).map(|i| tall[i] - was[i]).sum::<f32>().abs() / 10.0, 3.0);
        self.said = (fast, slow, now);
        // How much like noise: the geometric mean against the arithmetic one.
        let bin = |f: f32| ((f / hz) as usize).clamp(1, N / 2 - 1);
        let (a, b) = (bin(180.0), bin(7000.0));
        let (ln, sum) = mag[a..b].iter().fold((0f32, 0f32), |(l, s), m| (l + (m * m + 1e-14).ln(), s + m * m));
        let n = (b - a) as f32;
        to(&mut self.flat, 4.343 * (ln / n - (sum / n + 1e-14).ln()), 2.0);
        let strong = |r: std::ops::Range<usize>| r.map(|i| part[i] * part[i]).sum::<f32>();
        to(&mut self.share, (db(strong(0..7)) - db(strong(7..18))).clamp(-30.0, 30.0), 3.0);
        let whole: f32 = part.iter().sum();
        to(&mut self.centre, part.iter().enumerate().map(|(i, m)| i as f32 * m).sum::<f32>() / whole.max(1e-9), 3.0);

        self.now = (self.now.0.max(peak), self.now.1 + power * dt, self.now.2 + dt);
        if self.now.2 >= PEAK {
            self.peaks[self.at] = (self.now.0, self.now.1 / self.now.2);
            self.at = (self.at + 1) % PEAKS;
            self.now = (0.0, 0.0, 0.0);
        }
        self.look += dt;
        if self.look >= LOOK {
            self.look = 0.0;
            self.chords(rate / EVERY as f32);
        }
        self.beat(all + bass, dt);
        if falls && self.since_drop > 8.0 {
            self.sets_in();
        }
        // And the bass going for good is a new part, whatever else goes on.
        if std::mem::replace(&mut self.resting, self.swell.rests()) != self.resting && self.resting && self.since_part > 9.0 {
            self.parts = self.parts.wrapping_add(1);
            self.since_part = 0.0;
        }
        self.book(&part, power, dt);
        self.judge(dt);
    }
    /// Nothing was handed over for a while: silence. The beat goes on in the pauses.
    pub fn idle(&mut self, dt: f32) {
        self.phase = (self.phase + dt / self.every).fract();
        self.was = [0.0; BARS];
        self.sure *= 1.0 - (dt / 2.0).min(1.0);
    }
    /// The finer look: chords, and how much of it stays from one moment to the next.
    fn chords(&mut self, rate: f32) {
        let hz = rate / FINE as f32;
        let mag = self.fine.of(&self.low, self.low_at);
        let (a, b) = ((100.0 / hz) as usize, ((3000.0 / hz) as usize).min(FINE / 2 - 2));
        let (ln, sum) = mag[a..b].iter().fold((0f32, 0f32), |(l, s), m| (l + (m * m + 1e-14).ln(), s + m * m));
        let n = (b - a) as f32;
        let k = 0.08;
        self.tonal += (4.343 * (ln / n - (sum / n + 1e-14).ln()) - self.tonal) * k;
        let now: Vec<f32> = mag[a..b].iter().map(|m| m.sqrt()).collect();
        if self.seen.len() == now.len() {
            let (ab, aa, bb) = now.iter().zip(&self.seen).fold((0f32, 1e-12f32, 1e-12f32), |(x, y, z), (p, q)| (x + p * q, y + p * p, z + q * q));
            self.steady += (ab / (aa * bb).sqrt() - self.steady) * k;
        }
        let mut chord = [0f32; 12];
        for i in a..((2000.0 / hz) as usize).min(b) {
            if mag[i] > mag[i - 1] && mag[i] >= mag[i + 1] {
                let note = 12.0 * (i as f32 * hz / 440.0).log2();
                chord[(note.round() as i32).rem_euclid(12) as usize] += mag[i];
            }
        }
        let most = chord.iter().copied().fold(1e-9, f32::max);
        self.clear += (most * 12.0 / chord.iter().sum::<f32>().max(1e-9) - self.clear) * k;
        self.chords.iter_mut().zip(chord).for_each(|(c, v)| *c += (v / most - *c) * 0.025);
        self.seen = now;
    }
    /// How much more it sounds like major than like minor.
    fn major(&self) -> f32 {
        // How well each note fits into the key of C, as listeners have rated it (Krumhansl and Kessler, 1982).
        const MAJOR: [f32; 12] = [6.35, 2.23, 3.48, 2.33, 4.38, 4.09, 2.52, 5.19, 2.39, 3.66, 2.29, 2.88];
        const MINOR: [f32; 12] = [6.33, 2.68, 3.52, 5.38, 2.60, 3.53, 2.54, 4.75, 3.98, 2.69, 3.34, 3.17];
        let mean = self.chords.iter().sum::<f32>() / 12.0;
        let best = |key: &[f32; 12]| {
            let m = key.iter().sum::<f32>() / 12.0;
            (0..12).map(|by| {
                let (ab, aa, bb) = (0..12).fold((0f32, 1e-9f32, 1e-9f32), |(x, y, z), i| {
                    let (p, q) = (self.chords[(i + by) % 12] - mean, key[i] - m);
                    (x + p * q, y + p * p, z + q * q)
                });
                ab / (aa * bb).sqrt()
            }).fold(-1.0, f32::max)
        };
        best(&MAJOR) - best(&MINOR)
    }
    /// The tempo, and where in it we are: so that things can swell with the beat instead of twitching after it.
    fn beat(&mut self, news: f32, dt: f32) {
        self.step = (self.step.0 + dt, self.step.1.max(news));
        while self.step.0 >= STEP {
            self.env[self.env_at] = self.step.1;
            self.env_at = (self.env_at + 1) % NEWS;
            self.step.0 -= STEP;
            if self.step.0 < STEP {
                self.step.1 = 0.0;
            }
        }
        self.tempo += dt;
        if self.tempo < 0.5 || self.heard < 3.0 {
            return;
        }
        self.tempo = 0.0;
        let mut e: Vec<f32> = (0..NEWS).map(|i| self.env[(self.env_at + i) % NEWS]).collect();
        let mean = e.iter().sum::<f32>() / NEWS as f32;
        e.iter_mut().for_each(|v| *v -= mean);
        let like = |lag: usize| e[lag..].iter().zip(&e).map(|(a, b)| a * b).sum::<f32>() / (NEWS - lag) as f32;
        let all = like(0).max(1e-9);
        const LONG: usize = 128;
        let lags: Vec<f32> = (0..LONG).map(|l| if l < 14 { 0.0 } else { like(l) / all }).collect();
        // People tap along about twice a second; half and double of it are the usual mistakes.
        let score = |l: usize| {
            let usual = ((l as f32 * STEP / 0.52).log2() / 0.75).powi(2);
            (lags[l] + if 2 * l + 1 < LONG { 0.6 * lags[2 * l - 1].max(lags[2 * l]).max(lags[2 * l + 1]) } else { 0.6 * lags[l] }) * (-0.5 * usual).exp()
        };
        let Some(best) = (15..62).max_by(|a, b| score(*a).total_cmp(&score(*b))) else { return };
        let had = ((self.every / STEP).round() as usize).clamp(15, 61);
        // It stays with what it has unless something else is clearly better.
        let near = (had.max(16) - 1..=had + 1).max_by(|a, b| score(*a).total_cmp(&score(*b))).unwrap_or(had);
        let pick = if score(best) > score(near) * 1.18 { best } else { near };
        let (l, m, r) = (lags[pick - 1], lags[pick], lags[pick + 1]);
        let bend = l - 2.0 * m + r;
        let off = if bend < -1e-6 { (0.5 * (l - r) / bend).clamp(-0.5, 0.5) } else { 0.0 };
        self.every = (pick as f32 + off) * STEP;
        self.sure += (between(m, 0.06, 0.4) - self.sure) * 0.35;
        // Where the beats lie: the comb that fits best, the newest teeth counting most.
        let period = self.every / STEP;
        let slots = period.round() as usize;
        let comb = |o: usize| (0..).map(|k| (k, NEWS as f32 - 1.0 - o as f32 - k as f32 * period)).take_while(|x| x.1 >= 1.0 && x.0 < 10).map(|(k, x)| {
            let i = x as usize;
            (e[i] + 0.5 * (e[i - 1] + e[(i + 1).min(NEWS - 1)])) * 0.88f32.powi(k)
        }).sum::<f32>();
        if let Some(o) = (0..slots).max_by(|a, b| comb(*a).total_cmp(&comb(*b))) {
            let is = o as f32 / period;
            let miss = (is - self.phase + 1.5).fract() - 0.5;
            self.phase = (self.phase + miss * if miss.abs() > 0.25 { 0.7 } else { 0.3 }).rem_euclid(1.0);
        }
    }
    /// Keeps a page of what the song is like, and notices when the next one reads differently.
    fn book(&mut self, part: &[f32; BARS], power: f32, dt: f32) {
        for (b, v) in self.page.0.iter_mut().zip((0..TALL - 1).map(|i| part[3 * i..3 * i + 3].iter().map(|m| m * m).sum::<f32>()).chain([power])) {
            *b += v * dt;
        }
        self.page.1 += dt;
        if self.page.1 < PAGE {
            return;
        }
        // What lies far below the rest is not heard, and must not count when it comes and goes.
        let page = self.page.0.map(|v| db(v / self.page.1));
        let floor = page[..TALL - 1].iter().copied().fold(-90.0, f32::max) - 32.0;
        let page = page.map(|v| v.max(floor));
        self.page = ([0.0; TALL], 0.0);
        if self.pages.len() == PAGES {
            self.pages.remove(0);
        }
        self.pages.push(page);
        let n = self.pages.len();
        let mean = |r: std::ops::Range<usize>, k: usize| self.pages[r.clone()].iter().map(|p| p[k]).sum::<f32>() / r.len() as f32;
        let loud = mean(n.saturating_sub(4)..n, TALL - 1);
        // What is usual for this song: its louder half, learned slowly.
        let usual = *self.usual.get_or_insert(loud);
        self.usual = Some(usual + (loud - usual) * if loud > usual { 0.06 } else { 0.012 });
        self.lift = ((loud - usual) / 7.0 + 0.1).clamp(-1.0, 1.0);
        if n < 14 {
            return;
        }
        let novel = (0..TALL).map(|k| (mean(n - 4..n, k) - mean(n - 14..n - 4, k)).abs().min(18.0)).sum::<f32>() / TALL as f32;
        // At the crest of it, not at its foot, and not every bar anew.
        let (before, last) = self.novel;
        self.novel = (last, novel);
        if last > 4.2 && last >= before && last >= novel && self.since_part > 9.0 {
            self.parts = self.parts.wrapping_add(1);
            self.since_part = 0.0;
        }
        let jump = |k: usize, from: usize| mean(n - 2..n, k) - mean(n - from..n - 2, k);
        if jump(TALL - 1, 8) > 5.0 && (jump(0, 8) > 7.0 || jump(1, 8) > 7.0) && self.since_drop > 8.0 {
            self.sets_in();
        }
    }
    /// The great moment is here.
    fn sets_in(&mut self) {
        self.drops = self.drops.wrapping_add(1);
        if self.since_part > 3.0 {
            self.parts = self.parts.wrapping_add(1);
        }
        (self.since_drop, self.since_part) = (0.0, 0.0);
    }
    pub fn signs(&self) -> [f32; SIGNS] {
        let peak = self.peaks.iter().map(|p| p.0).fold(1e-6, f32::max);
        let power = self.peaks.iter().map(|p| p.1).sum::<f32>() / PEAKS as f32;
        let each = self.peaks.map(|p| db(p.1).max(-70.0));
        let mean = each.iter().sum::<f32>() / PEAKS as f32;
        let swing = (each.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / PEAKS as f32).sqrt();
        let own = [self.flat, 20.0 * peak.log10() - db(power), self.news, self.bass, self.high, self.hits, self.tonal, self.steady, self.clear, self.centre, swing, self.share, 1.0 / self.every, self.major()];
        let mut all = own.into_iter().chain(self.colour).chain(self.stirs).chain([self.voice.0, self.voice.1, self.voice.2]);
        std::array::from_fn(|_| all.next().unwrap_or(0.0))
    }
    fn judge(&mut self, dt: f32) {
        let signs = self.signs();
        let [energy, warm] = brain::think(&signs);
        // A quiet passage is calmer than the rest of its song, and the great moment is fiercer.
        let energy = (energy + if self.lift < 0.0 { 0.42 } else { 0.25 } * self.lift).clamp(0.0, 1.0);
        let flow = between(self.steady, 0.74, 0.93) * 0.6 + between(self.news, 0.24, 0.08) * 0.4;
        // The first seconds count more, or every song would begin as the last one ended. Yet nothing is known at first, so
        // it begins gently: up is slower than down until enough has been heard.
        let slow = if self.heard < 4.0 { 1.4 } else { 2.4 };
        let k = (dt / if energy > self.energy && self.heard < 5.0 { slow * 1.6 } else { slow }).min(1.0);
        self.energy += (energy - self.energy) * k;
        self.warm += (warm - self.warm) * (dt / 5.0).min(1.0);
        self.flow += (flow - self.flow) * (dt / 3.0).min(1.0);
    }
    /// How strong every frequency was in the last step.
    pub fn mag(&self) -> &[f32] {
        &self.fast.mag
    }
    /// The same of what the light is to move with.
    pub fn moving(&self) -> &[f32] {
        self.drums.mag()
    }
    #[cfg(feature = "shots")]
    pub fn swell(&self) -> [f32; 4] {
        self.swell.told()
    }
    /// Another song has begun.
    pub fn anew(&mut self) {
        (self.heard, self.usual, self.since_part, self.novel) = (0.0, None, 0.0, (0.0, 0.0));
        self.pages.clear();
        self.swell = Swell::default();
        self.lift = 0.0;
        self.chords = [0.0; 12];
        self.energy = self.energy.min(0.45);
        self.parts = self.parts.wrapping_add(1);
        self.focus.anew();
    }
    /// Everything there is to say, except for the levels.
    pub fn tell(&self) -> Heard {
        Heard { focus: if self.focus.leads.is_some() { self.focus.share } else { [0.0; RANGES] }, beats: self.beats, kick: self.kick, energy: self.energy, warm: self.warm, flow: self.flow, lift: self.lift, every: self.every, phase: self.phase, sure: self.sure, parts: self.parts, drops: self.drops, tension: self.swell.tension, ..Heard::REST }
    }
}
/// The spectrum in so many parts, evenly spaced to the ear.
pub fn parts(mag: &[f32], rate: f32) -> [f32; BARS] {
    let hz = rate / 2.0 / mag.len() as f32;
    let bin = |i: usize| ((50.0 * 240f32.powf(i as f32 / BARS as f32) / hz) as usize).clamp(1, mag.len() - 1);
    std::array::from_fn(|i| {
        let (a, b) = (bin(i), bin(i + 1).max(bin(i) + 1));
        mag[a..b.min(mag.len())].iter().copied().fold(0.0, f32::max)
    })
}

/// Whole pieces heard from memory, for tests and for learning.
#[cfg(any(test, feature = "shots"))]
pub fn hear(pcm: &[f32], rate: f32, mut each: impl FnMut(f32, &Ear)) -> Ear {
    let (mut ear, hop) = (Ear::default(), (rate / 50.0) as usize);
    for (i, at) in (0..pcm.len().saturating_sub(N)).step_by(hop).enumerate() {
        ear.quick(&pcm[at..at + N], 0, hop, rate);
        ear.step(&pcm[at..at + N], 0, hop, rate);
        each((i + 1) as f32 * 0.02, &ear);
    }
    ear
}

#[cfg(test)]
pub mod tests {
    use super::*;
    pub fn made(long: f32, f: impl Fn(f32, &mut u32) -> f32) -> Vec<f32> {
        let mut seed = 7;
        (0..(long * 48000.0) as usize).map(|i| f(i as f32 / 48000.0, &mut seed)).collect()
    }
    pub fn noise(s: &mut u32) -> f32 {
        *s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        (*s >> 8) as f32 / (1 << 23) as f32 - 1.0
    }
    pub fn tone(t: f32, hz: f32) -> f32 {
        (TAU * (hz * t).fract()).sin()
    }
    pub fn plucked(t: f32, _: &mut u32) -> f32 {
        let (n, k) = ((t / 0.75) as usize, t % 0.75);
        let hz = [220.0, 277.2, 329.6, 440.0][n % 4];
        (tone(t, hz) + 0.3 * tone(t, hz * 2.0)) * 0.3 * (-3.0 * k).exp()
    }
    /// Chords through an amplifier that is turned up far too high, with drums.
    fn distorted(t: f32, s: &mut u32) -> f32 {
        let (k, h, n) = (t % 0.42, t % 0.105, (t / 0.21) as usize);
        let hz = [82.4, 82.4, 98.0, 82.4, 110.0, 82.4, 103.8, 98.0][n % 8];
        let chord = tone(t, hz) + tone(t, hz * 1.498) + tone(t, hz * 2.003) + 0.5 * tone(t, hz * 4.01);
        let guitar = (chord * 6.0 * (0.4 + 0.6 * (-6.0 * (t % 0.21)).exp())).tanh() * 0.5;
        let (kick, snare) = (tone(t, 58.0) * (-14.0 * k).exp(), noise(s) * (-18.0 * ((t + 0.21) % 0.42)).exp());
        ((guitar + kick + 0.7 * snare + 0.3 * noise(s) * (-45.0 * h).exp()) * 1.6).tanh() * 0.9
    }
    #[test]
    fn the_spectrum_finds_a_tone() {
        let mut s = Spectrum::new(N);
        let ring = made(0.03, |t, _| tone(t, 1500.0));
        let m = s.of(&ring[..N], 0);
        assert_eq!((0..N / 2).max_by(|a, b| m[*a].total_cmp(&m[*b])), Some(32));
        assert!((m[32] - 1.0).abs() < 0.02, "{}", m[32]);
    }
    /// Measured on real songs. How loud or how worn a recording is must not turn a calm one into a fierce one.
    #[test]
    fn calm_and_fierce_are_told_apart() {
        let (mut n, mut apart) = (0, 0f32);
        let mut clean = 0.0;
        for l in include_str!("signs.csv").lines().skip(1) {
            let c: Vec<&str> = l.split(';').collect();
            let signs: [f32; SIGNS] = std::array::from_fn(|i| c[3 + i].parse().unwrap());
            let [energy, _] = brain::think(&signs);
            assert!(if c[2] == "calm" { energy < 0.5 } else { energy > 0.5 }, "{} ({}) is {}: {energy}", c[0], c[1], c[2]);
            if c[1] == "clean" { clean = energy } else { apart = apart.max((energy - clean).abs()) }
            n += 1;
        }
        assert!(n >= 80 && apart < 0.25, "{n} {apart}");
        assert!(hear(&made(30.0, plucked), 48000.0, |_, _| ()).energy < 0.3);
    }
    #[test]
    fn the_volume_does_not_matter() {
        let loud = hear(&made(20.0, distorted), 48000.0, |_, _| ());
        let quiet = hear(&made(20.0, |t, s| distorted(t, s) * 0.03), 48000.0, |_, _| ());
        assert!((quiet.energy - loud.energy).abs() < 0.06, "{} {}", quiet.energy, loud.energy);
    }
    #[test]
    fn the_beat_is_known_beforehand() {
        for every in [0.42f32, 0.5, 0.632] {
            let song = made(24.0, |t, s| (tone(t, 60.0) + 0.4 * noise(s)) * (-9.0 * (t % every)).exp() * 0.6 + 0.05 * tone(t, 330.0));
            let (mut worst, mut beats, mut late) = (0f32, 0, 0f32);
            let e = hear(&song, 48000.0, |t, e| if t > 16.0 {
                // And each one is seen soon after it is heard.
                if std::mem::replace(&mut beats, e.beats) != e.beats && beats > 0 && t > 16.1 {
                    late = late.max(t % every);
                }
                let is = ((t + N as f32 / 48000.0) % every) / every;
                worst = worst.max(((e.phase - is + 1.5).fract() - 0.5).abs());
            });
            assert!((e.every - every).abs() < 0.02, "{every}: {}", e.every);
            assert!(late < 0.05, "{every}: {late} s late");
            assert!(worst < 0.2 && e.sure > 0.5, "{every}: off by {worst}, sure {}", e.sure);
        }
    }
    #[test]
    fn a_new_part_and_a_drop_are_noticed() {
        let song = made(40.0, |t, s| if t < 20.0 { plucked(t, s) * 0.4 } else { distorted(t, s) });
        let mut when = (0.0, 0.0);
        hear(&song, 48000.0, |t, e| {
            if e.drops == 1 && when.0 == 0.0 { when.0 = t }
            if e.parts == 1 && when.1 == 0.0 { when.1 = t }
        });
        assert!((20.0..22.0).contains(&when.0) && (20.0..23.5).contains(&when.1), "{when:?}");
        let e = hear(&made(40.0, distorted), 48000.0, |_, _| ());
        assert!(e.parts == 0 && e.drops == 0, "{} {}", e.parts, e.drops);
    }
    #[test]
    fn silence_changes_nothing() {
        let e = hear(&vec![0.0; 48000 * 5], 48000.0, |_, _| ());
        assert!(e.beats == 0 && e.sure == 0.0 && e.energy == 0.35);
    }
}
