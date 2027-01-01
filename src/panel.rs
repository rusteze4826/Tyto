//! The panel: a process that lives as long as it is open. Everything slow happens on other threads; this one only paints
//! when something has changed, and leaves all movement to the compositor.
use crate::look::Look;
use crate::pages::{self, Job, Model, Page};
use crate::ui::{above, cell, head, mark, tab, tabs, Act, Hit, Knob, Ui, CLOSE, STATUS, W, WELL};
use crate::{app, host, names, setup, sys, update, watch};
use smooth_compose::glass::{drive, fade, go, put, ui_color};
use smooth_compose::parts::{soft_edges, Frame};
use smooth_compose::*;
use smooth_motion::Animated;
use smooth_shapes::color::Color;
use smooth_shapes::{rect, Rect};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::*;
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::*;
use windows_numerics::{Vector2, Vector3};

const NEWS: u32 = WM_APP + 1;
/// Another window has come to the front.
const LEFT: u32 = WM_APP + 2;
const WM_MOUSELEAVE: u32 = 0x02A3;
const T_LEAVE: usize = 1;
const T_MEMORY: usize = 2;
const T_SCROLL: usize = 3;
const T_LOOKS: usize = 4;
const T_AWAY: usize = 5;
/// So long it is still there after it has gone from sight, for the icon in the tray to know that a click that has just closed it
/// is not one that opens it.
const LINGER: u32 = 350;
/// The same for every page: the names of the pages stay below the pointer when one is chosen.
const TALL: f32 = 640.0;
/// How far a page comes in from the side it lies on.
const ASIDE: f32 = 22.0;
const RADIUS: f32 = 22.0;

/// What the other threads send back.
pub enum News {
    Page(pages::News),
    Icons(Vec<(String, Vec<u8>)>),
    /// A job is over; what to tell, if anything.
    Done(Option<String>),
}
struct Panel {
    hwnd: HWND,
    gfx: Rc<Gfx>,
    look: Look,
    scale: f32,
    _target: DesktopWindowTarget,
    glass: Glass,
    stack: ContainerVisual,
    well: Layer,
    cell: Frame,
    /// The line below the name of the page, in the accent colour.
    mark: Frame,
    head: Layer,
    view: ContainerVisual,
    scroller: ContainerVisual,
    /// How far down the page is, and its movement: another turn of the wheel goes on from where it is and as fast as it goes.
    slide: CompositionPropertySet,
    slid: Animated,
    hover: Frame,
    strip: Layer,
    over: ContainerVisual,
    focus: Frame,
    knobs: HashMap<String, Frame>,
    chips: Vec<SpriteVisual>,
    model: Model,
    hits: Vec<Hit>,
    /// Room for the panel in DIPs, and its lower edge and middle in pixels of the window.
    room: f32,
    anchor: (f32, f32),
    scroll: f32,
    total: f32,
    seen: f32,
    at: Option<usize>,
    tab: Option<usize>,
    down: Option<usize>,
    /// The window is moved by hand: where it is held, where that began, and whether it has gone far enough to be meant.
    pulled: Option<(POINT, POINT, bool)>,
    /// How far down a page was when one of its own was opened.
    left: f32,
    news: (Sender<News>, Receiver<News>),
    closing: bool,
    /// The pages that were looked at.
    asked: Vec<Page>,
    /// How tall the part above the page is.
    top: f32,
}
thread_local!(static PANEL: RefCell<Option<Panel>> = const { RefCell::new(None) });
fn with<T: Default>(f: impl FnOnce(&mut Panel) -> T) -> T {
    PANEL.with(|p| p.try_borrow_mut().ok().and_then(|mut p| p.as_mut().map(f)).unwrap_or_default())
}

impl Panel {
    /// The window follows the hand for as long as a button is down.
    fn pull(&mut self, held: bool) {
        let Some((at, from, on)) = &mut self.pulled else { return };
        unsafe {
            if !held {
                self.pulled = None;
                let _ = ReleaseCapture();
                return;
            }
            let mut c = POINT::default();
            if GetCursorPos(&mut c).is_err() {
                return;
            }
            *on |= (c.x - from.x).abs().max((c.y - from.y).abs()) > 4;
            if *on {
                let _ = SetWindowPos(self.hwnd, None, c.x - at.x, c.y - at.y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
            }
        }
    }
    /// Runs something slow elsewhere.
    fn work(&self, f: impl FnOnce(&dyn Fn(News)) + Send + 'static) {
        let (to, h) = (self.news.0.clone(), self.hwnd.0 as usize);
        std::thread::spawn(move || unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            f(&|n| {
                let _ = to.send(n);
                let _ = PostMessageW(Some(HWND(h as _)), NEWS, WPARAM(0), LPARAM(0));
            });
            CoUninitialize();
        });
    }
    /// Hands on what is read, and then the pictures of programs that go with it and are not there yet.
    fn read(&self, f: impl FnOnce(pages::Send) + Send + 'static) {
        let have: std::collections::HashSet<String> = self.model.icons.keys().cloned().collect();
        self.work(move |send| f(&|n, keys| {
            send(News::Page(n));
            send_icons(keys.into_iter().filter(|k| !have.contains(k)).collect(), send);
        }));
    }
    fn read_now(&self) {
        if self.model.page != Page::Setup {
            self.read(pages::read_now);
        }
    }
    /// What a page needs is read when it is first looked at.
    fn read_page(&mut self) {
        let page = self.model.page;
        if !self.asked.contains(&page) {
            self.asked.push(page);
            self.read(move |send| pages::read_page(page, send));
        }
    }    fn news(&mut self) -> Result<()> {
        let mut any = false;
        while let Ok(n) = self.news.1.try_recv() {
            any = true;
            let m = &mut self.model;
            match n {
                News::Page(n) => m.take(n),
                News::Icons(all) => m.icons.extend(all.into_iter().map(|(k, b)| (k, Bitmap::new(names::ICON, names::ICON, b)))),
                News::Done(note) => {
                    m.refresh();
                    (m.busy, m.note) = (None, note);
                    self.asked.clear();
                    watch::tell(watch::RELOAD);
                    self.read_now();
                    self.read_page();
                    self.to_front();
                }
            }
        }
        if any {
            self.paint(false)?;
        }
        Ok(())
    }

    /// Paints what has changed and sends everything to its place.
    fn paint(&mut self, new_page: bool) -> Result<()> {
        let s = self.scale;
        let (pal, sh) = (&self.look.pal, &self.gfx.shared);
        let m = &self.model;
        // Once to measure, once to paint.
        let mut plan = Ui::new(None, sh, pal);
        pages::body(&mut plan, m);
        let total = plan.y.min(16000.0 / s);
        self.strip.paint(W, total, s, |p| pages::body(&mut Ui::new(Some(p), sh, pal), m))?;
        let top = above(m.page);
        self.head.paint(W, top, s, |p| head(&mut Ui::new(Some(p), sh, pal), m.page, m.status(pal)))?;
        let (hits, knobs, chips) = (plan.hits, plan.knobs, plan.chips);

        // With page names to click on, the window stays as it is; without, it is as tall as what is in it.
        let h = if tabs(m.page) > 0 { self.room } else { self.room.min(top + total) };
        let seen = h - top;
        let changed = (seen, total) != (self.seen, self.total);
        self.top = top;
        (self.seen, self.total, self.hits) = (seen, total, hits);
        if changed || new_page {
            // The window is no larger than what is seen of it: around it, clicks belong to others. Its foot stays where it is.
            unsafe {
                let (mut r, tall) = (RECT::default(), (h * s) as i32 + 2 * reach(s));
                if GetWindowRect(self.hwnd, &mut r).is_ok() && r.bottom - r.top != tall {
                    let _ = SetWindowPos(self.hwnd, None, r.left, r.bottom - tall, r.right - r.left, tall, SWP_NOZORDER | SWP_NOACTIVATE);
                }
                self.anchor.1 = (tall - reach(s)) as f32;
            }
            let shape = Shape { rect: rect(self.anchor.0 - W * s / 2.0, self.anchor.1 - h * s, W * s, h * s), radius: RADIUS * s };
            self.glass.move_to(shape, None)?;
            self.glass.pin(&self.stack, W * s, h * s)?;
            self.view.SetSize(Vector2 { X: W * s, Y: seen * s })?;
            self.view.SetOffset(Vector3 { X: 0.0, Y: top * s, Z: 0.0 })?;
            for f in [&self.hover, &self.focus].into_iter().chain(self.knobs.values()) {
                f.visual.SetSize(Vector2 { X: W * s, Y: total * s })?;
            }
            soft_edges(&self.gfx, &self.strip, &self.scroller.cast()?, 0.0, seen * s, total * s, 18.0 * s)?;
        }
        if new_page {
            self.scroll = 0.0;
            self.tab = None;
            self.focus.hide(Duration::ZERO)?;
            self.hover.hide(Duration::ZERO)?;
            self.at = None;
            fade(&self.view, Some(0.0), 1.0, self.look.motion.content_in(), Duration::ZERO)?;
            self.knobs.drain().try_for_each(|(_, k)| self.over.Children()?.Remove(&k.visual))?;
        }
        self.scroll_to(self.scroll, if new_page { None } else { self.look.motion.follow() })?;
        if tabs(self.model.page) > 0 {
            let at = cell(tab(self.model.page), tabs(self.model.page));
            self.cell.go(at.scale(s), 9.5 * s, self.look.motion.follow(), Duration::ZERO)?;
            self.mark.go(mark(at).scale(s), 1.25 * s, self.look.motion.follow(), Duration::ZERO)?;
        }
        self.place_knobs(knobs)?;
        self.place_chips(chips)
    }
    fn place_knobs(&mut self, knobs: Vec<Knob>) -> Result<()> {
        let s = self.scale;
        self.knobs.retain(|id, f| knobs.iter().any(|k| k.id == *id) || self.over.Children().and_then(|c| c.Remove(&f.visual)).is_err());
        for k in knobs {
            let col = if k.on { self.look.pal.on_accent } else { Color::WHITE.alpha(if self.look.pal.dark { 0.86 } else { 1.0 }) };
            if !self.knobs.contains_key(&k.id) {
                let f = Frame::new(&self.gfx, (W * s, self.total * s), 0.0, col)?;
                self.over.Children()?.InsertAtTop(&f.visual)?;
                self.knobs.insert(k.id.clone(), f);
            }
            let f = &self.knobs[&k.id];
            f.color(&self.gfx, col)?;
            f.go(k.at.scale(s), k.at.w * s / 2.0, self.look.motion.follow(), Duration::ZERO)?;
        }
        Ok(())
    }
    /// The eight memory chips fill up from below.
    fn place_chips(&mut self, chips: Vec<(Rect, f32)>) -> Result<()> {
        let s = self.scale;
        for (i, v) in self.chips.iter().enumerate() {
            v.SetIsVisible(i < chips.len())?;
        }
        for (i, (r, level)) in chips.into_iter().enumerate() {
            let fresh = i >= self.chips.len();
            if fresh {
                let v = self.gfx.compositor.CreateSpriteVisual()?;
                v.SetBrush(&self.gfx.compositor.CreateColorBrushWithColor(ui_color(self.look.pal.accent))?)?;
                put(&v, h!("Scale.Y"), 0.0)?;
                self.over.Children()?.InsertAtBottom(&v)?;
                self.chips.push(v);
            }
            let v = &self.chips[i];
            let r = r.scale(s);
            v.SetSize(Vector2 { X: r.w, Y: r.h })?;
            v.SetOffset(Vector3 { X: r.x, Y: r.y, Z: 0.0 })?;
            v.SetCenterPoint(Vector3 { X: 0.0, Y: r.h, Z: 0.0 })?;
            let wait = if fresh { self.look.motion.wave(i as f32 * 200.0) } else { Duration::ZERO };
            go(v, h!("Scale.Y"), fresh.then_some(0.0), level, self.look.motion.retreat(), wait)?;
        }
        Ok(())
    }
    fn scroll_to(&mut self, y: f32, on: Option<smooth_motion::Spring>) -> Result<()> {
        self.scroll = y.clamp(0.0, (self.total - self.seen).max(0.0));
        drive(&self.gfx.compositor, &self.slide, h!("y"), &mut self.slid, (self.scroll * self.scale).round(), on, Instant::now())
    }

    /// The same panel in other colours.
    fn restyle(&mut self) -> Result<()> {
        if self.closing || self.look.stamp == Look::stamp() {
            return Ok(());
        }
        self.look = Look::read();
        let (gfx, pal, s) = (self.gfx.clone(), self.look.pal, self.scale);
        self.glass.style(&GlassStyle::new(&gfx, if self.look.live { Backdrop::Live } else { Backdrop::Solid }, s, if pal.dark { 1.0 } else { 0.6 })?, &pal)?;
        if tabs(self.model.page) > 0 {
            self.well.paint(W, self.top, s, |p| p.fill(WELL, 12.0, pal.well))?;
        }
        for (f, c) in [(&self.cell, pal.raised), (&self.mark, pal.accent), (&self.hover, pal.glow), (&self.focus, pal.accent)] {
            f.color(&gfx, c)?;
        }
        for v in &self.chips {
            v.SetBrush(&gfx.compositor.CreateColorBrushWithColor(ui_color(pal.accent))?)?;
        }
        self.paint(false)
    }

    // ---- Pointer and keys ----
    /// The point in DIPs of the panel.
    fn point(&self, l: LPARAM) -> (f32, f32) {
        let r = self.glass.target().rect;
        ((l.0 as i16 as f32 - r.x) / self.scale, ((l.0 >> 16) as i16 as f32 - r.y) / self.scale)
    }
    fn hit(&self, x: f32, y: f32) -> Option<usize> {
        (y >= self.top && y < self.top + self.seen).then(|| self.hits.iter().rposition(|h| h.at.contains(x, y - self.top + self.scroll))).flatten()
    }
    fn point_at(&mut self, at: Option<usize>) -> Result<()> {
        if at != self.at {
            self.at = at;
            match at.map(|i| &self.hits[i]) {
                Some(h) => self.hover.go(h.at.scale(self.scale), h.radius * self.scale, self.look.motion.follow(), self.look.motion.content_in())?,
                None => self.hover.hide(self.look.motion.content_in())?,
            }
        }
        Ok(())
    }
    fn step(&mut self, by: isize) -> Result<()> {
        let n = self.hits.len() as isize;
        if n == 0 {
            return Ok(());
        }
        let i = self.tab.map_or(if by > 0 { 0 } else { n - 1 }, |t| (t as isize + by).rem_euclid(n)) as usize;
        self.tab = Some(i);
        let h = &self.hits[i];
        let (a, r) = (h.at, h.radius);
        self.focus.go(a.scale(self.scale), r * self.scale, self.look.motion.follow(), Duration::ZERO)?;
        let y = self.scroll.min(a.y - 24.0).max(a.bottom() + 24.0 - self.seen);
        self.scroll_to(y, self.look.motion.follow())
    }
    fn turn(&mut self, page: Page) -> Result<()> {
        if page != self.model.page {
            // To the right are the pages beside it and those behind it.
            let place = |p: Page| (tab(p), p.parent().is_some());
            let from = if place(page) > place(self.model.page) { ASIDE } else { -ASIDE };
            let was = self.model.page;
            // Back where it was left.
            let scroll = if was.parent() == Some(page) { self.left } else { 0.0 };
            if page.parent() == Some(was) {
                self.left = self.scroll;
            }
            self.model.turn(page);
            mark_page(self.hwnd, page);
            self.read_page();
            self.paint(true)?;
            if scroll > 0.0 {
                self.scroll_to(scroll, None)?;
            }
            let on = self.look.motion.retreat();
            go(&self.view, h!("Offset.X"), on.map(|_| from * self.scale), 0.0, on, Duration::ZERO)?;
        }
        Ok(())
    }
    fn kept(&mut self) {
        watch::tell(watch::RELOAD);
        self.model.refresh();
    }
    fn act(&mut self, a: Act) -> Result<()> {
        self.model.note = None;
        match a {
            Act::Open(id) => self.model.open = (self.model.open.as_deref() != Some(&id)).then_some(id),
            Act::Ask(id) => self.model.ask = Some(id),
            Act::Cancel => self.model.ask = None,
            Act::Set(s, on) => {
                if let Some(j) = self.model.set(s, on) {
                    self.job(j);
                }
            }
            Act::Pick(i) => self.model.picks[i] = !self.model.picks[i],
            Act::Leave(open) => {
                if open {
                    setup::open();
                }
                return self.close();
            }
            Act::Copy => {
                let ok = copy(self.hwnd, &self.model.report());
                self.model.copied = ok;
                self.model.note = (!ok).then(|| "Another program is using the clipboard. Try again in a moment.".into());
            }
            Act::Web => {
                if let Some(p) = update::page() {
                    sys::open(&p);
                }
            }
            Act::Own(o) => self.model.own(o),
            Act::Go(p) => return self.turn(p),
            Act::Dial(d, up) => {
                if let Some(v) = d.next(&self.model.st, up) {
                    d.set(v);
                    self.kept();
                }
            }
            Act::Reset(all) => {
                crate::wish::reset(all);
                self.kept();
            }
            Act::Mood(i) => {
                crate::wish::feel_like(i);
                self.kept();
            }
            Act::Lyrics(i) => {
                crate::cards::lyrics(i);
                self.kept();
            }
            Act::Scenes(i) => {
                crate::state::edit(|v| v[crate::music::SCENES] = crate::music::KINDS[i.min(3)].into());
                self.kept();
            }
            Act::Seat(i) => {
                crate::state::edit(|v| v[crate::music::SEAT] = ["middle", "corner"][i.min(1)].into());
                self.kept();
            }
            Act::Again => {
                crate::tray::again();
                return self.close();
            }
            Act::Companion => {
                sys::open(crate::companion::PAGE);
            }
            Act::Do(j) => self.job(j),        }
        self.paint(false)
    }
    /// Changes something, away from this thread.
    fn job(&mut self, j: Job) {
        if self.model.busy.is_some() {
            return;
        }
        (self.model.busy, self.model.ask) = (Some(j.id()), None);
        self.work(move |send| send(News::Done(pages::perform(j))));
    }
    /// Windows does not have to put it in front. When it does not, nothing would tell of a click elsewhere either, so it looks for
    /// one itself for as long as that lasts.
    fn to_front(&self) {
        unsafe {
            let _ = SetForegroundWindow(self.hwnd);
            self.mind();
        }
    }
    fn mind(&self) {
        unsafe {
            if self.stays() || GetForegroundWindow() == self.hwnd {
                return;
            }
            for k in [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON] {
                // What was pressed before does not count.
                GetAsyncKeyState(k.0 as i32);
            }
            SetTimer(Some(self.hwnd), T_AWAY, 60, None);
        }
    }
    /// The installer is a window like any other.
    fn stays(&self) -> bool {
        self.model.page == Page::Setup || cfg!(feature = "shots") && std::env::var_os("TYTO_STAY").is_some()
    }
    fn away(&mut self) -> Result<()> {
        unsafe {
            if self.closing || GetForegroundWindow() == self.hwnd {
                let _ = KillTimer(Some(self.hwnd), T_AWAY);
                return Ok(());
            }
            let pressed = [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON].iter().fold(false, |a, k| GetAsyncKeyState(k.0 as i32) != 0 || a);
            let (mut c, mut r) = (POINT::default(), RECT::default());
            let inside = GetCursorPos(&mut c).is_ok() && GetWindowRect(self.hwnd, &mut r).is_ok() && PtInRect(&r, c).as_bool();
            // Windows may be asking for permission for what is under way.
            if pressed && !inside && self.model.busy.is_none() { self.close() } else { Ok(()) }
        }
    }
    fn close(&mut self) -> Result<()> {
        if !std::mem::replace(&mut self.closing, true) {
            let t = self.look.motion.popover();
            self.glass.pop_out(t)?;
            unsafe { SetTimer(Some(self.hwnd), T_LEAVE, t.as_millis() as u32 + 20, None) };
        }
        Ok(())
    }
}

/// Puts text into the clipboard.
fn copy(h: HWND, t: &str) -> bool {
    unsafe {
        if !(0..5).any(|_| OpenClipboard(Some(h)).is_ok() || { std::thread::sleep(std::time::Duration::from_millis(20)); false }) {
            return false;
        }
        let b = sys::wide(&t.replace('\n', "\r\n"));
        let done = EmptyClipboard().and_then(|_| GlobalAlloc(GMEM_MOVEABLE, b.len() * 2)).and_then(|m| {
            let to = GlobalLock(m) as *mut u16;
            if to.is_null() {
                return Err(Error::from_thread());
            }
            std::ptr::copy_nonoverlapping(b.as_ptr(), to, b.len());
            let _ = GlobalUnlock(m);
            // From here on it is the clipboard's.
            SetClipboardData(CF_UNICODETEXT.0 as u32, Some(HANDLE(m.0)))
        });
        let _ = CloseClipboard();
        done.is_ok()
    }
}
fn send_icons(keys: Vec<String>, send: &dyn Fn(News)) {
    for some in keys.chunks(16) {
        send(News::Icons(some.iter().filter_map(|k| Some((k.clone(), names::icon(k)?))).collect()));
    }
}
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_MOUSEMOVE => {
            let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
            let _ = TrackMouseEvent(&mut t);
            with(|p| {
                if p.pulled.is_some() {
                    p.pull(w.0 & 1 != 0);
                    return;
                }
                let (x, y) = p.point(l);
                let _ = p.point_at(p.hit(x, y));
            });
        }
        WM_MOUSELEAVE => with(|p| {
            let _ = p.point_at(None);
        }),
        WM_LBUTTONDOWN => with(|p| {
            let (x, y) = p.point(l);
            let _ = p.focus.hide(Duration::ZERO);
            p.tab = None;
            let r = p.glass.target().rect;
            let n = tabs(p.model.page);
            if !rect(0.0, 0.0, W, r.h / p.scale).contains(x, y) {
                // Around the installer nothing is meant by a click.
                if p.model.page != Page::Setup {
                    let _ = p.close();
                }
            } else if n > 0 && CLOSE.contains(x, y) {
                let _ = p.close();
            } else if n > 0 && STATUS.contains(x, y) {
                let _ = p.turn(Page::ALL[0]);
                let _ = p.scroll_to(0.0, p.look.motion.follow());
            } else if let Some(i) = (0..n).find(|i| cell(*i, n).contains(x, y)) {
                let _ = p.turn(Page::ALL[i]);
            } else {
                p.down = p.hit(x, y);
                if p.down.is_some() {
                    let _ = p.hover.squeeze(1.5 * p.scale, p.look.motion.feedback());
                } else if p.model.page == Page::Setup {
                    // It has no title bar to be moved by, so anywhere will do. Not the way Windows moves windows: that would
                    // begin even when the button is up again by then, and the window would hang on the pointer.
                    let (mut c, mut r) = (POINT::default(), RECT::default());
                    if GetCursorPos(&mut c).is_ok() && GetWindowRect(h, &mut r).is_ok() {
                        p.pulled = Some((POINT { x: c.x - r.left, y: c.y - r.top }, c, false));
                        SetCapture(h);
                    }
                }
            }
        }),
        // Whatever takes the pointer away ends it.
        WM_CAPTURECHANGED | WM_CANCELMODE => {
            with(|p| {
                p.pulled = None;
                if m == WM_CANCELMODE {
                    p.down = None;
                }
            });
            return DefWindowProcW(h, m, w, l);
        }
        WM_LBUTTONUP => with(|p| {
            if p.pulled.take().is_some() {
                let _ = ReleaseCapture();
                into_view(h);
                return;
            }
            let (x, y) = p.point(l);
            let _ = p.hover.squeeze(0.0, p.look.motion.feedback());
            if let Some(i) = p.down.take().filter(|i| p.hit(x, y) == Some(*i)) {
                let a = p.hits[i].act.clone();
                let _ = p.act(a);
                p.at = None;
                let _ = p.point_at(p.hit(x, y));
            }
        }),
        WM_MOUSEWHEEL => with(|p| {
            let by = (w.0 >> 16) as i16 as f32 / 120.0;
            let _ = p.point_at(None);
            // A wheel goes in steps, which take some smoothing; a touchpad is smooth already and wants to be followed.
            let on = if by.fract() == 0.0 { p.look.motion.retreat().map(|s| smooth_motion::Spring::new(s.omega * 1.2, 1.0)) } else { p.look.motion.feedback() };
            let _ = p.scroll_to(p.scroll - by * 96.0, on);
            // What is under the pointer once the list has come to rest.
            SetTimer(Some(h), T_SCROLL, 220, None);
        }),
        WM_KEYDOWN => with(|p| {
            let shift = GetKeyState(VK_SHIFT.0 as i32) < 0;
            let (i, n) = (tab(p.model.page), tabs(p.model.page));
            let _ = match VIRTUAL_KEY(w.0 as u16) {
                VK_ESCAPE if p.model.ask.is_some() => p.act(Act::Cancel),
                VK_ESCAPE if p.model.page == Page::Setup && p.model.busy.is_some() => Ok(()),
                VK_ESCAPE | VK_BACK if p.model.page.parent().is_some() => p.turn(p.model.page.parent().unwrap_or(p.model.page)),
                VK_ESCAPE => p.close(),
                VK_TAB => p.step(if shift { -1 } else { 1 }),
                VK_DOWN => p.step(1),
                VK_UP => p.step(-1),
                VK_RIGHT if n > 0 => p.turn(Page::ALL[(i + 1) % n]),
                VK_LEFT if n > 0 => p.turn(Page::ALL[(i + n - 1) % n]),
                VK_NEXT => p.scroll_to(p.scroll + p.seen * 0.8, p.look.motion.follow()),
                VK_PRIOR => p.scroll_to(p.scroll - p.seen * 0.8, p.look.motion.follow()),
                VK_RETURN | VK_SPACE => match p.tab.and_then(|t| p.hits.get(t)).map(|h| h.act.clone()) {
                    Some(a) => p.act(a),
                    None => Ok(()),
                },
                _ => Ok(()),
            };
        }),
        NEWS => with(|p| {
            let _ = p.news();
        }),
        WM_TIMER => match w.0 {
            T_LEAVE => {
                let setup = with(|p| p.model.page == Page::Setup);
                if setup || !IsWindowVisible(h).as_bool() {
                    let _ = DestroyWindow(h);
                } else {
                    let _ = ShowWindow(h, SW_HIDE);
                    SetTimer(Some(h), T_LEAVE, LINGER, None);
                }
            }
            T_AWAY => with(|p| {
                let _ = p.away();
            }),
            T_MEMORY => with(|p| {
                if pages::often(p.model.page) && p.model.busy.is_none() {
                    p.read_now();
                }
            }),
            T_LOOKS => {
                let _ = KillTimer(Some(h), T_LOOKS);
                with(|p| {
                    let _ = p.restyle();
                });
            }
            T_SCROLL => {
                let _ = KillTimer(Some(h), T_SCROLL);
                let mut c = POINT::default();
                let _ = GetCursorPos(&mut c);
                let _ = ScreenToClient(h, &mut c);
                with(|p| {
                    let (x, y) = p.point(LPARAM((c.y as u16 as isize) << 16 | c.x as u16 as isize));
                    let _ = p.point_at(p.hit(x, y));
                });
            }
            _ => {}
        },
        // Clicking elsewhere closes it. Not at once: this may come while it is in the middle of something, and would be lost.
        WM_ACTIVATE if w.0 & 0xffff == 0 => {
            let _ = PostMessageW(Some(h), LEFT, WPARAM(0), LPARAM(0));
        }
        LEFT => with(|p| {
            if !p.stays() && GetForegroundWindow() != h {
                if p.model.busy.is_none() {
                    let _ = p.close();
                } else {
                    // Windows may be asking for permission.
                    p.mind();
                }
            }
        }),
        WM_SETTINGCHANGE | WM_DWMCOLORIZATIONCOLORCHANGED => {
            SetTimer(Some(h), T_LOOKS, 300, None);
        }
        // What is under way is seen to its end; only the window comes along to the screen that is left.
        WM_DISPLAYCHANGE | WM_DPICHANGED => with(|p| {
            if p.model.page == Page::Setup || p.model.busy.is_some() {
                into_view(h);
            } else {
                let _ = p.close();
            }
        }),
        WM_CLOSE => with(|p| {
            let _ = p.close();
        }),
        WM_DESTROY => PostQuitMessage(0),
        _ => return DefWindowProcW(h, m, w, l),
    }
    LRESULT(0)
}

/// How far the shadow goes.
fn reach(scale: f32) -> i32 {
    (34.0 * scale).round() as i32
}
/// The screen it was on may be gone.
fn into_view(h: HWND) {
    unsafe {
        let (mut r, mut m) = (RECT::default(), MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() });
        if GetWindowRect(h, &mut r).is_ok() && GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut m).as_bool() {
            let w = m.rcWork;
            let _ = SetWindowPos(h, None, r.left.min(w.right - (r.right - r.left)).max(w.left), r.top.min(w.bottom - (r.bottom - r.top)).max(w.top), 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        }
    }
}
/// Where it was asked for, as the tray hands it on: "x,y,edge", the last being where the taskbar ends there.
pub fn place(word: Option<String>) -> Option<(i32, i32, i32)> {
    let mut n = word.as_deref()?.split(',').map(|n| n.parse().ok());
    let (x, y) = (n.next()??, n.next()??);
    // Whoever opens it with the keyboard is nowhere.
    Some((x, y, n.next().flatten().unwrap_or(y))).filter(|at| (at.0, at.1) != (0, 0))
}
/// Its foot and its height, clear of what was clicked in as long as that leaves it enough room.
fn clear_of(edge: Option<i32>, (foot, tall): (i32, i32), (top, bottom): (i32, i32), gap: i32) -> (i32, i32) {
    let (head, least) = (foot - tall, tall.min((bottom - top) * 45 / 100));
    match edge {
        Some(e) if e > (top + bottom) / 2 && e - gap < foot => {
            let foot = (e - gap).max(top + gap + least);
            (foot, tall.min(foot - top - gap))
        }
        Some(e) if e <= (top + bottom) / 2 && e + gap > head => {
            let head = (e + gap).min(bottom - gap - least);
            let tall = tall.min(bottom - gap - head);
            (head + tall, tall)
        }
        _ => (foot, tall),
    }
}
/// Where the middle of it goes on a screen with this much room: above what was clicked, as long as all of it can be seen, and
/// otherwise in the middle.
fn middle(at: Option<i32>, (left, right): (i32, i32), half: i32) -> i32 {
    let mid = (left + right) / 2;
    if right - left <= 2 * half { mid } else { at.unwrap_or(mid).clamp(left + half, right - half) }
}
/// Which page is open, for another program to read: `renew` of a later version.
const OPEN: PCWSTR = w!("TytoPage");
const AGAIN: &str = "--open-again";
fn mark_page(h: HWND, page: Page) {
    if let Some(i) = Page::EVERY.iter().position(|p| *p == page) {
        unsafe {
            let _ = SetPropW(h, OPEN, Some(HANDLE((i + 1) as _)));
        }
    }
}
/// After an update. A window that was open meanwhile still is the old program and shows its number, so the new one opens where
/// that is, on the same page, and takes its place.
pub fn renew() {
    let Some(h) = host::find(app::PANEL).filter(|h| unsafe { IsWindowVisible(*h).as_bool() }) else { return };
    let h = h.0 as usize;
    std::thread::spawn(move || {
        // It may be the one that fetched the update, and writes down that it did.
        std::thread::sleep(std::time::Duration::from_millis(1200));
        let h = HWND(h as _);
        let (mut r, page) = (RECT::default(), unsafe { GetPropW(h, OPEN) }.0 as usize);
        if unsafe { GetWindowRect(h, &mut r) }.is_err() {
            return;
        }
        host::post(app::PANEL, WM_CLOSE, 0);
        if host::gone(app::PANEL, 80) {
            let name = Page::EVERY.get(page.wrapping_sub(1)).map_or("", |p| p.name());
            sys::again(&[AGAIN, &format!("{},{}", r.left, r.top), "--page", name], windows::Win32::System::Threading::NORMAL_PRIORITY_CLASS);
        }
    });
}
/// `at`: where on the screen it was asked for, by a click on the icon. From anywhere else, such as the start menu, it comes in the
/// middle of the screen the pointer is on.
pub fn run(at: Option<(i32, i32, i32)>, page: Page) -> Result<()> {
    let class = if page == Page::Setup { app::INSTALL } else { app::PANEL };
    unsafe {
        if let Ok(h) = FindWindowW(class, None) {
            // One that has just been closed makes room.
            if IsWindowVisible(h).as_bool() || !host::gone(class, 10) {
                let _ = SetForegroundWindow(h);
                return Ok(());
            }
        }
        let t0 = Instant::now();
        let _queue = host::queue()?;
        let look = Look::read();
        let hi = GetModuleHandleW(None)?;
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: hi.into(), lpszClassName: class, hCursor: LoadCursorW(None, IDC_ARROW)?, ..Default::default() });
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let mut from = POINT::default();
        let _ = GetCursorPos(&mut from);
        if let Some((x, y, _)) = at {
            from = POINT { x, y };
        }
        let _ = GetMonitorInfoW(MonitorFromPoint(from, MONITOR_DEFAULTTONEAREST), &mut mi);
        let (full, free) = (mi.rcMonitor, mi.rcWork);
        // The installer is a window like any other, in the middle and on the taskbar.
        let alone = page == Page::Setup;
        let kind = if alone { WS_EX_APPWINDOW } else { WS_EX_TOOLWINDOW | WS_EX_TOPMOST };
        let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP | kind, class, &HSTRING::from(app::NAME), WS_POPUP, free.left, free.top, 10, 10, None, None, Some(hi.into()), None)?;
        let scale = GetDpiForWindow(hwnd) as f32 / 96.0 * look.size;
        // Above Smooth's bar when it runs, else just off the taskbar.
        let smooth = sys::processes().iter().any(|p| p.1.eq_ignore_ascii_case("smooth.exe"));
        let gap = |clear: f32, edge: i32, work: i32| ((clear * scale) as i32 - (edge - work).abs()).max((12.0 * scale) as i32);
        let clear = if smooth { 54.0 + if look.magnify { 16.0 } else { 0.0 } } else { 12.0 };
        let reach = reach(scale);
        let room = ((free.bottom - free.top) as f32 / scale - clear - 12.0).min(TALL);
        let w = (W * scale) as i32 + 2 * reach;
        let middle = middle(at.map(|a| a.0), (free.left, free.right), w / 2 - reach + 12);
        let bottom = if look.bottom { free.bottom - gap(clear, full.bottom, free.bottom) } else { free.top + gap(clear, full.top, free.top) + (room * scale) as i32 };
        let (bottom, tall) = clear_of(at.map(|a| a.2), (bottom, (room * scale) as i32), (free.top, free.bottom), (10.0 * scale) as i32);
        let (room, h) = (tall as f32 / scale, tall + 2 * reach);
        let (middle, bottom) = if alone { ((free.left + free.right) / 2, (free.top + free.bottom + (room * scale) as i32) / 2) } else { (middle, bottom) };
        if let Some(i) = names::owl(names::Mood::New).filter(|_| alone) {
            SendMessageW(hwnd, WM_SETICON, Some(WPARAM(ICON_BIG as usize)), Some(LPARAM(i.0 as isize)));
        }
        SetWindowPos(hwnd, None, middle - w / 2, bottom + reach - h, w, h, SWP_NOZORDER | SWP_NOACTIVATE)?;
        let again = std::env::args().skip_while(|a| a != AGAIN).nth(1);
        if let Some((x, y)) = again.as_deref().and_then(|t| t.split_once(',')).and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?))) {
            let _ = SetWindowPos(hwnd, None, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
            into_view(hwnd);
        }
        mark_page(hwnd, page);
        let yes = BOOL(1);
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_USE_HOSTBACKDROPBRUSH, &yes as *const _ as _, 4);

        let gfx = Gfx::new()?;
        gfx.shared.set_family(&look.font);
        let c = &gfx.compositor;
        let target = c.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(hwnd, true)?;
        let glass = Glass::new(&gfx, (w as f32, h as f32))?;
        glass.style(&GlassStyle::new(&gfx, if look.live { Backdrop::Live } else { Backdrop::Solid }, scale, if look.pal.dark { 1.0 } else { 0.6 })?, &look.pal)?;
        glass.set_anchor(0.5, 1.0)?;
        target.SetRoot(&glass.root)?;
        let make = || c.CreateContainerVisual();
        let (stack, view, scroller, over) = (make()?, make()?, make()?, make()?);
        let (well, head, strip) = (gfx.layer()?, gfx.layer()?, gfx.layer()?);
        let top = above(page);
        let area = (W * scale, top * scale);
        let (cell, mark) = (Frame::new(&gfx, area, 0.0, look.pal.raised)?, Frame::new(&gfx, area, 0.0, look.pal.accent)?);
        let (hover, focus) = (Frame::new(&gfx, area, 0.0, look.pal.glow)?, Frame::new(&gfx, area, 2.0 * scale, look.pal.accent)?);
        if tabs(page) > 0 {
            well.paint(W, top, scale, |p| p.fill(WELL, 12.0, look.pal.well))?;
        }
        view.SetClip(&c.CreateInsetClip()?)?;
        view.SetOffset(Vector3 { X: 0.0, Y: top * scale, Z: 0.0 })?;
        glass.content.Children()?.InsertAtTop(&stack)?;
        for v in [&well.visual.cast::<Visual>()?, &cell.visual.cast()?, &mark.visual.cast()?, &head.visual.cast()?, &view.cast()?] {
            stack.Children()?.InsertAtTop(v)?;
        }
        view.Children()?.InsertAtTop(&scroller)?;
        let slide = c.CreatePropertySet()?;
        slide.InsertScalar(h!("y"), 0.0)?;
        let down = c.CreateExpressionAnimationWithExpression(h!("Vector3(0, -p.y, 0)"))?;
        down.SetReferenceParameter(h!("p"), &slide)?;
        scroller.StartAnimation(h!("Offset"), &down)?;
        for v in [&hover.visual.cast::<Visual>()?, &strip.visual.cast()?, &over.cast()?, &focus.visual.cast()?] {
            scroller.Children()?.InsertAtTop(v)?;
        }
        let mut p = Panel {
            hwnd, gfx, scale, _target: target, glass, stack, well, cell, mark, head, view, scroller, slide, slid: Animated::new(0.0), hover, strip, over, focus, room, look,
            knobs: HashMap::new(), chips: vec![], model: Model::new(page), hits: vec![], anchor: (w as f32 / 2.0, (h - reach) as f32), scroll: 0.0, total: 0.0, seen: 0.0,
            at: None, tab: None, down: None, pulled: None, left: 0.0, news: channel(), closing: false, asked: vec![], top,
        };
        p.read_now();
        p.read_page();
        p.paint(true)?;
        let _ = p.well.visual.Opacity();
        p.glass.pop_in(p.anchor, p.look.motion.popover())?;
        PANEL.set(Some(p));
        let _ = ShowWindow(hwnd, SW_SHOW);
        with(|p| p.to_front());
        SetCoalescableTimer(Some(hwnd), T_MEMORY, 3000, None, 500);
        if std::env::var_os("TYTO_TIME").is_some() {
            let _ = std::fs::write(std::env::temp_dir().join("tyto-open.txt"), format!("{:?}", t0.elapsed()));
        }
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        PANEL.set(None);
        // The icon in the tray shows what has become of it.
        watch::tell(watch::RELOAD);
        Ok(())
    }
}

/// Paints one page into a picture, to look at it without opening anything.
#[cfg(any(feature = "shots", feature = "diag"))]
pub fn shot(page: Page, open: Option<String>, ask: Option<String>, out: &str) -> Result<()> {
    let _queue = host::queue()?;
    let look = Look::read();
    let gfx = Gfx::new()?;
    gfx.shared.set_family(&look.font);
    let mut m = Model::new(page);
    (m.open, m.ask) = (open, ask);
    if page != Page::Setup {
        let news = RefCell::new(vec![]);
        pages::read_now(&|n, keys| news.borrow_mut().push((n, keys)));
        pages::read_page(page, &|n, keys| news.borrow_mut().push((n, keys)));
        for (n, keys) in news.into_inner() {
            m.take(n);
            let pictures: Vec<_> = keys.into_iter().filter_map(|k| Some((k.clone(), Bitmap::new(names::ICON, names::ICON, names::icon(&k)?)))).collect();
            m.icons.extend(pictures);
        }
    }
    let (s, sh, pal) = (1.5, &gfx.shared, &look.pal);
    let mut plan = Ui::new(None, sh, pal);
    pages::body(&mut plan, &m);
    let (top, n) = (above(page), tabs(page));
    let h = (plan.y + top).min(2400.0);
    let (pw, ph) = ((W * s) as u32, (h * s) as u32);
    let px = gfx.offscreen(pw, ph, s, |p| {
        p.fill(p.area(), 0.0, pal.solid);
        if n > 0 {
            p.fill(WELL, 12.0, pal.well);
            p.fill(cell(tab(page), n), 9.5, pal.raised);
            p.fill(mark(cell(tab(page), n)), 1.25, pal.accent);
        }
        head(&mut Ui::new(Some(p), sh, pal), page, m.status(pal));
        p.inner(rect(0.0, top, W, h - top), |p| {
            let mut ui = Ui::new(Some(p), sh, pal);
            pages::body(&mut ui, &m);
            for (r, level) in &ui.chips {
                p.fill(rect(r.x, r.bottom() - r.h * level, r.w, r.h * level), 0.0, pal.accent);
            }
            for k in &ui.knobs {
                p.circle(k.at.cx(), k.at.cy(), k.at.w / 2.0, if k.on { pal.on_accent } else { Color::WHITE.alpha(0.86) });
            }
        });
    })?;
    let mut f = vec![];
    let size = 54 + px.len() as u32;
    f.extend(b"BM");
    for n in [size, 0, 54, 40, pw, (-(ph as i32)) as u32, 1 | 32 << 16, 0, px.len() as u32, 0, 0, 0, 0] {
        f.extend(n.to_le_bytes());
    }
    f.extend(px);
    std::fs::write(out, f).map_err(|e| Error::new(E_FAIL, e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_opens_clear_of_the_icons() {
        // A screen of 1080, a window of 640 whose foot is at 1010, icons from 929 on.
        assert_eq!(clear_of(Some(929), (1010, 640), (0, 1080), 10), (919, 640));
        // Nothing in the way, or opened from the start menu.
        assert_eq!(clear_of(Some(1032), (1010, 640), (0, 1080), 10), (1010, 640));
        assert_eq!(clear_of(None, (1010, 640), (0, 1080), 10), (1010, 640));
        // A taskbar at the top.
        assert_eq!(clear_of(Some(150), (700, 640), (48, 1080), 10), (800, 640));
        // Little room: it gets smaller, but never too small, and stays on the screen.
        for edge in 0..=720 {
            let (foot, tall) = clear_of(Some(edge), (700, 640), (0, 720), 12);
            assert!(tall >= 324 && foot - tall >= 0 && foot <= 720, "{edge}: {foot} {tall}");
        }
    }
    #[test]
    fn the_place_comes_as_words() {
        let p = |t: &str| place(Some(t.into()));
        assert_eq!((p("466,957,929"), p("466,957"), p("-20,30,40")), (Some((466, 957, 929)), Some((466, 957, 957)), Some((-20, 30, 40))));
        assert_eq!((p("0,0,0"), p("x"), p(""), place(None)), (None, None, None, None));
    }
}
