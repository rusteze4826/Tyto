//! The icon in the tray, and the parts that run beside it in processes of their own.
use crate::names::{self, Mood};
use crate::{app, fault, host, media, music, state, sys};
use std::ffi::c_void;
use std::process::Child;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// The settings have changed; read them again.
pub const RELOAD: u32 = WM_APP + 1;
pub const QUIT: u32 = WM_APP + 2;
pub const TRAY: u32 = WM_APP + 3;
/// Something waits to be said at the icon.
pub const NOTE: u32 = WM_APP + 5;
/// Something has begun to play (1), or nothing does any more (0).
pub const SOUND: u32 = WM_APP + 9;
pub const MUSIC_ENDED: u32 = WM_APP + 10;

/// The name of the window tells which version is in the tray.
pub fn title() -> String {
    format!("{} {}", app::NAME, app::VERSION)
}
pub fn running() -> Option<HWND> {
    host::find(app::WATCH)
}
pub fn tell(m: u32) {
    host::post(app::WATCH, m, 0);
}
/// What the window in the tray is called, if there is one.
pub fn version() -> Option<String> {
    let mut t = [0u16; 64];
    let n = unsafe { GetWindowTextW(running()?, &mut t) } as usize;
    Some(sys::text(&t[..n]))
}
/// A version from before an update is still in the tray: it makes room, and the caller starts this one.
pub fn replace_older() {
    if version().is_some_and(|v| v != title()) {
        tell(QUIT);
        host::gone(app::WATCH, 30);
    }
}

// ---- The icon ----
fn copy(to: &mut [u16], s: &str) {
    let w: Vec<u16> = s.encode_utf16().take(to.len() - 1).collect();
    to[..w.len()].copy_from_slice(&w);
}
/// `note`: a title and a text, with a line break between them.
pub fn show(hwnd: HWND, what: NOTIFY_ICON_MESSAGE, tip: &str, mood: Mood, note: Option<&str>) {
    unsafe {
        let own = names::owl(mood).filter(|_| what != NIM_DELETE);
        let icon = own.or_else(|| LoadIconW(None, IDI_APPLICATION).ok()).unwrap_or_default();
        let mut n = NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: hwnd, uID: 1, uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP, uCallbackMessage: TRAY, hIcon: icon, ..Default::default() };
        copy(&mut n.szTip, tip);
        if let Some((title, text)) = note.and_then(|n| n.split_once('\n')) {
            n.uFlags |= NIF_INFO;
            n.dwInfoFlags = NIIF_USER | NIIF_NOSOUND | NIIF_RESPECT_QUIET_TIME;
            copy(&mut n.szInfoTitle, title);
            copy(&mut n.szInfo, text);
        }
        let _ = Shell_NotifyIconW(what, &n);
        if what == NIM_ADD {
            n.Anonymous.uVersion = NOTIFYICON_VERSION_4;
            let _ = Shell_NotifyIconW(NIM_SETVERSION, &n);
        }
        // The shell keeps a copy.
        if let Some(i) = own {
            let _ = DestroyIcon(i);
        }
    }
}
/// Starts the panel, or closes the one that is open.
fn toggle_panel(x: i32, y: i32) {
    if host::find(app::PANEL).is_some() {
        return host::post(app::PANEL, WM_CLOSE, 0);
    }
    sys::again(&["--at", &format!("{x},{y}")], NORMAL_PRIORITY_CLASS);
}
fn menu(hwnd: HWND, x: i32, y: i32, resting: bool) {
    unsafe {
        let Ok(m) = CreatePopupMenu() else { return };
        let _ = AppendMenuW(m, MF_STRING, 1, &HSTRING::from(format!("Open {}", app::NAME)));
        let _ = AppendMenuW(m, MF_STRING, 3, if resting { w!("Show everything again") } else { w!("Hide everything for an hour") });
        let _ = AppendMenuW(m, MF_SEPARATOR, 0, None);
        let _ = AppendMenuW(m, MF_STRING, 4, &HSTRING::from(format!("Restart\t{KEYS}")));
        let _ = AppendMenuW(m, MF_STRING, 2, w!("Quit"));
        let _ = SetForegroundWindow(hwnd);
        // Over the middle of the icon, not off to one side of it; Windows keeps it on the screen.
        let picked = TrackPopupMenu(m, TPM_RETURNCMD | TPM_NONOTIFY | TPM_CENTERALIGN | TPM_BOTTOMALIGN, x, y, None, hwnd, None);
        // Without another message Windows may keep the menu, and with it the pointer, until the next click.
        let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(m);
        match picked.0 {
            1 => toggle_panel(x, y),
            2 => {
                let _ = DestroyWindow(hwnd);
            }
            3 => {
                let _ = PostMessageW(Some(hwnd), HIDE, WPARAM(!resting as usize), LPARAM(0));
            }
            4 => again(),
            _ => {}
        }
    }
}

// ---- When something has gone wrong ----
/// Everything of ours hides (1) or comes back (0).
pub const HIDE: u32 = WM_APP + 11;
/// Restarts it from anywhere, also with a pointer that no longer does what it should.
pub const KEYS: &str = "Ctrl+Alt+Shift+T";
pub const KEYS_OFF: &str = "NoRestartKeys";
const HOTKEY: i32 = 7;
pub fn listen_for_keys(h: HWND, on: bool) {
    use windows::Win32::UI::Input::KeyboardAndMouse::*;
    unsafe {
        let _ = UnregisterHotKey(Some(h), HOTKEY);
        if on {
            let _ = RegisterHotKey(Some(h), HOTKEY, MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT, b'T' as u32);
        }
    }
}
/// Starts everything anew. A process of its own does it, since this one may be what has to go.
pub fn again() {
    crate::hand::free_pointer();
    sys::again(&["--again"], NORMAL_PRIORITY_CLASS);
}
/// That process: asks all others of ours to end, ends those that do not, and begins again.
pub fn begin_again() {
    crate::hand::free_pointer();
    let (own, me) = (sys::exe(), std::process::id());
    let others = || -> Vec<u32> { sys::processes().into_iter().map(|p| p.0).filter(|p| *p != me && sys::path_of(*p).is_some_and(|x| x.eq_ignore_ascii_case(&own))).collect() };
    tell(QUIT);
    host::post(app::PANEL, WM_CLOSE, 0);
    for _ in 0..25 {
        if others().is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    for p in others() {
        if let Some(h) = sys::process(p, PROCESS_TERMINATE) {
            unsafe {
                let _ = TerminateProcess(h.0, 0);
            }
        }
    }
    // Whoever hid them can no longer bring them back.
    crate::desk::show(true);
    crate::hand::free_pointer();
    fault::log("everything starts anew");
    sys::again(&["--watch"], NORMAL_PRIORITY_CLASS);
}
/// What was done to the icon.
pub fn clicked(h: HWND, wp: WPARAM, lp: LPARAM, resting: bool) {
    // Version 4 sends the event in the low word and the place in the other parameter.
    let (event, x, y) = (lp.0 as u32 & 0xffff, wp.0 as i16 as i32, (wp.0 >> 16) as i16 as i32);
    match event {
        WM_CONTEXTMENU => menu(h, x, y, resting),
        // NIN_SELECT and NIN_KEYSELECT.
        0x400 | 0x401 => toggle_panel(x, y),
        _ => {}
    }
}

// ---- Parts ----
/// A part in a process of its own whose end is reported.
pub struct Part {
    word: &'static str,
    ended: u32,
    now: Option<(Child, HANDLE, Instant)>,
    /// How often it has ended badly.
    pub failed: u32,
    /// Not before.
    wait: Option<Instant>,
}
/// So long after it has failed one time after the other it gets another chance.
const REST: Duration = Duration::from_secs(300);
unsafe extern "system" fn over(to: *mut c_void, _: bool) {
    // The number of a window has 32 bits; the message sits above them.
    let n = to as usize;
    let _ = PostMessageW(Some(HWND((n & 0xffff_ffff) as _)), (n >> 32) as u32, WPARAM(0), LPARAM(0));
}
impl Part {
    pub const fn new(word: &'static str, ended: u32) -> Part {
        Part { word, ended, now: None, failed: 0, wait: None }
    }
    pub fn there(&self) -> bool {
        self.now.is_some()
    }
    pub fn start(&mut self, to: HWND) {
        use std::os::windows::{io::AsRawHandle, process::CommandExt};
        if self.there() || self.failed > 1 && self.wait.is_some_and(|t| Instant::now() < t) {
            return;
        }
        let Ok(child) = std::process::Command::new(sys::exe()).args([self.word, &std::process::id().to_string()]).creation_flags(NORMAL_PRIORITY_CLASS.0).spawn() else { return };
        let mut wait = HANDLE::default();
        let name = (to.0 as usize & 0xffff_ffff) | (self.ended as usize) << 32;
        unsafe {
            let _ = RegisterWaitForSingleObject(&mut wait, HANDLE(child.as_raw_handle()), Some(over), Some(name as _), INFINITE, WT_EXECUTEONLYONCE);
        }
        fault::log(&format!("starts {}", self.word));
        self.now = Some((child, wait, Instant::now()));
    }
    /// It has ended. Returns whether it was not meant to.
    pub fn gone(&mut self) -> bool {
        let Some((mut child, wait, since)) = self.now.take() else { return false };
        unsafe {
            let _ = UnregisterWait(wait);
        }
        let end = child.wait().ok().and_then(|s| s.code()).unwrap_or(-1);
        fault::log(&format!("{} has ended after {} s with {end:#x}", self.word, since.elapsed().as_secs()));
        if end != 0 {
            // One that ran well for a while gets another chance.
            self.failed = if since.elapsed().as_secs() > 600 { 1 } else { self.failed + 1 };
            // Longer each time, up to an hour.
            self.wait = Some(Instant::now() + REST * (1 << (self.failed.saturating_sub(2)).min(4)).min(12));
            fault::note(&format!("{} ended", self.word.trim_start_matches('-')), &format!("{end:#010x}"), true);
            if cfg!(feature = "diag") {
                sys::again(&["--report"], BELOW_NORMAL_PRIORITY_CLASS);
            }
        }
        end != 0
    }
}
/// The part that shows the music. It is there only while something plays, and ends by itself some time after.
pub struct Music {
    part: Part,
    on: bool,
    sound: bool,
    /// Windows is asked to tell about players.
    hearing: bool,
}
impl Music {
    pub const fn new() -> Music {
        Music { part: Part::new("--music", MUSIC_ENDED), on: false, sound: false, hearing: false }
    }
    pub fn reload(&mut self, st: &serde_json::Value) {
        // Without the light, the player and the bar there is nothing for the whole screen either.
        let is = |i: usize| state::unless_off(st, music::SWITCHES[i]);
        let on = is(0) && is(4) || is(1) || is(3);
        if on != std::mem::replace(&mut self.on, on) {
            self.part.failed = 0;
        }
    }
    #[allow(dead_code)]
    pub fn there(&self) -> bool {
        self.part.there()
    }
    pub fn heard(&mut self, on: bool) {
        self.sound = on;
    }
    /// `may`: nothing speaks against it, such as a game.
    pub fn go(&mut self, to: HWND, may: bool) {
        if self.on && !std::mem::replace(&mut self.hearing, true) {
            let h = to.0 as usize;
            media::notice(move |on| unsafe {
                let _ = PostMessageW(Some(HWND(h as _)), SOUND, WPARAM(on as usize), LPARAM(0));
            });
        }
        if !self.on || !may {
            return music::tell(music::QUIT, 0);
        }
        if self.sound {
            self.part.start(to);
        }
    }
    pub fn gone(&mut self) -> bool {
        self.part.gone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_window_and_a_message_fit_into_one_pointer() {
        let p = Part::new("--x", MUSIC_ENDED);
        let n = (0x00a1_b2c3usize & 0xffff_ffff) | (p.ended as usize) << 32;
        assert_eq!((n & 0xffff_ffff, (n >> 32) as u32), (0x00a1_b2c3, MUSIC_ENDED));
    }
}
