//! Draws the light: one small picture per screen that Windows stretches over it. Light has no edges, so nobody sees that it
//! is small, and the graphics chip has a quarter of the work.
//!
//! It is never drawn sooner than Windows has shown the last one, so the clock of the screen sets the pace: every one, second,
//! third or fourth picture of it, whichever is closest to 75 a second.
use crate::dj::{deep, punch, wear, Sheet, HIS, LOOKS};
use crate::mixes;
use smooth_shapes::color::Color;
use std::cell::Cell;
use smooth_compose::Gfx;
use std::cell::RefCell;
/// Some words of the song that hang in front of a scene, as `verse.rs` has laid them out: the sheet they are on, how it is shown,
/// and where each of them is and since when.
pub struct Said {
    pub of: ID3D11ShaderResourceView,
    pub rows: [[f32; 4]; 3],
    pub bars: [[f32; 4]; 6],
    pub rings: [[f32; 4]; 4],
    pub tilt: [f32; 2],
}
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering::{Acquire, Release}};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::{CloseHandle, HANDLE, LUID};
use windows::Win32::Graphics::Direct3D::{D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST, D3D_DRIVER_TYPE_UNKNOWN};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_LOWEST};
use windows::Win32::System::WinRT::Composition::ICompositorInterop;
use windows::UI::Composition::*;
use windows_numerics::Vector2;

/// The programs for the graphics chip, as shader.ps1 leaves them.
static PROGRAMS: &[u8] = include_bytes!("light.bin");
/// One of them, unpacked. That takes a thousandth of a second, and each is wanted once.
fn program(n: usize) -> Vec<u8> {
    #[cfg(feature = "shots")]
    if let Some(p) = tried(n) {
        return p;
    }
    let mut at = 0;
    for i in 0.. {
        let [whole, long] = [0, 4].map(|k| u32::from_le_bytes(PROGRAMS[at + k..at + k + 4].try_into().unwrap()) as usize);
        if i == n {
            return unpack(&PROGRAMS[at + 8..at + 8 + long], whole);
        }
        at += 8 + long;
    }
    unreachable!()
}
/// For trying things: made out of the text itself, without anything else being built anew.
#[cfg(feature = "shots")]
fn tried(n: usize) -> Option<Vec<u8>> {
    use std::ffi::c_void;
    use windows::Win32::Graphics::Direct3D::ID3DBlob;
    let text = std::fs::read(std::env::var_os("TYTO_HLSL")?).ok()?;
    let from: usize = std::env::var("TYTO_FROM").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    if n < from {
        return None;
    }
    type Compile = unsafe extern "system" fn(*const c_void, usize, PCSTR, *const c_void, *const c_void, PCSTR, PCSTR, u32, u32, *mut Option<ID3DBlob>, *mut Option<ID3DBlob>) -> HRESULT;
    let f: Compile = unsafe { std::mem::transmute(crate::sys::export(w!("d3dcompiler_47.dll"), s!("D3DCompile"))?) };
    let (entry, model) = if n == 0 { ("vs\0".to_string(), s!("vs_5_0")) } else { (format!("p{}\0", n - 1), s!("ps_5_0")) };
    let (mut code, mut why, since) = (None, None, Instant::now());
    let level = if std::env::var_os("TYTO_BEST").is_some() { 0x8000 } else { 0x4000 };
    let r = unsafe { f(text.as_ptr() as _, text.len(), PCSTR::null(), std::ptr::null(), std::ptr::null(), PCSTR(entry.as_ptr()), model, level, 0, &mut code, &mut why) };
    let read = |b: ID3DBlob| unsafe { std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize()).to_vec() };
    if let (true, Some(w)) = (r.is_err(), why) {
        eprintln!("p{}: {}", n as i32 - 1, String::from_utf8_lossy(&read(w)));
    }
    eprintln!("p{} took {:.1} s", n as i32 - 1, since.elapsed().as_secs_f32());
    code.map(read)
}
/// Whether this one is among those that were asked for by name; a star at the end stands for anything.
#[cfg(feature = "shots")]
fn asked(name: &str) -> bool {
    std::env::var("TYTO_ONLY").map_or(true, |o| o.split(',').any(|w| w == name || w.strip_suffix('*').is_some_and(|w| name.starts_with(w))))
}
fn unpack(from: &[u8], whole: usize) -> Vec<u8> {
    use std::ffi::c_void;
    type Make = unsafe extern "system" fn(u32, *const c_void, *mut *mut c_void) -> i32;
    type Take = unsafe extern "system" fn(*mut c_void, *const u8, usize, *mut u8, usize, *mut usize) -> i32;
    type Close = unsafe extern "system" fn(*mut c_void) -> i32;
    let there = |n: PCSTR| crate::sys::export(w!("cabinet.dll"), n);
    let (mut with, mut to, mut used) = (std::ptr::null_mut(), vec![0; whole], 0);
    if let (Some(make), Some(take), Some(close)) = (there(s!("CreateDecompressor")), there(s!("Decompress")), there(s!("CloseDecompressor"))) {
        unsafe {
            let (make, take, close): (Make, Take, Close) = (std::mem::transmute(make), std::mem::transmute(take), std::mem::transmute(close));
            // 5 is LZMS, as shader.ps1 packs them.
            if make(5, std::ptr::null(), &mut with) != 0 {
                take(with, from.as_ptr(), from.len(), to.as_mut_ptr(), whole, &mut used);
                close(with);
            }
        }
    }
    // Without it there is an empty one, which the graphics chip turns down like any other it cannot use.
    to.truncate(used);
    to
}
/// How high the picture is, at most. Mist is as good when it is small, lines need more, and ink the most.
const MIST: f32 = 288.0;
const HAZE: f32 = 384.0;
const LINES: f32 = 540.0;
const INK: f32 = 648.0;
fn high(look: usize) -> f32 {
    match LOOKS[look].0 {
        "silk" | "smoke" => MIST,
        // Their colours pass into one another, so nobody can tell.
        "chrome" | "lake" | "purge" => LINES,
        "nebula" => HAZE,
        // Every dot of a room is dear.
        _ if deep(look) => LINES,
        "ridges" | "cells" | "foil" | "plasma" | "hyper" | "scope" => LINES,
        "aurora" | "beams" => HAZE,
        _ if look >= HIS => INK,
        _ => LINES,
    }
}
/// Not a look but the bar at the top, whose program comes after all of theirs.
pub const STRIP: usize = LOOKS.len();
/// Nor this: it goes over the finished picture and smooths its edges.
const EDGES: usize = mixes::FIRST + 1;
/// How many programs there are. What is mixed out of parts has none of its own: a few serve them all.
const MIXED: usize = mixes::FIRST + 2;
/// The one for the words of a song comes after those.
const WORDS: usize = MIXED + mixes::PROGRAMS;
/// And last the one that finishes a picture that was painted finely.
const FINISH: usize = WORDS + 1;
/// And the one that only makes it as large as it is shown.
const SPREAD: usize = WORDS + 2;
const PROGRAMS_: usize = SPREAD + 1;
/// Which program a look needs.
fn needs(look: usize) -> impl Iterator<Item = usize> {
    std::iter::once(if look == STRIP { mixes::FIRST } else { mixes::of(look).map_or(look, |m| MIXED + m.place) })
}
/// Whose edges show steps without it, as measured by `edges`. The others smooth theirs themselves and would only be blurred.
fn stepped(look: usize) -> bool {
    deep(look) || matches!(LOOKS[look].0, "acid" | "julia" | "foil" | "wipers" | "woods" | "deco" | "fireworks" | "disco" | "ribbons" | "facets" | "snow" | "puff" | "helix" | "aero" | "shift" | "cubes")
}
/// These stand at the foot of the screen and leave its upper edge to the glow, so the bar shows them from there: 1, and 0 for all
/// others and for the whole screen, where there is something everywhere.
pub fn low(look: usize, full: f32) -> f32 {
    const LOW: [&str; 38] = [
        "skyline", "grid", "woods", "peaks", "clown", "vinyl", "crowd", "hands", "garden", "racer", "purge", "flask", "lamps", "road", "aero", "joint", "neon", "fireworks", "tree",
        "radar", "ridges", "cassette", "helix", "plasma", "falling", "platform", "summer", "wave", "cockpit", "crows", "candles", "graves", "barbed", "saucers", "bottles", "burnout", "motor", "grinder",
    ];
    (full < 0.5 && LOOKS.get(look).is_some_and(|l| LOW.contains(&l.0))) as u8 as f32
}
/// What the bar needs to know besides, which has this size: it shows an eighth of the height of the screen.
pub fn small(mut s: Sheet, (w, h): (f32, f32)) -> Sheet {
    (s[5][2], s[5][3]) = (s[0][1] * 0.125 / h, w);
    s
}
/// How large the pictures are when the graphics chip is short of breath, and whether they come less often too. The first is
/// what every chip gets that manages it.
const EASE: [(f32, u32); 4] = [(1.0, 0), (0.8, 0), (0.62, 0), (0.5, 1)];
/// Thousandths of a second for one picture: above the first it is too much for a small chip, below the second there is room.
const HEAVY: f32 = 7.0;
const EASY: f32 = 4.2;
/// Where to go from a step, with what a picture costs there and how many seconds it has been so.
fn ease(step: usize, ms: f32, seconds: f32) -> usize {
    if ms > HEAVY && seconds > 2.0 && step + 1 < EASE.len() {
        return step + 1;
    }
    // Only back when it would not be too much there again.
    let grows = |to: usize| (EASE[to].0 / EASE[step].0).powi(2);
    if step > 0 && seconds > 8.0 && ms * grows(step - 1) < EASY { step - 1 } else { step }
}
/// How high the picture is for whoever wants it as fine as it gets, from the finest down. Each look goes as far up as the chip
/// manages: a drawing may cost it little, and a room twenty times that.
const FINE: [u32; 10] = [2160, 1800, 1512, 1296, 1080, 900, 756, 648, 540, 432];
/// Where a look goes from `at` with what a picture costs there and what it may cost, and how far up it goes at most from then on.
fn finer(at: usize, most: usize, ms: f32, may: f32) -> (usize, usize) {
    let costs = |n: usize| ms * (FINE[n] as f32 / FINE[at] as f32).powi(2);
    let mut n = at;
    if ms > may {
        while n + 1 < FINE.len() && costs(n) > may * 0.85 {
            n += 1;
        }
        // What was too much is never tried again, but what lies between may be.
        return (n, (at + 1).min(n));
    }
    // Rooms cost more than their dots when they are large, so it goes up a little at a time.
    while n > most && n + 2 > at && costs(n - 1) < may * 0.8 {
        n -= 1;
    }
    (n, most)
}
/// How fine each look is drawn, on the desktop and on the whole screen.
struct Grades {
    /// Where it is, and how far up it may go.
    all: Vec<(u8, u8)>,
    /// The one that is timed: which it is, where it was, how often it was timed there, and what came out.
    now: (usize, u8, u32, f32),
    since: Instant,
}
impl Grades {
    fn new() -> Grades {
        Grades { all: vec![], now: (0, 0, 0, 0.0), since: Instant::now() }
    }
    /// A strong card begins at the top, any other chip in the middle.
    fn of(&mut self, key: usize, strong: bool) -> (u8, u8) {
        if self.all.is_empty() {
            self.all = vec![(u8::MAX, 0); LOOKS.len() * 2];
        }
        // What was too much while something else kept the chip busy may be tried again some day.
        if self.since.elapsed().as_secs() > 300 {
            self.since = Instant::now();
            self.all.iter_mut().for_each(|g| g.1 = 0);
        }
        let g = &mut self.all[key];
        if g.0 == u8::MAX {
            g.0 = if strong { 0 } else if deep(key / 2) { 7 } else { 5 };
        }
        *g
    }
    fn timed(&mut self, key: usize, at: u8, ms: f32, may: f32) {
        let (k, was, n, mid) = self.now;
        self.now = if (k, was) == (key, at) { (key, at, n + 1, mid + (ms - mid) / (n + 1).min(6) as f32) } else { (key, at, 1, ms) };
        let (_, _, n, mid) = self.now;
        let Some(g) = self.all.get_mut(key).filter(|g| g.0 == at) else { return };
        // Twice too much is believed at once.
        if n >= 3 || ms > may * 2.0 {
            let to = finer(at as usize, g.1 as usize, if n >= 3 { mid } else { ms }, may);
            #[cfg(feature = "shots")]
            if to.0 != at as usize || n == 3 {
                crate::music::beat::say(&format!("  {}-{} at {} lines takes {:.1} ms of {may:.1}, so {}", LOOKS[key / 2].0, ["desk", "full"][key % 2], FINE[at as usize], if n >= 3 { mid } else { ms }, FINE[to.0]));
            }
            *g = (to.0 as u8, to.1 as u8);
        }
    }
}
/// Times the graphics chip itself, a few times a second.
struct Meter {
    /// Whose picture it is, when it is painted finely: the look, how fine, and how long it may take.
    whose: Cell<Option<(usize, u8, f32)>>,
    /// The same for the one that the clock ran for.
    timed: Cell<Option<(usize, u8, f32)>>,
    grades: RefCell<Grades>,
    steady: ID3D11Query,
    from: ID3D11Query,
    till: ID3D11Query,
    waits: Cell<bool>,
    n: Cell<u32>,
    ms: Cell<f32>,
    step: Cell<usize>,
    since: Cell<Instant>,
}
impl Meter {
    fn new(dev: &ID3D11Device) -> Option<Meter> {
        let clock = |kind| unsafe {
            let mut q = None;
            dev.CreateQuery(&D3D11_QUERY_DESC { Query: kind, MiscFlags: 0 }, Some(&mut q)).ok()?;
            q
        };
        Some(Meter { whose: Cell::new(None), timed: Cell::new(None), grades: RefCell::new(Grades::new()), steady: clock(D3D11_QUERY_TIMESTAMP_DISJOINT)?, from: clock(D3D11_QUERY_TIMESTAMP)?, till: clock(D3D11_QUERY_TIMESTAMP)?, waits: Cell::new(false), n: Cell::new(0), ms: Cell::new(0.0), step: Cell::new(0), since: Cell::new(Instant::now()) })
    }
    /// Whether the picture that comes now is timed.
    fn begin(&self, c: &ID3D11DeviceContext) -> bool {
        self.n.set(self.n.get().wrapping_add(1));
        let on = !self.waits.get() && self.n.get() % 8 == 0;
        if on {
            self.timed.set(self.whose.get());
            unsafe {
                c.Begin(&self.steady);
                c.End(&self.from);
            }
        }
        on
    }
    fn end(&self, c: &ID3D11DeviceContext) {
        unsafe {
            c.End(&self.till);
            c.End(&self.steady);
        }
        self.waits.set(true);
    }
    /// Takes the answer if it is there; nobody waits for it.
    fn read(&self, c: &ID3D11DeviceContext) {
        if !self.waits.get() {
            return;
        }
        let (mut a, mut b, mut d) = (0u64, 0u64, D3D11_QUERY_DATA_TIMESTAMP_DISJOINT::default());
        let get = |q: &ID3D11Query, to: *mut std::ffi::c_void, n: usize| unsafe { c.GetData(q, Some(to), n as u32, D3D11_ASYNC_GETDATA_DONOTFLUSH.0 as u32) }.is_ok();
        if !get(&self.steady, &mut d as *mut _ as _, size_of_val(&d)) || d.Frequency == 0 {
            return;
        }
        get(&self.from, &mut a as *mut _ as _, 8);
        get(&self.till, &mut b as *mut _ as _, 8);
        self.waits.set(false);
        if d.Disjoint.as_bool() || a == 0 || b < a {
            return;
        }
        let (now, was) = ((b - a) as f32 / d.Frequency as f32 * 1000.0, self.ms.get());
        if let Some((key, at, may)) = self.timed.get() {
            // Two at once say nothing about either.
            if key != usize::MAX {
                self.grades.borrow_mut().timed(key, at, now, may);
            }
            return;
        }
        self.ms.set(if was == 0.0 { now } else { was + (now.min(60.0) - was) * 0.12 });
        let step = ease(self.step.get(), self.ms.get(), self.since.get().elapsed().as_secs_f32());
        if step != self.step.replace(step) {
            self.since.set(Instant::now());
            self.ms.set(0.0);
            crate::fault::log(&format!("light: step {step} after {:.1} ms", was));
        }
    }
}

/// One look to be drawn.
pub struct Coat {
    pub look: usize,
    pub tones: [Color; 5],
    /// How far it fills the screen.
    pub full: f32,
    pub role: Role,
    /// How far what comes is there, in which way it comes, and a number that makes no two times alike.
    pub pass: (f32, usize, f32),
    /// How far it may take all the colours there are, whatever its own are.
    pub wild: f32,
    /// It was there before the one that comes, and goes on by its own clock.
    pub old: bool,
}
/// Whether it is alone, makes room, or is laid over what was drawn before.
#[derive(Clone, Copy, PartialEq)]
pub enum Role {
    Stays,
    Goes,
    Comes,
}

/// Has the programs translated for the graphics chip on the side. The driver does that when one is made and once more when it is
/// first drawn with, which takes a small chip up to a quarter of a second, and all that time nothing moves. So another device of
/// the same chip does both on a thread that gives way to everything else. The driver remembers what it has translated, for this
/// device and for the next start, and hands it out at once.
struct Aside {
    ask: Sender<usize>,
    /// Which one it is at, and which are done.
    at: Cell<Option<usize>>,
    done: Arc<[AtomicBool; PROGRAMS_]>,
}
impl Aside {
    fn new(dev: &ID3D11Device) -> Option<Aside> {
        let (ask, asked) = channel();
        let done: Arc<[AtomicBool; PROGRAMS_]> = Arc::new([const { AtomicBool::new(false) }; PROGRAMS_]);
        let (to, from) = (done.clone(), unsafe { dev.cast::<IDXGIDevice>().ok()?.GetAdapter().ok()?.GetDesc().ok()?.AdapterLuid });
        std::thread::Builder::new().name("programs".into()).spawn(move || aside(from, asked, &to[..])).ok()?;
        Some(Aside { ask, at: Cell::new(None), done })
    }
}
fn aside(chip: LUID, asked: Receiver<usize>, done: &[AtomicBool]) {
    unsafe {
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_LOWEST);
    }
    // The device is only there while there is something to do.
    while let Ok(first) = asked.recv() {
        let bench = Bench::new(chip);
        let mut next = Ok(first);
        while let Ok(n) = next {
            if let Ok(b) = &bench {
                let _ = b.try_out(n);
            }
            // Even if that went wrong: then it is made where it is needed, as late as that may be.
            done[n].store(true, Release);
            next = asked.recv_timeout(Duration::from_secs(5));
        }
    }
}
struct Bench {
    dev: ID3D11Device,
    ctx: ID3D11DeviceContext,
    corners: Option<ID3D11VertexShader>,
    view: Option<ID3D11RenderTargetView>,
    now: Option<ID3D11Buffer>,
    blend: Option<ID3D11BlendState>,
    done: ID3D11Query,
}
impl Bench {
    fn new(chip: LUID) -> Result<Bench> {
        unsafe {
            let adapter: IDXGIAdapter = CreateDXGIFactory1::<IDXGIFactory4>()?.EnumAdapterByLuid(chip)?;
            let mut dev = None;
            D3D11CreateDevice(&adapter, D3D_DRIVER_TYPE_UNKNOWN, Default::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_PREVENT_INTERNAL_THREADING_OPTIMIZATIONS, None, D3D11_SDK_VERSION, Some(&mut dev), None, None)?;
            let dev = dev.ok_or_else(Error::empty)?;
            let (mut corners, mut t, mut view, mut now, mut done) = (None, None, None, None, None);
            dev.CreateVertexShader(&program(0), None, Some(&mut corners))?;
            dev.CreateTexture2D(&D3D11_TEXTURE2D_DESC { Width: 8, Height: 8, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_DEFAULT, BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32, CPUAccessFlags: 0, MiscFlags: 0 }, None, Some(&mut t))?;
            dev.CreateRenderTargetView(t.as_ref().ok_or_else(Error::empty)?, None, Some(&mut view))?;
            let sheet: Sheet = [[1.0; 4]; 27];
            dev.CreateBuffer(&D3D11_BUFFER_DESC { ByteWidth: size_of::<Sheet>() as u32, Usage: D3D11_USAGE_IMMUTABLE, BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32, ..Default::default() }, Some(&D3D11_SUBRESOURCE_DATA { pSysMem: sheet.as_ptr() as _, ..Default::default() }), Some(&mut now))?;
            dev.CreateQuery(&D3D11_QUERY_DESC { Query: D3D11_QUERY_EVENT, MiscFlags: 0 }, Some(&mut done))?;
            Ok(Bench { ctx: dev.GetImmediateContext()?, blend: Some(over(&dev)?), dev, corners, view, now, done: done.ok_or_else(Error::empty)? })
        }
    }
    /// Makes one and draws a few dots with it, both alone and laid over something.
    fn try_out(&self, n: usize) -> Result<()> {
        unsafe {
            let (c, mut p) = (&self.ctx, None);
            self.dev.CreatePixelShader(&program(n + 1), None, Some(&mut p))?;
            c.OMSetRenderTargets(Some(&[self.view.clone()]), None);
            c.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: 8.0, Height: 8.0, MaxDepth: 1.0, ..Default::default() }]));
            c.IASetPrimitiveTopology(D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            c.VSSetShader(self.corners.as_ref(), None);
            c.PSSetConstantBuffers(0, Some(&[self.now.clone()]));
            c.PSSetShader(p.as_ref(), None);
            // What only paints parts of a scene is never laid over another.
            for blend in [None, self.blend.as_ref()].into_iter().take(if n <= WORDS { 2 } else { 1 }) {
                c.OMSetBlendState(blend, None, u32::MAX);
                c.Draw(3, 0);
            }
            c.End(&self.done);
            c.Flush();
            let (mut yes, since) = (BOOL(0), Instant::now());
            while c.GetData(&self.done, Some(&mut yes as *mut _ as _), size_of::<BOOL>() as u32, 0).is_ok() && !yes.as_bool() && since.elapsed().as_secs() < 3 {
                std::thread::sleep(Duration::from_millis(2));
            }
            Ok(())
        }
    }
}
/// The second look is laid over the first by as much as it has come, which its program says for every dot.
fn over(dev: &ID3D11Device) -> Result<ID3D11BlendState> {
    let (mut b, mut blend) = (D3D11_BLEND_DESC::default(), None);
    b.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
        BlendEnable: true.into(), SrcBlend: D3D11_BLEND_SRC1_COLOR, DestBlend: D3D11_BLEND_INV_SRC1_COLOR, BlendOp: D3D11_BLEND_OP_ADD,
        SrcBlendAlpha: D3D11_BLEND_SRC1_ALPHA, DestBlendAlpha: D3D11_BLEND_INV_SRC1_ALPHA, BlendOpAlpha: D3D11_BLEND_OP_ADD, RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
    };
    unsafe { dev.CreateBlendState(&b, Some(&mut blend))? };
    blend.ok_or_else(Error::empty)
}

/// A picture that is not finished yet.
struct Draft {
    size: (u32, u32),
    on: ID3D11RenderTargetView,
    of: ID3D11ShaderResourceView,
}
impl Draft {
    /// `small`: with smaller copies of itself, for what glows around it.
    fn new(dev: &ID3D11Device, size: (u32, u32), small: bool) -> Result<Draft> {
        unsafe {
            let (mut t, mut on, mut of) = (None, None, None);
            dev.CreateTexture2D(&D3D11_TEXTURE2D_DESC { Width: size.0, Height: size.1, MipLevels: if small { 0 } else { 1 }, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_DEFAULT, BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32, CPUAccessFlags: 0, MiscFlags: if small { D3D11_RESOURCE_MISC_GENERATE_MIPS.0 as u32 } else { 0 } }, None, Some(&mut t))?;
            let t = t.ok_or_else(Error::empty)?;
            dev.CreateRenderTargetView(&t, None, Some(&mut on))?;
            dev.CreateShaderResourceView(&t, None, Some(&mut of))?;
            Ok(Draft { size, on: on.ok_or_else(Error::empty)?, of: of.ok_or_else(Error::empty)? })
        }
    }
}
/// What is done to a picture once it is painted: it is only made as large as it is shown, its edges are made sharp and what shines
/// glows, or there are rays of light as well.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hand {
    Plain,
    Good,
    Rich,
}
/// What all screens share.
pub struct Kit {
    dev: ID3D11Device,
    ctx: ID3D11DeviceContext,
    corners: ID3D11VertexShader,
    /// Each is made when it is first needed.
    looks: RefCell<[Option<ID3D11PixelShader>; PROGRAMS_]>,
    now: ID3D11Buffer,
    blend: ID3D11BlendState,
    /// Smooths edges, and the pictures it works on, one for each size there is.
    edges: RefCell<Option<(ID3D11PixelShader, ID3D11SamplerState)>>,
    drafts: RefCell<Vec<Draft>>,
    /// The large ones, before they are finished.
    fine: RefCell<Vec<Draft>>,
    /// Whether it is a graphics card, and not the chip inside the processor.
    strong: bool,
    clear: RefCell<Option<ID3D11SamplerState>>,
    meter: Option<Meter>,
    aside: Option<Aside>,
}
impl Kit {
    pub fn new(gfx: &Gfx) -> Result<Rc<Kit>> {
        Kit::on(gfx.d3d(), false)
    }
    /// `strong`: on the graphics card.
    pub fn on(dev: ID3D11Device, strong: bool) -> Result<Rc<Kit>> {
        unsafe {
            let (ctx, mut corners, mut now) = (dev.GetImmediateContext()?, None, None);
            dev.CreateVertexShader(&program(0), None, Some(&mut corners))?;
            let size = D3D11_BUFFER_DESC { ByteWidth: size_of::<Sheet>() as u32, Usage: D3D11_USAGE_DYNAMIC, BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32, CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32, ..Default::default() };
            dev.CreateBuffer(&size, None, Some(&mut now))?;
            let missing = Error::empty;
            Ok(Rc::new(Kit { meter: Meter::new(&dev), aside: Aside::new(&dev), blend: over(&dev)?, dev, ctx, corners: corners.ok_or_else(missing)?, looks: RefCell::new([const { None }; PROGRAMS_]), now: now.ok_or_else(missing)?, edges: RefCell::new(None), drafts: RefCell::new(vec![]), fine: RefCell::new(vec![]), strong, clear: RefCell::new(None) }))
        }
    }
    fn look(&self, n: usize) -> Result<ID3D11PixelShader> {
        let slot = &mut self.looks.borrow_mut()[n];
        if slot.is_none() {
            #[cfg(feature = "shots")]
            crate::music::beat::slow(|| format!("program {n}"), || unsafe { self.dev.CreatePixelShader(&program(n + 1), None, Some(slot)) })?;
            #[cfg(not(feature = "shots"))]
            unsafe { self.dev.CreatePixelShader(&program(n + 1), None, Some(slot))? };
        }
        slot.clone().ok_or_else(Error::empty)
    }
    fn ease(&self) -> (f32, u32) {
        EASE[self.meter.as_ref().map_or(0, |m| m.step.get())]
    }
    /// The chip is too small for whole rooms.
    pub fn weak(&self) -> bool {
        self.ease().0 < 0.7
    }
    /// Whether a look can be drawn at once.
    pub fn has(&self, look: usize) -> bool {
        look > STRIP || needs(look).all(|p| self.looks.borrow()[p].is_some())
    }
    /// Has these made ready one after the other, so that the first picture of none is late. Costs nothing here.
    pub fn warm(&self, wanted: impl IntoIterator<Item = usize>) {
        let next = || wanted.into_iter().filter(|n| *n <= STRIP).flat_map(needs).find(|p| self.looks.borrow()[*p].is_none());
        let Some(a) = &self.aside else {
            if let Some(n) = next() {
                let _ = self.look(n);
            }
            return;
        };
        if let Some(n) = a.at.get() {
            if !a.done[n].load(Acquire) {
                return;
            }
            a.at.set(None);
            let _ = self.look(n);
        }
        if let Some(n) = next() {
            match a.ask.send(n) {
                Ok(()) => a.at.set(Some(n)),
                Err(_) => _ = self.look(n),
            }
        }
    }
    /// Has the program for the words made ready, and says whether it is.
    pub fn speaks(&self) -> bool {
        self.ready(WORDS)
    }
    fn ready(&self, program: usize) -> bool {
        let there = self.looks.borrow()[program].is_some();
        if !there {
            match &self.aside {
                Some(a) if a.at.get().is_none() => if a.ask.send(program).is_ok() { a.at.set(Some(program)) },
                Some(a) => if a.at.get().is_some_and(|n| a.done[n].load(Acquire)) { self.warm([]) },
                None => _ = self.look(program),
            }
        }
        there
    }
    pub fn device(&self) -> &ID3D11Device {
        &self.dev
    }
    /// Whether everything is there to paint these finely at once.
    pub fn set(&self, looks: [usize; 2]) -> bool {
        self.warm(looks);
        looks.iter().all(|l| self.has(*l)) && self.ready(FINISH)
    }
    /// How fine these looks are painted, for whoever wants at most so many lines and has `may` thousandths of a second for a picture.
    /// Nothing until all that takes is there.
    fn grade(&self, looks: [usize; 2], full: bool, lines: u32, may: f32) -> Option<u32> {
        // Where colours pass into one another nobody can tell more dots from fewer.
        let top = looks.map(|l| FINE.iter().position(|n| *n <= if high(l) < LINES { lines * 2 / 5 } else { lines }).unwrap_or(FINE.len() - 1));
        let Some(m) = &self.meter else { return Some(FINE[top[0].min(top[1]).max(4)]) };
        let (key, mut g) = (looks.map(|l| l * 2 + full as usize), m.grades.borrow_mut());
        let at = [0, 1].map(|i| (g.of(key[i], self.strong).0 as usize).max(top[i]));
        if key[0] == key[1] {
            m.whose.set(Some((key[0], at[0] as u8, may)));
            // So that it is timed where it is drawn.
            g.all[key[0]].0 = at[0] as u8;
            return Some(FINE[at[0]]);
        }
        // Both are drawn while one passes into the other, so each gets its share.
        m.whose.set(Some((usize::MAX, 0, may)));
        let n = at.map(|a| (FINE[a] as f32).powi(-2)).iter().sum::<f32>().powf(-0.5) as u32;
        Some(FINE[FINE.iter().position(|l| *l <= n).unwrap_or(FINE.len() - 1)])
    }
    /// Gives back what only large pictures need.
    pub fn rest(&self) {
        self.fine.borrow_mut().clear();
        self.drafts.borrow_mut().clear();
    }
    #[cfg(any(feature = "shots", feature = "diag"))]
    fn draw(&self, to: &ID3D11RenderTargetView, size: (u32, u32), s: &mut Sheet, coats: &[Coat]) -> Result<()> {
        self.play(to, size, s, coats, &[], None)
    }
    /// `fine`: how large it is painted before it is finished in the size it is shown in, and with how much of a finish.
    fn play(&self, to: &ID3D11RenderTargetView, size: (u32, u32), s: &mut Sheet, coats: &[Coat], said: &[Said], fine: Option<((u32, u32), Hand)>) -> Result<()> {
        // A chip that is short of breath needs it for the picture itself, and where many dots go into one there are no steps.
        let smooth = !self.weak() && fine.is_none_or(|f| f.0.1 * 2 < size.1 * 3) && coats.iter().any(|c| c.full > 0.5 && c.look < STRIP && stepped(c.look));
        if let Some(m) = self.meter.as_ref().filter(|_| fine.is_none_or(|f| f.1 == Hand::Plain)) {
            m.whose.set(None);
        }
        self.paint(to, size, s, coats, smooth, said, fine)
    }
    /// How the parts of a scene, and the words, are looked up.
    fn clear(&self) -> Result<Option<ID3D11SamplerState>> {
        let mut clear = self.clear.borrow_mut();
        if clear.is_none() {
            unsafe { self.dev.CreateSamplerState(&D3D11_SAMPLER_DESC { Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR, AddressU: D3D11_TEXTURE_ADDRESS_CLAMP, AddressV: D3D11_TEXTURE_ADDRESS_CLAMP, AddressW: D3D11_TEXTURE_ADDRESS_CLAMP, ComparisonFunc: D3D11_COMPARISON_NEVER, MaxLOD: f32::MAX, ..Default::default() }, Some(&mut *clear))? };
        }
        Ok(clear.clone())
    }
    /// Writes words over what is there, in the colours of the look they belong to.
    unsafe fn say(&self, end: &ID3D11RenderTargetView, (w, h): (u32, u32), s: &Sheet, (look, tones): (usize, &[Color; 5]), said: &Said) -> Result<()> {
        let (c, mut s) = (&self.ctx, *s);
        // The colours of what is drawn have each their part: the pale one is for letters. Those of the lights are all alike, so here
        // they get one.
        wear(&mut s, &if look < HIS { [tones[0], tones[2], tones[1], tones[3].mix(Color::WHITE, 0.86), tones[4].mix(Color::WHITE, 0.45)] } else { *tones });
        s[6..12].copy_from_slice(&said.bars);
        s[12..16].copy_from_slice(&said.rings);
        s[22] = [said.tilt[0], said.tilt[1], 0.0, 0.0];
        s[23..26].copy_from_slice(&said.rows);
        self.tell(&s)?;
        c.OMSetRenderTargets(Some(&[Some(end.clone())]), None);
        c.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: w as f32, Height: h as f32, MaxDepth: 1.0, ..Default::default() }]));
        c.OMSetBlendState(Some(&self.blend), None, u32::MAX);
        c.PSSetShaderResources(3, Some(&[Some(said.of.clone())]));
        c.PSSetSamplers(1, Some(&[self.clear()?]));
        c.PSSetShader(&self.look(WORDS)?, None);
        c.Draw(3, 0);
        Ok(())
    }
    /// Hands the programs what they need to know.
    unsafe fn tell(&self, s: &Sheet) -> Result<()> {
        let mut m = D3D11_MAPPED_SUBRESOURCE::default();
        self.ctx.Map(&self.now, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut m))?;
        std::ptr::copy_nonoverlapping(s.as_ptr() as *const u8, m.pData as *mut u8, size_of::<Sheet>());
        self.ctx.Unmap(&self.now, 0);
        Ok(())
    }
    /// Something to draw on that can be read afterwards. The few sizes in use are kept.
    fn draft(&self, among: &RefCell<Vec<Draft>>, size: (u32, u32)) -> Result<(ID3D11RenderTargetView, ID3D11ShaderResourceView)> {
        let (small, mut all) = (std::ptr::eq(among, &self.fine), among.borrow_mut());
        match all.iter().position(|d| d.size == size) {
            Some(i) => {
                let d = all.remove(i);
                all.push(d);
            }
            None => {
                // Large ones take a lot of memory.
                if all.len() > if size.1 > 720 { 1 } else { 2 } {
                    all.remove(0);
                }
                all.push(Draft::new(&self.dev, size, small)?);
                if all.len() > 3 {
                    all.remove(0);
                }
            }
        }
        all.last().map(|d| (d.on.clone(), d.of.clone())).ok_or_else(Error::empty)
    }
    /// Paints one of the parts of a scene; what the programs need to know is there already.
    fn smoother(&self) -> Result<(ID3D11PixelShader, ID3D11SamplerState)> {
        let mut e = self.edges.borrow_mut();
        if e.is_none() {
            let (mut p, mut s) = (None, None);
            unsafe {
                self.dev.CreatePixelShader(&program(EDGES + 1), None, Some(&mut p))?;
                self.dev.CreateSamplerState(&D3D11_SAMPLER_DESC { Filter: D3D11_FILTER_MIN_MAG_LINEAR_MIP_POINT, AddressU: D3D11_TEXTURE_ADDRESS_CLAMP, AddressV: D3D11_TEXTURE_ADDRESS_CLAMP, AddressW: D3D11_TEXTURE_ADDRESS_CLAMP, ComparisonFunc: D3D11_COMPARISON_NEVER, ..Default::default() }, Some(&mut s))?;
            }
            *e = p.zip(s);
        }
        e.clone().ok_or_else(Error::empty)
    }
    fn paint(&self, end: &ID3D11RenderTargetView, shown: (u32, u32), s: &mut Sheet, coats: &[Coat], smooth: bool, said: &[Said], fine: Option<((u32, u32), Hand)>) -> Result<()> {
        let (w, h) = fine.map_or(shown, |f| f.0);
        let last = match fine {
            Some((size, Hand::Plain)) => Some((self.draft(&self.drafts, size)?, self.look(SPREAD)?)),
            Some((size, _)) => Some((self.draft(&self.fine, size)?, self.look(FINISH)?)),
            None => None,
        };
        let whole = end;
        let end = last.as_ref().map_or(end, |l| &l.0.0);
        // Without it there are steps, but a picture.
        let over = if smooth { self.draft(&self.drafts, (w, h)).and_then(|d| Ok((d, self.smoother()?))).ok() } else { None };
        let to = over.as_ref().map_or(end, |o| &o.0.0);
        unsafe {
            let c = &self.ctx;
            // The bar costs next to nothing and says nothing about the rest.
            let timed = self.meter.as_ref().filter(|_| coats[0].look != STRIP).filter(|m| { m.read(c); m.begin(c) });
            // Direct2D paints with the same device, so nothing is taken for granted.
            c.ClearState();
            c.IASetPrimitiveTopology(D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            c.VSSetShader(&self.corners, None);
            c.PSSetConstantBuffers(0, Some(&[Some(self.now.clone())]));
            let begun = [s[1][0], s[1][1]];
            for p in coats {
                wear(s, &p.tones);
                (s[1][0], s[1][1]) = if p.old { (s[22][2], s[22][3]) } else { (begun[0], begun[1]) };
                s[0][3] = p.full;
                for (to, v) in s[16..].iter_mut().zip([p.pass.0, p.pass.1 as f32, p.role as u32 as f32, p.pass.2]) {
                    to[3] = v;
                }
                s[20][3] = p.wild;
                s[21][0] = punch(p.look);
                let mixed = mixes::of(p.look);
                let (since, storm) = (s[1][0], s[26][1]);
                s[23..26].copy_from_slice(&mixed.as_ref().map_or([[0.0; 4]; 3], |m| m.rows(since, storm)));
                self.tell(s)?;
                c.OMSetRenderTargets(Some(&[Some(to.clone())]), None);
                c.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: w as f32, Height: h as f32, MaxDepth: 1.0, ..Default::default() }]));
                c.OMSetBlendState(if p.role == Role::Comes { Some(&self.blend) } else { None }, None, u32::MAX);
                c.PSSetShader(&self.look(needs(p.look).next().unwrap_or(p.look))?, None);
                c.Draw(3, 0);
            }
            if let Some(((_, of), (program, soft))) = &over {
                c.OMSetRenderTargets(Some(&[Some(end.clone())]), None);
                c.OMSetBlendState(None, None, u32::MAX);
                c.PSSetShaderResources(0, Some(&[Some(of.clone())]));
                c.PSSetSamplers(0, Some(&[Some(soft.clone())]));
                c.PSSetShader(program, None);
                c.Draw(3, 0);
            }
            let (w, h) = shown;
            if let Some(((_, of), program)) = &last {
                c.OMSetRenderTargets(None, None);
                let hand = fine.map_or(Hand::Plain, |f| f.1);
                if hand != Hand::Plain {
                    c.GenerateMips(of);
                }
                let full = coats.iter().map(|p| p.full * if p.role == Role::Comes { p.pass.0 } else { 1.0 }).fold(0.0, f32::max);
                (s[0][0], s[0][1]) = (w as f32, h as f32);
                // Rays fall where the whole screen is dark around the light; over a desktop they would be in the way.
                s[23] = [1.0, if hand == Hand::Rich { full } else { 0.0 }, 0.0, 0.0];
                self.tell(s)?;
                c.OMSetRenderTargets(Some(&[Some(whole.clone())]), None);
                c.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: w as f32, Height: h as f32, MaxDepth: 1.0, ..Default::default() }]));
                c.OMSetBlendState(None, None, u32::MAX);
                c.PSSetShaderResources(0, Some(&[Some(of.clone())]));
                c.PSSetSamplers(1, Some(&[self.clear()?]));
                c.PSSetShader(program, None);
                c.Draw(3, 0);
                c.PSSetShaderResources(0, Some(&[None]));
            }
            for x in said {
                // They wear what has come further.
                let coat = coats.iter().rev().find(|p| p.role != Role::Comes || p.pass.0 > 0.5).unwrap_or(&coats[0]);
                self.say(whole, (w, h), s, (coat.look, &coat.tones), x)?;
            }
            if let Some(m) = timed {
                m.end(c);
            }
            c.ClearState();
            Ok(())
        }
    }
}

pub struct Light {
    pub visual: SpriteVisual,
    kit: Rc<Kit>,
    swap: IDXGISwapChain2,
    view: RefCell<Option<ID3D11RenderTargetView>>,
    /// Windows says here that it is ready for the next picture.
    pub ready: HANDLE,
    /// How large its pictures are, and how large they are now. That stays as it is: to change it takes long enough to be seen. Windows
    /// stretches them over the screen.
    most: (u32, u32),
    size: Cell<(u32, u32)>,
    every: u32,
    /// As large as it is shown when it is painted finely, how long one picture may take then, and how fine somebody wants it.
    screen: (u32, u32),
    may: f32,
    detail: Cell<u32>,
    /// How large it is painted this time, and how it is finished.
    fine: Cell<Option<((u32, u32), Hand)>>,
    pulse: Cell<Pulse>,
    /// How many pictures may wait to be shown, and whether there is room for as many.
    queue: Cell<(u32, bool)>,
}
/// So many lines a picture has as it is shown, if the screen has as many.
const SHOWN: f32 = 1080.0;
impl Light {
    /// For a screen of this size that shows `hz` pictures a second. `want`: how many of ours, 0 for as many as it takes to
    /// look smooth.
    pub fn new(gfx: &Gfx, kit: &Rc<Kit>, at: (f32, f32), hz: u32, want: u32) -> Result<Light> {
        Light::with(gfx, kit, at, hz, want, chain(&kit.dev, scaled(at, SHOWN))?)
    }
    /// With pictures that are there already.
    pub fn with(gfx: &Gfx, kit: &Rc<Kit>, (w, h): (f32, f32), hz: u32, want: u32, swap: IDXGISwapChain2) -> Result<Light> {
        unsafe {
            let (is, size) = (swap.GetDesc1()?, scaled((w, h), SHOWN));
            let view = canvas(&kit.dev, &swap)?;
            let brush = gfx.compositor.CreateSurfaceBrushWithSurface(&gfx.compositor.cast::<ICompositorInterop>()?.CreateCompositionSurfaceForSwapChain(&swap)?)?;
            brush.SetStretch(CompositionStretch::Fill)?;
            brush.SetBitmapInterpolationMode(CompositionBitmapInterpolationMode::Linear)?;
            let visual = gfx.compositor.CreateSpriteVisual()?;
            visual.SetSize(Vector2 { X: w, Y: h })?;
            visual.SetBrush(&brush)?;
            // No screen shows more than that, and what has more dots has them closer together.
            let every = every(hz, want);
            Ok(Light {
                visual, kit: kit.clone(), ready: swap.GetFrameLatencyWaitableObject(), swap, view: RefCell::new(Some(view)), most: size, size: Cell::new((is.Width, is.Height)), every,
                screen: scaled((w, h), FINE[0] as f32), may: 700.0 * every as f32 / hz.max(30) as f32, detail: Cell::new(0), fine: Cell::new(None), pulse: Cell::new(Pulse::NEW), queue: Cell::new((1, true)),
            })
        }
    }
    /// Whether one more picture is kept ready, so that the moment one is asked for it says little about when it is shown.
    pub fn patient(&self) -> bool {
        self.queue.get().0 > 1
    }
    /// Whether a look can be drawn here at once.
    pub fn has(&self, look: usize) -> bool {
        self.kit.has(look)
    }
    /// Whether these words can be.
    pub fn speaks(&self, v: &crate::verse::Verse) -> bool {
        v.is_on(&self.kit.dev) && self.kit.speaks()
    }
    /// A picture with nothing on it.
    pub fn blank(&self) -> Result<()> {
        if self.view.borrow().is_none() {
            self.view.replace(Some(canvas(&self.kit.dev, &self.swap)?));
        }
        unsafe {
            self.kit.ctx.ClearRenderTargetView(self.view.borrow().as_ref().ok_or_else(Error::empty)?, &[0.0; 4]);
            self.swap.Present(self.every, DXGI_PRESENT(0)).ok()
        }
    }
    /// All of it, for what is drawn as large as it is shown.
    pub fn whole(&self) -> (f32, f32) {
        (self.most.0 as f32, self.most.1 as f32)
    }
    /// How many lines somebody wants, 0 for no more than it takes to look good.
    pub fn wish(&self, lines: u32) {
        self.detail.set(lines);
    }
    /// Makes it as large as these looks need, on the whole screen or along the edges. Returns how large that is.
    ///
    /// The pictures that Windows shows keep their size; only what is painted before they are finished gets larger and smaller, and each
    /// look remembers how fine it may be.
    pub fn fit(&self, looks: [usize; 2], full: bool) -> (f32, f32) {
        let detail = self.detail.get();
        let to = if detail > 0 { self.screen } else { self.most };
        let short = to.0.min(to.1) as f32;
        // Along the edges it must leave room for all that Windows draws itself, and nobody looks that closely.
        let (lines, hand) = match detail {
            0 if !full => (Some((high(looks[0]).max(high(looks[1])) * self.kit.ease().0) as u32), Hand::Plain),
            0 => (self.kit.grade(looks, full, SHOWN as u32, self.may * 0.86), Hand::Good),
            // More dots than there are on the screen, for the finest edges.
            d => (self.kit.grade(looks, full, if d <= SHOWN as u32 { 1512 } else { d }, self.may * if full { 1.0 } else { 0.5 }), Hand::Rich),
        };
        self.fine.set(lines.map(|l| (l as f32).min(if hand == Hand::Rich { f32::MAX } else { short }) / short).map(|k| (((to.0 as f32 * k).round() as u32, (to.1 as f32 * k).round() as u32), hand)));
        if to != self.size.get() {
            self.room(to);
        }
        let is = self.fine.get().map_or(self.size.get(), |f| f.0);
        (is.0 as f32, is.1 as f32)
    }
    /// Makes room for as many pictures as may wait, and as large as that.
    fn room(&self, to: (u32, u32)) {
        let (many, done) = self.queue.get();
        // Nobody may hold on to the old one.
        self.view.replace(None);
        unsafe {
            self.kit.ctx.ClearState();
            self.kit.ctx.Flush();
            if self.swap.ResizeBuffers(many + 1, to.0, to.1, DXGI_FORMAT_UNKNOWN, DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT).is_ok() {
                self.size.set(to);
            }
            if !done {
                let _ = self.swap.SetMaximumFrameLatency(many);
                self.queue.set((many, true));
            }
        }
    }
    pub fn draw(&self, s: &mut Sheet, coats: &[Coat]) -> Result<()> {
        self.play(s, coats, &[])
    }
    /// The same with words of the song in front of it.
    pub fn play(&self, s: &mut Sheet, coats: &[Coat], said: &[Said]) -> Result<()> {
        if !self.queue.get().1 {
            self.room(self.size.get());
        }
        if self.view.borrow().is_none() {
            self.view.replace(Some(canvas(&self.kit.dev, &self.swap)?));
        }
        let done = self.kit.play(self.view.borrow().as_ref().ok_or_else(Error::empty)?, self.size.get(), s, coats, said, self.fine.get());
        if done.is_err() && self.detail.get() > 0 {
            // There is no room for it. Then it goes on as usual, from the next picture.
            crate::fault::log(&format!("light: not that fine: {done:?}"));
            self.detail.set(0);
            self.kit.rest();
            return Ok(());
        }
        done?;
        let slower = if coats[0].look == STRIP || self.fine.get().is_some_and(|f| f.1 != Hand::Plain) { 0 } else { self.kit.ease().1 };
        let turns = (self.every + slower).min(4);
        let mut pulse = self.pulse.get();
        // `may` is seven tenths of the time there is.
        if pulse.beat(std::time::Instant::now(), self.may / 700.0 * turns as f32 / self.every as f32) && !self.patient() {
            self.queue.set((2, false));
            crate::fault::log("light: one more picture is kept ready");
            #[cfg(feature = "shots")]
            crate::music::beat::say("one more picture is kept ready");
        }
        self.pulse.set(pulse);
        unsafe { self.swap.Present(turns, DXGI_PRESENT(0)).ok() }
    }
}
impl Drop for Light {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.ready);
        }
    }
}
/// As large as a screen, but with no more lines than that.
fn scaled((w, h): (f32, f32), lines: f32) -> (u32, u32) {
    let k = (lines / h.min(w)).min(1.0);
    ((w * k) as u32, (h * k) as u32)
}
/// The pictures that Windows shows one after the other.
fn chain(dev: &ID3D11Device, size: (u32, u32)) -> Result<IDXGISwapChain2> {
    unsafe {
        let to: IDXGIFactory2 = dev.cast::<IDXGIDevice>()?.GetAdapter()?.GetParent()?;
        let swap: IDXGISwapChain2 = to.CreateSwapChainForComposition(dev, &DXGI_SWAP_CHAIN_DESC1 {
            Width: size.0, Height: size.1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT, BufferCount: 2,
            Scaling: DXGI_SCALING_STRETCH, SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD, AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED, Flags: DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT.0 as u32, ..Default::default()
        }, None)?.cast()?;
        swap.SetMaximumFrameLatency(1)?;
        Ok(swap)
    }
}
/// Whether the pictures come in time. Each is shown as soon as it is there, which is best for the beat, as long as Windows is quick
/// enough with its own part. Where a screen hangs on another card than this one, or has very many dots, it often is not. Then it gets
/// one more picture to keep ready.
#[derive(Clone, Copy)]
struct Pulse {
    last: Option<std::time::Instant>,
    missed: f32,
}
impl Pulse {
    const NEW: Pulse = Pulse { last: None, missed: -3.0 };
    /// `turn`: how long one picture is shown, in seconds. Returns whether too many were missed.
    fn beat(&mut self, now: std::time::Instant, turn: f32) -> bool {
        let gap = self.last.replace(now).map_or(1.0, |l| now.saturating_duration_since(l).as_secs_f32());
        self.missed = if gap > 0.15 {
            // It had paused, and the first ones are always uneven.
            Pulse::NEW.missed
        } else if gap > turn * 1.5 {
            self.missed + 1.0
        } else {
            (self.missed - 0.005).max(Pulse::NEW.missed)
        };
        self.missed > 4.0
    }
}
/// What is painted on, for the picture as large as it is now.
fn canvas(dev: &ID3D11Device, swap: &IDXGISwapChain2) -> Result<ID3D11RenderTargetView> {
    unsafe {
        let (picture, mut view): (ID3D11Texture2D, _) = (swap.GetBuffer(0)?, None);
        dev.CreateRenderTargetView(&picture, None, Some(&mut view))?;
        view.ok_or_else(Error::empty)
    }
}
/// How many pictures of the screen each of ours stays.
fn every(hz: u32, want: u32) -> u32 {
    let want = if want == 0 { 75 } else { want };
    ((hz as f32 / want as f32).round() as u32).clamp(1, 4)
}

/// Every look once on the whole screen, with how long the graphics chip took, for the report.
#[cfg(feature = "diag")]
pub fn probe(say: &dyn Fn(String)) -> Result<()> {
    let _queue = crate::host::queue()?;
    let gfx = Gfx::new()?;
    let mut kit = Kit::new(&gfx)?;
    // It has a clock of its own here.
    let meter = Rc::get_mut(&mut kit).and_then(|k| k.meter.take());
    let dev = &kit.dev;
    unsafe {
        let d = dev.cast::<IDXGIDevice>()?.GetAdapter()?.GetDesc()?;
        say(format!("painted by {} ({:04x}), level {:#x}, clock there {}", crate::sys::text(&d.Description), d.VendorId, dev.GetFeatureLevel().0, meter.is_some()));
        let size = (1280u32, 720u32);
        let (mut paint, mut view): (Option<ID3D11Texture2D>, _) = (None, None);
        dev.CreateTexture2D(&D3D11_TEXTURE2D_DESC { Width: size.0, Height: size.1, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_DEFAULT, BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32, CPUAccessFlags: 0, MiscFlags: 0 }, None, Some(&mut paint))?;
        dev.CreateRenderTargetView(paint.as_ref().ok_or_else(Error::empty)?, None, Some(&mut view))?;
        let (view, meter) = (view.ok_or_else(Error::empty)?, meter.ok_or_else(Error::empty)?);
        let mut all: Vec<(f32, String)> = vec![];
        for n in 0..=STRIP {
            let name = LOOKS.get(n).map_or("bar", |l| l.0);
            let mut dj = crate::dj::Dj::new(5);
            dj.step(&crate::ear::Heard { bands: [0.6; 5], bars: [0.5; 24], energy: 0.6, ..crate::ear::Heard::REST }, 0.3, 1.0);
            let mut sheet = dj.sheet((size.0 as f32, size.1 as f32), 1.0, 1.0);
            let t = Instant::now();
            let mut paint = || kit.draw(&view, size, &mut sheet, &[Coat { look: n, tones: crate::look::rainbow(), full: 1.0, role: Role::Stays, pass: (1.0, 0, 0.0), wild: 0.0, old: false }]);
            // The first one also makes the program.
            if let Err(e) = paint() {
                say(format!("{name} FAILED {e:?}"));
                continue;
            }
            let made = t.elapsed().as_secs_f32() * 1000.0;
            kit.ctx.Begin(&meter.steady);
            kit.ctx.End(&meter.from);
            for _ in 0..6 {
                paint()?;
            }
            kit.ctx.End(&meter.till);
            kit.ctx.End(&meter.steady);
            let (mut a, mut b, mut d) = (0u64, 0u64, D3D11_QUERY_DATA_TIMESTAMP_DISJOINT::default());
            let end = Instant::now();
            // S_FALSE counts as good too, so what comes back tells.
            while (d.Frequency == 0 || a == 0 || b == 0) && end.elapsed().as_secs() < 3 {
                let _ = kit.ctx.GetData(&meter.steady, Some(&mut d as *mut _ as _), size_of_val(&d) as u32, 0);
                let _ = kit.ctx.GetData(&meter.from, Some(&mut a as *mut _ as _), 8, 0);
                let _ = kit.ctx.GetData(&meter.till, Some(&mut b as *mut _ as _), 8, 0);
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            let ms = if d.Frequency == 0 { 0.0 } else { b.saturating_sub(a) as f32 / d.Frequency as f32 * 1000.0 / 6.0 };
            if dev.GetDeviceRemovedReason().is_err() {
                say(format!("{name} FAILED, the graphics chip gave up: {:?}", dev.GetDeviceRemovedReason()));
                return Ok(());
            }
            all.push((ms, format!("{name} {ms:.1} ({made:.0})")));
        }
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mean = all.iter().map(|a| a.0).sum::<f32>() / all.len().max(1) as f32;
        say(format!("{} of {} lights painted, {mean:.2} ms each on average at 1280 x 720", all.len(), STRIP + 1));
        say(format!("slowest, in ms, and how long to make: {}", all.iter().take(15).map(|a| a.1.as_str()).collect::<Vec<_>>().join(", ")));
    }
    Ok(())
}

/// How far the edges of each look are from what they should be, which is the mean of sixteen pictures that are each moved by a
/// part of a dot; how much of that smoothing them takes away; and what it costs. Also pictures of both.
#[cfg(feature = "shots")]
pub fn edges(to: &str) -> Result<()> {
    use crate::ear::Heard;
    let _queue = crate::host::queue()?;
    let gfx = Gfx::new()?;
    let mut kit = Kit::new(&gfx)?;
    // It has a clock of its own here.
    let meter = Rc::get_mut(&mut kit).and_then(|k| k.meter.take());
    let mut out = String::from("look;before;after;steps before;steps after;ms before;ms after\n");
    for (n, (name, at)) in LOOKS.iter().enumerate() {
        if !asked(name) {
            continue;
        }
        let size = ((high(n) * 16.0 / 9.0) as u32, high(n) as u32);
        unsafe {
            let make = |usage, bind, read| -> Result<ID3D11Texture2D> {
                let mut t = None;
                kit.dev.CreateTexture2D(&D3D11_TEXTURE2D_DESC { Width: size.0, Height: size.1, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: usage, BindFlags: bind, CPUAccessFlags: read, MiscFlags: 0 }, None, Some(&mut t))?;
                t.ok_or_else(Error::empty)
            };
            let (paint, read) = (make(D3D11_USAGE_DEFAULT, D3D11_BIND_RENDER_TARGET.0 as u32, 0)?, make(D3D11_USAGE_STAGING, 0, D3D11_CPU_ACCESS_READ.0 as u32)?);
            let mut view = None;
            kit.dev.CreateRenderTargetView(&paint, None, Some(&mut view))?;
            let view = view.ok_or_else(Error::empty)?;
            let mut dj = crate::dj::Dj::new(5);
            for i in 0..600 {
                let t = i as f32 / 75.0;
                dj.step(&Heard { bands: [0.55; 5], bars: std::array::from_fn(|k| 0.35 + 0.4 * (k as f32 * 1.3).sin().abs()), energy: at[0], warm: at[1], flow: at[2], every: 0.5, phase: (t / 0.5).fract(), sure: 0.9, ..Heard::REST }, 1.0 / 75.0, 1.0);
            }
            let sheet = dj.sheet((size.0 as f32, size.1 as f32), 1.0, 1.0);
            let tones = crate::look::rainbow();
            let shot = |shift: (f32, f32), smooth: bool| -> Result<(Vec<f32>, f32)> {
                let mut s = sheet;
                (s[22][0], s[22][1]) = shift;
                let coat = [Coat { look: n, tones, full: 1.0, role: Role::Stays, pass: (1.0, 0, 0.0), wild: 0.0, old: false }];
                kit.paint(&view, size, &mut s, &coat, smooth, &[], None)?;
                let ms = match meter.as_ref().filter(|_| shift == (0.0, 0.0)) {
                    Some(m) => {
                        const OFTEN: usize = 24;
                        kit.ctx.Begin(&m.steady);
                        kit.ctx.End(&m.from);
                        for _ in 0..OFTEN {
                            kit.paint(&view, size, &mut s, &coat, smooth, &[], None)?;
                        }
                        kit.ctx.End(&m.till);
                        kit.ctx.End(&m.steady);
                        let (mut a, mut b, mut d) = (0u64, 0u64, D3D11_QUERY_DATA_TIMESTAMP_DISJOINT::default());
                        let since = Instant::now();
                        while (d.Frequency == 0 || a == 0 || b == 0) && since.elapsed().as_secs() < 3 {
                            let _ = kit.ctx.GetData(&m.steady, Some(&mut d as *mut _ as _), size_of_val(&d) as u32, 0);
                            let _ = kit.ctx.GetData(&m.from, Some(&mut a as *mut _ as _), 8, 0);
                            let _ = kit.ctx.GetData(&m.till, Some(&mut b as *mut _ as _), 8, 0);
                        }
                        b.saturating_sub(a) as f32 / d.Frequency.max(1) as f32 * 1000.0 / OFTEN as f32
                    }
                    None => 0.0,
                };
                kit.ctx.CopyResource(&read, &paint);
                let mut m = D3D11_MAPPED_SUBRESOURCE::default();
                kit.ctx.Map(&read, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
                let all = (0..size.1 as usize).flat_map(|y| std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), size.0 as usize * 4)).map(|v| *v as f32).collect();
                kit.ctx.Unmap(&read, 0);
                Ok((all, ms))
            };
            let mut truth = vec![0f32; (size.0 * size.1 * 4) as usize];
            for i in 0..16 {
                let by = ((i % 4) as f32 / 4.0 - 0.375, (i / 4) as f32 / 4.0 - 0.375);
                truth.iter_mut().zip(shot(by, false)?.0).for_each(|(t, v)| *t += v / 16.0);
            }
            let (before, a) = shot((0.0, 0.0), false)?;
            let (after, b) = shot((0.0, 0.0), true)?;
            let off = |v: &[f32]| {
                let each: Vec<f32> = v.as_chunks::<4>().0.iter().zip(truth.as_chunks::<4>().0).map(|(p, t)| 0.11 * (p[0] - t[0]).abs() + 0.59 * (p[1] - t[1]).abs() + 0.3 * (p[2] - t[2]).abs()).collect();
                (each.iter().sum::<f32>() / each.len() as f32, each.iter().filter(|d| **d > 20.0).count() as f32 * 100.0 / each.len() as f32)
            };
            let ((x, p), (y, q)) = (off(&before), off(&after));
            out += &format!("{name};{x:.2};{y:.2};{p:.2};{q:.2};{a:.2};{b:.2}\n");
            for (what, v) in [("a", &before), ("b", &after), ("t", &truth)].into_iter().filter(|_| std::env::var_os("TYTO_ONLY").is_some()) {
                let _ = std::fs::write(format!("{to}\\{name}-{what}-{}x{}.raw", size.0, size.1), v.iter().map(|v| *v as u8).collect::<Vec<u8>>());
            }
        }
    }
    let _ = std::fs::write(format!("{to}\\edges.csv"), out);
    Ok(())
}

/// How long a picture is late while programs are made ready beside it, uneven ones as it once was and even ones as it is, and
/// what it costs when the picture changes its size. Only tells something as long as the driver does not know the programs yet.
#[cfg(feature = "shots")]
pub fn making(to: &str) -> Result<()> {
    let _queue = crate::host::queue()?;
    let gfx = Gfx::new()?;
    let kit = Kit::new(&gfx)?;
    let light = Light::new(&gfx, &kit, (1920.0, 1080.0), 60, 0)?;
    let mut out = String::new();
    let mut dj = crate::dj::Dj::new(5);
    dj.step(&crate::ear::Heard { bands: [0.6; 5], bars: [0.5; 24], energy: 0.6, ..crate::ear::Heard::REST }, 0.3, 1.0);
    let paint = |look: usize| -> Result<f32> {
        let t = Instant::now();
        let mut sheet = dj.sheet(light.fit([look, look], true), 1.0, 1.0);
        light.draw(&mut sheet, &[Coat { look, tones: crate::look::rainbow(), full: 1.0, role: Role::Stays, pass: (1.0, 0, 0.0), wild: 0.0, old: false }])?;
        Ok(t.elapsed().as_secs_f32() * 1000.0)
    };
    for _ in 0..60 {
        paint(4)?;
        std::thread::sleep(std::time::Duration::from_millis(12));
    }
    for aside in [false, true] {
        let mut late = vec![];
        let start = Instant::now();
        let mine = || (0..LOOKS.len()).filter(move |n| n % 2 == aside as usize);
        while mine().any(|n| !kit.has(n)) && start.elapsed().as_secs() < 25 {
            let t = Instant::now();
            if aside {
                kit.warm(mine());
            } else if let Some(n) = mine().find(|n| !kit.has(*n)) {
                kit.look(n)?;
            }
            paint(4)?;
            late.push(t.elapsed().as_secs_f32() * 1000.0);
            std::thread::sleep(std::time::Duration::from_millis(12));
        }
        let all = start.elapsed().as_secs_f32();
        // And the first picture of each.
        let first: Vec<f32> = mine().map(&paint).collect::<Result<_>>()?;
        for (what, mut v) in [("beside", late), ("first picture", first)] {
            v.sort_by(f32::total_cmp);
            let n = v.len();
            out += &format!("{} {what}: {n} pictures in {all:.1} s, middle {:.1} ms, 95 of 100 {:.1}, worst {:.1}\n", if aside { "aside" } else { "at once" }, v[n / 2], v[n * 95 / 100], v[n - 1]);
        }
    }
    let mut sizes = vec![];
    for i in 0..40 {
        sizes.push(paint([4, 0, HIS, 1][i % 4])?);
        std::thread::sleep(std::time::Duration::from_millis(12));
    }
    out += &format!("changing its size: {}\n", sizes.iter().map(|s| format!("{s:.1}")).collect::<Vec<_>>().join(" "));
    let _ = std::fs::write(format!("{to}\\making.txt"), out);
    Ok(())
}
/// How fast each look moves and how much it does with a beat, for setting `temper` in `dj.rs`: written down as name, how many heights
/// of the screen it moves in a second when it is calm and when it is not, how much of the picture a beat changes, in percent,
/// how much a loud moment does, and how long its program takes to make.
#[cfg(feature = "shots")]
pub fn feel(to: &str) -> Result<()> {
    use crate::ear::Heard;
    let _queue = crate::host::queue()?;
    let gfx = Gfx::new()?;
    let kit = Kit::new(&gfx)?;
    let size = (384u32, 216u32);
    let mut out = String::new();
    unsafe {
        let make = |usage, bind, read| -> Result<ID3D11Texture2D> {
            let mut t = None;
            let d = D3D11_TEXTURE2D_DESC { Width: size.0, Height: size.1, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: usage, BindFlags: bind, CPUAccessFlags: read, MiscFlags: 0 };
            kit.dev.CreateTexture2D(&d, None, Some(&mut t))?;
            t.ok_or_else(Error::empty)
        };
        let (paint, read) = (make(D3D11_USAGE_DEFAULT, D3D11_BIND_RENDER_TARGET.0 as u32, 0)?, make(D3D11_USAGE_STAGING, 0, D3D11_CPU_ACCESS_READ.0 as u32)?);
        let mut view = None;
        kit.dev.CreateRenderTargetView(&paint, None, Some(&mut view))?;
        let view = view.ok_or_else(Error::empty)?;
        for (n, (name, at)) in LOOKS.iter().enumerate() {
            for full in [0.0, 1.0].into_iter().filter(|f| !crate::dj::room(n) || *f > 0.0) {
                let tones = if n >= HIS { crate::egg::parts(smooth_shapes::color::rgb(0xe07b2a)) } else { crate::look::relatives(smooth_shapes::color::rgb(0xe07b2a)).map(|c| crate::look::dress(c, at[0])) };
                let shot = |sheet: &Sheet| -> Result<Vec<f32>> {
                    let mut s = *sheet;
                    kit.draw(&view, size, &mut s, &[Coat { look: n, tones, full, role: Role::Stays, pass: (1.0, 0, 0.0), wild: 0.0, old: false }])?;
                    kit.ctx.CopyResource(&read, &paint);
                    let mut m = D3D11_MAPPED_SUBRESOURCE::default();
                    kit.ctx.Map(&read, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
                    let all = (0..size.1 as usize).flat_map(|y| std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), size.0 as usize * 4).as_chunks::<4>().0).map(|p| 0.11 * p[0] as f32 + 0.59 * p[1] as f32 + 0.3 * p[2] as f32).collect();
                    kit.ctx.Unmap(&read, 0);
                    Ok(all)
                };
                let run = |energy: f32, loud: f32| {
                    let mut dj = crate::dj::Dj::new(5);
                    (dj.from, dj.to) = (n, n);
                    let mut rate = 0.0;
                    for i in 0..600 {
                        let (t, was) = (i as f32 / 75.0, dj.run);
                        dj.step(&Heard { bands: [loud; 5], bars: std::array::from_fn(|k| loud * (0.6 + 0.4 * (k as f32 * 1.7).sin())), energy, warm: at[1], flow: at[2], every: 0.5, phase: (t / 0.5).fract(), sure: 0.9, ..Heard::REST }, 1.0 / 75.0, full);
                        (dj.from, dj.to, dj.mix) = (n, n, 1.0);
                        rate = (dj.run - was) as f32 * 75.0;
                    }
                    (dj.sheet((size.0 as f32, size.1 as f32), full, 1.0), rate)
                };
                let first = run(0.5, 0.5).0;
                let t = Instant::now();
                kit.look(n)?;
                let made = t.elapsed().as_secs_f32() * 1000.0;
                shot(&first)?;
                let drawn = t.elapsed().as_secs_f32() * 1000.0 - made;
                let speed = |energy: f32, loud: f32| -> Result<f32> {
                    let (mut s, rate) = run(energy, loud);
                    let mut all = vec![];
                    for _ in 0..5 {
                        const STEP: f32 = 0.02;
                        s[1][0] += 1.7;
                        let a = shot(&s)?;
                        s[1][0] += rate * STEP;
                        let b = shot(&s)?;
                        let (w, mut moves, mut steep) = (size.0 as usize, 0.0, 0.001);
                        for i in w..a.len() - w - 1 {
                            let g = (a[i + 1] - a[i - 1]).hypot(a[i + w] - a[i - w]) * 0.5;
                            // Where there is no edge nothing can be seen to move.
                            if g > 3.0 {
                                moves += (b[i] - a[i]).abs();
                                steep += g;
                            }
                        }
                        all.push(moves / steep / STEP / size.1 as f32);
                    }
                    all.sort_by(f32::total_cmp);
                    Ok(all[2])
                };
                let differ = |a: &Sheet, b: &Sheet| -> Result<f32> {
                    let (a, b) = (shot(a)?, shot(b)?);
                    // Of what is lit at all.
                    let lit = a.iter().zip(&b).filter(|(a, b)| a.max(**b) > 10.0).count().max(1);
                    Ok(a.iter().zip(&b).map(|(a, b)| (a - b).abs()).sum::<f32>() / lit as f32 / 2.55)
                };
                let calm = run(at[0] * 0.85, 0.35).0;
                let mut hits = calm;
                (hits[3][0], hits[21][2]) = (0.75, 0.75);
                hits[4][0] = (hits[4][0] + 0.45).min(1.0);
                let loud = run(at[0] * 0.85, 0.85).0;
                let mut loud = loud;
                loud[1] = calm[1];
                out += &format!("{name};{};{:.3};{:.3};{:.1};{:.1};{made:.0}+{drawn:.0}\n", if full > 0.0 { "full" } else { "desk" }, speed((at[0] - 0.25).max(0.02) * 0.85, 0.3)?, speed((at[0] + 0.2).min(1.0) * 0.85 + 0.05, 0.8)?, differ(&calm, &hits)?, differ(&calm, &loud)?);
            }
        }
    }
    let _ = std::fs::write(format!("{to}\\feel.txt"), out);
    Ok(())
}

/// The graphics card beside the chip inside the processor. Asleep it takes its time, so this is for a thread of its own.
pub fn card() -> Result<ID3D11Device> {
    unsafe {
        let f: IDXGIFactory1 = CreateDXGIFactory1()?;
        let all = (0..).map_while(|i| f.EnumAdapters1(i).ok()).filter_map(|a| a.GetDesc1().ok().map(|d| (a, d))).filter(|(_, d)| d.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 == 0);
        let (a, _) = all.max_by_key(|(_, d)| d.DedicatedVideoMemory).filter(|(_, d)| d.DedicatedVideoMemory > 1 << 30).ok_or_else(Error::empty)?;
        let mut dev = None;
        D3D11CreateDevice(&a.cast::<IDXGIAdapter>()?, D3D_DRIVER_TYPE_UNKNOWN, Default::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_PREVENT_INTERNAL_THREADING_OPTIMIZATIONS, None, D3D11_SDK_VERSION, Some(&mut dev), None, None)?;
        dev.ok_or_else(Error::empty)
    }
}

/// All that takes long on the graphics card, done before it is needed and away from what moves: for one screen of this size.
pub struct Lent {
    pub dev: ID3D11Device,
    pub swap: IDXGISwapChain2,
    pub verse: Option<crate::verse::Verse>,
}
/// Only one thread at a time uses it.
unsafe impl Send for Lent {}
pub fn lend(size: (f32, f32)) -> Result<Lent> {
    use std::io::Read;
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    // A card that sleeps takes more than a second to wake, and whoever wakes it stands still meanwhile, with all threads. So somebody
    // else does, and keeps it awake until it is in use here.
    let helper = Command::new(crate::sys::exe()).arg("--card").stdin(Stdio::piped()).stdout(Stdio::piped()).creation_flags(windows::Win32::System::Threading::CREATE_NO_WINDOW.0).spawn();
    let mut helper = helper.ok();
    if let Some(o) = helper.as_mut().and_then(|h| h.stdout.as_mut()) {
        let _ = o.read(&mut [0]);
    }
    let all = card().and_then(|dev| Ok(Lent { swap: chain(&dev, scaled(size, FINE[0] as f32))?, verse: crate::verse::Verse::apart(&dev).ok(), dev }));
    if let Some(mut h) = helper {
        // It goes when nobody talks to it any more.
        h.stdin.take();
        let _ = h.wait();
    }
    all
}
/// Wakes the graphics card and keeps it awake for as long as whoever asked wants it.
pub fn keep_awake() {
    use std::io::{Read, Write};
    let there = card();
    let _ = std::io::stdout().write_all(&[there.is_ok() as u8]);
    let _ = std::io::stdout().flush();
    let _ = std::io::stdin().read(&mut [0]);
}

/// Whether anything moves in steps: each look for two seconds, picture after picture, once without a beat and once with one. Says how
/// much changes from one to the next, and how often that is suddenly far more than before and after although nothing was hit.
#[cfg(feature = "shots")]
pub fn steps(to: &str) -> Result<()> {
    use crate::ear::Heard;
    let _queue = crate::host::queue()?;
    let mut kit = Kit::on(card()?, true)?;
    if let Some(k) = Rc::get_mut(&mut kit) {
        k.meter = None;
    }
    const SIZE: (u32, u32) = (384, 216);
    const MANY: usize = 150;
    let accent = smooth_shapes::color::rgb(0xe07b2a);
    unsafe {
        let make = |usage, bind, read| -> Result<ID3D11Texture2D> {
            let mut t = None;
            let d = D3D11_TEXTURE2D_DESC { Width: SIZE.0, Height: SIZE.1, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: usage, BindFlags: bind, CPUAccessFlags: read, MiscFlags: 0 };
            kit.dev.CreateTexture2D(&d, None, Some(&mut t))?;
            t.ok_or_else(Error::empty)
        };
        let paint = make(D3D11_USAGE_DEFAULT, D3D11_BIND_RENDER_TARGET.0 as u32, 0)?;
        // A few on their way at a time, so that nobody waits for each.
        let read: Vec<ID3D11Texture2D> = (0..MANY).map(|_| make(D3D11_USAGE_STAGING, 0, D3D11_CPU_ACCESS_READ.0 as u32)).collect::<Result<_>>()?;
        let mut view = None;
        kit.dev.CreateRenderTargetView(&paint, None, Some(&mut view))?;
        let view = view.ok_or_else(Error::empty)?;
        let mut say = String::new();
        for (n, (name, at)) in LOOKS.iter().enumerate().filter(|(_, l)| asked(l.0)) {
            say += name;
            for beats in [false, true] {
                let mut dj = crate::dj::Dj::new(5);
                dj.stay(n);
                let hear = |i: usize| {
                    let (t, on) = (i as f32 / 75.0, (i as f32 / 37.5).fract());
                    let hard = if beats { 0.45 * (1.0 - on) } else { 0.0 };
                    let loud = |k: usize| (0.40 + 0.25 * (t * (0.5 + 0.11 * k as f32) + k as f32 * 1.7).sin() + hard * (1.0 - k as f32 / 30.0)).clamp(0.0, 1.0);
                    Heard { bands: std::array::from_fn(loud), bars: std::array::from_fn(loud), beats: if beats { (i as f32 / 37.5) as u32 } else { 0 }, kick: 0.8, energy: at[0], warm: at[1], flow: at[2], every: 0.5, phase: if beats { on } else { 0.0 }, sure: if beats { 0.9 } else { 0.0 }, ..Heard::REST }
                };
                let tones = if n >= HIS { crate::egg::parts(accent) } else { crate::look::relatives(accent).map(|c| crate::look::dress(c, at[0])) };
                for i in 0..600 {
                    dj.step(&hear(i), 1.0 / 75.0, 1.0);
                }
                for (i, to) in read.iter().enumerate() {
                    dj.step(&hear(600 + i), 1.0 / 75.0, 1.0);
                    let mut sheet = dj.sheet((SIZE.0 as f32, SIZE.1 as f32), 1.0, 1.0);
                    kit.play(&view, SIZE, &mut sheet, &[Coat { look: n, tones, full: 1.0, role: Role::Stays, pass: (1.0, 0, 0.0), wild: 0.0, old: false }], &[], None)?;
                    kit.ctx.CopyResource(to, &paint);
                }
                let mut before: Vec<u8> = vec![];
                let mut by: Vec<f32> = vec![];
                let mut kept: Vec<Vec<u8>> = vec![];
                let mut light: Vec<f32> = vec![];
                let keep = std::env::var("TYTO_WHEN").ok().filter(|d| std::path::Path::new(d).is_dir());
                for t in &read {
                    let mut m = D3D11_MAPPED_SUBRESOURCE::default();
                    kit.ctx.Map(t, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
                    let mut now = Vec::with_capacity((SIZE.0 * SIZE.1 * 4) as usize);
                    for y in 0..SIZE.1 as usize {
                        now.extend_from_slice(std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), SIZE.0 as usize * 4));
                    }
                    kit.ctx.Unmap(t, 0);
                    if !before.is_empty() {
                        let all: u64 = before.iter().zip(&now).map(|(a, b)| a.abs_diff(*b) as u64).sum();
                        by.push(all as f32 / before.len() as f32);
                    }
                    light.push(now.chunks_exact(4).map(|p| 0.11 * p[0] as f32 + 0.59 * p[1] as f32 + 0.30 * p[2] as f32).sum::<f32>() / (SIZE.0 * SIZE.1) as f32);
                    if keep.is_some() {
                        kept.push(now.clone());
                    }
                    before = now;
                }
                let mut sorted = by.clone();
                sorted.sort_by(f32::total_cmp);
                let middle = sorted[sorted.len() / 2];
                // What stands out from those around it, and not because of a beat.
                let (mut jumps, mut worst, mut when) = (0, 0.0f32, 0);
                for i in 3..by.len() - 3 {
                    let since = if beats { (601 + i) as f32 % 37.5 } else { 20.0 };
                    let mut near: Vec<f32> = (i - 3..=i + 3).filter(|j| *j != i).map(|j| by[j]).collect();
                    near.sort_by(f32::total_cmp);
                    let more = by[i] - near[4] * 1.5;
                    if since > 2.0 && since < 36.5 && more > 0.35 {
                        jumps += 1;
                        if more > worst {
                            (worst, when) = (more, i);
                        }
                    }
                }
                let still = by.iter().filter(|d| **d < middle * 0.25).count();
                say += &format!("\t{middle:.2}\t{jumps}\t{worst:.2}\t{still}");
                // How much brighter all of it gets within two pictures, of a hundred.
                let flash = light.windows(3).map(|w| w[2] - w[0]).fold(0.0, f32::max) / 2.55;
                say += &format!("\t{flash:.1}");
                if std::env::var_os("TYTO_WHEN").is_some() {
                    say += &format!(" at {when}: {:.1?}", &by[when.saturating_sub(4)..(when + 5).min(by.len())]);
                    if let Some(d) = keep.filter(|_| when > 0) {
                        for (k, p) in kept.iter().enumerate().skip(when).take(4) {
                            let _ = std::fs::write(format!("{d}\\{name}-{}-{}.raw", beats as u8, k - when), p);
                        }
                    }
                }
            }
            say += "\n";
        }
        let _ = std::fs::write(to, say);
    }
    Ok(())
}

/// Every look on the desktop and on the whole screen, drawn into files over a dark ground, for looking at: `where`\name.raw,
/// 32 bits a dot, BGRA.
#[cfg(feature = "shots")]
pub fn pictures(to: &str) -> Result<()> {
    use crate::ear::Heard;
    let _queue = crate::host::queue()?;
    let gfx = Gfx::new()?;
    let mut kit = if std::env::var_os("TYTO_CARD").is_some() { Kit::on(card()?, true)? } else { Kit::new(&gfx)? };
    if let Some(k) = Rc::get_mut(&mut kit) {
        k.meter = None;
    }
    let size = std::env::var("TYTO_SIZE").ok().and_then(|t| t.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)))).unwrap_or((1280u32, 720u32));
    let only_times = std::env::var_os("TYTO_TIMES").is_some();
    let accent = std::env::var("TYTO_ACCENT").ok().and_then(|c| Color::parse(&c)).unwrap_or(smooth_shapes::color::rgb(0xe07b2a));
    unsafe {
        let make = |usage, bind, read| -> Result<ID3D11Texture2D> {
            let mut t = None;
            let d = D3D11_TEXTURE2D_DESC { Width: size.0, Height: size.1, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: usage, BindFlags: bind, CPUAccessFlags: read, MiscFlags: 0 };
            kit.dev.CreateTexture2D(&d, None, Some(&mut t))?;
            t.ok_or_else(Error::empty)
        };
        let (paint, read) = (make(D3D11_USAGE_DEFAULT, D3D11_BIND_RENDER_TARGET.0 as u32, 0)?, make(D3D11_USAGE_STAGING, 0, D3D11_CPU_ACCESS_READ.0 as u32)?);
        let mut view = None;
        kit.dev.CreateRenderTargetView(&paint, None, Some(&mut view))?;
        let view = view.ok_or_else(Error::empty)?;
        // How long the graphics chip needs for one picture of each, in millionths of a second.
        let clock = |kind| -> Result<ID3D11Query> {
            let mut q = None;
            kit.dev.CreateQuery(&D3D11_QUERY_DESC { Query: kind, MiscFlags: 0 }, Some(&mut q))?;
            q.ok_or_else(Error::empty)
        };
        let (steady, from, till) = (clock(D3D11_QUERY_TIMESTAMP_DISJOINT)?, clock(D3D11_QUERY_TIMESTAMP)?, clock(D3D11_QUERY_TIMESTAMP)?);
        let mut speed = String::new();
        for (n, (name, at)) in LOOKS.iter().enumerate() {
            for full in [0.0, 1.0].into_iter().filter(|_| asked(name)) {
                let mut dj = crate::dj::Dj::new(5);
                // As before a great moment, right after one, or as loud as is wished.
                let num = |k: &str, or: f32| std::env::var(k).ok().and_then(|t| t.parse().ok()).unwrap_or(or);
                let (tension, fell, much) = (num("TYTO_TENSE", 0.0), num("TYTO_FELL", -1.0), num("TYTO_LOUD", 1.0));
                for i in 0..900 {
                    let t = i as f32 / 75.0;
                    let on = (t / 0.5).fract();
                    let loud = |k: usize, of: f32| (0.35 + 0.3 * (t * (1.3 + 0.37 * k as f32) + k as f32 * 1.7).sin() + 0.45 * (1.0 - on) * (1.0 - k as f32 / of)).clamp(0.0, 1.0) * much;
                    dj.step(&Heard { bands: std::array::from_fn(|k| loud(k, 5.0)), bars: std::array::from_fn(|k| loud(k, 24.0)), beats: (t / 0.5) as u32, kick: 0.8, tension, drops: (fell >= 0.0 && t > 12.0 - fell) as u32, energy: at[0], warm: at[1], flow: at[2], every: 0.5, phase: on, sure: 0.9, ..Heard::REST }, 1.0 / 75.0, full);
                }
                let worn = std::env::var("TYTO_TONES").unwrap_or_default();
                let mut some = [0xd8336a, 0x2a70d0, 0xf0b030, 0x30b090, 0x7040c0].map(smooth_shapes::color::rgb);
                for (to, c) in some.iter_mut().zip(std::env::var("TYTO_SOME").unwrap_or_default().split(',').filter_map(|c| u32::from_str_radix(c, 16).ok())) {
                    *to = smooth_shapes::color::rgb(c);
                }
                let tones = if n >= HIS { crate::egg::Dress { accent, full, cover: (if worn == "album" { crate::egg::cover(some[0], &some) } else { crate::egg::parts(accent) }, (worn == "album") as u8 as f32), around: (smooth_shapes::color::rgb(0x30a0f0), (worn == "rgb") as u8 as f32) }.tones(n) } else { if full > 0.0 && worn == "album" { some } else if full > 0.0 { crate::look::rainbow() } else { crate::look::relatives(accent) }.map(|c| crate::look::dress(c, at[0])) };
                // As fine as somebody wants it, and finished in the size that is asked for.
                let fine: Option<((u32, u32), Hand)> = std::env::var("TYTO_FINE").ok().and_then(|t| t.parse().ok()).map(|l: u32| ((size.0 * l / size.1, l), if std::env::var_os("TYTO_GOOD").is_some() { Hand::Good } else { Hand::Rich }));
                let as_large = fine.map_or(size, |f| f.0);
                let mut sheet = dj.sheet((as_large.0 as f32, as_large.1 as f32), full, 1.0);
                // With words of a song in front, one line after the other.
                let lines = std::env::var("TYTO_SAY").map(|t| crate::words::cut(crate::words::parse(&t.replace('|', "\n")))).unwrap_or_default();
                let mut said = vec![];
                if !lines.is_empty() && full > 0.0 {
                    let (i, mut v) = (n % lines.len(), crate::verse::Verse::new(&gfx)?);
                    let late: f32 = std::env::var("TYTO_LATE").ok().and_then(|t| t.parse().ok()).unwrap_or(0.8);
                    said = v.show(&lines, lines[i].at + lines[i].long * late, |k| crate::words::written(n, k, at[0]), at[0], 1.0)?;
                    std::mem::forget(v);
                }
                kit.ctx.Begin(&steady);
                for i in 0..80 {
                    if i == 20 {
                        kit.ctx.End(&from);
                    }
                    kit.play(&view, size, &mut sheet, &[Coat { look: n, tones, full, role: Role::Stays, pass: (1.0, 0, 0.0), wild: (worn == "rgb" && full > 0.0) as u8 as f32, old: false }], &said, fine)?;
                    (sheet[0][0], sheet[0][1]) = (as_large.0 as f32, as_large.1 as f32);
                }
                kit.ctx.End(&till);
                kit.ctx.End(&steady);
                let (mut a, mut b, mut d) = (0u64, 0u64, D3D11_QUERY_DATA_TIMESTAMP_DISJOINT::default());
                let get = |q: &ID3D11Query, to: *mut std::ffi::c_void, n: usize| while kit.ctx.GetData(q, Some(to), n as u32, 0).is_ok() && *(to as *const u64) == 0 {
                    std::thread::yield_now();
                };
                get(&steady, &mut d as *mut _ as _, size_of_val(&d));
                get(&from, &mut a as *mut _ as _, 8);
                get(&till, &mut b as *mut _ as _, 8);
                speed += &format!("{name}-{} {:.0}\n", if full > 0.0 { "full" } else { "desk" }, (b - a) as f64 / d.Frequency as f64 * 1e6 / 60.0);
                if only_times {
                    continue;
                }
                kit.ctx.CopyResource(&read, &paint);
                let mut m = D3D11_MAPPED_SUBRESOURCE::default();
                kit.ctx.Map(&read, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
                let mut out = Vec::with_capacity((size.0 * size.1 * 4) as usize);
                for y in 0..size.1 as usize {
                    let row = std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), size.0 as usize * 4);
                    let ground = 26.0 + 22.0 * (1.0 - y as f32 / size.1 as f32);
                    for p in row.as_chunks::<4>().0 {
                        let k = 1.0 - p[3] as f32 / 255.0;
                        out.extend([(p[0] as f32 + ground * 1.25 * k).min(255.0) as u8, (p[1] as f32 + ground * k).min(255.0) as u8, (p[2] as f32 + ground * k).min(255.0) as u8, 255]);
                    }
                }
                kit.ctx.Unmap(&read, 0);
                let _ = std::fs::write(format!("{to}\\{n:02}-{name}-{}.raw", if full > 0.0 { "full" } else { "desk" }), out);
            }
        }
        if std::env::var("TYTO_ONLY").is_ok_and(|o| !o.contains("ways")) {
            let _ = std::fs::write(format!("{to}\\speed.txt"), speed);
            return Ok(());
        }
        // Every way from one to the next, a third and two thirds on.
        for way in 0..crate::dj::WAYS {
            for (step, come) in [0.35f32, 0.7].into_iter().enumerate() {
                for full in [0.0, 1.0] {
                    let mut dj = crate::dj::Dj::new(5);
                    dj.step(&Heard { bands: [0.6; 5], bars: std::array::from_fn(|k| 0.3 + 0.5 * (k as f32 * 1.3).sin().abs()), energy: 0.6, ..Heard::REST }, 0.2, full);
                    let mut sheet = dj.sheet((size.0 as f32, size.1 as f32), full, 1.0);
                    let coat = |name: &str, role| {
                        let look = LOOKS.iter().position(|l| l.0 == name).unwrap();
                        let tones = if look >= HIS { crate::egg::parts(accent) } else { crate::look::relatives(accent) };
                        Coat { look, tones, full, role, pass: (come, way, 0.3), wild: 0.0, old: false }
                    };
                    kit.draw(&view, size, &mut sheet, &[coat("rays", Role::Goes), coat("aurora", Role::Comes)])?;
                    kit.ctx.CopyResource(&read, &paint);
                    let mut m = D3D11_MAPPED_SUBRESOURCE::default();
                    kit.ctx.Map(&read, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
                    let out: Vec<u8> = (0..size.1 as usize).flat_map(|y| std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), size.0 as usize * 4)).copied().collect();
                    kit.ctx.Unmap(&read, 0);
                    let _ = std::fs::write(format!("{to}\\way{way:02}-{step}-{}.raw", if full > 0.0 { "full" } else { "desk" }), out);
                }
            }
        }
        // The bar, soft and loud, twice as large; and a look half way out of it.
        for (name, loud, n) in [("strip-0", 0.25, 1), ("strip-1", 0.8, 9), ("strip-2", 0.6, 51), ("strip-3", 0.6, 60), ("strip-4", 0.7, 30), ("strip-5", 0.5, 57), ("strip-6", 0.7, mixes::FIRST + 5), ("strip-7", 0.6, mixes::FIRST + 410), ("strip-8", 0.3, 0), ("strip-9", 0.8, 0), ("open-0", 0.35, 67), ("open-1", 0.7, 67), ("open-2", 0.35, 1), ("open-3", 0.7, 1)] {
            let mut dj = crate::dj::Dj::new(5);
            dj.step(&Heard { bands: [loud; 5], bars: std::array::from_fn(|k| loud * (0.5 + 0.5 * (k as f32 * 1.7).sin().abs()) * (1.0 - k as f32 / 40.0)), energy: loud, kick: 0.8, ..Heard::REST }, 0.3, 0.0);
            let bar = name.starts_with("strip");
            let part = if bar { (640, 88) } else { size };
            let mut sheet = dj.sheet((part.0 as f32, part.1 as f32), 0.0, 1.0);
            if bar {
                sheet = small(dj.sheet((1920.0, 1080.0), 0.0, 1.0), (640.0, 88.0));
            } else {
                sheet[5][1] = 1.0 - loud;
            }
            let tones = if n >= HIS { crate::egg::parts(accent) } else { crate::look::relatives(accent).map(|c| crate::look::dress(c, loud)) };
            kit.ctx.ClearRenderTargetView(&view, &[0.0; 4]);
            let coat = |look, role| Coat { look, tones, full: 0.0, role, pass: (1.0, 0, 0.0), wild: 0.0, old: false };
            if bar {
                let all = [coat(STRIP, Role::Stays), coat(n, Role::Comes)];
                kit.draw(&view, part, &mut sheet, if matches!(name, "strip-8" | "strip-9") { &all[..1] } else { &all })?;
            } else {
                kit.draw(&view, part, &mut sheet, &[coat(n, Role::Stays)])?;
            }
            kit.ctx.CopyResource(&read, &paint);
            let mut m = D3D11_MAPPED_SUBRESOURCE::default();
            kit.ctx.Map(&read, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
            let mut out = Vec::with_capacity((size.0 * size.1 * 4) as usize);
            for y in 0..size.1 as usize {
                // The bar is seen over a dark window and, further down, over a white one.
                let from = if bar { y % 120 } else { y };
                let ground = if bar && y / 120 % 2 == 1 { 245.0 } else { 32.0 };
                let row = std::slice::from_raw_parts((m.pData as *const u8).add(from * m.RowPitch as usize), size.0 as usize * 4);
                for p in row.as_chunks::<4>().0 {
                    let k = 1.0 - p[3] as f32 / 255.0;
                    out.extend([0, 1, 2].map(|i| (p[i] as f32 + ground * k).min(255.0) as u8).into_iter().chain([255]));
                }
            }
            kit.ctx.Unmap(&read, 0);
            let _ = std::fs::write(format!("{to}\\{name}-full.raw"), out);
        }
        // What the bar shows of each before it comes, against the same corner of the light itself: how bright, and how alike.
        let mut hints = String::from("look;bright;corner;alike;above;below\n");
        for n in (0..LOOKS.len()).filter(|n| !crate::dj::room(*n)) {
            let mut dj = crate::dj::Dj::new(5);
            for i in 0..90 {
                let t = i as f32 / 30.0;
                dj.step(&Heard { bands: [0.6; 5], bars: std::array::from_fn(|k| 0.3 + 0.5 * (k as f32 * 1.3).sin().abs()), energy: LOOKS[n].1[0], beats: (t / 0.5) as u32, kick: 0.8, every: 0.5, phase: (t / 0.5).fract(), sure: 0.9, ..Heard::REST }, 1.0 / 30.0, 0.0);
            }
            let tones = if n >= HIS { crate::egg::parts(accent) } else { crate::look::relatives(accent) };
            let coat = |look, role| Coat { look, tones, full: 0.0, role, pass: (1.0, 0, if look != STRIP { low(look, 0.0) } else { 0.0 }), wild: 0.0, old: false };
            let (mut pair, mut rich) = (vec![], (0.0, 0.0));
            let mut shot = |part: (u32, u32), sheet: &mut Sheet, coat: &[Coat]| -> Result<Vec<f32>> {
                kit.ctx.ClearRenderTargetView(&view, &[0.0; 4]);
                kit.draw(&view, part, sheet, coat)?;
                kit.ctx.CopyResource(&read, &paint);
                let mut m = D3D11_MAPPED_SUBRESOURCE::default();
                kit.ctx.Map(&read, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
                // As a grid of 32 by 4 of what lies in the upper right corner; the bar holds 8 times its own height of the screen.
                let (w, h) = (part.0 as usize, part.1 as usize);
                let (gw, gh) = if h < 100 { (w, h) } else { ((h / 8) * 640 / 88, h / 8) };
                let mut grid = vec![0f32; 128];
                // How much there is to see up there and at the foot.
                if h > 100 {
                    let steep = |rows: std::ops::Range<usize>, from: usize| {
                        let (mut sum, n) = (0.0, (rows.len() * (w - 1 - from)) as f32);
                        for y in rows {
                            let row = std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), w * 4);
                            sum += (from..w - 1).map(|x| (row[x * 4 + 1] as f32 - row[x * 4 + 5] as f32).abs()).sum::<f32>();
                        }
                        sum / n
                    };
                    rich = (steep(0..h / 16, w - gw), steep(h - h / 5..h, 0));
                }
                // Both as pictures too, of 320 by 44.
                for y in 0..44 {
                    let row = std::slice::from_raw_parts((m.pData as *const u8).add(y * gh / 44 * m.RowPitch as usize), w * 4);
                    pair.extend((0..320).flat_map(|x| { let p = &row[(w - gw + x * gw / 320) * 4..]; [p[0], p[1], p[2], 255] }));
                }
                for y in 0..gh {
                    let row = std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), w * 4);
                    for x in 0..gw {
                        let p = &row[(w - gw + x) * 4..];
                        grid[y * 4 / gh * 32 + x * 32 / gw] += (0.11 * p[0] as f32 + 0.59 * p[1] as f32 + 0.3 * p[2] as f32) / 255.0 * 128.0 / (gw * gh) as f32;
                    }
                }
                kit.ctx.Unmap(&read, 0);
                Ok(grid)
            };
            let a = shot((640, 88), &mut small(dj.sheet((1920.0, 1080.0), 0.0, 1.0), (640.0, 88.0)), &[coat(STRIP, Role::Stays), coat(n, Role::Comes)])?;
            let b = shot(size, &mut dj.sheet((size.0 as f32, size.1 as f32), 0.0, 1.0), &[coat(n, Role::Stays)])?;
            let _ = std::fs::write(format!("{to}\\{n:03}-{}.hint", LOOKS[n].0), pair);
            let mean = |v: &[f32]| v.iter().sum::<f32>() / v.len() as f32;
            let (ma, mb) = (mean(&a), mean(&b));
            let (ab, aa, bb) = a.iter().zip(&b).fold((0.0, 1e-9f32, 1e-9f32), |(x, y, z), (p, q)| (x + (p - ma) * (q - mb), y + (p - ma).powi(2), z + (q - mb).powi(2)));
            hints += &format!("{};{ma:.3};{mb:.3};{:.2};{:.2};{:.2}\n", LOOKS[n].0, ab / (aa * bb).sqrt(), rich.0, rich.1);
        }
        let _ = std::fs::write(format!("{to}\\hints.csv"), hints);
        let _ = std::fs::write(format!("{to}\\speed.txt"), speed);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_stands_low_is_known() {
        assert_eq!((0..LOOKS.len()).filter(|l| low(*l, 0.0) > 0.5).count(), 38, "each by its right name");
        assert!((0..LOOKS.len()).all(|l| low(l, 1.0) == 0.0));
    }
    #[test]
    fn all_programs_are_there() {
        assert!((0..=PROGRAMS_).all(|n| program(n).starts_with(b"DXBC")));
        let (mut at, mut n) = (0, 0);
        while at < PROGRAMS.len() {
            at += 8 + u32::from_le_bytes(PROGRAMS[at + 4..at + 8].try_into().unwrap()) as usize;
            n += 1;
        }
        assert_eq!((at, n), (PROGRAMS.len(), PROGRAMS_ + 1), "as many as there are drawings, the bar, what smooths them, and the parts of what is mixed");
    }
    #[test]
    fn a_small_chip_gets_smaller_pictures_and_a_strong_one_never_notices() {
        assert_eq!((ease(0, 2.0, 99.0), ease(0, 6.9, 99.0)), (0, 0));
        assert_eq!((ease(0, 9.0, 1.0), ease(0, 9.0, 3.0), ease(3, 30.0, 99.0)), (0, 1, 3));
        // It does not swing to and fro: what is too much at one step does not come back from the next.
        for step in 0..EASE.len() - 1 {
            let there = HEAVY * 1.01 * (EASE[step + 1].0 / EASE[step].0).powi(2);
            assert_eq!(ease(step + 1, there, 99.0), step + 1, "{step}");
        }
        assert_eq!(ease(2, 1.0, 9.0), 1);
    }
    /// What Windows shows keeps its size whatever is drawn, as to change it takes long enough to be seen. What is painted for it may
    /// be smaller, and never of another shape.
    #[test]
    fn the_picture_keeps_its_size_whatever_is_drawn() {
        let _queue = crate::host::queue().unwrap();
        let gfx = Gfx::new().unwrap();
        let kit = Kit::new(&gfx).unwrap();
        let named = |n: &str| LOOKS.iter().position(|l| l.0 == n).unwrap();
        let (mist, lines, ink) = (named("silk"), named("volt"), named("pistons"));
        for (w, h) in [(1920.0, 1080.0), (2560.0, 1440.0), (2560.0, 1600.0), (3840.0, 2160.0), (3440.0, 1440.0), (1080.0, 1920.0), (1366.0, 768.0)] {
            let light = Light::new(&gfx, &kit, (w, h), 60, 0).unwrap();
            let (mut seen, mut shown) = (vec![], vec![]);
            for (step, looks) in [(0, [ink, ink]), (0, [lines, lines]), (1, [lines, ink]), (3, [mist, mist]), (1, [mist, mist]), (0, [mist, ink])] {
                if let Some(m) = &kit.meter {
                    m.step.set(step);
                }
                let size = light.fit(looks, false);
                let mut sheet = crate::dj::Dj::new(5).sheet(size, 0.0, 1.0);
                light.draw(&mut sheet, &[Coat { look: looks[1], tones: crate::look::rainbow(), full: 0.0, role: Role::Stays, pass: (1.0, 0, 0.0), wild: 0.0, old: false }]).unwrap();
                let is = unsafe { light.swap.GetDesc1() }.unwrap();
                shown.push((is.Width, is.Height));
                assert!((size.0 / size.1 / (w / h) - 1.0).abs() < 0.01, "{size:?} is bent on {w} x {h}");
                assert!(size.1 <= is.Height as f32 && is.Width.min(is.Height) <= 1080, "{size:?} in {shown:?}");
                seen.push(size.1);
            }
            assert!(seen[1] < seen[0] && seen[3] < seen[1], "smaller ones are smaller: {seen:?}");
            assert!(shown.iter().all(|s| *s == shown[0]), "{w} x {h}: {shown:?}");
            // On the whole screen just the same, and finer only if somebody wants it.
            for looks in [[ink, ink], [mist, mist], [lines, ink]] {
                let size = light.fit(looks, true);
                assert!(size.1 <= shown[0].1 as f32, "{size:?}");
                assert_eq!(light.size.get(), shown[0]);
            }
        }
    }
    #[test]
    fn a_look_gets_as_fine_as_the_chip_manages_and_stays_there() {
        // What a picture costs at 2160 lines, and how much more than its dots: a drawing, a room, on a small chip and a strong one.
        for (cost, power, may) in [(3.0, 2.0, 9.3), (20.0, 2.0, 9.3), (60.0, 2.0, 9.3), (120.0, 3.2, 9.3), (900.0, 3.5, 9.3), (30.0, 2.6, 4.6)] {
            let ms = |at: usize| cost * (FINE[at] as f32 / 2160.0).powf(power);
            for begins in [0, 5, 7, FINE.len() - 1] {
                let (mut g, mut seen) = (Grades::new(), vec![]);
                g.all = vec![(begins as u8, 0); LOOKS.len() * 2];
                for _ in 0..200 {
                    let at = g.all[3].0;
                    seen.push(at);
                    g.timed(3, at, ms(at as usize), may);
                }
                let at = seen[60] as usize;
                assert!(seen[60..].iter().all(|a| *a as usize == at), "{cost} {power}: goes to and fro {seen:?}");
                assert!(ms(at) <= may || at == FINE.len() - 1, "{cost} {power}: {} ms at {}", ms(at), FINE[at]);
                assert!(at == 0 || ms(at - 1) > may * 0.55, "{cost} {power}: could be finer than {}", FINE[at]);
            }
        }
        // One picture that came late because something else was going on changes nothing.
        let mut g = Grades::new();
        g.all = vec![(4, 0); LOOKS.len() * 2];
        (0..20).for_each(|i| g.timed(5, 4, if i == 10 { 15.0 } else { 7.6 }, 9.3));
        assert_eq!(g.all[5].0, 4);
    }
    #[test]
    fn every_screen_gets_a_pace_that_fits() {
        for (hz, n) in [(60, 1), (75, 1), (120, 2), (144, 2), (165, 2), (240, 3), (300, 4), (360, 4)] {
            assert_eq!(every(hz, 0), n, "{hz}");
            assert_eq!(every(hz, u32::MAX), 1, "all of them at {hz}");
        }
        assert_eq!((every(60, 30), every(144, 60), every(165, 120), every(300, 120)), (2, 2, 1, 3));
    }
}

