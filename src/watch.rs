//! The part that is always there: an icon in the tray, and an eye on which window comes to the front.
//!
//! It asks Windows to be told, so between two events it uses no processor time at all. It draws nothing and
//! holds no graphics device; the panel is a process of its own that ends when it closes.
use crate::sorter::{self, Kind, Sorter};
use crate::sys::{self, Handle};
use crate::telemetry::Recorder;
use crate::names::Mood;
use crate::tray::{self, Part, MUSIC_ENDED, NOTE, SOUND, TRAY};
pub use crate::tray::{replace_older, running, tell, QUIT, RELOAD};
use crate::{app, desk, gpu, health, host, music, rig, state, update, wheel};
use std::cell::RefCell;
use std::ffi::c_void;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const ENDED: u32 = WM_APP + 4;
/// The file wheel is to start again.
pub const DESK_ANEW: u32 = WM_APP + 7;
const DESK_ENDED: u32 = WM_APP + 8;
/// A look around is over; with a number, settings were changed on the way.
pub const HEALTH: u32 = WM_APP + 6;

const T_LIBRARY: usize = 2;
const T_LOOK_AGAIN: usize = 3;
const T_ALIVE: usize = 4;
const T_FRONT: usize = 5;
const T_SCREENS: usize = 6;
const T_HIDDEN: usize = 7;

/// Never slowed down: voice, sound, input devices, network and what people use while playing.
const KEEP: &[&str] = &[
    "discord", "teamspeak3", "ts3client_win64", "steam", "steamwebhelper", "razerappengine", "dsx", "superf4", "cloudflare warp", "warp-svc", "parsecd", "eartrumpet", "smooth", "tyto", "obs64",
    "gameinputredistservice", "gameinputrawinputproxy", "gameinputsvc", "nvidia overlay", "radeonsoftware",
];
/// What the makers of laptops and mice bring along: fans, keys, lights and modes hang on it.
const MAKERS: &[&str] = &[
    "asus", "armoury", "rog", "lenovo", "legion", "omen", "hpomen", "hp.omen", "msi", "dragon", "alienware", "awcc", "predator", "nitro", "acer", "gigabyte", "gcc", "aorus", "razer", "nvidia", "nvcontainer",
    "corsair", "icue", "steelseries", "lghub", "logi", "nahimic", "sonar", "realtek", "rtkaud", "xtu", "throttlestop", "msiafterburner", "rtss",
];
fn kept(name: &str) -> bool {
    KEEP.contains(&name) || MAKERS.iter().any(|m| name.starts_with(m))
}

struct Session {
    pid: u32,
    path: String,
    name: String,
    recorder: Option<Recorder>,
    quiet: Vec<(u32, u64, u32)>,
    wait: HANDLE,
    _process: Option<Handle>,
}
struct Watch {
    hwnd: HWND,
    sorter: Sorter,
    auto: bool,
    game_mode: bool,
    record: bool,
    game: Option<Session>,
    /// In front, not recognised, and maybe a game.
    maybe: Option<(u32, String)>,
    taskbar: u32,
    note: String,
    /// What needs fixing; `None` until somebody has looked.
    wrong: Option<Vec<String>>,
    mood: Mood,
    /// The process with the file wheel.
    desk: Part,
    desk_on: bool,
    /// The process that shows the music.
    music: tray::Music,
    /// Somebody wants to see nothing of it for a while.
    hidden: bool,
}
thread_local!(static WATCH: RefCell<Option<Watch>> = const { RefCell::new(None) });

/// Messages can arrive while one is being handled; those are dropped here rather than crossing each other.
fn with(f: impl FnOnce(&mut Watch)) {
    WATCH.with(|w| {
        if let Ok(mut w) = w.try_borrow_mut() {
            if let Some(w) = w.as_mut() {
                f(w)
            }
        }
    })
}

/// Lets a program take turns behind the game: lower priority, efficient clocks. Returns the old priority.
fn quiet(h: &Handle, on: Option<u32>) -> Option<u32> {
    unsafe {
        let old = GetPriorityClass(h.0);
        let class = PROCESS_CREATION_FLAGS(on.unwrap_or(BELOW_NORMAL_PRIORITY_CLASS.0));
        if old == 0 || SetPriorityClass(h.0, class).is_err() {
            return None;
        }
        let bit = if on.is_none() { PROCESS_POWER_THROTTLING_EXECUTION_SPEED } else { 0 };
        let t = PROCESS_POWER_THROTTLING_STATE { Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION, ControlMask: bit, StateMask: bit };
        let _ = SetProcessInformation(h.0, ProcessPowerThrottling, &t as *const _ as _, size_of_val(&t) as u32);
        Some(old)
    }
}
fn open(pid: u32) -> Option<Handle> {
    sys::process(pid, PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SET_INFORMATION)
}
fn quiet_others(sorter: &Sorter, game: u32, done: &mut Vec<(u32, u64, u32)>) {
    for (pid, file) in sys::processes() {
        let name = sys::stem(&file).to_lowercase();
        if pid == game || kept(&name) || done.iter().any(|d| d.0 == pid) {
            continue;
        }
        let Some(path) = sys::path_of(pid) else { continue };
        if sorter.kind(&path, sys::app_id(pid).as_deref(), 0.0) != Kind::App {
            continue;
        }
        if let Some(h) = open(pid) {
            // What already runs with less stays as it is.
            if [NORMAL_PRIORITY_CLASS.0, ABOVE_NORMAL_PRIORITY_CLASS.0].contains(&unsafe { GetPriorityClass(h.0) }) {
                if let Some(old) = quiet(&h, None) {
                    done.push((pid, sys::started(&h), old));
                }
            }
        }
    }
}
fn restore(done: &[(u32, u64, u32)]) {
    for (pid, began, old) in done {
        if let Some(h) = open(*pid).filter(|h| sys::started(h) == *began) {
            quiet(&h, Some(*old));
        }
    }
}
unsafe extern "system" fn ended(to: *mut c_void, _: bool) {
    let _ = PostMessageW(Some(HWND(to)), ENDED, WPARAM(0), LPARAM(0));
}

impl Watch {
    /// There while something plays, and never beside a game.
    fn music(&mut self) {
        self.music.go(self.hwnd, self.game.is_none() && !self.hidden);
    }
    fn hide(&mut self, on: bool) {
        self.hidden = on;
        wheel::tell(if on || self.game.is_some() { wheel::PAUSE } else { wheel::RESUME });
        self.music();
        unsafe {
            if on {
                SetTimer(Some(self.hwnd), T_HIDDEN, 3_600_000, None);
            } else {
                let _ = KillTimer(Some(self.hwnd), T_HIDDEN);
            }
        }
    }
    fn music_gone(&mut self) {
        if self.music.gone() {
            self.check(false);
        }
        self.music();
    }
    /// The file wheel draws, so it lives in a process of its own. This one waits for its end and then brings the desktop
    /// icons back, whatever has happened to it.
    fn desk(&mut self) {
        if !self.desk_on {
            self.desk.failed = 0;
            return wheel::tell(wheel::QUIT);
        }
        let was = self.desk.there();
        self.desk.start(self.hwnd);
        if !was && self.desk.there() && (self.game.is_some() || self.hidden) {
            wheel::tell(wheel::PAUSE);
        }
    }
    fn desk_gone(&mut self) {
        let failed = self.desk.gone();
        desk::show(true);
        if failed && self.desk_on {
            if self.desk.failed > 1 {
                desk::report(Some("stopped"));
            }
            self.check(false);
        }
        self.desk();
    }
    fn reload(&mut self) {
        let s = state::read();
        self.desk_on = state::on(&s, "DesktopIcons");
        self.desk();
        self.music.reload(&s);
        self.music();
        music::tell(music::RELOAD, 0);
        wheel::tell(wheel::RELOAD);
        tray::listen_for_keys(self.hwnd, !state::on(&s, tray::KEYS_OFF));
        self.sorter = Sorter::new(&s);
        self.auto = state::on(&s, "AutoSort");
        self.game_mode = state::on(&s, "GameMode");
        self.record = state::on(&s, "AutoRecord");
    }
    fn front(&mut self) {
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid)) };
        if self.game.is_some() || pid == 0 {
            return;
        }
        self.maybe = None;
        let Some(path) = sys::path_of(pid) else { return };
        let id = sys::app_id(pid);
        match self.sorter.kind(&path, id.as_deref(), 0.0) {
            Kind::Game => self.begin(pid, path, id),
            Kind::Unsure => {
                self.maybe = Some((pid, path));
                unsafe { SetTimer(Some(self.hwnd), T_LOOK_AGAIN, 20_000, None) };
            }
            _ => {}
        }
    }
    fn begin(&mut self, pid: u32, path: String, id: Option<String>) {
        let name = sorter::game_name(&path);
        // The panel leaves; nothing of ours is drawn while a game runs.
        if !cfg!(feature = "shots") {
            host::post(app::PANEL, WM_CLOSE, 0);
        }
        wheel::tell(wheel::PAUSE);
        if self.auto {
            let key = id.unwrap_or_else(|| path.clone());
            if gpu::rule(&key) == 0 {
                gpu::set_rules(&[(key, gpu::HIGH)]);
            }
        }
        let process = sys::process(pid, PROCESS_SYNCHRONIZE);
        let mut wait = HANDLE::default();
        unsafe {
            if let Some(h) = &process {
                let _ = RegisterWaitForSingleObject(&mut wait, h.0, Some(ended), Some(self.hwnd.0), INFINITE, WT_EXECUTEONLYONCE);
            }
            if wait.is_invalid() {
                // Some protected games do not let anyone wait for them.
                SetCoalescableTimer(Some(self.hwnd), T_ALIVE, 5000, None, 1000);
            }
            SetTimer(Some(self.hwnd), T_LOOK_AGAIN, 30_000, None);
        }
        let mut s = Session { pid, path, recorder: self.record.then(|| Recorder::start(&name)), name, quiet: vec![], wait, _process: process };
        if self.game_mode {
            quiet_others(&self.sorter, pid, &mut s.quiet);
        }
        self.game = Some(s);
        self.music();
    }
    fn end(&mut self) {
        let Some(s) = self.game.take() else { return };
        if !self.hidden {
            wheel::tell(wheel::RESUME);
        }
        self.music();
        unsafe {
            if !s.wait.is_invalid() {
                let _ = UnregisterWait(s.wait);
            }
            let _ = KillTimer(Some(self.hwnd), T_ALIVE);
            let _ = KillTimer(Some(self.hwnd), T_LOOK_AGAIN);
            // A launcher may have handed over to the game itself.
            SetTimer(Some(self.hwnd), T_FRONT, 1500, None);
        }
        restore(&s.quiet);
        if let Some(sum) = s.recorder.and_then(Recorder::finish) {
            // Without sensors of the card the processor has to do.
            let t = if sum.gpu_mhz > 0 { format!("{}: {} MHz, {} W, up to {}°C, {:.1} GB video memory", s.name, sum.gpu_mhz, sum.gpu_w, sum.gpu_c, sum.vram_gb) } else { format!("{}: processor at {:.1} GHz, up to {}°C", s.name, sum.cpu_ghz, sum.cpu_c) };
            self.say(&t, "Recording saved");
        }
    }
    /// Half a minute into a game, or into something that might be one.
    fn look_again(&mut self) {
        unsafe {
            let _ = KillTimer(Some(self.hwnd), T_LOOK_AGAIN);
        }
        let Some(card) = gpu::card() else { return };
        let on_card = |pid: u32| gpu::used_by_pid(&card, pid);
        if let Some(s) = &mut self.game {
            if self.game_mode {
                quiet_others(&self.sorter, s.pid, &mut s.quiet);
            }
            if self.auto && card.two && gpu::rule(&s.path) == gpu::HIGH && on_card(s.pid) < 50.0 {
                let t = format!("{} started on the {} chip this time. Close it and open it again, and it gets the {}.", s.name, rig::here().low(), rig::here().high());
                self.say(&t, "One restart needed");
            }
            return;
        }
        let Some((pid, path)) = self.maybe.take() else { return };
        if !fills_screen(pid) {
            return;
        }
        // Full screen and hungry on either chip: a game nobody has heard of.
        let mb = on_card(pid);
        if mb > 700.0 || (self.auto && mb < 50.0) {
            state::edit(|v| state::list_mut(v, "Learned").push(path.to_lowercase().into()));
            self.sorter = Sorter::new(&state::read());
            self.begin(pid, path, None);
        }
    }
    /// Looks for new games and for anything an update has put back, in a process of its own that ends right after.
    fn check(&self, start: bool) {
        if self.game.is_none() {
            sys::again(&["--check", if start { "start" } else { "now" }], BELOW_NORMAL_PRIORITY_CLASS);
        }
    }
    fn found(&mut self, changed: bool) {
        if changed {
            self.reload();
        }
        let (wrong, mood, note) = health::last();
        (self.wrong, self.mood) = (Some(wrong), mood);
        // Whoever has the panel open sees it there.
        if host::find(app::PANEL).is_none() {
            if let Some((title, text)) = note.as_deref().and_then(|n| n.split_once('\n')) {
                self.say(text, title);
            }
        }
    }
    /// The words at the icon.
    fn tip(&self) -> String {
        match self.wrong.as_deref() {
            None => "Tyto".into(),
            Some([]) => "Tyto: all good".into(),
            Some([one]) => format!("Tyto: {one}"),
            Some([one, rest @ ..]) => format!("Tyto: {one}, and {} more to fix", rest.len()),
        }
    }
    /// Shown by a posted message, outside any borrow: the shell may answer at once.
    fn say(&mut self, text: &str, title: &str) {
        self.note = format!("{title}\n{text}");
        unsafe {
            let _ = PostMessageW(Some(self.hwnd), NOTE, WPARAM(0), LPARAM(0));
        }
    }
}
fn fills_screen(pid: u32) -> bool {
    unsafe {
        let h = GetForegroundWindow();
        let (mut p, mut r) = (0, RECT::default());
        GetWindowThreadProcessId(h, Some(&mut p));
        let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetWindowRect(h, &mut r);
        let ok = GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut m).as_bool();
        let s = m.rcMonitor;
        p == pid && ok && r.left <= s.left && r.top <= s.top && r.right >= s.right && r.bottom >= s.bottom
    }
}

/// Outside any borrow: the shell may answer at once.
fn icon(h: HWND, what: NOTIFY_ICON_MESSAGE, note: Option<&str>) {
    let (mut tip, mut mood) = (app::NAME.to_string(), Mood::New);
    with(|w| (tip, mood) = (w.tip(), w.mood));
    tray::show(h, what, &tip, mood, note);
}
unsafe extern "system" fn on_front(_: HWINEVENTHOOK, _: u32, _: HWND, _: i32, _: i32, _: u32, _: u32) {
    with(|w| w.front());
}
unsafe extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        TRAY => {
            let mut hidden = false;
            with(|w| hidden = w.hidden);
            tray::clicked(h, wp, lp, hidden);
        }
        tray::HIDE => with(|w| w.hide(wp.0 != 0)),
        WM_HOTKEY => tray::again(),
        RELOAD => with(|w| {
            w.reload();
            w.check(false);
        }),
        HEALTH => {
            with(|w| w.found(wp.0 != 0));
            icon(h, NIM_MODIFY, None);
        }
        QUIT => {
            let _ = DestroyWindow(h);
        }
        ENDED => with(|w| w.end()),
        DESK_ENDED => with(|w| w.desk_gone()),
        MUSIC_ENDED => with(|w| w.music_gone()),
        SOUND => with(|w| {
            w.music.heard(wp.0 != 0);
            w.music();
        }),
        DESK_ANEW => with(|w| {
            w.desk.failed = 0;
            wheel::tell(wheel::QUIT);
            w.desk();
        }),
        NOTE => {
            let mut t = String::new();
            with(|w| t = std::mem::take(&mut w.note));
            icon(h, NIM_MODIFY, Some(&t));
        }
        // A monitor was plugged in, or the laptop taken away from it. Windows needs a moment to sort itself out.
        WM_DISPLAYCHANGE => {
            SetTimer(Some(h), T_SCREENS, 5000, None);
        }
        WM_TIMER => match wp.0 {
            T_SCREENS => {
                let _ = KillTimer(Some(h), T_SCREENS);
                with(|w| w.check(false));
            }
            T_HIDDEN => with(|w| w.hide(false)),
            T_LIBRARY => with(|w| {
                w.check(false);
                // One that has stopped gets another chance now and then.
                w.desk();
                w.music();
                if w.game.is_none() {
                    update::maybe(&state::read());
                }
            }),
            T_LOOK_AGAIN => with(|w| w.look_again()),
            T_ALIVE => with(|w| {
                if w.game.as_ref().is_some_and(|g| sys::path_of(g.pid).as_deref() != Some(&g.path)) {
                    w.end()
                }
            }),
            T_FRONT => {
                let _ = KillTimer(Some(h), T_FRONT);
                with(|w| w.front());
            }
            _ => {}
        },
        WM_QUERYENDSESSION => return LRESULT(1),
        WM_ENDSESSION if wp.0 != 0 => with(|w| w.end()),
        WM_DESTROY => {
            with(|w| w.end());
            wheel::tell(wheel::QUIT);
            music::tell(music::QUIT, 0);
            // The visualizer on its own may show the music again.
            host::post(app::OTHER, RELOAD, 0);
            icon(h, NIM_DELETE, None);
            PostQuitMessage(0);
        }
        _ => {
            let mut again = false;
            with(|w| again = m == w.taskbar);
            if again {
                icon(h, NIM_ADD, None);
            }
            return DefWindowProcW(h, m, wp, lp);
        }
    }
    LRESULT(0)
}

pub fn run() -> Result<()> {
    unsafe {
        let one = CreateMutexW(None, true, app::WATCHING)?;
        // An older version may be on its way out.
        if GetLastError() == ERROR_ALREADY_EXISTS && WaitForSingleObject(one, 3000) == WAIT_TIMEOUT {
            return Ok(());
        }
        // Always behind everything else, at efficient clocks.
        quiet(&Handle(GetCurrentProcess()), None);
        let hi = GetModuleHandleW(None)?;
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: hi.into(), lpszClassName: app::WATCH, ..Default::default() });
        let hwnd = CreateWindowExW(WS_EX_TOOLWINDOW, app::WATCH, &HSTRING::from(tray::title()), WS_POPUP, 0, 0, 0, 0, None, None, Some(hi.into()), None)?;
        let mut w = Watch {
            hwnd,
            sorter: Sorter::new(&state::read()),
            auto: false,
            game_mode: false,
            record: false,
            game: None,
            maybe: None,
            taskbar: RegisterWindowMessageW(w!("TaskbarCreated")),
            note: String::new(),
            wrong: None,
            mood: Mood::New,
            desk: Part::new("--desk", DESK_ENDED),
            desk_on: false,
            music: tray::Music::new(),
            hidden: false,
        };
        // New in 3.3, and on until somebody switches it off.
        if state::readable() && state::read().get("DesktopIcons").is_none() {
            state::set("DesktopIcons", true);
        }
        w.reload();
        w.check(true);
        if let Some((title, text)) = update::started().as_deref().and_then(|n| n.split_once('\n')) {
            w.say(text, title);
            crate::panel::renew();
        }
        WATCH.set(Some(w));
        icon(hwnd, NIM_ADD, None);
        host::post(app::OTHER, RELOAD, 0);
        SetCoalescableTimer(Some(hwnd), T_LIBRARY, 600_000, None, 60_000);
        let hook = SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, None, Some(on_front), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS);
        with(|w| w.front());
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        let _ = UnhookWinEvent(hook);
        Ok(())
    }
}
