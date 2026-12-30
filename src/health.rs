//! Whether everything still is as it was set up, and what to do when it is not.
//!
//! Updates of Windows and of the graphics driver like to put settings back. The look around happens in a process
//! of its own that ends right after, so the part that stays in the tray never grows. What can be repaired without asking
//! is repaired; the rest turns the icon red and is listed in the panel, each with its way out.
use crate::gpu::{self, App, Wait};
use crate::tweaks::{self, Now, Tweak};
use crate::names::Mood;
use crate::{boot, desk, fault, library, look, rig, state, sys, watch};
use serde_json::{json, Value};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Debug, PartialEq)]
pub enum Fix {
    /// Only advice.
    None,
    Driver,
    /// The programs to close and open, by number and name.
    Restart(Vec<(u32, String)>),
    Tweak(&'static str),
    Startup,
    State,
    /// Bring the desktop and the wheel back in order.
    Desk,
    /// A fault of our own, once it was looked at.
    Fault,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Issue {
    pub id: String,
    pub title: String,
    pub text: String,
    /// The words on its button.
    pub button: &'static str,
    pub fix: Fix,
    /// Can be left as it is; then it is not brought up again.
    pub keep: bool,
}

/// What was found, before anybody judges it.
#[derive(Default)]
pub struct Facts {
    unreadable: bool,
    auto: bool,
    settled: bool,
    /// The card answers, or there never was one.
    card: bool,
    /// There are two chips to choose from.
    choice: bool,
    /// The laptop is not plugged in.
    battery: bool,
    waiting: Vec<App>,
    /// Changed by Tyto, and back again.
    reset: Vec<&'static Tweak>,
    /// Was right without Tyto, and no longer is.
    changed: Vec<&'static Tweak>,
    startup_gone: bool,
    /// What the file wheel has reported.
    desk: Option<String>,
    /// Tyto itself has stopped somewhere.
    fault: bool,
}
/// Less than this is not worth closing a program for.
const WORTH: f64 = 40.0;

impl Facts {
    pub fn read(st: &Value, card: Option<&gpu::Card>, apps: &[App]) -> Facts {
        let seen: Vec<&str> = state::list(st, "Seen").iter().filter_map(Value::as_str).collect();
        let open = || tweaks::ALL.iter().filter(|t| t.now(st) == Now::Open);
        let ours = |t: &Tweak| !state::originals(st, &t.feature()).is_empty();
        Facts {
            unreadable: !state::readable(),
            auto: state::on(st, "AutoSort"),
            settled: gpu::settled(st),
            card: card.is_some() || !st["Card"].is_string(),
            choice: card.is_some_and(|c| c.two),
            battery: !rig::plugged_in(),
            waiting: gpu::rows(apps).into_iter().filter(|a| a.wait == Wait::Restart).collect(),
            reset: open().filter(|t| ours(t)).collect(),
            changed: open().filter(|t| !ours(t) && seen.contains(&t.id)).collect(),
            startup_gone: state::on(st, "OpenWithWindows") && !boot::registered(),
            desk: desk::trouble().filter(|_| state::on(st, "DesktopIcons")),
            fault: fault::open(st),
        }
    }
    pub fn judge(&self) -> Vec<Issue> {
        let r = rig::here();
        let (low, high) = (r.low(), r.high());
        let mut out = vec![];
        let mut add = |id: &str, title: String, text: String, button, fix, keep| out.push(Issue { id: id.into(), title, text, button, fix, keep });
        if self.unreadable {
            add("state", "Tyto cannot read its settings".into(), "The file is damaged, so nothing is switched or recorded. The last good copy can take its place.".into(), "Use last copy", Fix::State, false);
            return out;
        }
        if self.fault {
            add("fault", "Part of Tyto has crashed".into(), "It was started again, and your files and settings are fine. If this comes back, copy the error report below.".into(), "Clear", Fix::Fault, false);
        }
        if !self.card {
            add("card", "The graphics card does not answer".into(), format!("Games run on {low} until it is back. {}", r.asleep()), "", Fix::None, false);
        } else if self.auto && !self.settled && self.choice {
            add("driver", format!("NVIDIA sends apps to the {high} again"), "The driver was reset, probably by an update, and did not take the setting back.".into(), "Set it again", Fix::Driver, false);
        }
        let mb: f64 = self.waiting.iter().map(|a| a.mb).sum();
        if mb >= WORTH && self.choice {
            let names: Vec<&str> = self.waiting.iter().map(|a| a.name.as_str()).collect();
            let n = names.len();
            let (title, them, button) = if n == 1 { (format!("{} still uses the {high}", names[0]), "It has", "Restart it") } else { (format!("{n} apps still use the {high}"), "Each has", "Restart them") };
            let text = format!("{} started before the switch and {} about {}. A running app cannot change chips. {them} to close and open once.{}", enumerate(&names, 4), if n == 1 { "holds" } else { "hold" }, crate::ui::size(mb), if self.battery { format!(" Until then the {high} may stay awake, which drains the battery.") } else { String::new() });
            let who = self.waiting.iter().flat_map(|a| a.roots.iter().map(|r| (*r, a.name.clone()))).collect();
            add("restart", title, text, button, Fix::Restart(who), false);
        }
        for t in &self.reset {
            add(t.id, format!("No longer set: {}", t.name), "You changed this with Tyto, and an update or another program undid it. If that was you, leave it.".into(), t.button, Fix::Tweak(t.id), true);
        }
        for t in &self.changed {
            add(t.id, format!("No longer set: {}", t.name), "It was set for games before. An update or another program may have changed it. If that was you, leave it.".into(), t.button, Fix::Tweak(t.id), true);
        }
        if self.startup_gone {
            add("startup", "Tyto no longer opens with Windows".into(), "Without that, nothing is checked after you sign in.".into(), "Turn on again", Fix::Startup, true);
        }
        match self.desk.as_deref() {
            None => {}
            Some("windows") => add("desk-windows", "Windows hides your desktop icons".into(), "\u{201c}Show desktop icons\u{201d} is off in Windows, so nothing can fly out of the file wheel.".into(), "Show them", Fix::Desk, false),
            Some("list") => add("desk-list", "The desktop does not answer".into(), "Explorer did not say which icons there are, so they cannot fly out. Your files are fine.".into(), "Try again", Fix::Desk, false),
            Some(_) => add("desk-stopped", "The file wheel has stopped".into(), "Your desktop icons are showing again, and the left edge does nothing until it is back.".into(), "Start again", Fix::Desk, false),
        }
        out
    }
}
/// What is wrong with the desktop has an owl of its own.
pub fn about_desk(id: &str) -> bool {
    id.starts_with("desk-")
}
/// "A, B and 3 more".
fn enumerate(names: &[&str], most: usize) -> String {
    match names {
        [] => String::new(),
        [one] => one.to_string(),
        n if n.len() > most => format!("{} and {} more", n[..most - 1].join(", "), n.len() - most + 1),
        n => format!("{} and {}", n[..n.len() - 1].join(", "), n[n.len() - 1]),
    }
}
pub fn issues(st: &Value, card: Option<&gpu::Card>, apps: &[App]) -> Vec<Issue> {
    Facts::read(st, card, apps).judge()
}
/// The setting stays as it is now, and nobody is asked again.
pub fn keep(id: &str) {
    match id {
        "startup" => state::set("OpenWithWindows", false),
        _ => {
            if let Some(t) = tweaks::find(id) {
                state::forget(&state::originals(&state::read(), &t.feature()));
            }
            state::edit(|v| state::list_mut(v, "Seen").retain(|s| s != id));
        }
    }
}

// ---- The look around ----
fn file() -> std::path::PathBuf {
    state::dir().join("health.json")
}
/// What the last look around found: titles of what needs fixing, the owl that goes with it, and something to announce.
pub fn last() -> (Vec<String>, Mood, Option<String>) {
    let v: Value = std::fs::read_to_string(file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let titles = state::list(&v, "Titles").iter().filter_map(|t| Some(t.as_str()?.to_string())).collect();
    let ids: Vec<&str> = state::list(&v, "Ids").iter().filter_map(Value::as_str).collect();
    (titles, mood(&ids), v["Note"].as_str().map(Into::into))
}
fn mood(ids: &[&str]) -> Mood {
    let desk = ids.iter().filter(|i| about_desk(i)).count();
    match (ids.len() - desk, desk) {
        (0, 0) => Mood::Good,
        (_, 0) => Mood::Bad,
        (0, _) => Mood::Desk,
        _ => Mood::Both,
    }
}
/// What to say, if anything: repairs and new problems, or that an update did no harm.
fn note(repaired: bool, updated: bool, new: &[&Issue], all: usize) -> Option<String> {
    let fixed = "An update sent apps back to the graphics card. Tyto has set it right.";
    match new {
        [] if repaired => Some(format!("Set right after an update\n{fixed}")),
        [] if updated && all == 0 => Some("Windows was updated\nEverything Tyto set is still in place.".into()),
        [] => None,
        [one] => Some(format!("{}\n{}", one.title, one.text)),
        many => Some(format!("{} things need fixing\n{}", many.len(), many.iter().map(|i| i.title.as_str()).collect::<Vec<_>>().join(". "))),
    }
}
/// `start`: the first time after signing in, when an update may just have been through; then the driver itself is asked.
pub fn check(start: bool) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        crate::telemetry::step_back();
        // One at a time; the later one sees what the earlier one did.
        let Ok(one) = CreateMutexW(None, false, crate::host::own(w!("TytoChecking"), w!("TytoTestChecking"))).map(sys::Handle) else { return };
        WaitForSingleObject(one.0, 30_000);
    }
    if start {
        look::drop_ring();
    }
    if start {
        gpu::tidy(&state::read());
    }
    let st = state::read();
    let (mut repaired, mut touched) = (false, false);
    let card = gpu::card();
    let word = rig::here().high();
    if card.is_some() && st["Card"] != word {
        state::edit(|v| v["Card"] = word.into());
    }
    let apps = |st: &Value| card.as_ref().map_or(vec![], |c| gpu::on_card(c, &crate::sorter::Sorter::new(st), st));
    // With only the card switched on there is nowhere to send anything, and what is set already waits for better times.
    if state::on(&st, "AutoSort") && card.is_some_and(|c| c.two) {
        let settled = gpu::settled(&st);
        let was = !st["DriverStamp"].is_null();
        let reset = was && (!settled || start && !gpu::driver_holds());
        let wiped = gpu::wiped(&st);
        if reset || wiped {
            state::edit(|v| v["DriverStamp"] = Value::Null);
        }
        if reset || wiped || !settled || library::changed() || gpu::stray(&apps(&st)) {
            let ok = gpu::free(wiped);
            (repaired, touched) = (ok && (reset || wiped), true);
        }
    }
    let st = state::read();
    let found = issues(&st, card.as_ref(), &apps(&st));

    let build = rig::windows();
    let updated = st["Build"].as_str().is_some_and(|b| b != build);
    let right: Vec<&str> = tweaks::ALL.iter().filter(|t| t.now(&st) == Now::Already).map(|t| t.id).collect();
    let seen = state::list(&st, "Seen");
    if st["Build"] != build.as_str() || right.iter().any(|id| !seen.iter().any(|s| s == id)) {
        state::edit(|v| {
            v["Build"] = build.clone().into();
            let l = state::list_mut(v, "Seen");
            for id in right {
                if !l.iter().any(|s| s == id) {
                    l.push(id.into());
                }
            }
        });
    }

    let before: Value = std::fs::read_to_string(file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let known = state::list(&before, "Ids");
    let new: Vec<&Issue> = found.iter().filter(|i| !known.iter().any(|k| *k == i.id.as_str())).collect();
    let say = note(repaired, updated, &new, found.len());
    let ids: Vec<&str> = found.iter().map(|i| i.id.as_str()).collect();
    let titles: Vec<&str> = found.iter().map(|i| i.title.as_str()).collect();
    let _ = std::fs::create_dir_all(state::dir());
    let _ = std::fs::write(file(), json!({ "Ids": ids, "Titles": titles, "Note": say }).to_string());
    if let Some(h) = watch::running() {
        unsafe {
            let _ = PostMessageW(Some(h), watch::HEALTH, WPARAM(touched as usize), LPARAM(0));
        }
    }
}

/// Windows' own switch for the icons, if that is what is wrong; then the wheel starts anew.
pub fn repair_desk() {
    if desk::off_in_windows() {
        if let Some(view) = desk::layer().and_then(|l| unsafe { GetParent(l) }.ok()) {
            const TOGGLE: usize = 0x7402;
            // An Explorer that hangs must not take this along.
            unsafe { SendMessageTimeoutW(view, WM_COMMAND, WPARAM(TOGGLE), LPARAM(0), SMTO_ABORTIFHUNG, 2000, None) };
        }
    }
    desk::report(None);
    watch::tell(watch::DESK_ANEW);
    watch::tell(watch::RELOAD);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sorter::Kind;
    fn app(name: &str, mb: f64, root: u32) -> App {
        App { key: name.into(), name: name.into(), mb, kind: Kind::App, rule: 0, home: (name.into(), name.into()), roots: vec![root], wait: Wait::Restart }
    }
    fn well() -> Facts {
        Facts { auto: true, settled: true, card: true, choice: true, ..Default::default() }
    }
    #[test]
    fn nothing_to_say_when_all_is_well() {
        assert!(well().judge().is_empty());
        assert!(Facts { auto: false, settled: false, ..well() }.judge().is_empty(), "switched off is not a fault");
        assert!(Facts { waiting: vec![app("Small", 12.0, 1)], ..well() }.judge().is_empty());
        assert!(Facts { waiting: vec![app("Big", 900.0, 1)], settled: false, choice: false, ..well() }.judge().is_empty(), "with one chip there is nowhere else to go");
    }
    #[test]
    fn every_fault_says_what_it_is_and_how_to_end_it() {
        let t = tweaks::find("background-recording").unwrap();
        let all = Facts { settled: false, waiting: vec![app("A", 60.0, 1), app("B", 30.0, 2)], reset: vec![t], changed: vec![tweaks::find("memory-integrity").unwrap()], startup_gone: true, ..well() }.judge();
        assert_eq!(all.iter().map(|i| i.id.as_str()).collect::<Vec<_>>(), ["driver", "restart", "background-recording", "memory-integrity", "startup"]);
        assert!(all.iter().all(|i| !i.text.is_empty() && !i.button.is_empty() && i.title.chars().count() < 60));
        assert_eq!(all[1].fix, Fix::Restart(vec![(1, "A".into()), (2, "B".into())]));
        assert!(all[1].text.starts_with("A and B started before the switch and hold about 90 MB."), "{}", all[1].text);
        assert_eq!(Facts { fault: true, ..well() }.judge()[0].fix, Fix::Fault);
        assert_eq!(Facts { unreadable: true, ..Default::default() }.judge().len(), 1, "without settings nothing else can be judged");
    }
    #[test]
    fn away_from_the_plug_it_says_what_that_costs() {
        let on = |battery| Facts { waiting: vec![app("Big", 900.0, 1)], battery, ..well() }.judge().remove(0).text;
        assert!(on(true).ends_with("drains the battery.") && !on(false).contains("battery"));
    }
    #[test]
    fn announces_what_is_new_and_only_that() {
        let i = Facts { settled: false, ..well() }.judge();
        assert!(note(false, true, &[&i[0]], 1).unwrap().starts_with("NVIDIA sends apps"));
        assert_eq!(note(false, false, &[], 1), None);
        assert!(note(false, true, &[], 0).unwrap().starts_with("Windows was updated"));
        assert_eq!(note(false, true, &[], 1), None, "an old problem is still there: do not say all is well");
        assert!(note(true, true, &[], 0).unwrap().starts_with("Set right"));
    }
    #[test]
    fn the_desktop_has_an_owl_of_its_own() {
        assert_eq!([&[][..], &["driver"], &["desk-list"], &["driver", "desk-list"]].map(mood), [Mood::Good, Mood::Bad, Mood::Desk, Mood::Both]);
        for (what, id) in [("windows", "desk-windows"), ("list", "desk-list"), ("draw", "desk-stopped"), ("stopped", "desk-stopped")] {
            let i = &Facts { desk: Some(what.into()), ..well() }.judge()[0];
            assert!(i.id == id && about_desk(&i.id) && !i.button.is_empty() && i.fix == Fix::Desk);
        }
    }
    #[test]
    fn long_lists_are_cut_short() {
        assert_eq!(enumerate(&["A"], 4), "A");
        assert_eq!(enumerate(&["A", "B", "C", "D"], 4), "A, B, C and D");
        assert_eq!(enumerate(&["A", "B", "C", "D", "E"], 4), "A, B, C and 2 more");
    }
}
