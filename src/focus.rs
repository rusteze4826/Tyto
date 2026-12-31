//! Which part of the music the light goes by: the deep bass, the kick, the snare, the hats, or the voice. The one that hits
//! hardest leads and the others step back, so that it moves with one thing and not a little with everything. It stays with what
//! it has until something else is clearly stronger or the song changes; after a drop most of all. The voice only leads where
//! the drums say little.
//!
//! And hears the hits at once: the spectrum looks at a fiftieth of a second at a time and is late by as much, so the leading part
//! is also followed sample by sample.
use crate::ear::{between, N};

pub const RANGES: usize = 5;
pub const VOICE: usize = 4;
/// From where to where each lies, in Hz.
const OF: [(f32, f32); RANGES] = [(20.0, 75.0), (75.0, 210.0), (900.0, 5500.0), (6500.0, 14000.0), (210.0, 3400.0)];
/// What leads takes a little of its neighbour along. While nothing stands out the low ones lead together.
const ALL: [f32; RANGES] = [0.43, 0.57, 0.0, 0.0, 0.0];
const LED: [[f32; RANGES]; RANGES] = [[0.8, 0.2, 0.0, 0.0, 0.0], [0.25, 0.75, 0.0, 0.0, 0.0], [0.0, 0.12, 0.88, 0.0, 0.0], [0.0, 0.0, 0.2, 0.8, 0.0], [0.0, 0.15, 0.0, 0.0, 0.85]];
/// The other drums always count a little as well: hard hits lie in all of them at once, and one that goes by a single range
/// alone misses those that land beside it. So much of all of them is mixed in, while a drum leads or nothing does, and while a
/// voice leads.
const DRUMS: [f32; RANGES] = [0.37, 0.35, 0.28, 0.0, 0.0];
const MIXED: (f32, f32) = (0.85, 0.5);
/// The body feels the low ones more, hats are there in nearly every song without being what it is about, and a voice swells
/// more than it hits.
const FELT: [f32; RANGES] = [1.2, 1.15, 1.1, 0.6, 0.65];
/// How much it counts how far a hit rises in its own range, against how loud it is in the whole.
const OWN: f32 = 0.25;
/// So much harder than what leads something else has to hit, for so long, and no change comes sooner than that after another.
const CLEARLY: f32 = 1.5;
const LONG: f32 = 3.0;
const SOONEST: f32 = 8.0;
/// From a hit until its height.
const SWELL: f32 = 0.07;
/// So long it listens to a new part before it decides anew.
const LISTENS: f32 = 1.4;

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[derive(Default)]
pub struct Focus {
    /// The loudest lately, and how loud each was the moment before.
    top: f32,
    was: [f32; RANGES],
    usual: [f32; RANGES],
    since: [f32; RANGES],
    /// How loud it was right before a hit, and at most since, as it is felt: twice as much is not twice as loud.
    from: [f32; RANGES],
    peak: [f32; RANGES],
    often: [f32; RANGES],
    /// How hard each has hit lately.
    pub hits: [f32; RANGES],
    /// What leads, if anything does, what is to lead from the next beat on, and how much each counts.
    pub leads: Option<usize>,
    next: Option<Option<usize>>,
    pub share: [f32; RANGES],
    /// How long it has led, how long something else has been better, and how long until the new part is known.
    held: f32,
    better: f32,
    news: Option<f32>,
    /// After a drop it stays until the next part.
    locked: bool,
    seen: (u32, u32),
    /// The loudest of each lately, and how loud it was in the last moments against that, as it is felt.
    most: [f32; RANGES],
    past: [[f32; RANGES]; 7],
}
impl Focus {
    /// `level`: how loud each is, see `levels`. Returns how hard is struck, how much is usual there, and how far it rises
    /// against its own loudest: each keeps its own measure all the time, so that no beat is lost when another one takes the lead.
    pub fn step(&mut self, level: [f32; RANGES], dt: f32, (parts, drops): (u32, u32), drums: f32) -> (f32, f32, f32) {
        if self.share == [0.0; RANGES] {
            self.share = ALL;
        }
        let was = std::mem::replace(&mut self.seen, (parts, drops));
        if was != self.seen {
            // What was before says little about what comes now.
            self.hits = self.hits.map(|h| 0.25 * h);
            self.locked = was.1 != drops || self.locked && self.held < LONG;
            self.news = Some(LISTENS);
        }
        let mut any = false;
        self.top = level.iter().copied().fold(self.top * (1.0 - 0.08 * dt), f32::max).max(1e-6);
        let high = level.map(|l| (1.0 + 60.0 * l / self.top).ln());
        let was = std::mem::replace(&mut self.was, high);
        let now: [f32; RANGES] = std::array::from_fn(|r| (high[r] - was[r]).max(0.0));
        let usual = self.usual;
        let own: [f32; RANGES] = std::array::from_fn(|r| {
            self.most[r] = (self.most[r] * (-dt / 6.0).exp()).max(level[r]).max(1e-6);
            (level[r] / self.most[r]).sqrt()
        });
        // Deep notes that sound together throb. That only comes back to where it was a moment ago, and a hit goes beyond.
        let rises: [f32; RANGES] = std::array::from_fn(|r| {
            let p = |i: std::ops::Range<usize>| self.past[i].iter().map(move |p| p[r]);
            (own[r] - if r == 0 { p(0..5).fold(0.0, f32::max) } else { p(4..7).fold(1.0, f32::min) }).max(0.0)
        });
        let throbs = self.past[..5].iter().map(|p| p[0]).fold(0.0, f32::max) * (self.most[0] / self.top).sqrt();
        self.past.rotate_left(1);
        self.past[6] = own;
        let felt = level.map(|l| (l / self.top).sqrt());
        let mut before = was.map(|h| ((h.exp() - 1.0) / 60.0).max(0.0).sqrt());
        before[0] = before[0].max(throbs);
        for r in 0..RANGES {
            let was = self.since[r];
            self.since[r] += dt;
            // How hard it was is known when it is at its height.
            if was < SWELL && self.peak[r] > 0.0 {
                self.peak[r] = self.peak[r].max(felt[r]);
                if self.since[r] >= SWELL {
                    // The deep bass and the kick lie so close together that each is heard in the other: the louder one is meant.
                    let more = if r < 2 { lerp(0.45, 1.0, between(high[r] - high[1 - r], -0.5, 0.0)) } else { 1.0 };
                    // And one that is clear in its own place says more than a loud one that hardly differs from what is around it.
                    let clear = (self.top / self.most[r]).powf(0.5 * OWN);
                    let size = ((self.peak[r] - self.from[r]) * clear).clamp(0.0, 1.0) * FELT[r] * more;
                    // Where there are drums the light is theirs, however loud somebody sings above them.
                    let size = if r == VOICE { size * lerp(1.0, 0.5, drums) } else { size };
                    // Hard ones count, not many ones.
                    self.hits[r] += size * size * self.often[r];
                    self.peak[r] = 0.0;
                }
            }
            self.hits[r] *= (-dt / 4.0).exp();
            if now[r] > self.usual[r] * 1.9 + 0.16 && self.since[r] > 0.12 {
                (self.from[r], self.peak[r], self.often[r]) = (before[r], felt[r], (self.since[r] / 0.5).min(1.0));
                self.since[r] = 0.0;
                any |= self.share[r] > 0.4;
            }
            self.usual[r] += (now[r] - self.usual[r]) * (dt / 0.9).min(1.0);
        }
        self.held += dt;
        let best = (0..RANGES).max_by(|a, b| self.hits[*a].total_cmp(&self.hits[*b])).unwrap_or(0);
        let is = self.leads.map_or(0.6 * self.hits[best], |l| self.hits[l]);
        let there = self.hits[best] > 0.35;
        let wish = match &mut self.news {
            Some(left) => {
                *left -= dt;
                (*left <= 0.0).then(|| {
                    // With a drop it is the bass that drops, if there is any to speak of.
                    let low = if self.hits[0] >= self.hits[1] { 0 } else { 1 };
                    let led = if self.locked && self.hits[low] > 0.5 * self.hits[best] { low } else { best };
                    self.news = None;
                    (there && self.leads.is_none_or(|l| self.hits[led] > 1.15 * self.hits[l] || self.locked)).then_some(led)
                }).flatten()
            }
            None => {
                let clearly = there && Some(best) != self.leads && self.hits[best] > CLEARLY * is * if self.locked { 2.0 } else { 1.0 } && !(self.locked && best == VOICE);
                self.better = if clearly { self.better + dt } else { 0.0 };
                (self.better > LONG && (self.held > SOONEST || self.leads.is_none())).then_some(best)
            }
        };
        if let Some(w) = wish.filter(|w| Some(*w) != self.leads) {
            (self.next, self.better) = (Some(Some(w)), 0.0);
        }
        // Everything has gone quiet: then nothing leads.
        if self.hits.iter().sum::<f32>() < 0.05 && self.leads.is_some() && self.news.is_none() {
            self.next = Some(None);
        }
        if self.next.is_some() && (any || now.iter().all(|v| *v < 0.05)) {
            (self.leads, self.held) = (self.next.take().flatten(), 0.0);
        }
        let to = self.leads.map_or(ALL, |l| LED[l]);
        for (s, t) in self.share.iter_mut().zip(to) {
            *s += (t - *s) * (1.0 - (-dt / 0.22).exp());
        }
        let mixed = if self.leads == Some(VOICE) { MIXED.1 } else { MIXED.0 };
        let all = |v: [f32; RANGES]| (0..RANGES).map(|r| v[r] * lerp(self.share[r], DRUMS[r], mixed)).sum();
        (all(now), all(usual), all(rises))
    }
    pub fn anew(&mut self) {
        (self.hits, self.leads, self.next, self.news, self.locked) = ([0.0; RANGES], None, None, Some(2.5), false);
    }
}

/// How loud each of them is: what was struck, and for the voice what is held.
pub fn levels(both: impl Fn(usize) -> (f32, f32), rate: f32) -> [f32; RANGES] {
    let bin = |hz: f32| ((hz * N as f32 / rate).round() as usize).clamp(1, N / 2);
    std::array::from_fn(|r| (bin(OF[r].0)..bin(OF[r].1)).map(|i| if r == VOICE { both(i).1 } else { both(i).0 }).map(|v| v * v).sum::<f32>().sqrt())
}

/// Follows the low notes and the treble sample by sample.
#[derive(Default)]
pub struct Quick {
    low: [f32; 2],
    high: [f32; 2],
    /// How far each swings now, how far lately, and at most.
    swing: [f32; 2],
    slow: [f32; 2],
    top: [f32; 2],
    since: f32,
}
impl Quick {
    /// Whether anything is struck within these.
    pub fn step(&mut self, new: impl Iterator<Item = f32>, rate: f32, led: Option<usize>) -> bool {
        // 120 Hz twice, and what lies above 4000.
        let (a, b) = (1.0 - (-754.0 / rate).exp(), 1.0 - (-25000.0 / rate).exp());
        let (fall, slow, top) = ((-1.0 / (0.028 * rate)).exp(), 1.0 - (-1.0 / (0.11 * rate)).exp(), (-1.0 / (4.0 * rate)).exp());
        let mut hit = false;
        // A voice swells: there is no moment to catch.
        let i = match led { Some(0 | 1) | None => 0, Some(VOICE) => 2, _ => 1 };
        for v in new {
            self.low[0] += (v - self.low[0]) * a;
            self.low[1] += (self.low[0] - self.low[1]) * a;
            self.high[0] += (v - self.high[0]) * b;
            let d = v - self.high[0];
            self.high[1] += (d - self.high[1]) * b;
            let now = [self.low[1], d - self.high[1]];
            for i in 0..2 {
                self.swing[i] = (self.swing[i] * fall).max(now[i].abs());
                self.top[i] = (self.top[i] * top).max(self.swing[i]).max(1e-4);
            }
            self.since += 1.0 / rate;
            if i < 2 && self.since > 0.2 && self.swing[i] > 3.0 * self.slow[i] + 0.10 * self.top[i] && self.swing[i] > 0.6 * self.top[i] {
                (hit, self.since) = (true, 0.0);
            }
            for i in 0..2 {
                self.slow[i] += (self.swing[i] - self.slow[i]) * slow;
            }
        }
        hit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ear::{tests::{made, noise, tone}, Ear, N};
    /// Noise around so many Hz.
    fn crisp(t: f32, hz: f32) -> f32 {
        noise(&mut ((t * 3200.0) as u32).wrapping_mul(2_654_435_761)) * tone(t, hz)
    }
    /// A deep bass, a kick, a snare and hats, each as loud as is wished, at 120 beats a minute.
    pub fn kit(t: f32, [deep, kick, snare, hats]: [f32; 4]) -> f32 {
        let (k, h) = (t % 0.5, t % 0.25);
        let eight = tone(t, 45.0) * (k / 0.004).min(1.0) * (-5.0 * k).exp();
        let thud = tone(k, 95.0 + 90.0 * (-40.0 * k).exp()) * (-22.0 * k).exp();
        // A snare has nothing below 200 Hz.
        let rattle = crisp(t, 2600.0) * (-22.0 * ((t + 0.5) % 1.0)).exp();
        deep * eight + kick * thud + snare * rattle + hats * crisp(t, 9500.0) * (-70.0 * h).exp()
    }
    fn leads(pcm: &[f32]) -> Vec<Option<usize>> {
        let (mut ear, mut out) = (Ear::default(), vec![]);
        for (i, at) in (0..pcm.len() - N).step_by(960).enumerate() {
            ear.step(&pcm[at..at + N], 0, 960, 48000.0);
            if i % 50 == 49 { out.push(ear.focus.leads) }
        }
        out
    }
    #[test]
    fn what_hits_hardest_leads() {
        for (what, mix, is) in [("deep bass", [0.8, 0.1, 0.05, 0.03], vec![0]), ("kick", [0.0, 0.7, 0.05, 0.02], vec![1]), ("snare", [0.0, 0.05, 0.7, 0.03], vec![2]), ("hats", [0.0, 0.0, 0.0, 0.5], vec![3]), ("all of it", [0.3, 0.5, 0.3, 0.1], vec![0, 1])] {
            let all = leads(&made(14.0, |t, _| kit(t, mix)));
            println!("FOCUS {what}: {all:?}");
            assert!(all[8..].iter().all(|l| l.is_some_and(|l| is.contains(&l))), "{what}: {all:?}");
        }
    }
    /// A voice above drums leaves the lead to them; where there are hardly any it takes it.
    #[test]
    fn the_voice_leads_where_the_drums_do_not() {
        use crate::media::tests::sung;
        for (what, drums, voice) in [("over drums", 1.0, 0.5), ("almost alone", 0.03, 1.0)] {
            let all = leads(&made(16.0, |t, s| drums * kit(t, [0.2, 0.6, 0.3, 0.05]) + voice * sung(t, 230.0, s)));
            println!("FOCUS a voice {what}: {all:?}");
            assert!(all[9..].iter().all(|l| l.is_some_and(|l| (l == VOICE) == (what == "almost alone"))), "{what}: {all:?}");
        }
    }
    /// Snares, and then the bass drops: from there on it is the bass, although the snares go on.
    #[test]
    fn after_a_drop_it_is_the_bass_and_stays() {
        let all = leads(&made(44.0, |t, _| if t < 20.0 { 0.25 * kit(t, [0.0, 0.05, 0.5, 0.1]) } else { kit(t, [0.9, 0.3, 0.35, 0.1]) }));
        println!("FOCUS drop: {all:?}");
        assert!(all[12..19].iter().all(|l| *l == Some(2)) && all[24..].iter().all(|l| *l == all[24] && matches!(l, Some(0 | 1))), "{all:?}");
    }
    /// From the moment something is struck until half of the jump is drawn, in thousandths of a second: 10 of them to a parcel of
    /// sound, as Windows hands it over, and pictures at the pace of the screen.
    fn delays(pcm: &[f32], hits: &[f32], quick: bool, fps: f32) -> Vec<f32> {
        let (mut ear, mut d, mut h) = (Ear::default(), crate::dj::Dj::new(3), crate::ear::Heard::REST);
        let (mut t, mut shown, mut line) = (0.0f32, 0.0f32, vec![]);
        for i in 1.. {
            let end = N + i * 480;
            if end > pcm.len() { break }
            t += 0.01;
            let ring = &pcm[end - N..end];
            if quick && ear.quick(ring, 0, 480, 48000.0) { (h.beats, h.kick) = (ear.beats, ear.kick) }
            if i % 2 == 0 {
                ear.step(ring, 0, 960, 48000.0);
                h = crate::ear::Heard { bands: h.bands, ..ear.tell() };
            }
            while shown + 1.0 / fps <= t {
                shown += 1.0 / fps;
                d.step(&h, 1.0 / fps, 0.0);
                line.push((shown + N as f32 / 48000.0, d.bump));
            }
        }
        hits.iter().filter_map(|at| {
            let near: Vec<_> = line.iter().filter(|p| p.0 > at - 0.06 && p.0 < at + 0.2).collect();
            let low = near.iter().filter(|p| p.0 < *at + 0.02).map(|p| p.1).fold(9.0, f32::min);
            let top = near.iter().map(|p| p.1).fold(0.0, f32::max);
            (top > low + 0.15).then(|| near.iter().skip_while(|p| p.1 > low + 0.001).find(|p| p.1 >= (low + top) / 2.0).map(|p| (p.0 - at) * 1000.0)).flatten()
        }).collect()
    }
    #[test]
    fn it_is_there_with_the_beat() {
        let steady: Vec<f32> = (0..60).map(|i| i as f32 * 0.5).collect();
        let song = made(30.0, |t, _| kit(t, [0.3, 0.6, 0.3, 0.05]));
        // And where nobody can know when the next one comes.
        let (mut odd, mut at, mut seed) = (vec![], 1.0f32, 9u32);
        while at < 29.0 { odd.push(at); at += 0.55 + 0.5 * noise(&mut seed).abs(); }
        let hits = odd.clone();
        let loose = made(30.0, move |t, s| { let k = t - hits.iter().rev().find(|h| **h <= t).copied().unwrap_or(-9.0); 0.7 * tone(k, 60.0 + 60.0 * (-30.0 * k).exp()) * (-11.0 * k).exp() + 0.2 * noise(s) * (-60.0 * k).exp() });
        let told = |v: &[f32]| { let mut v = v.to_vec(); v.sort_by(f32::total_cmp); (v.len(), v[v.len() / 10], v[v.len() / 2], v[v.len() * 9 / 10]) };
        for fps in [60.0, 75.0, 165.0] {
            let (a, b, c) = (told(&delays(&song, &steady[24..58], true, fps)), told(&delays(&loose, &odd[4..], true, fps)), told(&delays(&loose, &odd[4..], false, fps)));
            println!("DELAY at {fps} Hz: steady {a:.0?}, by surprise {b:.0?}, without the quick ear {c:.0?} (how many, early, usual, late; ms)");
            assert!(a.0 > 28 && a.1 > -30.0 && a.2.abs() < 13.0 && a.3 < 28.0, "steady {a:?}");
            assert!(b.0 * 10 > odd[4..].len() * 8 && b.2 < 34.0 && b.3 < 45.0 && b.2 <= c.2, "by surprise {b:?} {c:?}");
        }
    }
    /// Another one takes the lead, and not a single beat goes missing meanwhile.
    #[test]
    fn no_beat_is_lost_when_the_lead_changes() {
        let song = made(40.0, |t, _| if t < 20.0 { kit(t, [0.0, 0.7, 0.05, 0.0]) } else { kit(t, [0.0, 0.10, 0.0, 0.0]) + 0.7 * crisp(t, 2600.0) * (-22.0 * (t % 0.5)).exp() });
        let (mut ear, mut last, mut far, mut led) = (Ear::default(), (0, 0.0f32), 0.0f32, vec![]);
        for (i, at) in (0..song.len() - N).step_by(960).enumerate() {
            let t = i as f32 * 0.02;
            ear.quick(&song[at..at + N], 0, 960, 48000.0);
            ear.step(&song[at..at + N], 0, 960, 48000.0);
            if last.0 != ear.beats {
                if t > 6.0 { far = far.max(t - last.1) }
                last = (ear.beats, t);
            }
            if led.last() != Some(&ear.focus.leads) { led.push(ear.focus.leads) }
        }
        println!("FOCUS changes {led:?}, the longest without a beat {far:.2} s");
        assert!(led.contains(&Some(1)) && led.last() == Some(&Some(2)) && far < 0.62, "{led:?} {far}");
    }
    /// Someone rapping: a low voice, five or six syllables a second and never quite in time, some with a sharp S at the end.
    fn rapped(t: f32, s: &mut u32, sharp: f32) -> f32 {
        let n = (t * 5.6) as u32;
        let odd = |k: u32| (n.wrapping_mul(2_654_435_761).wrapping_add(k * 7919) >> 7) as f32 % 1000.0 / 1000.0;
        let k = t - (n as f32 + 0.35 * odd(1)) / 5.6;
        if k < 0.0 { return 0.0 }
        let hz = 105.0 + 50.0 * odd(2);
        let open = (k / 0.018).min(1.0) * between(0.125 - k, 0.0, 0.04);
        let voice = (1..18).map(|h| { let f = hz * h as f32; tone(k, f) * ((-((f - 500.0 - 300.0 * odd(3)) / 350.0).powi(2)).exp() + 0.35 * (-((f - 1700.0) / 500.0).powi(2)).exp() + 0.22) }).sum::<f32>() * 0.4;
        let (e, hiss) = (k - 0.09, noise(s));
        voice * open + if odd(4) < 0.45 && e > 0.0 { sharp * hiss * tone(t, 7000.0) * (e / 0.02).min(1.0) * between(0.075 - e, 0.0, 0.03) } else { 0.0 }
    }
    /// How many beats there are that nobody struck, how many of the struck ones are missing, both in hundredths, and how much of all
    /// the movement is false.
    fn honest(pcm: &[f32], low: &[f32], high: &[f32]) -> (f32, f32, f32) {
        let (mut ear, mut last, mut told, mut led) = (Ear::default(), 0, vec![], [0; RANGES + 1]);
        for at in (0..pcm.len() - N).step_by(960) {
            let t = (at + N) as f32 / 48000.0;
            ear.quick(&pcm[at..at + N], 0, 960, 48000.0);
            ear.step(&pcm[at..at + N], 0, 960, 48000.0);
            if std::mem::replace(&mut last, ear.beats) != ear.beats { told.push((t, ear.kick)) } else if let Some(l) = told.last_mut().filter(|l| t - l.0 < 0.07) { l.1 = l.1.max(ear.kick) }
            led[ear.focus.leads.unwrap_or(RANGES)] += 1;
        }
        println!("HONEST led by deep, kick, snare, hats, voice, none: {led:?}, {} beats", told.len());
        told.retain(|b| b.0 > 6.0);
        let near = |t: f32, all: &[f32]| all.iter().any(|h| t > h - 0.005 && t < h + 0.075);
        let wrong: Vec<_> = told.iter().filter(|b| !near(b.0, low) && !near(b.0, high)).collect();
        // Only what leads has to be complete.
        let should: Vec<_> = if led[2] > led[0] + led[1] { high } else { low }.iter().filter(|h| **h > 6.0 && **h < pcm.len() as f32 / 48000.0 - 0.1).collect();
        let gone = should.iter().filter(|h| !told.iter().any(|b| b.0 > **h - 0.005 && b.0 < **h + 0.075)).count();
        (100.0 * wrong.len() as f32 / told.len().max(1) as f32, 100.0 * gone as f32 / should.len() as f32, 100.0 * wrong.iter().map(|b| b.1).sum::<f32>() / told.iter().map(|b| b.1).sum::<f32>().max(1e-6))
    }
    /// A held bass that wavers, a low voice and sharp sounds above the drums: only the drums are beats.
    #[test]
    fn only_what_is_struck_is_a_beat() {
        const BAR: f32 = 1.76;
        let (kicks, snares) = ([0.0, 0.66, 1.1], [0.44, 1.32]);
        let when = |of: &[f32]| (0..14).flat_map(|b| of.iter().map(move |h| b as f32 * BAR + h)).collect::<Vec<f32>>();
        let (low, high) = (when(&kicks), when(&snares));
        let since = |t: f32, of: &[f32]| { let k = t % BAR; of.iter().rev().find(|h| **h <= k).map_or(k + BAR - of[of.len() - 1], |h| k - h) };
        let drums = |t: f32, held: f32| {
            let (k, s) = (since(t, &kicks), since(t, &snares));
            // The bass is as long as the pause and slides a little.
            let bass = tone(k, 48.0 - 5.0 * k) * (k / 0.004).min(1.0) * (-(3.0 - 2.2 * held) * k).exp();
            let thud = tone(k, 70.0 + 90.0 * (-45.0 * k).exp()) * (-20.0 * k).exp();
            0.55 * bass + 0.5 * thud + 0.45 * crisp(t, 2600.0) * (-20.0 * s).exp() + 0.10 * crisp(t, 9500.0) * (-70.0 * (t % 0.22)).exp()
        };
        let waver = |t: f32| 0.16 * tone(t, 61.0) + 0.14 * tone(t, 73.4) + 0.12 * tone(t, 98.0);
        let mut bad = vec![];
        for (what, held, voice, sharp, more, loud) in [("drums alone", 0.0, 0.0, 0.0, 0.0, 0.8), ("held bass", 1.0, 0.0, 0.0, 1.0, 0.8), ("a low voice", 0.0, 0.3, 0.0, 0.0, 0.8), ("sharp sounds", 0.0, 0.3, 0.5, 0.0, 0.8), ("a very loud voice", 0.0, 0.5, 0.5, 0.0, 0.8), ("all of it", 1.0, 0.3, 0.4, 1.0, 0.8), ("all of it, far too loud", 1.0, 0.3, 0.4, 1.0, 2.4)] {
            let (wrong, gone, part) = honest(&made(24.0, |t, s| ((drums(t, held) + voice * rapped(t, s, sharp) + more * waver(t)) * loud).tanh() * 0.9), &low, &high);
            println!("HONEST {what}: {wrong:.0} % false beats, {part:.0} % of the movement; {gone:.0} % of the hits missing");
            // Where the snare leads, a loud voice can hardly be told from it when both come together with a hat.
            if part > if voice > 0.0 { 42.0 } else { 2.0 } || gone > if voice > 0.0 { 35.0 } else { 2.0 } { bad.push(what) }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }
    /// Real songs, as measured: who leads, and how many beats a second there are.
    #[test]
    fn songs_again() {
        let Ok(files) = std::env::var("TYTO_SONGS") else { return };
        for f in files.split(',') {
            let (mut focus, mut was, mut old, mut new, mut since, mut n, mut at) = (Focus::default(), 0.0f32, String::new(), String::new(), 1.0f32, 0, 0);
            let sign = |l: Option<usize>| l.map_or('-', |l| ['D', 'K', 'S', 'H', 'V'][l]);
            let text = std::fs::read_to_string(f).unwrap();
            let rows: Vec<Vec<f32>> = text.lines().map(|l| l.split(';').map(|v| v.parse().unwrap()).collect()).collect();
            let (mut before, mut times) = (0, String::new());
            for r in &rows {
                let dt = if was > 0.0 { r[0] - was } else { 0.02 };
                was = r[0];
                since += dt;
                let (struck, usual, rises) = focus.step(std::array::from_fn(|i| r[14 + i]), dt, (r[11] as u32, r[12] as u32), r[8]);
                if struck > usual * 1.9 + 0.16 && since > 0.2 && rises > 0.2 { (since, n) = (0.0, n + 1); times += &format!(" {was:.2}") }
                at += 1;
                if at % 50 == 0 { old.push(sign((r[6] >= 0.0).then_some(r[6] as usize))); new.push(sign(focus.leads)); }
                before = r[1] as i32;
            }
            let long = was - rows[0][0];
            println!("TIMES {f}{times}");
            println!("SONG {} {:.2} beats a second, before {:.2}\n   before {old}\n   now    {new}", f.rsplit(['/', '\\']).next().unwrap(), n as f32 / long, (before as f32 - rows[0][1]) / long);
        }
    }
    #[test]
    fn it_does_not_waver() {
        let all = leads(&made(60.0, |t, _| kit(t, [0.3, 0.4, 0.4, 0.1])));
        let changes = all[6..].windows(2).filter(|w| w[0] != w[1]).count();
        println!("FOCUS even: {all:?}");
        assert!(changes <= 1, "{all:?}");
    }
}
