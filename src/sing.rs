//! Hears when somebody sings, so that the words come with the voice. Who wrote down when each line is sung was off by up to a second
//! in every third song, and the player's clock may be off as well. A small net, which has learned from real songs when there is a
//! voice, tells that fifty times a second; where the lines fit best is how far they have to be moved.
use crate::ear::{between, Spectrum};
use std::collections::VecDeque;

// ---- Is there a voice? ----
/// It listens to so much of the sound, as often as this.
const RATE: f32 = 24_000.0;
const N: usize = 1024;
pub const STEP: usize = 480;
/// The parts of the sound, and how many of them belong together.
const K: usize = 24;
const P: usize = 8;
const IN: usize = K + P * 5;
const ONE: usize = 24;
const TWO: usize = 10;
const ALL: usize = (IN + 1) * ONE + (ONE + 1) * TWO + TWO + 1;
/// What it has learned, in parts of 4096.
static LEARNED: &[u8; 2 * ALL] = include_bytes!("sing.bin");

pub struct Voice {
    ratio: f32,
    part: f32,
    sum: (f32, f32, f32),
    /// The middle of the sound, where the singer stands, and the sides.
    rings: [Vec<f32>; 2],
    at: usize,
    new: usize,
    both: [Spectrum; 2],
    edges: [usize; K + 1],
    past: VecDeque<[f32; K]>,
    held: Vec<[f32; 7]>,
    turn: usize,
    mean: (f32, f32),
    weights: Vec<f32>,
}
impl Voice {
    pub fn new(rate: f32) -> Voice {
        let hz = RATE / N as f32;
        Voice {
            ratio: RATE / rate, part: 0.0, sum: (0.0, 0.0, 0.0), rings: [vec![0.0; N], vec![0.0; N]], at: 0, new: 0, both: [Spectrum::new(N), Spectrum::new(N)],
            edges: std::array::from_fn(|i| (110.0 * (9000f32 / 110.0).powf(i as f32 / K as f32) / hz).round() as usize), past: VecDeque::new(), held: vec![[0.0; 7]; N / 2], turn: 0, mean: (0.0, 0.0),
            weights: LEARNED.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 4096.0).collect(),
        }
    }
    /// One moment of the sound. Now and then it then knows how likely it is that somebody sings: above 0 rather yes.
    pub fn hear(&mut self, l: f32, r: f32) -> Option<f32> {
        self.sum = (self.sum.0 + (l + r) * 0.5, self.sum.1 + (l - r) * 0.5, self.sum.2 + 1.0);
        self.part += self.ratio;
        let mut told = None;
        while self.part >= 1.0 {
            self.part -= 1.0;
            let n = self.sum.2.max(1.0);
            (self.rings[0][self.at], self.rings[1][self.at]) = (self.sum.0 / n, self.sum.1 / n);
            (self.at, self.new) = ((self.at + 1) % N, self.new + 1);
            if self.part < 1.0 {
                self.sum = (0.0, 0.0, 0.0);
            }
            if self.new == STEP {
                self.new = 0;
                let x = self.look();
                told = Some(self.judge(&x));
            }
        }
        told
    }
    fn look(&mut self) -> [f32; IN] {
        let [mid, side] = &mut self.both;
        let (mid, side) = (mid.of(&self.rings[0], self.at), side.of(&self.rings[1], self.at));
        let (mut loud, mut centre, mut holds) = ([0f32; K], [0f32; K], [0f32; K]);
        for k in 0..K {
            let (mut a, mut c, mut h) = (0.0, 0.0, 0.0);
            for i in self.edges[k].max(1)..self.edges[k + 1].max(self.edges[k] + 1) {
                self.held[i][self.turn] = mid[i];
                let mut v = self.held[i];
                let middle = *v.select_nth_unstable_by(3, f32::total_cmp).1;
                a += mid[i] * mid[i];
                c += (mid[i] - side[i]).max(0.0).powi(2);
                h += middle.min(mid[i]).powi(2);
            }
            let log = |v: f32| (v + 1e-9).ln() * 0.5;
            loud[k] = log(a);
            (centre[k], holds[k]) = (log(c) - loud[k], log(h) - loud[k]);
        }
        self.turn = (self.turn + 1) % 7;
        let all = loud.iter().map(|v| v.exp()).sum::<f32>().max(1e-5).ln();
        self.mean.1 = (self.mean.1 + 1.0).min(250.0);
        self.mean.0 += (all - self.mean.0) / self.mean.1;
        let now = loud.map(|v| (v - self.mean.0 + 3.0).clamp(-5.0, 3.0));
        self.past.push_back(now);
        if self.past.len() > 21 {
            self.past.pop_front();
        }
        let pool = |v: &[f32; K], j: usize| (v[3 * j] + v[3 * j + 1] + v[3 * j + 2]) / 3.0;
        let back = |n: usize| self.past[self.past.len().saturating_sub(1 + n)];
        let (near, far, many) = (back(3), back(10), self.past.len() as f32);
        let mut o = [0f32; IN];
        for k in 0..K {
            o[k] = now[k] * 0.5;
        }
        for j in 0..P {
            let m = self.past.iter().map(|v| pool(v, j)).sum::<f32>() / many;
            let sways = (self.past.iter().map(|v| (pool(v, j) - m).powi(2)).sum::<f32>() / many).sqrt();
            o[K + j] = (pool(&now, j) - pool(&near, j)) * 0.7;
            o[K + P + j] = (pool(&now, j) - pool(&far, j)) * 0.5;
            o[K + 2 * P + j] = pool(&centre, j).clamp(-3.0, 0.0) + 0.5;
            o[K + 3 * P + j] = (pool(&holds, j).clamp(-2.0, 0.0) + 0.5) * 1.5;
            o[K + 4 * P + j] = sways * 1.5 - 0.5;
        }
        o
    }
    fn judge(&self, x: &[f32; IN]) -> f32 {
        let (one, rest) = self.weights.split_at((IN + 1) * ONE);
        let (two, last) = rest.split_at((ONE + 1) * TWO);
        let row = |w: &[f32], x: &[f32]| w[x.len()] + w.iter().zip(x).map(|(w, x)| w * x).sum::<f32>();
        let a: [f32; ONE] = std::array::from_fn(|j| row(&one[j * (IN + 1)..], x).tanh());
        let b: [f32; TWO] = std::array::from_fn(|j| row(&two[j * (ONE + 1)..], &a).tanh());
        row(last, &b).clamp(-4.6, 4.6)
    }
}
/// What was heard lies so far back when it is told: half of what is looked at.
pub const LAG: f32 = N as f32 / 2.0 / RATE;

// ---- Where do the lines belong? ----
/// A moment of the song, as it is kept.
const EVERY: f32 = STEP as f32 / RATE;
/// The lines may be off by so much either way, and are tried this far apart.
const FAR: f32 = 2.4;
const FINE: f32 = 0.04;
const TRIES: usize = (2.0 * FAR / FINE) as usize + 1;
/// What is known of a line: when it should begin, for how long somebody sings for certain, how long its words take, when the one
/// before is over, and when the next one begins.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sung {
    pub at: f32,
    pub long: f32,
    pub words: f32,
    pub before: f32,
    pub until: f32,
}
/// Follows one song, and finds out by how much its lines have to be moved.
#[derive(Default)]
pub struct Follow {
    lines: Vec<Sung>,
    /// What was heard at every moment of the song, in tenths; the lowest where nobody has listened yet.
    heard: Vec<i8>,
    /// How far they have to be moved, and how sure that is, 0 to 1.
    pub by: f32,
    pub sure: f32,
    /// What is done about it: this moves slowly, or lines would jump.
    now: f32,
    fresh: usize,
    hold: Hold,
}
const NEVER: i8 = i8::MIN;
impl Follow {
    /// `known` is what was found out when this song played before.
    pub fn new(lines: Vec<Sung>, known: Option<f32>) -> Follow {
        let by = known.unwrap_or(0.0).clamp(-FAR, FAR);
        Follow { lines, by, sure: if known.is_some() { 1.0 } else { 0.0 }, now: by, ..Default::default() }
    }
    /// How likely it is that somebody sang at this moment of the song.
    pub fn hear(&mut self, t: f32, voice: f32) {
        let i = (t / EVERY).round();
        if !(0.0..180_000.0).contains(&i) || self.lines.is_empty() {
            return;
        }
        let i = i as usize;
        if self.heard.len() <= i {
            self.heard.resize(i + 1, NEVER);
        }
        self.heard[i] = (voice * 10.0).clamp(-100.0, 100.0) as i8;
        self.fresh += 1;
        // Every two seconds is often enough for what takes a minute to know.
        if self.fresh >= 100 {
            self.fresh = 0;
            self.find();
        }
    }
    /// Where the lines fit best to what was heard so far.
    fn find(&mut self) {
        let Some(e) = self.evened() else { return };
        let mut sum = vec![(0f32, 0u32); e.len() + 1];
        for (i, v) in e.iter().enumerate() {
            sum[i + 1] = (sum[i].0 + v.unwrap_or(0.0), sum[i].1 + v.is_some() as u32);
        }
        let at = |t: f32| ((t / EVERY).round().max(0.0) as usize).min(e.len());
        // The mean of a while, if nearly all of it was heard.
        let over = |a: f32, b: f32| {
            let (a, b) = (at(a), at(b));
            let n = sum[b.max(a)].1 - sum[a].1;
            (n > 0 && n * 10 >= (b - a) as u32 * 9).then(|| (sum[b].0 - sum[a].0) / n as f32)
        };
        let mut fits = [0f32; TRIES];
        let mut many = 0;
        for l in &self.lines {
            let (sung, quiet) = (l.long.min(1.4), (l.at - l.before).clamp(0.12, 1.0));
            // Only lines that were heard wherever they may belong, or places nobody has heard yet would win.
            if over(l.at - FAR - quiet, l.at + FAR + sung).is_none() {
                continue;
            }
            many += 1;
            for (i, f) in fits.iter_mut().enumerate() {
                let t = l.at + i as f32 * FINE - FAR;
                let (Some(in_), Some(out), Some(start), Some(just)) = (over(t, t + sung), over(t - quiet, t), over(t, t + 0.35), over(t - quiet.min(0.3), t)) else { continue };
                *f += (in_.clamp(-1.0, 1.0) * sung.min(0.9) + (start - just).clamp(-1.0, 2.0) * 0.45 - out.max(-1.0) * quiet * 0.8) * 1.3;
            }
        }
        if many < 4 {
            return;
        }
        for (i, f) in fits.iter_mut().enumerate() {
            let d = i as f32 * FINE - FAR;
            *f -= d * d / (2.0 * 0.7 * 0.7);
        }
        let best = (0..TRIES).max_by(|a, b| fits[*a].total_cmp(&fits[*b])).unwrap_or(0);
        let next = (0..TRIES).filter(|i| i.abs_diff(best) > 8).map(|i| fits[i]).fold(f32::MIN, f32::max);
        let sure = between(fits[best] - next, 2.5, 6.0);
        let by = best as f32 * FINE - FAR;
        // What was known before stays until this knows better.
        if sure >= self.sure || (by - self.by).abs() < 0.13 {
            (self.by, self.sure) = (by, sure.max(self.sure));
        } else {
            self.sure *= 0.97;
        }
    }
    /// What was heard, so that half of the way between the quiet and the loud parts of this song means nothing.
    fn evened(&self) -> Option<Vec<Option<f32>>> {
        let n = self.heard.len();
        let smooth: Vec<Option<f32>> = (0..n).map(|i| {
            let (sum, n) = self.heard[i.saturating_sub(2)..(i + 3).min(n)].iter().filter(|v| **v != NEVER).fold((0.0, 0), |(s, n), v| (s + *v as f32 * 0.1, n + 1));
            (self.heard[i] != NEVER && n > 0).then(|| sum / n as f32)
        }).collect();
        let mut all: Vec<f32> = smooth.iter().flatten().copied().collect();
        if all.len() < 500 {
            return None;
        }
        all.sort_by(f32::total_cmp);
        let (a, b) = (all[all.len() / 8], all[all.len() * 7 / 8]);
        let (mid, wide) = (((a + b) * 0.5).clamp(-1.5, 1.5), ((b - a) * 0.5).max(0.6));
        Some(smooth.iter().map(|v| v.map(|v| ((v - mid) / wide * 1.1).clamp(-1.6, 1.6))).collect())
    }
    /// What the clock of the words says at this moment of the song, `dt` after the last time. It waits for the singer, and hurries
    /// after one who came early.
    pub fn clock(&mut self, t: f32, dt: f32) -> f32 {
        let to = self.by * self.sure;
        // Gently if it is only a little, quickly if the words are far from where they belong, but they neither leap nor run back.
        let far = (((to - self.now).abs() - 0.4) / 0.6).clamp(0.0, 1.0);
        self.now = if dt > 0.5 { to } else { self.now + (to - self.now).clamp(-(0.25 + 1.75 * far) * dt, (0.25 + 0.6 * far) * dt) };
        let t = t - self.now;
        let i = self.lines.partition_point(|l| l.at <= t + NEAR);
        let heard = |ago: f32| self.heard.get((((t + self.now - ago) / EVERY).max(0.0)) as usize).copied().filter(|v| *v != NEVER).map(|v| v as f32 * 0.1);
        let recent: Vec<f32> = (1..8).filter_map(|k| heard(LAG + 0.02 + k as f32 * EVERY)).collect();
        let voice = (recent.len() >= 4).then(|| recent.iter().take(4).sum::<f32>() / recent.len().min(4) as f32);
        self.hold.step(t, i.checked_sub(1).map(|i| (i, self.lines[i])), voice, dt)
    }
    /// By how much the lines are moved at this moment.
    pub fn moved(&self) -> f32 {
        self.now
    }
}
/// So much too early a line may come if the voice is there already, and so long it waits for it.
const NEAR: f32 = 0.30;
const WAITS: f32 = 0.45;
/// Waits at the beginning of a line until the voice is there, and in the middle of it while the singer draws breath.
#[derive(Default)]
struct Hold {
    line: usize,
    /// How far the words are behind (or ahead of) what was written down.
    off: f32,
    there: bool,
    quiet: f32,
}
impl Hold {
    fn step(&mut self, t: f32, now: Option<(usize, Sung)>, voice: Option<f32>, dt: f32) -> f32 {
        let (Some((i, l)), Some(v)) = (now, voice) else {
            self.off += (0.0 - self.off).clamp(-dt, dt);
            return t - self.off;
        };
        self.quiet = if v < 0.0 { self.quiet + dt } else { 0.0 };
        if i != self.line {
            // Who sings without a break gives no sign of where the line begins.
            (self.line, self.there) = (i, l.at - l.before < 0.22 || v > 0.0);
        }
        let since = t - l.at;
        // Whatever the last line was waiting for, this one begins in its own time.
        if since < 0.0 && self.off > 0.0 && since + 2.0 * dt >= 0.0 {
            self.off = 0.0;
        }
        if !self.there {
            if v > 0.35 {
                // Here it is: from now on the words keep this distance.
                self.there = true;
                self.off = since.clamp(-NEAR, WAITS);
            } else if since >= 0.0 {
                // It is time, and nobody sings. Time stands still at the door.
                self.off = since.min(WAITS);
                self.there = since >= WAITS;
            }
        }
        if self.there && since > 0.3 && since - self.off < l.words && self.quiet > 0.16 && self.off < (l.until - l.at - l.words - 0.2).min(0.9) {
            self.off += dt;
        } else if self.there && since > l.words * 0.5 {
            self.off += (0.0 - self.off).clamp(-0.10 * dt, 0.10 * dt);
        }
        // Before the voice has come the line stays shut, even if it is nearly time.
        if !self.there && since < 0.0 { t.min(l.at - 0.08) } else { t - self.off }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Lines that do not come evenly, as in songs.
    fn song() -> Vec<Sung> {
        let (mut at, mut all) = (6.0, vec![]);
        for i in 0..40 {
            let gap = [3.1, 2.4, 4.0, 2.7, 3.6, 5.3, 2.9][i * 5 % 7];
            let long = gap * [0.55, 0.7, 0.62][i % 3];
            all.push(Sung { at, long: long * 0.8, words: long, before: all.last().map_or(0.0, |b: &Sung| b.at + b.long), until: at + gap });
            at += gap;
        }
        all
    }
    /// Somebody sings every line, but so much later than it is written.
    fn voice(lines: &[Sung], late: f32, t: f32) -> f32 {
        let on = lines.iter().any(|l| (l.at + late..l.at + late + l.words).contains(&t));
        let wild = ((t * 91.7).sin() * 43758.5).fract() * 1.6;
        if on { 1.6 + wild } else { -1.8 + wild }
    }
    fn listened(late: f32, known: Option<f32>, until: f32) -> Follow {
        let all = song();
        let mut f = Follow::new(all.clone(), known);
        for i in 0..(until / EVERY) as usize {
            let t = i as f32 * EVERY;
            f.hear(t, voice(&all, late, t));
        }
        f
    }
    #[test]
    fn it_finds_how_late_the_lines_are() {
        for late in [-1.6, -0.5, 0.0, 0.35, 1.2] {
            let f = listened(late, None, 90.0);
            assert!((f.by - late).abs() < 0.15 && f.sure > 0.6, "{late}: {} {}", f.by, f.sure);
        }
        // What was wrong the last time is found out as well.
        let f = listened(0.8, Some(-0.4), 110.0);
        assert!((f.by - 0.8).abs() < 0.2, "{}", f.by);
    }
    #[test]
    fn it_leaves_them_alone_while_it_cannot_tell() {
        let mut f = Follow::new(song(), None);
        for i in 0..4000 {
            f.hear(i as f32 * EVERY, ((i as f32 * 12.9898).sin() * 43758.547).fract());
        }
        assert!(f.by.abs() * f.sure < 0.25, "{} {}", f.by, f.sure);
        // And nothing at all, or nonsense, does no harm.
        let mut none = Follow::new(vec![], None);
        none.hear(3.0, 1.0);
        assert_eq!(none.clock(5.0, 0.016), 5.0);
        for t in [f32::NAN, f32::INFINITY, -5.0, 1e12] {
            f.hear(t, f32::NAN);
            let _ = f.clock(t, 0.016);
        }
    }
    #[test]
    fn the_words_never_run_back_or_stand_still_for_long() {
        for late in [-0.6, 0.0, 0.7] {
            let all = song();
            let mut f = Follow::new(all.clone(), None);
            let (mut was, mut stood) = (0.0f32, 0.0f32);
            for i in 0..75 * 100 {
                let t = i as f32 / 75.0;
                if i % 3 != 0 {
                    f.hear(t - 0.03, voice(&all, late, t - 0.03));
                }
                let now = f.clock(t, 1.0 / 75.0);
                // A line that begins sooner than thought takes the words along, and never more than that.
                assert!(now - was < 1.0 && was - now < WAITS + NEAR + 0.1, "{late} at {t}: {was} to {now}");
                stood = if now - was < 0.001 { stood + 1.0 / 75.0 } else { 0.0 };
                assert!(stood < 2.5, "{late}: stands still at {t}");
                assert!((t - now - late * f.sure.min(1.0)).abs() < 2.6, "{late} at {t}: {now}");
                was = now;
            }
            assert!((was - (100.0 - late)).abs() < 0.9, "{late}: {was}");
        }
    }
    #[test]
    fn silence_is_nobody_singing() {
        let mut v = Voice::new(48_000.0);
        let mut told = vec![];
        for i in 0..48_000 * 3 {
            told.extend(v.hear(0.0, 0.0));
            if i > 48_000 * 2 {
                // Then a rumble as of a drum, far below any voice.
                told.extend(v.hear((i as f32 * 0.006).sin() * 0.3, (i as f32 * 0.006).sin() * 0.3));
            }
        }
        assert!((149..=230).contains(&told.len()) && told.iter().all(|v| v.is_finite()));
        assert!(told[60..95].iter().sum::<f32>() < 0.0, "{told:?}");
    }
}
