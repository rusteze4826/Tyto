//! Draws the light: one small picture per screen that Windows stretches over it. Light has no edges, so nobody sees that it
//! is small, and the graphics chip has a quarter of the work.
//!
//! It is never drawn sooner than Windows has shown the last one, so the clock of the screen sets the pace: every one, second,
//! third or fourth picture of it, whichever is closest to 75 a second.
use crate::dj::{punch, room, wear, Sheet, HIS, LOOKS};
use smooth_shapes::color::Color;
use std::cell::Cell;
use smooth_compose::Gfx;
use std::cell::RefCell;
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
        _ if room(look) => LINES,
        "ridges" | "cells" | "foil" | "plasma" | "hyper" | "scope" => LINES,
        "aurora" | "beams" => HAZE,
        _ if look >= HIS => INK,
        _ => LINES,
    }
}
/// Not a look but the bar at the top, whose program comes after all of theirs.
pub const STRIP: usize = LOOKS.len();
/// Nor this: it goes over the finished picture and smooths its edges.
const EDGES: usize = STRIP + 1;
/// Whose edges show steps without it, as measured by `edges`. The others smooth theirs themselves and would only be blurred.
fn stepped(look: usize) -> bool {
    room(look) || matches!(LOOKS[look].0, "acid" | "julia" | "foil" | "wipers" | "woods" | "deco" | "fireworks" | "disco" | "ribbons" | "facets" | "snow" | "puff" | "helix" | "aero" | "shift" | "cubes")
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
/// Times the graphics chip itself, a few times a second.
struct Meter {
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
        Some(Meter { steady: clock(D3D11_QUERY_TIMESTAMP_DISJOINT)?, from: clock(D3D11_QUERY_TIMESTAMP)?, till: clock(D3D11_QUERY_TIMESTAMP)?, waits: Cell::new(false), n: Cell::new(0), ms: Cell::new(0.0), step: Cell::new(0), since: Cell::new(Instant::now()) })
    }
    /// Whether the picture that comes now is timed.
    fn begin(&self, c: &ID3D11DeviceContext) -> bool {
        self.n.set(self.n.get().wrapping_add(1));
        let on = !self.waits.get() && self.n.get() % 8 == 0;
        if on {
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
    done: Arc<[AtomicBool; STRIP + 1]>,
}
impl Aside {
    fn new(dev: &ID3D11Device) -> Option<Aside> {
        let (ask, asked) = channel();
        let done: Arc<[AtomicBool; STRIP + 1]> = Arc::new([const { AtomicBool::new(false) }; STRIP + 1]);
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
            let sheet: Sheet = [[1.0; 4]; 23];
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
            for blend in [None, self.blend.as_ref()] {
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
    fn new(dev: &ID3D11Device, size: (u32, u32)) -> Result<Draft> {
        unsafe {
            let (mut t, mut on, mut of) = (None, None, None);
            dev.CreateTexture2D(&D3D11_TEXTURE2D_DESC { Width: size.0, Height: size.1, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_DEFAULT, BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32, CPUAccessFlags: 0, MiscFlags: 0 }, None, Some(&mut t))?;
            let t = t.ok_or_else(Error::empty)?;
            dev.CreateRenderTargetView(&t, None, Some(&mut on))?;
            dev.CreateShaderResourceView(&t, None, Some(&mut of))?;
            Ok(Draft { size, on: on.ok_or_else(Error::empty)?, of: of.ok_or_else(Error::empty)? })
        }
    }
}
/// What all screens share.
pub struct Kit {
    dev: ID3D11Device,
    ctx: ID3D11DeviceContext,
    corners: ID3D11VertexShader,
    /// Each is made when it is first needed.
    looks: RefCell<[Option<ID3D11PixelShader>; STRIP + 1]>,
    now: ID3D11Buffer,
    blend: ID3D11BlendState,
    /// Smooths edges, and the pictures it works on, one for each size there is.
    edges: RefCell<Option<(ID3D11PixelShader, ID3D11SamplerState)>>,
    drafts: RefCell<Vec<Draft>>,
    meter: Option<Meter>,
    aside: Option<Aside>,
}
impl Kit {
    pub fn new(gfx: &Gfx) -> Result<Rc<Kit>> {
        unsafe {
            let dev = gfx.d3d();
            let (ctx, mut corners, mut now) = (dev.GetImmediateContext()?, None, None);
            dev.CreateVertexShader(&program(0), None, Some(&mut corners))?;
            let size = D3D11_BUFFER_DESC { ByteWidth: size_of::<Sheet>() as u32, Usage: D3D11_USAGE_DYNAMIC, BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32, CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32, ..Default::default() };
            dev.CreateBuffer(&size, None, Some(&mut now))?;
            let missing = Error::empty;
            Ok(Rc::new(Kit { meter: Meter::new(&dev), aside: Aside::new(&dev), blend: over(&dev)?, dev, ctx, corners: corners.ok_or_else(missing)?, looks: RefCell::new([const { None }; STRIP + 1]), now: now.ok_or_else(missing)?, edges: RefCell::new(None), drafts: RefCell::new(vec![]) }))
        }
    }
    fn look(&self, n: usize) -> Result<ID3D11PixelShader> {
        let slot = &mut self.looks.borrow_mut()[n];
        if slot.is_none() {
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
        self.looks.borrow().get(look).is_none_or(|l| l.is_some())
    }
    /// Has these made ready one after the other, so that the first picture of none is late. Costs nothing here.
    pub fn warm(&self, wanted: impl IntoIterator<Item = usize>) {
        let next = |n: &usize| *n <= STRIP && !self.has(*n);
        let Some(a) = &self.aside else {
            if let Some(n) = wanted.into_iter().find(next) {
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
        if let Some(n) = wanted.into_iter().find(next) {
            match a.ask.send(n) {
                Ok(()) => a.at.set(Some(n)),
                Err(_) => _ = self.look(n),
            }
        }
    }
    fn draw(&self, to: &ID3D11RenderTargetView, size: (u32, u32), s: &mut Sheet, coats: &[Coat]) -> Result<()> {
        // A chip that is short of breath needs it for the picture itself.
        let smooth = !self.weak() && coats.iter().any(|c| c.full > 0.5 && c.look < STRIP && stepped(c.look));
        self.paint(to, size, s, coats, smooth)
    }
    /// Something to draw on that can be read afterwards. The few sizes in use are kept.
    fn draft(&self, size: (u32, u32)) -> Result<(ID3D11RenderTargetView, ID3D11ShaderResourceView)> {
        let mut all = self.drafts.borrow_mut();
        match all.iter().position(|d| d.size == size) {
            Some(i) => {
                let d = all.remove(i);
                all.push(d);
            }
            None => {
                all.push(Draft::new(&self.dev, size)?);
                if all.len() > 3 {
                    all.remove(0);
                }
            }
        }
        all.last().map(|d| (d.on.clone(), d.of.clone())).ok_or_else(Error::empty)
    }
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
    fn paint(&self, end: &ID3D11RenderTargetView, (w, h): (u32, u32), s: &mut Sheet, coats: &[Coat], smooth: bool) -> Result<()> {
        // Without it there are steps, but a picture.
        let over = if smooth { self.draft((w, h)).and_then(|d| Ok((d, self.smoother()?))).ok() } else { None };
        let to = over.as_ref().map_or(end, |o| &o.0.0);
        unsafe {
            let c = &self.ctx;
            // The bar costs next to nothing and says nothing about the rest.
            let timed = self.meter.as_ref().filter(|_| coats[0].look != STRIP).filter(|m| { m.read(c); m.begin(c) });
            // Direct2D paints with the same device, so nothing is taken for granted.
            c.ClearState();
            c.OMSetRenderTargets(Some(&[Some(to.clone())]), None);
            c.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: w as f32, Height: h as f32, MaxDepth: 1.0, ..Default::default() }]));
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
                let mut m = D3D11_MAPPED_SUBRESOURCE::default();
                c.Map(&self.now, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut m))?;
                std::ptr::copy_nonoverlapping(s.as_ptr() as *const u8, m.pData as *mut u8, size_of::<Sheet>());
                c.Unmap(&self.now, 0);
                c.OMSetBlendState(if p.role == Role::Comes { Some(&self.blend) } else { None }, None, u32::MAX);
                c.PSSetShader(&self.look(p.look)?, None);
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
    /// How large it can get, and how large it is drawn now. Windows stretches either over the screen.
    most: (u32, u32),
    size: Cell<(u32, u32)>,
    every: u32,
}
impl Light {
    /// For a screen of this size that shows `hz` pictures a second. `want`: how many of ours, 0 for as many as it takes to
    /// look smooth.
    pub fn new(gfx: &Gfx, kit: &Rc<Kit>, (w, h): (f32, f32), hz: u32, want: u32) -> Result<Light> {
        unsafe {
            let k = (INK / h.min(w)).min(1.0);
            let size = ((w * k) as u32, (h * k) as u32);
            let to: IDXGIFactory2 = kit.dev.cast::<IDXGIDevice>()?.GetAdapter()?.GetParent()?;
            let swap: IDXGISwapChain2 = to.CreateSwapChainForComposition(&kit.dev, &DXGI_SWAP_CHAIN_DESC1 {
                Width: size.0, Height: size.1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT, BufferCount: 2,
                Scaling: DXGI_SCALING_STRETCH, SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD, AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED, Flags: DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT.0 as u32, ..Default::default()
            }, None)?.cast()?;
            swap.SetMaximumFrameLatency(1)?;
            let view = canvas(&kit.dev, &swap)?;
            let brush = gfx.compositor.CreateSurfaceBrushWithSurface(&gfx.compositor.cast::<ICompositorInterop>()?.CreateCompositionSurfaceForSwapChain(&swap)?)?;
            brush.SetStretch(CompositionStretch::Fill)?;
            brush.SetBitmapInterpolationMode(CompositionBitmapInterpolationMode::Linear)?;
            let visual = gfx.compositor.CreateSpriteVisual()?;
            visual.SetSize(Vector2 { X: w, Y: h })?;
            visual.SetBrush(&brush)?;
            Ok(Light { visual, kit: kit.clone(), ready: swap.GetFrameLatencyWaitableObject(), swap, view: RefCell::new(Some(view)), most: size, size: Cell::new(size), every: every(hz, want) })
        }
    }
    /// All of it, for what is drawn as large as it is shown.
    pub fn whole(&self) -> (f32, f32) {
        (self.most.0 as f32, self.most.1 as f32)
    }
    /// Makes it as large as these looks need. Returns how large that is.
    ///
    /// The picture itself changes its size. Only showing a part of it would be cheaper, but where one chip draws and the screen
    /// hangs on another, Windows shows all of it regardless: the new light in one corner, and around it what was there before.
    pub fn fit(&self, looks: [usize; 2]) -> (f32, f32) {
        let k = (high(looks[0]).max(high(looks[1])) / self.most.0.min(self.most.1) as f32).min(1.0) * self.kit.ease().0;
        let to = ((self.most.0 as f32 * k) as u32, (self.most.1 as f32 * k) as u32);
        if to != self.size.get() {
            // Nobody may hold on to the old one.
            self.view.replace(None);
            unsafe {
                self.kit.ctx.ClearState();
                self.kit.ctx.Flush();
                if self.swap.ResizeBuffers(0, to.0, to.1, DXGI_FORMAT_UNKNOWN, DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT).is_ok() {
                    self.size.set(to);
                }
            }
        }
        (self.size.get().0 as f32, self.size.get().1 as f32)
    }
    pub fn draw(&self, s: &mut Sheet, coats: &[Coat]) -> Result<()> {
        if self.view.borrow().is_none() {
            self.view.replace(Some(canvas(&self.kit.dev, &self.swap)?));
        }
        self.kit.draw(self.view.borrow().as_ref().ok_or_else(Error::empty)?, self.size.get(), s, coats)?;
        let slower = if coats[0].look == STRIP { 0 } else { self.kit.ease().1 };
        unsafe { self.swap.Present((self.every + slower).min(4), DXGI_PRESENT(0)).ok() }
    }
}
impl Drop for Light {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.ready);
        }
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
        if std::env::var("TYTO_ONLY").is_ok_and(|o| !o.split(',').any(|w| w == *name)) {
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
                kit.paint(&view, size, &mut s, &coat, smooth)?;
                let ms = match meter.as_ref().filter(|_| shift == (0.0, 0.0)) {
                    Some(m) => {
                        const OFTEN: usize = 24;
                        kit.ctx.Begin(&m.steady);
                        kit.ctx.End(&m.from);
                        for _ in 0..OFTEN {
                            kit.paint(&view, size, &mut s, &coat, smooth)?;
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
        let mut sheet = dj.sheet(light.fit([look, look]), 1.0, 1.0);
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
            for full in [0.0, 1.0].into_iter().filter(|f| !room(n) || *f > 0.0) {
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

/// Every look on the desktop and on the whole screen, drawn into files over a dark ground, for looking at: `where`\name.raw,
/// 32 bits a dot, BGRA.
#[cfg(feature = "shots")]
pub fn pictures(to: &str) -> Result<()> {
    use crate::ear::Heard;
    let _queue = crate::host::queue()?;
    let gfx = Gfx::new()?;
    let mut kit = Kit::new(&gfx)?;
    if let Some(k) = Rc::get_mut(&mut kit) {
        k.meter = None;
    }
    let size = (1280u32, 720u32);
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
            for full in [0.0, 1.0].into_iter().filter(|_| std::env::var("TYTO_ONLY").map_or(true, |o| o.split(",").any(|w| w == *name))) {
                let mut dj = crate::dj::Dj::new(5);
                for i in 0..900 {
                    let t = i as f32 / 75.0;
                    let on = (t / 0.5).fract();
                    let loud = |k: usize, of: f32| (0.35 + 0.3 * (t * (1.3 + 0.37 * k as f32) + k as f32 * 1.7).sin() + 0.45 * (1.0 - on) * (1.0 - k as f32 / of)).clamp(0.0, 1.0);
                    dj.step(&Heard { bands: std::array::from_fn(|k| loud(k, 5.0)), bars: std::array::from_fn(|k| loud(k, 24.0)), beats: (t / 0.5) as u32, kick: 0.8, energy: at[0], warm: at[1], flow: at[2], every: 0.5, phase: on, sure: 0.9, ..Heard::REST }, 1.0 / 75.0, full);
                }
                let worn = std::env::var("TYTO_TONES").unwrap_or_default();
                let some = [0xd8336a, 0x2a70d0, 0xf0b030, 0x30b090, 0x7040c0].map(smooth_shapes::color::rgb);
                let tones = if n >= HIS { crate::egg::Dress { accent, full, cover: (if worn == "album" { crate::egg::cover(some[0], &some) } else { crate::egg::parts(accent) }, (worn == "album") as u8 as f32), around: (smooth_shapes::color::rgb(0x30a0f0), (worn == "rgb") as u8 as f32) }.tones(n) } else { if full > 0.0 && worn == "album" { some } else if full > 0.0 { crate::look::rainbow() } else { crate::look::relatives(accent) }.map(|c| crate::look::dress(c, at[0])) };
                let mut sheet = dj.sheet((size.0 as f32, size.1 as f32), full, 1.0);
                kit.ctx.Begin(&steady);
                for i in 0..80 {
                    if i == 20 {
                        kit.ctx.End(&from);
                    }
                    kit.draw(&view, size, &mut sheet, &[Coat { look: n, tones, full, role: Role::Stays, pass: (1.0, 0, 0.0), wild: (worn == "rgb" && full > 0.0) as u8 as f32, old: false }])?;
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
        for (name, loud, n) in [("strip-0", 0.25, 1), ("strip-1", 0.8, 9), ("strip-2", 0.6, 51), ("strip-3", 0.6, 60), ("strip-4", 0.7, 30), ("strip-5", 0.5, 57), ("open-0", 0.35, 67), ("open-1", 0.7, 67), ("open-2", 0.35, 1), ("open-3", 0.7, 1)] {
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
                kit.draw(&view, part, &mut sheet, &[coat(STRIP, Role::Stays), coat(n, Role::Comes)])?;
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
        assert!((0..=EDGES + 1).all(|n| program(n).starts_with(b"DXBC")));
        let (mut at, mut n) = (0, 0);
        while at < PROGRAMS.len() {
            at += 8 + u32::from_le_bytes(PROGRAMS[at + 4..at + 8].try_into().unwrap()) as usize;
            n += 1;
        }
        assert_eq!((at, n), (PROGRAMS.len(), EDGES + 2), "as many as there are looks, the bar and what smooths them");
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
    /// Whatever Windows shows of it, there is never more to it than what was just drawn.
    #[test]
    fn the_picture_is_as_large_as_what_is_drawn() {
        let _queue = crate::host::queue().unwrap();
        let gfx = Gfx::new().unwrap();
        let kit = Kit::new(&gfx).unwrap();
        let named = |n: &str| LOOKS.iter().position(|l| l.0 == n).unwrap();
        let (mist, lines, ink) = (named("silk"), named("volt"), named("pistons"));
        for (w, h) in [(1920.0, 1080.0), (2560.0, 1440.0), (2560.0, 1600.0), (3840.0, 2160.0), (3440.0, 1440.0), (1080.0, 1920.0), (1366.0, 768.0)] {
            let light = Light::new(&gfx, &kit, (w, h), 60, 0).unwrap();
            let mut seen = vec![];
            for (step, looks) in [(0, [ink, ink]), (0, [lines, lines]), (1, [lines, ink]), (3, [mist, mist]), (1, [mist, mist]), (0, [mist, ink])] {
                if let Some(m) = &kit.meter {
                    m.step.set(step);
                }
                let size = light.fit(looks);
                let mut sheet = crate::dj::Dj::new(5).sheet(size, 0.0, 1.0);
                light.draw(&mut sheet, &[Coat { look: looks[1], tones: crate::look::rainbow(), full: 0.0, role: Role::Stays, pass: (1.0, 0, 0.0), wild: 0.0, old: false }]).unwrap();
                let is = unsafe { light.swap.GetDesc1() }.unwrap();
                assert_eq!((is.Width as f32, is.Height as f32), size, "{w} x {h}, step {step}");
                assert!((size.0 / size.1 / (w / h) - 1.0).abs() < 0.01, "{size:?} is bent on {w} x {h}");
                seen.push(is.Height);
            }
            assert!(seen[1] < seen[0] && seen[3] < seen[1], "smaller ones are smaller: {seen:?}");
        }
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
