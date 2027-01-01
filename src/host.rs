//! What every part with a window of its own needs from Windows.
use windows::core::*;
use windows::System::DispatcherQueueController;
use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Threading::*;
use windows::Win32::System::WinRT::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Builds for testing keep out of the way of the one in use.
pub const fn own(real: PCWSTR, test: PCWSTR) -> PCWSTR {
    if cfg!(feature = "shots") { test } else { real }
}
/// Compositor objects need a queue on their thread for as long as they live.
pub fn queue() -> Result<DispatcherQueueController> {
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        CreateDispatcherQueueController(DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA })
    }
}
/// For windows that only show something.
pub unsafe extern "system" fn plain(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    DefWindowProcW(h, m, w, l)
}
/// Smooth tells nobody when its settings change, and a new wallpaper may come without a word too. But Windows says when a
/// file in their folders changes. Costs nothing until then.
pub fn watch_files(tell: fn()) {
    static TELL: std::sync::OnceLock<fn()> = std::sync::OnceLock::new();
    let _ = TELL.set(tell);
    unsafe extern "system" fn changed(on: *mut core::ffi::c_void, _: bool) {
        let _ = FindNextChangeNotification(HANDLE(on));
        if let Some(tell) = TELL.get() {
            tell();
        }
    }
    for file in [crate::look::config(), crate::look::themes().join("x")] {
        let Some(dir) = file.parent().map(HSTRING::from) else { continue };
        unsafe {
            if let Ok(on) = FindFirstChangeNotificationW(&dir, false, FILE_NOTIFY_CHANGE_LAST_WRITE | FILE_NOTIFY_CHANGE_FILE_NAME) {
                let mut wait = HANDLE::default();
                let _ = RegisterWaitForSingleObject(&mut wait, on, Some(changed), Some(on.0), INFINITE, WT_EXECUTEDEFAULT);
            }
        }
    }
}
/// A part does not outlive whoever has started it: nobody would be left who could end it or bring it back. The number of that
/// process comes as the second word. `end`: how it is asked to; it gets a moment for that.
pub fn end_with_parent(end: fn()) {
    let Some(pid) = std::env::args().nth(2).and_then(|n| n.parse().ok()) else { return };
    // Held until the end of this process.
    let h = match unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, pid) } {
        Ok(h) => h.0 as usize,
        // Gone before this one could look. Nothing has been made yet, so nothing is left behind.
        Err(e) if e.code() == ERROR_INVALID_PARAMETER.to_hresult() => std::process::exit(0),
        Err(_) => return,
    };
    let _ = std::thread::Builder::new().name("parent".into()).stack_size(64 * 1024).spawn(move || unsafe {
        if WaitForSingleObject(HANDLE(h as _), INFINITE) == WAIT_OBJECT_0 {
            end();
            std::thread::sleep(std::time::Duration::from_secs(4));
            let _ = TerminateProcess(GetCurrentProcess(), 0);
        }
    });
}
/// The window of a part, if it is there.
pub fn find(class: PCWSTR) -> Option<HWND> {
    unsafe { FindWindowW(class, None).ok() }
}
pub fn post(class: PCWSTR, m: u32, n: usize) {
    if let Some(h) = find(class) {
        unsafe {
            let _ = PostMessageW(Some(h), m, WPARAM(n), LPARAM(0));
        }
    }
}
/// Waits until a part is gone; not for ever.
pub fn gone(class: PCWSTR, tenths: u32) -> bool {
    (0..tenths).any(|_| find(class).is_none() || { std::thread::sleep(std::time::Duration::from_millis(100)); false })
}