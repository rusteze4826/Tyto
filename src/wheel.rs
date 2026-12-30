//! The wheel of files at the left edge of the screen, and the desktop icons that fly out of its middle.
//!
//! Its axle stands just inside the edge, so part of it is always beyond the screen: there, unseen, one file takes the place of
//! another, and it turns without end. The first wheel is the desktop, what was used last straight ahead. Around its middle,
//! always in the same places, three doors lead to everything else, on a larger wheel around the first, which blurs and leads
//! back. Only as many things are shown as can be taken in at a glance: towards both ends they grow smaller and fade.
//!
//! It is turned like a real one: with the mouse wheel, faster the faster that is spun, or by its rim, which can be thrown. It
//! always comes to rest on a file, a pin at the rim is flicked by each that goes by, and over the middle it goes from part to
//! part. The right button goes back.
//!
//! Every movement is one of Smooth's own (`compose::play` and `motion` are its files), and all of them run in the compositor.
//! Between two of them this process sleeps: the edge is a window one pixel wide that Windows sends the pointer to.
use crate::corner::Corner;
use crate::files::{Entry, Library, Page, Place};
use crate::hand::{self, Hand, Part};
use crate::look::Look;
use crate::scout::{self, Ask, News};
use crate::{desk, fault, state, sys, watch, wish};
use smooth_compose::glass::{drive, fade, fade_late, go, go_at, put, scale, span, ui_color};
use smooth_compose::play::{bloom, hop, Away, Carrier, Touch};
use smooth_compose::*;
use smooth_motion::Animated;
use smooth_shapes::color::{Color, Palette};
use smooth_shapes::{rect, Rect};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::*;
use windows_numerics::{Vector2, Vector3};

pub const CLASS: PCWSTR = crate::host::own(w!("TytoDesk"), w!("TytoTestDesk"));
const SHOW: PCWSTR = w!("TytoDeskShow");
pub const QUIT: u32 = WM_APP + 2;
/// A game runs: nothing of ours is on the screen, not even one pixel at its edge.
pub const PAUSE: u32 = WM_APP + 3;
pub const RESUME: u32 = WM_APP + 4;
/// How long things take was set otherwise.
pub const RELOAD: u32 = WM_APP + 9;
/// Checks see what becomes of the pointer when nothing answers any more.
#[cfg(feature = "shots")]
const STALL: u32 = WM_APP + 99;
const NEWS: u32 = WM_APP + 5;
/// The pictures of the desktop icons lie over the real ones.
const COVERED: u32 = WM_APP + 6;
/// The real ones have come in; the number says which time.
const MELTED: u32 = WM_APP + 7;
/// Colours may have changed.
const LOOKS: u32 = WM_APP + 8;
const WM_MOUSELEAVE: u32 = 0x02A3;

const T_OPEN: usize = 1;
const T_NEAR: usize = 2;
const T_REST: usize = 3;
const T_LAND: usize = 4;
const T_ICONS: usize = 5;
const T_SETTLE: usize = 6;
const T_LAUNCH: usize = 7;
const T_AGAIN: usize = 8;
const T_CLEAR: usize = 9;
const T_UNCOVER: usize = 10;
const T_PHOTO: usize = 11;
const T_IDLE: usize = 12;
/// Now and then while it is open: whether the pointer is really still there.
const T_SURE: usize = 13;

// All in units of the interface; angles in degrees, clockwise from straight ahead.
const AXLE: f32 = 54.0;
/// One of the two wheels.
#[derive(Clone, Copy)]
struct Dims {
    disc: f32,
    /// Where the middles of the pictures are.
    ring: f32,
    step: f32,
    /// Beyond this angle nothing of a picture can be seen any more.
    sight: f32,
}
impl Dims {
    /// So many of them can be seen at once, on the larger wheel two more.
    fn of(outer: bool, count: u32) -> Dims {
        let (d, steps) = if outer { (&OUTER, [20.0, 15.0, 12.0]) } else { (&INNER, [36.0, 26.0, 21.0]) };
        let i = (count.clamp(5, 9) as usize - 5) / 2;
        let shown = (5 + 2 * i + if outer { 2 } else { 0 }) as f32;
        Dims { step: steps[i], sight: (shown + 1.0) / 2.0 * steps[i], ..*d }
    }
}
const INNER: Dims = Dims { disc: 204.0, ring: 156.0, step: 26.0, sight: 104.0 };
const OUTER: Dims = Dims { disc: 300.0, ring: 252.0, step: 15.0, sight: 75.0 };
const DIMS: [&Dims; 2] = [&INNER, &OUTER];
/// The last so many steps before the end of what can be seen are where it fades.
const FADE: f32 = 1.7;
/// Where the doors are: how far from the axle, how large, and at which angles.
const DOOR: f32 = 84.0;
const SIDE: f32 = 34.0;
const DOORS: [f32; 3] = [-54.0, 0.0, 54.0];
const HUB: f32 = 36.0;
/// What the middle grows to when it says where one is.
const SIGN: f32 = 50.0;
const PIC: f32 = 40.0;
const ROOM: f32 = 34.0;
/// Whoever slips off the wheel and comes right back finds it where it was.
const SLIP: Duration = Duration::from_secs(4);
/// How long the pointer is held at the edge before the wheel comes, so that nobody gets it who only passes by or reaches for
/// something there. A light grows meanwhile, as in the corner of the player. Who has only just slipped off waits less.
const AGAIN: Duration = Duration::from_millis(150);
/// How often in a row something may go wrong before all of it is made anew.
const PATIENCE: u32 = 3;
const PASS: Duration = Duration::from_millis(110);
/// Whoever slides along the edge further than this is on the way to somewhere else.
const SLIDE: f32 = 60.0;
/// The most steps that are drawn on the way; for more the wheel starts nearer.
const DRAWN: f32 = 14.0;

type Pic = Rc<Bitmap>;
/// Where it begins, seen from the icon, and what it looks like with its name.
type Photo = ((i32, i32), Pic);
#[derive(Clone, Copy, Debug, PartialEq)]
enum Spot {
    None,
    Hub,
    Back,
    /// One of the three around the middle.
    Door(usize),
    At(i64),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Icons {
    Away,
    Coming,
    Out,
}
/// A hand on the rim.
struct Grab {
    /// Where the pointer was last, how far it has come round, and how fast it goes, in degrees.
    at: f32,
    way: f32,
    speed: f32,
    then: Instant,
    /// Where the wheel stood.
    rot: f32,
    /// Far enough to be no click.
    on: bool,
}
struct Slot {
    /// The line before it, where a part begins.
    line: Option<Layer>,
    holder: ContainerVisual,
    pic: ContainerVisual,
    layer: Layer,
    entry: Entry,
}
struct Ring {
    d: Dims,
    glass: Glass,
    carrier: Carrier,
    axle: ContainerVisual,
    dial: ContainerVisual,
    /// `rot`: how far it has turned; `a`: where the pointer is; `k`: whether what is near it grows.
    props: CompositionPropertySet,
    /// What every place on it does by itself; only the angle differs.
    up: ExpressionAnimation,
    lens: ExpressionAnimation,
    dim: ExpressionAnimation,
    rot: Animated,
    slots: BTreeMap<i64, Slot>,
    page: Page,
    /// Points at what is straight ahead, and is flicked by what goes by.
    pin: Layer,
}
impl Ring {
    fn new(gfx: &Rc<Gfx>, d: Dims, look: &Look, style: &GlassStyle, s: f32, screen: (f32, f32)) -> Result<Ring> {
        let c = &gfx.compositor;
        let glass = Glass::new(gfx, screen)?;
        glass.style(style, &Palette { tint: look.clear, ..look.pal })?;
        glass.round_shadow(d.disc * s, 34.0 * s, if look.pal.dark { 1.0 } else { 0.55 })?;
        // It grows from its axle.
        glass.set_anchor(0.5, 0.5)?;
        let carrier = Carrier::new(gfx, &glass)?;
        carrier.stow()?;
        let props = c.CreatePropertySet()?;
        for n in [h!("rot"), h!("a"), h!("k")] {
            props.InsertScalar(n, 0.0)?;
        }
        let (axle, dial) = (c.CreateContainerVisual()?, c.CreateContainerVisual()?);
        let turn = c.CreateExpressionAnimationWithExpression(h!("w.rot"))?;
        turn.SetReferenceParameter(h!("w"), &props)?;
        dial.StartAnimation(h!("RotationAngleInDegrees"), &turn)?;
        axle.Children()?.InsertAtTop(&dial)?;
        let pin = gfx.layer()?;
        pin.paint(11.0, 4.0, s, |p| p.fill(p.area(), 2.0, look.pal.accent))?;
        pin.visual.SetOffset(Vector3 { X: (d.disc - 15.0) * s, Y: -2.0 * s, Z: 0.0 })?;
        pin.visual.SetCenterPoint(Vector3 { X: 11.0 * s, Y: 2.0 * s, Z: 0.0 })?;
        axle.Children()?.InsertAtTop(&pin.visual)?;
        glass.content.Children()?.InsertAtTop(&axle)?;
        // Upright, however far the wheel has turned.
        let up = c.CreateExpressionAnimationWithExpression(h!("-w.rot"))?;
        up.SetReferenceParameter(h!("w"), &props)?;
        // The lens of Smooth's bar, bent into a circle.
        const NEAR: &str = "Max(0, 1 - Abs(o + w.rot - w.a) / r)";
        let grown = format!("b * (1 - 0.2 * Min(1, Abs(o + w.rot) / z)) * (1 + w.k * m * {NEAR} * {NEAR} * (3 - 2 * {NEAR}))");
        let lens = c.CreateExpressionAnimationWithExpression(&HSTRING::from(format!("Vector3({grown}, {grown}, 1)")))?;
        lens.SetReferenceParameter(h!("w"), &props)?;
        for (n, v) in [(h!("r"), (92.0 / d.ring).to_degrees()), (h!("m"), look.growth - 1.0), (h!("b"), 1.0 / look.growth), (h!("z"), d.sight)] {
            lens.SetScalarParameter(n, v)?;
        }
        // Towards both ends they go softly, so that nothing is ever cut off.
        let dim = c.CreateExpressionAnimationWithExpression(h!("Clamp((z - Abs(o + w.rot)) / f, 0, 1)"))?;
        dim.SetReferenceParameter(h!("w"), &props)?;
        dim.SetScalarParameter(h!("z"), d.sight)?;
        dim.SetScalarParameter(h!("f"), FADE * d.step)?;
        Ok(Ring { d, glass, carrier, axle, dial, props, up, lens, dim, rot: Animated::new(0.0), slots: BTreeMap::new(), page: Page::default(), pin })
    }
    fn entry(&self, k: i64) -> Option<&Entry> {
        self.page.all.get(at(k, self.page.all.len())?)
    }
    fn part(&self, k: i64) -> &'static str {
        at(k, self.page.all.len()).and_then(|i| self.page.parts.get(self.page.part(i))).map_or("", |p| p.1)
    }
    /// Whether a part begins here. On a wheel of one part that tells where it begins at all.
    fn begins(&self, k: i64) -> bool {
        self.page.all.len() > 1 && at(k, self.page.all.len()).is_some_and(|i| self.page.parts.iter().any(|p| p.0 == i))
    }
    fn ahead(&self) -> i64 {
        (-self.rot.target() / self.d.step).round() as i64
    }
    fn place(&self, y: f32, s: f32) -> Shape {
        Shape { rect: rect(AXLE - self.d.disc, y - self.d.disc, 2.0 * self.d.disc, 2.0 * self.d.disc).scale(s), radius: self.d.disc * s }
    }
    /// Where a place is once the wheel has come to rest.
    fn angle(&self, k: i64) -> f32 {
        k as f32 * self.d.step + self.rot.target()
    }
    fn clear(&mut self) {
        if let Ok(c) = self.dial.Children() {
            let _ = c.RemoveAll();
        }
        self.slots.clear();
    }
}

/// How long somebody wants things to take.
struct Times {
    hold: Duration,
    stay: Duration,
    icons: Duration,
}
/// How large it is and how much it shows.
fn build() -> (u32, u32) {
    let v = state::read();
    (wish::WHEEL_SIZE.of(&v), wish::WHEEL_COUNT.of(&v))
}
impl Times {
    fn read() -> Times {
        let v = state::read();
        Times { hold: wish::WHEEL_HOLD.time(&v), stay: wish::WHEEL_STAY.time(&v), icons: wish::ICONS_STAY.time(&v) }
    }
}
struct Wheel {
    show: HWND,
    input: HWND,
    hand: Hand,
    times: Times,
    /// What it was made for.
    built: (u32, u32),
    /// How often something has gone wrong since it last came to rest.
    bad: u32,
    /// How many pixels at the edge feel the pointer. It does not stop there where another screen begins.
    edge: i32,
    gfx: Rc<Gfx>,
    look: Look,
    scale: f32,
    /// The screen in pixels.
    screen: (f32, f32),
    _target: DesktopWindowTarget,
    touch: Touch,
    /// The light at the edge while the pointer is held there; since when and where that is, and whether it is seen yet.
    corner: Corner,
    feel: Option<(Instant, f32)>,
    filling: bool,
    rings: [Ring; 2],
    hub: Layer,
    /// Words need denser glass than the pictures around them.
    cup: Layer,
    glow: Layer,
    /// The doors, each a sign and the light behind it.
    doors: Vec<(Layer, Layer)>,
    dots: Vec<Layer>,
    /// Lies over the first wheel while the second is open, and what it is then: the way back.
    frost: ContainerVisual,
    back: Layer,
    label: Glass,
    words: Layer,
    /// What they say now.
    said: (String, String),
    sky: ContainerVisual,
    /// The pictures on it, and where their icons are.
    copies: Vec<(ContainerVisual, Rect)>,
    /// The real icons can come and go softly.
    soft: bool,
    /// On their way out: home into the wheel or not, and whether no window lies on the desktop.
    leaving: Option<(bool, bool)>,
    library: Library,
    desk: Option<desk::Desktop>,
    /// The desktop icons as they looked when they were last seen.
    photos: HashMap<String, Photo>,
    /// Nobody has hidden the icons yet.
    begun: bool,
    pics: HashMap<String, Pic>,
    asked: std::collections::HashSet<String>,
    y: f32,
    open: bool,
    /// Which wheel is on top.
    top: usize,
    /// What the second one shows, how that was come to, and how far each was turned.
    path: Vec<(Place, f32)>,
    /// The same when it closed, with how far the first was turned.
    left: Option<(Vec<(Place, f32)>, f32, Instant)>,
    grab: Option<Grab>,
    /// When the mouse wheel last moved, and how long it has been spun without a stop.
    spun: (Instant, u32),
    /// What the middle of the second wheel says.
    middle: (&'static str, &'static str),
    paused: bool,
    spot: Spot,
    down: Option<Spot>,
    turned: f32,
    icons: Icons,
    used: Instant,
    /// Where they are was asked again since then.
    fresh: bool,
    /// Clicks before this are the second half of a double click.
    hold: Instant,
    pointer: POINT,
    /// Windows will say when the pointer leaves.
    tracked: bool,
    /// Since when it is seen to be somewhere else.
    away: Option<Instant>,
    /// What the music was told: that there is no room for its player now.
    told: bool,
    /// We sent the windows away to show the desktop.
    cleared: bool,
    lights: Vec<(ContainerVisual, ContainerVisual)>,
    ask: Sender<Ask>,
    news: Receiver<News>,
}
thread_local!(static WHEEL: RefCell<Option<Wheel>> = const { RefCell::new(None) });
fn with(f: impl FnOnce(&mut Wheel) -> Result<()>) {
    WHEEL.with(|w| {
        if let Ok(mut w) = w.try_borrow_mut() {
            if let Some(w) = w.as_mut() {
                if let Err(e) = f(w) {
                    fault::note("wheel", &format!("{:#010x}", e.code().0), false);
                    w.bad += 1;
                    if w.bad >= PATIENCE {
                        // Whatever it is, half a wheel must not stay in the way.
                        w.abandon();
                        unsafe { PostQuitMessage(1) };
                    }
                }
                let out = w.open || w.icons != Icons::Away;
                if std::mem::replace(&mut w.told, out) != out {
                    crate::music::tell(crate::music::BUSY, out as usize);
                }
            }
        }
    })
}
/// Checks move a pointer of their own, never the one of whoever sits here.
fn pretending() -> bool {
    cfg!(feature = "shots") && std::env::var_os("TYTO_STAY").is_some()
}

fn polar(angle: f32, r: f32) -> (f32, f32) {
    let (s, c) = angle.to_radians().sin_cos();
    (c * r, s * r)
}
/// The file at a place of the wheel; places go on for ever in both directions.
fn at(k: i64, n: usize) -> Option<usize> {
    (n > 0).then(|| k.rem_euclid(n as i64) as usize)
}
/// How many steps one of the mouse wheel is: always one at first, more once it is spun, and only where there is far to go.
fn pace(spun: u32, n: usize) -> f32 {
    let most = (n as f32 / 24.0).clamp(1.0, 6.0);
    (1.0 + spun.saturating_sub(3) as f32 * 0.5).min(most).floor()
}
/// The places that can be seen somewhere on the way between two positions of the wheel.
fn in_sight(d: &Dims, a: f32, b: f32) -> std::ops::RangeInclusive<i64> {
    let (lo, hi) = (a.min(b), a.max(b));
    ((-d.sight - hi) / d.step).ceil() as i64..=((d.sight - lo) / d.step).floor() as i64
}

impl Wheel {
    fn timer(&self, id: usize, after: Duration) {
        unsafe {
            SetTimer(Some(self.input), id, (after.as_millis() as u32).max(10), None);
        }
    }
    fn stop(&self, id: usize) {
        unsafe {
            let _ = KillTimer(Some(self.input), id);
        }
    }
    fn centre(&self) -> (f32, f32) {
        (AXLE, self.y)
    }
    /// The nearest height at which all of a wheel is on the screen.
    fn fit(&self, y: f32, d: &Dims) -> f32 {
        let (edge, h) = (d.disc + ROOM, self.screen.1 / self.scale);
        if h > 2.0 * edge { y.clamp(edge, h - edge) } else { h / 2.0 }
    }
    fn px(&self, v: f32) -> f32 {
        v * self.scale
    }
    /// The window that is seen comes and goes; while it is away nothing is composed for us.
    fn wake(&self) {
        unsafe {
            if !IsWindowVisible(self.show).as_bool() {
                let _ = SetWindowPos(self.show, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
            }
        }
    }
    /// Which part takes the pointer: a line along the edge, or the wheel.
    fn mask(&self) {
        let part = if self.open {
            let ((x, y), r) = (self.centre(), DIMS[self.top].disc + 2.0);
            Some(Part::circle(self.px(x), self.px(y), self.px(r)))
        } else if self.paused || desk::full_screen() {
            None
        } else {
            // The corners belong to others.
            let corner = self.px(64.0) as i32;
            Some(Part::new(0, corner, self.edge, self.screen.1 as i32 - 2 * corner))
        };
        self.hand.reach(part, self.open);
    }
    /// Out of the way at once, however far it had come and whatever still works.
    fn abandon(&mut self) {
        self.open = false;
        (self.grab, self.down, self.feel, self.spot) = (None, None, None, Spot::None);
        for t in [T_NEAR, T_OPEN, T_SURE, T_LAUNCH] {
            self.stop(t);
        }
        unsafe {
            let _ = UnregisterHotKey(Some(self.input), 1);
        }
        self.hand.let_go();
        self.mask();
        for g in &self.rings {
            let _ = g.glass.hide();
        }
        let _ = self.label.hide();
    }
    /// Windows does not always say that the pointer has left, nor that a button was let go.
    fn sure(&mut self) -> Result<()> {
        if !self.open {
            self.stop(T_SURE);
            return Ok(());
        }
        if pretending() {
            return Ok(());
        }
        let mut c = POINT::default();
        unsafe { GetCursorPos(&mut c)? };
        if self.grab.is_some() && !hand::pressed() {
            self.pointer = c;
            self.let_go();
        }
        let far = (c.x as f32 / self.scale - AXLE).hypot(c.y as f32 / self.scale - self.y) > DIMS[self.top].disc + 4.0;
        // `T_NEAR` had its time by now, unless it was never started.
        if far && self.grab.is_none() && self.away.is_some_and(|t| t.elapsed() > self.times.stay + Duration::from_millis(1700)) {
            return self.close();
        }
        self.away = if far { self.away.or(Some(Instant::now())) } else { None };
        if desk::full_screen() {
            return self.close();
        }
        Ok(())
    }

    // ---- The edge ----
    fn touched(&mut self, y: f32) -> Result<()> {
        if self.open || self.paused || desk::full_screen() {
            return Ok(());
        }
        if self.feel.is_none_or(|(_, from)| (y - from).abs() > SLIDE * self.scale) {
            self.hush()?;
            self.feel = Some((Instant::now(), y));
            self.stop(T_IDLE);
            self.timer(T_OPEN, Duration::from_millis(30));
        }
        Ok(())
    }
    fn hush(&mut self) -> Result<()> {
        if !std::mem::take(&mut self.filling) {
            return Ok(());
        }
        self.rest(self.look.motion.content_in());
        self.corner.away(self.look.motion.content_in() / 2)
    }
    /// The pointer has been at the edge a little longer.
    fn felt(&mut self) -> Result<()> {
        let mut c = self.pointer;
        if !pretending() {
            unsafe { GetCursorPos(&mut c)? };
        }
        let Some((since, y)) = self.feel.filter(|_| (0..=self.edge).contains(&c.x) && !self.open && !self.paused && !desk::full_screen()) else {
            self.stop(T_OPEN);
            self.feel = None;
            return self.hush();
        };
        // Something is being drawn there, or clicked.
        if !pretending() && hand::pressed() {
            self.feel = Some((Instant::now(), y));
            return self.hush();
        }
        let (held, long) = (since.elapsed(), if self.left.as_ref().is_some_and(|l| l.2.elapsed() < SLIP) { AGAIN.min(self.times.hold) } else { self.times.hold });
        if held >= long {
            self.stop(T_OPEN);
            self.feel = None;
            self.y = self.fit(y / self.scale, &INNER);
            if let Err(e) = self.open() {
                // Half open it would only be in the way.
                self.abandon();
                return Err(e);
            }
            self.hush()?;
            return self.touch.at(0.0, y, self.look.motion.bloom());
        }
        if held >= PASS && !self.filling {
            self.filling = true;
            self.wake();
            self.stop(T_REST);
            self.corner.visual.SetOffset(Vector3 { X: 0.0, Y: y, Z: 0.0 })?;
            self.corner.fill(long.saturating_sub(held), self.look.motion.content_in())?;
            // Asked now, so the answer is there when the wheel is.
            let _ = self.ask.send(Ask::Files);
        }
        Ok(())
    }
    /// Once everything has come to rest, give back what is not needed.
    fn rest(&self, after: Duration) {
        self.timer(T_REST, after + Duration::from_millis(60));
    }

    // ---- Opening and closing ----
    fn open(&mut self) -> Result<()> {
        let m = self.look.motion;
        self.open = true;
        self.top = 0;
        self.away = None;
        self.timer(T_SURE, Duration::from_millis(500));
        self.hold = Instant::now();
        self.spot = Spot::None;
        self.turned = 0.0;
        self.wake();
        self.mask();
        self.stop(T_REST);
        self.stop(T_CLEAR);
        self.gfx.recover();
        unsafe {
            let _ = RegisterHotKey(Some(self.input), 1, MOD_NOREPEAT, VK_ESCAPE.0 as u32);
        }
        self.frost.SetIsVisible(false)?;
        self.back.visual.SetIsVisible(false)?;
        self.paint_hub()?;
        self.become_sign(false, false)?;
        self.rings[0].page = self.library.page(Place::Desktop, sys::now());
        let left = self.left.take().filter(|l| l.2.elapsed() < SLIP);
        // It starts with what was used last straight ahead, as large as if it were pointed at.
        self.lay_out(0, left.as_ref().map_or(0.0, |l| l.1))?;
        // The same way out of the edge as the bar, from right under the pointer.
        self.rings[0].carrier.enter(Away { x: -76.0 * self.scale, y: 0.0, scale: 0.30 }, m.emerge(1.0), Duration::ZERO, m.content_out())?;
        match left {
            Some((path, ..)) => {
                let rot = path.last().map_or(0.0, |p| p.1);
                self.path = path;
                self.around(rot, None, false)?;
            }
            None => self.point_at(Spot::At(0))?,
        }
        self.used = Instant::now();
        // Nobody may be there any more by the time it opens.
        let (x, y) = self.here();
        if (x - AXLE).hypot(y - self.y) > INNER.disc {
            self.timer(T_NEAR, self.times.stay.max(Duration::from_millis(1500)));
        }
        Ok(())
    }
    /// Puts a wheel where it belongs, turned to `rot`, and lets its pictures come out.
    fn lay_out(&mut self, i: usize, rot: f32) -> Result<()> {
        let (s, y, magnify) = (self.scale, self.y, self.look.magnify);
        let g = &mut self.rings[i];
        // The first one is always ready.
        if i == 1 {
            g.clear();
        }
        g.glass.move_to(g.place(y, s), None)?;
        g.glass.show()?;
        parts::glide(&g.axle, AXLE * s, y * s, None)?;
        g.rot.set(rot);
        put(&g.props, h!("rot"), rot)?;
        put(&g.props, h!("a"), rot)?;
        put(&g.props, h!("k"), if magnify { 1.0 } else { 0.0 })?;
        self.refill(i)?;
        for (k, slot) in &self.rings[i].slots {
            self.emerge(i, *k, slot)?;
        }
        if i == 0 {
            let m = self.look.motion;
            for (n, (sign, _)) in self.doors.iter().enumerate() {
                let (on, after) = (m.emerge(0.6), m.wave(90.0 + DOORS[n].abs() * 1.2));
                scale(&sign.visual, on.map(|_| 0.4), 1.0, on, after)?;
            }
        }
        Ok(())
    }
    /// The pictures come out one after another, starting with what is straight ahead or, on a new wheel, at its beginning.
    fn emerge(&self, i: usize, k: i64, slot: &Slot) -> Result<()> {
        let (m, g) = (self.look.motion, &self.rings[i]);
        let first = if g.ahead().abs() <= 4 { 0 } else { g.ahead() };
        let far = ((k - first) as f32 * g.d.step).abs().to_radians() * g.d.ring;
        let (after, on) = (m.wave(far * 2.2), m.emerge((1.0 - far / 400.0).max(0.0)));
        let (x, y) = polar(g.angle(k), -30.0 * self.scale);
        go(&slot.pic, h!("Offset.X"), on.map(|_| x), 0.0, on, after)?;
        go(&slot.pic, h!("Offset.Y"), on.map(|_| y), 0.0, on, after)?;
        scale(&slot.pic, on.map(|_| 0.3), 1.0, on, after)
    }
    /// Through a door: what is behind it opens on the wheel around the first, beginning where it was clicked.
    fn dive(&mut self, k: i64, place: Place) -> Result<()> {
        let _t = Timed("dive");
        let page = self.library.page(place, sys::now());
        if page.all.is_empty() {
            return Ok(());
        }
        // From one of the signs it always begins straight ahead, from a kind of file where that was clicked.
        let (deeper, step) = (self.top == 1, self.rings[1].d.step);
        let from = if deeper { (self.rings[1].angle(k) / step).round().clamp(-2.0, 2.0) * step } else { 0.0 };
        if let Some(p) = self.path.last_mut() {
            p.1 = self.rings[1].rot.target();
        }
        self.path.push((place, from));
        self.around(from, Some(0), deeper)
    }
    /// Shows the end of the path on the second wheel, turned to `rot`, and points at one place or at what is straight ahead.
    fn around(&mut self, rot: f32, at: Option<i64>, there: bool) -> Result<()> {
        let Some(&(place, _)) = self.path.last() else { return Ok(()) };
        let (m, s) = (self.look.motion, self.scale);
        self.top = 1;
        self.hold = Instant::now() + Duration::from_millis(350);
        self.turned = 0.0;
        self.rings[1].page = self.library.page(place, sys::now());
        self.stop(T_CLEAR);
        if !there {
            // The larger one needs more room above and below; the first moves along.
            let y = self.fit(self.y, &OUTER);
            if y != self.y {
                self.y = y;
                let g = &self.rings[0];
                g.glass.move_to(g.place(y, s), m.follow())?;
                parts::glide(&g.axle, AXLE * s, y * s, m.follow())?;
            }
        }
        self.mask();
        self.lay_out(1, rot)?;
        if !there {
            // It swells out of the rim of the first.
            self.rings[1].carrier.enter(Away { x: 0.0, y: 0.0, scale: INNER.disc / OUTER.disc }, m.emerge(1.0), Duration::ZERO, m.content_out())?;
            self.frost.SetIsVisible(true)?;
            fade(&self.frost, Some(0.0), 1.0, m.content_in(), Duration::ZERO)?;
            self.grow(0, false)?;
            self.become_sign(true, true)?;
        }
        self.spot = Spot::None;
        self.point_at(Spot::At(at.unwrap_or(self.straight_ahead())))
    }
    /// One step back: to the wheel before, or to the first.
    fn surface(&mut self) -> Result<()> {
        if self.top == 0 {
            return Ok(());
        }
        self.path.pop();
        if let Some(p) = self.path.last() {
            return self.around(p.1, None, true);
        }
        let m = self.look.motion;
        self.top = 0;
        self.turned = 0.0;
        self.mask();
        self.rings[1].carrier.leave(Away { x: 0.0, y: 0.0, scale: INNER.disc / OUTER.disc }, m.sink(), Duration::ZERO, m.content_in(), None)?;
        fade(&self.frost, None, 0.0, m.content_in(), Duration::ZERO)?;
        self.become_sign(false, true)?;
        self.timer(T_CLEAR, m.content_in() + Duration::from_millis(20));
        self.spot = Spot::None;
        let (x, y) = self.here();
        let s = self.find(x, y);
        self.point_at(if s == Spot::None { Spot::At(self.straight_ahead()) } else { s })
    }
    fn back(&mut self) -> Result<()> {
        if self.top == 1 { self.surface() } else { self.close() }
    }
    /// The middle of the second wheel: the way back, where one is, and in which part.
    fn paint_back(&mut self) -> Result<()> {
        let Some(&(place, _)) = self.path.last() else { return Ok(()) };
        let g = &self.rings[1];
        let now = (place.title(), g.part(if let Spot::At(k) = self.spot { k } else { g.ahead() }));
        if std::mem::replace(&mut self.middle, now) == now && !self.back.stale() {
            return Ok(());
        }
        let pal = self.look.pal;
        self.back.paint(140.0, 2.0 * SIGN, self.scale, |p| {
            let line = |t: &str, y: f32, size: f32, weight: u16, color: Color| p.text(t, rect(0.0, SIGN + y - 9.0, 140.0, 18.0), TextStyle { size, weight, align: Align::Center, color, wrap: false });
            // The arrow above them is made of the four dots.
            line(now.0, if now.1.is_empty() { 8.0 } else { 1.0 }, 13.0, 600, pal.text);
            line(now.1, 19.0, 11.5, 400, pal.dim);
        })
    }
    fn close(&mut self) -> Result<()> {
        if !std::mem::replace(&mut self.open, false) {
            return Ok(());
        }
        let m = self.look.motion;
        unsafe {
            let _ = UnregisterHotKey(Some(self.input), 1);
        }
        self.stop(T_NEAR);
        self.stop(T_SURE);
        self.spot = Spot::None;
        self.down = None;
        self.let_go();
        self.hand.let_go();
        if let Some(p) = self.path.last_mut() {
            p.1 = self.rings[1].rot.target();
        }
        self.left = Some((std::mem::take(&mut self.path), self.rings[0].rot.target(), Instant::now())).filter(|l| !l.0.is_empty());
        self.mask();
        self.label.pop_out(m.content_out())?;
        for g in &self.rings[..=self.top] {
            g.carrier.leave(Away { x: -76.0 * self.scale, y: 0.0, scale: 0.72 }, m.sink(), Duration::ZERO, m.sinking(), m.run_up(1.0))?;
        }
        self.rest(m.sinking().max(m.bloom()));
        Ok(())
    }
    fn at_rest(&mut self) -> Result<()> {
        self.stop(T_REST);
        self.bad = 0;
        for (host, v) in self.lights.drain(..) {
            host.Children()?.Remove(&v)?;
        }
        if self.open || self.icons == Icons::Coming || self.sky.Children()?.Count()? > 0 {
            return Ok(());
        }
        for g in &self.rings {
            g.glass.hide()?;
        }
        self.rings[1].clear();
        self.rings[1].page = Page::default();
        self.top = 0;
        self.label.hide()?;
        self.frost.SetIsVisible(false)?;
        unsafe {
            let _ = ShowWindow(self.show, SW_HIDE);
        }
        // What the first wheel and the desktop look like is kept, so both are there at once the next time.
        let keep: std::collections::HashSet<String> = self.rings[0].page.all.iter().filter_map(|e| Some(e.looks()?.0)).collect();
        self.pics.retain(|k, _| k.starts_with("desk|") || keep.contains(k));
        self.asked.retain(|k| self.pics.contains_key(k));
        self.ready()?;
        self.gfx.trim();
        self.timer(T_IDLE, Duration::from_secs(30));
        if self.icons == Icons::Away && (Look::stamp() != self.look.stamp || self.built != build()) {
            unsafe { PostQuitMessage(1) };
        }
        Ok(())
    }

    /// Has the first wheel laid out before it is needed, with the newest file straight ahead. All it takes then is to open.
    fn ready(&mut self) -> Result<()> {
        let g = &mut self.rings[0];
        if self.paused {
            g.clear();
            return Ok(());
        }
        g.page = self.library.page(Place::Desktop, sys::now());
        g.rot.set(0.0);
        put(&g.props, h!("rot"), 0.0)?;
        self.refill(0)?;
        self.pics.values().for_each(|b| b.release());
        Ok(())
    }
    /// The memory is the game's. What is needed again comes back by itself.
    fn step_back(&mut self) {
        let _ = self.ask.send(Ask::Home);
        self.pics.clear();
        self.asked.clear();
        self.gfx.trim();
        doze();
    }

    // ---- What is on it ----
    /// Gives every place that can be seen its entry, and takes away those that no longer can.
    fn refill(&mut self, i: usize) -> Result<()> {
        let g = &self.rings[i];
        let want = in_sight(&g.d, g.rot.value(Instant::now()), g.rot.target());
        let gone: Vec<i64> = g.slots.iter().filter(|(k, s)| !want.contains(k) || s.line.is_some() != g.begins(**k) || !g.entry(**k).is_some_and(|e| e.same(&s.entry))).map(|x| *x.0).collect();
        for k in gone {
            if let Some(s) = self.rings[i].slots.remove(&k) {
                let on = self.rings[i].dial.Children()?;
                on.Remove(&s.holder)?;
                if let Some(l) = s.line {
                    on.Remove(&l.visual)?;
                }
            }
        }
        let side = (PIC * self.look.growth * self.scale).round() as i32;
        // What is straight ahead gets its picture first: the helper begins with what it heard last.
        let ahead = self.rings[i].ahead();
        let mut order: Vec<i64> = want.filter(|k| !self.rings[i].slots.contains_key(k)).collect();
        order.sort_by_key(|k| -(k - ahead).abs());
        for k in order {
            let Some(e) = self.rings[i].entry(k).cloned() else { continue };
            if let Some((looks, from)) = e.looks() {
                self.want(looks, from, side);
            }
            let slot = self.slot(i, k, e)?;
            self.paint(&slot)?;
            self.rings[i].slots.insert(k, slot);
        }
        Ok(())
    }
    fn want(&mut self, name: String, path: String, size: i32) {
        if !self.pics.contains_key(&name) && self.asked.insert(name.clone()) {
            let _ = self.ask.send(Ask::Picture(name, path, size));
        }
    }
    fn slot(&self, i: usize, k: i64, entry: Entry) -> Result<Slot> {
        let (c, g) = (&self.gfx.compositor, &self.rings[i]);
        let side = (PIC * self.look.growth * self.scale).round();
        let half = Vector3 { X: side / 2.0, Y: side / 2.0, Z: 0.0 };
        let (holder, pic) = (c.CreateContainerVisual()?, c.CreateContainerVisual()?);
        for v in [&holder, &pic] {
            v.SetSize(Vector2 { X: side, Y: side })?;
            v.SetCenterPoint(half)?;
        }
        let own = k as f32 * g.d.step;
        let (x, y) = polar(own, g.d.ring * self.scale);
        holder.SetOffset(Vector3 { X: x - half.X, Y: y - half.Y, Z: 0.0 })?;
        holder.StartAnimation(h!("RotationAngleInDegrees"), &g.up)?;
        g.lens.SetScalarParameter(h!("o"), own)?;
        holder.StartAnimation(h!("Scale"), &g.lens)?;
        g.dim.SetScalarParameter(h!("o"), own)?;
        holder.StartAnimation(h!("Opacity"), &g.dim)?;
        let layer = self.gfx.layer()?;
        pic.Children()?.InsertAtTop(&layer.visual)?;
        holder.Children()?.InsertAtTop(&pic)?;
        g.dial.Children()?.InsertAtTop(&holder)?;
        // It lies on the wheel like a spoke, half a step before: a breath of a line, no more.
        let line = if g.begins(k) { Some(self.gfx.layer()?) } else { None };
        if let Some(l) = &line {
            let (s, col) = (self.scale, self.look.pal.text.alpha(0.26));
            l.paint(18.0, 1.5, s, |p| p.fill(p.area(), 0.75, col))?;
            let turn = own - g.d.step / 2.0;
            let (x, y) = polar(turn, g.d.ring * s);
            l.visual.SetOffset(Vector3 { X: x - 9.0 * s, Y: y - 0.75 * s, Z: 0.0 })?;
            l.visual.SetCenterPoint(Vector3 { X: 9.0 * s, Y: 0.75 * s, Z: 0.0 })?;
            l.visual.SetRotationAngleInDegrees(turn)?;
            g.dim.SetScalarParameter(h!("o"), turn)?;
            l.visual.StartAnimation(h!("Opacity"), &g.dim)?;
            g.dial.Children()?.InsertAtBottom(&l.visual)?;
        }
        Ok(Slot { line, holder, pic, layer, entry })
    }
    fn paint(&self, s: &Slot) -> Result<()> {
        let (side, pal) = (PIC * self.look.growth, &self.look.pal);
        s.layer.paint(side, side, self.scale, |p| {
            if let Entry::Door(to, _) = s.entry {
                p.circle(side / 2.0, side / 2.0, side / 2.0 - 2.0, pal.track);
                return p.icon(to.glyph(), p.area(), 24.0, pal.text);
            }
            match s.entry.looks().and_then(|l| self.pics.get(&l.0)) {
                Some(b) => {
                    let k = (side / b.w as f32).min(side / b.h as f32);
                    // Only previews are not square.
                    p.image(b, p.area().center(b.w as f32 * k, b.h as f32 * k), if b.w == b.h { 0.0 } else { 6.0 }, 1.0);
                }
                None => p.fill(p.area().inset(9.0, 9.0), 9.0, pal.track),
            }
        })
    }
    /// `leap`: from part to part instead of from one to the next.
    fn turn(&mut self, by: f32, leap: bool) -> Result<()> {
        let _t = Timed("turn");
        let i = self.top;
        if self.rings[i].page.all.is_empty() || self.grab.as_ref().is_some_and(|g| g.on) {
            return Ok(());
        }
        // Fine wheels send parts of a step; the wheel itself always rests on a whole one.
        self.turned += by;
        let steps = self.turned.trunc();
        if steps == 0.0 {
            return Ok(());
        }
        self.turned -= steps;
        let (now, g) = (Instant::now(), &self.rings[i]);
        let quick = now - self.spun.0 < Duration::from_millis(55);
        self.spun = (now, if quick { self.spun.1 + 1 } else { 0 });
        let to = if leap {
            -g.page.leap(g.ahead(), steps < 0.0) as f32 * g.d.step
        } else {
            g.rot.target() + steps * pace(self.spun.1, g.page.all.len()) * g.d.step
        };
        self.spin(to, !leap)?;
        let (x, y) = self.here();
        let s = self.find(x, y);
        self.point_at(if matches!(s, Spot::At(_)) { s } else { Spot::At(self.straight_ahead()) })
    }
    /// Turns the upper wheel until the place nearest to `to` is straight ahead.
    fn spin(&mut self, to: f32, near: bool) -> Result<()> {
        let (i, now, m, c) = (self.top, Instant::now(), self.look.motion, self.gfx.compositor.clone());
        let was = self.rings[i].ahead();
        let g = &mut self.rings[i];
        let (step, at) = (g.d.step, g.rot.value(now));
        let far = DRAWN * step;
        // A wild spin stays within what can be drawn on the way; a leap begins nearer to its end.
        let to = ((if near { to.clamp(at - far, at + far) } else { to }) / step).round() * step;
        if (to - at).abs() > far {
            let from = to - far.copysign(to - at);
            g.rot.set(from);
            put(&g.props, h!("rot"), from)?;
        }
        drive(&c, &g.props, h!("rot"), &mut g.rot, to, m.follow(), now)?;
        let left = g.rot.left(now, 0.5);
        self.refill(i)?;
        self.timer(T_SETTLE, left);
        self.tick(was)
    }
    /// What went by flicks the pin, and a new part is felt in the whole wheel.
    fn tick(&self, was: i64) -> Result<()> {
        let (m, g) = (self.look.motion, &self.rings[self.top]);
        let now = g.ahead();
        if now == was {
            return Ok(());
        }
        let part = g.part(now) != g.part(was);
        let on = m.bounce();
        let by = if part { 46.0 } else { 26.0 } * (now - was).signum() as f32;
        go(&g.pin.visual, h!("RotationAngleInDegrees"), on.map(|_| by), 0.0, on, Duration::ZERO)?;
        if part {
            scale(&g.axle, on.map(|_| 0.972), 1.0, on, Duration::ZERO)?;
        }
        Ok(())
    }
    fn straight_ahead(&self) -> i64 {
        self.rings[self.top].ahead()
    }
    /// The rim follows the hand.
    fn drag(&mut self) -> Result<()> {
        let ((x, y), (cx, cy), i, now) = (self.here(), self.centre(), self.top, Instant::now());
        let Some(h) = &mut self.grab else { return Ok(()) };
        let at = (y - cy).atan2(x - cx).to_degrees();
        let by = (at - h.at + 540.0).rem_euclid(360.0) - 180.0;
        let time = (now - h.then).as_secs_f32().max(0.001);
        (h.at, h.then) = (at, now);
        h.way += by;
        h.speed += (by / time - h.speed) * (time / 0.05).min(1.0);
        if !h.on && h.way.to_radians().abs() * DIMS[i].ring < 7.0 {
            return Ok(());
        }
        h.on = true;
        self.down = None;
        let rot = h.rot + h.way;
        let was = self.rings[i].ahead();
        let g = &mut self.rings[i];
        g.rot.set(rot);
        put(&g.props, h!("rot"), rot)?;
        put_now(&g.props, h!("a"), at)?;
        if g.ahead() != was {
            self.refill(i)?;
            self.tick(was)?;
            self.name_it()?;
        }
        Ok(())
    }
    /// Lets the rim go; it runs on for as long as it was thrown. False if it was not turned at all.
    fn let_go(&mut self) -> bool {
        let Some(h) = self.grab.take() else { return false };
        self.hand.let_go();
        if h.on {
            // Held still before letting go is not thrown.
            let speed = if h.then.elapsed() < Duration::from_millis(60) { h.speed } else { 0.0 };
            let _ = self.spin(self.rings[self.top].rot.target() + speed * 0.22, true);
        }
        h.on
    }

    // ---- The pointer ----
    fn here(&self) -> (f32, f32) {
        (self.pointer.x as f32 / self.scale, self.pointer.y as f32 / self.scale)
    }
    fn find(&self, x: f32, y: f32) -> Spot {
        let (cx, cy) = self.centre();
        let (dx, dy) = (x - cx, y - cy);
        let (r, g) = (dx.hypot(dy), &self.rings[self.top]);
        let inside = if self.top == 1 { INNER.disc } else { INNER.ring - 52.0 };
        if self.top == 1 && r <= inside {
            Spot::Back
        } else if r <= HUB + 6.0 {
            Spot::Hub
        } else if r < inside {
            let at = dy.atan2(dx).to_degrees();
            let n = DOORS.iter().position(|a| (at - a).abs() <= DOORS[2] / 2.0);
            n.filter(|n| self.library.doors()[*n].1 > 0).map_or(Spot::None, Spot::Door)
        } else if r <= g.d.disc && !g.page.all.is_empty() {
            let k = ((dy.atan2(dx).to_degrees() - g.rot.target()) / g.d.step).round() as i64;
            // Nobody opens what has already faded.
            if g.angle(k).abs() < g.d.sight - g.d.step * 0.5 { Spot::At(k) } else { Spot::None }
        } else {
            Spot::None
        }
    }
    fn moved(&mut self) -> Result<()> {
        if self.grab.is_some() {
            self.drag()?;
            if self.grab.as_ref().is_some_and(|g| g.on) {
                return Ok(());
            }
        }
        let (x, y) = self.here();
        let (cx, cy) = self.centre();
        let spot = self.find(x, y);
        if let Spot::At(_) = spot {
            put_now(&self.rings[self.top].props, h!("a"), (y - cy).atan2(x - cx).to_degrees())?;
        }
        if spot != Spot::None || matches!(self.spot, Spot::Hub | Spot::Back | Spot::Door(_)) {
            self.point_at(spot)?;
        }
        Ok(())
    }
    fn grow(&self, i: usize, on: bool) -> Result<()> {
        let a = self.gfx.compositor.CreateScalarKeyFrameAnimation()?;
        a.InsertKeyFrame(1.0, if on && self.look.magnify { 1.0 } else { 0.0 })?;
        a.SetDuration(span(self.look.motion.popover().max(Duration::from_millis(1))))?;
        self.rings[i].props.StartAnimation(h!("k"), &a)
    }
    fn point_at(&mut self, spot: Spot) -> Result<()> {
        if spot == self.spot {
            return Ok(());
        }
        let was = std::mem::replace(&mut self.spot, spot);
        if spot == Spot::Hub {
            // Somebody may have moved them since.
            let _ = self.ask.send(Ask::Desk);
        }
        let middle = |s: Spot| matches!(s, Spot::Hub | Spot::Back);
        if middle(was) != middle(spot) {
            fade(&self.glow.visual, None, if middle(spot) { 1.0 } else { 0.0 }, self.look.motion.content_in(), Duration::ZERO)?;
            self.spread()?;
        }
        for (s, on) in [(was, 0.0), (spot, 1.0)] {
            if let Spot::Door(n) = s {
                fade(&self.doors[n].1.visual, None, on, self.look.motion.content_in(), Duration::ZERO)?;
                scale(&self.doors[n].0.visual, None, 1.0 + 0.14 * on, self.look.motion.follow(), Duration::ZERO)?;
            }
        }
        self.grow(self.top, matches!(spot, Spot::At(_)))?;
        self.name_it()
    }
    /// The words beside what is pointed at. They follow the rim of the wheel.
    fn name_it(&mut self) -> Result<()> {
        if self.top == 1 {
            self.paint_back()?;
        }
        let g = &self.rings[self.top];
        let (name, about, angle) = match self.spot {
            Spot::None => return self.label.pop_out(self.look.motion.content_out()),
            Spot::Back => {
                let to = self.path.iter().rev().nth(1).map_or(Place::Desktop, |p| p.0).title();
                (format!("Back to {to}"), "Scroll here to jump from part to part".into(), 0.0)
            }
            Spot::Hub => {
                let n = self.desk.as_ref().map_or(0, |d| d.items.len());
                (if self.icons == Icons::Away { "Show desktop icons" } else { "Hide desktop icons" }.to_string(), if n == 1 { "1 item".into() } else { format!("{n} items") }, 0.0)
            }
            Spot::Door(n) => {
                let (to, many) = self.library.doors()[n];
                (to.title().to_string(), Entry::Door(to, many).about(0), DOORS[n] * 0.5)
            }
            Spot::At(k) => match g.entry(k) {
                Some(e) => (e.name().to_string(), e.about(sys::now()), g.angle(k).clamp(-90.0, 90.0)),
                None => ("Nothing here yet".into(), "Files you open appear on this wheel".into(), 0.0),
            },
        };
        let (m, s, sh, pal) = (self.look.motion, self.scale, &self.gfx.shared, &self.look.pal);
        let w = (sh.measure(&name, 13.0, 600, None).0.max(sh.measure(&about, 11.5, 400, None).0).ceil() + 31.0).clamp(96.0, 320.0);
        let (cx, cy) = self.centre();
        let (dx, dy) = polar(angle, g.d.disc);
        let r = rect(cx + dx.max(g.d.disc * 0.3) + 14.0, cy + dy * 0.92 - 24.0, w, 48.0);
        let fresh = !self.label.visible();
        self.label.move_to(Shape { rect: r.scale(s), radius: 16.0 * s }, m.follow().filter(|_| !fresh))?;
        let same = self.said.0 == name && self.said.1 == about;
        if !same || self.words.stale() {
            self.words.paint(320.0, 48.0, s, |p| {
                let line = |t: &str, y: f32, size: f32, weight: u16, color: Color| p.text(t, rect(15.0, y, w - 28.0, 18.0), TextStyle { size, weight, align: Align::Left, color, wrap: false });
                line(&name, 6.0, 13.0, 600, pal.text);
                line(&about, 24.0, 11.5, 400, pal.dim);
            })?;
            self.said = (name, about);
        }
        if fresh {
            self.label.pop_in((r.x * s, r.cy() * s), m.popover())
        } else {
            fade(&self.words.visual, Some(0.35), 1.0, m.content_in(), Duration::ZERO)
        }
    }

    // ---- The middle ----
    fn paint_hub(&self) -> Result<()> {
        let (s, pal) = (self.scale, &self.look.pal);
        let side = 2.0 * SIGN;
        for (l, col) in [(&self.hub, pal.raised), (&self.glow, pal.glow), (&self.cup, pal.tint.0)] {
            l.paint(side, side, s, |p| p.circle(SIGN, SIGN, SIGN, col))?;
        }
        for l in [&self.hub, &self.glow] {
            l.visual.SetOffset(Vector3 { X: -SIGN * s, Y: -SIGN * s, Z: 0.0 })?;
            l.visual.SetCenterPoint(Vector3 { X: SIGN * s, Y: SIGN * s, Z: 0.0 })?;
        }
        for (n, (sign, light)) in self.doors.iter().enumerate() {
            let (to, many) = self.library.doors()[n];
            light.paint(SIDE, SIDE, s, |p| p.circle(SIDE / 2.0, SIDE / 2.0, SIDE / 2.0, pal.raised))?;
            sign.paint(SIDE, SIDE, s, |p| p.icon(to.glyph(), p.area(), 18.0, pal.text.alpha(if many > 0 { 0.82 } else { 0.25 })))?;
            let (x, y) = polar(DOORS[n], DOOR);
            for l in [light, sign] {
                l.visual.SetOffset(Vector3 { X: ((x - SIDE / 2.0) * s).round(), Y: ((y - SIDE / 2.0) * s).round(), Z: 0.0 })?;
                l.visual.SetCenterPoint(Vector3 { X: SIDE / 2.0 * s, Y: SIDE / 2.0 * s, Z: 0.0 })?;
            }
        }
        for d in &self.dots {
            d.paint(10.0, 10.0, s, |p| p.fill(p.area(), 3.0, pal.text))?;
            d.visual.SetCenterPoint(Vector3 { X: 5.0 * s, Y: 5.0 * s, Z: 0.0 })?;
            // Two of them come to lie at an angle.
            d.visual.SetBorderMode(CompositionBorderMode::Soft)?;
        }
        Ok(())
    }
    /// The middle grows into a sign that says where one is, and back. The four dots themselves become the arrow on it: the two
    /// on the left its head, the two on the right its shaft. Words only come once the dots have made room, and go before they
    /// return, so the two never share a place.
    fn become_sign(&self, on: bool, moving: bool) -> Result<()> {
        let m = self.look.motion;
        let (spring, time) = (m.panel().filter(|_| moving), if moving { m.content_in() } else { Duration::ZERO });
        for l in [&self.hub, &self.glow] {
            scale(&l.visual, None, if on { 1.0 } else { HUB / SIGN }, spring, Duration::ZERO)?;
        }
        fade(&self.cup.visual, None, if on { 1.0 } else { 0.0 }, time, Duration::ZERO)?;
        // What is on the first wheel is only a way back now.
        for v in [self.rings[0].dial.cast::<Visual>()?, self.rings[0].pin.visual.cast()?] {
            fade(&v, None, if on { 0.3 } else { 1.0 }, time, Duration::ZERO)?;
        }
        // They make room for the words.
        for (sign, light) in &self.doors {
            fade(&sign.visual, None, if on { 0.0 } else { 1.0 }, time, Duration::ZERO)?;
            fade(&light.visual, None, 0.0, time, Duration::ZERO)?;
        }
        if !on {
            fade(&self.back.visual, None, 0.0, if moving { m.content_out() } else { time }, Duration::ZERO)?;
            return self.dots(None, spring, if moving { m.content_out() / 2 } else { time });
        }
        self.back.visual.SetIsVisible(true)?;
        fade(&self.back.visual, Some(0.0), 1.0, time, m.popover())?;
        const HEAD: (f32, f32) = (-7.0, -24.0);
        let barb = |way: f32| [HEAD.0 + 2.6, HEAD.1 + 2.6 * way, 0.92, 0.19, 45.0 * way];
        let shaft = [HEAD.0 + 7.4, HEAD.1, 1.5, 0.19, 0.0];
        self.dots(Some([barb(-1.0), shaft, barb(1.0), shaft]), spring, Duration::ZERO)
    }
    /// Where the dots are, how wide and high, and how far turned. Without a shape they are the four icons in the middle:
    /// together while the real ones are put away, apart when they are out or about to come.
    fn dots(&self, shape: Option<[[f32; 5]; 4]>, on: Option<smooth_motion::Spring>, after: Duration) -> Result<()> {
        let apart = (self.icons == Icons::Away) == (self.spot == Spot::Hub);
        let by = if apart { 11.0 } else { 6.5 };
        let sign = |on: bool| if on { by } else { -by };
        for (i, d) in self.dots.iter().enumerate() {
            let [x, y, w, h, turn] = shape.map_or([sign(i % 2 == 1), sign(i > 1), 1.0, 1.0, 0.0], |s| s[i]);
            let s = self.scale;
            for (name, v) in [(h!("Offset.X"), (x - 5.0) * s), (h!("Offset.Y"), (y - 5.0) * s), (h!("Scale.X"), w), (h!("Scale.Y"), h), (h!("RotationAngleInDegrees"), turn)] {
                go(&d.visual, name, None, v, on, after)?;
            }
        }
        Ok(())
    }
    fn spread(&self) -> Result<()> {
        if self.top == 1 { Ok(()) } else { self.dots(None, self.look.motion.follow(), Duration::ZERO) }
    }
    // ---- Clicks ----
    fn press(&mut self) -> Result<()> {
        let (x, y) = self.here();
        let spot = self.find(x, y);
        if Instant::now() < self.hold {
            return Ok(());
        }
        self.down = Some(spot);
        let (m, s) = (self.look.motion, self.scale);
        let ((cx, cy), c) = (self.centre(), self.look.pal.glow);
        let light = c.alpha((c.a * 3.2).min(0.5));
        let place = match spot {
            Spot::Hub => rect(-HUB, -HUB, 2.0 * HUB, 2.0 * HUB),
            Spot::Back => rect(-INNER.disc, -INNER.disc, 2.0 * INNER.disc, 2.0 * INNER.disc),
            Spot::Door(n) => {
                let (dx, dy) = polar(DOORS[n], DOOR);
                rect(dx - SIDE / 2.0, dy - SIDE / 2.0, SIDE, SIDE)
            }
            Spot::At(k) => {
                self.grab = Some(Grab { at: (y - self.y).atan2(x - AXLE).to_degrees(), way: 0.0, speed: 0.0, then: Instant::now(), rot: self.rings[self.top].rot.value(Instant::now()), on: false });
                if !pretending() {
                    unsafe { SetCapture(self.input) };
                }
                let g = &self.rings[self.top];
                let (dx, dy) = polar(g.angle(k), g.d.ring);
                rect(dx - 34.0, dy - 34.0, 68.0, 68.0)
            }
            Spot::None => return Ok(()),
        };
        if spot == Spot::Hub {
            scale(&self.hub.visual, None, 0.92 * HUB / SIGN, m.feedback(), Duration::ZERO)?;
        }
        if !m.bloom().is_zero() {
            let v = bloom(&self.gfx, place.scale(s), place.w / 2.0 * s, ((x - cx) * s, (y - cy) * s), light, m.bloom())?;
            // Above the middle, below the pictures.
            let host = self.rings[if spot == Spot::Back { 0 } else { self.top }].axle.clone();
            match spot {
                Spot::Hub => host.Children()?.InsertAbove(&v, &self.glow.visual)?,
                Spot::Back => host.Children()?.InsertAbove(&v, &self.frost)?,
                _ => host.Children()?.InsertAtBottom(&v)?,
            }
            self.lights.push((host, v));
        }
        Ok(())
    }
    fn release(&mut self) -> Result<()> {
        let (x, y) = self.here();
        let spot = self.find(x, y);
        let m = self.look.motion;
        scale(&self.hub.visual, None, if self.top == 1 { 1.0 } else { HUB / SIGN }, m.bounce(), Duration::ZERO)?;
        if self.let_go() {
            self.down = None;
            // Let go beyond the wheel: nobody says that the pointer has left it.
            if (x - AXLE).hypot(y - self.y) > DIMS[self.top].disc + 2.0 {
                self.tracked = false;
                self.timer(T_NEAR, self.times.stay);
            }
            return self.point_at(if matches!(spot, Spot::At(_)) { self.find(x, y) } else { Spot::At(self.straight_ahead()) });
        }
        if self.down.take() != Some(spot) {
            return Ok(());
        }
        match spot {
            Spot::Hub => {
                if self.icons == Icons::Away { self.fly_out()? } else { self.put_away(true)? }
                self.spread()?;
                self.name_it()
            }
            Spot::Back => self.surface(),
            Spot::Door(n) => self.dive(0, self.library.doors()[n].0),
            Spot::At(k) => {
                let g = &self.rings[self.top];
                let Some(e) = g.entry(k).cloned() else { return Ok(()) };
                if let Entry::Door(to, _) = e {
                    return self.dive(k, to);
                }
                if let Some(s) = g.slots.get(&k) {
                    hop(&s.pic.cast()?, (0.0, -15.0 * self.scale), m.hop())?;
                }
                self.hold = Instant::now() + Duration::from_millis(700);
                // It opens at once; the wheel stays for the first half of the hop. A check opens nothing of yours.
                let what = match e {
                    Entry::File(f) => f.path.to_string(),
                    Entry::App(a) => a.id,
                    Entry::Door(..) => return Ok(()),
                };
                if !pretending() || std::env::var("TYTO_OPEN").is_ok_and(|o| o == what) {
                    let _ = self.ask.send(Ask::Open(what));
                }
                self.timer(T_LAUNCH, m.hop().mul_f32(0.5));
                Ok(())
            }
            Spot::None => Ok(()),
        }
    }

    /// Where the file is that is pointed at. Apps and doors have no folder of yours.
    fn show_it(&mut self) -> Result<()> {
        let (x, y) = self.here();
        let Spot::At(k) = self.find(x, y) else { return Ok(()) };
        let path = match self.rings[self.top].entry(k) {
            Some(Entry::File(f)) => f.path.to_string(),
            Some(Entry::App(a)) if a.id.as_bytes().get(1) == Some(&b':') => a.id.clone(),
            _ => return Ok(()),
        };
        if !pretending() {
            let _ = self.ask.send(Ask::Show(path));
        }
        self.close()
    }

    // ---- The icons of the desktop ----
    fn place(&self, i: &desk::Item, icon: i32) -> Rect {
        rect(i.at.0 as f32, i.at.1 as f32, icon as f32, icon as f32)
    }
    /// Remembers what the icons look like while they can be seen.
    fn take_photos(&mut self) {
        let Some(d) = &self.desk else { return };
        let new = desk::photos(d);
        if !new.is_empty() {
            self.photos = new.into_iter().map(|(path, p)| (path, (p.from, Bitmap::new(p.w, p.h, p.px)))).collect();
            self.pics.retain(|k, _| !k.starts_with("desk|"));
        }
    }
    /// One picture above everything, exactly where the desktop has it.
    fn copy(&self, i: &desk::Item, r: Rect) -> Result<Option<ContainerVisual>> {
        let l = self.gfx.layer()?;
        if let Some((from, b)) = self.photos.get(&i.path) {
            l.paint(b.w as f32, b.h as f32, 1.0, |p| p.image_fit(b, p.area(), 1.0))?;
            l.visual.SetOffset(Vector3 { X: from.0 as f32, Y: from.1 as f32, Z: 0.0 })?;
        } else if let Some(b) = self.pics.get(&format!("desk|{}", i.path)) {
            l.paint(r.w, r.h, 1.0, |p| p.image_fit(b, p.area(), 1.0))?;
        } else {
            return Ok(None);
        }
        let v = self.gfx.compositor.CreateContainerVisual()?;
        v.SetSize(Vector2 { X: r.w, Y: r.h })?;
        v.SetCenterPoint(Vector3 { X: r.w / 2.0, Y: r.h / 2.0, Z: 0.0 })?;
        v.SetOffset(Vector3 { X: r.x, Y: r.y, Z: 0.0 })?;
        v.Children()?.InsertAtTop(&l.visual)?;
        self.sky.Children()?.InsertAtTop(&v)?;
        Ok(Some(v))
    }
    fn fly_out(&mut self) -> Result<()> {
        let _t = Timed("fly");
        self.used = Instant::now();
        self.leaving = None;
        for t in [T_LAND, T_UNCOVER, T_PHOTO] {
            self.stop(t);
        }
        let m = self.look.motion;
        let Some(d) = self.desk.take() else {
            // Without knowing where they are they can still be shown.
            self.icons = Icons::Out;
            self.timer(T_ICONS, Duration::from_millis(500));
            self.soft = false;
            desk::show(true);
            return Ok(());
        };
        // They have the whole flight to be painted in.
        self.soft = desk::prepare();
        let all = desk::covers();
        let hidden = d.items.iter().filter(|i| desk::covered(&all, (i.at.0 + d.icon / 2, i.at.1 + d.icon / 2))).count();
        if hidden * 3 > d.items.len() {
            self.cleared = desk::toggle_windows();
        }
        self.wake();
        self.sky.Children()?.RemoveAll()?;
        self.copies.clear();
        put(&self.sky, h!("Opacity"), 1.0)?;
        let (time, s, (cx, cy)) = (m.flight(), self.scale, self.centre());
        let mut last = Duration::ZERO;
        let c = self.gfx.compositor.clone();
        // The curve of Smooth's own flights: one axis starts slowly, the other ends slowly.
        let ease = |a: (f32, f32), b: (f32, f32)| c.CreateCubicBezierEasingFunction(Vector2 { X: a.0, Y: a.1 }, Vector2 { X: b.0, Y: b.1 });
        let (side, down) = (ease((0.5, 0.0), (0.3, 1.0))?, ease((0.6, -0.12), (0.45, 1.0))?);
        for i in &d.items {
            let r = self.place(i, d.icon);
            let Some(v) = self.copy(i, r)? else { continue };
            self.copies.push((v.clone(), r));
            if time.is_zero() {
                fade(&v, Some(0.0), 1.0, m.content_in(), Duration::ZERO)?;
                last = last.max(m.content_in());
                continue;
            }
            let (x, y) = (cx * s - r.w / 2.0, cy * s - r.h / 2.0);
            let far = (r.cx() - cx * s).hypot(r.cy() - cy * s) / s;
            // The nearest leave first, so they never cross.
            let after = m.wave(far * 1.4);
            last = last.max(after + time);
            for (name, from, to, on) in [(h!("Offset.X"), x, r.x, &side), (h!("Offset.Y"), y, r.y, &down), (h!("Scale.X"), 0.3, 1.0, &side), (h!("Scale.Y"), 0.3, 1.0, &side)] {
                let a = c.CreateScalarKeyFrameAnimation()?;
                a.InsertKeyFrame(0.0, from)?;
                a.InsertKeyFrameWithEasingFunction(1.0, to, on)?;
                a.SetDuration(span(time))?;
                a.SetDelayTime(span(after))?;
                a.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
                v.StartAnimation(name, &a)?;
            }
            fade(&v, Some(0.0), 1.0, m.content_out(), after)?;
        }
        self.desk = Some(d);
        self.icons = Icons::Coming;
        self.timer(T_LAND, last + Duration::from_millis(16));
        Ok(())
    }
    /// The real ones come in below their pictures, and only then those go.
    fn land(&mut self) -> Result<()> {
        self.stop(T_LAND);
        if self.icons != Icons::Coming {
            self.sky.Children()?.RemoveAll()?;
            self.copies.clear();
            self.rest(Duration::ZERO);
            return Ok(());
        }
        self.icons = Icons::Out;
        self.used = Instant::now();
        if self.soft {
            let at = self.input.0 as usize;
            desk::melt(self.look.motion.content_in(), move |turn| post(at, MELTED, turn));
        } else {
            desk::show(true);
            self.timer(T_UNCOVER, Duration::from_millis(400));
        }
        self.timer(T_ICONS, Duration::from_millis(500));
        Ok(())
    }
    fn uncover(&mut self) -> Result<()> {
        self.stop(T_UNCOVER);
        let time = self.look.motion.content_in();
        fade(&self.sky, None, 0.0, time, Duration::ZERO)?;
        self.timer(T_LAND, time + Duration::from_millis(20));
        Ok(())
    }
    /// `home`: back into the wheel, else over the edge the way the bar goes.
    fn put_away(&mut self, home: bool) -> Result<()> {
        let _t = Timed("away");
        for t in [T_ICONS, T_LAND, T_UNCOVER] {
            self.stop(t);
        }
        let was = std::mem::replace(&mut self.icons, Icons::Away);
        let all = desk::covers();
        if was == Icons::Coming {
            // They turn round where they are.
            return self.depart(home, all.is_empty());
        }
        self.sky.Children()?.RemoveAll()?;
        self.copies.clear();
        put(&self.sky, h!("Opacity"), 1.0)?;
        self.take_photos();
        if let Some(d) = self.desk.take() {
            for i in d.items.iter().filter(|_| !self.look.motion.sinking().is_zero()) {
                let r = self.place(i, d.icon);
                // What lies below a window goes unseen.
                if !desk::covered(&all, (r.cx() as i32, r.cy() as i32)) {
                    let c = self.copy(i, r)?;
                    self.copies.extend(c.map(|v| (v, r)));
                }
            }
            self.desk = Some(d);
        }
        if self.copies.is_empty() {
            return self.depart(home, all.is_empty());
        }
        self.wake();
        self.leaving = Some((home, all.is_empty()));
        // The pictures have to be on the screen before anything below them goes. They are sent there only after this.
        let at = self.input.0 as usize;
        self.gfx.compositor.RequestCommitAsync()?.when(move |_| post(at, COVERED, 0))
    }
    fn covered(&mut self) -> Result<()> {
        let Some((home, free)) = self.leaving else { return Ok(()) };
        unsafe {
            let _ = DwmFlush();
        }
        self.depart(home, free)
    }
    fn depart(&mut self, home: bool, free: bool) -> Result<()> {
        self.leaving = None;
        let (m, s, (cx, cy)) = (self.look.motion, self.scale, self.centre());
        desk::show(false);
        let from = if home { (cx * s, cy * s) } else { (0.0, self.screen.1 / 2.0) };
        let far = |r: &Rect| (r.cx() - from.0).hypot(r.cy() - from.1) / s;
        let last = self.copies.iter().map(|c| far(&c.1)).fold(0.0, f32::max);
        let mut longest = Duration::ZERO;
        for (v, r) in &self.copies {
            let after = m.wave((last - far(r)) * 0.4);
            longest = longest.max(after + m.sinking());
            let (dx, dy, small) = if home { (from.0 - r.cx(), from.1 - r.cy(), 0.3) } else { (-76.0 * s, 0.0, 0.72) };
            // The same run-up as the bar, no longer than its own.
            let back = |way: f32| m.run_up(0.0).map(|k| -way.clamp(-76.0 * s, 76.0 * s) * k);
            go_at(v, h!("Offset.X"), None, r.x + dx, m.sink(), after, back(dx))?;
            go_at(v, h!("Offset.Y"), None, r.y + dy, m.sink(), after, back(dy))?;
            scale(v, None, small, m.sink(), after)?;
            fade_late(v, 0.0, m.sinking(), after)?;
        }
        // Unless something was opened in the meantime: then the same would send that away too.
        if std::mem::take(&mut self.cleared) && home && free {
            desk::toggle_windows();
        }
        self.timer(T_LAND, longest + Duration::from_millis(30));
        Ok(())
    }
    /// At once and without a show, for a game.
    fn drop_icons(&mut self) -> Result<()> {
        if self.icons == Icons::Away && self.copies.is_empty() {
            return Ok(());
        }
        (self.icons, self.leaving, self.cleared) = (Icons::Away, None, false);
        self.stop(T_ICONS);
        self.stop(T_UNCOVER);
        desk::show(false);
        self.land()
    }
    /// Twice a second, and only while the icons are out.
    fn watch_icons(&mut self) -> Result<()> {
        if self.icons != Icons::Out {
            self.stop(T_ICONS);
            return Ok(());
        }
        let mut c = POINT::default();
        let (busy, desktop) = unsafe {
            let _ = GetCursorPos(&mut c);
            let root = GetAncestor(WindowFromPoint(c), GA_ROOT);
            let held = [VK_LBUTTON, VK_RBUTTON].iter().any(|k| GetAsyncKeyState(k.0 as i32) < 0);
            // Its menu is open, or a name is being written.
            let menu = FindWindowW(w!("#32768"), None).is_ok_and(|m| IsWindowVisible(m).as_bool());
            let writing = desk::layer().is_some_and(|l| FindWindowExW(Some(l), None, w!("Edit"), None).is_ok());
            (held || menu || writing || self.open, ["Progman", "WorkerW"].contains(&desk::class(root).as_str()))
        };
        let moved = (c.x, c.y) != (self.pointer.x, self.pointer.y);
        self.pointer = c;
        if busy || desktop && moved {
            self.used = Instant::now();
            self.fresh = false;
        }
        // Somebody may have moved them; they are to leave from where they are.
        if self.used.elapsed() + Duration::from_millis(1500) >= self.times.icons && !std::mem::replace(&mut self.fresh, true) {
            let _ = self.ask.send(Ask::Desk);
        }
        if self.used.elapsed() >= self.times.icons {
            self.put_away(false)?;
        }
        Ok(())
    }

    // ---- What the other thread found ----
    fn heard(&mut self) -> Result<()> {
        while let Ok(n) = self.news.try_recv() {
            match n {
                News::Files(l) => {
                    self.library = l;
                    // A wheel in use keeps what it shows.
                    if self.open && self.top == 0 && self.rings[0].rot.target() == 0.0 && self.down.is_none() && Instant::now() >= self.hold {
                        self.rings[0].page = self.library.page(Place::Desktop, sys::now());
                        self.refill(0)?;
                        self.name_it()?;
                    }
                    if !self.open && !unsafe { IsWindowVisible(self.show) }.as_bool() {
                        self.ready()?;
                    }
                }
                News::Moved => {
                    let _ = self.ask.send(Ask::Desk);
                }
                News::Desk(d) => {
                    let news = desk::report(if desk::off_in_windows() { Some("windows") } else if d.is_none() { Some("list") } else { None });
                    if news {
                        watch::tell(watch::RELOAD);
                    }
                    if let Some(d) = d {
                        // Made larger or smaller, they all look different.
                        if self.desk.as_ref().is_some_and(|o| (o.icon, o.cell) != (d.icon, d.cell)) {
                            self.photos.clear();
                        }
                        self.desk = Some(d);
                    }
                    if !std::mem::replace(&mut self.begun, true) {
                        self.take_photos();
                        desk::show(false);
                    }
                    // Something has come since: it is painted once without being seen. Where that cannot be done, a picture of
                    // its kind has to do.
                    let new: Vec<_> = self.desk.iter().flat_map(|d| d.items.iter().map(|i| (i.path.clone(), d.icon))).filter(|i| !self.photos.contains_key(&i.0)).collect();
                    if self.icons != Icons::Away || new.is_empty() {
                    } else if desk::prepare() {
                        self.timer(T_PHOTO, Duration::from_millis(600));
                    } else {
                        for (path, icon) in new {
                            self.want(format!("desk|{path}"), path, icon);
                        }
                    }
                }
                News::Picture(name, b) => {
                    if let Some((w, h, px)) = b {
                        self.pics.insert(name.clone(), Bitmap::new(w, h, px));
                        for s in self.rings.iter().flat_map(|g| g.slots.values()).filter(|s| s.entry.looks().is_some_and(|l| l.0 == name)) {
                            self.paint(s)?;
                            if self.open {
                                fade(&s.layer.visual, Some(0.0), 1.0, self.look.motion.content_in(), Duration::ZERO)?;
                            }
                        }
                    }
                }
                News::Skipped(name) => {
                    self.asked.remove(&name);
                }
            }
        }
        Ok(())
    }
}
/// Notes how long something took, in builds for checking.
struct Timed(&'static str);
#[cfg(feature = "shots")]
thread_local!(static SINCE: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) });
impl Drop for Timed {
    fn drop(&mut self) {
        #[cfg(feature = "shots")]
        if let Some(t) = SINCE.take() {
            use std::io::Write;
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(sys::home().join("wheel.log")) {
                let _ = writeln!(f, "{} {:.1}", self.0, t.elapsed().as_secs_f64() * 1000.0);
            }
        }
        let _ = self.0;
    }
}
/// Lets Windows use the memory for something else until the next touch.
fn doze() {
    unsafe {
        let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}
fn post(window: usize, m: u32, n: u32) {
    unsafe {
        let _ = PostMessageW(Some(HWND(window as _)), m, WPARAM(n as usize), LPARAM(0));
    }
}
/// A number that follows the pointer needs no animation, only to be there.
fn put_now(o: &CompositionPropertySet, name: &HSTRING, v: f32) -> Result<()> {
    o.InsertScalar(name, v)
}

unsafe extern "system" fn on_front(_: HWINEVENTHOOK, _: u32, _: HWND, _: i32, _: i32, _: u32, _: u32) {
    with(|w| {
        // A game or a film has begun: it gets all of the screen.
        if w.open && desk::full_screen() {
            return w.close();
        }
        w.mask();
        Ok(())
    });
}
unsafe extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    #[cfg(feature = "shots")]
    SINCE.set(Some(Instant::now()));
    // A check says where on the screen it means.
    let point = || if pretending() { POINT { x: lp.0 as i16 as i32, y: (lp.0 >> 16) as i16 as i32 } } else { hand::point(h, lp) };
    match m {
        WM_MOUSEMOVE => {
            with(|w| {
                if !pretending() && !std::mem::replace(&mut w.tracked, true) {
                    let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
                    let _ = TrackMouseEvent(&mut t);
                }
                w.pointer = point();
                w.stop(T_NEAR);
                if w.open { w.moved() } else { w.touched(point().y as f32) }
            });
        }
        // As long as the bar waits before it goes.
        WM_MOUSELEAVE => with(|w| {
            w.tracked = false;
            if w.open {
                w.timer(T_NEAR, w.times.stay);
            }
            Ok(())
        }),
        WM_LBUTTONDOWN => with(|w| {
            w.pointer = point();
            if w.open { w.press() } else { Ok(()) }
        }),
        WM_LBUTTONUP => with(|w| {
            w.pointer = point();
            if w.open { w.release() } else { Ok(()) }
        }),
        // Over the middle, or with Shift, from part to part.
        WM_MOUSEWHEEL => with(|w| {
            let ((x, y), (cx, cy)) = (w.here(), w.centre());
            let leap = wp.0 & 4 != 0 || (x - cx).hypot(y - cy) <= HUB + 6.0;
            if w.open { w.turn((wp.0 >> 16) as i16 as f32 / 120.0, leap) } else { Ok(()) }
        }),
        WM_MBUTTONUP => with(|w| {
            w.pointer = point();
            if w.open { w.show_it() } else { Ok(()) }
        }),
        WM_RBUTTONUP | WM_XBUTTONUP => with(|w| if w.open { w.back() } else { Ok(()) }),
        WM_CAPTURECHANGED | WM_CANCELMODE => {
            with(|w| {
                w.let_go();
                Ok(())
            });
            return DefWindowProcW(h, m, wp, lp);
        }
        RELOAD => with(|w| {
            w.times = Times::read();
            // Made anew at once, or as soon as nobody uses it.
            tell(LOOKS);
            Ok(())
        }),
        #[cfg(feature = "shots")]
        STALL => std::thread::sleep(Duration::from_secs(60)),
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_HOTKEY => with(|w| w.back()),
        NEWS => with(|w| w.heard()),
        COVERED => with(|w| w.covered()),
        MELTED => with(|w| if wp.0 as u32 == desk::turn() && w.icons == Icons::Out { w.uncover() } else { Ok(()) }),
        WM_TIMER => with(|w| match wp.0 {
            T_OPEN => {
                let _t = Timed("open");
                w.felt()
            }
            // Not while a hand is on it.
            T_NEAR if w.grab.is_some() => Ok(()),
            T_NEAR => w.close(),
            T_SURE => w.sure(),
            T_REST => w.at_rest(),
            T_LAND => w.land(),
            T_UNCOVER => w.uncover(),
            T_IDLE => {
                w.stop(T_IDLE);
                doze();
                Ok(())
            }
            T_PHOTO => {
                w.stop(T_PHOTO);
                if w.icons == Icons::Away {
                    w.take_photos();
                    desk::show(false);
                }
                Ok(())
            }
            T_ICONS => w.watch_icons(),
            T_SETTLE => {
                w.stop(T_SETTLE);
                w.refill(w.top)
            }
            T_CLEAR => {
                w.stop(T_CLEAR);
                w.rings[1].clear();
                w.rings[1].glass.hide()?;
                w.frost.SetIsVisible(false)?;
                w.back.visual.SetIsVisible(false)
            }
            T_LAUNCH => {
                w.stop(T_LAUNCH);
                w.close()
            }
            T_AGAIN => {
                w.stop(T_AGAIN);
                if w.icons == Icons::Away {
                    w.begun = true;
                    desk::show(false);
                }
                Ok(())
            }
            _ => Ok(()),
        }),
        PAUSE | RESUME => with(|w| {
            w.paused = m == PAUSE;
            let was = w.open;
            w.close()?;
            w.mask();
            if w.paused {
                w.drop_icons()?;
                w.step_back();
            }
            // What has changed during the game can be seen to now.
            tell(LOOKS);
            // Else that comes once it has closed.
            if was { Ok(()) } else { w.ready() }
        }),
        // Several of these come at once. Colours alone say nothing about the icons.
        LOOKS | WM_DWMCOLORIZATIONCOLORCHANGED => {
            SetTimer(Some(h), 98, 400, Some(anew));
        }
        WM_SETTINGCHANGE if lp.0 != 0 && PCWSTR(lp.0 as _).as_wide() == w!("ImmersiveColorSet").as_wide() => {
            SetTimer(Some(h), 98, 400, Some(anew));
        }
        WM_SETTINGCHANGE | WM_DISPLAYCHANGE | WM_DPICHANGED => {
            SetTimer(Some(h), 99, 800, Some(anew));
        }
        QUIT | WM_CLOSE => PostQuitMessage(0),
        WM_ENDSESSION if wp.0 != 0 => {
            desk::show(true);
        }
        WM_DESTROY => {}
        _ => {
            if m == EXPLORER.with(|e| e.get()) {
                // Explorer has started again, with all icons.
                with(|w| {
                    w.timer(T_AGAIN, Duration::from_millis(2500));
                    Ok(())
                });
            }
            return DefWindowProcW(h, m, wp, lp);
        }
    }
    LRESULT(0)
}
thread_local!(static EXPLORER: std::cell::Cell<u32> = const { std::cell::Cell::new(0) });
/// Makes everything anew when the screen or the colours are not what it was made for.
unsafe extern "system" fn anew(h: HWND, _: u32, id: usize, _: u32) {
    let _ = KillTimer(Some(h), id);
    with(|w| {
        // Another screen may be as large and still show everything at another size.
        let scale = GetDpiForWindow(w.show) as f32 / 96.0 * w.look.size * w.built.0 as f32 / 100.0;
        let screen = w.screen == (GetSystemMetrics(SM_CXSCREEN) as f32, GetSystemMetrics(SM_CYSCREEN) as f32) && (w.scale - scale).abs() < 0.01;
        // Never under the pointer or in a game: `at_rest` and `RESUME` look again.
        let still = !w.open && !w.paused && w.icons == Icons::Away && w.sky.Children()?.Count()? == 0;
        if !screen || still && (w.look.stamp != Look::stamp() || w.built != build()) {
            PostQuitMessage(1);
        } else if id == 99 && !w.paused {
            // The icons may still be somewhere else now.
            let _ = w.ask.send(Ask::Desk);
        }
        Ok(())
    });
}
pub fn running() -> Option<HWND> {
    unsafe { FindWindowW(CLASS, None).ok() }
}
pub fn tell(m: u32) {
    if let Some(h) = running() {
        unsafe {
            let _ = PostMessageW(Some(h), m, WPARAM(0), LPARAM(0));
        }
    }
}

pub fn run() -> Result<()> {
    // One from before may be on its way out.
    if running().is_some() {
        tell(QUIT);
        let _ = (0..30).any(|_| running().is_none() || { std::thread::sleep(Duration::from_millis(100)); false });
    }
    let _queue = crate::host::queue()?;
    crate::host::watch_files(|| tell(LOOKS));
    crate::host::end_with_parent(|| tell(QUIT));
    let mut first = true;
    let mut again: Vec<Instant> = vec![];
    let out = loop {
        match session(first) {
            Ok(true) => {
                first = false;
                // One screen after the other may come and go, but not without end.
                again.retain(|t| t.elapsed() < Duration::from_secs(60));
                again.push(Instant::now());
                if again.len() > 40 {
                    desk::report(Some("draw"));
                    break Err(Error::from(E_FAIL));
                }
            }
            Ok(false) => break Ok(()),
            Err(e) => {
                // Without a picture of our own there is no way to get the icons, so they stay.
                desk::report(Some("draw"));
                break Err(e);
            }
        }
    };
    desk::show(true);
    out
}
/// Returns true when it is to be made anew.
fn session(first: bool) -> Result<bool> {
    unsafe {
        let look = Look::read();
        let hi = GetModuleHandleW(None)?;
        for (name, p) in [(CLASS, Some(proc as _)), (SHOW, None)] {
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(p.unwrap_or(crate::host::plain)), hInstance: hi.into(), lpszClassName: name, hCursor: LoadCursorW(None, IDC_ARROW)?, ..Default::default() });
        }
        let (w, h) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        let common = WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST;
        let show = CreateWindowExW(common | WS_EX_TRANSPARENT | WS_EX_LAYERED, SHOW, w!(""), WS_POPUP, 0, 0, w, h, None, None, Some(hi.into()), None)?;
        let _ = SetLayeredWindowAttributes(show, COLORREF(0), 255, LWA_ALPHA);
        let yes = BOOL(1);
        let _ = DwmSetWindowAttribute(show, DWMWA_USE_HOSTBACKDROPBRUSH, &yes as *const _ as _, 4);
        let hand = Hand::new(CLASS, crate::app::NAME, common, hi.into())?;
        let input = hand.hwnd;
        // One pixel is enough where the pointer has to stop.
        let next = !MonitorFromPoint(POINT { x: -2, y: h / 2 }, MONITOR_DEFAULTTONULL).is_invalid();
        EXPLORER.with(|e| e.set(RegisterWindowMessageW(w!("TaskbarCreated"))));

        let gfx = Gfx::new()?;
        gfx.shared.set_family(&look.font);
        let built = build();
        let s = GetDpiForWindow(show) as f32 / 96.0 * look.size * built.0 as f32 / 100.0;
        let c = &gfx.compositor;
        let target = c.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(show, false)?;
        let make = || c.CreateContainerVisual();
        let (root, sky) = (make()?, make()?);
        root.SetSize(Vector2 { X: w as f32, Y: h as f32 })?;
        target.SetRoot(&root)?;
        // The glow of the bar, turned on its side.
        let touch = Touch::new(&gfx, (150.0 * s, 620.0 * s), look.pal.accent.alpha(0.55))?;
        let style = GlassStyle::new(&gfx, if look.live { Backdrop::Live } else { Backdrop::Solid }, s, if look.pal.dark { 1.0 } else { 0.55 })?;
        let rings = [Ring::new(&gfx, Dims::of(false, built.1), &look, &style, s, (w as f32, h as f32))?, Ring::new(&gfx, Dims::of(true, built.1), &look, &style, s, (w as f32, h as f32))?];
        let label = Glass::new(&gfx, (w as f32, h as f32))?;
        label.style(&style, &look.pal)?;
        label.set_anchor(0.0, 0.5)?;
        let words = gfx.layer()?;
        let tied = make()?;
        tied.Children()?.InsertAtTop(&words.visual)?;
        label.content.Children()?.InsertAtTop(&tied)?;
        label.pin(&tied, 320.0 * s, 48.0 * s)?;
        let corner = Corner::new(&gfx, s, look.pal.accent)?;
        for v in [&sky.cast::<Visual>()?, &corner.visual.cast()?, &touch.visual.cast()?, &rings[1].carrier.visual.cast()?, &rings[0].carrier.visual.cast()?, &label.root.cast()?] {
            root.Children()?.InsertAtTop(v)?;
        }
        let axle = &rings[0].axle;
        let (hub, cup, glow, back) = (gfx.layer()?, gfx.layer()?, gfx.layer()?, gfx.layer()?);
        glow.visual.SetOpacity(0.0)?;
        cup.visual.SetOpacity(0.0)?;
        hub.visual.Children()?.InsertAtTop(&cup.visual)?;
        for v in [&hub.visual, &glow.visual] {
            axle.Children()?.InsertAtTop(v)?;
        }
        let doors = (0..3).map(|_| Ok((gfx.layer()?, gfx.layer()?))).collect::<Result<Vec<_>>>()?;
        for (sign, light) in &doors {
            light.visual.SetOpacity(0.0)?;
            // Below the middle: what is above the first wheel once the second is open leaves them out.
            axle.Children()?.InsertBelow(&sign.visual, &rings[0].pin.visual)?;
            axle.Children()?.InsertBelow(&light.visual, &sign.visual)?;
        }
        let dots = (0..4).map(|_| gfx.layer()).collect::<Result<Vec<_>>>()?;
        for d in &dots {
            axle.Children()?.InsertAtTop(&d.visual)?;
        }
        // The first wheel blurs a little below the second: what is drawn there already, softened, and a breath of its colour
        // so that the way back can be read on it.
        let frost = make()?;
        let src = CompositionEffectSourceParameter::Create(h!("below"))?;
        let blur = c.CreateEffectFactory(&effect::Effect::blur(src.cast::<windows::Graphics::Effects::IGraphicsEffectSource>()?, 2.6 * s))?.CreateBrush()?;
        blur.SetSourceParameter(h!("below"), &c.CreateBackdropBrush()?)?;
        let veil = c.CreateColorBrushWithColor(ui_color(look.pal.solid.alpha(0.34)))?;
        let r = INNER.disc * s;
        for b in [blur.cast::<CompositionBrush>()?, veil.cast()?] {
            let v = c.CreateSpriteVisual()?;
            v.SetSize(Vector2 { X: 2.0 * r, Y: 2.0 * r })?;
            v.SetBrush(&b)?;
            frost.Children()?.InsertAtTop(&v)?;
        }
        frost.SetSize(Vector2 { X: 2.0 * r, Y: 2.0 * r })?;
        frost.SetOffset(Vector3 { X: -r, Y: -r, Z: 0.0 })?;
        frost.SetIsVisible(false)?;
        back.visual.SetOffset(Vector3 { X: (-70.0 * s).round(), Y: (-SIGN * s).round(), Z: 0.0 })?;
        // The middle stays clear when the wheel around it blurs.
        axle.Children()?.InsertAbove(&frost, &rings[0].pin.visual)?;
        axle.Children()?.InsertAtTop(&back.visual)?;

        let (ask, asks) = channel();
        let (to, news) = channel();
        scout::start(asks, to, input, NEWS);
        let wheel = Wheel {
            show, input, hand, times: Times::read(), built, bad: 0, edge: if next { (4.0 * s) as i32 } else { 1 }, away: None, gfx, look, scale: s, screen: (w as f32, h as f32), _target: target, touch, corner, feel: None, filling: false, rings, hub, cup, glow, doors, dots, frost, back, label, words, said: Default::default(), sky, copies: vec![], soft: false, leaving: None, fresh: false, tracked: false,
            library: Library::default(), desk: None, photos: HashMap::new(), begun: !first, pics: HashMap::new(), asked: Default::default(), y: h as f32 / s / 2.0, open: false, top: 0, path: vec![], left: None, grab: None, spun: (Instant::now(), 0), middle: ("", ""), paused: false, spot: Spot::None, down: None, turned: 0.0,
            icons: Icons::Away, used: Instant::now(), hold: Instant::now(), pointer: POINT::default(), told: false, cleared: false, lights: vec![], ask, news,
        };
        // Known before they are needed the first time.
        let _ = wheel.ask.send(Ask::Desk);
        let _ = wheel.ask.send(Ask::Files);
        wheel.mask();
        // The icons go once there is a picture of them, or else soon after.
        if first {
            wheel.timer(T_AGAIN, Duration::from_millis(3000));
        }
        WHEEL.set(Some(wheel));
        let hook = SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, None, Some(on_front), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        let _ = UnhookWinEvent(hook);
        let icons = WHEEL.take().map(|w| w.icons);
        if icons.is_some_and(|i| i != Icons::Away) {
            desk::show(m.wParam.0 == 0);
        }
        let _ = DestroyWindow(show);
        Ok(m.wParam.0 == 1)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_turns_without_end() {
        assert_eq!((at(0, 5), at(5, 5), at(-1, 5), at(-11, 5), at(3, 0)), (Some(0), Some(0), Some(4), Some(4), None));
    }
    #[test]
    fn only_what_can_be_seen_has_a_place() {
        assert_eq!(in_sight(&INNER, 0.0, 0.0), -4..=4);
        assert_eq!(in_sight(&INNER, 0.0, -52.0), -4..=6, "all on the way are there");
        for (outer, count) in [(false, 5), (false, 7), (false, 9), (true, 5), (true, 7), (true, 9)] {
            let d = Dims::of(outer, count);
            // Whatever can still be made out lies fully on the screen.
            let last = d.sight - d.step;
            assert!(AXLE + polar(last, d.ring).0 - PIC * 0.5 > 0.0, "{outer} {count}");
            assert_eq!((last / d.step * 2.0).round() as u32 + 1, count + if outer { 2 } else { 0 });
        }
    }
    #[test]
    fn a_slow_hand_goes_one_by_one() {
        assert_eq!([0, 3, 5, 7, 99].map(|s| pace(s, 1000)), [1.0, 1.0, 2.0, 3.0, 6.0]);
        assert_eq!(pace(99, 23), 1.0, "a short wheel needs no more");
    }
    #[test]
    fn all_of_it_fits_on_the_wheels() {
        for (outer, inside) in [(false, DOOR + SIDE / 2.0), (true, INNER.disc)] {
            for count in [5, 7, 9] {
                let d = Dims::of(outer, count);
                assert!(d.ring + PIC * 0.7 < d.disc && d.ring - PIC * 0.7 > inside);
                let gap = d.step.to_radians() * d.ring;
                assert!(gap > PIC * 1.3, "{gap}");
            }
        }
        // The signs touch neither the middle nor each other.
        assert!(DOOR - SIDE / 2.0 > HUB + 6.0 && DOORS[2].to_radians() * DOOR > SIDE * 1.4);
    }
}
