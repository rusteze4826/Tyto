//! The words of a song beside the player, line by line, as somebody sings them: the one that is sung stands still near the top and
//! its words light up one after the other, those before and after it fade away with the distance. A click on a line goes there.
use crate::words::{Line, Lines};
use smooth_compose::glass::{fade, go};
use smooth_compose::parts::glide;
use smooth_compose::*;
use smooth_motion::Spring;
use smooth_shapes::color::{Color, Palette};
use smooth_shapes::{rect, Rect};
use std::rc::Rc;
use std::time::Duration;
use windows::core::*;
use windows::UI::Composition::*;
use windows_numerics::{Vector2, Vector3};

/// How large it is, and the letters.
pub const WIDE: f32 = 300.0;
pub const HIGH: f32 = 296.0;
const SIZE: f32 = 19.0;
const ROW: f32 = 25.0;
const GAP: f32 = 15.0;
/// Where the line that is sung begins, seen from the top.
const AT: f32 = 62.0;
/// So many lines are there at once.
const MANY: usize = 11;
/// How long it takes a word to light up.
const LIGHTS: f32 = 0.20;
/// What has not been sung yet, against what has.
const DIM: f32 = 0.40;

struct Row {
    layer: Layer,
    line: Option<usize>,
    /// Where it was sent, and how high it is.
    y: f32,
    high: f32,
    words: Vec<(Rect, String)>,
    /// How far it was painted: each word counts one.
    lit: f32,
}
pub struct Chorus {
    pub visual: ContainerVisual,
    rows: Vec<Row>,
    of: Lines,
    /// Which line is sung.
    now: Option<usize>,
    scale: f32,
    gfx: Rc<Gfx>,
}
/// How strong a line is, so far from the one that is sung.
fn there(far: isize) -> f32 {
    match far {
        0 => 1.0,
        1 => 0.42,
        2 => 0.34,
        3 => 0.26,
        4 => 0.18,
        5 => 0.10,
        -1 => 0.34,
        _ => 0.0,
    }
}
/// What the edge would cut is not there at all, and what comes close to it is faint.
fn clear(y: f32, high: f32) -> f32 {
    ((HIGH - 6.0 - y - high) / 30.0).clamp(0.0, 1.0) * ((y + 4.0) / 12.0).clamp(0.0, 1.0)
}
/// Whether it is written from right to left.
fn leftwards(w: &str) -> bool {
    w.chars().any(|c| matches!(c as u32, 0x590..=0x8FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFC))
}
/// Where each word goes, in rows as wide as there is room. What is wider than that by itself, as in scripts without spaces, is cut.
fn set(words: &[String], wide: f32, measure: impl Fn(&str) -> f32) -> (Vec<(Rect, String)>, f32) {
    let space = SIZE * 0.27;
    let (mut all, mut x, mut y): (Vec<(Rect, String)>, f32, f32) = (vec![], 0.0, 0.0);
    let right = words.iter().filter(|w| leftwards(w)).count() * 2 > words.len();
    for w in words {
        let mut rest = w.as_str();
        while !rest.is_empty() {
            let mut long = measure(rest);
            let mut cut = rest.len();
            if x > 0.0 && x + long > wide {
                (x, y) = (0.0, y + ROW);
            }
            while long > wide {
                // By as many letters as it is too long, and at least by one.
                let n = rest[..cut].chars().count();
                let keep = ((n as f32 * wide / long) as usize).clamp(1, n.saturating_sub(1).max(1));
                cut = rest.char_indices().nth(keep).map_or(rest.len(), |c| c.0);
                long = measure(&rest[..cut]);
                if keep == 1 {
                    break;
                }
            }
            all.push((rect(x, y, long.min(wide), ROW), rest[..cut].to_string()));
            x += long + space;
            rest = &rest[cut..];
        }
    }
    if right {
        for (r, _) in &mut all {
            r.x = wide - r.x - r.w;
        }
    }
    (all, y + ROW)
}
/// How many of its words are sung, `since` seconds after it began; the one that is being sung only in part.
fn lit(l: &Line, since: f32) -> f32 {
    l.words.iter().map(|w| ((since - w.0) / LIGHTS).clamp(0.0, 1.0)).sum()
}
impl Chorus {
    pub fn new(gfx: &Rc<Gfx>, scale: f32) -> Result<Chorus> {
        let c = &gfx.compositor;
        let visual = c.CreateContainerVisual()?;
        visual.SetSize(Vector2 { X: (WIDE + 20.0) * scale, Y: HIGH * scale })?;
        visual.SetClip(&c.CreateInsetClip()?)?;
        visual.SetOpacity(0.0)?;
        Ok(Chorus { visual, rows: vec![], of: Lines::default(), now: None, scale, gfx: gfx.clone() })
    }
    /// Another song, or none.
    pub fn wear(&mut self, of: &Lines) -> Result<()> {
        if !Lines::ptr_eq(&self.of, of) {
            self.of = of.clone();
            self.forget()?;
        }
        Ok(())
    }
    /// All of it is painted anew the next time.
    pub fn forget(&mut self) -> Result<()> {
        self.now = None;
        for r in self.rows.drain(..) {
            self.visual.Children()?.Remove(&r.layer.visual)?;
        }
        Ok(())
    }
    /// The line below a place, and where it is.
    pub fn at(&self, y: f32) -> Option<(usize, Rect)> {
        let r = self.rows.iter().find(|r| r.line.is_some() && !r.words.is_empty() && (r.y - GAP / 2.0..r.y + r.high + GAP / 2.0).contains(&y))?;
        let a = (r.y - 6.0).max(0.0);
        Some((r.line?, rect(-8.0, a, WIDE + 16.0, (r.y + r.high + 6.0).min(HIGH) - a)))
    }
    fn high(&self, i: usize) -> f32 {
        self.place(i).1
    }
    fn place(&self, i: usize) -> (Vec<(Rect, String)>, f32) {
        let words: Vec<String> = self.of.whole[i].words.iter().map(|w| w.1.clone()).collect();
        if words.is_empty() { (vec![], ROW) } else { set(&words, WIDE, |t| self.gfx.shared.measure(t, SIZE, 700, None).0) }
    }
    fn paint(r: &mut Row, l: &Line, k: f32, sung: bool, since: f32, pal: &Palette, s: f32) -> Result<()> {
        r.lit = k;
        let ink = |a: f32| pal.text.alpha(DIM + (1.0 - DIM) * a);
        // A little room on all sides: slanted letters lean out of their own width.
        r.layer.paint(WIDE + 20.0, r.high + 4.0, s, |p| {
            if r.words.is_empty() {
                // Three dots fill up until somebody sings again.
                let part = (since / l.long.max(0.1)).clamp(0.0, 1.0) * 3.0;
                for i in 0..3 {
                    let a = if sung { (part - i as f32).clamp(0.0, 1.0) } else { 0.0 };
                    p.circle(7.0 + 17.0 * i as f32, r.high / 2.0 + 1.0, 4.0 + 0.8 * a, ink(a));
                }
            }
            // A word that was cut in two counts as one.
            let n = l.words.len().max(1) as f32 / r.words.len().max(1) as f32;
            for (i, (at, w)) in r.words.iter().enumerate() {
                let a = if sung { ((k - i as f32 * n) / n).clamp(0.0, 1.0) } else { 1.0 };
                let color: Color = ink(a);
                p.text(w, rect(at.x, at.y, at.w + 8.0, ROW), TextStyle { size: SIZE, weight: 700, align: Align::Left, color, wrap: false });
            }
        })
    }
    /// Shows what is sung at this moment. Nothing moves and nothing is painted while nothing changes.
    pub fn show(&mut self, t: f32, pal: &Palette, on: Option<Spring>, time: Duration) -> Result<()> {
        if self.of.whole.is_empty() {
            return Ok(());
        }
        let of = self.of.clone();
        // The first line waits where it will be sung.
        let i = of.whole.partition_point(|l| l.at - crate::words::EARLY <= t);
        let (now, begun) = (i.saturating_sub(1), i > 0);
        let since = t - of.whole[now].at + crate::words::EARLY;
        let fresh = self.rows.is_empty();
        if self.now != Some(now) || fresh {
            self.now = Some(now);
            let lo = now.saturating_sub(3);
            let hi = (now + MANY - 4).min(of.whole.len() - 1);
            // Those that are too far away are free for others.
            for r in &mut self.rows {
                if r.line.is_some_and(|l| l < lo || l > hi) {
                    r.line = None;
                    fade(&r.layer.visual, None, 0.0, time, Duration::ZERO)?;
                }
            }
            let mut y = AT - (lo..now).map(|l| self.high(l) + GAP).sum::<f32>();
            for l in lo..=hi {
                let far = l as isize - now as isize;
                let k = if self.rows.iter().any(|r| r.line == Some(l)) {
                    self.rows.iter().position(|r| r.line == Some(l)).unwrap_or(0)
                } else {
                    let (words, high) = self.place(l);
                    let k = match self.rows.iter().position(|r| r.line.is_none()) {
                        Some(k) => k,
                        None => {
                            let layer = self.gfx.layer()?;
                            layer.visual.SetOpacity(0.0)?;
                            self.visual.Children()?.InsertAtTop(&layer.visual)?;
                            self.rows.push(Row { layer, line: None, y: 0.0, high: 0.0, words: vec![], lit: -1.0 });
                            self.rows.len() - 1
                        }
                    };
                    let r = &mut self.rows[k];
                    (r.line, r.words, r.high, r.y) = (Some(l), words, high, y);
                    Self::paint(r, &of.whole[l], 0.0, false, 0.0, pal, self.scale)?;
                    // It comes from where it would have been a line ago.
                    let from = if fresh { y } else { y + (self.high(now) + GAP) * if far >= 0 { 1.0 } else { -1.0 } };
                    r_move(&self.rows[k].layer.visual, from, self.scale, None)?;
                    k
                };
                let r = &mut self.rows[k];
                let high = r.high;
                r.y = y;
                r_move(&r.layer.visual, y, self.scale, on.filter(|_| !fresh))?;
                r.layer.visual.SetCenterPoint(Vector3 { X: 0.0, Y: high * self.scale / 2.0, Z: 0.0 })?;
                let large = if far == 0 { 1.0 } else { 0.94 };
                for n in [h!("Scale.X"), h!("Scale.Y")] {
                    go(&r.layer.visual, n, None, large, on.filter(|_| !fresh), Duration::ZERO)?;
                }
                fade(&r.layer.visual, None, there(far) * if far == 0 { 1.0 } else { clear(y, high) }, time, Duration::ZERO)?;
                if far != 0 && r.lit != 0.0 {
                    Self::paint(r, &of.whole[l], 0.0, false, 0.0, pal, self.scale)?;
                }
                y += high + GAP;
            }
            // Seen at once as it is now.
            if let Some(r) = self.rows.iter_mut().find(|r| r.line == Some(now)) {
                r.lit = -1.0;
            }
        }
        let l = &of.whole[now];
        let k = if !begun { 0.0 } else if l.words.is_empty() { (since / l.long.max(0.1)).clamp(0.0, 1.0) } else { lit(l, since) };
        if let Some(r) = self.rows.iter_mut().find(|r| r.line == Some(now)) {
            if (k - r.lit).abs() > if l.words.is_empty() { 0.008 } else { 0.06 } || k != r.lit && (k.fract() == 0.0) {
                Self::paint(r, l, k, true, since, pal, self.scale)?;
            }
        }
        Ok(())
    }
}
fn r_move(v: &SpriteVisual, y: f32, s: f32, on: Option<Spring>) -> Result<()> {
    glide(v, 0.0, (y * s).round(), on)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn words(t: &str) -> Vec<String> {
        t.split(' ').map(String::from).collect()
    }
    #[test]
    fn nothing_is_wider_than_there_is_room() {
        let ten = |t: &str| t.chars().count() as f32 * 10.0;
        let (a, high) = set(&words("one two three four five six"), 100.0, ten);
        assert!(a.iter().all(|(r, _)| r.x + r.w <= 100.0) && high > ROW * 2.0 && a.len() == 6, "{a:?}");
        // A whole line without a space, as in Japanese.
        let (a, _) = set(&words("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa b"), 100.0, ten);
        assert!(a.iter().all(|(r, _)| r.x + r.w <= 100.0), "{a:?}");
        assert_eq!(a.iter().map(|w| w.1.len()).sum::<usize>(), 37);
        // So narrow that not even a letter fits: it still comes to an end.
        assert_eq!(set(&words("abc"), 5.0, ten).0.len(), 3);
    }
    #[test]
    fn some_are_read_from_the_right() {
        let (a, _) = set(&words("\u{5d0}\u{5d1} \u{5d2}"), 100.0, |t| t.chars().count() as f32 * 10.0);
        assert!(a[0].0.x > a[1].0.x, "{a:?}");
    }
    #[test]
    fn words_light_up_one_after_the_other() {
        let l = Line { at: 0.0, long: 2.0, words: vec![(0.0, "a".into()), (1.0, "b".into())] };
        assert_eq!((lit(&l, 0.0), lit(&l, 0.5), lit(&l, 3.0)), (0.0, 1.0, 2.0));
        assert!((lit(&l, 1.1) - 1.5).abs() < 0.01);
    }
}
