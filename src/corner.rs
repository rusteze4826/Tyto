//! The light in the corner while the pointer is held there. A faint one shows how large it will be, a bright one fills it;
//! once it is full, the player comes.
use crate::slider::soft;
use smooth_compose::glass::{fade, ui_color};
use smooth_compose::*;
use smooth_shapes::color::Color;
use std::rc::Rc;
use std::time::Duration;
use windows::core::*;
use windows::Foundation::TimeSpan;
use windows::UI::Composition::*;
use windows_numerics::{Vector2, Vector3};

/// How far it reaches from the corner.
const REACH: f32 = 150.0;

pub struct Corner {
    /// Its origin is the corner itself.
    pub visual: ContainerVisual,
    fill: SpriteVisual,
    tint: CompositionColorBrush,
    _soft: Layer,
}
impl Corner {
    pub fn new(gfx: &Rc<Gfx>, s: f32, col: Color) -> Result<Corner> {
        let c = &gfx.compositor;
        let visual = c.CreateContainerVisual()?;
        visual.SetOpacity(0.0)?;
        // Even to near its rim, so one can see how far it has come, and soft from there.
        let light = soft(gfx, (128, 128), |x, y| {
            let far = (x * 2.0 - 1.0).hypot(y * 2.0 - 1.0).min(1.0);
            let k = ((1.0 - far) / 0.42).min(1.0);
            k * k * (3.0 - 2.0 * k) * (1.0 - 0.45 * far)
        })?;
        let tint = c.CreateColorBrushWithColor(ui_color(col))?;
        let paint = c.CreateMaskBrush()?;
        paint.SetSource(&tint)?;
        paint.SetMask(light.brush())?;
        let r = REACH * s;
        let one = |strong: f32| -> Result<SpriteVisual> {
            let v = c.CreateSpriteVisual()?;
            v.SetSize(Vector2 { X: 2.0 * r, Y: 2.0 * r })?;
            v.SetOffset(Vector3 { X: -r, Y: -r, Z: 0.0 })?;
            v.SetCenterPoint(Vector3 { X: r, Y: r, Z: 0.0 })?;
            v.SetBrush(&paint)?;
            v.SetOpacity(strong)?;
            visual.Children()?.InsertAtTop(&v)?;
            Ok(v)
        };
        one(0.2)?;
        let fill = one(0.8)?;
        Ok(Corner { visual, fill, tint, _soft: light })
    }
    pub fn color(&self, col: Color) -> Result<()> {
        self.tint.SetColor(ui_color(col))
    }
    /// Shows itself and is full after `time`. It says how long, so it fills evenly, and also where motion is reduced.
    pub fn fill(&self, time: Duration, quick: Duration) -> Result<()> {
        let c = self.visual.Compositor()?;
        let a = c.CreateVector3KeyFrameAnimation()?;
        a.InsertKeyFrame(0.0, Vector3 { X: 0.1, Y: 0.1, Z: 1.0 })?;
        a.InsertKeyFrameWithEasingFunction(1.0, Vector3 { X: 1.0, Y: 1.0, Z: 1.0 }, &c.CreateLinearEasingFunction()?)?;
        a.SetDuration(TimeSpan { Duration: time.as_nanos() as i64 / 100 })?;
        self.fill.StartAnimation(h!("Scale"), &a)?;
        fade(&self.visual, Some(0.0), 1.0, quick, Duration::ZERO)
    }
    pub fn away(&self, quick: Duration) -> Result<()> {
        fade(&self.visual, None, 0.0, quick, Duration::ZERO)
    }
}
