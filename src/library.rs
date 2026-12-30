//! Finds the games and 3D programs on this computer, so they can be given the RTX before they first start.
use crate::gpu::RULES;
use crate::sorter::{self, Kind, Sorter};
use crate::state;
use crate::sys::{self, Key};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use windows::core::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Shell::*;

/// Folders with one folder per game in them.
fn shelves() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = vec![];
    if let Some(steam) = Key::open(HKEY_CURRENT_USER, r"Software\Valve\Steam").and_then(|k| k.text("SteamPath")) {
        let steam = PathBuf::from(steam.replace('/', "\\"));
        let list = std::fs::read_to_string(steam.join(r"steamapps\libraryfolders.vdf")).unwrap_or_default();
        let named = list.lines().filter_map(|l| l.trim().strip_prefix("\"path\"")).map(|p| PathBuf::from(p.trim().trim_matches('"').replace(r"\\", r"\")));
        out.extend([steam].into_iter().chain(named).map(|p| p.join(r"steamapps\common")));
    }
    for drive in 'C'..='Z' {
        out.extend(["Games", "XboxGames"].map(|n| PathBuf::from(format!(r"{drive}:\{n}"))));
    }
    out.retain(|p| p.is_dir());
    out.sort_by_key(|p| p.to_string_lossy().to_lowercase());
    out.dedup_by(|a, b| a.to_string_lossy().eq_ignore_ascii_case(&b.to_string_lossy()));
    out
}
/// One folder per game, wherever the stores put them.
fn folders() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = shelves().iter().flat_map(|s| std::fs::read_dir(s).into_iter().flatten().flatten()).filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(|e| e.path()).collect();
    let epic = sys::env("ProgramData").join(r"Epic\EpicGamesLauncher\Data\Manifests");
    for f in std::fs::read_dir(epic).into_iter().flatten().flatten().filter(|f| f.path().extension().is_some_and(|x| x == "item")) {
        let v: serde_json::Value = std::fs::read_to_string(f.path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        out.extend(v["InstallLocation"].as_str().map(|p| PathBuf::from(p.replace('/', "\\"))));
    }
    const GOG: &str = r"SOFTWARE\WOW6432Node\GOG.com\Games";
    if let Some(k) = Key::open(HKEY_LOCAL_MACHINE, GOG) {
        out.extend(k.children().iter().filter_map(|c| Key::open(HKEY_LOCAL_MACHINE, &format!(r"{GOG}\{c}"))?.text("path")).map(PathBuf::from));
    }
    out
}

fn stamp(p: &Path) -> u64 {
    std::fs::metadata(p).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs())
}
fn list() -> PathBuf {
    state::dir().join("library.txt")
}
fn lines(all: &[PathBuf]) -> BTreeSet<String> {
    all.iter().map(|p| format!("{}|{}", stamp(p), p.display())).collect()
}
/// Whether a game was installed, moved or updated since the last look. Reads a few dozen dates and nothing else.
pub fn changed() -> bool {
    let old: BTreeSet<String> = std::fs::read_to_string(list()).unwrap_or_default().lines().map(Into::into).collect();
    lines(&folders()).iter().any(|l| !old.contains(l))
}
pub fn mark_scanned() {
    let _ = std::fs::write(list(), lines(&folders()).into_iter().collect::<Vec<_>>().join("\n"));
}

fn programs(dir: &Path, depth: u32, out: &mut Vec<String>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let Ok(t) = e.file_type() else { continue };
        if t.is_dir() && depth > 0 {
            programs(&e.path(), depth - 1, out);
        } else if t.is_file() && e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("exe")) {
            out.push(e.path().to_string_lossy().into_owned());
        }
    }
}

/// What the Start menu and the desktop point to.
fn shortcuts() -> Vec<String> {
    let mut links = vec![];
    fn walk(d: &Path, depth: u32, out: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            match e.file_type() {
                Ok(t) if t.is_dir() && depth > 0 => walk(&e.path(), depth - 1, out),
                Ok(t) if t.is_file() && e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk")) => out.push(e.path()),
                _ => {}
            }
        }
    }
    const START: &str = r"Microsoft\Windows\Start Menu\Programs";
    walk(&sys::env("ProgramData").join(START), 4, &mut links);
    walk(&sys::env("APPDATA").join(START), 4, &mut links);
    walk(&sys::env("PUBLIC").join("Desktop"), 0, &mut links);
    let mut out = vec![];
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        for l in links {
            let target = || -> Result<String> {
                let s: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
                s.cast::<IPersistFile>()?.Load(&HSTRING::from(l.as_path()), STGM_READ)?;
                let mut b = [0u16; 1024];
                s.GetPath(&mut b, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32)?;
                Ok(sys::text(&b))
            };
            out.extend(target().ok().filter(|t| t.to_lowercase().ends_with(".exe")));
        }
    }
    out
}

/// Every game and 3D program that can be found. `full` also looks through folders that have not changed.
pub fn keep_on_rtx(sorter: &Sorter, full: bool) -> Vec<String> {
    let old: BTreeSet<String> = if full { Default::default() } else { std::fs::read_to_string(list()).unwrap_or_default().lines().map(Into::into).collect() };
    let mut found = vec![];
    for f in folders().iter().filter(|f| !old.contains(&format!("{}|{}", stamp(f), f.display()))) {
        programs(f, 7, &mut found);
    }
    found.extend(sorter::windows_games().into_iter().filter(|p| Path::new(p).is_file()));
    found.extend(shortcuts().into_iter().filter(|p| sorter::heavy(&sys::stem(p).to_lowercase()) || sorter::in_game_folder(&p.to_lowercase())));
    let mut keys: Vec<String> = found.into_iter().filter(|p| matches!(sorter.kind(p, None, 0.0), Kind::Game | Kind::Creative)).collect();
    // Windows only writes game options such as Auto HDR down for games.
    if let Some(k) = Key::open(HKEY_CURRENT_USER, RULES) {
        let game = |v: &str| v.contains("AutoHDREnable=") || v.contains("AppStatus=");
        keys.extend(k.names().into_iter().filter(|n| n != "DirectXUserGlobalSettings" && k.text(n).is_some_and(|v| game(&v))).filter(|n| !n.contains('\\') || (Path::new(n).is_file() && sorter.kind(n, None, 0.0) != Kind::App)));
    }
    let mut seen = BTreeSet::new();
    keys.retain(|k| seen.insert(k.to_lowercase()));
    keys
}
