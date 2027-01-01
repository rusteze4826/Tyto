//! Hears a great moment coming. Before one the bass goes, the highs climb and it gets louder; then the first blow of the bass
//! is it, and it can be told at once instead of when it has long set in. Where the bass goes and nothing climbs the song rests.

/// What the lows, the highs and all of it were like, in dB, over so long, in seconds.
const NEAR: f32 = 0.8;
const FAR: f32 = 6.0;
/// The bass is gone when it lies so far below what is usual for the song, and back when it is this close to it again, in dB.
const GONE: f32 = 9.0;
const BACK: f32 = 3.5;
/// It is back when it was there for so long, in seconds: one knock in between is none yet.
const STAYS: f32 = 0.05;
/// How long it has to be gone before its return is a great moment: when something climbs meanwhile, and when nothing does.
const CLIMBED: f32 = 1.4;
const RESTED: f32 = 5.0;
/// Or when all of it leaps up with the bass by so much, in dB, and that is nothing the song does all the time.
const LEAPT: f32 = 1.2;
const LEAP: f32 = 5.0;
/// How long a pause of the bass is remembered, in seconds, and how many make it nothing out of the ordinary.
const REMEMBERS: f32 = 22.0;
const OFTEN: f32 = 1.6;
/// From when on a song that has lost its bass is resting.
const RESTS: f32 = 3.0;

pub struct Swell {
    heard: f32,
    /// The lows as they are, held for a moment, and how they usually are where there are any.
    low: f32,
    usual: f32,
    /// The highs and all of it: lately, and before that.
    high: [f32; 2],
    all: [f32; 2],
    /// How loud it usually is.
    loud: f32,
    gone: f32,
    back: f32,
    /// The most it has climbed since the bass went.
    most: f32,
    /// How many pauses there were lately.
    pauses: f32,
    /// 0 to 1: how much a great moment is due.
    pub tension: f32,
}
impl Default for Swell {
    fn default() -> Swell {
        Swell { heard: 0.0, low: -90.0, usual: -90.0, high: [-90.0; 2], all: [-90.0; 2], loud: -90.0, gone: 0.0, back: 0.0, most: 0.0, pauses: 0.0, tension: 0.0 }
    }
}
impl Swell {
    /// `low`, `high` and `all`: how strong the bass, the highs and all of it are, in dB. Whether the great moment is now.
    pub fn step(&mut self, low: f32, high: f32, all: f32, dt: f32) -> bool {
        self.heard += dt;
        let to = |v: &mut f32, now: f32, slow: f32| *v += (now - *v) * (dt / slow).min(1.0);
        if self.heard < 1.5 {
            (self.low, self.usual, self.high, self.all, self.loud) = (low, low, [high; 2], [all; 2], all);
            return false;
        }
        // Between two kicks it does not count as gone.
        self.low = low.max(self.low - 13.0 * dt);
        for (is, v) in [(high, &mut self.high), (all, &mut self.all)] {
            to(&mut v[0], is, NEAR);
            to(&mut v[1], is, FAR);
        }
        let there = self.low > self.usual - GONE;
        // What is usual is learned from where there is bass, and hardly forgotten where there is none.
        let slow = if self.low > self.usual { 2.5 } else if there { 12.0 } else { 60.0 };
        to(&mut self.usual, self.low, slow);
        let slow = if self.all[0] > self.loud { 3.0 } else { 40.0 };
        to(&mut self.loud, self.all[0], slow);
        let climbs = ((self.high[0] - self.high[1]).max(self.all[0] - self.all[1]) - 0.8) / 4.0;
        let falls = ((self.all[1] - self.all[0]) / 4.0).clamp(0.0, 1.0);
        let mut now = false;
        self.pauses *= (-dt / REMEMBERS).exp();
        if there && low > self.usual - BACK && self.gone > 0.0 {
            self.back += dt;
            if self.back > STAYS {
                let long = if all - self.all[0] > LEAP && self.pauses < OFTEN { LEAPT } else if self.most > 0.3 { CLIMBED } else { RESTED };
                now = self.gone > long && all > self.loud - 2.5 && self.heard > 10.0;
                if self.gone > LEAPT {
                    self.pauses += 1.0;
                }
                (self.gone, self.most, self.back) = (0.0, 0.0, 0.0);
            }
        } else if !there {
            self.gone += dt;
            self.back = 0.0;
            if self.gone > 0.5 {
                self.most = self.most.max(climbs.min(1.0));
            }
        } else if self.back == 0.0 && self.gone > 0.0 {
            // A little of it, which is not yet the return.
            self.gone += dt;
        }
        let due = if self.gone > 0.6 { (0.35 + 0.9 * climbs.max(0.6 * self.most)).clamp(0.0, 1.0) * ((self.gone - 0.6) / 2.5).min(1.0) * (1.0 - falls) } else { 0.35 * climbs.clamp(0.0, 1.0) };
        let slow = if due > self.tension { 0.9 } else { 0.6 };
        to(&mut self.tension, due, slow);
        if now {
            self.tension = 0.0;
        }
        now
    }
    /// The bass has been gone for a while, and nothing is coming yet.
    pub fn rests(&self) -> bool {
        self.gone > RESTS && self.most < 0.3
    }
    #[cfg(feature = "shots")]
    pub fn told(&self) -> [f32; 4] {
        [self.low, self.usual, self.gone, self.most]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Kicks twice a second for as long as `bass` says, highs and all as given; when it was told, and the greatest tension before.
    fn play(seconds: f32, h: impl Fn(f32) -> (bool, f32, f32)) -> (Vec<f32>, f32) {
        let (mut s, mut all, mut most, dt) = (Swell::default(), vec![], 0f32, 0.02);
        for i in 0..(seconds / dt) as usize {
            let t = i as f32 * dt;
            let (bass, high, loud) = h(t);
            let low = if bass { -20.0 - 30.0 * (t % 0.5) } else { -60.0 };
            if s.step(low, high, loud, dt) { all.push(t) }
            most = most.max(s.tension);
        }
        (all, most)
    }
    #[test]
    fn the_first_blow_after_a_build_up_is_it() {
        let song = |t: f32| if (24.0..32.0).contains(&t) { (false, -46.0 + 1.6 * (t - 24.0), -30.0 + 1.0 * (t - 24.0)) } else { (true, -40.0, -20.0) };
        let (all, most) = play(60.0, song);
        assert!(all.len() == 1 && (32.0..32.15).contains(&all[0]) && most > 0.7, "{all:?} {most}");
    }
    #[test]
    fn a_steady_song_has_none() {
        let (all, most) = play(90.0, |t| (true, -40.0 + 1.5 * (t * 0.9).sin(), -20.0 + 1.0 * (t * 0.5).sin()));
        assert!(all.is_empty() && most < 0.2, "{all:?} {most}");
        // Nor has one whose bass comes only now and then.
        let (all, _) = play(90.0, |t| (t % 4.0 < 2.6, -40.0, -20.0));
        assert!(all.is_empty(), "{all:?}");
    }
    #[test]
    fn it_rests_where_nothing_climbs() {
        let mut s = Swell::default();
        for i in 0..2000 {
            let t = i as f32 * 0.02;
            s.step(if t < 25.0 { -20.0 - 30.0 * (t % 0.5) } else { -60.0 }, if t < 25.0 { -40.0 } else { -50.0 }, if t < 25.0 { -20.0 } else { -32.0 }, 0.02);
            assert!(!s.rests() || t > 28.0);
        }
        assert!(s.rests() && s.tension < 0.45, "{}", s.tension);
    }
}
