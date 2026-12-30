//! What may take the pointer, and what makes sure that it always gets it back.
//!
//! A window that waits for the pointer is only ever as large as the part it stands for. Should Windows refuse to shape it, it
//! covers a little more than it has to, never the screen. And while one of some size is there, a second thread asks now and
//! then whether the one that answers for it still does. If not, this process ends at once, and with it everything that lies in
//! the way; whoever has started it starts it again.
use crate::fault;
use std::cell::Cell;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Threading::{GetCurrentProcess, TerminateProcess};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// A piece of the screen, in its pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub at: RECT,
    pub round: bool,
}
impl Part {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Part {
        Part { at: RECT { left: x, top: y, right: x + w, bottom: y + h }, round: false }
    }
    pub fn circle(x: f32, y: f32, r: f32) -> Part {
        Part { round: true, ..Part::new((x - r) as i32, (y - r) as i32, (2.0 * r) as i32, (2.0 * r) as i32) }
    }
}
/// How a process ends that no longer answered.
pub const STUCK: u32 = 0x5459_0001;

pub struct Hand {
    pub hwnd: HWND,
    now: Cell<Option<Part>>,
    guard: Guard,
}
impl Hand {
    /// `kind`: what the window is like; it is created out of sight and without a size.
    pub fn new(class: PCWSTR, title: &str, kind: WINDOW_EX_STYLE, of: HINSTANCE) -> Result<Hand> {
        let hwnd = unsafe { CreateWindowExW(kind, class, &HSTRING::from(title), WS_POPUP, 0, 0, 1, 1, None, None, Some(of), None)? };
        Ok(Hand { hwnd, now: Cell::new(None), guard: Guard::new(hwnd) })
    }
    /// Takes the pointer there and nowhere else, or nowhere at all. `large`: somebody would miss what lies below it.
    pub fn reach(&self, part: Option<Part>, large: bool) {
        self.guard.watch(large && part.is_some());
        if part == self.now.get() && (part.is_none() || unsafe { IsWindowVisible(self.hwnd) }.as_bool()) {
            return;
        }
        self.now.set(part);
        unsafe {
            let Some(p) = part else {
                self.let_go();
                let _ = ShowWindow(self.hwnd, SW_HIDE);
                return;
            };
            let (w, h) = (p.at.right - p.at.left, p.at.bottom - p.at.top);
            // The shape first: until the window has followed it takes less than it will, not more.
            let shape = if p.round { CreateEllipticRgn(0, 0, w, h) } else { CreateRectRgn(0, 0, w, h) };
            if SetWindowRgn(self.hwnd, Some(shape), false) == 0 {
                let _ = DeleteObject(shape.into());
            }
            if let Err(e) = SetWindowPos(self.hwnd, Some(HWND_TOPMOST), p.at.left, p.at.top, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW) {
                // Better nothing than something at the wrong place.
                fault::note("pointer", &format!("{:#010x}", e.code().0), false);
                let _ = ShowWindow(self.hwnd, SW_HIDE);
                self.now.set(None);
            }
        }
    }
    /// Lets a button that is held go, if it was held here.
    pub fn let_go(&self) {
        unsafe {
            if GetCapture() == self.hwnd {
                let _ = ReleaseCapture();
            }
        }
    }
}
impl Drop for Hand {
    fn drop(&mut self) {
        self.guard.watch(false);
        self.let_go();
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}
/// Where on the screen a message of the mouse means.
pub fn point(h: HWND, l: LPARAM) -> POINT {
    let mut r = RECT::default();
    unsafe {
        let _ = GetWindowRect(h, &mut r);
    }
    POINT { x: r.left + l.0 as i16 as i32, y: r.top + (l.0 >> 16) as i16 as i32 }
}
/// Whether any button is down, whichever Windows was told to be the first.
pub fn pressed() -> bool {
    [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON].iter().any(|k| unsafe { GetAsyncKeyState(k.0 as i32) } < 0)
}
/// Gives the pointer back whatever may have become of it: free to go anywhere, and as Windows draws it.
pub fn free_pointer() {
    unsafe {
        let _ = ClipCursor(None);
        let _ = SystemParametersInfoW(SPI_SETCURSORS, 0, None, Default::default());
    }
}

/// Sleeps as long as there is nothing to look after.
struct Guard(Arc<(Mutex<Watch>, Condvar)>);
#[derive(Default)]
struct Watch {
    on: bool,
    over: bool,
}
const EVERY: Duration = Duration::from_millis(1000);
/// It takes two of these in a row: a computer that wakes up has lost some time as well.
const PATIENCE: u32 = 1800;
impl Guard {
    fn new(hwnd: HWND) -> Guard {
        let all = Arc::new((Mutex::new(Watch::default()), Condvar::new()));
        let (own, h) = (all.clone(), hwnd.0 as usize);
        let _ = std::thread::Builder::new().name("guard".into()).stack_size(64 * 1024).spawn(move || {
            let mut missed = 0;
            loop {
                {
                    let Ok(w) = own.0.lock() else { return };
                    let Ok(w) = own.1.wait_while(w, |w| !w.on && !w.over) else { return };
                    let Ok((w, _)) = own.1.wait_timeout_while(w, EVERY, |w| w.on && !w.over) else { return };
                    if w.over {
                        return;
                    }
                    if !w.on {
                        missed = 0;
                        continue;
                    }
                }
                let there = unsafe { SendMessageTimeoutW(HWND(h as _), WM_NULL, WPARAM(0), LPARAM(0), SMTO_BLOCK, PATIENCE, None) };
                if there.0 != 0 || !unsafe { IsWindow(Some(HWND(h as _))) }.as_bool() {
                    missed = 0;
                    continue;
                }
                missed += 1;
                if missed > 1 {
                    fault::note("pointer", "no answer, so it was let go", false);
                    free_pointer();
                    unsafe {
                        let _ = TerminateProcess(GetCurrentProcess(), STUCK);
                    }
                }
            }
        });
        Guard(all)
    }
    fn watch(&self, on: bool) {
        if let Ok(mut w) = self.0 .0.lock() {
            if std::mem::replace(&mut w.on, on) != on {
                self.0 .1.notify_all();
            }
        }
    }
}
impl Drop for Guard {
    fn drop(&mut self) {
        if let Ok(mut w) = self.0 .0.lock() {
            w.over = true;
        }
        self.0 .1.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_window_is_as_large_as_its_part() {
        let hi = unsafe { windows::Win32::System::LibraryLoader::GetModuleHandleW(None) }.unwrap();
        let class = w!("TytoTestHand");
        unsafe { RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(crate::host::plain), hInstance: hi.into(), lpszClassName: class, ..Default::default() }) };
        // Far off any screen, so that nobody is bothered.
        let h = Hand::new(class, "", WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, hi.into()).unwrap();
        let is = || unsafe {
            let mut r = RECT::default();
            GetWindowRect(h.hwnd, &mut r).unwrap();
            (IsWindowVisible(h.hwnd).as_bool(), r)
        };
        assert!(!is().0);
        let p = Part::new(-20000, -20000, 7, 900);
        h.reach(Some(p), false);
        assert_eq!(is(), (true, p.at));
        let c = Part::circle(-20000.0, -20000.0, 150.0);
        h.reach(Some(c), true);
        assert_eq!(is(), (true, c.at));
        assert_eq!(point(h.hwnd, LPARAM(((5u32 << 16) | 0xfffe) as isize)), POINT { x: c.at.left - 2, y: c.at.top + 5 });
        h.reach(None, false);
        assert!(!is().0);
        h.reach(Some(c), true);
        assert!(is().0, "comes back at the same place");
    }
}
