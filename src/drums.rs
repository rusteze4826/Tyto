//! Takes the beats out of the sound and leaves the singing behind, so that the light moves with the drums and the bass alone.
//!
//! What is held stays at one height from one moment to the next; what is struck is there all at once, over the whole breadth of
//! the sound. A syllable also comes suddenly, but the treble does not jump with it, as it does with a drum. The low notes go by
//! untouched. Where nothing is struck for a while everything counts again, or quiet songs would stand still.
use crate::ear::{between, N};

/// So many moments are looked back on: long enough to know what is held, a fifth of a second.
const PAST: usize = 9;
const M: usize = N / 2;

pub struct Drums {
    past: Vec<[f32; PAST]>,
    at: usize,
    out: Vec<f32>,
    held: Vec<f32>,
    jump: Vec<f32>,
    /// The hardest jump of the treble lately, and how much the moment before was like a drum.
    top: f32,
    like: f32,
    /// How hard is struck lately, and how loud everything is.
    struck: f32,
    whole: f32,
    /// How sure it is that there are drums, 0 to 1.
    pub there: f32,
}
impl Default for Drums {
    fn default() -> Drums {
        Drums { past: vec![[0.0; PAST]; M], at: 0, out: vec![0.0; M], held: vec![0.0; M], jump: vec![0.0; M], top: 0.0, like: 0.0, struck: 0.0, whole: 0.0, there: 0.0 }
    }
}
fn middle<const K: usize>(mut v: [f32; K]) -> f32 {
    *v.select_nth_unstable_by(K / 2, f32::total_cmp).1
}
impl Drums {
    /// How strong every frequency is that belongs to the beat.
    /// So much of the singing stays in as `sung` says, 0 to 1.
    pub fn step(&mut self, mag: &[f32], rate: f32, dt: f32, sung: f32) -> &[f32] {
        let hz = rate / N as f32;
        let bin = |f: f32| ((f / hz) as usize).clamp(1, M - 1);
        for ((p, j), m) in self.past.iter_mut().zip(&mut self.jump).zip(mag) {
            p[self.at] = *m;
            *j = (m - 1.1 * middle(*p)).max(0.0);
        }
        self.at = (self.at + 1) % PAST;
        // The treble, against its hardest jump of the last seconds and against all that is to be heard.
        let (a, b) = (bin(4500.0), bin(12000.0));
        let mean = |v: &[f32]| v.iter().map(|x| x * x).sum::<f32>().sqrt();
        let (high, all) = (mean(&self.jump[a..b]), mean(&mag[1..b]));
        self.top = (self.top * (-dt / 4.0).exp()).max(high).max(0.02 * all).max(1e-6);
        // A syllable that comes together with a soft hat must not pass for a snare, so only the hardest count in full.
        let now = between(high / self.top, 0.12, 0.95);
        let like = now.max(self.like);
        // A window lies between two moments now and then.
        self.like = now * 0.5;
        let (mut struck, last) = (0f32, b);
        for i in 0..M {
            // What is struck is broad: a single line that jumps is a note.
            let near = middle::<7>(std::array::from_fn(|k| self.jump[(i + k).saturating_sub(3).min(M - 1)]));
            let hit = self.jump[i].min(1.5 * near) * like;
            let low = 1.0 - between(i as f32 * hz, 90.0, 170.0);
            if i > 0 && i < last {
                struck += (hit * (1.0 - low) + self.jump[i] * low).powi(2);
            }
            self.held[i] = (mag[i] - hit) * (1.0 - low);
            self.out[i] = mag[i] - self.held[i];
        }
        self.struck = (self.struck * (-dt / 3.0).exp()).max(struck.sqrt());
        self.whole = (self.whole * (-dt / 3.0).exp()).max(all);
        let sure = between(20.0 * (self.struck / self.whole.max(1e-9)).max(1e-6).log10(), -16.0, -9.0);
        self.there += (sure - self.there) * (dt / if sure > self.there { 0.6 } else { 2.5 }).min(1.0);
        let rest = (1.0 - self.there).max(sung);
        if rest > 0.0 {
            for (o, m) in self.out.iter_mut().zip(mag) {
                *o += (m - *o) * rest;
            }
        }
        &self.out
    }
    pub fn mag(&self) -> &[f32] {
        &self.out
    }
    /// What jumped, and how much like a drum that was, to write it down.
    #[cfg(feature = "shots")]
    pub fn told(&self) -> (&[f32], f32) {
        (&self.jump, self.like)
    }
    /// What was struck, and what is held: a voice, or a melody.
    pub fn both(&self, i: usize, mag: &[f32]) -> (f32, f32) {
        (mag[i] - self.held[i], self.held[i])
    }
}
