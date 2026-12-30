//! Smooth, the taskbar whose looks these programs share. They work without it; whoever does not have it can get it from here.
//!
//! Only on a click: the file comes from the newest release on Smooth's own page, together with the list of checksums there, and
//! is started only if it is the one on that list. It then installs itself, the way it does for everybody.
use crate::{sys, update};
use std::path::PathBuf;
use windows::Win32::System::SystemInformation::{IMAGE_FILE_MACHINE, IMAGE_FILE_MACHINE_ARM64};
use windows::Win32::System::Threading::*;

pub const PAGE: &str = "https://github.com/fursonek/smooth";
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Is {
    Missing,
    Installed,
    Running,
}
fn place() -> PathBuf {
    sys::env("LOCALAPPDATA").join(r"Programs\Smooth\smooth.exe")
}
fn runs() -> bool {
    sys::processes().iter().any(|p| p.1.eq_ignore_ascii_case("smooth.exe"))
}
pub fn is() -> Is {
    #[cfg(feature = "shots")]
    if std::env::var_os("TYTO_NO_SMOOTH").is_some() {
        return Is::Missing;
    }
    match (runs(), place().is_file()) {
        (true, _) => Is::Running,
        (_, true) => Is::Installed,
        _ => Is::Missing,
    }
}
/// What the file for this computer is called there. A program for x64 that runs on ARM is told so only here.
fn file() -> &'static str {
    let (mut own, mut real) = (IMAGE_FILE_MACHINE::default(), IMAGE_FILE_MACHINE::default());
    let ok = unsafe { IsWow64Process2(GetCurrentProcess(), &mut own, Some(&mut real)) }.is_ok();
    if ok && real == IMAGE_FILE_MACHINE_ARM64 { "smooth-arm64.exe" } else { "smooth.exe" }
}
/// The checksum of this file in a list as `sha256sum` writes it.
fn sum(list: &str, file: &str) -> Option<String> {
    let mut all = list.lines().filter_map(|l| l.split_once(char::is_whitespace)).filter(|l| l.1.trim().trim_start_matches('*') == file);
    all.next().map(|l| l.0.trim().to_lowercase()).filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
}
fn fetch() -> std::result::Result<Vec<u8>, String> {
    let part = |name: &str, most: usize| {
        let (status, b) = update::get(&format!("{PAGE}/releases/latest/download/{name}"), most)?;
        if status == 200 { Ok(b) } else { Err(format!("Smooth's page answered {status}.")) }
    };
    let list = part("SHA256SUMS.txt", 16 << 10)?;
    let want = sum(&String::from_utf8_lossy(&list), file()).ok_or("the list of checksums there does not name the file.")?;
    let b = part(file(), 60 << 20)?;
    if update::sum(&b).as_deref() == Some(want.as_str()) { Ok(b) } else { Err("the file is not the one its checksum stands for, so it was thrown away.".into()) }
}
fn start(exe: &std::path::Path, words: &[&str]) -> std::io::Result<std::process::Child> {
    use std::os::windows::process::CommandExt;
    std::process::Command::new(exe).args(words).creation_flags(NORMAL_PRIORITY_CLASS.0).spawn()
}
/// Returns what to tell.
pub fn install() -> String {
    let no = |why: &str| format!("Smooth was not installed: {why} You can also get it from its page.");
    let b = match fetch() {
        Ok(b) => b,
        Err(e) => return no(&e),
    };
    #[cfg(feature = "shots")]
    if std::env::var_os("TYTO_NO_SMOOTH").is_some() {
        return format!("Fetched {} bytes, and they are the right ones.", b.len());
    }
    // A folder of its own, since the name has to stay.
    let dir = std::env::temp_dir().join(format!("smooth-{}", std::process::id()));
    let at = dir.join("smooth.exe");
    if std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&at, &b)).is_err() {
        return no("the file could not be saved.");
    }
    let done = start(&at, &["--install"]);
    let up = done.is_ok() && (0..150).any(|_| place().is_file() && runs() || { std::thread::sleep(std::time::Duration::from_millis(100)); false });
    let _ = std::fs::remove_dir_all(&dir);
    match (done, up) {
        (Ok(_), true) => "Smooth is installed and running. Its own settings are in its bar.".into(),
        (Ok(_), _) if place().is_file() => "Smooth is installed. Open it from the Start menu.".into(),
        _ => no("Windows did not let it start. Your antivirus may have stopped it."),
    }
}
pub fn open() -> String {
    match start(&place(), &[]) {
        Ok(_) => String::new(),
        Err(_) => "Smooth did not start. Open it from the Start menu.".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_right_checksum_is_taken() {
        let (a, b) = ("a".repeat(64), "B".repeat(64));
        let l = format!("{a}  smooth-arm64.exe\n{b} *smooth.exe\n");
        assert_eq!((sum(&l, "smooth-arm64.exe"), sum(&l, "smooth.exe")), (Some(a), Some("b".repeat(64))));
        assert_eq!((sum("abc  smooth.exe", "smooth.exe"), sum("", "smooth.exe"), sum(&l, "other.exe")), (None, None, None));
    }
}
