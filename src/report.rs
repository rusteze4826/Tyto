//! Finding out why something does not work on another PC. Only in the test build.
//!
//! Every part is tried in a process of its own with a time limit, so that one that crashes or hangs costs one line of the
//! report and not the report. What comes out goes to the desktop as one text file, to be read by somebody else: names of
//! people, folders, songs and programs are not written down in the first place, and what looks like one is taken out at the
//! end.
use crate::{app, desk, fault, files, gpu, health, light, media, pages, panel, rig, sorter, startup, state, sys, telemetry, tray, tweaks, update};
use std::fmt::Write;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use windows::Win32::System::Com::*;
use windows::Win32::System::ProcessStatus::*;
use windows::Win32::System::Threading::*;

/// What is tried, what it is about, and how many seconds it may take.
const PARTS: &[(&str, &str, u64)] = &[
    ("laptop", "The laptop and its chips", 10),
    ("windows", "Windows options and startup", 25),
    ("card", "The graphics card and who uses it", 15),
    ("sensors", "Clocks, heat and power", 15),
    ("pages", "Painting the pages", 40),
    ("looks", "Painting the lights", 60),
    ("sound", "Listening to the sound", 15),
    ("pointer", "Who has the mouse", 10),
    ("desktop", "Desktop icons", 15),
    ("files", "Files for the wheel", 25),
    ("net", "Reaching GitHub for updates", 20),
];

fn place() -> PathBuf {
    files::desktop().unwrap_or_else(std::env::temp_dir).join("Tyto bug report.txt")
}

// ---- One part, in a process of its own ----
/// Writes line by line, so that what was found before a crash is there.
struct Out(PathBuf);
impl Out {
    fn say(&self, line: impl AsRef<str>) {
        use std::io::Write;
        let _ = std::fs::OpenOptions::new().append(true).create(true).open(&self.0).and_then(|mut f| f.write_all(format!("{}\n", line.as_ref()).as_bytes()));
    }
}
pub fn probe(name: &str, to: &str) -> i32 {
    unsafe {
        let _ = CoInitializeEx(None, if name == "sound" { COINIT_MULTITHREADED } else { COINIT_APARTMENTTHREADED });
    }
    let o = Out(to.into());
    match name {
        "laptop" => laptop(&o),
        "windows" => windows(&o),
        "card" => card(&o),
        "sensors" => o.say(telemetry::probe()),
        "pages" => painted(&o),
        "looks" => {
            if let Err(e) = light::probe(&|l| o.say(l)) {
                o.say(format!("FAILED {e:?}"));
            }
        }
        "sound" => sound(&o),
        "pointer" => pointer(&o),
        "desktop" => desktop(&o),
        "files" => {
            let t = Instant::now();
            let opened = files::Opened::default().read().len();
            o.say(format!("opened lately {opened} ({} ms)", t.elapsed().as_millis()));
            o.say(format!("newest in the folders {} ({} ms)", files::mine().len(), t.elapsed().as_millis()));
            o.say(format!("on the desktop {}, apps {} ({} ms)", files::lying().len(), files::apps(sys::now()).len(), t.elapsed().as_millis()));
        }
        "net" => match update::get("https://github.com/robots.txt", 1 << 20) {
            Ok((status, b)) => o.say(format!("answered {status}, {} bytes", b.len())),
            Err(e) => o.say(format!("FAILED {e}")),
        },
        _ => return 2,
    }
    0
}
fn laptop(o: &Out) {
    let (all, half) = pages::laptop();
    for (k, v) in all {
        o.say(format!("{k}: {}", v.replace('\n', " | ")));
    }
    let r = rig::here();
    o.say(format!("maker {:?}, words {} / {}, choice {}, one memory module {half}, plugged in {}", r.maker.name, r.low(), r.high(), r.choice(), rig::plugged_in()));
    for c in r.inner.iter().chain(&r.card) {
        o.say(format!("chip {:04x}:{:04x} {}, {:.0} MB, screen on it {}", c.vendor, c.id, c.name, c.mb, c.screen));
    }
    for s in rig::screens() {
        o.say(format!("screen {}x{} at {} Hz, best {} Hz", s.size.0, s.size.1, s.hz, s.best));
    }
}
fn windows(o: &Out) {
    let st = state::read();
    o.say(format!("Windows {}, build {}", rig::windows(), rig::build()));
    let all: Vec<String> = tweaks::ALL.iter().map(|t| format!("{} {:?}", t.id, t.now(&st))).collect();
    o.say(format!("options: {}", all.join(", ")));
    let l = startup::list();
    o.say(format!("startup programs {}, of them on {}; Smooth there {}", l.len(), l.iter().filter(|i| i.on).count(), startup::has_smooth()));
}
fn card(o: &Out) {
    let st = state::read();
    let Some(c) = gpu::card() else { return o.say("no graphics card answers") };
    let sorter = sorter::Sorter::new(&st);
    let apps = gpu::on_card(&c, &sorter, &st);
    o.say(format!("another chip is on too {}, a screen hangs on the card {}, none on the other {}", c.two, c.screen, c.alone));
    o.say(format!("{:.0} MB usable, {:.0} MB in use, {} processes, {} programs", c.usable, gpu::used(&c), gpu::by_process(&c).len(), apps.len()));
    for a in &apps {
        o.say(format!("  a program with {:.0} MB, rule {}, {:?}", a.mb, a.rule, a.wait));
    }
    o.say(format!("driver default {:?}, settled {}, games Windows knows {}", gpu::driver_now(), gpu::settled(&st), sorter::windows_games().len()));
    let found: Vec<String> = health::issues(&st, Some(&c), &apps).into_iter().map(|i| i.id).collect();
    o.say(format!("to fix: {}", if found.is_empty() { "nothing".into() } else { found.join(", ") }));
}
fn painted(o: &Out) {
    let to = std::env::temp_dir().join(format!("tyto-page-{}.bmp", std::process::id()));
    for p in pages::Page::EVERY {
        let t = Instant::now();
        let r = panel::shot(p, None, None, &to.to_string_lossy());
        let size = std::fs::metadata(&to).map_or(0, |m| m.len());
        o.say(format!("{} {} ms, {} KB{}", p.name(), t.elapsed().as_millis(), size / 1024, r.map_or_else(|e| format!(" FAILED {e:?}"), |_| String::new())));
        let _ = std::fs::remove_file(&to);
    }
}
fn sound(o: &Out) {
    o.say(media::ways());
    media::listen(true);
    std::thread::sleep(Duration::from_secs(4));
    let h = media::heard();
    let loud = h.bars.iter().any(|b| *b > 0.01);
    o.say(format!("after 4 s: {}, energy {:.2}, beat {:.2} s, sure {:.2}", if loud { "hears something" } else { "silent (that is right if nothing was playing)" }, h.energy, h.every, h.sure));
    media::stop_listening();
}
fn desktop(o: &Out) {
    o.say(format!("icon layer found {}, icons switched off in Windows {}, trouble {:?}", desk::layer().is_some(), desk::off_in_windows(), desk::trouble()));
    match desk::read() {
        Ok(d) => {
            let t = Instant::now();
            let photos = desk::photos(&d).len();
            o.say(format!("{} icons of {} px, cell {:?}, {photos} photographed ({} ms)", d.items.len(), d.icon, d.cell, t.elapsed().as_millis()));
        }
        Err(e) => o.say(format!("FAILED {e:?}")),
    }
}
/// Whether anything holds the pointer or takes the clicks that are meant for others. Windows are named by their kind only.
fn pointer(o: &Out) {
    use windows::Win32::Foundation::*;
    use windows::Win32::UI::WindowsAndMessaging::*;
    let kind = |h: HWND| {
        let mut b = [0u16; 64];
        let n = unsafe { GetClassNameW(h, &mut b) } as usize;
        let ours = |c: &str| c.contains("Tyto");
        let c = String::from_utf16_lossy(&b[..n]);
        if h.is_invalid() { "nobody".into() } else if ours(&c) { c } else { format!("{c} (not Tyto)") }
    };
    unsafe {
        let (mut p, mut r) = (POINT::default(), RECT::default());
        let _ = (GetCursorPos(&mut p), GetClipCursor(&mut r));
        let (x, y, w, h) = (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN), GetSystemMetrics(SM_CXVIRTUALSCREEN), GetSystemMetrics(SM_CYVIRTUALSCREEN));
        o.say(format!("all screens {w}x{h} from {x},{y}; the pointer is at {},{} and kept within {},{} to {},{}{}", p.x, p.y, r.left, r.top, r.right, r.bottom, if r.right - r.left < w || r.bottom - r.top < h { ": SOMETHING HOLDS IT" } else { "" }));
        let mut g = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
        let _ = GetGUIThreadInfo(0, &mut g);
        o.say(format!("in front {}, holds the mouse {}, being moved {}, menu open {}", kind(GetForegroundWindow()), kind(g.hwndCapture), kind(g.hwndMoveSize), kind(g.hwndMenuOwner)));
        // Who would get a click, over all the screens.
        let mut all: Vec<(String, u32)> = vec![];
        let (across, down) = (32, 18);
        for i in 0..across * down {
            let at = POINT { x: x + w * (2 * (i % across) + 1) / (2 * across), y: y + h * (2 * (i / across) + 1) / (2 * down) };
            let k = kind(GetAncestor(WindowFromPoint(at), GA_ROOT));
            match all.iter_mut().find(|a| a.0 == k) {
                Some(a) => a.1 += 1,
                None => all.push((k, 1)),
            }
        }
        let ours: Vec<String> = all.iter().filter(|a| !a.0.contains("not Tyto") && a.0 != "nobody").map(|a| format!("{} {:.1} %", a.0, a.1 as f32 * 100.0 / (across * down) as f32)).collect();
        o.say(format!("clicks that go to Tyto now: {}", if ours.is_empty() { "none".into() } else { ours.join(", ") }));
    }
}
/// What the parts of it that run now cost.
fn running(o: &mut String) {
    let me = std::process::id();
    for (pid, name) in sys::processes() {
        if pid == me || !name.eq_ignore_ascii_case(app::FILE) {
            continue;
        }
        let Some(h) = sys::process(pid, PROCESS_QUERY_LIMITED_INFORMATION) else { continue };
        let job = sys::command_line(pid).and_then(|c| c.rsplit_once("--").map(|x| x.1.split_whitespace().next().unwrap_or_default().to_string())).unwrap_or("panel".into());
        let mut m = PROCESS_MEMORY_COUNTERS_EX { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
        let mut t = [Default::default(); 4];
        unsafe {
            let _ = GetProcessMemoryInfo(h.0, &mut m as *mut _ as *mut _, m.cb);
            let [a, b, k, u] = &mut t;
            let _ = GetProcessTimes(h.0, a, b, k, u);
        }
        let ms = |f: &windows::Win32::Foundation::FILETIME| ((f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64) / 10_000;
        let _ = writeln!(o, "{job}: {:.0} MB of its own, {} ms of processor time since it began {}", m.PrivateUsage as f64 / 1048576.0, ms(&t[2]) + ms(&t[3]), sys::ago(sys::started(&h), sys::now()));
    }
}

// ---- All of them ----
fn tried(name: &str, seconds: u64) -> String {
    let to = std::env::temp_dir().join(format!("tyto-{name}-{}.txt", std::process::id()));
    let _ = std::fs::remove_file(&to);
    let t = Instant::now();
    let Ok(mut c) = std::process::Command::new(sys::exe()).args(["--probe", name]).arg(&to).spawn() else { return "FAILED to start\n".into() };
    let end = loop {
        match c.try_wait() {
            Ok(Some(s)) => break s.code(),
            _ if t.elapsed().as_secs() >= seconds => {
                let _ = c.kill();
                let _ = c.wait();
                break None;
            }
            _ => std::thread::sleep(Duration::from_millis(50)),
        }
    };
    let mut out = std::fs::read_to_string(&to).unwrap_or_default();
    let _ = std::fs::remove_file(&to);
    match end {
        Some(0) => {}
        Some(n) => out += &format!("FAILED, it ended with {:#010x}\n", n as u32),
        None => out += &format!("FAILED, it did not come to an end within {seconds} s\n"),
    }
    let _ = writeln!(out, "[{:.1} s]", t.elapsed().as_secs_f32());
    out
}
/// Takes out what belongs to the person and not to the fault.
fn clean(text: &str, own: &[(String, &str)]) -> String {
    let mut out = text.to_string();
    for (what, with) in own.iter().filter(|w| w.0.chars().count() > 2) {
        // Without regard to upper and lower case, which Windows does not keep to either.
        let find = what.to_lowercase();
        let mut from = 0;
        while let Some(i) = out[from..].to_lowercase().find(&find).map(|i| i + from).filter(|i| out.is_char_boundary(*i) && out.is_char_boundary(i + what.len())) {
            out.replace_range(i..i + what.len(), with);
            from = i + with.len();
        }
    }
    out
}
fn own() -> Vec<(String, &'static str)> {
    let e = |n: &str| std::env::var(n).unwrap_or_default();
    vec![(e("USERPROFILE"), "<home>"), (e("USERPROFILE").replace('\\', "/"), "<home>"), (e("USERNAME"), "<user>"), (e("COMPUTERNAME"), "<pc>")]
}
pub fn write() -> i32 {
    // One at a time: a fault may ask for it while somebody has just done so.
    let one = unsafe { CreateMutexW(None, false, windows::core::w!("TytoReport")) }.map(sys::Handle);
    if one.as_ref().is_ok_and(|h| unsafe { WaitForSingleObject(h.0, 0) } == windows::Win32::Foundation::WAIT_TIMEOUT) {
        return 1;
    }
    let mut out = format!("TYTO BUG REPORT\nCopy all of this and paste it where you were asked to.\n\n{} test build. {}\n", app::NAME, if tray::running().is_some() { "The part in the tray runs." } else { "The part in the tray does NOT run." });
    running(&mut out);
    out += "\n";
    out += &fault::report(&[]);
    // One after the other, so that each time says something.
    let mut failed = vec![];
    let mut parts = String::new();
    for (name, title, seconds) in PARTS {
        let t = tried(name, *seconds);
        if t.contains("FAILED") {
            failed.push(*name);
        }
        let _ = write!(parts, "\n== {title} ({name})\n{t}");
    }
    let _ = write!(out, "\nResult: {}\n{parts}", if failed.is_empty() { "every part works".into() } else { format!("trouble with {}", failed.join(", ")) });
    let log = std::fs::read_to_string(fault::log_file()).unwrap_or_default();
    let lines: Vec<&str> = log.lines().collect();
    let _ = write!(out, "\n== What happened ({} lines, the last 250)\n{}\n", lines.len(), lines[lines.len().saturating_sub(250)..].join("\n"));
    // With the line ends every editor knows.
    let text = clean(&out, &own()).replace('\n', "\r\n");
    std::fs::write(place(), text).is_err() as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nothing_personal_stays_in_it() {
        let own = [(r"C:\Users\Jo Doe".to_string(), "<home>"), ("Jo Doe".into(), "<user>"), ("JOS-PC".into(), "<pc>"), (String::new(), "?")];
        assert_eq!(clean(r"at c:\users\jo doe\x.exe on jos-pc by JO DOE", &own), r"at <home>\x.exe on <pc> by <user>");
        assert_eq!(clean("nothing here", &own), "nothing here");
    }
}
