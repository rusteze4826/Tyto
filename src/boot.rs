//! Opening with Windows.
use crate::sys::{self, Key};
use crate::{app, state};
use std::time::Duration;
use windows::Win32::System::Registry::*;
use windows::Win32::System::Threading::NORMAL_PRIORITY_CLASS;

pub const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// The name on Windows' lists. A build that is only tried out has another one.
pub const LISTED: &str = if cfg!(feature = "shots") { "Tyto Test" } else { app::NAME };
pub const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\";

/// Tyto starts Smooth too, whose own entry is switched off meanwhile: started twice, it would open its settings.
pub const FIRST: &str = "SmoothFirst";

// The entry on Windows' list is what Task Manager shows and switches, and it is all that installing makes. Windows waits a good
// while before it starts the first program on it, though, so whoever wants Smooth opened first gets a task as well, which runs
// `--early` at sign-in. Nobody gets both without having asked: a program that signs itself up twice looks like a bad one.
pub fn tasked() -> bool {
    // Only an administrator may look into it. That it says no, and not that there is no such thing, is the answer.
    let mut k = HKEY::default();
    let at = windows::core::HSTRING::from(format!(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Schedule\TaskCache\Tree\{LISTED}"));
    let r = unsafe { RegOpenKeyExW(HKEY_LOCAL_MACHINE, &at, None, KEY_READ, &mut k) };
    if r.is_ok() {
        let _ = unsafe { RegCloseKey(k) };
    }
    r != windows::Win32::Foundation::ERROR_FILE_NOT_FOUND
}
fn plan(exe: &str, who: &str) -> String {
    let safe = |t: &str| t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    format!(r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
<RegistrationInfo><Description>Opens {name} right after sign-in instead of at the end of the startup list. {name} removes it when "Open with Windows" is switched off.</Description></RegistrationInfo>
<Triggers><LogonTrigger><UserId>{who}</UserId></LogonTrigger></Triggers>
<Principals><Principal id="Me"><UserId>{who}</UserId><LogonType>InteractiveToken</LogonType></Principal></Principals>
<Settings><MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy><DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries><StopIfGoingOnBatteries>false</StopIfGoingOnBatteries><ExecutionTimeLimit>PT0S</ExecutionTimeLimit><Priority>4</Priority></Settings>
<Actions Context="Me"><Exec><Command>{}</Command><Arguments>--early</Arguments></Exec></Actions>
</Task>"#, safe(exe), who = safe(who), name = app::NAME)
}
pub fn task(on: bool) -> bool {
    if !on {
        return !tasked() || sys::run("schtasks.exe", &format!("/Delete /F /TN \"{}\"", LISTED));
    }
    let who = format!("{}\\{}", sys::env("USERDOMAIN").display(), sys::env("USERNAME").display());
    let file = std::env::temp_dir().join(format!("tyto-task-{}.xml", std::process::id()));
    let bytes: Vec<u8> = [0xfeff].into_iter().chain(plan(&sys::exe(), &who).encode_utf16()).flat_map(u16::to_le_bytes).collect();
    let ok = std::fs::write(&file, bytes).is_ok() && sys::run("schtasks.exe", &format!("/Create /F /TN \"{}\" /XML \"{}\"", LISTED, file.display()));
    let _ = std::fs::remove_file(&file);
    ok
}
/// What the task does. It waits for the taskbar and ends. `first`: what is to be there before.
pub fn early(first: fn()) {
    for _ in 0..600 {
        if crate::host::find(windows::core::w!("Shell_TrayWnd")).is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    first();
    if registered() && crate::watch::running().is_none() {
        sys::again(&["--watch"], NORMAL_PRIORITY_CLASS);
    }
}

/// Whether the entry is there, leads to this program, and is not switched off in Windows.
pub fn registered() -> bool {
    let here = Key::open(HKEY_CURRENT_USER, RUN).and_then(|k| k.text(LISTED)).is_some_and(|c| c.to_lowercase().contains(&sys::exe().to_lowercase()));
    here && Key::open(HKEY_CURRENT_USER, &format!("{APPROVED}Run")).and_then(|k| k.bytes(LISTED)).is_none_or(|b| b.first().is_none_or(|x| x % 2 == 0))
}
pub fn with_windows(on: bool) {
    if let Some(k) = Key::create(HKEY_CURRENT_USER, RUN) {
        if on {
            // Windows notes there when somebody has switched it off.
            if let Some(a) = Key::create(HKEY_CURRENT_USER, &format!("{APPROVED}Run")) {
                a.remove(LISTED);
            }
            k.set_text(LISTED, &format!("\"{}\" --watch", sys::exe()));
        } else {
            k.remove(LISTED);
        }
        // Earlier versions made the task for everybody.
        task(on && state::on(&state::read(), FIRST));
    }
    state::set("OpenWithWindows", on);
}

#[cfg(test)]
mod tests {
    use super::*;
    // Under its real name there is one on a PC that has the program.
    #[cfg(feature = "shots")]
    #[test]
    fn a_task_that_may_not_be_read_is_there_all_the_same() {
        // Nobody has made one for the tests.
        assert!(!tasked());
    }
    #[test]
    fn the_task_holds_any_path() {
        let t = plan(r"C:\R & D\<x>\Tyto.exe", r"PC\me");
        assert!(t.contains(r"<Command>C:\R &amp; D\&lt;x&gt;\Tyto.exe</Command><Arguments>--early</Arguments>") && t.matches(r"<UserId>PC\me</UserId>").count() == 2);
        // Nothing may end it, however long it runs or whatever it runs on.
        assert!(t.contains("PT0S") && t.contains("<DisallowStartIfOnBatteries>false") && t.contains("<StopIfGoingOnBatteries>false"));
    }
}