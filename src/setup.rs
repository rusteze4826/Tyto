//! Installs the program and takes it away again. There is no installer of its own: a copy whose name says "setup" is one.
//!
//! It goes into the folder Windows has for programs of one user, so nobody has to be an administrator, and touches nothing
//! else but its entries in the Start menu, in the list of installed apps and, if wanted, among what opens with Windows.
use crate::ui::{Act, Base, Ui, IN};
use crate::{app, boot, host, pages, state, sys, tray, update};
use smooth_compose::Align;
use smooth_shapes::rect;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};
use std::time::Duration;
use windows::core::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Registry::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::WM_CLOSE;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Install,
    Done,
    Remove,
    Gone,
}
static STAGE: AtomicU8 = AtomicU8::new(0);
pub fn stage() -> Stage {
    [Stage::Install, Stage::Done, Stage::Remove, Stage::Gone][STAGE.load(Relaxed) as usize]
}
fn turn(to: Stage) {
    STAGE.store(to as u8, Relaxed);
}
#[derive(Clone)]
pub enum Step {
    /// Whether it is to open with Windows.
    Install(bool),
    /// Whether to put back every setting it has changed, and whether to delete its own settings too.
    Remove(bool, bool),
    Report,
}
impl Step {
    pub fn id(&self) -> &'static str {
        match self {
            Step::Install(_) => "install",
            Step::Remove(..) => "remove",
            Step::Report => "report",
        }
    }
}
/// Whether this copy is here to install or, with that word, to remove.
pub fn wanted(word: Option<&str>) -> bool {
    match word {
        Some("--remove") => {
            turn(Stage::Remove);
            true
        }
        None => sys::stem(&sys::exe()).to_lowercase().contains("setup"),
        w => w == Some("--setup"),
    }
}

// ---- Where things are ----
fn folder() -> PathBuf {
    #[cfg(feature = "shots")]
    if let Some(d) = std::env::var_os("TYTO_PROGRAMS") {
        return PathBuf::from(d).join(app::NAME);
    }
    sys::env("LOCALAPPDATA").join("Programs").join(app::NAME)
}
/// The name in Windows' lists. A copy that is only tried out has another one.
fn listed() -> String {
    format!("{}{}", app::NAME, if cfg!(feature = "shots") { " Test" } else { "" })
}
fn entry() -> String {
    format!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{}", listed())
}
fn shortcut() -> PathBuf {
    sys::env("APPDATA").join(r"Microsoft\Windows\Start Menu\Programs").join(format!("{}.lnk", listed()))
}
pub fn program() -> PathBuf {
    folder().join(app::FILE)
}
/// The version that is installed.
fn installed() -> Option<String> {
    program().is_file().then(|| sys::Key::open(HKEY_CURRENT_USER, &entry()).and_then(|k| k.text("DisplayVersion")).unwrap_or_default())
}
/// Windows lists it under Installed apps. When it has updated itself, the number there is that of the old one until this is called.
pub fn listed_as_it_is() {
    let own = sys::exe();
    let Some(k) = sys::Key::open(HKEY_CURRENT_USER, &entry()) else { return };
    let ours = k.text("DisplayIcon").is_some_and(|i| i.eq_ignore_ascii_case(&own));
    if ours && k.text("DisplayVersion").as_deref() != Some(app::VERSION) {
        if let Some(k) = sys::Key::create(HKEY_CURRENT_USER, &entry()) {
            k.set_text("DisplayVersion", app::VERSION);
        }
    }
}
/// Another copy that opens with Windows, whose settings are to come along.
fn elsewhere() -> Option<PathBuf> {
    let c = sys::Key::open(HKEY_CURRENT_USER, boot::RUN)?.text(boot::LISTED)?;
    let exe = PathBuf::from(c.split('"').nth(1)?);
    let dir = exe.parent()?.to_path_buf();
    (exe.is_file() && !dir.to_string_lossy().eq_ignore_ascii_case(&folder().to_string_lossy()) && dir.join(r"data\state.json").is_file()).then_some(dir)
}

// ---- Doing it ----
fn start(exe: &Path, words: &[&str]) -> Option<std::process::Child> {
    use std::os::windows::process::CommandExt;
    std::process::Command::new(exe).args(words).current_dir(exe.parent()?).creation_flags(NORMAL_PRIORITY_CLASS.0).spawn().ok()
}
/// Every part makes room, whichever copy it is of.
fn stop() -> bool {
    host::post(app::WATCH, tray::QUIT, 0);
    host::post(app::PANEL, WM_CLOSE, 0);
    host::gone(app::WATCH, 80) && host::gone(app::MUSIC, 40)
}
fn copy_all(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)?.flatten() {
        let there = to.join(e.file_name());
        if e.file_type()?.is_dir() {
            copy_all(&e.path(), &there)?;
        } else {
            std::fs::copy(e.path(), there)?;
        }
    }
    Ok(())
}
fn link(at: &Path, exe: &Path) -> Result<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        l.SetPath(&HSTRING::from(exe))?;
        l.SetWorkingDirectory(&HSTRING::from(exe.parent().unwrap_or(exe)))?;
        l.SetDescription(&HSTRING::from(app::ABOUT[0].1))?;
        l.cast::<IPersistFile>()?.Save(&HSTRING::from(at), true)
    }
}
fn install(open: bool) -> std::result::Result<(), String> {
    let (dir, exe) = (folder(), program());
    let own = std::fs::read(sys::exe()).map_err(|_| "This file cannot be read. Download it again.")?;
    let no = |e: std::io::Error| format!("{} cannot be written to (error {}). Nothing was changed.", dir.display(), e.raw_os_error().unwrap_or(0));
    std::fs::create_dir_all(&dir).map_err(no)?;
    let from = elsewhere();
    if !stop() {
        return Err(format!("{} is still open. Quit it from its icon in the tray, then try again.", app::NAME));
    }
    if let Some(from) = from.filter(|_| !dir.join(r"data\state.json").exists()) {
        copy_all(&from.join("data"), &dir.join("data")).map_err(no)?;
    }
    update::put(&exe, &own).map_err(no)?;
    // Only the program itself has to be there. Without the rest it works, so nothing of that ends it.
    if link(&shortcut(), &exe).is_err() {
        crate::fault::note("setup", "no shortcut", false);
    }
    if let Some(k) = sys::Key::create(HKEY_CURRENT_USER, &entry()) {
        let at = exe.to_string_lossy();
        for (name, v) in [("DisplayName", listed()), ("DisplayVersion", app::VERSION.into()), ("Publisher", app::NAME.into()), ("DisplayIcon", at.to_string()), ("InstallLocation", dir.to_string_lossy().into_owned()), ("UninstallString", format!("\"{at}\" --remove"))] {
            k.set_text(name, &v);
        }
        for (name, v) in [("NoModify", 1u32), ("NoRepair", 1), ("EstimatedSize", own.len() as u32 / 1024)] {
            k.set(name, REG_DWORD, &v.to_le_bytes());
        }
        if let Some(p) = update::page() {
            k.set_text("URLInfoAbout", &p);
        }
    }
    // The entries of that kind belong to the copy that is installed now, so it makes them itself.
    if let Some(mut c) = start(&exe, &["--opens-with-windows", if open { "on" } else { "off" }]) {
        let _ = c.wait();
    }
    start(&exe, &["--watch"]).ok_or("It is installed but did not start. Your antivirus may have stopped it.")?;
    if !(0..150).any(|_| tray::running().is_some() || { std::thread::sleep(Duration::from_millis(100)); false }) {
        return Err("It is installed but did not start. Your antivirus may have stopped it.".into());
    }
    Ok(())
}
fn remove(back: bool, data: bool) -> std::result::Result<(), String> {
    if back {
        pages::put_back();
    }
    if !stop() {
        return Err(format!("{} is still open. Quit it from its icon in the tray, then try again.", app::NAME));
    }
    pages::perform(pages::Job::WithWindows(false));
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(entry()));
    }
    let _ = std::fs::remove_file(shortcut());
    // Only what was put there. Should anything else be in the folder, both stay.
    let (dir, exe) = (sys::home(), PathBuf::from(sys::exe()));
    if data {
        for e in std::fs::read_dir(state::dir()).into_iter().flatten().flatten() {
            let _ = std::fs::remove_file(e.path());
        }
        let _ = std::fs::remove_dir(state::dir());
    }
    for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
        if e.path().extension().is_some_and(|x| x == "old" || x == "new") {
            let _ = std::fs::remove_file(e.path());
        }
    }
    // A program that runs cannot be deleted, but it can move. The folder for temporary files is cleared by Windows.
    let away = std::env::temp_dir().join(format!("removed-{}.tmp", std::process::id()));
    if std::fs::rename(&exe, &away).is_ok() {
        let _ = std::fs::remove_dir(&dir);
    }
    Ok(())
}
/// Returns what to tell when it did not go as asked.
pub fn perform(s: Step) -> Option<String> {
    match s {
        Step::Install(open) => match install(open) {
            Ok(()) => {
                #[cfg(feature = "diag")]
                let _ = start(&program(), &["--report"]).map(|mut c| c.wait());
                turn(Stage::Done);
                None
            }
            Err(e) => Some(e),
        },
        Step::Remove(back, data) => match remove(back, data) {
            Ok(()) => {
                turn(Stage::Gone);
                None
            }
            Err(e) => Some(e),
        },
        Step::Report => {
            #[cfg(feature = "diag")]
            {
                let exe = if program().is_file() { program() } else { sys::exe().into() };
                let _ = start(&exe, &["--report"]).map(|mut c| c.wait());
                return Some("The report on your desktop is new. Open it, select all, copy, and paste it where you were asked to.".into());
            }
            #[cfg(not(feature = "diag"))]
            None
        }
    }
}
/// The same without the window, for checking.
#[cfg(feature = "shots")]
pub fn by_word(what: &str, on: bool) -> i32 {
    let said = perform(if what == "install" { Step::Install(on) } else { Step::Remove(false, on) });
    let _ = std::fs::write(std::env::var("TYTO_SAID").unwrap_or_default(), said.as_deref().unwrap_or("done"));
    said.is_some() as i32
}
/// Starts what is installed, with its window open.
pub fn open() {
    start(&program(), &[]);
}

// ---- Its page ----
pub fn page(ui: &mut Ui, m: &Base) {
    let (x, w) = (ui.x + IN, ui.w - 2.0 * IN);
    let text = |ui: &mut Ui, title: &str, t: &str| {
        ui.y += 12.0;
        ui.y += ui.para(title, x, ui.y, w, 15.0, 600, ui.pal.text) + 5.0;
        ui.y += ui.para(t, x, ui.y, w, 12.5, 400, ui.pal.dim) + 12.0;
    };
    let buttons = |ui: &mut Ui, main: Option<(&str, Act)>, other: &str| {
        ui.y += 4.0;
        let mut at = ui.x;
        if let Some((label, act)) = main {
            at = ui.button(label, at, true, Some(act));
        }
        ui.button(other, at, false, Some(Act::Leave(false)));
        ui.y += 32.0;
    };
    match m.stage {
        Stage::Install => {
            let had = installed();
            let moves = had.is_none() && elsewhere().is_some();
            ui.card(|ui| {
                let title = match &had {
                    Some(v) if v != app::VERSION && !v.is_empty() => format!("Update {} {v} to {}", app::NAME, app::VERSION),
                    Some(_) => format!("Install {} again", app::NAME),
                    None => format!("Install {}", app::NAME),
                };
                text(ui, &title, app::PROMISE);
                for (name, what) in app::ABOUT {
                    ui.fill(rect(x, ui.y + 6.0, 6.0, 6.0), 3.0, ui.pal.accent);
                    ui.line(name, rect(x + 16.0, ui.y, w - 16.0, 18.0), 13.0, 600, ui.pal.text, Align::Left);
                    ui.y += 20.0;
                    ui.y += ui.para(what, x + 16.0, ui.y, w - 16.0, 12.0, 400, ui.pal.dim) + 9.0;
                }
                ui.y += 4.0;
            });
            if let Some(t) = pages::fits() {
                ui.card(|ui| {
                    ui.y += 12.0;
                    ui.y += ui.para(&t, x, ui.y, w, 12.0, 400, ui.pal.dim) + 12.0;
                });
            }
            ui.card(|ui| ui.option(m, "opens", Act::Pick(0), "Open with Windows", "Sits in the tray and uses next to no processor time while nothing happens.", m.picks[0]));
            if moves {
                ui.say("The settings of the copy you have now come along. That copy stays where it is; you can delete it later.");
            }
            if m.is_busy("install") {
                ui.y += 4.0;
                ui.button(if cfg!(feature = "diag") { "Installing and testing, up to two minutes" } else { "One moment" }, ui.x, false, None);
                ui.y += 32.0;
            } else {
                let label = if had.is_some() { "Install again" } else { "Install" };
                buttons(ui, Some((label, Act::Do(pages::Job::Setup(Step::Install(m.picks[0]))))), "Cancel");
            }
        }
        Stage::Done => {
            ui.card(|ui| text(ui, &format!("{} is installed", app::NAME), &format!("Its icon is in the tray, next to the clock; Windows may keep it behind the small arrow there. You also find {} in the Start menu.", app::NAME)));
            if let Some((title, t)) = app::AFTER {
                ui.card(|ui| text(ui, title, t));
            }
            if cfg!(feature = "diag") {
                ui.card(|ui| {
                    text(ui, "The test report is on your desktop", "Open \u{201c}Tyto bug report\u{201d}, select all, copy, and paste it where you were asked to. It holds no names, files or songs of yours. Use Tyto for a while; faults that come later are added to it.");
                });
            }
            buttons(ui, Some((&format!("Open {}", app::NAME), Act::Leave(true))), "Close");
        }
        Stage::Remove => {
            ui.card(|ui| text(ui, &format!("Remove {}?", app::NAME), "It goes from this folder, the Start menu and the list of apps."));
            ui.card(|ui| {
                if let Some(what) = pages::BACK {
                    ui.option(m, "back", Act::Pick(1), "Put everything back first", what, m.picks[1]);
                }
                ui.option(m, "data", Act::Pick(2), "Delete its settings too", "Off, they are there again should you install it once more.", m.picks[2]);
            });
            if m.is_busy("remove") {
                ui.y += 4.0;
                ui.button("One moment", ui.x, false, None);
                ui.y += 32.0;
            } else {
                buttons(ui, Some(("Remove", Act::Do(pages::Job::Setup(Step::Remove(pages::BACK.is_some() && m.picks[1], m.picks[2]))))), "Cancel");
            }
        }
        Stage::Gone => {
            ui.card(|ui| text(ui, &format!("{} is gone", app::NAME), if m.picks[2] { "Nothing of it is left." } else { "Its settings are still there, should you install it once more." }));
            buttons(ui, None, "Close");
        }
    }
    ui.y += 8.0;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stages_come_back_as_they_were_set() {
        for s in [Stage::Done, Stage::Remove, Stage::Gone, Stage::Install] {
            turn(s);
            assert_eq!(stage(), s);
        }
    }
    #[test]
    fn a_folder_is_copied_with_what_is_in_it() {
        let d = std::env::temp_dir().join(format!("tyto-copy-{}", std::process::id()));
        std::fs::create_dir_all(d.join("a").join("b")).unwrap();
        std::fs::write(d.join("a").join("b").join("c.txt"), "x").unwrap();
        copy_all(&d.join("a"), &d.join("z")).unwrap();
        assert_eq!(std::fs::read_to_string(d.join("z").join("b").join("c.txt")).unwrap(), "x");
        std::fs::remove_dir_all(&d).unwrap();
    }
}
