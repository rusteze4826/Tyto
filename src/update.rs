//! New versions, from the releases of the project.
//!
//! Once a day a process of its own asks for a small signed note about the newest release. Only when that names a newer
//! version is the program itself fetched, and only when it is, bit for bit, what the note was signed for does it take the
//! place of this one. A new version that does not start makes room for the old one again. Nothing is sent but the question.
use crate::{app, host, sys, tray};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::Duration;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Networking::WinHttp::*;
use windows::Win32::Security::Cryptography::*;
use windows::Win32::System::Threading::*;

/// Whoever has the other half of this key makes the releases.
const KEY: &str = include_str!("key.txt");
pub const SWITCH: &str = "Updates";
const DAY: u64 = 22 * 3600 * 10_000_000;

fn file() -> PathBuf {
    crate::state::dir().join("update.json")
}
fn read() -> Value {
    std::fs::read_to_string(file()).ok().and_then(|t| serde_json::from_str(&t).ok()).filter(Value::is_object).unwrap_or(json!({}))
}
fn edit(f: impl FnOnce(&mut Value)) {
    let mut v = read();
    f(&mut v);
    let _ = std::fs::create_dir_all(crate::state::dir());
    let _ = std::fs::write(file(), v.to_string());
}
/// Whether there is anywhere to look.
pub fn possible() -> bool {
    !home().is_empty() && !cfg!(feature = "diag")
}
fn home() -> String {
    #[cfg(feature = "shots")]
    if let Ok(u) = std::env::var("TYTO_RELEASES") {
        return u;
    }
    match app::HOME.trim() {
        "" => String::new(),
        at => format!("https://github.com/{at}/releases/latest/download"),
    }
}
/// The page of the project.
pub fn page() -> Option<String> {
    Some(app::HOME.trim()).filter(|h| !h.is_empty()).map(|h| format!("https://github.com/{h}"))
}
/// From the part in the tray, now and then.
pub fn maybe(st: &Value) {
    if possible() && crate::state::unless_off(st, SWITCH) && sys::now().saturating_sub(read()["When"].as_u64().unwrap_or(0)) > DAY {
        sys::again(&["--fetch"], BELOW_NORMAL_PRIORITY_CLASS);
    }
}
/// How things stand, for the panel.
pub fn told() -> String {
    let v = read();
    match (v["When"].as_u64(), v["Trouble"].as_str()) {
        (None, _) => "Not looked yet.".into(),
        (Some(t), None) => format!("The newest one, looked {}.", sys::ago(t, sys::now())),
        (Some(t), Some(why)) => format!("Tried {}: {why}", sys::ago(t, sys::now())),
    }
}
/// What the first start after an update has to tell. Also clears away what it replaced.
pub fn started() -> Option<String> {
    let old = Path::new(&sys::exe()).with_extension("old");
    let _ = std::fs::remove_file(old);
    crate::setup::listed_as_it_is();
    let was = read()["Runs"].as_str().map(String::from);
    if was.as_deref() == Some(app::VERSION) {
        return None;
    }
    edit(|v| v["Runs"] = app::VERSION.into());
    was.filter(|w| newer(app::VERSION, w)).map(|_| format!("{} was updated\nThis is version {} now. Your settings are as they were.", app::NAME, app::VERSION))
}

/// "5.10.0" is newer than "5.9.3".
fn newer(a: &str, b: &str) -> bool {
    let n = |v: &str| -> Vec<u32> { v.trim_start_matches('v').split('.').map(|p| p.parse().unwrap_or(0)).collect() };
    n(a) > n(b)
}

// ---- Fetching ----
struct Net(*mut core::ffi::c_void);
impl Drop for Net {
    fn drop(&mut self) {
        unsafe {
            let _ = WinHttpCloseHandle(self.0);
        }
    }
}
/// The status and what came, as long as it is not more than expected.
pub fn get(url: &str, most: usize) -> std::result::Result<(u32, Vec<u8>), String> {
    get_as("Tyto", url, most)
}
/// A text as part of an address.
pub fn safe(t: &str) -> String {
    t.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}
/// The same as `get`. `who`: what it says it is.
pub fn get_as(who: &str, url: &str, most: usize) -> std::result::Result<(u32, Vec<u8>), String> {
    let failed = || format!("the connection failed ({}).", unsafe { GetLastError() }.0);
    let (safe, rest) = match url.split_once("://") {
        Some(("https", r)) => (true, r),
        Some(("http", r)) if cfg!(feature = "shots") && r.starts_with("localhost:") => (false, r),
        _ => return Err("this is not an address.".into()),
    };
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    let (host, port) = host.split_once(':').map_or((host, if safe { 443 } else { 80 }), |(h, p)| (h, p.parse().unwrap_or(443)));
    unsafe {
        let own = |h: *mut core::ffi::c_void| (!h.is_null()).then_some(Net(h)).ok_or_else(failed);
        let s = own(WinHttpOpen(&HSTRING::from(who), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0))?;
        // GitHub has several servers for its files. Should one be down, Windows takes 21 seconds until it tries the next, so
        // there is time for two of those. Nobody waits for it.
        let _ = WinHttpSetTimeouts(s.0, 10_000, 50_000, 15_000, 30_000);
        let c = own(WinHttpConnect(s.0, &HSTRING::from(host), port, 0))?;
        let r = own(WinHttpOpenRequest(c.0, w!("GET"), &HSTRING::from(format!("/{path}")), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), if safe { WINHTTP_FLAG_SECURE } else { WINHTTP_OPEN_REQUEST_FLAGS(0) }))?;
        WinHttpSendRequest(r.0, None, None, 0, 0, 0).map_err(|_| failed())?;
        WinHttpReceiveResponse(r.0, std::ptr::null_mut()).map_err(|_| failed())?;
        let (mut status, mut n) = (0u32, 4u32);
        WinHttpQueryHeaders(r.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(), Some(&mut status as *mut _ as _), &mut n, std::ptr::null_mut()).map_err(|_| failed())?;
        let mut out = vec![];
        let mut part = vec![0u8; 64 * 1024];
        loop {
            let mut n = 0;
            WinHttpReadData(r.0, part.as_mut_ptr() as _, part.len() as u32, &mut n).map_err(|_| failed())?;
            if n == 0 {
                return Ok((status, out));
            }
            out.extend_from_slice(&part[..n as usize]);
            if out.len() > most {
                return Err("the file is larger than it should be.".into());
            }
        }
    }
}

// ---- Whether it is genuine ----
fn hash(data: &[u8]) -> Option<[u8; 32]> {
    let mut out = [0u8; 32];
    unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, data, &mut out) }.is_ok().then_some(out)
}
/// The same, as people write it.
pub fn sum(data: &[u8]) -> Option<String> {
    Some(hash(data)?.iter().map(|b| format!("{b:02x}")).collect())
}
fn signed(text: &[u8], signature: &[u8], key: &str) -> bool {
    let (Some(h), Some(key)) = (hash(text), sys::unb64(key.trim())) else { return false };
    unsafe {
        let mut k = BCRYPT_KEY_HANDLE::default();
        if !BCryptImportKeyPair(BCRYPT_ECDSA_P256_ALG_HANDLE, None, BCRYPT_ECCPUBLIC_BLOB, &mut k, &key, 0).is_ok() {
            return false;
        }
        let ok = BCryptVerifySignature(k, None, &h, signature, BCRYPT_FLAGS(0)).is_ok();
        let _ = BCryptDestroyKey(k);
        ok
    }
}
#[derive(Debug, PartialEq)]
struct Release {
    version: String,
    hash: String,
}
/// Four lines: which program, which version, the SHA-256 of the setup, and a signature over the first three.
fn release(note: &[u8], app: &str, key: &str) -> Option<Release> {
    let t = std::str::from_utf8(note).ok()?;
    let l: Vec<&str> = t.lines().map(str::trim).collect();
    let [name, version, hash, signature] = l[..4.min(l.len())] else { return None };
    let ok = name == app && signed(format!("{name}\n{version}\n{hash}").as_bytes(), &sys::unb64(signature)?, key);
    ok.then(|| Release { version: version.into(), hash: hash.to_lowercase() })
}

// ---- Taking its place ----
fn start(exe: &Path) {
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new(exe).arg("--watch").creation_flags(NORMAL_PRIORITY_CLASS.0).spawn();
}
/// Puts these bytes where the program is; the one there now gets another name, which Windows allows while it runs.
pub fn put(exe: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let (new, old) = (exe.with_extension("new"), exe.with_extension("old"));
    std::fs::write(&new, bytes)?;
    let _ = std::fs::remove_file(&old);
    if exe.exists() {
        // One that is still running keeps the name; then this one gets another.
        let aside = if old.exists() { exe.with_extension(format!("{}.old", std::process::id())) } else { old.clone() };
        std::fs::rename(exe, &aside)?;
        if let Err(e) = std::fs::rename(&new, exe) {
            let _ = std::fs::rename(&aside, exe);
            return Err(e);
        }
        return Ok(());
    }
    std::fs::rename(new, exe)
}
/// Swaps, starts the new one, and goes back if that does not come up.
fn swap(bytes: &[u8], version: &str) -> std::result::Result<(), String> {
    let exe = PathBuf::from(sys::exe());
    let ran = tray::running().is_some();
    if ran {
        tray::tell(tray::QUIT);
        if !host::gone(app::WATCH, 100) {
            return Err("the running program did not close.".into());
        }
    }
    let put = put(&exe, bytes).map_err(|e| format!("its folder cannot be written to ({}).", e.raw_os_error().unwrap_or(0)));
    if put.is_err() || !ran {
        if ran {
            start(&exe);
        }
        return put;
    }
    start(&exe);
    let want = format!("{} {version}", app::NAME);
    if (0..200).any(|_| tray::version().as_deref() == Some(&want) || { std::thread::sleep(Duration::from_millis(100)); false }) {
        return Ok(());
    }
    tray::tell(tray::QUIT);
    host::gone(app::WATCH, 50);
    edit(|v| v["Bad"] = version.into());
    let _ = std::fs::rename(&exe, exe.with_extension("bad"));
    let _ = std::fs::rename(exe.with_extension("old"), &exe);
    let _ = std::fs::remove_file(exe.with_extension("bad"));
    start(&exe);
    Err(format!("version {version} did not start, so you keep {}.", app::VERSION))
}
fn newest() -> std::result::Result<Option<String>, String> {
    let from = home();
    let (status, note) = get(&format!("{from}/{}", app::GENUINE), 4096)?;
    match status {
        200 => {}
        // No release yet.
        404 => return Ok(None),
        n => return Err(format!("the project's page answered {n}.")),
    }
    let r = release(&note, app::NAME, KEY).ok_or("its signature is not right, so it was left alone.")?;
    if !newer(&r.version, app::VERSION) || read()["Bad"] == r.version.as_str() {
        return Ok(None);
    }
    let (status, exe) = get(&format!("{from}/{}", app::SETUP), 64 << 20)?;
    let is: String = hash(&exe).unwrap_or_default().iter().map(|b| format!("{b:02x}")).collect();
    if status != 200 || is != r.hash {
        return Err("the file is not the one that was signed, so it was left alone.".into());
    }
    swap(&exe, &r.version)?;
    Ok(Some(r.version))
}
/// Looks, and updates if there is something newer. Returns what to tell somebody who asked for it.
pub fn fetch() -> String {
    unsafe {
        let one = CreateMutexW(None, false, &HSTRING::from(format!("{}Fetching", app::NAME.replace(' ', "")))).map(sys::Handle);
        if one.as_ref().is_ok_and(|h| WaitForSingleObject(h.0, 0) == WAIT_TIMEOUT) {
            return "It is looking already.".into();
        }
        std::mem::forget(one);
    }
    if !possible() {
        return "This copy does not know where new versions are.".into();
    }
    let r = newest();
    edit(|v| {
        v["When"] = sys::now().into();
        v["Trouble"] = r.as_ref().err().map_or(Value::Null, |e| e.as_str().into());
    });
    match r {
        Ok(None) => format!("{} is the newest version.", app::VERSION),
        // What is told here is told by the old one. The new one opens its own window in the place of this, see `panel::renew`.
        Ok(Some(v)) => format!("Version {v} is in place. This window opens again with it."),
        Err(e) => format!("There may be a new version, but {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versions_are_numbers_not_words() {
        assert!(newer("5.10.0", "5.9.3") && newer("v5.0.1", "5.0.0") && newer("6.0.0", "5.9.9"));
        assert!(!newer("5.0.0", "5.0.0") && !newer("4.9.9", "5.0.0") && !newer("x", "5.0.0"));
    }
    /// Made by `sign.ps1` for this test alone.
    #[test]
    fn only_what_was_signed_counts() {
        let note = include_bytes!("signed-test.txt");
        let r = release(note, "Test", KEY).expect("genuine");
        assert_eq!((r.version.as_str(), r.hash.len()), ("9.9.9", 64));
        assert_eq!(release(note, "Tyto", KEY), None, "of another program");
        let t = String::from_utf8(note.to_vec()).unwrap();
        assert_eq!(release(t.replace("9.9.9", "9.9.8").as_bytes(), "Test", KEY), None, "changed afterwards");
        assert_eq!(release(b"Test\n9.9.9", "Test", KEY), None);
        assert_eq!(release(b"", "Test", KEY), None);
    }
    #[test]
    fn a_hash_is_the_one_everybody_knows() {
        assert_eq!(hash(b"abc").unwrap()[..4], [0xba, 0x78, 0x16, 0xbf]);
    }
    #[test]
    fn a_program_takes_the_place_of_another() {
        let d = std::env::temp_dir().join(format!("tyto-put-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let exe = d.join("A.exe");
        put(&exe, b"one").unwrap();
        put(&exe, b"two").unwrap();
        assert_eq!((std::fs::read(&exe).unwrap(), std::fs::read(d.join("A.old")).unwrap()), (b"two".to_vec(), b"one".to_vec()));
        std::fs::remove_dir_all(&d).unwrap();
    }
}
