//! Closes programs and opens them again, so that they pick their graphics chip anew.
//!
//! A program is bound to a chip from its first picture on, and nothing in Windows can change that while it runs. It is
//! asked to close the way Windows asks at sign-out, so there is time to save. One that refuses is left alone; nothing here
//! ever ends a program by force. Windows' own Restart Manager is not used: in a test it closed a program
//! that had refused.
use crate::sys::{self, Handle};
use std::path::Path;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Returns how many came back, and the names of those that did not close or did not open.
pub fn all(who: &[(u32, String)]) -> (usize, Vec<String>) {
    let gone: Vec<bool> = std::thread::scope(|s| {
        let jobs: Vec<_> = who.iter().map(|(pid, _)| s.spawn(|| one(*pid))).collect();
        jobs.into_iter().map(|j| j.join().unwrap_or(false)).collect()
    });
    let mut left: Vec<String> = who.iter().zip(&gone).filter(|x| !x.1).map(|x| x.0 .1.clone()).collect();
    left.dedup();
    (gone.iter().filter(|g| **g).count(), left)
}
fn wait(most: u64, done: impl Fn() -> bool) -> bool {
    let end = Instant::now() + Duration::from_millis(most);
    while !done() {
        if Instant::now() > end {
            return false;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    true
}
pub fn one(pid: u32) -> bool {
    // Closed by its owner in the meantime.
    let Some(path) = sys::path_of(pid) else { return true };
    let (id, line) = (sys::app_id(pid), sys::command_line(pid));
    let Some(h) = sys::process(pid, PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE) else { return false };
    let parents = sys::parents();
    // Its helpers are the same program; they have to be gone before a new one can start.
    let helpers: Vec<Handle> = parents.iter().filter(|x| *x.1 == pid && sys::path_of(*x.0).as_deref() == Some(&path)).filter_map(|x| sys::process(*x.0, PROCESS_SYNCHRONIZE)).collect();
    let over = |h: &Handle| unsafe { WaitForSingleObject(h.0, 0) } == WAIT_OBJECT_0;
    let asked = sys::now();
    if !close(pid, || over(&h)) {
        return false;
    }
    wait(3000, || helpers.iter().all(over));
    let back = || sys::processes().iter().any(|p| sys::path_of(p.0).as_deref() == Some(&path) && sys::process(p.0, PROCESS_QUERY_LIMITED_INFORMATION).is_some_and(|h| sys::started(&h) > asked));
    // A program that belongs to another one is often brought back by it.
    let owner = parents.get(&pid).and_then(|p| sys::path_of(*p)).map(|p| sys::stem(&p).to_lowercase());
    if owner.is_some_and(|o| !["explorer", "svchost", "sihost", "tyto", "smooth", "runtimebroker"].contains(&o.as_str())) && wait(2500, back) {
        return true;
    }
    (match &id {
        Some(id) => open_app(id),
        None => open_program(&path, line.as_deref().unwrap_or_default()),
    }) && wait(8000, back)
}
/// Every top window of one process, seen or not: programs in the tray only have hidden ones.
fn windows_of(pid: u32) -> Vec<HWND> {
    unsafe extern "system" fn each(h: HWND, to: LPARAM) -> BOOL {
        let (pid, all) = &mut *(to.0 as *mut (u32, Vec<HWND>));
        let mut p = 0;
        GetWindowThreadProcessId(h, Some(&mut p));
        if p == *pid {
            all.push(h);
        }
        true.into()
    }
    let mut found = (pid, vec![]);
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut found as *mut _ as isize));
    }
    found.1
}
/// The questions of a sign-out, to this program alone. False when one of its windows says no or does not answer.
fn close(pid: u32, over: impl Fn() -> bool) -> bool {
    let ask = |h: HWND, m: u32, yes: usize| unsafe {
        let mut answer = 0;
        let sent = SendMessageTimeoutW(h, m, WPARAM(yes), LPARAM(ENDSESSION_CLOSEAPP as isize), SMTO_ABORTIFHUNG, 5000, Some(&mut answer)).0 != 0;
        // A window that has gone meanwhile has nothing against it.
        !IsWindow(Some(h)).as_bool() || sent && answer != 0
    };
    let all = windows_of(pid);
    if all.is_empty() {
        return false;
    }
    let mut told = vec![];
    for h in &all {
        told.push(*h);
        if !ask(*h, WM_QUERYENDSESSION, 0) {
            // Called off, also for those that had agreed.
            for h in told {
                ask(h, WM_ENDSESSION, 0);
            }
            return false;
        }
    }
    for h in all {
        ask(h, WM_ENDSESSION, 1);
    }
    if wait(1500, &over) {
        return true;
    }
    // Not everybody ends at that. Closing the windows lets the program ask about unsaved work, and that answer counts.
    for h in windows_of(pid) {
        unsafe {
            if IsWindowVisible(h).as_bool() || GetWindow(h, GW_OWNER).is_err() {
                let _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
    }
    wait(5000, over)
}
/// The way it was started before, with the same words behind its name.
fn open_program(path: &str, line: &str) -> bool {
    let dir = Path::new(path).parent().map(|p| HSTRING::from(p)).unwrap_or_default();
    let mut line = sys::wide(if line.is_empty() { path } else { line });
    let s = STARTUPINFOW { cb: size_of::<STARTUPINFOW>() as u32, ..Default::default() };
    let mut p = PROCESS_INFORMATION::default();
    unsafe {
        // Its own priority: this process may run at a lower one, which would be inherited.
        let ok = CreateProcessW(&HSTRING::from(path), Some(PWSTR(line.as_mut_ptr())), None, None, false, NORMAL_PRIORITY_CLASS, None, &dir, &s, &mut p).is_ok();
        if ok {
            drop((Handle(p.hProcess), Handle(p.hThread)));
        }
        ok
    }
}
fn open_app(id: &str) -> bool {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        CoCreateInstance::<_, IApplicationActivationManager>(&ApplicationActivationManager, None, CLSCTX_LOCAL_SERVER).and_then(|m| m.ActivateApplication(&HSTRING::from(id), None, AO_NOERRORUI)).is_ok()
    }
}
