//! Programs that open with Windows (the same on/off switch Task Manager uses), and clearing out old files.
use crate::state::{self, Original};
use crate::sys::{self, Key};
use crate::boot::{self, APPROVED, RUN};
use crate::{names, tweaks};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::Registry::*;
use windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime;


#[derive(Clone, Debug)]
pub struct Item {
    pub name: String,
    /// The list it is on: Run, Run32 or StartupFolder.
    list: &'static str,
    machine: bool,
    pub target: Option<String>,
    pub title: String,
    pub on: bool,
}
impl Item {
    /// Known to work just as well when opened by hand.
    pub fn suggested(&self) -> bool {
        let n = self.name.to_lowercase();
        ["autodesk access", "ccxprocess", "creative cloud", "javaupdate", "galaxyclient", "virtualpad", "solidworks"].iter().any(|x| n.contains(x))
    }
    pub fn note(&self) -> &'static str {
        match () {
            _ if !self.on => "Off. Still opens when you click it",
            _ if self.suggested() => "Safe to turn off. Still opens when you click it",
            _ if self.machine => "Windows asks for permission to change this",
            _ => "Opens with Windows",
        }
    }
}

fn root(machine: bool) -> HKEY {
    if machine {
        HKEY_LOCAL_MACHINE
    } else {
        HKEY_CURRENT_USER
    }
}
/// The program inside a command such as `"C:\App\app.exe" --quiet`.
fn program(command: &str) -> Option<String> {
    let c = command.trim();
    let p = match c.strip_prefix('"') {
        Some(r) => r.split('"').next()?.to_string(),
        None => c[..c.to_lowercase().find(".exe")? + 4].to_string(),
    };
    Path::new(&p).is_file().then_some(p)
}
fn title(name: &str, target: Option<&str>) -> String {
    const GENERIC: &[&str] = &["cmd", "rundll32", "powershell", "wscript", "explorer", "update", "electron"];
    if name.starts_with("MicrosoftEdgeAutoLaunch") {
        return "Microsoft Edge".into();
    }
    if let Some(n) = name.strip_suffix(".lnk") {
        return n.into();
    }
    match target.filter(|t| !GENERIC.contains(&sys::stem(t).to_lowercase().as_str())) {
        Some(t) => names::of_path(t),
        None => name.trim().into(),
    }
}
pub fn list() -> Vec<Item> {
    let (mut out, first) = (vec![], state::on(&state::read(), FIRST));
    let mut add = |name: String, list, machine, target: Option<String>| {
        let on = Key::open(root(machine), &format!("{APPROVED}{list}")).and_then(|k| k.bytes(&name)).is_none_or(|b| b.first().is_none_or(|x| x % 2 == 0));
        out.push(Item { title: title(&name, target.as_deref()), name, list, machine, target, on });
    };
    for (machine, path, list) in [(false, RUN, "Run"), (true, RUN, "Run"), (true, r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run", "Run32")] {
        if let Some(k) = Key::open(root(machine), path) {
            // Windows Security stays on, and Tyto has a switch of its own, as has Smooth when Tyto opens it.
            for n in k.names().into_iter().filter(|n| !n.is_empty() && n != "SecurityHealth" && !n.starts_with("Tyto") && !(first && n == "Smooth")) {
                let t = k.text(&n).and_then(|c| program(&c));
                add(n, list, machine, t);
            }
        }
    }
    for (machine, base) in [(false, "APPDATA"), (true, "ProgramData")] {
        let d = sys::env(base).join(r"Microsoft\Windows\Start Menu\Programs\Startup");
        for e in std::fs::read_dir(d).into_iter().flatten().flatten().filter(|e| !e.file_name().eq_ignore_ascii_case("desktop.ini")) {
            add(e.file_name().to_string_lossy().into_owned(), "StartupFolder", machine, Some(e.path().to_string_lossy().into_owned()));
        }
    }
    out.sort_by_key(|i| (!(i.on && i.suggested()), !i.on, i.title.to_lowercase()));
    out
}

fn write(machine: bool, list: &str, name: &str, data: Option<&[u8]>) -> bool {
    let Some(k) = Key::create(root(machine), &format!("{APPROVED}{list}")) else { return false };
    match data {
        Some(d) => k.set(name, REG_BINARY, d),
        None => k.remove(name) || k.bytes(name).is_none(),
    }
}
fn word(list: &str, name: &str, data: Option<&[u8]>) -> String {
    format!("{list},{},{}", sys::b64(name.as_bytes()), data.map_or("-".into(), sys::b64))
}
pub fn switch(i: &Item, on: bool) -> bool {
    let old = Key::open(root(i.machine), &format!("{APPROVED}{}", i.list)).and_then(|k| k.bytes(&i.name));
    let mut data = [0u8; 12];
    data[0] = if on { 2 } else { 3 };
    if !on {
        let t: FILETIME = unsafe { GetSystemTimeAsFileTime() };
        data[4..].copy_from_slice(&((t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64).to_le_bytes());
    }
    let done = if i.machine { tweaks::elevate(&format!("--startup-switch {}", word(i.list, &i.name, Some(&data)))) } else { write(false, i.list, &i.name, Some(&data)) };
    done && state::remember(&[Original::new("startup", &format!("{}:{}", if i.machine { "M" } else { "U" }, i.list), &i.name, old.map(|b| sys::b64(&b)))])
}
/// The admin copy. It can edit the startup on/off lists and nothing else.
pub fn elevated(words: &[String]) -> i32 {
    for w in words {
        let p: Vec<_> = w.split(',').collect();
        let [list, name, data] = p[..] else { return 2 };
        let name = sys::unb64(name).and_then(|n| String::from_utf8(n).ok());
        let bytes = if data == "-" { Some(None) } else { sys::unb64(data).filter(|d| d.len() <= 12).map(Some) };
        let (true, Some(name), Some(bytes)) = (["Run", "Run32", "StartupFolder"].contains(&list), name, bytes) else { return 2 };
        if !write(true, list, &name, bytes.as_deref()) {
            return 1;
        }
    }
    0
}
pub fn undo() -> bool {
    let all = state::originals(&state::read(), "startup");
    let (machine, own): (Vec<_>, Vec<_>) = all.into_iter().partition(|o| o.place.starts_with("M:"));
    let data = |o: &Original| o.data.as_deref().and_then(sys::unb64);
    let done: Vec<_> = own.into_iter().filter(|o| write(false, &o.place[2..], &o.name, data(o).as_deref())).collect();
    state::forget(&done);
    let words: Vec<_> = machine.iter().map(|o| word(&o.place[2..], &o.name, data(o).as_deref())).collect();
    let ok = words.is_empty() || tweaks::elevate(&format!("--startup-switch {}", words.join(" ")));
    if ok {
        state::forget(&machine);
    }
    ok
}

// ---- Sooner than the list ----
/// Tyto starts Smooth too, whose own entry is switched off meanwhile: started twice, it would open its settings.
pub const FIRST: &str = "SmoothFirst";
fn smooth() -> Option<(String, bool)> {
    let exe = Key::open(HKEY_CURRENT_USER, RUN).and_then(|k| k.text("Smooth")).and_then(|c| program(&c))?;
    Some((exe, Key::open(HKEY_CURRENT_USER, &format!("{APPROVED}Run")).and_then(|k| k.bytes("Smooth")).is_none_or(|b| b.first().is_none_or(|x| x % 2 == 0))))
}
/// Whether there is a Smooth that opens with Windows.
pub fn has_smooth() -> bool {
    smooth().is_some_and(|(_, on)| on) || state::on(&state::read(), FIRST)
}
pub fn smooth_first(on: bool) -> bool {
    let Some((exe, listed)) = smooth() else { return false };
    // Whoever has switched it off altogether does not want it opened.
    if on && (!listed || !(boot::tasked() || boot::task(true))) {
        return state::on(&state::read(), FIRST);
    }
    let own = Item { name: "Smooth".into(), list: "Run", machine: false, target: Some(exe), title: "Smooth".into(), on: listed };
    let ok = switch(&own, !on);
    if ok || !on {
        state::set(FIRST, on);
    }
    ok
}
/// Before Tyto itself, right after sign-in.
pub fn smooth_now() {
    if state::on(&state::read(), FIRST) {
        match smooth() {
            // Switched on again in Task Manager: then Windows opens it.
            Some((_, true)) => state::set(FIRST, false),
            Some((exe, _)) if !sys::processes().iter().any(|p| p.1.eq_ignore_ascii_case("smooth.exe")) => {
                use std::os::windows::process::CommandExt;
                let _ = std::process::Command::new(&exe).current_dir(std::path::Path::new(&exe).parent().unwrap_or(std::path::Path::new(r"C:\"))).creation_flags(windows::Win32::System::Threading::NORMAL_PRIORITY_CLASS.0).spawn();
            }
            _ => {}
        }
    }
}
/// Switches what is on the list by its name.
pub fn by_name(name: &str, on: bool) -> bool {
    list().iter().find(|i| i.name.trim() == name).is_some_and(|i| i.on == on || switch(i, on))
}

/// Smooth goes back to its own place on the list when Tyto no longer opens it.
pub fn with_windows(on: bool) {
    if !on && state::on(&state::read(), FIRST) {
        smooth_first(false);
    }
    boot::with_windows(on);
}
// ---- Old files ----
pub fn temp() -> PathBuf {
    std::env::temp_dir()
}
/// Each maker of graphics chips has a place of its own.
pub fn shaders() -> PathBuf {
    let own = sys::env("LOCALAPPDATA");
    let nvidia = own.join(r"NVIDIA\DXCache");
    if nvidia.is_dir() { nvidia } else { own.join(r"AMD\DxcCache") }
}
/// Files nobody has touched for so many days, and their size. Links to other places are not followed.
pub fn old(root: &Path, days: u64) -> (Vec<PathBuf>, u64) {
    fn walk(d: &Path, limit: SystemTime, out: &mut (Vec<PathBuf>, u64)) {
        use std::os::windows::fs::MetadataExt;
        const LINK: u32 = 0x400;
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let Ok(m) = e.metadata() else { continue };
            if m.file_attributes() & LINK != 0 {
                continue;
            }
            if m.is_dir() {
                walk(&e.path(), limit, out);
            } else if m.modified().is_ok_and(|t| t < limit) && m.created().is_ok_and(|t| t < limit) {
                out.0.push(e.path());
                out.1 += m.len();
            }
        }
    }
    let mut out = (vec![], 0);
    walk(root, SystemTime::now() - Duration::from_secs(days * 86400), &mut out);
    out
}
/// Leaves out whatever is in use. Returns the bytes that are free now.
pub fn delete(files: &[PathBuf]) -> u64 {
    files.iter().filter_map(|f| Some((std::fs::metadata(f).ok()?.len(), std::fs::remove_file(f).ok()?))).map(|x| x.0).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_the_program_in_a_command() {
        let e = sys::env("WINDIR").join(r"System32\cmd.exe").to_string_lossy().into_owned();
        assert_eq!(program(&format!("\"{e}\" /c x")).as_deref(), Some(e.as_str()));
        assert_eq!(program(&format!("{e} -x")).as_deref(), Some(e.as_str()));
        assert_eq!(program("nothing here"), None);
    }
    #[test]
    fn the_admin_copy_refuses_other_places() {
        for w in ["Services,YQ==,-", "Run,YQ==", "Run,!,-", "Run,YQ==,AAAAAAAAAAAAAAAAAAAAAAAA"] {
            assert_eq!(elevated(&[w.to_string()]), 2, "{w}");
        }
    }
    #[test]
    fn only_old_files_are_found() {
        let d = std::env::temp_dir().join(format!("tyto-test-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("new.txt"), "x").unwrap();
        assert_eq!(old(&d, 7).0.len(), 0);
        std::fs::remove_dir_all(&d).unwrap();
    }
}
