//! Small helpers around Windows: registry, processes, text.
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Storage::Packaging::Appx::GetApplicationUserModelId;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Registry::*;
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows::Win32::System::Threading::*;

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
pub fn text(b: &[u16]) -> String {
    String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(b.len())])
}
/// The program's own folder; everything it keeps lives below it.
pub fn home() -> PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_default()
}
pub fn exe() -> String {
    std::env::current_exe().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default()
}
pub fn env(name: &str) -> PathBuf {
    std::env::var_os(name).map(PathBuf::from).unwrap_or_default()
}
pub fn stem(path: &str) -> &str {
    let f = path.rsplit('\\').next().unwrap_or(path);
    f.rsplit_once('.').map_or(f, |x| x.0)
}

/// A function by name, for exports that only point to another DLL: the linker does not follow those.
pub fn export(dll: PCWSTR, name: PCSTR) -> Option<unsafe extern "system" fn() -> isize> {
    use windows::Win32::System::LibraryLoader::*;
    unsafe { GetProcAddress(LoadLibraryExW(dll, None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?, name) }
}

// ---- Registry ----
pub struct Key(HKEY);
impl Drop for Key {
    fn drop(&mut self) {
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}
impl Key {
    pub fn open(root: HKEY, path: &str) -> Option<Key> {
        let mut k = HKEY::default();
        unsafe { RegOpenKeyExW(root, &HSTRING::from(path), None, KEY_READ, &mut k).is_ok().then_some(Key(k)) }
    }
    pub fn create(root: HKEY, path: &str) -> Option<Key> {
        let mut k = HKEY::default();
        unsafe { RegCreateKeyExW(root, &HSTRING::from(path), None, None, REG_OPTION_NON_VOLATILE, KEY_READ | KEY_WRITE, None, &mut k, None).is_ok().then_some(Key(k)) }
    }
    pub fn bytes(&self, name: &str) -> Option<Vec<u8>> {
        unsafe {
            let (n, mut len) = (HSTRING::from(name), 0u32);
            RegQueryValueExW(self.0, &n, None, None, None, Some(&mut len)).ok().ok()?;
            let mut b = vec![0u8; len as usize + 2];
            RegQueryValueExW(self.0, &n, None, None, Some(b.as_mut_ptr()), Some(&mut len)).ok().ok()?;
            b.truncate(len as usize);
            Some(b)
        }
    }
    pub fn text(&self, name: &str) -> Option<String> {
        let b = self.bytes(name)?;
        Some(text(&b.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect::<Vec<_>>()))
    }
    pub fn number(&self, name: &str) -> Option<u32> {
        self.bytes(name).and_then(|b| Some(u32::from_le_bytes(b.get(..4)?.try_into().ok()?)))
    }
    pub fn set(&self, name: &str, kind: REG_VALUE_TYPE, data: &[u8]) -> bool {
        unsafe { RegSetValueExW(self.0, &HSTRING::from(name), None, kind, Some(data)).is_ok() }
    }
    pub fn set_text(&self, name: &str, s: &str) -> bool {
        self.set(name, REG_SZ, &wide(s).iter().flat_map(|c| c.to_le_bytes()).collect::<Vec<_>>())
    }
    pub fn remove(&self, name: &str) -> bool {
        unsafe { RegDeleteValueW(self.0, &HSTRING::from(name)).is_ok() }
    }
    pub fn names(&self) -> Vec<String> {
        let mut out = vec![];
        loop {
            let (mut b, mut n) = (vec![0u16; 16384], 16384u32);
            if unsafe { RegEnumValueW(self.0, out.len() as u32, Some(PWSTR(b.as_mut_ptr())), &mut n, None, None, None, None) }.is_err() {
                return out;
            }
            b.truncate(n as usize);
            out.push(String::from_utf16_lossy(&b));
        }
    }
    pub fn children(&self) -> Vec<String> {
        let mut out = vec![];
        loop {
            let (mut b, mut n) = ([0u16; 256], 256u32);
            if unsafe { RegEnumKeyExW(self.0, out.len() as u32, Some(PWSTR(b.as_mut_ptr())), &mut n, None, None, None, None) }.is_err() {
                return out;
            }
            out.push(text(&b));
        }
    }
}
pub fn number(root: HKEY, path: &str, name: &str) -> Option<u32> {
    Key::open(root, path)?.number(name)
}

// ---- Processes ----
pub struct Handle(pub HANDLE);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}
pub fn process(pid: u32, access: PROCESS_ACCESS_RIGHTS) -> Option<Handle> {
    unsafe { OpenProcess(access, false, pid).ok().map(Handle) }
}
pub fn path_of(pid: u32) -> Option<String> {
    let h = process(pid, PROCESS_QUERY_LIMITED_INFORMATION)?;
    let (mut b, mut n) = ([0u16; 1024], 1024u32);
    unsafe { QueryFullProcessImageNameW(h.0, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n).ok()? };
    Some(text(&b[..n as usize]))
}
/// Store app id ("Family!App"); `None` for ordinary programs.
pub fn app_id(pid: u32) -> Option<String> {
    let h = process(pid, PROCESS_QUERY_LIMITED_INFORMATION)?;
    let (mut b, mut n) = ([0u16; 512], 512u32);
    let ok = unsafe { GetApplicationUserModelId(h.0, &mut n, Some(PWSTR(b.as_mut_ptr()))) };
    Some(text(&b)).filter(|s| ok == ERROR_SUCCESS && s.contains('!'))
}
/// When a process began: tells a process from a later one with the same number.
pub fn started(h: &Handle) -> u64 {
    let mut t = [FILETIME::default(); 4];
    let [a, b, c, d] = &mut t;
    match unsafe { GetProcessTimes(h.0, a, b, c, d) } {
        Ok(()) => (t[0].dwHighDateTime as u64) << 32 | t[0].dwLowDateTime as u64,
        Err(_) => 0,
    }
}
/// Numbers and file names of the processes of this session.
pub fn processes() -> Vec<(u32, String)> {
    let mut out = vec![];
    unsafe {
        let session = |pid: u32| {
            let mut s = 0;
            ProcessIdToSessionId(pid, &mut s).is_ok().then_some(s)
        };
        let mine = session(std::process::id());
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).map(Handle) else { return out };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(snap.0, &mut e).is_ok();
        while more {
            if session(e.th32ProcessID) == mine {
                out.push((e.th32ProcessID, text(&e.szExeFile)));
            }
            more = Process32NextW(snap.0, &mut e).is_ok();
        }
    }
    out
}
/// Who started whom.
pub fn parents() -> std::collections::HashMap<u32, u32> {
    let mut out = std::collections::HashMap::new();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).map(Handle) else { return out };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(snap.0, &mut e).is_ok();
        while more {
            out.insert(e.th32ProcessID, e.th32ParentProcessID);
            more = Process32NextW(snap.0, &mut e).is_ok();
        }
    }
    out
}
/// The words a process was started with.
pub fn command_line(pid: u32) -> Option<String> {
    let h = process(pid, PROCESS_QUERY_LIMITED_INFORMATION)?;
    let ask: unsafe extern "system" fn(HANDLE, i32, *mut u64, u32, *mut u32) -> i32 = unsafe { std::mem::transmute(export(w!("ntdll.dll"), s!("NtQueryInformationProcess"))?) };
    // A length, a pointer into this same block, and the text.
    let (mut b, mut n) = (vec![0u64; 8 * 1024 + 16], 0);
    unsafe {
        if ask(h.0, 60, b.as_mut_ptr(), b.len() as u32 * 8, &mut n) != 0 {
            return None;
        }
        let len = (b[0] & 0xffff) as usize / 2;
        let at = b[1] as *const u16;
        (!at.is_null()).then(|| String::from_utf16_lossy(std::slice::from_raw_parts(at, len)))
    }
}
/// The time in the form `started` uses.
pub fn ticks() -> u64 {
    unsafe { windows::Win32::System::SystemInformation::GetTickCount64() }
}
pub fn now() -> u64 {
    let t = unsafe { windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime() };
    (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64
}
/// The folder for music, as Windows has it.
pub fn music() -> Option<std::path::PathBuf> {
    use windows::Win32::UI::Shell::{FOLDERID_Music, SHGetKnownFolderPath, KF_FLAG_DEFAULT};
    unsafe { SHGetKnownFolderPath(&FOLDERID_Music, KF_FLAG_DEFAULT, None) }.map(from_pwstr).ok().filter(|s| !s.is_empty()).map(Into::into)
}
/// Starts this program again for another job, at normal priority even when this process runs at a lower one.
pub fn again(words: &[&str], priority: PROCESS_CREATION_FLAGS) {
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new(exe()).args(words).creation_flags(priority.0).spawn();
}
pub fn from_pwstr(p: PWSTR) -> String {
    if p.is_null() {
        return String::new();
    }
    let s = unsafe { OsString::from_wide(p.as_wide()).to_string_lossy().into_owned() };
    unsafe { windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as _)) };
    s
}

/// "5 minutes ago".
pub fn ago(when: u64, now: u64) -> String {
    let m = now.saturating_sub(when) / 600_000_000;
    let some = |n: u64, what: &str| if n == 1 { format!("1 {what} ago") } else { format!("{n} {what}s ago") };
    match m {
        0 => "just now".into(),
        1..60 => some(m, "minute"),
        60..1440 => some(m / 60, "hour"),
        1440..43200 => some(m / 1440, "day"),
        43200..525600 => some(m / 43200, "month"),
        _ => some(m / 525600, "year"),
    }
}
/// A Windows tool, without a window. Returns whether it reports success.
pub fn run(tool: &str, args: &str) -> bool {
    use std::os::windows::process::CommandExt;
    std::process::Command::new(env("WINDIR").join("System32").join(tool)).raw_arg(args).creation_flags(CREATE_NO_WINDOW.0).status().is_ok_and(|s| s.success())
}
/// Opens a page, a file or a program the way a click on it does.
pub fn open(at: &str) -> bool {
    use windows::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
    unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(at), None, None, SW_SHOWNORMAL).0 as usize > 32 }
}

// ---- Base64, for handing startup switches to the admin copy ----
const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
pub fn b64(data: &[u8]) -> String {
    let mut out = String::new();
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            out.push(if i <= c.len() { B64[(n >> (18 - 6 * i)) as usize & 63] as char } else { '=' });
        }
    }
    out
}
pub fn unb64(s: &str) -> Option<Vec<u8>> {
    let (mut out, mut n, mut bits) = (vec![], 0u32, 0);
    for c in s.bytes().filter(|c| *c != b'=') {
        n = n << 6 | B64.iter().position(|x| *x == c)? as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((n >> bits) as u8);
            n &= (1 << bits) - 1;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn base64_goes_both_ways() {
        for s in ["", "a", "ab", "abc", "Autodesk Access Service", "\u{1f600}"] {
            assert_eq!(unb64(&b64(s.as_bytes())).unwrap(), s.as_bytes());
        }
        assert_eq!(b64(&[2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), "AgAAAAAAAAAAAAAA");
        assert!(unb64("!").is_none());
    }
    #[test]
    fn stems() {
        assert_eq!(stem(r"C:\a.b\PowerToys.Peek.UI.exe"), "PowerToys.Peek.UI");
    }
}
