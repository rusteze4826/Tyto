//! How far the song is, as a thick bar to hold on to. After the sliders of ColorOS 17: a full pill without a knob, its light
//! end where the song is, a soft light that chases along it, and a ripple when the song stops, goes on or changes. It swells
//! under the pointer and gives a little when it is pulled past its end.
//!
//! Its origin is the left end of its middle line, so it grows to both sides.
use smooth_compose::glass::{go, put, ui_color};
use smooth_compose::*;
use smooth_motion::Spring;
use smooth_shapes::color::{Color, Palette};
use smooth_shapes::rect;
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;
use windows::core::*;
use windows::UI::Composition::*;
use windows_numerics::{Vector2, Vector3};

/// How thick it is in peace, below the pointer and in the hand.
pub const THICK: [f32; 3] = [10.0, 14.0, 18.0];
/// How far it gives.
const GIVE: f32 = 7.0;
/// Seconds from one light to the next.
const CHASE: f32 = 3.2;

/// A white picture whose strength is given for every place, both ways from 0 to 1.
pub fn soft(gfx: &Rc<Gfx>, (w, h): (u32, u32), a: impl Fn(f32, f32) -> f32) -> Result<Layer> {
    let mut px = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            px.extend([(a((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32).clamp(0.0, 1.0) * 255.0).round() as u8; 4]);
        }
    }
    let (b, l) = (Bitmap::new(w, h, px), gfx.layer()?);
    l.paint(w as f32, h as f32, 1.0, |p| p.image(&b, p.area(), 0.0, 1.0))?;
    l.stretch()?;
    Ok(l)
}
fn round(x: f32, y: f32) -> f32 {
    let far = ((x * 2.0 - 1.0).powi(2) + (y * 2.0 - 1.0).powi(2)).min(1.0);
    (1.0 - far).powi(2)
}
/// 74 as 1:14.
pub fn clock(s: f64) -> String {
    let s = s.max(0.0) as u64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}
/// How far something pulled `by` too far follows: less and less.
fn give(by: f32) -> f32 {
    GIVE * (1.0 - (-by.abs() / 60.0).exp()) * by.signum()
}

pub struct Slider {
    pub visual: ContainerVisual,
    /// Length and thickness, where the song is, how far it is pulled, where the light is, how strong it is, and the beat.
    props: CompositionPropertySet,
    stops: [CompositionColorGradientStop; 2],
    ripple: SpriteVisual,
    times: Layer,
    said: String,
    scale: f32,
    pub wide: f32,
    _soft: [Layer; 2],
}
impl Slider {
    pub fn new(gfx: &Rc<Gfx>, wide: f32, s: f32, pal: &Palette) -> Result<Slider> {
        let c = &gfx.compositor;
        let props = c.CreatePropertySet()?;
        for (n, v) in [(h!("w"), wide * s), (h!("h"), THICK[0] * s), (h!("x"), 0.0), (h!("o"), 0.0), (h!("c"), 1.3), (h!("l"), 0.0), (h!("b"), 0.0)] {
            props.InsertScalar(n, v)?;
        }
        let bind = |o: &CompositionObject, name: &HSTRING, e: &str| -> Result<()> {
            let e = c.CreateExpressionAnimationWithExpression(&HSTRING::from(e))?;
            e.SetReferenceParameter(h!("p"), &props)?;
            o.StartAnimation(name, &e)
        };
        let clipped = |size: &str| -> Result<ContainerVisual> {
            let (v, geo) = (c.CreateContainerVisual()?, c.CreateRoundedRectangleGeometry()?);
            for (n, e) in [(h!("Size"), size), (h!("Offset"), "Vector2(Min(p.o, 0), -p.h / 2)"), (h!("CornerRadius"), "Vector2(p.h / 2, p.h / 2)")] {
                bind(&geo.cast()?, n, e)?;
            }
            v.SetClip(&c.CreateGeometricClipWithGeometry(&geo)?)?;
            Ok(v)
        };
        let sprite = |b: &CompositionBrush, w: f32, h: f32| -> Result<SpriteVisual> {
            let v = c.CreateSpriteVisual()?;
            v.SetSize(Vector2 { X: w, Y: h })?;
            v.SetBrush(b)?;
            Ok(v)
        };
        let masked = |l: &Layer, col: Color| -> Result<CompositionBrush> {
            let b = c.CreateMaskBrush()?;
            b.SetSource(&c.CreateColorBrushWithColor(ui_color(col))?)?;
            b.SetMask(l.brush())?;
            b.cast()
        };
        let (high, spare) = (40.0 * s, 10.0 * s);
        let visual = c.CreateContainerVisual()?;
        let bar = clipped("Vector2(p.w + Abs(p.o), p.h)")?;
        let ground = sprite(&c.CreateColorBrushWithColor(ui_color(pal.track))?.cast()?, wide * s + 2.0 * spare, high)?;
        ground.SetOffset(Vector3 { X: -spare, Y: -high / 2.0, Z: 0.0 })?;
        // The part that has been played, brightest where the song is.
        let done = clipped("Vector2(Max(p.x, p.h) + Abs(p.o), p.h)")?;
        let (paint, stops) = (c.CreateLinearGradientBrush()?, [c.CreateColorGradientStop()?, c.CreateColorGradientStop()?]);
        paint.SetStartPoint(Vector2 { X: 0.0, Y: 0.0 })?;
        paint.SetEndPoint(Vector2 { X: 1.0, Y: 0.0 })?;
        stops[1].SetOffset(1.0)?;
        stops.iter().try_for_each(|s| paint.ColorStops()?.Append(s))?;
        let colour = sprite(&paint.cast()?, 0.0, 0.0)?;
        colour.SetOffset(Vector3 { X: -spare, Y: -high / 2.0, Z: 0.0 })?;
        bind(&colour.cast()?, h!("Size"), &format!("Vector2(Max(p.x, p.h) + {}, {high})", 2.0 * spare))?;
        // The light: a bright head with a long tail, like a comet. It runs up to where the song is and goes out there.
        let tail = soft(gfx, (128, 24), |x, y| x.powf(2.4) * ((1.0 - x) * 9.0).min(1.0) * (1.0 - (y * 2.0 - 1.0).powi(2)).max(0.0).powf(0.8))?;
        let spot = soft(gfx, (64, 64), round)?;
        let white = Color::WHITE;
        let (long, tall) = (120.0 * s, 26.0 * s);
        let light = sprite(&masked(&tail, white.alpha(if pal.dark { 0.9 } else { 0.7 }))?, long, tall)?;
        bind(&light.cast()?, h!("Offset"), &format!("Vector3(Min(p.c, 1) * p.x + Max(p.o, 0) - {long}, {}, 0)", -tall / 2.0))?;
        bind(&light.cast()?, h!("Opacity"), "p.l * Clamp(p.c * 3, 0, 1) * Clamp((1.25 - p.c) * 4, 0, 1)")?;
        let big = 46.0 * s;
        let end = sprite(&masked(&spot, white.alpha(0.8))?, big, big)?;
        bind(&end.cast()?, h!("Offset"), &format!("Vector3(p.x + Max(p.o, 0) - {}, {}, 0)", big * 0.6, -big / 2.0))?;
        bind(&end.cast()?, h!("Opacity"), "0.25 + 0.6 * p.b * p.l")?;
        for v in [&colour, &light, &end] {
            done.Children()?.InsertAtTop(v)?;
        }
        let reach = wide * s * 1.1;
        let ripple = sprite(&masked(&spot, if pal.dark { white.alpha(0.75) } else { pal.accent.alpha(0.5) })?, 2.0 * reach, high * 1.4)?;
        ripple.SetCenterPoint(Vector3 { X: reach, Y: high * 0.7, Z: 0.0 })?;
        ripple.SetOpacity(0.0)?;
        bind(&ripple.cast()?, h!("Offset"), &format!("Vector3(p.x - {reach}, {}, 0)", -high * 0.7))?;
        // Side by side: inside each other, and all of it in the glass, Windows forgets to round some of the corners.
        let over = clipped("Vector2(p.w + Abs(p.o), p.h)")?;
        bar.Children()?.InsertAtTop(&ground)?;
        over.Children()?.InsertAtTop(&ripple)?;
        let times = gfx.layer()?;
        times.visual.SetOffset(Vector3 { X: 0.0, Y: (11.0 * s).round(), Z: 0.0 })?;
        for v in [&bar.cast::<Visual>()?, &done.cast()?, &over.cast()?, &times.visual.cast()?] {
            visual.Children()?.InsertAtTop(v)?;
        }
        Ok(Slider { visual, props, stops, ripple, times, said: String::new(), scale: s, wide, _soft: [tail, spot] })
    }
    pub fn tint(&self, col: Color, pal: &Palette) -> Result<()> {
        let (from, to) = if pal.dark { (col, col.mix(Color::WHITE, 0.62)) } else { (col.mix(Color::WHITE, 0.15), col.mix(Color::BLACK, 0.12)) };
        self.stops[0].SetColor(ui_color(from))?;
        self.stops[1].SetColor(ui_color(to))
    }
    /// Shows the song `at` of `whole` seconds.
    pub fn go(&mut self, at: f64, whole: f64, pal: &Palette, on: Option<Spring>) -> Result<()> {
        let k = if whole > 0.0 { (at / whole).clamp(0.0, 1.0) as f32 } else { 0.0 };
        go(&self.props, h!("x"), None, k * self.wide * self.scale, on, Duration::ZERO)?;
        let (now, end) = (clock(at.min(whole)), clock(whole));
        let said = format!("{now} {end}");
        if said == self.said {
            return Ok(());
        }
        self.said = said;
        self.times.paint(self.wide, 16.0, self.scale, |p| {
            for (t, align) in [(&now, Align::Left), (&end, Align::Right)] {
                p.text(t, rect(0.0, 0.0, p.size.0, 16.0), TextStyle { size: 11.0, weight: 400, align, color: pal.dim, wrap: false });
            }
        })
    }
    pub fn swell(&self, thick: f32, on: Option<Spring>) -> Result<()> {
        go(&self.props, h!("h"), None, thick * self.scale, on, Duration::ZERO)
    }
    /// `by` is how far the pointer has gone past an end.
    pub fn pull(&self, by: f32, on: Option<Spring>) -> Result<()> {
        go(&self.props, h!("o"), None, if by == 0.0 { 0.0 } else { give(by) * self.scale }, on, Duration::ZERO)
    }
    /// The next moment of the light. In the hand it stays with the finger.
    pub fn step(&self, time: f64, beat: f32, held: bool) -> Result<()> {
        self.props.InsertScalar(h!("c"), if held { 1.0 } else { (time / CHASE as f64).fract() as f32 * 1.7 })?;
        self.props.InsertScalar(h!("b"), beat)
    }
    /// No light runs while nothing plays.
    pub fn lit(&self, on: bool) -> Result<()> {
        put(&self.props, h!("l"), on as u8 as f32)
    }
    /// From where the song is, over the whole bar, once.
    pub fn ripple(&self, on: Option<Spring>) -> Result<()> {
        if on.is_none() {
            return Ok(());
        }
        let c = self.ripple.Compositor()?;
        for (name, from, to, ms) in [(h!("Scale.X"), 0.04, 1.0, 760), (h!("Opacity"), 1.0, 0.0, 820)] {
            let a = c.CreateScalarKeyFrameAnimation()?;
            a.InsertKeyFrame(0.0, from)?;
            a.InsertKeyFrameWithEasingFunction(1.0, to, &smooth_compose::glass::ease(&c)?)?;
            a.SetDuration(smooth_compose::glass::span(Duration::from_millis(ms)))?;
            self.ripple.StartAnimation(name, &a)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn times_read_well() {
        assert_eq!([0.0, 74.9, 600.0, 3723.0, -2.0].map(clock), ["0:00", "1:14", "10:00", "1:02:03", "0:00"]);
    }
    #[test]
    fn it_gives_but_never_far() {
        assert!(give(20.0) > 1.0 && give(5000.0) <= GIVE && give(-20.0) == -give(20.0));
    }
}

/// How far the ring reaches beyond the picture it goes around.
pub const AROUND: f32 = 5.0;
const LINE: f32 = 2.5;

/// How far the song is, as a line around the small cover: from the middle of its top once around, clockwise. It is moved
/// only when that can be seen, so it costs nothing in between.
pub struct Ring {
    pub visual: ShapeVisual,
    geo: CompositionRoundedRectangleGeometry,
    tint: CompositionColorBrush,
    /// How long the line is, and where it was drawn last.
    long: f32,
    at: Cell<f32>,
}
impl Ring {
    /// Around a picture `wide` on each side whose corners are `round`.
    pub fn new(gfx: &Rc<Gfx>, wide: f32, round: f32, s: f32, pal: &Palette) -> Result<Ring> {
        let c = &gfx.compositor;
        let visual = c.CreateShapeVisual()?;
        let two = |v: f32| Vector2 { X: v, Y: v };
        visual.SetSize(two((wide + 2.0 * AROUND) * s))?;
        visual.SetOpacity(0.0)?;
        let tint = c.CreateColorBrushWithColor(ui_color(pal.accent))?;
        let (side, r) = (wide + 2.0 * AROUND - LINE, round + AROUND - LINE / 2.0);
        let one = |b: &CompositionColorBrush| -> Result<CompositionRoundedRectangleGeometry> {
            let geo = c.CreateRoundedRectangleGeometry()?;
            geo.SetOffset(two(LINE / 2.0 * s))?;
            geo.SetSize(two(side * s))?;
            geo.SetCornerRadius(two(r * s))?;
            let shape = c.CreateSpriteShapeWithGeometry(&geo)?;
            shape.SetStrokeThickness(LINE * s)?;
            shape.SetStrokeStartCap(CompositionStrokeCap::Round)?;
            shape.SetStrokeEndCap(CompositionStrokeCap::Round)?;
            shape.SetStrokeBrush(b)?;
            visual.Shapes()?.Append(&shape)?;
            Ok(geo)
        };
        one(&c.CreateColorBrushWithColor(ui_color(pal.track))?)?;
        let geo = one(&tint)?;
        // Windows begins such a line where the upper left corner ends.
        let long = 4.0 * (side - 2.0 * r) + std::f32::consts::TAU * r;
        geo.SetTrimOffset((side / 2.0 - r) / long)?;
        geo.SetTrimEnd(0.0)?;
        Ok(Ring { visual, geo, tint, long: long * s, at: Cell::new(-1.0) })
    }
    pub fn tint(&self, col: Color, pal: &Palette) -> Result<()> {
        self.tint.SetColor(ui_color(if pal.dark { col.mix(Color::WHITE, 0.25) } else { col.mix(Color::BLACK, 0.10) }))
    }
    /// Goes with the song, and glides when it jumps.
    pub fn go(&self, to: f32, on: Option<Spring>, still: bool) -> Result<()> {
        let (to, was) = (to.clamp(0.0, 1.0), self.at.get());
        if (to - was).abs() * self.long < 0.4 {
            return Ok(());
        }
        self.at.set(to);
        let jump = was >= 0.0 && !still && (to - was).abs() > 0.02;
        go(&self.geo, h!("TrimEnd"), None, to, on.filter(|_| jump), Duration::ZERO)
    }
}
