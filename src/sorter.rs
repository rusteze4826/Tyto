//! Decides what a program is. No game is named here: Windows' own game list, game-engine files and store
//! folders tell games apart, including ones installed later.
use crate::sys::{self, Key};
use std::collections::HashSet;
use std::path::Path;
use windows::Win32::System::Registry::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    System,
    Helper,
    App,
    Game,
    Creative,
    Unsure,
}

/// `*` at either end stands for anything.
fn like(name: &str, pats: &[&str]) -> bool {
    pats.iter().any(|p| match (p.strip_prefix('*'), p.strip_suffix('*')) {
        (Some(_), Some(_)) => name.contains(p.trim_matches('*')),
        (Some(e), None) => name.ends_with(e),
        (None, Some(s)) => name.starts_with(s),
        _ => name == *p,
    })
}

const EVERYDAY: &[&str] = &[
    "steam", "steamwebhelper", "epicgameslauncher", "epicwebhelper", "battle.net", "riotclient*", "eadesktop", "ealauncher", "ubisoftconnect", "upc", "uplaywebcore", "galaxyclient*",
    "launcher", "launcherpatcher", "socialclubhelper", "tlauncher", "xboxpcapp", "gamebar*", "playnite*", "wallpaper32", "wallpaper64", "wallpaperengine", "webwallpaper*", "dsx*",
    "vortex", "r2modman", "wemod", "wand", "discord", "razerappengine", "armourycrate*", "msedge", "msedgewebview2", "chrome", "firefox", "brave", "opera", "vivaldi", "spotify", "whatsapp*", "claude",
];
const HEAVY: &[&str] = &[
    "blender*", "maya", "3dsmax", "cinema 4d", "houdini*", "hython", "zbrush", "unity", "unity hub", "unrealeditor*", "ue4editor*", "godot*", "cryengine", "rhino*", "sldworks", "edrawings",
    "fusion360", "acad", "accoreconsole", "revit", "inventor", "3dviewer", "navisworks", "roamer", "sketchup", "layout", "solidedge", "freecad*", "openscad", "onshape", "keyshot*", "marmoset*",
    "toolbag*", "substance*", "adobe substance*", "quixel*", "twinmotion*", "lumion*", "enscape*", "d5*", "daz*", "marvelousdesigner*", "clo*standalone", "meshmixer", "meshlab", "nomad*", "*slicer*",
    "cura", "ultimaker-cura", "bambu-studio", "chitubox*", "lychee*", "resolve", "fusion", "adobe premiere pro", "afterfx", "adobe media encoder", "photoshop", "vegas*", "obs32", "obs64",
    "streamlabs*", "handbrake*", "shutter encoder", "ffmpeg", "topaz*", "parsecd", "comfyui*", "lm studio", "ollama*", "rpcs3", "yuzu", "suyu", "eden", "ryujinx", "pcsx2*", "dolphin", "cemu",
    "xenia*", "duckstation*", "retroarch", "ppsspp*", "citra*", "azahar*", "vita3k", "shadps4*", "vrserver", "vrcompositor", "vrmonitor", "java", "javaw", "vodka*",
];
const HELPER: &[&str] = &[
    "7z", "7za", "quicksfv", "createdump", "oalinst", "ndp4*", "*service*", "*crash*", "*report*", "*setup*", "*install*", "*unins*", "*redist*", "*launcher*", "*helper*", "*cefprocess*", "*cefsub*", "*anticheat*", "*anti-cheat*",
    "*easyanti*", "*battleye*", "*update*", "*touchup*", "*cleanup*", "*overlay*", "*subprocess*", "*activation*", "*prereq*", "*webview*", "*dedicatedserver*",
];
const BESIDE: &[&str] = &[
    "UnityPlayer.dll", "GameAssembly.dll", "nvngx_dlss.dll", "sl.interposer.dll", "data.win", "love.dll", "MicrosoftGame.config", r"www\js\rpg_core.js", r"js\rmmz_core.js", "steam_api.dll",
    "steam_api64.dll", "steam_appid.txt", "EOSSDK-Win64-Shipping.dll", "renpy", "EasyAntiCheat", "BattlEye",
];
const ABOVE: &[&str] = &["steam_api64.dll", "steam_api.dll", "MicrosoftGame.config", "EasyAntiCheat", "BattlEye", "renpy"];
const STOP: &[&str] = &["program files", "program files (x86)", "local", "roaming", "programs", "downloads", "desktop", "documents", "common", "common files"];

pub fn heavy(name: &str) -> bool {
    like(name, HEAVY)
}
pub fn helper(name: &str) -> bool {
    like(name, HELPER)
}
/// A folder that only games are kept in.
pub fn in_game_folder(lower: &str) -> bool {
    lower.contains(r"\steamapps\common\") || lower.contains(r"\xboxgames\") || lower.rsplit_once('\\').is_some_and(|(dir, _)| dir.split('\\').skip(1).any(|p| p == "games" || p.ends_with(" games")))
}
fn installed(lower: &str) -> bool {
    let rest = lower.get(3..).unwrap_or_default();
    rest.starts_with(r"program files\") || rest.starts_with(r"program files (x86)\") || (rest.starts_with(r"users\") && rest.split('\\').nth(2) == Some("appdata"))
}
fn game_files(path: &str) -> bool {
    let p = Path::new(path);
    let (Some(dir), name) = (p.parent(), sys::stem(path)) else { return false };
    let lower = name.to_lowercase();
    if lower.ends_with("-win64-shipping") || lower.ends_with("-wingdk-shipping") || dir.join(format!("{name}_Data")).is_dir() || dir.join(format!("{name}.pck")).is_file() || BESIDE.iter().any(|f| dir.join(f).exists()) {
        return true;
    }
    // The folders above the program, as long as they still belong to it.
    dir.ancestors()
        .skip(1)
        .take(3)
        .take_while(|d| d.parent().is_some() && !d.file_name().is_some_and(|n| STOP.contains(&n.to_string_lossy().to_lowercase().as_str())))
        .any(|d| ABOVE.iter().any(|f| d.join(f).exists()))
}

/// Everything about programs that is read once and asked often.
pub struct Sorter {
    windows: HashSet<String>,
    learned: HashSet<String>,
    system: String,
}
impl Sorter {
    pub fn new(state: &serde_json::Value) -> Self {
        Self {
            windows: windows_games().into_iter().map(|p| p.to_lowercase()).collect(),
            learned: crate::state::list(state, "Learned").iter().filter_map(|x| Some(x.as_str()?.to_lowercase())).collect(),
            system: format!(r"{}\", sys::env("WINDIR").to_string_lossy().to_lowercase()),
        }
    }
    pub fn kind(&self, path: &str, app_id: Option<&str>, mb: f64) -> Kind {
        let lower = path.to_lowercase();
        let name = sys::stem(&lower);
        if path.is_empty() {
            return Kind::System;
        }
        if self.learned.contains(&lower) {
            return Kind::Game;
        }
        if app_id.is_none() && lower.starts_with(&self.system) {
            return Kind::System;
        }
        if like(name, EVERYDAY) || (name.starts_with("rockstar") && name.ends_with("launcher")) {
            return Kind::App;
        }
        // Its many small tools draw next to nothing.
        if lower.contains(r"\wallpaper_engine\") {
            return Kind::App;
        }
        let helper = helper(name);
        if !helper && self.windows.contains(&lower) {
            return Kind::Game;
        }
        if heavy(name) {
            return Kind::Creative;
        }
        if in_game_folder(&lower) || game_files(path) {
            return if helper { Kind::Helper } else { Kind::Game };
        }
        // A big user of the card is asked about, not guessed at.
        if mb > 700.0 {
            return Kind::Unsure;
        }
        if app_id.is_some() || installed(&lower) {
            return Kind::App;
        }
        Kind::Unsure
    }
}

/// Games Windows has recognised itself: the list behind Game Bar.
pub fn windows_games() -> Vec<String> {
    const AT: &str = r"System\GameConfigStore\Children";
    let Some(k) = Key::open(HKEY_CURRENT_USER, AT) else { return vec![] };
    k.children().iter().filter_map(|c| Key::open(HKEY_CURRENT_USER, &format!(r"{AT}\{c}"))?.text("MatchedExeFullPath")).filter(|p| p.contains('\\')).collect()
}

/// "Cyberpunk 2077" from its folder, or the program's own title.
pub fn game_name(path: &str) -> String {
    let parts: Vec<&str> = path.split('\\').collect();
    for (i, p) in parts.iter().enumerate() {
        let l = p.to_lowercase();
        let hit = (l == "common" && i > 0 && parts[i - 1].eq_ignore_ascii_case("steamapps")) || l == "xboxgames" || l == "games" || l.ends_with(" games");
        if hit && i + 2 < parts.len() {
            return parts[i + 1].to_string();
        }
    }
    crate::names::of_path(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sorter() -> Sorter {
        Sorter { windows: [r"d:\odd\thing.exe".to_string(), r"c:\users\x\.minecraft\javaw.exe".into()].into(), learned: [r"d:\loose\mygame.exe".to_string()].into(), system: r"c:\windows\".into() }
    }
    #[test]
    fn sorts_programs() {
        let s = sorter();
        for (path, id, mb, want) in [
            (r"C:\Windows\explorer.exe", None, 0.0, Kind::System),
            (r"C:\Windows\SystemApps\X\SearchHost.exe", Some("X!App"), 0.0, Kind::App),
            (r"C:\Program Files (x86)\Steam\steam.exe", None, 0.0, Kind::App),
            (r"D:\SteamLibrary\steamapps\common\wallpaper_engine\wallpaper64.exe", None, 0.0, Kind::App),
            (r"D:\SteamLibrary\steamapps\common\Some New Game\bin\game.exe", None, 0.0, Kind::Game),
            (r"D:\SteamLibrary\steamapps\common\Some New Game\UnityCrashHandler64.exe", None, 0.0, Kind::Helper),
            (r"D:\SteamLibrary\steamapps\common\wallpaper_engine\bin\apputil64.exe", None, 0.0, Kind::App),
            (r"C:\XboxGames\Halo\Content\halo.exe", Some("Halo!App"), 0.0, Kind::Game),
            (r"E:\x\Foo-Win64-Shipping.exe", None, 0.0, Kind::Game),
            (r"D:\odd\thing.exe", None, 0.0, Kind::Game),
            (r"D:\loose\mygame.exe", None, 0.0, Kind::Game),
            (r"C:\users\x\.minecraft\javaw.exe", None, 0.0, Kind::Game),
            (r"C:\Program Files\Blender Foundation\Blender 5.3\blender.exe", None, 0.0, Kind::Creative),
            (r"C:\Program Files\ElegooSlicer\elegoo-slicer.exe", None, 0.0, Kind::Creative),
            (r"C:\Program Files\obs-studio\bin\64bit\obs64.exe", None, 0.0, Kind::Creative),
            (r"C:\Program Files\Something\unknown.exe", None, 900.0, Kind::Unsure),
            (r"C:\Users\x\AppData\Local\PowerToys\PowerToys.exe", None, 10.0, Kind::App),
            (r"E:\tools\unknown.exe", None, 10.0, Kind::Unsure),
        ] {
            assert_eq!(s.kind(path, id, mb), want, "{path}");
        }
    }
    #[test]
    fn names_games_after_their_folder() {
        assert_eq!(game_name(r"D:\SteamLibrary\steamapps\common\Cyberpunk 2077\bin\x64\Cyberpunk2077.exe"), "Cyberpunk 2077");
        assert_eq!(game_name(r"D:\Games\The Quarry\SMG026\Binaries\Win64\TheQuarry-Win64-Shipping.exe"), "The Quarry");
    }
}
