//! What goes wrong inside Tyto itself, and what to hand on about it.
//!
//! Only where in the program it happened and the number Windows gave are kept, never a name of a file or a program: the report
//! is made to be pasted somewhere.
use crate::{app, rig, state, sys};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::time::{Duration, Instant};

const KEPT: usize = if cfg!(feature = "diag") { 40 } else { 8 };
const SEEN: &str = "FaultsSeen";

fn file() -> std::path::PathBuf {
    state::dir().join("faults.json")
}
fn list() -> Vec<Value> {
    std::fs::read_to_string(file()).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).and_then(|v| v.as_array().cloned()).unwrap_or_default()
}
/// The newest comes first; the same again only counts.
fn with(mut l: Vec<Value>, part: &str, code: &str, hard: bool, now: u64) -> Vec<Value> {
    let same = l.iter().position(|v| v["Part"] == part && v["Code"] == code).map(|i| l.remove(i));
    let times = same.and_then(|v| v["Times"].as_u64()).unwrap_or(0) + 1;
    l.insert(0, json!({ "Part": part, "Code": code, "Hard": hard, "Times": times, "When": now }));
    l.truncate(KEPT);
    l
}
/// `hard`: something stopped because of it, so it is brought up. All others are only in the report.
pub fn note(part: &str, code: &str, hard: bool) {
    thread_local!(static LAST: RefCell<Option<(String, Instant)>> = const { RefCell::new(None) });
    // Something drawn goes wrong as often as it is drawn.
    let again = LAST.with(|l| l.try_borrow_mut().is_ok_and(|mut l| {
        let again = l.as_ref().is_some_and(|l| l.0 == code && l.1.elapsed() < Duration::from_secs(60));
        if !again {
            *l = Some((code.into(), Instant::now()));
        }
        again
    }));
    if !again {
        let _ = std::fs::create_dir_all(state::dir());
        let _ = std::fs::write(file(), Value::from(with(list(), part, code, hard, sys::now())).to_string());
        log(&format!("fault in {part}: {code}{}", if hard { ", it stopped" } else { "" }));
    }
}
/// A line in the log. Only the build for finding faults keeps one.
pub fn log(what: &str) {
    if cfg!(feature = "diag") {
        use std::io::Write;
        let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
        let job = std::env::args().nth(1).unwrap_or("panel".into());
        let line = format!("{:02}:{:02}:{:02}.{:03} {} {what}\n", t.wHour, t.wMinute, t.wSecond, t.wMilliseconds, job.trim_start_matches('-'));
        let to = log_file();
        let _ = std::fs::create_dir_all(state::dir());
        if std::fs::metadata(&to).is_ok_and(|m| m.len() > 400_000) {
            let _ = std::fs::remove_file(&to);
        }
        let _ = std::fs::OpenOptions::new().append(true).create(true).open(to).and_then(|mut f| f.write_all(line.as_bytes()));
    }
}
pub fn log_file() -> std::path::PathBuf {
    state::dir().join("log.txt")
}
/// Every end that was not meant to be is noted before it comes. `job`: what this process does.
pub fn listen(job: &'static str) {
    std::panic::set_hook(Box::new(move |p| {
        let at = p.location().map_or(String::new(), |l| format!("{}:{}", l.file().rsplit(['\\', '/']).next().unwrap_or_default(), l.line()));
        // Words that were put together may have names in them.
        let why = p.payload().downcast_ref::<&'static str>().copied().unwrap_or("panic");
        // The one that looks things up is replaced without anybody noticing.
        note(job, &format!("{at} {why}"), job != "look");
    }));
}
/// Whether something stopped that nobody has seen to yet.
pub fn open(st: &Value) -> bool {
    let seen = st[SEEN].as_u64().unwrap_or(0);
    list().iter().any(|v| v["Hard"] == true && v["When"].as_u64() > Some(seen))
}
pub fn clear() {
    state::edit(|v| v[SEEN] = sys::now().into());
}

fn code(ids: &[&str]) -> String {
    format!("{}-{}-{}", app::SHORT, app::VERSION, if ids.is_empty() { "none".into() } else { ids.join("+") })
}
fn write(st: &Value, ids: &[&str], faults: &[Value], windows: &str, now: u64) -> String {
    let on: Vec<&str> = ["AutoSort", "GameMode", "AutoRecord", "DesktopIcons", "OpenWithWindows"].into_iter().filter(|k| state::on(st, k)).collect();
    let mut out = format!("{} error report\nCode: {}\nWindows: {windows}\nSwitched on: {}\n", app::NAME, code(ids), on.join(", "));
    for f in faults {
        let (part, what, n) = (f["Part"].as_str().unwrap_or_default(), f["Code"].as_str().unwrap_or_default(), f["Times"].as_u64().unwrap_or(1));
        out += &format!("Fault: {part}, {what}, {n} times, last {}\n", sys::ago(f["When"].as_u64().unwrap_or(0), now));
    }
    out
}
/// What can be copied when something is wrong.
pub fn report(ids: &[&str]) -> String {
    write(&state::read(), ids, &list(), &rig::windows(), sys::now())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_same_again_only_counts() {
        let l = (0..20).fold(vec![], |l, i| with(l, "wheel", if i % 2 == 0 { "0x1" } else { "0x2" }, false, i));
        assert_eq!((l.len(), l[0]["Code"].as_str(), l[0]["Times"].as_u64(), l[0]["When"].as_u64()), (2, Some("0x2"), Some(10), Some(19)));
        assert_eq!((0..60).fold(vec![], |l, i| with(l, "wheel", &i.to_string(), false, i)).len(), KEPT);
    }
    #[test]
    fn a_report_names_no_program_and_no_file() {
        let t = write(&json!({ "AutoSort": true, "GameMode": false, "Rules": { "secret.exe": 1 } }), &["restart"], &with(vec![], "wheel", "0x887a0005", true, 0), "26300.1", 0);
        assert!(t.contains("-restart\n") && t.contains("wheel, 0x887a0005, 1 times") && t.contains("Switched on: AutoSort\n"), "{t}");
        assert!(!t.to_lowercase().contains("secret") && !t.contains("Users"), "{t}");
    }
}
