//! The layer of Windows' desktop that carries the icons. It is only ever hidden or shown; files, their order and Windows' own
//! settings are never changed, and when Explorer starts again the icons are simply back.
use crate::{state, sys};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::{Duration, Instant};
use serde_json::{json, Value};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Registry::HKEY_CURRENT_USER;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub struct Item {
    pub path: String,
    /// Only for what is no file, like the recycle bin.
    pub name: String,
    /// Where its picture begins, in pixels of the screen.
    pub at: (i32, i32),
}
pub struct Desktop {
    pub items: Vec<Item>,
    /// How large the pictures are, in pixels.
    pub icon: i32,
    /// How far from one to the next, with its name.
    pub cell: (i32, i32),
}
/// One icon with its name as Explorer has painted it, down to the last pixel.
pub struct Photo {
    /// Where it begins, seen from the picture of the icon.
    pub from: (i32, i32),
    pub w: u32,
    pub h: u32,
    pub px: Vec<u8>,
}

pub fn class(h: HWND) -> String {
    let mut b = [0u16; 64];
    let n = unsafe { GetClassNameW(h, &mut b) } as usize;
    String::from_utf16_lossy(&b[..n])
}
/// The list with the icons. It hangs below one window or another, depending on what the wallpaper is.
pub fn layer() -> Option<HWND> {
    unsafe extern "system" fn each(h: HWND, to: LPARAM) -> BOOL {
        if let Ok(view) = FindWindowExW(Some(h), None, w!("SHELLDLL_DefView"), None) {
            if let Ok(list) = FindWindowExW(Some(view), None, w!("SysListView32"), None) {
                *(to.0 as *mut Option<HWND>) = Some(list);
                return false.into();
            }
        }
        true.into()
    }
    let mut found = None;
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut found as *mut _ as isize));
    }
    found
}
pub fn show(on: bool) -> bool {
    TURN.fetch_add(1, Relaxed);
    let Some(l) = layer() else { return false };
    unsafe {
        let _ = ShowWindow(l, if on { SW_SHOWNA } else { SW_HIDE });
        // Whatever was left halfway by a change that did not come to its end.
        if let Ok(v) = GetParent(l) {
            see(v, 255);
        }
    }
    true
}

// Windows takes a quarter of a second to paint the icons once they are to be shown, and all at once they are there. The
// window they lie in has an opacity, though: at none they are painted unseen, and then come in as softly as anything else.
static TURN: AtomicU32 = AtomicU32::new(0);
/// Which change is going on; an older one stops.
pub fn turn() -> u32 {
    TURN.load(Relaxed)
}
fn see(v: HWND, a: u8) -> bool {
    let (mut key, mut was, mut how) = (COLORREF(0), 0, LAYERED_WINDOW_ATTRIBUTES_FLAGS(0));
    unsafe {
        // Where Windows made it another way it is left alone.
        if GetLayeredWindowAttributes(v, Some(&mut key), Some(&mut was), Some(&mut how)).is_err() || how.0 & LWA_ALPHA.0 == 0 {
            return false;
        }
        was == a || SetLayeredWindowAttributes(v, key, a, how).is_ok()
    }
}
/// Has the icons painted without anybody seeing it. False where that cannot be done; nothing has changed then.
pub fn prepare() -> bool {
    TURN.fetch_add(1, Relaxed);
    let Some((l, v)) = layer().and_then(|l| Some((l, unsafe { GetParent(l) }.ok()?))) else { return false };
    if !see(v, 0) {
        return false;
    }
    unsafe {
        let _ = ShowWindow(l, SW_SHOWNA);
        let _ = RedrawWindow(Some(l), None, None, RDW_INVALIDATE | RDW_ALLCHILDREN);
    }
    true
}
/// Brings the icons in over some time, a little with every picture of the screen, and says when it is done.
pub fn melt(time: Duration, done: impl FnOnce(u32) + Send + 'static) {
    let turn = TURN.fetch_add(1, Relaxed) + 1;
    std::thread::spawn(move || {
        let v = layer().and_then(|l| unsafe { GetParent(l) }.ok());
        let t0 = Instant::now();
        while let Some(v) = v {
            let k = (t0.elapsed().as_secs_f32() / time.as_secs_f32().max(0.001)).min(1.0);
            if TURN.load(Relaxed) != turn || !see(v, (k * 255.0).round() as u8) || k >= 1.0 {
                break;
            }
            if unsafe { DwmFlush() }.is_err() {
                std::thread::sleep(Duration::from_millis(4));
            }
        }
        done(turn);
    });
}
/// "Show desktop icons" in Windows' own menu is off, so there is nothing to show.
pub fn off_in_windows() -> bool {
    sys::number(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced", "HideIcons") == Some(1)
}

/// The picture begins a little below the top of its place.
const ABOVE: f32 = 5.0;
/// Takes the icons off the layer they are painted on, which has nothing but them on it. They must be showing. An empty
/// answer where that layer is made in another way.
pub fn photos(d: &Desktop) -> Vec<(String, Photo)> {
    let Some(l) = layer().filter(|l| unsafe { IsWindowVisible(*l) }.as_bool()) else { return vec![] };
    let (w, h) = (d.cell.0.clamp(d.icon, 1024), d.cell.1.clamp(d.icon, 1024) + 8);
    let mut out = vec![];
    unsafe {
        let mut o = RECT::default();
        let _ = GetWindowRect(l, &mut o);
        let from = GetDC(Some(l));
        let to = CreateCompatibleDC(None);
        let info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut bits = std::ptr::null_mut();
        if let Ok(b) = CreateDIBSection(Some(to), &info, DIB_RGB_COLORS, &mut bits, None, 0) {
            let old = SelectObject(to, b.into());
            for i in &d.items {
                let (x, y) = (i.at.0 - (w - d.icon) / 2, i.at.1 - 8);
                if BitBlt(to, 0, 0, w, h, Some(from), x - o.left, y - o.top, SRCCOPY).is_err() {
                    continue;
                }
                let _ = GdiFlush();
                if let Some((at, (w, h), px)) = crop(std::slice::from_raw_parts(bits as *const u8, (w * h * 4) as usize), w as usize) {
                    out.push((i.path.clone(), Photo { from: (x + at.0 as i32 - i.at.0, y + at.1 as i32 - i.at.1), w: w as u32, h: h as u32, px }));
                }
            }
            SelectObject(to, old);
            let _ = DeleteObject(b.into());
        }
        let _ = DeleteDC(to);
        ReleaseDC(Some(l), from);
    }
    out
}
/// The part with something on it. `None` for nothing at all, and for a layer that does not say what can be seen through.
fn crop(b: &[u8], w: usize) -> Option<((usize, usize), (usize, usize), Vec<u8>)> {
    let p = b.as_chunks::<4>().0;
    let on = |i: usize| p[i][3] != 0;
    let clear = p.iter().filter(|p| p[3] == 0);
    if clear.clone().any(|p| p[..3] != [0; 3]) || clear.count() * 8 < p.len() {
        return None;
    }
    let h = p.len() / w;
    let top = (0..h).find(|y| (0..w).any(|x| on(y * w + x)))?;
    let bottom = (0..h).rfind(|y| (0..w).any(|x| on(y * w + x)))? + 1;
    let left = (0..w).find(|x| (top..bottom).any(|y| on(y * w + x)))?;
    let right = (0..w).rfind(|x| (top..bottom).any(|y| on(y * w + x)))? + 1;
    let px = (top..bottom).flat_map(|y| &b[(y * w + left) * 4..(y * w + right) * 4]).copied().collect();
    Some(((left, top), (right - left, bottom - top), px))
}

/// What is on the desktop, and where. Explorer is asked, so this does not belong on a thread that draws.
pub fn read() -> Result<Desktop> {
    unsafe {
        let all: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_LOCAL_SERVER)?;
        let (none, mut h) = (VARIANT::default(), 0);
        let desk = all.FindWindowSW(&VARIANT::from(0i32), &none, SWC_DESKTOP, &mut h, SWFO_NEEDDISPATCH)?;
        let browser: IShellBrowser = desk.cast::<IServiceProvider>()?.QueryService(&SID_STopLevelBrowser)?;
        let view: IFolderView2 = browser.QueryActiveShellView()?.cast()?;
        let (mut mode, mut icon) = (FOLDERVIEWMODE::default(), 0);
        view.GetViewModeAndIconSize(&mut mode, &mut icon)?;
        let mut o = POINT::default();
        if let Some(l) = layer() {
            let mut r = RECT::default();
            let _ = GetWindowRect(l, &mut r);
            o = POINT { x: r.left, y: r.top };
        }
        let mut cell = POINT::default();
        view.GetSpacing(&mut cell)?;
        let above = (ABOVE * layer().map_or(96, |l| GetDpiForWindow(l)) as f32 / 96.0).round() as i32;
        let mut items = vec![];
        for i in 0..view.ItemCount(SVGIO_ALLVIEW)? {
            let one = || -> Result<Item> {
                let id = view.Item(i)?;
                let at = view.GetItemPosition(id);
                CoTaskMemFree(Some(id as _));
                let (at, it) = (at?, view.GetItem::<IShellItem>(i)?);
                let path = sys::from_pwstr(it.GetDisplayName(SIGDN_DESKTOPABSOLUTEPARSING)?);
                let name = if path.starts_with("::") { sys::from_pwstr(it.GetDisplayName(SIGDN_NORMALDISPLAY)?) } else { String::new() };
                Ok(Item { path, name, at: (at.x + o.x, at.y + o.y + above) })
            };
            items.extend(one());
        }
        // The way it is read: down one column, then the next.
        items.sort_by_key(|i| i.at);
        Ok(Desktop { items, icon, cell: (cell.x, cell.y) })
    }
}
/// What Win + D does: all windows out of the way, or back again. Smooth's bar has the same name as the taskbar of Windows, and
/// the official ways reach the first of that name, so Explorer's own is looked up.
pub fn toggle_windows() -> bool {
    const SHOW_DESKTOP: usize = 407;
    let mut after = None;
    unsafe {
        // Windows that come and go meanwhile may lead back to where it began.
        for _ in 0..16 {
            let Ok(h) = FindWindowExW(None, after, w!("Shell_TrayWnd"), None) else { break };
            let mut pid = 0;
            GetWindowThreadProcessId(h, Some(&mut pid));
            if sys::path_of(pid).is_some_and(|p| sys::stem(&p).eq_ignore_ascii_case("explorer")) {
                return PostMessageW(Some(h), WM_COMMAND, WPARAM(SHOW_DESKTOP), LPARAM(0)).is_ok();
            }
            after = Some(h);
        }
    }
    false
}
/// The windows that lie on the desktop.
pub fn covers() -> Vec<RECT> {
    unsafe extern "system" fn each(h: HWND, to: LPARAM) -> BOOL {
        let ex = WINDOW_EX_STYLE(GetWindowLongW(h, GWL_EXSTYLE) as u32);
        if !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() || ex.0 & (WS_EX_TRANSPARENT.0 | WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0) != 0 || ["Progman", "WorkerW", "Shell_TrayWnd"].contains(&class(h).as_str()) {
            return true.into();
        }
        let mut hidden = 0u32;
        let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut hidden as *mut _ as _, 4);
        let mut r = RECT::default();
        if hidden == 0 && GetWindowRect(h, &mut r).is_ok() && r.right > r.left {
            (*(to.0 as *mut Vec<RECT>)).push(r);
        }
        true.into()
    }
    let mut all = vec![];
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut all as *mut _ as isize));
    }
    all
}
pub fn covered(all: &[RECT], (x, y): (i32, i32)) -> bool {
    all.iter().any(|r| x >= r.left && x < r.right && y >= r.top && y < r.bottom)
}
/// Whether something has the whole screen for itself; its edges are its own then.
pub fn full_screen() -> bool {
    unsafe {
        let h = GetForegroundWindow();
        if h.is_invalid() || ["Progman", "WorkerW"].contains(&class(h).as_str()) {
            return false;
        }
        let mut r = RECT::default();
        let _ = GetWindowRect(h, &mut r);
        r.left <= 0 && r.top <= 0 && r.right >= GetSystemMetrics(SM_CXSCREEN) && r.bottom >= GetSystemMetrics(SM_CYSCREEN) && GetWindowLongW(h, GWL_STYLE) as u32 & WS_CAPTION.0 != WS_CAPTION.0
    }
}

// ---- What goes wrong here is told to the part that looks around ----
fn file() -> std::path::PathBuf {
    state::dir().join("desk.json")
}
pub fn trouble() -> Option<String> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(file()).ok()?).ok()?;
    v["Trouble"].as_str().map(Into::into)
}
/// Returns whether that is news.
pub fn report(what: Option<&str>) -> bool {
    if trouble().as_deref() == what {
        return false;
    }
    let _ = std::fs::create_dir_all(state::dir());
    let _ = std::fs::write(file(), json!({ "Trouble": what }).to_string());
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_icon_is_kept() {
        // Five wide, four high, with something at 2,1 and 3,2.
        let mut b = vec![0u8; 5 * 4 * 4];
        b[(5 + 2) * 4..][..4].copy_from_slice(&[1, 2, 3, 255]);
        b[(10 + 3) * 4..][..4].copy_from_slice(&[4, 5, 6, 90]);
        let (at, size, px) = crop(&b, 5).unwrap();
        assert_eq!((at, size, px), ((2, 1), (2, 2), vec![1, 2, 3, 255, 0, 0, 0, 0, 0, 0, 0, 0, 4, 5, 6, 90]));
        assert!(crop(&[0; 80], 5).is_none(), "nothing there");
        b[0] = 9;
        assert!(crop(&b, 5).is_none(), "colour without opacity");
        assert!(crop(&[255; 80], 5).is_none(), "with the wallpaper");
    }
}
