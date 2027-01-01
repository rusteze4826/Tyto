//! What the desktop does while music plays and nobody works on it: light flows along the edges of every free screen, and a
//! small player floats in the top right corner. Whoever sits back for a while gets it in the middle, over a blurred wallpaper,
//! and the light fills the screen.
//!
//! While somebody works there is only a slim bar of light in the upper right corner, and the cover for a moment when another song
//! begins. Every click goes through it, and it is gone as soon as the pointer comes near: the button that closes a window is
//! there as well. Once the desktop is free, the light runs out of it around the screen.
//!
//! This is a process of its own. The watcher starts it when something begins to play, it ends some time after the music has,
//! and there is none during a game. As soon as a window opens the light goes out and the player slips into its corner; the
//! pointer brings it back from there. Smooth's pill comes first: while that is out, the player is not. While nothing of it can be seen, nothing is listened to, drawn or counted.
//!
//! On the desktop everything wears the accent that Windows has from the wallpaper. Only on the whole screen it is in the
//! colours of the cover, or in all of them. `dj.rs` decides what the light does and `light.rs` draws it.
use crate::chorus::{self, Chorus};
use crate::dj::{Dj, HIS};
use crate::ear::{BANDS, BARS};
use crate::egg;
use crate::light::{low, small, Coat, Kit, Lent, Light, Role, STRIP};
use crate::look::{self, dress, Look};
use crate::media::{self, Cmd, Song};
use crate::corner::Corner;
use crate::slider::{Ring, Slider, AROUND, THICK};
use crate::hand::{self, Hand, Part};
use crate::sing::Follow;
use crate::{desk, fault, genre, state, verse, wish, words};
use smooth_compose::glass::{self, fade, go, ui_color};
use smooth_compose::parts::{glide, Frame, Marquee, Wave};
use smooth_compose::play::{Away, Carrier};
use smooth_compose::*;
use smooth_motion::Spring;
use smooth_shapes::color::Color;
use smooth_shapes::{rect, Rect};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::mpsc::Sender;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::System::Threading::INFINITE;
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::*;
use windows_numerics::{Vector2, Vector3};

use crate::app::MUSIC as CLASS;
const SHOW: PCWSTR = w!("TytoMusicShow");
/// What it is called in the settings: the light, the player, that it comes to the middle, the bar in the corner, and that the
/// light runs along the edges of a free desktop. Without that, the bar stays and opens straight into the whole screen.
pub const SWITCHES: [&str; 5] = ["MusicGlow", "MusicPlayer", "MusicCentre", "MusicStrip", "MusicEdges"];
/// Off until somebody wants them: light on the main screen only, leaving the whole screen by moving, and rest on battery.
pub const MORE: [&str; 3] = ["MusicMainOnly", "MusicLeaveByMoving", "MusicPluggedOnly"];
/// Lets the graphics card paint the whole screen in 4K.
pub const CARD: &str = "SceneCard";
/// Which scenes there are to see, as `dj.rs` counts them: the normal ones, those as in games, those as in anime, or all of them.
pub const SCENES: &str = "Scenes";
pub const KINDS: [&str; 4] = ["normal", "games", "anime", "all"];
pub fn kind(st: &serde_json::Value) -> usize {
    KINDS.iter().position(|k| st[SCENES].as_str() == Some(k)).unwrap_or(0)
}
/// So long before the whole screen the bar shows what comes, where there is no light along the edges.
const AHEAD: Duration = Duration::from_millis(3000);
/// What it wears on the whole screen: "album" or "rgb".
pub const TONES: &str = "FullTones";
/// How the cover is shown there: "cover" or "vinyl".
pub const SHAPE: &str = "FullArt";
/// Where the player is on the whole screen: in the middle, or in its corner.
pub const SEAT: &str = "FullPlayer";
pub fn in_corner(st: &serde_json::Value) -> bool {
    st[SEAT].as_str() == Some("corner")
}
pub const QUIT: u32 = WM_APP + 2;
/// The settings have changed.
pub const RELOAD: u32 = WM_APP + 3;
/// The file wheel or the desktop icons are out (1) or away again (0).
pub const BUSY: u32 = WM_APP + 4;
const SONG: u32 = WM_APP + 5;
const LOOKS: u32 = WM_APP + 6;
/// More is known about an artist.
const KIND: u32 = WM_APP + 7;
/// The PC has begun to make a sound, or it no longer does.
const HEARS: u32 = WM_APP + 8;
/// The words of a song were found, or there are none.
const WORDS: u32 = WM_APP + 9;
const WM_MOUSELEAVE: u32 = 0x02A3;

const T_TICK: usize = 1;
const T_FREE: usize = 2;
const T_NEAR: usize = 3;
const T_REST: usize = 4;
const T_FEEL: usize = 5;
const T_CENTRE: usize = 6;
const T_PAUSED: usize = 7;
const T_OVER: usize = 8;
const T_LIGHT: usize = 9;
const T_FOLD: usize = 10;
const T_WHOLE: usize = 11;
const T_SHY: usize = 12;
const T_COVER: usize = 13;

/// Between the player and the edges of the screen.
const GAP: f32 = 12.0;
/// How long the desktop has to be free before anything appears; between two windows it is for a moment.
const FREE: Duration = Duration::from_millis(600);
/// Checks see what becomes of the pointer when nothing answers any more.
#[cfg(feature = "shots")]
const STALL: u32 = WM_APP + 99;
/// Now and then while the pointer is taken: whether it is still wanted here.
const T_SURE: usize = 14;
/// How often in a row something may go wrong before all of it is made anew.
const PATIENCE: u32 = 6;
/// The pointer is held in the very corner before the player comes. The close button of a window is there as well: whoever
/// wants that has clicked long before. A light fills the corner meanwhile, but not to those who only pass by.
const PASS: Duration = Duration::from_millis(220);
/// How large that corner is, and how far the pointer may slip while it is held.
const TIP: f32 = 4.0;
const SLIP: f32 = 10.0;
/// So long after the music has stopped this process ends.
const OVER_WITH: Duration = Duration::from_secs(600);
/// So long the player waits with a new song, in case Smooth tells of it first.
const HOLD: Duration = Duration::from_millis(450);
/// How long the light takes from the bar around the whole screen.
const OPENS: f32 = 1.3;
/// How large the bar is; most of that is only its glow.
const LONG: (f32, f32) = (320.0, 44.0);
/// The cover below it, how far from both edges.
const COVER: f32 = 44.0;
const BELOW: f32 = 20.0;

fn v2(x: f32, y: f32) -> Vector2 {
    Vector2 { X: x, Y: y }
}
fn v3(x: f32, y: f32) -> Vector3 {
    Vector3 { X: x, Y: y, Z: 0.0 }
}

// ---- The light ----
type Tones = [Color; 5];
/// The colour at a place of the ring, 0 to 1 once around.
fn tone(all: &Tones, at: f32) -> Color {
    let x = at.rem_euclid(1.0) * all.len() as f32;
    let (i, k) = (x as usize % all.len(), x.fract());
    // Stays a little with each colour and passes softly to the next.
    all[i].mix(all[(i + 1) % all.len()], k * k * (3.0 - 2.0 * k))
}
struct Screen {
    show: HWND,
    _target: DesktopWindowTarget,
    root: ContainerVisual,
    /// All that shines, to come and go together.
    glow: ContainerVisual,
    light: Light,
    at: RECT,
    /// No window lies on it, and since when. Without a time it has been so for long enough.
    free: bool,
    since: Option<Instant>,
    lit: bool,
    /// Since when it is lit.
    from: Instant,
}
/// While somebody sits back the graphics card may paint the whole screen, if they want that, and only then. It is asked for on the
/// side, takes over once it has all it needs, and is let go of completely when it is over.
#[derive(Default)]
struct Loan {
    /// It is on its way.
    asked: Option<std::sync::mpsc::Receiver<Option<Lent>>>,
    /// It is there and gets its programs ready.
    kit: Option<(Rc<Kit>, windows::Win32::Graphics::Dxgi::IDXGISwapChain2)>,
    /// The sheets for the words on the one of both that does not paint now.
    verse: Option<verse::Verse>,
    /// What paints everywhere else, and goes on when this is over.
    home: Option<(Light, Rc<Kit>)>,
    /// What painted until now stays in front until the other has something to show, for so many pictures more.
    front: Option<(SpriteVisual, u32)>,
    gone: Option<Light>,
    /// It did not work, so nobody tries again.
    never: bool,
}
/// The bar in the upper right corner, in a window that is no higher than itself: one over everything would have
/// Windows put the whole screen together anew for each of its pictures.
struct Strip {
    show: HWND,
    _target: DesktopWindowTarget,
    light: Light,
    cover: Layer,
    on: bool,
    /// The cover is out.
    told: bool,
    /// Another song has begun, whose cover has not been shown yet.
    news: Option<Instant>,
    /// Carries both. The nearer the pointer, the further it is drawn back into the edge.
    slide: ContainerVisual,
    /// How far it is out, 0 to 1, and whether it is only gone because the pointer is there.
    out: f32,
    shy: bool,
    /// How much is to be seen in it of the look the light is about to open with, 0 to 1.
    hint: f32,
    /// How loud each part has been of late, and how much it moves.
    usual: [(f32, f32); BARS],
}

// ---- The player ----
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode {
    /// In its corner, out of sight.
    Away,
    /// Smooth's pill tells of the song itself: only the cover is left.
    Tile,
    Rest,
    /// The pointer is on it, so it shows its keys.
    Open,
    Centre,
    /// Only how it is laid out on the whole screen: in its corner, with the words of the song below it.
    Sing,
}
const ART: f32 = 300.0;
const SMALL: f32 = 76.0;
const KEY: f32 = 36.0;
/// How large it is; without a length to show, as on the radio, it does without the bar at the bottom.
const OPEN: (f32, f32) = (332.0, 146.0);
const CENTRE: (f32, f32) = (348.0, 450.0);
const BAR: f32 = 42.0;
const HIGH: f32 = 56.0;
/// How much the large one grows when it shows its keys.
const ROW: f32 = 44.0;
/// How large the keys are for what is seldom changed: the light, the whole screen, and its colours.
const SIDE: f32 = 28.0;
/// What the pointer can be on: the three keys, the bar, and the three small ones.
const LINE: usize = 3;
const GLOW: usize = 4;
const FULL: usize = 5;
const HUES: usize = 6;
const VINYL: usize = 7;
const TOP: usize = 8;
const SINGS: usize = 9;
const MOVES: usize = 10;
const WORLDS: usize = 11;
/// From here on a line of the words, to go there.
const VERSE: usize = 100;
/// In the order they are drawn.
const SMALL_KEYS: [usize; 8] = [GLOW, FULL, HUES, VINYL, TOP, SINGS, MOVES, WORLDS];
/// How much of the record the cover takes up, as its label.
const LABEL: f32 = 0.68;
/// How fast it turns, in degrees a second. A real one would be too fast to see what is on it.
const TURNS: f32 = 80.0;
/// Where each of them is, seen from the upper left corner of the player. `less`: how much is missing where there is no bar.
/// The bar can be taken hold of a little above and below it.
fn place(spot: usize, centre: bool, less: f32) -> Option<Rect> {
    let y = CENTRE.1 - 10.0 - less;
    let side = |x: f32, y: f32| rect(x, y, SIDE, SIDE);
    Some(match (spot, centre) {
        (0..=2, false) => rect(97.0 + spot as f32 * KEY, 56.0, KEY, KEY),
        (0..=2, true) => rect((CENTRE.0 - 3.0 * KEY) / 2.0 + spot as f32 * KEY, y, KEY, KEY),
        (LINE, false) => rect(10.0, 98.0, ART + 12.0, 26.0),
        (LINE, true) => rect(18.0, 402.0, ART + 12.0, 26.0),
        (GLOW, false) => side(205.0, 60.0),
        (GLOW, true) => side(20.0, y + 4.0),
        (FULL, false) => side(233.0, 60.0),
        (TOP, false) => side(261.0, 60.0),
        (FULL, true) => side(CENTRE.0 - 20.0 - SIDE, y + 4.0),
        (HUES, true) => side(20.0 + SIDE + 4.0, y + 4.0),
        (VINYL, true) => side(20.0 + 2.0 * (SIDE + 4.0), y + 4.0),
        (SINGS, true) => side(CENTRE.0 - 24.0 - 2.0 * SIDE, y + 4.0),
        (MOVES, true) => side(CENTRE.0 - 28.0 - 3.0 * SIDE, y + 4.0),
        (MOVES, false) => side(289.0, 60.0),
        // Only on the whole screen, in the place of what is of no use there.
        (WORLDS, true) => side(20.0, y + 4.0),
        (WORLDS, false) => side(233.0, 60.0),
        _ => return None,
    })
}
const PREV: char = '\u{F8AC}';
const NEXT: char = '\u{F8AD}';
const PLAY: char = '\u{F5B0}';
const PAUSE: char = '\u{F8AE}';

struct Player {
    glass: Glass,
    carrier: Carrier,
    /// Its origin is the upper right corner of the glass; everything on it is placed from there.
    _hold: ContainerVisual,
    art: ContainerVisual,
    /// The cover as the label of a record: all of it, which hops with the beat, what turns, the record, and the light on it.
    stage: ContainerVisual,
    turn: ContainerVisual,
    disc: Layer,
    shine: Layer,
    vinyl: bool,
    pressed: bool,
    /// How far it has turned, how fast it does, and how high it hops.
    spin: f32,
    speed: f32,
    hop: f32,
    round: CompositionRoundedRectangleGeometry,
    small: Layer,
    big: Layer,
    words: ContainerVisual,
    lines: Layer,
    passing: Option<Marquee>,
    large: Layer,
    wave: Wave,
    /// All keys, and the light below the one the pointer is on.
    pad: ContainerVisual,
    keys: Layer,
    sides: [Layer; 8],
    glow: Frame,
    slider: Slider,
    /// How far the song is, around the small cover.
    ring: Ring,
    /// The large one shows its keys.
    awake: bool,
    /// On the whole screen it is in its corner: since somebody wants it there, or since the words of the song need the room.
    aside: bool,
    /// The words are listed below it, and whether they or the scene decide where it is.
    sings: bool,
    bound: bool,
    chorus: Chorus,
    /// What the key below the pointer does, in place of the artist.
    hint: Option<&'static str>,
    /// The colours of the picture, faintly in the glass around it.
    aura: SpriteVisual,
    aura_tint: CompositionColorBrush,
    _aura_mask: Layer,
    /// The song says how long it is.
    timed: bool,
    /// How wide it is at rest, and its words.
    wide: f32,
    text: f32,
    picture: Option<Rc<Bitmap>>,
    /// How far the bar was drawn last, and which second it named.
    drawn: f32,
    second: i64,
}
impl Player {
    fn new(gfx: &Rc<Gfx>, look: &Look, s: f32, screen: (f32, f32)) -> Result<Player> {
        let c = &gfx.compositor;
        let make = || c.CreateContainerVisual();
        let glass = Glass::new(gfx, screen)?;
        glass.style(&GlassStyle::new(gfx, if look.live { Backdrop::Live } else { Backdrop::Solid }, s, if look.pal.dark { 1.0 } else { 0.55 })?, &look.pal)?;
        glass.set_anchor(1.0, 0.0)?;
        let carrier = Carrier::new(gfx, &glass)?;
        carrier.stow()?;
        let (hold, art, words) = (make()?, make()?, make()?);
        glass.content.Children()?.InsertAtTop(&hold)?;
        glass.pin(&hold, 0.0, 0.0)?;
        let (small, big, lines, large, keys) = (gfx.layer()?, gfx.layer()?, gfx.layer()?, gfx.layer()?, gfx.layer()?);
        // The picture as large as it ever gets, and a smaller one for the corner: shrunk that far, the large one would flicker.
        let whole = v2(ART * s, ART * s);
        art.SetSize(whole)?;
        let round = c.CreateRoundedRectangleGeometry()?;
        round.SetSize(whole)?;
        art.SetClip(&c.CreateGeometricClipWithGeometry(&round)?)?;
        small.visual.SetScale(Vector3 { X: ART / SMALL, Y: ART / SMALL, Z: 1.0 })?;
        big.visual.SetOpacity(0.0)?;
        let (stage, turn, disc, shine) = (make()?, make()?, gfx.layer()?, gfx.layer()?);
        turn.SetSize(whole)?;
        turn.SetCenterPoint(v3(ART * s / 2.0, ART * s / 2.0))?;
        turn.Children()?.InsertAtTop(&small.visual)?;
        turn.Children()?.InsertAtTop(&big.visual)?;
        art.Children()?.InsertAtTop(&turn)?;
        // The middle of the record, seen from the upper right corner of the large player.
        stage.SetCenterPoint(v3((24.0 + ART / 2.0 - CENTRE.0) * s, (24.0 + ART / 2.0) * s))?;
        for v in [&disc.visual.cast::<Visual>()?, &art.cast()?, &shine.visual.cast()?] {
            stage.Children()?.InsertAtTop(v)?;
        }
        disc.visual.SetOpacity(0.0)?;
        shine.visual.SetOpacity(0.0)?;
        words.Children()?.InsertAtTop(&lines.visual)?;
        let wave = Wave::new(gfx, rect(0.0, 0.0, 26.0, 20.0).scale(s), look.pal.accent)?;
        let (slider, ring) = (Slider::new(gfx, ART, s, &look.pal)?, Ring::new(gfx, 40.0, 14.0, s, &look.pal)?);
        const N: u32 = 64;
        let mut px = Vec::with_capacity((N * N * 4) as usize);
        for i in 0..N * N {
            let at = |v: u32| (v as f32 + 0.5) / N as f32 * 2.0 - 1.0;
            let far = (at(i % N).powi(2) + at(i / N).powi(2)).min(1.0);
            px.extend([((1.0 - far).powi(2) * 255.0).round() as u8; 4]);
        }
        let (b, aura_mask) = (Bitmap::new(N, N, px), gfx.layer()?);
        aura_mask.paint(N as f32, N as f32, 1.0, |p| p.image(&b, p.area(), 0.0, 1.0))?;
        aura_mask.stretch()?;
        let (aura, aura_tint, mask) = (c.CreateSpriteVisual()?, c.CreateColorBrush()?, c.CreateMaskBrush()?);
        mask.SetSource(&aura_tint)?;
        mask.SetMask(aura_mask.brush())?;
        aura.SetBrush(&mask)?;
        aura.SetSize(whole)?;
        aura.SetOpacity(if look.pal.dark { 0.34 } else { 0.22 })?;
        let glow = Frame::new(gfx, (CENTRE.0 * s, (CENTRE.1 + ROW) * s), 0.0, look.pal.raised)?;
        let (pad, sides) = (make()?, [gfx.layer()?, gfx.layer()?, gfx.layer()?, gfx.layer()?, gfx.layer()?, gfx.layer()?, gfx.layer()?, gfx.layer()?]);
        let chorus = Chorus::new(gfx, s)?;
        pad.Children()?.InsertAtTop(&glow.visual)?;
        for l in [&keys].into_iter().chain(&sides) {
            pad.Children()?.InsertAtTop(&l.visual)?;
            l.visual.SetOpacity(0.0)?;
        }
        large.visual.SetOpacity(0.0)?;
        slider.visual.SetOpacity(0.0)?;
        for v in [&aura.cast::<Visual>()?, &ring.visual.cast()?, &stage.cast()?, &words.cast()?, &large.visual.cast()?, &wave.visual.cast()?, &slider.visual.cast()?, &pad.cast()?, &chorus.visual.cast()?] {
            hold.Children()?.InsertAtTop(v)?;
        }
        Ok(Player { glass, carrier, _hold: hold, art, stage, turn, disc, shine, vinyl: false, pressed: false, spin: 0.0, speed: 0.0, hop: 0.0, round, small, big, words, lines, passing: None, large, wave, pad, keys, sides, glow, slider, ring, awake: false, aside: false, sings: false, bound: false, chorus, hint: None, aura, aura_tint, _aura_mask: aura_mask, timed: true, wide: 200.0, text: 60.0, picture: None, drawn: -1.0, second: -1 })
    }
    /// While words fill the whole screen it stays in its corner, and shows its keys there.
    fn as_laid(&self, m: Mode) -> Mode {
        match m {
            Mode::Centre if self.aside && self.sings => Mode::Sing,
            Mode::Centre if self.aside => if self.awake { Mode::Open } else { Mode::Rest },
            _ => m,
        }
    }
    /// How high it is above the words.
    fn head(&self) -> f32 {
        if self.awake { OPEN.1 - if self.timed { 0.0 } else { BAR } } else { HIGH }
    }
    /// How large it is, without what lies beyond the screen.
    fn size(&self, m: Mode) -> (f32, f32) {
        let less = if self.timed { 0.0 } else { BAR };
        match self.as_laid(m) {
            Mode::Away | Mode::Rest => (self.wide, HIGH),
            Mode::Tile => (HIGH, HIGH),
            Mode::Open => (OPEN.0, OPEN.1 - less),
            Mode::Sing => (OPEN.0, self.head() + chorus::HIGH),
            Mode::Centre => (CENTRE.0, CENTRE.1 - less + if self.awake { ROW } else { 0.0 }),
        }
    }
    /// Where its upper left corner is, on a screen this large. The large one only grows downwards when it shows its keys.
    fn corner(&self, m: Mode, (dw, dh): (f32, f32)) -> (f32, f32) {
        let (w, h) = self.size(m);
        match self.as_laid(m) {
            Mode::Centre => (((dw - w) / 2.0).round(), ((dh - h + if self.awake { ROW } else { 0.0 }) / 2.0).round()),
            _ => (dw - w - GAP, GAP),
        }
    }
    fn place(&self, spot: usize, m: Mode) -> Option<Rect> {
        let centre = self.as_laid(m) == Mode::Centre;
        // On the whole screen the colours and the words are of more use than what is not there then.
        let spot = match spot {
            HUES if m == Mode::Centre && !centre => TOP,
            SINGS if m == Mode::Centre && !centre => GLOW,
            GLOW | TOP | FULL if m == Mode::Centre && !centre => return None,
            GLOW if centre => return None,
            MOVES if m != Mode::Centre || self.bound => return None,
            WORLDS if m != Mode::Centre => return None,
            _ => spot,
        };
        place(spot, centre, if self.timed { 0.0 } else { BAR }).filter(|_| spot != LINE || self.timed)
    }
    /// Everything finds its place on the same spring, so it stays one piece on the way.
    fn lay(&mut self, m: Mode, s: f32, (sw, sh): (f32, f32), on: Option<Spring>, time: Duration) -> Result<()> {
        let (w, h) = self.size(m);
        let (dw, dh) = (sw / s, sh / s);
        let (x, y) = self.corner(m, (dw, dh));
        let (whole, m) = (m, self.as_laid(m));
        let centre = m == Mode::Centre;
        let (at, radius) = (rect(x, y, w, h), match m {
            Mode::Centre => 32.0,
            Mode::Open | Mode::Sing => 28.0,
            _ => 22.0,
        });
        self.glass.move_to(Shape { rect: at.scale(s), radius: radius * s }, on)?;
        let put = |v: &Visual, x: f32, y: f32| glide(v, ((x - w) * s).round(), (y * s).round(), on);
        let ((ax, ay, art, r), text, wave, bar) = match m {
            Mode::Sing if !self.awake => ((16.0, 14.0, 40.0, 14.0), (68.0, 16.0), (w - 46.0, 24.0), None),
            Mode::Away | Mode::Rest | Mode::Tile => ((8.0, 8.0, 40.0, 14.0), (59.0, 10.0), (w.max(self.wide) - 42.0, 18.0), None),
            Mode::Open | Mode::Sing => ((16.0, 16.0, SMALL, 16.0), (106.0, 16.0), (w - 44.0, 64.0), Some((16.0, 111.0))),
            Mode::Centre if self.vinyl => ((24.0 + ART * (1.0 - LABEL) / 2.0, 24.0 + ART * (1.0 - LABEL) / 2.0, ART * LABEL, ART * LABEL / 2.0), (24.0, 342.0), (w - 50.0, 350.0), Some((24.0, 415.0))),
            Mode::Centre => ((24.0, 24.0, ART, 20.0), (24.0, 342.0), (w - 50.0, 350.0), Some((24.0, 415.0))),
        };
        put(&self.art.cast()?, ax, ay)?;
        let k = art / ART;
        for (o, n, v) in [(self.art.cast::<CompositionObject>()?, h!("Scale.X"), k), (self.art.cast()?, h!("Scale.Y"), k), (self.round.cast()?, h!("CornerRadius.X"), r * s / k), (self.round.cast()?, h!("CornerRadius.Y"), r * s / k)] {
            // What still turns stays round until it is upright, or its corners would be missing.
            let after = if self.spin != 0.0 && !(centre && self.vinyl) && v != k { Duration::from_millis(130) } else { Duration::ZERO };
            go(&o, n, None, v, on, after)?;
        }
        // The record grows out of the picture and goes back into it.
        let record = centre && self.vinyl;
        let (rx, ry, wide) = if record { (24.0, 24.0, ART) } else { (ax, ay, art) };
        for l in [&self.disc, &self.shine] {
            put(&l.visual.cast()?, rx, ry)?;
            for n in [h!("Scale.X"), h!("Scale.Y")] {
                go(&l.visual, n, None, wide / ART, on, Duration::ZERO)?;
            }
            fade(&l.visual, None, record as u8 as f32, time, Duration::ZERO)?;
        }
        if !record {
            // Upright again, the shorter way round.
            let from = if self.spin > 180.0 { self.spin - 360.0 } else { self.spin };
            go(&self.turn, h!("RotationAngleInDegrees"), (from != 0.0).then_some(from), 0.0, on.map(|_| Spring::new(40.0, 1.0)), Duration::ZERO)?;
            for n in [h!("Scale.X"), h!("Scale.Y")] {
                go(&self.stage, n, None, 1.0, on, Duration::ZERO)?;
            }
            (self.spin, self.speed, self.hop) = (0.0, 0.0, 0.0);
        }
        // The light of the picture reaches as far around it as the picture is wide.
        put(&self.aura.cast()?, rx - wide * 0.75, ry - wide * 0.75)?;
        for n in [h!("Scale.X"), h!("Scale.Y")] {
            go(&self.aura, n, None, wide / ART * 2.5, on, Duration::ZERO)?;
        }
        put(&self.words.cast()?, text.0, text.1)?;
        put(&self.wave.visual.cast()?, wave.0, wave.1)?;
        if bar.is_none() {
            put(&self.ring.visual.cast()?, ax - AROUND, ay - AROUND)?;
        }
        put(&self.chorus.visual.cast()?, 16.0, if m == Mode::Sing { self.head() } else { HIGH })?;
        // The keys stay where they were last seen until they have faded.
        let keys = m == Mode::Open || (centre || m == Mode::Sing) && self.awake;
        if keys || centre {
            put(&self.pad.cast()?, 0.0, 0.0)?;
            for (l, spot) in [(&self.keys, 0)].into_iter().chain(self.sides.iter().zip(SMALL_KEYS)) {
                let r = self.place(spot, whole).or(self.place(FULL, whole)).unwrap_or_default();
                glide(&l.visual, (r.x * s).round(), (r.y * s).round(), on)?;
            }
        }
        if let Some((x, y)) = bar {
            put(&self.slider.visual.cast()?, x, y)?;
        }
        if centre {
            put(&self.large.visual.cast()?, text.0, text.1)?;
        }
        let see = |v: &Visual, yes: bool| fade(v, None, yes as u8 as f32, time, Duration::ZERO);
        see(&self.big.visual.cast()?, centre)?;
        see(&self.large.visual.cast()?, centre)?;
        see(&self.words.cast()?, !centre && m != Mode::Tile)?;
        // Where there is a key for moving it, that key takes the place of the bars.
        see(&self.wave.visual.cast()?, m != Mode::Tile && (centre || !keys || self.place(MOVES, whole).is_none()))?;
        see(&self.chorus.visual.cast()?, m == Mode::Sing)?;
        for (i, l) in [&self.keys].into_iter().chain(&self.sides).enumerate() {
            see(&l.visual.cast()?, keys && (i == 0 || self.place(SMALL_KEYS[i - 1], whole).is_some()))?;
        }
        see(&self.slider.visual.cast()?, bar.is_some() && self.timed)?;
        see(&self.ring.visual.cast()?, bar.is_none() && self.timed)?;
        if !keys {
            self.glow.hide(time)?;
            self.slider.swell(THICK[0], on)?;
            self.slider.pull(0.0, on)?;
        }
        Ok(())
    }
    /// The cover as a record, or as it is. The record is only made for whoever wants to see it.
    fn press_vinyl(&mut self, on: bool, s: f32) -> Result<()> {
        self.vinyl = on;
        if !on || std::mem::replace(&mut self.pressed, true) {
            return Ok(());
        }
        let (m, white) = (ART / 2.0, |a: f32| Color::WHITE.alpha(a));
        self.disc.paint(ART, ART, s, |p| {
            p.circle(m, m, m - 0.5, smooth_shapes::color::rgb(0x0d0d10));
            // Grooves, some wider apart where one song ends and the next begins.
            let (from, n) = (m * LABEL + 5.0, 20);
            for i in 0..n {
                let far = from + (m - 5.0 - from) * i as f32 / (n - 1) as f32;
                p.arc(m, m, far, 0.7, 0.0, 1.0, white(if i % 7 == 6 { 0.17 } else { 0.05 + 0.03 * (i % 3) as f32 }));
            }
            p.arc(m, m, m - 1.2, 1.0, 0.0, 1.0, white(0.16));
        })?;
        self.shine.paint(ART, ART, s, |p| {
            let (r, wide) = (m * (1.0 + LABEL) / 2.0, m * (1.0 - LABEL) - 6.0);
            // Light from the upper left lies on it and stays there while it turns.
            for at in [0.875, 0.375] {
                for i in 1..=5 {
                    let k = 0.017 * i as f32;
                    p.arc(m, m, r, wide, at - k, at + k, white(0.022));
                }
            }
            p.arc(m, m, m * LABEL, 1.4, 0.0, 1.0, Color::BLACK.alpha(0.55));
            p.circle(m, m, 10.0, smooth_shapes::color::rgb(0x0d0d10));
            p.arc(m, m, 10.0, 0.8, 0.0, 1.0, white(0.22));
            p.circle(m, m, 3.0, white(0.75));
        })
    }
    /// The record goes on turning and hops with the beat.
    fn play_vinyl(&mut self, dt: f32, pulse: f32, playing: bool) -> Result<()> {
        let to = |v: f32, now: f32, slow: f32| v + (now - v) * (1.0 - (-dt / slow).exp());
        self.speed = to(self.speed, if playing { TURNS } else { 0.0 }, 0.5);
        self.spin = (self.spin + self.speed * dt).rem_euclid(360.0);
        self.hop = to(self.hop, pulse, if pulse > self.hop { 0.03 } else { 0.07 });
        glass::put(&self.turn, h!("RotationAngleInDegrees"), self.spin)?;
        let k = 1.0 + 0.05 * self.hop;
        glass::put(&self.stage, h!("Scale.X"), k)?;
        glass::put(&self.stage, h!("Scale.Y"), k)
    }
    /// How far the song is, drawn again only when that can be seen.
    fn progress(&mut self, song: &Song, look: &Look, s: f32, on: Option<Spring>) -> Result<()> {
        let (now, whole) = (song.now(), song.duration);
        self.ring.go(if whole > 0.0 { (now / whole) as f32 } else { 0.0 }, look.motion.panel(), look.motion.reduced)?;
        let x = if whole > 0.0 { (ART * s) * (now / whole) as f32 } else { 0.0 };
        if (x - self.drawn).abs() < 0.5 && now as i64 == self.second {
            return Ok(());
        }
        (self.drawn, self.second) = (x, now as i64);
        self.slider.go(now, whole, &look.pal, on)
    }
    fn paint_keys(&self, song: &Song, look: &Look, s: f32) -> Result<()> {
        self.keys.paint(3.0 * KEY, KEY, s, |p| {
            for (r, (can, g)) in p.area().columns(3, 0.0).into_iter().zip([(song.can_prev, PREV), (true, if song.playing { PAUSE } else { PLAY }), (song.can_next, NEXT)]) {
                p.icon(g, r, 16.0, if can { look.pal.text } else { look.pal.faint });
            }
        })
    }
    /// The small keys show how things are: lit when it is on, faint when it is not.
    /// On the whole screen the colour of Windows has no place.
    fn paint_sides(&self, w: &Wishes, look: &Look, s: f32, centre: bool) -> Result<()> {
        let ink = |on: bool| if !on { look.pal.faint } else if centre { look.pal.text } else { look.pal.accent };
        for (l, what) in self.sides.iter().zip(SMALL_KEYS) {
            l.paint(SIDE, SIDE, s, |p| match what {
                // Bars that hang from the edge of a screen, the longest in its corner.
                TOP => {
                    p.fill(rect(6.4, 8.0, 15.2, 1.8), 0.9, ink(w.strip));
                    for (i, tall) in [3.0, 5.5, 9.0].into_iter().enumerate().filter(|_| w.strip) {
                        p.fill(rect(11.2 + i as f32 * 4.0, 9.0, 2.4, tall), 1.2, ink(true));
                    }
                }
                GLOW => for (i, tall) in [6.0, 13.0, 9.0, 4.0].into_iter().enumerate() {
                    let tall = if w.glow { tall } else { 2.4 };
                    p.fill(rect(6.6 + i as f32 * 4.0, (SIDE - tall) / 2.0, 2.4, tall), 1.2, ink(w.glow));
                },
                // Lines of a verse, and the one that is sung.
                SINGS => for (i, (long, thick)) in [(9.0, 1.8), (15.0, 2.6), (11.0, 1.8)].into_iter().enumerate() {
                    // Beside the player all of them start on the left.
                    p.fill(rect(if w.beside && w.words { 6.5 } else { (SIDE - long) / 2.0 }, 7.6 + 5.4 * i as f32 - thick / 2.0 + 1.0, long, thick), thick / 2.0, if i == 1 || !w.words { ink(w.words) } else { ink(true).alpha(0.55) });
                },
                // A screen, and where the player is on it.
                MOVES => {
                    p.stroke(rect(5.5, 7.5, 17.0, 13.0), 3.4, 1.5, ink(true));
                    p.fill(if w.aside { rect(14.6, 9.9, 5.6, 4.0) } else { rect(10.7, 11.2, 6.6, 5.6) }, 1.3, ink(true));
                }
                // The world, a pad for games, a star, or a bit of everything.
                WORLDS => p.icon(['\u{E909}', '\u{E7FC}', '\u{E734}', '\u{E8B1}'][w.kind], p.area(), 14.0, ink(true)),
                FULL => p.icon(if centre && w.centre { '\u{E73F}' } else { '\u{E740}' }, p.area(), 13.0, ink(w.centre)),
                VINYL => {
                    let (m, c) = (SIDE / 2.0, ink(w.vinyl));
                    p.arc(m, m, 7.0, 1.4, 0.0, 1.0, c);
                    p.arc(m, m, 4.4, 1.2, 0.04, 0.21, c);
                    p.arc(m, m, 4.4, 1.2, 0.54, 0.71, c);
                    p.circle(m, m, 1.7, c);
                }
                _ if w.rgb => for (i, c) in [look::rainbow()[0], look::rainbow()[2], look::rainbow()[3]].into_iter().enumerate() {
                    let a = (i as f32 / 3.0 - 0.25) * std::f32::consts::TAU;
                    p.circle(SIDE / 2.0 + 4.4 * a.cos(), SIDE / 2.0 + 0.6 + 4.4 * a.sin(), 3.1, c);
                },
                _ => p.icon('\u{E93C}', p.area(), 14.0, look.pal.text),
            })?;
        }
        Ok(())
    }
    /// The words. The hint takes the place of the artist while the pointer is on a small key.
    fn write(&self, song: &Song, look: &Look, s: f32) -> Result<()> {
        let pal = &look.pal;
        let style = |size: f32, weight: u16, color: Color| TextStyle { size, weight, align: Align::Left, color, wrap: false };
        let below = self.hint.unwrap_or(&song.artist);
        let y = if below.is_empty() { 9.0 } else { 0.0 };
        self.lines.paint(self.text.max(if self.hint.is_some() { 184.0 } else { 0.0 }), 38.0, s, |p| {
            if self.passing.is_none() {
                p.text(&song.title, rect(0.0, y, p.size.0, 19.0), style(13.0, 600, pal.text));
            }
            p.text(below, rect(0.0, 18.0, p.size.0, 17.0), style(11.5, 400, pal.dim));
        })?;
        self.large.paint(ART - 44.0, 52.0, s, |p| {
            p.text(&song.title, rect(0.0, 0.0, p.size.0, 28.0), style(19.0, 600, pal.text));
            p.text(below, rect(0.0, 28.0, p.size.0, 20.0), style(13.5, 400, pal.dim));
        })
    }
    fn paint(&mut self, gfx: &Rc<Gfx>, song: &Song, new_picture: bool, look: &Look, s: f32, tint: Color) -> Result<()> {
        let pal = &look.pal;
        if new_picture {
            self.picture = song.cover.as_ref().map(|c| Bitmap::new(c.w, c.h, c.bgra.clone()));
            for (l, size) in [(&self.small, SMALL), (&self.big, ART)] {
                l.paint(size, size, s, |p| match &self.picture {
                    Some(b) => p.image(b, p.area(), 0.0, 1.0),
                    None => {
                        p.fill(p.area(), 0.0, tint.mix(Color::BLACK, 0.35));
                        p.icon('\u{EC4F}', p.area(), size * 0.42, Color::WHITE.alpha(0.92));
                    }
                })?;
            }
            // On the graphics chip there are two paintings of it now; the picture itself is not needed there.
            self.picture = None;
            fade(&self.art, Some(0.2), 1.0, look.motion.verse().1, Duration::ZERO)?;
        }
        let style = |size: f32, weight: u16, color: Color| TextStyle { size, weight, align: Align::Left, color, wrap: false };
        let wide = |t: &str, size: f32, weight: u16| gfx.shared.measure(t, size, weight, None).0.ceil() + 2.0;
        self.text = wide(&song.title, 13.0, 600).max(wide(&song.artist, 11.5, 400)).clamp(56.0, 184.0);
        self.wide = 59.0 + self.text + 14.0 + 26.0 + 16.0;
        let long = wide(&song.title, 13.0, 600) > self.text;
        let y = if song.artist.is_empty() { 9.0 } else { 0.0 };
        if let Some(m) = self.passing.take() {
            self.words.Children()?.Remove(&m.visual)?;
        }
        if long && !look.motion.reduced {
            let m = Marquee::new(gfx, rect(0.0, y, self.text, 19.0).scale(s), s, &song.title, style(13.0, 600, pal.text))?;
            self.words.Children()?.InsertAtTop(&m.visual)?;
            self.passing = Some(m);
        }
        self.write(song, look, s)?;
        self.wave.color(gfx, tint)?;
        self.slider.tint(tint, pal)?;
        self.ring.tint(tint, pal)?;
        self.aura_tint.SetColor(ui_color(tint))?;
        self.drawn = -1.0;
        self.paint_keys(song, look, s)
    }
}

/// Whether the pointer in the corner means the player.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Sense {
    Ready,
    /// It rests there since then.
    Feeling(Instant),
    /// Something was clicked there: it did not. Counts until it has left.
    Not,
}
struct Wishes {
    glow: bool,
    player: bool,
    centre: bool,
    strip: bool,
    edges: bool,
    rgb: bool,
    vinyl: bool,
    /// The kind of music may be asked for.
    genre: bool,
    /// Which scenes there are to see.
    kind: usize,
    /// Its words are shown on the whole screen, and may be looked up for that; and that beside the player, not in the scene.
    words: bool,
    beside: bool,
    /// The player keeps to its corner there.
    aside: bool,
    /// Light on the main screen alone.
    main: bool,
    /// Moving the pointer is enough to leave the whole screen.
    shy: bool,
    /// Nothing moves on battery.
    plugged: bool,
    /// How long things take.
    stay: Duration,
    corner: Duration,
    paused: Duration,
    cover: Duration,
    light: Duration,
    sit: Duration,
    keys: Duration,
    round: f32,
    /// How the scenes behave.
    feel: Feel,
    bright: f32,
    rate: u32,
    /// How many lines a picture has at most, 0 for as many as it takes to look good.
    detail: u32,
    /// In 4K the graphics card paints the whole screen.
    card: bool,
}
/// What somebody wants otherwise about the scenes: how long one stays, how long a change takes, how fast they move and how
/// hard the beat pushes them. One is usual.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Feel {
    pub stay: f32,
    pub blend: f32,
    pub speed: f32,
    pub power: f32,
}
impl Feel {
    pub const USUAL: Feel = Feel { stay: 1.0, blend: 1.0, speed: 1.0, power: 1.0 };
}
impl Wishes {
    fn read() -> Wishes {
        let v = state::read();
        #[cfg(feature = "shots")]
        let v = match std::env::var("TYTO_TONES") {
            Ok(t) => serde_json::json!({ "FullTones": t, "FullArt": std::env::var("TYTO_ART").unwrap_or_default() }),
            _ => v,
        };
        let [glow, player, centre, strip, edges] = SWITCHES.map(|k| state::unless_off(&v, k));
        let [main, shy, plugged] = MORE.map(|k| state::on(&v, k));
        Wishes {
            glow, player, centre, strip, edges, rgb: v[TONES].as_str() == Some("rgb"), vinyl: v[SHAPE].as_str() == Some("vinyl"), genre: state::on(&v, genre::SWITCH), words: state::on(&v, words::SWITCH), beside: words::beside(&v), aside: in_corner(&v), kind: kind(&v), main, shy, plugged,
            stay: wish::PLAYER_STAY.time(&v), corner: wish::CORNER_HOLD.time(&v), paused: wish::PAUSED_STAY.time(&v), cover: wish::COVER_STAY.time(&v), light: wish::LIGHT_AFTER.time(&v),
            sit: wish::FULL_AFTER.time(&v), keys: wish::KEYS_STAY.time(&v), round: wish::ROUND.of(&v) as f32 / 1000.0,
            feel: Feel { stay: wish::SCENE_STAY.share(&v), blend: wish::BLEND.share(&v), speed: wish::SPEED.share(&v), power: wish::POWER.share(&v) },
            bright: wish::BRIGHT.share(&v), rate: wish::RATE.of(&v), detail: wish::DETAIL.of(&v), card: state::on(&v, CARD),
        }
    }
}
struct Music {
    input: HWND,
    hand: Hand,
    /// How often something has gone wrong since it last went well for a while.
    bad: (u32, Instant),
    /// Escape leaves the whole screen; it belongs to others again right after.
    escape: bool,
    gfx: Rc<Gfx>,
    look: Look,
    /// The accent before this one, and since when it is this one.
    hue: (Color, Instant),
    scale: f32,
    size: (f32, f32),
    screens: Vec<Screen>,
    strip: Strip,
    /// Something has the main screen for itself, such as a film.
    whole: bool,
    veil: ContainerVisual,
    player: Player,
    mode: Mode,
    song: Option<Song>,
    /// Since when it is paused.
    paused: Option<Instant>,
    wishes: Wishes,
    /// The colours that are left and those that come, and since when.
    from: Tones,
    to: Tones,
    since: Instant,
    kit: Rc<Kit>,
    loan: Loan,
    dj: Dj,
    /// How far the light fills the screen, 0 to 1.
    full: f32,
    /// How far the colours have gone round.
    turn: f32,
    /// How far the drawings have gone over to all colours, 0 to 1.
    round: f32,
    /// What they wear of the cover, and how much of it.
    album: ([Color; 5], f32),
    /// The words of the song, and what draws them if there are any.
    lines: words::Lines,
    /// Finds out when they are really sung, and which moment of the words it is now.
    follow: Follow,
    said: f32,
    verse: RefCell<Option<verse::Verse>>,
    last: Instant,
    even: Even,
    ticks: u32,
    running: bool,
    /// Only whether there is any sound is listened for.
    door: bool,
    /// The wheel or the icons need the room.
    busy: bool,
    /// Smooth's bar is out and shows the music itself. Two of them would be one too many.
    pill: bool,
    /// The process that bar belongs to, and how we hear of it.
    smooth: Option<(u32, HWINEVENTHOOK)>,
    hold: Instant,
    /// Where the bar is held, in seconds of the song.
    held: Option<f64>,
    /// Where the player was sent, and when.
    sought: Option<(f64, Instant)>,
    sense: Sense,
    corner: Corner,
    filling: bool,
    /// The player came to where the pointer already was, so that did not ask for it. Counts until it has left.
    under: bool,
    pointer: POINT,
    entered: POINT,
    /// When somebody last did something here. Windows' own clock may not notice: with it alone the large player could come back
    /// at once, over and over, and take every click.
    touched: Option<Instant>,
    tracked: bool,
    spot: Option<usize>,
    down: Option<usize>,
    cmd: Sender<Cmd>,
}
/// The screen shows its pictures evenly, but we are woken for them now a little sooner and now a little later. What moves
/// by the clock on the wall would tremble by that much, so it moves by the clock of the screen, and what is left over is made
/// up for so slowly that nobody sees it.
#[derive(Default)]
struct Even {
    usual: f32,
    owed: f32,
    off: u32,
}
impl Even {
    /// `patient`: one more picture is kept ready. Then a late one is mostly made up for by the next, and nobody sees it.
    fn step(&mut self, dt: f32, patient: bool) -> f32 {
        if patient && dt < self.usual * 2.6 && (self.owed + dt - self.usual).abs() < self.usual * 3.0 {
            self.off = 0;
            self.usual += (dt - self.usual) * 0.01;
            self.owed += dt - self.usual;
            let back = (self.owed * 0.08).clamp(-0.06 * self.usual, 0.06 * self.usual);
            self.owed -= back;
            return self.usual + back;
        }
        if (dt - self.usual).abs() > self.usual * 0.45 {
            // One was missed, or the screen has another pace by now.
            self.off += 1;
            if self.off > 6 {
                (self.usual, self.owed, self.off) = (dt, 0.0, 0);
            }
            return dt;
        }
        self.off = 0;
        self.usual += (dt - self.usual) * 0.02;
        self.owed += dt - self.usual;
        let back = (self.owed * 0.08).clamp(-0.06 * self.usual, 0.06 * self.usual);
        self.owed -= back;
        self.usual + back
    }
}
thread_local!(static MUSIC: RefCell<Option<Music>> = const { RefCell::new(None) });
fn with(f: impl FnOnce(&mut Music) -> Result<()>) {
    MUSIC.with(|m| {
        if let Ok(mut m) = m.try_borrow_mut() {
            if let Some(m) = m.as_mut() {
                if let Err(e) = f(m) {
                    fault::note("music", &format!("{:#010x}", e.code().0), false);
                    m.bad = if m.bad.1.elapsed() > Duration::from_secs(20) { (1, Instant::now()) } else { (m.bad.0 + 1, m.bad.1) };
                    if m.bad.0 >= PATIENCE {
                        // Something half drawn must not stay in the way.
                        m.hand.reach(None, false);
                        unsafe { quits(line!()) };
                    }
                }
            }
        }
    })
}
/// Ends this one, and whoever watches begins it anew.
unsafe fn quits(line: u32) {
    fault::log(&format!("music: begins anew, {line}"));
    #[cfg(feature = "shots")]
    beat::say(&format!("QUITS at {line}"));
    PostQuitMessage(1);
}
/// Whether a screen may have light now: along the edges when that is wanted, and always with the large player.
fn shines(edges: bool, whole: bool) -> bool {
    edges || whole
}
/// Checks move a pointer of their own, never the one of whoever sits here.
fn pretending() -> bool {
    cfg!(feature = "shots") && std::env::var_os("TYTO_STAY").is_some()
}
/// How long nobody has touched mouse or keyboard.
fn untouched() -> Duration {
    #[cfg(feature = "shots")]
    if let Some(ms) = std::env::var("TYTO_UNTOUCHED").ok().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| t.trim().parse().ok()) {
        return Duration::from_millis(ms);
    }
    unsafe {
        let mut i = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        if !GetLastInputInfo(&mut i).as_bool() {
            return Duration::ZERO;
        }
        Duration::from_millis(GetTickCount().wrapping_sub(i.dwTime) as u64)
    }
}
/// Whether Smooth's bar is out on this screen, and which process it is. Put away, a strip of two dots is left of it.
fn smooth(at: &RECT) -> (bool, Option<u32>) {
    let (mut h, mut out, mut pid) = (None, false, None);
    unsafe {
        // Windows that come and go meanwhile may lead back to where it began.
        for _ in 0..16 {
            let Ok(w) = FindWindowExW(None, h, w!("SmoothShell"), None) else { break };
            h = Some(w);
            let (mut r, mut p) = (RECT::default(), 0);
            GetWindowThreadProcessId(w, Some(&mut p));
            pid = Some(p).filter(|p| *p != 0);
            if IsWindowVisible(w).as_bool() && GetWindowLongW(w, GWL_EXSTYLE) as u32 & WS_EX_TRANSPARENT.0 == 0 && GetWindowRect(w, &mut r).is_ok() {
                out |= (r.right - r.left).min(r.bottom - r.top) > 12 && taken(&[r], at);
            }
        }
    }
    (out, pid)
}
/// Whether Windows saves power, and whether it runs on battery.
fn power() -> (bool, bool) {
    let mut p = SYSTEM_POWER_STATUS::default();
    let ok = unsafe { GetSystemPowerStatus(&mut p) }.is_ok();
    (ok && p.SystemStatusFlag == 1, ok && p.ACLineStatus == 0)
}
/// Whether something lies on this screen. What only touches its edge belongs to the one beside it.
fn taken(all: &[RECT], s: &RECT) -> bool {
    all.iter().any(|r| r.right.min(s.right) - r.left.max(s.left) > 40 && r.bottom.min(s.bottom) - r.top.max(s.top) > 40)
}
/// A bass that goes on and on would stand at the top all the time. So each part of the bar moves around what is usual for it,
/// as far as there is room for, and only a little further where it is loud.
fn swing(v: f32, (usual, moves): (f32, f32)) -> f32 {
    let k = ((v - usual) / (2.0 * moves + 0.04)).clamp(-1.0, 1.0);
    ((0.45 + 0.45 * k) * (0.35 + 0.75 * usual)).clamp(0.0, 1.0)
}
/// How far the bar is out with the pointer `x` from the right edge and `y` from the upper one, when it reaches `below`.
fn aim((x, y): (f32, f32), below: f32) -> f32 {
    // On a screen next to this one it is nowhere near.
    if x >= 0.0 || y < 0.0 {
        return 1.0;
    }
    let far = (-x - LONG.0 * 0.7).max(0.0).hypot((y - below).max(0.0));
    let k = ((far - 12.0) / 130.0).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}
fn whole_now() -> bool {
    // Checks have windows of their own making.
    #[cfg(feature = "shots")]
    if let Some(f) = std::env::var_os("TYTO_IDLE") {
        return std::fs::read_to_string(f).is_ok_and(|t| t.trim() == "2");
    }
    desk::full_screen()
}
fn free_now(screens: &[RECT]) -> Vec<bool> {
    #[cfg(feature = "shots")]
    if let Some(f) = std::env::var_os("TYTO_IDLE") {
        let on = std::fs::read_to_string(f).is_ok_and(|t| t.trim() == "1");
        return vec![on; screens.len()];
    }
    let all = desk::covers();
    screens.iter().map(|s| !taken(&all, s)).collect()
}

impl Music {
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
    fn playing(&self) -> bool {
        self.song.as_ref().is_some_and(|s| s.playing)
    }
    fn saving(&self) -> bool {
        let (saver, battery) = power();
        saver || battery && self.wishes.plugged
    }
    /// And it can be heard here, not only on the phone or the television that the player steers. The light, the bar and the whole
    /// screen are for that alone; the small player still shows what plays, since its keys work there too.
    fn audible(&self) -> bool {
        self.playing() && media::sounds()
    }

    // ---- What there is to see ----
    /// Looks whether the screens are free. That they are not counts at once; that they are, once it has lasted.
    fn see(&mut self, sure: bool) -> Result<()> {
        self.pill()?;
        let now = free_now(&self.screens.iter().map(|s| s.at).collect::<Vec<_>>());
        let (mut wait, mut news) = (false, false);
        for (s, f) in self.screens.iter_mut().zip(now) {
            if s.free != f {
                if f && !sure {
                    wait = true;
                } else {
                    (s.free, s.since, news) = (f, Some(Instant::now()), true);
                }
            }
        }
        let whole = self.wishes.strip && whole_now();
        if whole != std::mem::replace(&mut self.whole, whole) {
            news = true;
        }
        // Nobody says when a film no longer has the screen for itself.
        if whole && self.playing() {
            self.timer(T_WHOLE, Duration::from_secs(2));
        }
        if wait {
            self.timer(T_FREE, FREE);
        }
        if news {
            self.decide()?;
        }
        self.mask();
        Ok(())
    }
    fn decide(&mut self) -> Result<()> {
        if !self.running && self.playing() {
            media::doubt();
        }
        let (m, playing, saving, was) = (self.look.motion, self.audible(), self.saving(), self.screens[0].lit);
        for i in 0..self.screens.len() {
            let whole = i == 0 && self.mode == Mode::Centre;
            let mut lit = self.wishes.glow && playing && self.screens[i].free && !saving && (i == 0 || !self.wishes.main) && shines(self.wishes.edges, whole);
            // Whoever has only just come to the desktop gets it later.
            let wait = self.screens[i].since.map_or(Duration::ZERO, |t| self.wishes.light.saturating_sub(t.elapsed()));
            if lit && !self.screens[i].lit && !wait.is_zero() && self.mode != Mode::Centre {
                lit = false;
                self.timer(T_LIGHT, wait);
            }
            if lit != self.screens[i].lit {
                self.screens[i].lit = lit;
                #[cfg(feature = "shots")]
                beat::say(&format!("light {i} {lit}, over the whole screen {whole}"));
                if lit {
                    self.screens[i].from = Instant::now();
                    self.wake(self.screens[i].show, whole);
                    self.dj.enter();
                }
                // Out of the bar and over the whole screen at once, without a stop at the edges; and back the same way.
                if i == 0 && !self.wishes.edges {
                    self.full = lit as u8 as f32;
                }
                let time = match (m.reduced, lit) {
                    (true, _) => Duration::ZERO,
                    (_, true) => Duration::from_millis(350),
                    _ => Duration::from_millis(260),
                };
                fade(&self.screens[i].glow, None, if lit { self.wishes.bright } else { 0.0 }, time, Duration::ZERO)?;
            }
        }
        let want = !self.screens[0].lit && self.wishes.strip && playing && !self.whole && !saving && !m.reduced && !matches!(self.mode, Mode::Open | Mode::Centre);
        let near = want && if self.strip.on { self.strip.out < 0.01 && self.aim() == 0.0 } else { self.aim() == 0.0 };
        if near {
            self.timer(T_SHY, Duration::from_millis(60));
        }
        self.hang(want && !near, was, near)?;
        let shown = self.playing() || self.paused.is_some_and(|t| t.elapsed() < self.wishes.paused);
        let here = self.here() && shown;
        match self.mode {
            Mode::Away if here => self.come(self.small())?,
            Mode::Rest | Mode::Tile if !here => self.leave()?,
            Mode::Rest | Mode::Tile => self.change(self.small())?,
            Mode::Open if self.song.is_none() || !self.wishes.player => self.leave()?,
            Mode::Centre if !here => {
                self.change(Mode::Rest)?;
                if self.mode != Mode::Away {
                    self.leave()?;
                }
            }
            Mode::Centre if !playing || !self.wishes.centre => self.change(Mode::Rest)?,
            _ => {}
        }
        self.hear()?;
        if m.reduced {
            // Nothing moves then, but there is light.
            (0..self.screens.len()).filter(|i| self.screens[*i].lit).try_for_each(|i| self.draw(i, false))?;
        }
        self.mask();
        self.arm();
        self.timer(T_REST, Duration::from_millis(1300));
        Ok(())
    }
    /// The bar comes and goes. The light of the whole screen grows out of it and gathers in it again.
    fn hang(&mut self, on: bool, was: bool, near: bool) -> Result<()> {
        if on == std::mem::replace(&mut self.strip.on, on) {
            return Ok(());
        }
        #[cfg(feature = "shots")]
        beat::say(&format!("bar {on}"));
        if on {
            self.wake(self.strip.show, false);
        }
        // Drawn back into the edge it has gone already, and it comes out of there again.
        if !on && near {
            self.strip.shy = true;
            return self.hide_cover(Duration::ZERO);
        }
        if on {
            let shy = std::mem::take(&mut self.strip.shy);
            self.slide(if shy { 0.0 } else { self.aim() })?;
            if shy {
                glass::put(&self.strip.light.visual, h!("Scale.X"), 1.0)?;
                return fade(&self.strip.light.visual, None, 1.0, Duration::ZERO, Duration::ZERO);
            }
        }
        let (v, wide) = (self.strip.light.visual.clone(), self.size.0 / (LONG.0 * self.scale));
        // From the light it comes and into the light it goes; otherwise it is only a small thing that opens and closes.
        let (small, time) = match (on, if on { was } else { self.screens[0].lit }) {
            (true, true) => (wide * 0.6, 260),
            (true, false) => (0.25, 260),
            (false, true) => (wide, 620),
            _ => (0.25, 200),
        };
        if !on {
            self.hide_cover(Duration::from_millis(time.min(200)))?;
        }
        let spring = Some(Spring::new(if on { 11.0 } else { 7.0 }, 1.0));
        go(&v, h!("Scale.X"), on.then_some(small), if on { 1.0 } else { small }, spring, Duration::ZERO)?;
        fade(&v, None, on as u8 as f32, Duration::from_millis(time), Duration::ZERO)
    }
    /// How far out it should be with the pointer where it is: all of it from a good way off, nothing where it would be in the way.
    fn aim(&self) -> f32 {
        let c = self.cursor();
        let below = if self.strip.told { BELOW + COVER } else { 26.0 };
        aim(((c.x as f32 - self.size.0) / self.scale, c.y as f32 / self.scale), below)
    }
    fn slide(&mut self, out: f32) -> Result<()> {
        self.strip.out = out;
        #[cfg(feature = "shots")]
        if let Some(f) = std::env::var_os("TYTO_SLIDE") {
            let _ = std::fs::write(f, format!("{out:.3}"));
        }
        self.strip.slide.SetOffset(v3(0.0, -(1.0 - out) * LONG.1 * self.scale))?;
        self.strip.slide.SetOpacity((out * 1.6).min(1.0))
    }
    /// The cover drops out of the bar when another song has begun, unless the player shows it already.
    fn tell(&mut self) -> Result<()> {
        if self.strip.news.is_some_and(|t| t.elapsed() > self.wishes.cover) || self.mode != Mode::Away {
            self.strip.news = None;
        }
        let Some(cover) = self.song.as_ref().and_then(|s| s.cover.clone()).filter(|_| self.strip.on && self.strip.news.is_some()) else { return Ok(()) };
        (self.strip.news, self.strip.told) = (None, true);
        let (b, l) = (Bitmap::new(cover.w, cover.h, cover.bgra.clone()), &self.strip.cover);
        l.paint(COVER, COVER, self.scale, |p| {
            p.fill(p.area(), 12.0, Color::BLACK.alpha(0.4));
            p.image(&b, rect(1.0, 1.0, COVER - 2.0, COVER - 2.0), 11.0, 1.0);
        })?;
        let (k, on) = (self.scale, Some(Spring::new(13.0, 0.72)));
        go(&l.visual, h!("Offset.Y"), Some(-COVER * k), BELOW * k, on, Duration::ZERO)?;
        fade(&l.visual, Some(0.0), 1.0, Duration::from_millis(220), Duration::ZERO)?;
        self.timer(T_COVER, self.wishes.cover);
        Ok(())
    }
    fn hide_cover(&mut self, time: Duration) -> Result<()> {
        self.stop(T_COVER);
        if !std::mem::take(&mut self.strip.told) {
            return Ok(());
        }
        go(&self.strip.cover.visual, h!("Offset.Y"), None, -COVER * self.scale, Some(Spring::new(11.0, 1.0)), Duration::ZERO)?;
        fade(&self.strip.cover.visual, None, 0.0, time, Duration::ZERO)
    }
    /// It may stay in sight although nobody asked for it.
    fn here(&self) -> bool {
        self.wishes.player && self.song.is_some() && self.screens[0].free && !self.busy && (self.mode != Mode::Away || self.pill || Instant::now() >= self.hold)
    }
    /// How it hangs in its corner.
    fn small(&self) -> Mode {
        if self.pill { Mode::Tile } else { Mode::Rest }
    }
    /// Looks whether Smooth's bar is out. Where it is, Windows says by itself; this also finds a Smooth that has started anew.
    fn pill(&mut self) -> Result<()> {
        let (out, pid) = smooth(&self.screens[0].at);
        if self.smooth.map(|s| s.0) != pid {
            unsafe {
                if let Some((_, h)) = self.smooth.take() {
                    let _ = UnhookWinEvent(h);
                }
                self.smooth = pid.map(|p| (p, SetWinEventHook(EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE, None, Some(on_pill), p, 0, WINEVENT_OUTOFCONTEXT)));
            }
        }
        if std::mem::replace(&mut self.pill, out) != out {
            if out {
                return self.decide();
            }
            self.timer(T_FREE, Duration::from_millis(250));
        }
        Ok(())
    }
    /// The windows come and go; while they are away nothing is composed for us.
    fn wake(&self, h: HWND, top: bool) {
        unsafe {
            // Under everything else that lies on top of all windows, such as Smooth's bar, unless it was called.
            let mut after = HWND_TOPMOST;
            if !top {
                let mut w = GetTopWindow(None).ok();
                for _ in 0..512 {
                    let Some(x) = w.filter(|x| GetWindowLongW(*x, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 != 0) else { break };
                    if x != h && IsWindowVisible(x).as_bool() {
                        after = x;
                    }
                    w = GetWindow(x, GW_HWNDNEXT).ok();
                }
            }
            let _ = SetWindowPos(h, Some(after), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
        }
    }
    /// Once everything has come to rest, give back what is not needed.
    fn at_rest(&mut self) -> Result<()> {
        // Not from under the light in the corner: it may take longer to fill.
        if self.filling && self.mode == Mode::Away {
            return Ok(());
        }
        self.stop(T_REST);
        for (i, s) in self.screens.iter().enumerate() {
            if !s.lit && (i > 0 || self.mode == Mode::Away) {
                unsafe {
                    let _ = ShowWindow(s.show, SW_HIDE);
                }
            }
        }
        if !self.strip.on {
            unsafe {
                let _ = ShowWindow(self.strip.show, SW_HIDE);
            }
        }
        if self.mode != Mode::Centre {
            // Nobody else may find the card taken.
            self.clear_front()?;
            self.lend()?;
            self.clear_front()?;
        }
        if self.mode == Mode::Away {
            self.player.glass.hide()?;
            if self.look.stamp != Look::stamp() && !self.recolor()? {
                unsafe { quits(line!()) };
            }
        }
        if !self.running {
            self.gfx.trim();
            self.kit.rest();
        }
        Ok(())
    }
    /// Listens and moves only while there is something to see that dances.
    fn hear(&mut self) -> Result<()> {
        let seen = self.mode != Mode::Away || self.strip.on || self.screens.iter().any(|s| s.lit);
        let want = self.audible() && !self.look.motion.reduced && !self.saving() && seen;
        // Otherwise somebody only minds the door: until there is something to hear, and that it goes on where nothing moves.
        let door = self.playing() && !want && !self.saving() && (seen || !media::sounds());
        if door != std::mem::replace(&mut self.door, door) && !want && !self.running {
            if door { media::listen(false) } else { media::stop_listening() }
        }
        // The screens set the pace while there is light on one; the bars of the player alone need only a clock.
        if want && !self.strip.on && !self.screens.iter().any(|s| s.lit) {
            self.timer(T_TICK, Duration::from_millis(16));
        } else {
            self.stop(T_TICK);
        }
        if want == self.running {
            return Ok(());
        }
        self.running = want;
        if want {
            self.last = Instant::now();
            media::listen(true);
        } else {
            if door { media::listen(false) } else { media::stop_listening() }
            self.dj.bands = [0.0; BANDS];
            // The bars lie down softly.
            self.player.wave.set(&self.dj.bands, Duration::from_millis(250))?;
        }
        Ok(())
    }
    fn tones(&self) -> Tones {
        let k = (self.since.elapsed().as_secs_f32() / 0.9).min(1.0);
        std::array::from_fn(|i| self.from[i].mix(self.to[i], k * k * (3.0 - 2.0 * k)))
    }
    /// The accent of Windows, on its way from the one before.
    fn accent(&self) -> Color {
        let k = (self.hue.1.elapsed().as_secs_f32() / 0.9).min(1.0);
        self.hue.0.mix(self.look.pal.accent, k * k * (3.0 - 2.0 * k))
    }
    /// Another wallpaper brought another accent: everything takes it on where it is, and the light goes on.
    /// Returns false when more than colours is different; then it has to be made anew.
    fn recolor(&mut self) -> Result<bool> {
        let (new, old) = (Look::read(), &self.look);
        if !(new.live && old.live) || new.pal.dark != old.pal.dark || new.font != old.font || new.size != old.size || new.motion != old.motion {
            return Ok(false);
        }
        self.hue = (self.accent(), Instant::now());
        self.look = new;
        let (pal, s) = (self.look.pal, self.scale);
        self.player.glass.style(&GlassStyle::new(&self.gfx, Backdrop::Live, s, if pal.dark { 1.0 } else { 0.55 })?, &pal)?;
        self.player.glow.color(&self.gfx, pal.raised)?;
        self.player.paint_sides(&self.wishes, &self.look, s, self.mode == Mode::Centre)?;
        self.corner.color(pal.accent)?;
        self.tint(true)?;
        // Without a cover the picture is in the accent as well.
        if let Some(song) = self.song.as_ref().filter(|s| s.cover.is_none()) {
            self.player.paint(&self.gfx, song, true, &self.look, s, pal.accent)?;
        }
        self.wear()?;
        Ok(true)
    }
    /// A look with its colours.
    fn coat(&self, n: usize, full: f32, role: Role, pass: (f32, usize, f32)) -> Coat {
        let d = &self.dj;
        Coat { look: n, full, role, pass, wild: self.round * full, old: n == d.from && n != d.to, tones: if n >= HIS {
            egg::Dress { accent: self.accent(), full, cover: self.album, around: (tone(&look::rainbow(), self.turn), self.round) }.tones(n)
        } else { self.tones().map(|c| dress(c, d.energy)) } }
    }
    /// The ribbon, and in it what the light will look like, just before it runs out of there.
    fn draw_strip(&self) -> Result<()> {
        let (l, d) = (&self.strip.light, &self.dj);
        let mut sheet = small(d.sheet(self.size, 0.0, 1.0), l.whole());
        for (i, u) in self.strip.usual.iter().enumerate() {
            let v = &mut sheet[6 + i / 4][i % 4];
            *v = swing(*v, *u);
        }
        if self.strip.told {
            let k = 1.0 + 0.06 * d.bump;
            self.strip.cover.visual.SetScale(Vector3 { X: k, Y: k, Z: 1.0 })?;
        }
        let (k, ribbon) = (d.shown(), Coat { look: STRIP, tones: self.tones().map(|c| dress(c, d.energy)), full: 0.0, role: Role::Stays, pass: (1.0, 0, 0.0), wild: d.round(), old: false });
        // What comes is the light along the edges, or without that the whole screen at once.
        let (hint, full) = (self.strip.hint, !self.wishes.edges as u8 as f32);
        if hint < 0.01 || !l.has(d.to) || d.mix < 1.0 && !l.has(d.from) {
            l.draw(&mut sheet, &[ribbon])
        } else if d.mix < 1.0 {
            l.draw(&mut sheet, &[ribbon, self.coat(d.from, full, Role::Comes, ((1.0 - k) * hint, 0, low(d.from, full))), self.coat(d.to, full, Role::Comes, (k * hint, 0, low(d.to, full)))])
        } else {
            l.draw(&mut sheet, &[ribbon, self.coat(d.to, full, Role::Comes, (hint, 0, low(d.to, full)))])
        }
    }
    /// `back`: on what is still in front while the card gets going.
    fn draw(&self, i: usize, back: bool) -> Result<()> {
        let (s, d) = (&self.screens[i], &self.dj);
        let light = match &self.loan.home {
            Some(h) if back => &h.0,
            _ => &s.light,
        };
        let full = if i == 0 { self.full } else { 0.0 };
        let coat = |n, full, role, pass| self.coat(n, full, role, pass);
        let mut sheet = d.sheet(light.fit([if d.mix < 1.0 { d.from } else { d.to }, d.to], full > 0.5), full, 1.0);
        // It runs out of the bar: slowly at first, and at its end too.
        let k = if self.look.motion.reduced { 1.0 } else { (s.from.elapsed().as_secs_f32() / OPENS).min(1.0) };
        sheet[5][1] = 1.0 - k * k * (3.0 - 2.0 * k);
        let pass = (d.shown(), d.kind, d.odd);
        let goes = if d.mix < 1.0 { Role::Goes } else { Role::Stays };
        // Light can grow over the screen. A drawing cannot, so the one for the desktop passes into the one for the whole screen.
        let whole = |n: usize| if n < HIS { full } else { full.round() };
        let low = if d.mix < 1.0 { d.from } else { d.to };
        let (first, more) = if low >= HIS && full > 0.0 && full < 1.0 { (0.0, true) } else { (whole(low), false) };
        let all = [Some(coat(low, first, goes, pass)), more.then(|| coat(low, 1.0, Role::Comes, (full * full * (3.0 - 2.0 * full), 0, 0.0))), (d.mix < 1.0).then(|| coat(d.to, whole(d.to), Role::Comes, pass))];
        // What is not ready yet is never waited for: that could take half a second.
        let all: Vec<_> = all.into_iter().flatten().filter(|c| light.has(c.look)).collect();
        if all.is_empty() {
            return light.blank();
        }
        // The words come once the scene has the whole screen, and go before it leaves.
        let there = ((full - 0.8) / 0.2).clamp(0.0, 1.0);
        let mut verse = self.verse.borrow_mut();
        let said = match (verse.as_mut(), &self.song) {
            (Some(v), Some(_)) if i == 0 && there > 0.0 && light.speaks(v) => {
                let look = if d.shown() > 0.5 { d.to } else { d.from };
                #[cfg(feature = "shots")]
                let from = Instant::now();
                let all = v.show(&self.lines.parts, self.said, |n| words::written(look, n, d.energy), d.energy, there)?;
                #[cfg(feature = "shots")]
                if from.elapsed() > Duration::from_micros(400) {
                    beat::say(&format!("  words set in {:.1} ms", from.elapsed().as_secs_f32() * 1000.0));
                }
                all
            }
            _ => vec![],
        };
        light.play(&mut sheet, &all, &said)
    }
    /// A screen is ready for its next picture.
    fn frame(&mut self, i: usize) -> Result<()> {
        self.tick()?;
        let done = match i.checked_sub(self.screens.len()) {
            None => self.draw(i, false),
            Some(0) => self.draw_strip(),
            _ if self.loan.home.is_some() => self.draw(0, true),
            _ => Ok(()),
        };
        #[cfg(feature = "shots")]
        beat::note();
        if done.is_err() && i == 0 && self.loan.home.is_some() {
            return self.take_back(&format!("{done:?}"));
        }
        if done.is_err() && unsafe { self.gfx.d3d().GetDeviceRemovedReason() }.is_err() {
            // The driver was replaced or has started anew.
            unsafe { quits(line!()) };
            return Ok(());
        }
        if let Some((_, left)) = self.loan.front.as_mut().filter(|_| i == 0 && done.is_ok()) {
            *left -= 1;
            if *left == 0 {
                self.clear_front()?;
            }
        }
        done
    }
    /// The graphics card did not manage. Here it goes on without it.
    fn take_back(&mut self, why: &str) -> Result<()> {
        fault::log(&format!("light: not on the card: {why}"));
        self.loan.never = true;
        self.clear_front()?;
        self.lend()
    }
    /// What painted before goes, now that there is something behind it.
    fn clear_front(&mut self) -> Result<()> {
        if let Some((v, _)) = self.loan.front.take() {
            self.screens[0].glow.Children()?.Remove(&v)?;
            let on = self.verse.get_mut().is_some();
            self.voice(on);
        }
        self.loan.gone = None;
        Ok(())
    }
    /// The sheets for the words belong to the chip that paints what is seen.
    fn voice(&mut self, on: bool) {
        let dev = match &self.loan.home {
            Some(h) if self.loan.front.is_some() => h.1.device().clone(),
            _ => self.kit.device().clone(),
        };
        let verse = self.verse.get_mut();
        if !on {
            *verse = None;
        } else if verse.as_ref().is_none_or(|v| !v.is_on(&dev)) {
            let new = self.loan.verse.take().filter(|v| v.is_on(&dev)).or_else(|| if dev == self.gfx.d3d() { verse::Verse::new(&self.gfx).ok() } else { verse::Verse::apart(&dev).ok() });
            self.loan.verse = std::mem::replace(verse, new);
        }
        // Nothing of a card that is given back stays.
        if self.loan.home.is_none() && self.loan.kit.is_none() {
            self.loan.verse = None;
        }
    }
    /// Has the card paint when it may, and the chip in the processor otherwise.
    fn lend(&mut self) -> Result<()> {
        if self.loan.front.is_some() {
            return Ok(());
        }
        if self.loan.never {
            self.loan.kit = None;
        }
        let want = self.wishes.card && self.wishes.detail >= 2160 && self.mode == Mode::Centre && !self.loan.never && !power().1;
        if !want {
            self.loan.asked = None;
            if let Some((light, kit)) = self.loan.home.take() {
                light.wish(self.wishes.detail);
                self.loan.gone = Some(self.trade(light, kit)?.0);
                let on = self.verse.get_mut().is_some();
            self.voice(on);
            }
            (self.loan.kit, self.loan.verse) = (None, None);
            return Ok(());
        }
        if self.loan.home.is_some() {
            return Ok(());
        }
        if let Some((k, swap)) = &self.loan.kit {
            if k.set([self.dj.from, self.dj.to]) && self.dj.mix >= 1.0 && self.full >= 1.0 {
                let (kit, s) = (k.clone(), &self.screens[0]);
                let light = Light::with(&self.gfx, &kit, self.size, pace(s.show), self.wishes.rate, swap.clone())?;
                light.wish(self.wishes.detail);
                self.loan.kit = None;
                self.kit.rest();
                self.loan.home = Some(self.trade(light, kit)?);
                // Its first picture may take half a second, and until a few are there the other goes on in front.
                if let Some((_, left)) = &mut self.loan.front { *left = 4 }
                fault::log("light: on the card");
            }
            return Ok(());
        }
        match &self.loan.asked {
            None => {
                let ((to, from), size) = (std::sync::mpsc::channel(), self.size);
                let asks = std::thread::Builder::new().name("card".into()).spawn(move || _ = to.send(crate::light::lend(size).ok()));
                self.loan.never = asks.is_err();
                self.loan.asked = Some(from);
            }
            Some(a) => match a.try_recv() {
                Ok(Some(l)) => (self.loan.asked, self.loan.kit, self.loan.verse) = (None, Some((Kit::on(l.dev, true)?, l.swap)), l.verse),
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                _ => (self.loan.asked, self.loan.never) = (None, true),
            },
        }
        Ok(())
    }
    /// From now on this one paints the main screen.
    fn trade(&mut self, light: Light, kit: Rc<Kit>) -> Result<(Light, Rc<Kit>)> {
        let s = &mut self.screens[0];
        s.glow.Children()?.InsertAtBottom(&light.visual)?;
        let was = (std::mem::replace(&mut s.light, light), std::mem::replace(&mut self.kit, kit));
        self.loan.front = Some((was.0.visual.clone(), 2));
        Ok(was)
    }
    fn tick(&mut self) -> Result<()> {
        let dt = self.last.elapsed().as_secs_f32().min(0.1);
        self.last = Instant::now();
        let dt = if self.screens.iter().filter(|s| s.lit).count() < 2 { let patient = self.screens.iter().any(|s| s.lit && s.light.patient()); self.even.step(dt, patient) } else { dt };
        let to = (self.mode == Mode::Centre) as u8 as f32;
        self.full += (to - self.full) * (1.0 - (-dt / if to > self.full { 0.4 } else { 0.16 }).exp());
        if (to - self.full).abs() < 0.008 {
            self.full = to;
        }
        let soon = 1.0 - (-dt / 0.3).exp();
        self.round += (self.wishes.rgb as u8 as f32 - self.round) * soon;
        if self.dj.to >= HIS {
            let cover = self.song.as_ref().and_then(|s| s.cover.as_ref()).and_then(|c| c.parts);
            let k = &mut self.album.1;
            *k += (cover.is_some() as u8 as f32 - *k) * soon;
            if let Some(to) = cover {
                self.album.0 = std::array::from_fn(|i| self.album.0[i].mix(to[i], soon));
            }
        }
        self.dj.weak = self.kit.weak();
        self.dj.feel = self.wishes.feel;
        self.dj.stay_with(self.wishes.kind);
        self.dj.step(&media::heard(), dt, self.full);
        let d = &self.dj;
        // Going round, so that it is as even after a day as in the first minute.
        self.turn = (self.turn + dt / self.wishes.round).fract();
        if self.mode != Mode::Away {
            self.player.wave.put(&d.bands)?;
        }
        if self.mode == Mode::Centre && self.player.vinyl && !self.player.aside {
            self.player.play_vinyl(dt, d.bump, self.song.as_ref().is_some_and(|s| s.playing))?;
        }
        self.ticks = self.ticks.wrapping_add(1);
        if self.mode != Mode::Away && self.held.is_none() && self.ticks % 16 == 0 {
            if let Some(song) = &self.song {
                self.player.progress(song, &self.look, self.scale, None)?;
            }
        }
        if matches!(self.mode, Mode::Open | Mode::Centre) {
            self.player.slider.step(d.run, d.bands[0], self.held.is_some())?;
            if self.ticks % 16 == 0 {
                if self.mode == Mode::Centre && self.wishes.rgb {
                    // All colours, one after the other.
                    self.wear()?;
                }
            }
        }
        self.sing(dt)?;
        self.lend()?;
        // One look after the other is made ready, so that none is late when it is wanted; but none that does not suit the song.
        if self.ticks % 4 == 0 {
            self.kit.warm(self.dj.likely());
            // What goes on when the card is given back has to have this one too.
            if let Some((_, k)) = &self.loan.home {
                k.warm([self.dj.from, self.dj.to]);
            }
            self.dj.late = std::array::from_fn(|l| !self.kit.has(l));
        }
        if self.strip.on {
            for (u, v) in self.strip.usual.iter_mut().zip(self.dj.bars) {
                let k = 1.0 - (-dt / 2.2).exp();
                u.1 += ((v - u.0).abs() - u.1) * k;
                u.0 += (v - u.0) * k;
            }
            // Only while the light waits to come, and not when looks change later on.
            let soon = self.wishes.glow && self.screens[0].free && match self.wishes.edges {
                true => self.screens[0].since.is_some(),
                false => self.wishes.centre && self.mode == Mode::Rest && self.here() && self.rested().saturating_add(AHEAD) > self.wishes.sit,
            };
            self.strip.hint += (soon as u8 as f32 - self.strip.hint) * (1.0 - (-dt / if soon { 0.45 } else { 0.15 }).exp());
            // It gives way faster than it comes back.
            let (to, now) = (self.aim(), self.strip.out);
            let new = to + (now - to) * (-dt / if to < now { 0.05 } else { 0.16 }).exp();
            if (new - now).abs() > 0.0005 {
                self.slide(if (new - to).abs() < 0.004 { to } else { new })?;
            }
            if to == 0.0 && self.strip.out < 0.01 {
                self.decide()?;
            }
        }
        // Few windows come without a word, but some do. What takes the whole screen is let have it soon.
        if self.ticks % 64 == 0 || self.strip.on && self.ticks % 16 == 8 && whole_now() {
            self.see(false)?;
        }
        Ok(())
    }

    /// Goes along with the singer, and lists the words beside the player.
    fn sing(&mut self, dt: f32) -> Result<()> {
        let Some(song) = self.song.as_ref().filter(|_| !self.lines.is_empty()) else { return Ok(()) };
        let heard = media::voices();
        if song.playing {
            for (at, v) in heard {
                // What was heard before the song went on belongs to another place.
                let t = at.checked_duration_since(song.at).map_or_else(|| song.position - song.at.duration_since(at).as_secs_f64(), |d| song.position + d.as_secs_f64());
                self.follow.hear(t as f32, v);
            }
            self.said = self.follow.clock(song.now() as f32 - media::behind(), dt);
        }
        if self.ticks % 512 == 0 && self.follow.sure >= 1.0 {
            words::learned(words::Song { title: song.title.clone(), artist: song.artist.clone(), duration: song.duration }, self.follow.by);
            #[cfg(feature = "shots")]
            beat::say(&format!("the words belong {:+.2} s from where they are", self.follow.by));
        }
        if self.mode == Mode::Centre && self.player.sings {
            let m = self.look.motion;
            let time = if m.reduced { Duration::ZERO } else { Duration::from_millis(260) };
            self.player.chorus.show(self.said, &self.look.pal, m.panel().map(|_| Spring::new(9.5, 1.0)), time)?;
        }
        Ok(())
    }

    // ---- The player comes, goes and changes ----
    fn come(&mut self, to: Mode) -> Result<()> {
        let m = self.look.motion;
        self.quench()?;
        self.mode = to;
        self.under = to != Mode::Open && self.on_it(self.cursor());
        self.wake(self.screens[0].show, to == Mode::Open);
        if self.gfx.recover() {
            unsafe { quits(line!()) };
        }
        self.player.lay(to, self.scale, self.size, None, Duration::ZERO)?;
        self.player.drawn = -1.0;
        self.follow_song()?;
        self.player.glass.show()?;
        let k = 60.0 * self.scale;
        self.player.carrier.enter(Away { x: k, y: -k, scale: 0.6 }, m.emerge(0.5), Duration::ZERO, m.content_in())
    }
    fn leave(&mut self) -> Result<()> {
        let (m, k) = (self.look.motion, 60.0 * self.scale);
        self.mode = Mode::Away;
        self.drop_it()?;
        (self.spot, self.down) = (None, None);
        self.quench()?;
        self.stop(T_NEAR);
        self.timer(T_SHY, Duration::from_millis(300));
        self.player.carrier.leave(Away { x: k, y: -k, scale: 0.72 }, m.sink(), Duration::ZERO, m.sinking(), m.run_up(0.0))?;
        self.hear()?;
        self.mask();
        self.timer(T_REST, Duration::from_millis(1300));
        Ok(())
    }
    fn change(&mut self, to: Mode) -> Result<()> {
        #[cfg(feature = "shots")]
        beat::say(&format!("changes to {}", to as u8));
        crate::fault::log(&format!("changes to {}", to as u8));
        let was = std::mem::replace(&mut self.mode, to);
        if was == to {
            return Ok(());
        }
        self.drop_it()?;
        if to == Mode::Centre {
            self.wake(self.screens[0].show, true);
        }
        self.timer(T_SHY, Duration::from_millis(300));
        let m = self.look.motion;
        // To the middle it takes its time; back it hurries.
        let (on, time) = match (was, to) {
            (_, Mode::Centre) => (m.panel().map(|_| Spring::new(10.5, 0.9)), Duration::from_millis(300)),
            (Mode::Centre, _) => (m.retreat(), m.content_in()),
            _ => (m.panel(), m.content_in()),
        };
        self.player.awake = false;
        self.stop(T_FOLD);
        self.say(None)?;
        self.player.lay(to, self.scale, self.size, on, if m.reduced { Duration::ZERO } else { time })?;
        self.player.drawn = -1.0;
        self.follow_song()?;
        if was == Mode::Centre {
            self.touched = Some(Instant::now());
        }
        if was == Mode::Centre || to == Mode::Centre {
            let on = to == Mode::Centre;
            fade(&self.veil, None, on as u8 as f32, if m.reduced { Duration::ZERO } else { Duration::from_millis(if on { 650 } else { 300 }) }, Duration::ZERO)?;
            // Its own colours belong to the whole screen only.
            self.tint(true)?;
            self.wear()?;
            self.player.paint_sides(&self.wishes, &self.look, self.scale, on)?;
            self.entered = self.cursor();
        }
        (self.spot, self.down) = (None, None);
        self.mask();
        self.arm();
        // The light is there for the whole screen only, so it comes and goes with it.
        if !self.wishes.edges && (was == Mode::Centre || to == Mode::Centre) {
            return self.decide();
        }
        Ok(())
    }
    fn follow_song(&mut self) -> Result<()> {
        match &self.song {
            Some(s) if self.mode != Mode::Away && self.held.is_none() => self.player.progress(s, &self.look, self.scale, None),
            _ => Ok(()),
        }
    }
    /// Whatever was held is let go without a consequence: the button may have come up where nobody told us.
    fn drop_it(&mut self) -> Result<()> {
        self.hand.let_go();
        self.down = None;
        if self.held.take().is_some() {
            let on = self.look.motion.panel();
            self.player.slider.pull(0.0, on)?;
            self.player.slider.swell(THICK[0], on)?;
            self.player.drawn = -1.0;
        }
        self.player.glow.squeeze(0.0, self.look.motion.feedback())
    }
    /// Windows does not always say that a button was let go or that the pointer has left.
    fn sure(&mut self) -> Result<()> {
        if !matches!(self.mode, Mode::Open | Mode::Centre) {
            self.stop(T_SURE);
            return Ok(());
        }
        if pretending() {
            return Ok(());
        }
        if (self.held.is_some() || self.down.is_some()) && !hand::pressed() {
            self.pointer = self.cursor();
            self.drop_it()?;
        }
        if self.mode == Mode::Open && !self.on_it(self.cursor()) && self.held.is_none() {
            self.timer(T_NEAR, self.wishes.stay);
        }
        // Whatever is open on this screen by now is what somebody wants to see and click.
        if self.mode == Mode::Centre {
            self.see(false)?;
        }
        Ok(())
    }
    /// How long nobody has done anything, neither for Windows nor here.
    fn rested(&self) -> Duration {
        self.touched.map_or(Duration::MAX, |t| t.elapsed()).min(untouched())
    }
    /// Counts how long nobody has touched anything, from when they last did.
    fn arm(&self) {
        if self.wishes.centre && self.mode == Mode::Rest && self.audible() && self.screens[0].free {
            self.timer(T_CENTRE, self.wishes.sit.saturating_sub(self.rested()).max(Duration::from_millis(500)));
        } else {
            self.stop(T_CENTRE);
        }
    }
    fn sat_back(&mut self) -> Result<()> {
        if self.mode != Mode::Rest || self.rested() < self.wishes.sit || !self.here() || !self.audible() {
            self.arm();
            return Ok(());
        }
        self.stop(T_CENTRE);
        self.change(Mode::Centre)?;
        self.hide_pointer();
        Ok(())
    }
    /// Nothing is left to point at. It is back as soon as it moves.
    fn hide_pointer(&self) {
        if !pretending() {
            unsafe {
                SetCursor(None);
            }
        }
    }
    /// The large player shows its keys, or folds them away.
    fn unfold(&mut self, on: bool) -> Result<()> {
        if self.mode != Mode::Centre {
            return Ok(());
        }
        if on {
            self.timer(T_FOLD, self.wishes.keys);
        } else {
            self.stop(T_FOLD);
        }
        if std::mem::replace(&mut self.player.awake, on) != on {
            let m = self.look.motion;
            if !on {
                self.say(None)?;
                self.spot = None;
                self.entered = self.cursor();
                self.hide_pointer();
            }
            self.player.lay(Mode::Centre, self.scale, self.size, m.panel(), m.content_in())?;
        }
        Ok(())
    }
    fn say(&mut self, hint: Option<&'static str>) -> Result<()> {
        if std::mem::replace(&mut self.player.hint, hint) != hint {
            if let Some(song) = &self.song {
                self.player.write(song, &self.look, self.scale)?;
            }
        }
        Ok(())
    }

    // ---- The pointer ----
    /// Which part of the screen takes it: a line in the corner, the player, or all of it.
    fn mask(&mut self) {
        let s = self.scale;
        let (w, h) = (self.size.0 as i32, self.size.1 as i32);
        let corner = |x: f32, y: f32| Part::new(w - (x * s) as i32, 0, (x * s) as i32, (y * s) as i32);
        let (pw, ph) = self.player.size(self.mode);
        let part = match self.mode {
            Mode::Away if self.wishes.player && self.song.is_some() && self.sense == Sense::Ready && !desk::full_screen() => Some(corner(TIP, TIP)),
            Mode::Away => None,
            Mode::Centre => Some(Part::new(0, 0, w, h)),
            _ => Some(corner(pw + GAP, ph + GAP)),
        };
        self.hand.reach(part, self.mode != Mode::Away);
        let whole = self.mode == Mode::Centre;
        if whole != std::mem::replace(&mut self.escape, whole) {
            unsafe {
                if whole {
                    let _ = RegisterHotKey(Some(self.input), 1, MOD_NOREPEAT, VK_ESCAPE.0 as u32);
                } else {
                    let _ = UnregisterHotKey(Some(self.input), 1);
                    // It was hidden there, and nobody may move it for a while.
                    if !pretending() {
                        SetCursor(LoadCursorW(None, IDC_ARROW).ok());
                    }
                }
            }
        }
        if matches!(self.mode, Mode::Open | Mode::Centre) {
            self.timer(T_SURE, Duration::from_millis(1000));
        }
    }
    fn cursor(&self) -> POINT {
        let mut c = self.pointer;
        if !pretending() {
            unsafe {
                let _ = GetCursorPos(&mut c);
            }
        }
        c
    }
    fn in_corner(&self, c: POINT) -> bool {
        let (slip, w) = ((SLIP * self.scale) as i32, self.size.0 as i32);
        (w - slip..w).contains(&c.x) && (0..slip).contains(&c.y)
    }
    fn hush(&mut self) -> Result<()> {
        if std::mem::take(&mut self.filling) {
            #[cfg(feature = "shots")]
            beat::say("corner dark");
            self.corner.away(self.look.motion.content_in() / 2)
        } else {
            Ok(())
        }
    }
    /// The corner is as if nobody had ever been there. Whatever way the player comes or goes, its light never stays behind.
    fn quench(&mut self) -> Result<()> {
        self.stop(T_FEEL);
        self.sense = Sense::Ready;
        self.hush()
    }
    /// The corner lets go of the pointer at once, so a click goes to whatever is below it.
    fn feel(&mut self) -> Result<()> {
        if self.sense != Sense::Ready || desk::full_screen() {
            return Ok(());
        }
        self.sense = Sense::Feeling(Instant::now());
        self.mask();
        self.wake(self.screens[0].show, true);
        self.timer(T_FEEL, Duration::from_millis(30));
        self.timer(T_REST, Duration::from_millis(1300));
        Ok(())
    }
    fn felt(&mut self) -> Result<()> {
        let pressed = !pretending() && hand::pressed();
        let there = self.in_corner(self.cursor());
        match self.sense {
            _ if self.mode != Mode::Away => self.quench()?,
            _ if !there || self.song.is_none() || !self.wishes.player => {
                self.quench()?;
                self.mask();
            }
            Sense::Feeling(_) if pressed => {
                self.hush()?;
                self.sense = Sense::Not;
                self.timer(T_FEEL, Duration::from_millis(250));
            }
            Sense::Feeling(t) if t.elapsed() >= PASS && !self.filling => {
                self.filling = true;
                #[cfg(feature = "shots")]
                beat::say("corner light");
                self.timer(T_REST, Duration::from_millis(1300));
                self.corner.fill(self.wishes.corner.saturating_sub(t.elapsed()), self.look.motion.content_in())?;
            }
            Sense::Feeling(t) if t.elapsed() >= self.wishes.corner => {
                self.come(Mode::Open)?;
                self.hear()?;
                self.mask();
                self.timer(T_NEAR, Duration::from_millis(500));
            }
            _ => {}
        }
        Ok(())
    }
    fn on_it(&self, c: POINT) -> bool {
        let ((w, h), s) = (self.player.size(self.mode), self.scale);
        c.x as f32 >= self.size.0 - (w + GAP) * s && (c.x as f32) < self.size.0 && c.y >= 0 && (c.y as f32) < (h + GAP) * s
    }
    /// What is below the pointer, if it can be used.
    fn find(&self) -> Option<usize> {
        let ((x, y), m) = (self.inside(), self.mode);
        let song = self.song.as_ref()?;
        // A line of the words, to hear that.
        if m == Mode::Centre && self.player.sings && song.can_seek && song.duration > 0.0 && (0.0..OPEN.0).contains(&x) && y > self.player.head() {
            return self.player.chorus.at(y - self.player.head()).map(|l| VERSE + l.0);
        }
        let shown = |i: usize| m == Mode::Open || m == Mode::Centre && (i == LINE && (!self.player.sings || self.player.awake) || self.player.awake);
        (0..=WORLDS).filter(|i| shown(*i)).find(|i| self.player.place(*i, m).is_some_and(|r| r.contains(x, y))).filter(|i| match i {
            0 => song.can_prev,
            2 => song.can_next,
            3 => song.can_seek && song.duration > 0.0,
            _ => true,
        })
    }
    /// The pointer as seen from the upper left corner of the player.
    fn inside(&self) -> (f32, f32) {
        let s = self.scale;
        let (x, y) = self.player.corner(self.mode, (self.size.0 / s, self.size.1 / s));
        (self.pointer.x as f32 / s - x, self.pointer.y as f32 / s - y)
    }
    /// The bar goes with the finger; the music follows once it is let go.
    fn drag(&mut self) -> Result<()> {
        let x = self.inside().0 - if self.mode == Mode::Centre && !self.player.aside { 24.0 } else { 16.0 };
        let Some(song) = &self.song else { return Ok(()) };
        let at = song.duration * (x / ART).clamp(0.0, 1.0) as f64;
        self.held = Some(at);
        let on = self.look.motion.feedback();
        self.player.slider.go(at, song.duration, &self.look.pal, on)?;
        self.player.slider.pull(if x < 0.0 { x } else { (x - ART).max(0.0) }, on)
    }
    fn moved(&mut self) -> Result<()> {
        match self.mode {
            Mode::Away => self.feel(),
            // The last word from when it took the whole screen may still be on its way.
            Mode::Rest | Mode::Tile if self.under || !self.on_it(self.pointer) => Ok(()),
            Mode::Rest | Mode::Tile => {
                self.change(Mode::Open)?;
                self.point()
            }
            Mode::Open | Mode::Centre if self.held.is_some() => self.drag(),
            Mode::Open => self.point(),
            Mode::Centre | Mode::Sing => {
                // A hand on the desk is not yet a wish to see the keys.
                let (dx, dy) = (self.pointer.x - self.entered.x, self.pointer.y - self.entered.y);
                if self.wishes.shy && dx.abs().max(dy.abs()) as f32 > 24.0 * self.scale {
                    return self.change(Mode::Rest);
                }
                if self.player.awake || dx.abs().max(dy.abs()) > 3 {
                    self.unfold(true)?;
                    self.point()?;
                }
                Ok(())
            }
        }
    }
    fn point(&mut self) -> Result<()> {
        let now = self.find();
        if std::mem::replace(&mut self.spot, now) != now {
            let m = self.look.motion;
            let line = now.and_then(|i| i.checked_sub(VERSE)).and_then(|_| self.player.chorus.at(self.inside().1 - self.player.head())).map(|(_, r)| rect(r.x + 16.0, r.y + self.player.head(), r.w, r.h));
            match now.filter(|i| *i != LINE && *i < VERSE).and_then(|i| self.player.place(i, self.mode)) {
                _ if line.is_some() => self.player.glow.go(line.unwrap_or_default().scale(self.scale), 12.0 * self.scale, m.follow(), m.content_in())?,
                Some(r) => self.player.glow.go(r.inset(1.0, 1.0).scale(self.scale), if r.w > SIDE { 11.0 } else { 9.0 } * self.scale, m.follow(), m.content_in())?,
                _ => self.player.glow.hide(m.content_in())?,
            }
            self.player.slider.swell(THICK[(now == Some(LINE)) as usize], m.panel())?;
            self.explain()?;
        }
        Ok(())
    }
    /// Says what the small key below the pointer does.
    fn explain(&mut self) -> Result<()> {
        let w = &self.wishes;
        let hint = match self.spot {
            Some(GLOW) => Some(if w.glow { "Turn visualiser off" } else { "Turn visualiser on" }),
            Some(FULL) if w.centre => Some("Turn fullscreen off"),
            // Not in front of a window someone works in.
            Some(FULL) => Some(if self.here() && self.playing() { "Go fullscreen" } else { "Turn fullscreen on" }),
            Some(TOP) => Some(if w.strip { "Turn the corner bar off" } else { "Turn the corner bar on" }),
            Some(VINYL) => Some(if w.vinyl { "Show the album cover" } else { "Show as spinning vinyl" }),
            Some(SINGS) => Some(match (w.words, w.beside) { (false, _) => "Lyrics in the scene", (_, false) => "Lyrics below the player", _ => "Turn lyrics off" }),
            Some(MOVES) => Some(if w.aside { "Player in the middle" } else { "Player at the top right" }),
            Some(WORLDS) => Some(["Show game worlds", "Show anime", "Show all of them, mixed", "Show normal scenes"][w.kind]),
            Some(HUES) => Some(if w.rgb { "Use album colours" } else { "Use RGB colours" }),
            _ => None,
        };
        self.say(hint)
    }
    /// One of the small keys: it counts at once and from now on.
    fn switch(&mut self, spot: usize) -> Result<()> {
        let w = &mut self.wishes;
        if spot == SINGS {
            // Off, in the scene, beside the player, and off again.
            (w.words, w.beside) = match (w.words, w.beside) { (false, _) => (true, false), (_, false) => (true, true), _ => (false, false) };
            keep(words::WHERE, if w.beside { "player" } else { "scene" }.into());
            let on = w.words;
            if on == w.beside || !on {
                // Only where they are has changed, or they are gone.
                if !on { words::switched(false); self.listen(); }
                self.seat()?;
            } else {
                words::switched(true);
                self.listen();
            }
            self.player.paint_sides(&self.wishes, &self.look, self.scale, self.mode == Mode::Centre)?;
            return self.explain();
        }
        if spot == WORLDS {
            // The next beat brings the first of them.
            w.kind = (w.kind + 1) % KINDS.len();
            keep(SCENES, KINDS[w.kind].into());
            self.player.paint_sides(&self.wishes, &self.look, self.scale, self.mode == Mode::Centre)?;
            return self.explain();
        }
        if spot == MOVES {
            w.aside = !w.aside;
            keep(SEAT, if w.aside { "corner" } else { "middle" }.into());
            self.player.paint_sides(&self.wishes, &self.look, self.scale, self.mode == Mode::Centre)?;
            self.seat()?;
            return self.explain();
        }
        let (key, on) = match spot {
            GLOW => (SWITCHES[0], &mut w.glow),
            FULL => (SWITCHES[2], &mut w.centre),
            TOP => (SWITCHES[3], &mut w.strip),
            VINYL => (SHAPE, &mut w.vinyl),
            _ => (TONES, &mut w.rgb),
        };
        *on = !*on;
        let on = *on;
        if spot == HUES {
            keep(key, if on { "rgb" } else { "album" }.into());
            self.tint(true)?;
            self.wear()?;
        } else if spot == VINYL {
            keep(key, if on { "vinyl" } else { "cover" }.into());
            self.player.press_vinyl(on, self.scale)?;
            self.player.lay(self.mode, self.scale, self.size, self.look.motion.panel(), self.look.motion.content_in())?;
        } else {
            keep(key, on.into());
        }
        self.player.paint_sides(&self.wishes, &self.look, self.scale, self.mode == Mode::Centre)?;
        self.explain()?;
        if spot == TOP && on {
            self.whole = whole_now();
        }
        if spot == GLOW && on {
            // Whoever asks for it does not wait for it.
            self.screens.iter_mut().for_each(|s| s.since = None);
        }
        if spot == FULL && on && self.here() && self.playing() {
            self.change(Mode::Centre)?;
        }
        self.decide()
    }
    fn press(&mut self) -> Result<()> {
        if !matches!(self.mode, Mode::Open | Mode::Centre) {
            return Ok(());
        }
        self.point()?;
        self.down = self.spot;
        if self.mode == Mode::Centre && self.down.is_none() {
            // Next to a key is not a wish to leave.
            let ((x, y), row) = (self.inside(), self.player.place(1, Mode::Centre).unwrap_or_default().y - 40.0);
            let missed = self.player.awake && if self.player.aside {
                let (w, h) = self.player.size(self.mode);
                (0.0..w + GAP).contains(&x) && (-GAP..h).contains(&y)
            } else { (0.0..CENTRE.0).contains(&x) && (row..row + 40.0 + ROW).contains(&y) };
            return if missed { Ok(()) } else { self.change(Mode::Rest) };
        }
        if self.down == Some(LINE) {
            if !pretending() {
                unsafe { SetCapture(self.input) };
            }
            self.player.slider.swell(THICK[2], self.look.motion.panel())?;
            return self.drag();
        }
        self.player.glow.squeeze(1.5 * self.scale, self.look.motion.feedback())
    }
    fn release(&mut self) -> Result<()> {
        self.player.glow.squeeze(0.0, self.look.motion.feedback())?;
        if let Some(at) = self.held.take() {
            return self.let_go(at);
        }
        let Some(i) = self.down.take().filter(|i| Some(*i) == self.find()) else { return Ok(()) };
        if let Some(l) = i.checked_sub(VERSE) {
            let Some(at) = self.lines.whole.get(l).map(|l| l.at + self.follow.moved() - 0.15) else { return Ok(()) };
            return self.let_go(at.max(0.0) as f64);
        }
        if i > LINE {
            return self.switch(i);
        }
        let Some(song) = &mut self.song else { return Ok(()) };
        let _ = self.cmd.send(match i {
            0 => Cmd::Prev,
            1 => Cmd::Toggle,
            _ => Cmd::Next,
        });
        if i == 1 {
            // The key shows at once what it has been told; the player's own word follows.
            let now = Song { playing: !song.playing, position: song.now(), at: Instant::now(), ..song.clone() };
            return self.play(Some(now));
        }
        Ok(())
    }
    fn let_go(&mut self, at: f64) -> Result<()> {
        self.down = None;
        self.hand.let_go();
        let on = self.look.motion.panel();
        self.player.slider.pull(0.0, on)?;
        self.player.slider.swell(THICK[(self.find() == Some(LINE)) as usize], on)?;
        if let Some(song) = &mut self.song {
            (song.position, song.at) = (at, Instant::now());
        }
        self.sought = Some((at, Instant::now()));
        let _ = self.cmd.send(Cmd::Seek(at));
        self.player.drawn = -1.0;
        self.follow_song()?;
        if self.mode == Mode::Open && !self.on_it(self.pointer) {
            self.timer(T_NEAR, self.wishes.stay);
        }
        Ok(())
    }
    /// The pointer has left it.
    fn left(&mut self) -> Result<()> {
        self.stop(T_NEAR);
        if self.held.is_some() {
            return Ok(());
        }
        if self.mode != Mode::Open {
            return Ok(());
        }
        if self.on_it(self.cursor()) {
            // Not gone at all, or back again.
            self.timer(T_NEAR, Duration::from_millis(500));
            return Ok(());
        }
        self.change(self.small())?;
        self.decide()
    }

    // ---- The song ----
    fn play(&mut self, song: Option<Song>) -> Result<()> {
        let was = self.song.take();
        self.song = song;
        // Players go on naming the old place for a moment after they were sent elsewhere.
        if let (Some((to, when)), Some(s)) = (self.sought, &mut self.song) {
            let there = to + if s.playing { when.elapsed().as_secs_f64() } else { 0.0 };
            if when.elapsed() > Duration::from_millis(1500) || !was.as_ref().is_some_and(|w| w.title == s.title) {
                self.sought = None;
            } else if (s.now() - there).abs() > 1.5 {
                (s.position, s.at) = (there, Instant::now());
            }
        }
        match &self.song {
            Some(s) if s.playing => {
                self.paused = None;
                self.stop(T_PAUSED);
                self.stop(T_OVER);
            }
            _ => {
                if self.paused.is_none() {
                    self.paused = Some(Instant::now());
                    self.timer(T_PAUSED, self.wishes.paused + Duration::from_millis(200));
                    self.timer(T_OVER, OVER_WITH);
                }
            }
        }
        if let Some(now) = self.song.clone() {
            let new = !was.as_ref().is_some_and(|w| w.same(&now));
            let timed = now.duration > 0.0;
            let fits = std::mem::replace(&mut self.player.timed, timed) == timed;
            if was.as_ref().is_some_and(|w| w.title != now.title || w.playing != now.playing) && matches!(self.mode, Mode::Open | Mode::Centre) {
                self.player.slider.ripple(self.look.motion.panel())?;
            }
            self.player.slider.lit(now.playing && !self.look.motion.reduced)?;
            if was.as_ref().is_none_or(|w| w.title != now.title) && self.mode == Mode::Away {
                // Smooth is about to tell of it.
                self.hold = Instant::now() + HOLD;
                self.timer(T_FREE, HOLD);
            }
            if was.as_ref().is_none_or(|w| w.title != now.title) {
                media::anew();
                self.dj.likes = genre::NONE;
                self.dj.theme = now.theme;
                self.dj.seen.save();
                self.dj.anew(now.set);
                self.strip.news = Some(Instant::now());
                self.hide_cover(Duration::from_millis(160))?;
            }
            if was.as_ref().is_none_or(|w| w.title != now.title || w.by != now.by) {
                self.wonder();
            }
            // Some players know only later how long it is, and without that nobody can tell which version it is.
            if was.as_ref().is_none_or(|w| w.title != now.title || w.artist != now.artist || self.lines.is_empty() && (w.duration - now.duration).abs() > 2.0) {
                self.listen();
            }
            if new {
                self.tint(was.is_some())?;
                let picture = !was.as_ref().is_some_and(|w| w.same_cover(&now));
                self.player.paint(&self.gfx, &now, picture, &self.look, self.scale, self.own())?;
                if self.mode != Mode::Away {
                    // Its width follows the words.
                    self.player.lay(self.mode, self.scale, self.size, self.look.motion.panel(), self.look.motion.content_in())?;
                }
            } else if !fits && self.mode != Mode::Away {
                self.player.lay(self.mode, self.scale, self.size, self.look.motion.panel(), self.look.motion.content_in())?;
            } else if was.is_none_or(|w| (w.playing, w.can_next, w.can_prev) != (now.playing, now.can_next, now.can_prev)) {
                self.player.paint_keys(&now, &self.look, self.scale)?;
            }
            self.follow_song()?;
        }
        self.decide()?;
        self.tell()
    }
    /// Looks for the words of the song. What is there stays until the answer comes, or the player would go to and fro.
    fn listen(&mut self) {
        // Those of the last song are over at once; the player stays where it is until it is known whether this one has any.
        self.lines = Default::default();
        self.follow = Follow::default();
        let _ = self.player.chorus.wear(&self.lines);
        match self.song.as_ref().filter(|_| self.wishes.words && !self.kit.weak()) {
            Some(s) => ask_words(words::Song { title: s.title.clone(), artist: s.artist.clone(), duration: s.duration }),
            None => _ = self.told(Default::default()),
        }
    }
    /// The words are here, or there are none. With them the player makes room for them, and without it comes back.
    fn told(&mut self, lines: words::Lines) -> Result<()> {
        self.lines = lines;
        self.follow = Follow::new(self.lines.sung.clone(), self.lines.by);
        self.player.chorus.wear(&self.lines)?;
        media::listen_for_voices(!self.lines.is_empty());
        if let Some(v) = self.verse.borrow_mut().as_mut() {
            v.forget();
        }
        self.seat()
    }
    /// Where the player and the words are on the whole screen, by what somebody wants and what there is.
    fn seat(&mut self) -> Result<()> {
        let some = !self.lines.is_empty();
        let (scene, beside) = (some && !self.wishes.beside, some && self.wishes.beside);
        if scene != self.verse.borrow().is_some() {
            self.voice(scene);
        }
        let bound = beside || self.verse.borrow().is_some();
        let (aside, was) = (bound || self.wishes.aside, (self.player.aside, self.player.sings, self.player.bound));
        (self.player.aside, self.player.sings, self.player.bound) = (aside, beside, bound);
        if was == (aside, beside, bound) {
            return Ok(());
        }
        if self.mode == Mode::Centre {
            self.drop_it()?;
            (self.spot, self.player.hint) = (None, None);
            self.player.lay(Mode::Centre, self.scale, self.size, self.look.motion.panel().map(|_| Spring::new(10.5, 0.9)), Duration::from_millis(300))?;
            self.player.drawn = -1.0;
            self.follow_song()?;
        }
        Ok(())
    }
    fn hear_words(&mut self) -> Result<()> {
        let Some((of, lines)) = words::FOUND.lock().unwrap().take() else { return Ok(()) };
        if self.wishes.words && self.song.as_ref().is_some_and(|s| s.title == of.title && s.artist == of.artist) {
            #[cfg(feature = "shots")]
            beat::say(&format!("words: {} parts", lines.parts.len()));
            return self.told(lines);
        }
        Ok(())
    }
    /// Asks what kind of music this artist makes. The answer comes when it comes; until then the ear does without.
    fn wonder(&mut self) {
        match self.song.as_ref().and_then(|s| s.by.clone()).filter(|_| self.wishes.genre) {
            Some(by) => ask(by.to_string()),
            None => self.dj.likes = genre::NONE,
        }
    }
    fn learn(&mut self) {
        if let Some((by, likes)) = LEARNED.lock().unwrap().take() {
            if self.wishes.genre && self.song.as_ref().and_then(|s| s.by.as_deref()) == Some(by.as_str()) {
                self.dj.likes = likes;
                self.dj.theme = self.dj.theme.or(genre::theme(&likes));
                #[cfg(feature = "shots")]
                beat::say(&format!("kind of {by}: {} looks", likes.iter().filter(|l| **l > 0.0).count()));
            }
        }
    }
    fn wear(&mut self) -> Result<()> {
        let c = self.own();
        self.player.wave.color(&self.gfx, c)?;
        self.player.slider.tint(c, &self.look.pal)?;
        self.player.ring.tint(c, &self.look.pal)?;
        self.player.aura_tint.SetColor(ui_color(c))
    }
    /// The colour of the bars and the line: the one of Windows, and on the whole screen that of the cover or all in turn.
    fn own(&self) -> Color {
        let accent = self.look.pal.accent;
        match (self.mode == Mode::Centre, self.wishes.rgb) {
            (false, _) => accent,
            (_, true) => tone(&look::rainbow(), self.turn),
            _ => self.song.as_ref().and_then(|s| s.cover.as_ref()).and_then(|c| c.accent).unwrap_or(accent),
        }
    }
    /// Finds the colours of the light. One passes over into the other.
    fn tint(&mut self, softly: bool) -> Result<()> {
        let cover = self.song.as_ref().and_then(|s| s.cover.as_ref());
        let to = match (self.mode == Mode::Centre, self.wishes.rgb) {
            (false, _) => None,
            (_, true) => Some(look::rainbow()),
            _ => cover.and_then(|c| c.tones),
        };
        let to = to.unwrap_or_else(|| look::relatives(self.look.pal.accent));
        if to != self.to {
            self.from = if softly { self.tones() } else { to };
            (self.to, self.since) = (to, Instant::now());
        }
        Ok(())
    }
    fn reload(&mut self) -> Result<()> {
        let was = std::mem::replace(&mut self.wishes, Wishes::read());
        if was.genre != self.wishes.genre {
            self.wonder();
        }
        if was.words != self.wishes.words {
            self.listen();
        }
        self.seat()?;
        if was.rate != self.wishes.rate {
            unsafe { quits(line!()) };
            return Ok(());
        }
        if was.detail != self.wishes.detail {
            self.screens.iter().for_each(|s| s.light.wish(self.wishes.detail));
            self.kit.rest();
        }
        if was.bright != self.wishes.bright {
            for s in self.screens.iter().filter(|s| s.lit) {
                fade(&s.glow, None, self.wishes.bright, Duration::from_millis(200), Duration::ZERO)?;
            }
        }
        if self.player.vinyl != self.wishes.vinyl {
            self.player.press_vinyl(self.wishes.vinyl, self.scale)?;
            if self.mode != Mode::Away {
                self.player.lay(self.mode, self.scale, self.size, self.look.motion.panel(), self.look.motion.content_in())?;
            }
        }
        self.player.paint_sides(&self.wishes, &self.look, self.scale, self.mode == Mode::Centre)?;
        self.tint(true)?;
        self.wear()?;
        self.decide()
    }
}

/// How evenly the pictures come, written down every four seconds.
#[cfg(feature = "shots")]
pub mod beat {
    use std::time::Instant;
    thread_local!(static ALL: std::cell::RefCell<(Option<Instant>, Vec<f32>)> = const { std::cell::RefCell::new((None, vec![])) });
    /// Puts down what happens, and when.
    pub fn say(what: &str) {
        if let Ok(to) = std::env::var("TYTO_PACE") {
            let line = format!("{:.3} {what}\n", crate::sys::ticks() as f64 % 1e6 / 1000.0);
            let _ = std::fs::OpenOptions::new().append(true).create(true).open(to).and_then(|mut f| std::io::Write::write_all(&mut f, line.as_bytes()));
        }
    }
    /// Says so if this took long.
    pub fn slow<T>(what: impl FnOnce() -> String, f: impl FnOnce() -> T) -> T {
        let from = Instant::now();
        let out = f();
        if from.elapsed().as_millis() > 14 {
            say(&format!("  {} took {} ms", what(), from.elapsed().as_millis()));
        }
        out
    }
    pub fn note() {
        let Ok(to) = std::env::var("TYTO_PACE") else { return };
        ALL.with_borrow_mut(|(last, all)| {
            let now = Instant::now();
            if let Some(l) = last.replace(now) {
                all.push((now - l).as_secs_f32() * 1000.0);
                if all.last().is_some_and(|v| *v > 20.0) {
                    say(&format!("  late by {:.0} ms", all.last().unwrap()));
                }
            }
            if all.iter().sum::<f32>() > 4000.0 {
                all.sort_by(f32::total_cmp);
                let n = all.len();
                let line = format!("{:.1} a second, middle {:.2} ms, 1% {:.2}, 99% {:.2}, longest {:.1}, over 20 ms: {}\n", n as f32 / 4.0, all[n / 2], all[n / 100], all[n * 99 / 100], all[n - 1], all.iter().filter(|v| **v > 20.0).count());
                let _ = std::fs::write(&to, std::fs::read_to_string(&to).unwrap_or_default() + &line);
                all.clear();
            }
        });
    }
}
/// Saves a setting without making the light wait for the disk. One after the other, so that the last one stays.
fn keep(key: &'static str, to: serde_json::Value) {
    static DESK: std::sync::OnceLock<Sender<(&'static str, serde_json::Value)>> = std::sync::OnceLock::new();
    let desk = DESK.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::channel::<(&'static str, serde_json::Value)>();
        std::thread::spawn(move || rx.into_iter().for_each(|(k, v)| {
            state::edit(|all| all[k] = v);
        }));
        tx
    });
    let _ = desk.send((key, to));
}
/// What was found out last, and about whom.
static LEARNED: Mutex<Option<(String, genre::Likes)>> = Mutex::new(None);
/// Asks beside everything else. The first question starts what does it, so there is nothing where nobody wants it.
fn ask(by: String) {
    static DESK: std::sync::OnceLock<Sender<String>> = std::sync::OnceLock::new();
    let desk = DESK.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::channel();
        media::thread("genre", move || genre::follow(rx, |by, likes| {
            *LEARNED.lock().unwrap() = Some((by, likes));
            unsafe {
                let _ = PostMessageW(Some(HWND(WINDOW.load(Relaxed) as _)), KIND, WPARAM(0), LPARAM(0));
            }
        }));
        tx
    });
    let _ = desk.send(by);
}
/// Looks for words beside everything else, in the same way.
fn ask_words(s: words::Song) {
    static DESK: std::sync::OnceLock<Sender<words::Song>> = std::sync::OnceLock::new();
    let desk = DESK.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::channel();
        media::thread("words", move || words::follow(rx, |of, lines| {
            *words::FOUND.lock().unwrap() = Some((of, lines));
            unsafe {
                let _ = PostMessageW(Some(HWND(WINDOW.load(Relaxed) as _)), WORDS, WPARAM(0), LPARAM(0));
            }
        }));
        tx
    });
    let _ = desk.send(s);
}
/// Where news of the song go, and the last of them.
static WINDOW: AtomicUsize = AtomicUsize::new(0);
static LATEST: Mutex<Option<Song>> = Mutex::new(None);

unsafe extern "system" fn on_pill(_: HWINEVENTHOOK, _: u32, _: HWND, object: i32, _: i32, _: u32, _: u32) {
    if object == 0 {
        with(|m| m.pill());
    }
}
unsafe extern "system" fn on_change(_: HWINEVENTHOOK, _: u32, _: HWND, object: i32, _: i32, _: u32, _: u32) {
    if object == 0 {
        with(|m| m.see(false));
    }
}
unsafe extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // A check says where on the screen it means.
    let point = || if pretending() { POINT { x: lp.0 as i16 as i32, y: (lp.0 >> 16) as i16 as i32 } } else { hand::point(h, lp) };
    match m {
        // The real pointer has no say in a check.
        WM_MOUSEMOVE if pretending() && wp.0 != 0x100 => {}
        WM_MOUSEMOVE => with(|w| {
            if !pretending() && !std::mem::replace(&mut w.tracked, true) {
                let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
                let _ = TrackMouseEvent(&mut t);
            }
            // Windows also says that it has moved when only what is below it has changed.
            let was = std::mem::replace(&mut w.pointer, point());
            if w.mode == Mode::Centre && was == w.pointer { Ok(()) } else { w.moved() }
        }),
        WM_MOUSELEAVE => with(|w| {
            (w.tracked, w.under) = (false, false);
            if w.mode == Mode::Open {
                w.timer(T_NEAR, w.wishes.stay);
            }
            Ok(())
        }),
        WM_LBUTTONDOWN => with(|w| {
            w.touched = Some(Instant::now());
            w.pointer = point();
            w.press()
        }),
        WM_LBUTTONUP => with(|w| {
            w.pointer = point();
            w.release()
        }),
        WM_RBUTTONDOWN => with(|w| if w.mode == Mode::Centre { w.change(Mode::Rest) } else { Ok(()) }),
        WM_HOTKEY => with(|w| if w.mode == Mode::Centre { w.change(Mode::Rest) } else { Ok(()) }),
        WM_CAPTURECHANGED | WM_CANCELMODE => {
            // Its own letting go comes by here as well, with nothing held any more.
            with(|w| if w.held.is_some() { w.drop_it() } else { Ok(()) });
            return DefWindowProcW(h, m, wp, lp);
        }
        #[cfg(feature = "shots")]
        STALL => std::thread::sleep(Duration::from_secs(60)),
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        SONG => {
            let song = LATEST.lock().unwrap().clone();
            with(|w| w.play(song));
        }
        WORDS => with(|w| w.hear_words()),
        KIND => with(|w| {
            w.learn();
            Ok(())
        }),
        HEARS => with(|w| {
            #[cfg(feature = "shots")]
            beat::say(&format!("heard here: {}", media::sounds()));
            w.decide()
        }),
        RELOAD => with(|w| w.reload()),
        BUSY => with(|w| {
            w.busy = wp.0 != 0;
            w.decide()
        }),
        WM_TIMER => with(|w| match wp.0 {
            T_TICK => w.tick(),
            T_FREE => {
                w.stop(T_FREE);
                w.see(true)?;
                w.decide()
            }
            T_NEAR => w.left(),
            T_REST => w.at_rest(),
            T_SURE => w.sure(),
            T_FEEL => w.felt(),
            T_CENTRE => w.sat_back(),
            // Still there, it stays away.
            T_SHY if w.mode == Mode::Away && w.audible() && w.aim() == 0.0 => Ok(()),
            T_SHY => {
                w.stop(T_SHY);
                w.decide()
            }
            T_COVER => w.hide_cover(Duration::from_millis(260)),
            T_WHOLE => {
                w.stop(T_WHOLE);
                w.see(false)
            }
            T_LIGHT => {
                w.stop(T_LIGHT);
                w.decide()
            }
            // Not while something is held or pointed at.
            T_FOLD if w.held.is_some() || w.find().is_some() => Ok(()),
            T_FOLD => w.unfold(false),
            T_PAUSED => {
                w.stop(T_PAUSED);
                w.decide()
            }
            T_OVER => {
                PostQuitMessage(0);
                Ok(())
            }
            _ => Ok(()),
        }),
        LOOKS | WM_DWMCOLORIZATIONCOLORCHANGED | WM_SETTINGCHANGE | WM_DISPLAYCHANGE | WM_DPICHANGED | WM_POWERBROADCAST => {
            SetTimer(Some(h), if [WM_DISPLAYCHANGE, WM_DPICHANGED].contains(&m) { 99 } else { 98 }, 600, Some(anew));
        }
        QUIT | WM_CLOSE => PostQuitMessage(0),
        _ => return DefWindowProcW(h, m, wp, lp),
    }
    LRESULT(0)
}
/// Makes everything anew when screens or colours are not what it was made for.
unsafe extern "system" fn anew(h: HWND, _: u32, id: usize, _: u32) {
    let _ = KillTimer(Some(h), id);
    with(|w| {
        if id == 99 || w.look.stamp != Look::stamp() && !w.recolor()? && w.mode != Mode::Open {
            quits(line!());
            return Ok(());
        }
        w.decide()
    });
}
pub fn running() -> Option<HWND> {
    unsafe { FindWindowW(CLASS, None).ok() }
}
pub fn tell(m: u32, n: usize) {
    if let Some(h) = running() {
        unsafe {
            let _ = PostMessageW(Some(h), m, WPARAM(n), LPARAM(0));
        }
    }
}

pub fn run() -> Result<()> {
    if running().is_some() {
        return Ok(());
    }
    let _queue = crate::host::queue()?;
    crate::host::watch_files(|| tell(LOOKS, 0));
    crate::host::end_with_parent(|| tell(QUIT, 0));
    let news = |s: Option<Song>| {
        *LATEST.lock().unwrap() = s;
        unsafe {
            let _ = PostMessageW(Some(HWND(WINDOW.load(Relaxed) as _)), SONG, WPARAM(0), LPARAM(0));
        }
    };
    media::on_sound(|| unsafe {
        let _ = PostMessageW(Some(HWND(WINDOW.load(Relaxed) as _)), HEARS, WPARAM(0), LPARAM(0));
    });
    #[cfg(feature = "shots")]
    if let Some(f) = std::env::var_os("TYTO_SONG") {
        *LATEST.lock().unwrap() = Some(media::made_up(&f.to_string_lossy()));
        while session(std::sync::mpsc::channel().0)? {}
        return Ok(());
    }
    let cmd = media::follow(news);
    let mut again: Vec<Instant> = vec![];
    while session(cmd.clone())? {
        // Screens may come and go one after the other, but not without end.
        again.retain(|t| t.elapsed() < Duration::from_secs(60));
        again.push(Instant::now());
        if again.len() > 12 {
            return Err(Error::from(E_FAIL));
        }
    }
    Ok(())
}
/// How many pictures a second the screen of a window shows.
fn pace(h: HWND) -> u32 {
    unsafe {
        let mut i = MONITORINFOEXW::default();
        i.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        let mut d = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
        let ok = GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut i.monitorInfo).as_bool() && EnumDisplaySettingsW(PCWSTR(i.szDevice.as_ptr()), ENUM_CURRENT_SETTINGS, &mut d).as_bool();
        if ok && d.dmDisplayFrequency > 1 { d.dmDisplayFrequency } else { 60 }
    }
}
fn screens() -> Vec<RECT> {
    unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut RECT, to: LPARAM) -> BOOL {
        let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if GetMonitorInfoW(m, &mut i).as_bool() {
            (*(to.0 as *mut Vec<RECT>)).push(i.rcMonitor);
        }
        true.into()
    }
    let mut all: Vec<RECT> = vec![];
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(each), LPARAM(&mut all as *mut _ as isize));
    }
    // The main one, which begins at the origin, comes first.
    all.sort_by_key(|r| (r.left, r.top) != (0, 0));
    all
}
/// Returns true when it is to be made anew.
fn session(cmd: Sender<Cmd>) -> Result<bool> {
    // Between one screen and the next there may be none for a moment.
    if !(0..60).any(|_| !screens().is_empty() || { std::thread::sleep(Duration::from_millis(500)); false }) {
        return Ok(false);
    }
    unsafe {
        let look = Look::read();
        let hi = GetModuleHandleW(None)?;
        for (name, p) in [(CLASS, proc as unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT), (SHOW, crate::host::plain)] {
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(p), hInstance: hi.into(), lpszClassName: name, hCursor: LoadCursorW(None, IDC_ARROW)?, ..Default::default() });
        }
        let gfx = Gfx::new()?;
        gfx.shared.set_family(&look.font);
        let c = &gfx.compositor;
        let common = WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST;
        let kit = Kit::new(&gfx)?;
        let wishes = Wishes::read();
        kit.warm([STRIP]);
        let mut all = vec![];
        for at in screens() {
            let (w, h) = (at.right - at.left, at.bottom - at.top);
            let show = CreateWindowExW(common | WS_EX_TRANSPARENT | WS_EX_LAYERED, SHOW, w!(""), WS_POPUP, at.left, at.top, w, h, None, None, Some(hi.into()), None)?;
            let _ = SetLayeredWindowAttributes(show, COLORREF(0), 255, LWA_ALPHA);
            let yes = BOOL(1);
            let _ = DwmSetWindowAttribute(show, DWMWA_USE_HOSTBACKDROPBRUSH, &yes as *const _ as _, 4);
            let target = c.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(show, false)?;
            let root = c.CreateContainerVisual()?;
            root.SetSize(v2(w as f32, h as f32))?;
            target.SetRoot(&root)?;
            let (glow, light) = (c.CreateContainerVisual()?, Light::new(&gfx, &kit, (w as f32, h as f32), pace(show), wishes.rate)?);
            light.wish(wishes.detail);
            glow.SetOpacity(0.0)?;
            glow.Children()?.InsertAtTop(&light.visual)?;
            root.Children()?.InsertAtTop(&glow)?;
            all.push(Screen { show, _target: target, root, glow, light, at, free: false, since: None, lit: false, from: Instant::now() });
        }
        let Some(first) = all.first() else { return Err(Error::empty()) };
        let size = ((first.at.right - first.at.left) as f32, (first.at.bottom - first.at.top) as f32);
        let s = GetDpiForWindow(first.show) as f32 / 96.0 * look.size;
        // The wallpaper blurs only for whoever sits back: what is behind this window, softened, and a little darker.
        let veil = c.CreateContainerVisual()?;
        veil.SetOpacity(0.0)?;
        let dim = c.CreateColorBrushWithColor(ui_color(if look.live { Color::BLACK.alpha(0.3) } else { look.pal.solid.alpha(0.6) }))?;
        for b in look.live.then(|| c.CreateHostBackdropBrush()).transpose()?.map(|b| b.cast::<CompositionBrush>()).transpose()?.into_iter().chain([dim.cast()?]) {
            let v = c.CreateSpriteVisual()?;
            v.SetSize(v2(size.0, size.1))?;
            v.SetBrush(&b)?;
            veil.Children()?.InsertAtTop(&v)?;
        }
        let strip = {
            let (w, h, high) = ((LONG.0 * s).round(), (LONG.1 * s).round(), ((BELOW + COVER + 8.0) * s).round());
            let show = CreateWindowExW(common | WS_EX_TRANSPARENT | WS_EX_LAYERED, SHOW, w!(""), WS_POPUP, first.at.left, first.at.top, size.0 as i32, high as i32, None, None, Some(hi.into()), None)?;
            let _ = SetLayeredWindowAttributes(show, COLORREF(0), 255, LWA_ALPHA);
            let target = c.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(show, false)?;
            let root = c.CreateContainerVisual()?;
            root.SetSize(v2(size.0, high))?;
            target.SetRoot(&root)?;
            let light = Light::new(&gfx, &kit, (w, h), pace(show), wishes.rate)?;
            light.visual.SetOffset(v3(size.0 - w, 0.0))?;
            light.visual.SetCenterPoint(v3(w, 0.0))?;
            light.visual.SetOpacity(0.0)?;
            let slide = c.CreateContainerVisual()?;
            root.Children()?.InsertAtTop(&slide)?;
            slide.Children()?.InsertAtTop(&light.visual)?;
            let cover = gfx.layer()?;
            cover.visual.SetOffset(v3((size.0 - (BELOW + COVER) * s).round(), -COVER * s))?;
            cover.visual.SetCenterPoint(v3(COVER * s / 2.0, COVER * s / 2.0))?;
            cover.visual.SetOpacity(0.0)?;
            slide.Children()?.InsertAtBottom(&cover.visual)?;
            Strip { show, _target: target, light, cover, on: false, told: false, news: None, slide, out: 1.0, shy: false, hint: 0.0, usual: [(0.4, 0.15); BARS] }
        };
        let mut player = Player::new(&gfx, &look, s, size)?;
        first.root.Children()?.InsertAtBottom(&veil)?;
        first.root.Children()?.InsertAtTop(&player.carrier.visual)?;
        let corner = Corner::new(&gfx, s, look.pal.accent)?;
        corner.visual.SetOffset(v3(size.0, 0.0))?;
        first.root.Children()?.InsertAtBottom(&corner.visual)?;
        let hand = Hand::new(CLASS, crate::app::NAME, common, hi.into())?;
        let input = hand.hwnd;
        WINDOW.store(input.0 as usize, Relaxed);
        let shows: Vec<HWND> = all.iter().map(|s| s.show).chain([strip.show]).collect();
        let own = look::relatives(look.pal.accent);
        let mut dj = Dj::new(GetTickCount());
        dj.seen = crate::cast::Seen::load();
        player.paint_sides(&wishes, &look, s, false)?;
        player.press_vinyl(wishes.vinyl, s)?;
        MUSIC.set(Some(Music {
            input, hand, bad: (0, Instant::now()), escape: false, gfx, scale: s, size, screens: all, strip, whole: false, veil, player, mode: Mode::Away, song: None, paused: None, wishes, from: own, to: own, since: Instant::now(), hue: (look.pal.accent, Instant::now()),
            kit, loan: Loan::default(), dj, full: 0.0, turn: 0.0, round: 0.0, album: (own, 0.0), lines: Default::default(), follow: Follow::default(), said: 0.0, verse: RefCell::new(None), last: Instant::now(), even: Even::default(), ticks: 0, running: false, door: false, busy: false, pill: false, smooth: None, hold: Instant::now(), held: None, sought: None, sense: Sense::Ready, corner, filling: false, under: false, pointer: POINT::default(), entered: POINT::default(), touched: None, tracked: false, spot: None, down: None, cmd, look,
        }));
        with(|m| m.see(false));
        let _ = PostMessageW(Some(input), SONG, WPARAM(0), LPARAM(0));
        // Windows says when another window comes to the front, is put away, was moved, or changes to another desktop.
        let hooks = [(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND), (EVENT_SYSTEM_MOVESIZEEND, EVENT_SYSTEM_MOVESIZEEND), (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND), (EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED)]
            .map(|(a, b)| SetWinEventHook(a, b, None, Some(on_change), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS));
        let mut m = MSG::default();
        'all: loop {
            // Whichever comes first: a screen is ready for its next picture, or there is something to be done.
            let mut lit: Vec<(usize, HANDLE)> = vec![];
            with(|m| {
                lit.extend(m.screens.iter().enumerate().filter(|(_, s)| s.lit && m.running).map(|(i, s)| (i, s.light.ready)));
                // Whoever is in front goes on until the card has something to show.
                if let Some(h) = m.loan.home.as_ref().filter(|_| m.loan.front.is_some() && m.screens[0].lit && m.running) {
                    lit.push((m.screens.len() + 1, h.0.ready));
                }
                if m.strip.on && m.running {
                    lit.push((m.screens.len(), m.strip.light.ready));
                }
                Ok(())
            });
            let ready: Vec<HANDLE> = lit.iter().map(|l| l.1).collect();
            let first = MsgWaitForMultipleObjectsEx(Some(&ready), if ready.is_empty() { INFINITE } else { 1000 }, QS_ALLINPUT, MWMO_INPUTAVAILABLE).0 as usize;
            if let Some((i, _)) = lit.get(first) {
                #[cfg(feature = "shots")]
                beat::slow(|| format!("picture on {i}"), || with(|m| m.frame(*i)));
                #[cfg(not(feature = "shots"))]
                with(|m| m.frame(*i));
            } else if first == WAIT_TIMEOUT.0 as usize {
                // The screen is off, or the driver was replaced and nobody will ever be ready again.
                with(|m| {
                    if m.loan.home.is_some() && m.kit.device().GetDeviceRemovedReason().is_err() {
                        m.take_back("it is gone")?;
                    }
                    if m.gfx.d3d().GetDeviceRemovedReason().is_err() {
                        quits(line!());
                    }
                    Ok(())
                });
            }
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                if m.message == WM_QUIT {
                    break 'all;
                }
                let _ = TranslateMessage(&m);
                #[cfg(feature = "shots")]
                beat::slow(|| format!("message {:#x}, {}", m.message, m.wParam.0), || DispatchMessageW(&m));
                #[cfg(not(feature = "shots"))]
                DispatchMessageW(&m);
            }
        }
        for h in hooks {
            let _ = UnhookWinEvent(h);
        }
        media::stop_listening();
        with(|m| {
            if let Some((_, h)) = m.smooth.take() {
                let _ = UnhookWinEvent(h);
            }
            Ok(())
        });
        MUSIC.set(None);
        for h in shows {
            let _ = DestroyWindow(h);
        }
        Ok(m.wParam.0 == 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Woken now early and now late, it still moves evenly, stays with the clock, and follows when the screen changes its pace.
    #[test]
    fn it_moves_by_the_clock_of_the_screen() {
        let (mut e, mut real, mut shown, mut worst) = (Even::default(), 0.0f32, 0.0f32, 0.0f32);
        for i in 0..3000 {
            let usual = if i < 2000 { 1.0 / 75.0 } else { 1.0 / 60.0 };
            // A few thousandths off, and now and then one picture is missed.
            let dt = usual * if i % 400 == 399 { 2.0 } else { 1.0 + 0.3 * ((i * 7919 % 101) as f32 / 50.0 - 1.0) };
            let out = e.step(dt, false);
            (real, shown) = (real + dt, shown + out);
            if i > 20 && i % 400 != 399 && !(2000..2020).contains(&i) {
                worst = worst.max((out / usual - 1.0).abs());
            }
        }
        assert!(worst < 0.16, "{worst}");
        assert!((real - shown).abs() < 0.05, "{real} {shown}");
    }
    /// With one more picture ready it is woken late and then twice in a hurry, and of that nothing is to be seen.
    #[test]
    fn with_one_more_ready_a_late_one_is_not_seen() {
        let (mut e, mut real, mut shown, mut worst) = (Even::default(), 0.0f32, 0.0f32, 0.0f32);
        for i in 0..4000 {
            let dt = [1.0, 1.0, 1.9, 0.1, 1.0, 1.5, 0.5, 1.2, 0.8, 1.0][i % 10] / 60.0;
            let out = e.step(dt, i > 60);
            (real, shown) = (real + dt, shown + out);
            if i > 400 {
                worst = worst.max((out * 60.0 - 1.0).abs());
            }
        }
        assert!(worst < 0.09, "{worst}");
        assert!((real - shown).abs() < 0.06, "{real} {shown}");
    }
    use smooth_shapes::color::rgb;
    #[test]
    fn the_light_goes_all_the_way_round() {
        let all = [rgb(0xff0000), rgb(0x00ff00), rgb(0x0000ff), rgb(0xffff00), rgb(0xff00ff)];
        assert_eq!((tone(&all, 0.0), tone(&all, 0.2), tone(&all, 1.4)), (all[0], all[1], all[2]));
        // No jump where it closes.
        let (a, b) = (tone(&all, 0.9999), tone(&all, 0.0));
        assert!((a.r - b.r).abs() + (a.g - b.g).abs() + (a.b - b.b).abs() < 0.01);
    }
    #[test]
    fn without_the_edges_only_the_large_player_has_light() {
        assert_eq!([(true, false), (true, true), (false, true), (false, false)].map(|(e, w)| shines(e, w)), [true, true, true, false]);
        assert!(wish::FULL_AFTER.steps.iter().all(|t| Duration::from_millis(*t as u64) > AHEAD));
    }
    #[test]
    fn no_two_keys_lie_on_each_other() {
        for (centre, less, high) in [(false, 0.0, OPEN.1), (false, BAR, OPEN.1 - BAR), (true, 0.0, CENTRE.1 + ROW), (true, BAR, CENTRE.1 + ROW - BAR)] {
            let all: Vec<Rect> = (0..=SINGS).filter(|i| *i != LINE || less == 0.0).filter_map(|i| place(i, centre, less)).collect();
            assert_eq!(all.len(), 6 + (less == 0.0) as usize + 2 * centre as usize);
            for (i, a) in all.iter().enumerate() {
                assert!(a.x >= 8.0 && a.x + a.w <= if centre { CENTRE.0 } else { OPEN.0 } - 8.0 && a.y + a.h <= high - 8.0, "{centre} {i} {a:?}");
                assert!(all[..i].iter().all(|b| a.x >= b.x + b.w || b.x >= a.x + a.w || a.y >= b.y + b.h || b.y >= a.y + a.h), "{centre} {i}");
            }
        }
    }
    #[test]
    fn a_heavy_bass_still_moves() {
        // It never gets quieter than this, and yet most of the time the bar is far from its top.
        let all: Vec<f32> = (0..200).map(|i| swing(0.8 + 0.2 * (1.0 - (i as f32 / 25.0).fract()), (0.9, 0.05))).collect();
        let (low, high) = all.iter().fold((1.0f32, 0.0f32), |a, v| (a.0.min(*v), a.1.max(*v)));
        assert!(high - low > 0.6 && all.iter().filter(|v| **v > 0.85 * high).count() < 80, "{low} {high}");
        assert!(swing(0.0, (0.0, 0.0)) < 0.2, "silence is flat");
    }
    #[test]
    fn the_bar_gives_way_to_the_pointer() {
        // Where the button that closes a window is, there is nothing of it, with or without the cover.
        for below in [26.0, BELOW + COVER] {
            assert!([(-2.0, 0.0), (-20.0, 16.0), (-140.0, 30.0)].iter().all(|p| aim(*p, below) == 0.0));
            let way: Vec<f32> = (0..40).map(|i| aim((-30.0, i as f32 * 6.0), below)).collect();
            assert!(way.windows(2).all(|w| w[0] <= w[1] && w[1] - w[0] < 0.08) && way[39] == 1.0, "{way:?}");
        }
        assert!(aim((-900.0, 4.0), 26.0) == 1.0 && aim((40.0, 10.0), 26.0) == 1.0);
    }
    #[test]
    fn a_window_counts_only_where_it_is() {
        let r = |left, top, right, bottom| RECT { left, top, right, bottom };
        let (one, two) = (r(0, 0, 1920, 1080), r(1920, 0, 4480, 1440));
        assert!(taken(&[r(100, 100, 900, 700)], &one) && !taken(&[r(100, 100, 900, 700)], &two));
        // A maximised window reaches a few pixels over its screen.
        assert!(!taken(&[r(1912, -8, 4488, 1400)], &one) && taken(&[r(1912, -8, 4488, 1400)], &two));
        assert!(!taken(&[], &one));
    }
}
