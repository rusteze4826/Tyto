//! Which graphics chip programs run on, and who holds memory on the graphics card.
//!
//! Two switches decide where a program runs. Windows keeps a list per program (Settings > Display > Graphics), and the
//! NVIDIA driver has a default for everything that is not on it. On many gaming laptops that default says "always the card",
//! which is why chat apps and even parts of the Start menu sit in video memory. Tyto turns the default to "automatic" and
//! puts every game and 3D program on the list for the card, so the list wins where it matters. Cards of other makers have no
//! such default: there the list alone does it.
use crate::sorter::{Kind, Sorter};
use crate::state::{self, Original};
use crate::sys::{self, Key};
use crate::{library, names, rig};
use serde_json::Value;
use std::ffi::c_void;
use std::path::Path;
use std::sync::OnceLock;
use windows::core::*;
use windows::Wdk::Graphics::Direct3D::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::*;
use windows::Win32::System::Registry::*;
use windows::Win32::System::Performance::*;
use windows::Win32::System::Threading::PROCESS_QUERY_LIMITED_INFORMATION;

pub const RULES: &str = r"Software\Microsoft\DirectX\UserGpuPreferences";
/// The chip inside the processor, and the card, as Windows numbers them.
pub const LOW: u32 = 1;
pub const HIGH: u32 = 2;

// ---- The card itself ----
#[derive(Clone, Copy, Debug)]
pub struct Card {
    luid: LUID,
    /// What programs can use, in MB. The driver has already kept its own part back.
    pub usable: f64,
    /// One bit for each part of the memory that is on the card itself.
    own: u32,
    /// The chip in the processor is switched on as well, so there is somewhere else for apps to go.
    pub two: bool,
    /// A screen hangs on the card: a monitor in a port of its own, or the laptop's screen when the maker's switch says so.
    /// Windows then draws the desktop there, and takes the card for the usual chip.
    pub screen: bool,
    /// No screen hangs on the other chip.
    pub alone: bool,
}
/// Asking for the description does not wake the card.
pub fn card() -> Option<Card> {
    let (inner, d) = rig::now();
    let d = d?;
    let mut c = Card { luid: d.luid, usable: d.mb, own: 0, two: inner.is_some(), screen: d.screen, alone: !inner.is_some_and(|i| i.screen) };
    for i in 0..32 {
        let Some(s) = c.ask(D3DKMT_QUERYSTATISTICS_SEGMENT, i, HANDLE::default()) else { break };
        c.own |= unsafe { (s.SegmentInformation.Aperture == 0) as u32 } << i;
    }
    Some(c)
}
/// `D3DKMTQueryStatistics`. Looked up once.
fn query() -> Option<Query> {
    static Q: OnceLock<Option<Query>> = OnceLock::new();
    *Q.get_or_init(|| Some(unsafe { std::mem::transmute(sys::export(w!("gdi32.dll"), s!("D3DKMTQueryStatistics"))?) }))
}
type Query = unsafe extern "system" fn(*mut D3DKMT_QUERYSTATISTICS) -> i32;
impl Card {
    /// The full size on the box: the usable part rounded up to a whole GB.
    pub fn total(&self) -> f64 {
        (self.usable / 1024.0).ceil() * 1024.0
    }
    /// Windows' own bookkeeping, straight from its source: takes microseconds, where the performance counters built on top
    /// of it take a third of a second. It does not wake the card.
    fn ask(&self, what: D3DKMT_QUERYSTATISTICS_TYPE, segment: u32, process: HANDLE) -> Option<D3DKMT_QUERYSTATISTICS_RESULT> {
        let mut q = D3DKMT_QUERYSTATISTICS { Type: what, AdapterLuid: self.luid, hProcess: process, ..Default::default() };
        q.Anonymous.QuerySegment.SegmentId = segment;
        // Windows writes the answer into the question.
        unsafe { (query()?(&mut q) == 0).then_some(q.QueryResult) }
    }
    fn parts(&self) -> impl Iterator<Item = u32> {
        let own = self.own;
        (0..32).filter(move |i| own >> i & 1 == 1)
    }
}
const MB: f64 = 1048576.0;
/// Everything in use on the card, in MB.
pub fn used(card: &Card) -> f64 {
    card.parts().filter_map(|i| card.ask(D3DKMT_QUERYSTATISTICS_SEGMENT, i, HANDLE::default())).map(|s| unsafe { s.SegmentInformation.BytesResident } as f64 / MB).sum()
}
/// The figures Task Manager shows per process, by name of the instance, in bytes. Read at their source: the usual way
/// through PDH first loads the names of every counter in Windows, which takes a third of a second.
fn per_process(counter: u32) -> Vec<(String, u64)> {
    const SET: GUID = GUID::from_u128(0xf802502b_77b4_4713_81b3_3be05759da5d);
    let mut q = [0u32; 12];
    let id = PERF_COUNTER_IDENTIFIER { CounterSetGuid: SET, Size: 48, CounterId: counter, InstanceId: u32::MAX, ..Default::default() };
    let mut b: Vec<u32> = vec![0; 32 * 1024];
    let mut n = 0;
    let find = |name| sys::export(w!("advapi32.dll"), name);
    let (Some(open), Some(add), Some(read), Some(close)) = (find(s!("PerfOpenQueryHandle")), find(s!("PerfAddCounters")), find(s!("PerfQueryCounterData")), find(s!("PerfCloseQueryHandle"))) else { return vec![] };
    let ok = unsafe {
        let open: unsafe extern "system" fn(PCWSTR, *mut HANDLE) -> u32 = std::mem::transmute(open);
        let add: unsafe extern "system" fn(HANDLE, *mut u32, u32) -> u32 = std::mem::transmute(add);
        let read: unsafe extern "system" fn(HANDLE, *mut u32, u32, *mut u32) -> u32 = std::mem::transmute(read);
        let close: unsafe extern "system" fn(HANDLE) -> u32 = std::mem::transmute(close);
        std::ptr::copy_nonoverlapping(&id as *const _ as *const u32, q.as_mut_ptr(), 10);
        // Every instance.
        q[10] = '*' as u32;
        let mut h = HANDLE::default();
        let mut ok = open(PCWSTR::null(), &mut h) == 0;
        if ok {
            ok = add(h, q.as_mut_ptr(), 48) == 0;
            while ok {
                let e = read(h, b.as_mut_ptr(), b.len() as u32 * 4, &mut n);
                if e != ERROR_NOT_ENOUGH_MEMORY.0 || n as usize <= b.len() * 4 {
                    ok = e == 0;
                    break;
                }
                b.resize(n as usize / 4 + 4096, 0);
            }
            close(h);
        }
        ok
    };
    if ok { instances(&b[..(n as usize / 4).min(b.len())]) } else { vec![] }
}
/// Takes the answer apart: a header, then for every instance its size, its name and an 8-byte number.
fn instances(b: &[u32]) -> Vec<(String, u64)> {
    let mut out = vec![];
    let mut at = size_of::<PERF_DATA_HEADER>() / 4;
    if b.get(at + 1) != Some(&(PERF_MULTIPLE_INSTANCES.0 as u32)) {
        return out;
    }
    at += 4;
    let count = b.get(at + 1).copied().unwrap_or(0);
    at += 2;
    for _ in 0..count {
        let Some(size) = b.get(at).map(|s| *s as usize / 4).filter(|s| *s > 2) else { break };
        let (Some(name), Some(data)) = (b.get(at + 2..at + size), b.get(at + size..at + size + 4)) else { break };
        let name: Vec<u16> = name.iter().flat_map(|x| [*x as u16, (*x >> 16) as u16]).collect();
        out.push((sys::text(&name).to_lowercase(), data[2] as u64 | (data[3] as u64) << 32));
        at += size + (data[0] as usize / 4).max(4);
    }
    out
}
/// MB per process, largest first.
pub fn by_process(card: &Card) -> Vec<(u32, f64)> {
    let tag = format!("_luid_0x{:08x}_0x{:08x}_", card.luid.HighPart, card.luid.LowPart);
    let mut v: Vec<(u32, f64)> = vec![];
    for (name, bytes) in per_process(DEDICATED) {
        if let Some(pid) = name.strip_prefix("pid_").and_then(|n| n.split_once(&tag)).and_then(|x| x.0.parse().ok()).filter(|_| bytes > 50_000) {
            v.push((pid, bytes as f64 / MB));
        }
    }
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    v
}
pub fn used_by_pid(card: &Card, pid: u32) -> f64 {
    by_process(card).iter().filter(|p| p.0 == pid).map(|p| p.1).sum()
}
/// The number of the counter called Dedicated Usage.
const DEDICATED: u32 = 4;
/// Whether a program is on the card although it belongs on the other chip, and what moves it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Wait {
    #[default]
    No,
    /// Started before the switch. A running program cannot change chips.
    Restart,
    /// The same, but Windows starts it.
    SignIn,
    /// Started after it and went to the card all the same, so another restart would change nothing.
    Own,
}
#[derive(Clone, Debug)]
pub struct App {
    /// Program path, or Store app id. What Windows' list goes by.
    pub key: String,
    pub name: String,
    pub mb: f64,
    pub kind: Kind,
    /// 0 when there is no rule.
    pub rule: u32,
    /// The program it is a part of, as key and name; often itself.
    pub home: (String, String),
    /// The processes to close for it to be gone.
    pub roots: Vec<u32>,
    pub wait: Wait,
}

const WEB: &str = "msedgewebview2";
/// Whether a process is part of the program that started it: a web view, a copy of itself, or a helper from its folder.
fn belongs(child: &str, parent: &str) -> bool {
    let (c, p) = (child.to_lowercase(), parent.to_lowercase());
    let dir = p.rfind('\\').map_or("", |i| &p[..=i]);
    let windows = sys::env("WINDIR").to_string_lossy().to_lowercase();
    sys::stem(&c) == WEB || c == p || (dir.matches('\\').count() >= 3 && !p.starts_with(&windows) && c.starts_with(dir) && !c.contains(r"\steamapps\"))
}
fn home(pid: u32, path: &str, parents: &std::collections::HashMap<u32, u32>) -> (u32, String) {
    let began = |pid| sys::process(pid, PROCESS_QUERY_LIMITED_INFORMATION).map_or(0, |h| sys::started(&h));
    let (mut pid, mut path) = (pid, path.to_string());
    for _ in 0..8 {
        let Some((up, p)) = parents.get(&pid).and_then(|p| Some((*p, sys::path_of(*p)?))) else { break };
        // A number can belong to somebody else by now.
        if !belongs(&path, &p) || began(up) > began(pid) {
            break;
        }
        (pid, path) = (up, p);
    }
    (pid, path)
}
/// Started and stopped by Windows itself.
fn part_of_windows(key: &str) -> bool {
    let k = key.to_lowercase();
    k.starts_with("microsoftwindows.") || k.starts_with("microsoft.windows.") || k.starts_with(&sys::env("WINDIR").to_string_lossy().to_lowercase())
}

/// Who holds memory on the card right now.
pub fn on_card(card: &Card, sorter: &Sorter, st: &Value) -> Vec<App> {
    let rules = Key::open(HKEY_CURRENT_USER, RULES);
    let (auto, since) = (settled(st), st["Since"].as_u64().unwrap_or(0));
    let moved = |key: &str| st["Moved"][key.to_lowercase()].as_u64().unwrap_or(0);
    let parents = sys::parents();
    let mut out: Vec<App> = vec![];
    let mut hidden = 0.0;
    for (pid, mb) in by_process(card) {
        let Some(path) = sys::path_of(pid) else {
            hidden += mb;
            continue;
        };
        let id = sys::app_id(pid);
        let key = id.clone().unwrap_or_else(|| path.clone());
        let (root, at) = home(pid, &path, &parents);
        let host = if root == pid { key.clone() } else { sys::app_id(root).unwrap_or_else(|| at.clone()) };
        let rule = rules.as_ref().and_then(|k| k.text(&key)).map_or(0, |v| parse(&v));
        let kind = sorter.kind(&path, id.as_deref(), mb);
        let began = sys::process(pid, PROCESS_QUERY_LIMITED_INFORMATION).map_or(0, |h| sys::started(&h));
        let wait = match () {
            _ if rule == HIGH || matches!(kind, Kind::Game | Kind::Creative) || !(auto || rule == LOW) => Wait::No,
            _ if began >= since.max(moved(&key)) => Wait::Own,
            _ if part_of_windows(&host) => Wait::SignIn,
            _ => Wait::Restart,
        };
        match out.iter_mut().find(|a| a.key.eq_ignore_ascii_case(&key) && a.home.0.eq_ignore_ascii_case(&host)) {
            Some(a) => {
                a.mb += mb;
                a.join(&[root], wait);
            }
            None => out.push(App { name: names::of_process(&key, &path), home: (host.clone(), names::of_process(&host, &at)), kind, key, mb, rule, roots: vec![root], wait }),
        }
    }
    // The window manager and the kernel do not let anyone look inside.
    if hidden >= 1.0 {
        out.push(App { key: String::new(), name: "Windows itself".into(), home: Default::default(), mb: hidden, kind: Kind::System, rule: 0, roots: vec![], wait: Wait::No });
    }
    out.sort_by(|a, b| b.mb.total_cmp(&a.mb));
    out
}
impl App {
    fn join(&mut self, roots: &[u32], wait: Wait) {
        self.roots.extend(roots);
        self.roots.sort();
        self.roots.dedup();
        // What a restart would move decides.
        if self.wait != Wait::Restart && wait != Wait::No {
            self.wait = wait;
        }
    }
}
/// Whether there is an app on the card that nobody has chosen a chip for. The driver's default does not reach it when a screen
/// hangs on the card, because that makes the card the usual chip; a rule of its own does.
pub fn stray(all: &[App]) -> bool {
    all.iter().any(|a| a.rule == 0 && a.kind == Kind::App && !a.key.is_empty() && a.mb >= 20.0)
}
/// One entry for each program, with its web views and helpers counted in.
pub fn rows(all: &[App]) -> Vec<App> {
    let mut out: Vec<App> = vec![];
    for a in all {
        match out.iter_mut().find(|o| !a.key.is_empty() && o.key.eq_ignore_ascii_case(&a.home.0)) {
            Some(o) => {
                o.mb += a.mb;
                o.join(&a.roots, a.wait);
            }
            None if a.key.is_empty() => out.push(a.clone()),
            None => out.push(App { key: a.home.0.clone(), name: a.home.1.clone(), ..a.clone() }),
        }
    }
    out.sort_by(|a, b| b.mb.total_cmp(&a.mb));
    out
}
// ---- Windows' list ----
pub fn parse(value: &str) -> u32 {
    value.split(';').find_map(|p| p.trim().strip_prefix("GpuPreference=")?.trim().parse().ok()).unwrap_or(0)
}
/// Changes only the choice of chip; other options in the same entry, such as Auto HDR, stay.
pub fn merge(value: &str, rule: u32) -> String {
    let mut parts: Vec<String> = value.split(';').map(str::trim).filter(|p| !p.is_empty() && !p.starts_with("GpuPreference=")).map(Into::into).collect();
    if rule != 0 {
        parts.push(format!("GpuPreference={rule}"));
    }
    parts.iter().map(|p| format!("{p};")).collect()
}
pub fn rule(key: &str) -> u32 {
    Key::open(HKEY_CURRENT_USER, RULES).and_then(|k| k.text(key)).map_or(0, |v| parse(&v))
}
/// Sets many rules; the old values are saved first, all at once.
pub fn set_rules(all: &[(String, u32)]) -> usize {
    let Some(k) = Key::create(HKEY_CURRENT_USER, RULES) else { return 0 };
    let new: Vec<_> = all.iter().map(|(key, want)| (key, *want, k.text(key).unwrap_or_default())).filter(|(_, want, now)| parse(now) != *want).collect();
    let old: Vec<_> = new.iter().map(|(key, _, now)| Original::new("gpu", RULES, key, Some(parse(now)).filter(|p| *p != 0).map(|p| p.to_string()))).collect();
    if new.is_empty() || !state::remember(&old) {
        return 0;
    }
    new.iter().filter(|(key, want, now)| k.set_text(key, &merge(now, *want))).count()
}
/// Whether a program was removed, and not only its drive: updates of some programs leave a folder like that behind each time.
/// While a game is being updated its folder stays, so that does not count.
fn gone(key: &str) -> bool {
    key.get(1..3) == Some(":\\") && Path::new(&key[..3]).is_dir() && Path::new(key).parent().is_some_and(|d| d.try_exists().is_ok_and(|yes| !yes))
}
/// Takes back the rules Tyto has set for programs that are no longer there. All others stay.
pub fn tidy(st: &Value) {
    let dead: Vec<_> = state::originals(st, "gpu").into_iter().filter(|o| gone(&o.name)).collect();
    if !dead.is_empty() {
        undo_rules(dead);
    }
}
fn undo_rules(all: Vec<Original>) {
    let Some(k) = Key::create(HKEY_CURRENT_USER, RULES) else { return };
    let done: Vec<_> = all
        .into_iter()
        .filter(|o| {
            let v = merge(&k.text(&o.name).unwrap_or_default(), o.data.as_deref().and_then(|d| d.parse().ok()).unwrap_or(0));
            if v.is_empty() {
                k.remove(&o.name);
                true
            } else {
                k.set_text(&o.name, &v)
            }
        })
        .collect();
    state::forget(&done);
}

/// Version folders become wildcards, so a choice follows an app when it updates.
pub fn family(key: &str) -> String {
    let lower = key.to_lowercase();
    let version = |p: &str| {
        let q = p.strip_prefix("app-").or(p.strip_prefix('v')).unwrap_or(p);
        (q.contains('.') && q.split('.').all(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()))) || (p.len() >= 20 && p.bytes().all(|c| c.is_ascii_hexdigit()))
    };
    let n = lower.split('\\').count();
    lower.split('\\').enumerate().map(|(i, p)| if i + 1 < n && version(p) { "*" } else { p }).collect::<Vec<_>>().join("\\")
}
pub fn choose(key: &str, rule: u32) {
    let word = if rule == LOW { "ryzen" } else { "rtx" };
    state::edit(|v| {
        state::map_mut(v, "Choices").insert(family(key), word.into());
        if rule == LOW {
            v["Since"] = sys::now().into();
        }
    });
    set_rules(&[(key.into(), rule)]);
}
fn chosen(v: &Value, key: &str) -> Option<u32> {
    match v.get("Choices")?.get(family(key))?.as_str()? {
        "ryzen" => Some(LOW),
        "rtx" => Some(HIGH),
        _ => None,
    }
}

// ---- The driver's default ----
type P = *mut c_void;
struct Driver {
    session: P,
    profile: P,
}
const SETTINGS: [u32; 2] = [0x10F9DC80, 0x10F9DC81];
const AUTOMATIC: u32 = 16;
const SETTING_SIZE: usize = 12320;
fn nvapi(id: u32) -> Option<P> {
    unsafe {
        let m = LoadLibraryExW(w!("nvapi64.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        let q: unsafe extern "C" fn(u32) -> P = std::mem::transmute(GetProcAddress(m, s!("nvapi_QueryInterface"))?);
        Some(q(id)).filter(|p| !p.is_null())
    }
}
macro_rules! call {
    ($id:expr, fn($($t:ty),*), $($a:expr),*) => {{
        nvapi($id).map_or(-1, |p| { let f: unsafe extern "C" fn($($t),*) -> i32 = std::mem::transmute(p); f($($a),*) })
    }};
}
impl Driver {
    fn open() -> Option<Driver> {
        unsafe {
            let init: unsafe extern "C" fn() -> i32 = std::mem::transmute(nvapi(0x0150E828)?);
            let mut d = Driver { session: std::ptr::null_mut(), profile: std::ptr::null_mut() };
            if init() != 0 || call!(0x0694D52E, fn(*mut P), &mut d.session) != 0 {
                return None;
            }
            (call!(0x375DBD6B, fn(P), d.session) == 0 && call!(0xDA8466A0, fn(P, *mut P), d.session, &mut d.profile) == 0).then_some(d)
        }
    }
    fn setting(&self, id: u32) -> Option<Vec<u32>> {
        let mut b = vec![0u32; SETTING_SIZE / 4];
        b[0] = SETTING_SIZE as u32 | 1 << 16;
        // Location 0 is this profile itself; anything else is inherited from the driver.
        unsafe { (call!(0x73BF8338, fn(P, P, u32, *mut u32), self.session, self.profile, id, b.as_mut_ptr()) == 0 && b[4108 / 4] == 0).then_some(b) }
    }
    fn get(&self) -> [Option<u32>; 2] {
        SETTINGS.map(|id| self.setting(id).map(|b| b[8220 / 4]))
    }
    fn set(&self, to: [Option<u32>; 2]) -> bool {
        let mut ok = true;
        for (id, v) in SETTINGS.into_iter().zip(to) {
            unsafe {
                ok &= match (v, self.setting(id)) {
                    (Some(v), old) => {
                        let mut b = old.unwrap_or_else(|| {
                            let mut b = vec![0u32; SETTING_SIZE / 4];
                            (b[0], b[4100 / 4]) = (SETTING_SIZE as u32 | 1 << 16, id);
                            b
                        });
                        b[8220 / 4] = v;
                        call!(0x577DD202, fn(P, P, *mut u32), self.session, self.profile, b.as_mut_ptr()) == 0
                    }
                    (None, Some(_)) => call!(0xE4A26362, fn(P, P, u32), self.session, self.profile, id) == 0,
                    (None, None) => true,
                };
            }
        }
        unsafe { ok && call!(0xFCBC7E14, fn(P), self.session) == 0 }
    }
}
impl Drop for Driver {
    fn drop(&mut self) {
        unsafe {
            let _: i32 = call!(0xDAD9CFF8, fn(P), self.session);
        }
    }
}
/// The driver's version, as far as it matters here: an update may bring the old default back. Only NVIDIA's has one.
fn stamp() -> u64 {
    if !rig::here().nvidia() {
        return 1;
    }
    std::fs::metadata(sys::env("WINDIR").join(r"System32\nvapi64.dll")).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs())
}
/// Whether programs without a rule start on the chip in the processor. Goes by what was set for this version of the driver, because
/// asking the driver itself takes a fifth of a second of processor time.
pub fn settled(st: &Value) -> bool {
    state::on(st, "AutoSort") && st["DriverStamp"].as_u64() == Some(stamp())
}
#[allow(dead_code)]
pub fn driver_now() -> Option<[Option<u32>; 2]> {
    Driver::open().map(|d| d.get())
}
/// Asks the driver itself. When it does not answer, the card is off and there is nothing to put right.
pub fn driver_holds() -> bool {
    !rig::here().nvidia() || Driver::open().is_none_or(|d| d.get() == [Some(AUTOMATIC); 2])
}
/// Whether most of the rules set here are gone, as after a repair or a big update of Windows. A few missing ones are
/// somebody's own choice.
pub fn wiped(st: &Value) -> bool {
    let all = state::originals(st, "gpu");
    let k = Key::open(HKEY_CURRENT_USER, RULES);
    let gone = all.iter().filter(|o| k.as_ref().and_then(|k| k.text(&o.name)).map_or(0, |v| parse(&v)) == 0).count();
    all.len() >= 8 && gone * 2 > all.len()
}
fn spell(v: [Option<u32>; 2]) -> String {
    v.map(|x| x.map_or("-".into(), |n| n.to_string())).join(",")
}
fn unspell(s: &str) -> [Option<u32>; 2] {
    let mut i = s.split(',').map(|x| x.parse().ok());
    [i.next().flatten(), i.next().flatten()]
}
fn driver_automatic() -> bool {
    if !rig::here().nvidia() {
        return true;
    }
    let Some(d) = Driver::open() else { return false };
    let now = d.get();
    now == [Some(AUTOMATIC); 2] || (state::remember(&[Original::new("driver", "nvidia", "default", Some(spell(now)))]) && d.set([Some(AUTOMATIC); 2]))
}

// ---- The one big switch ----
/// Everything starts on the chip in the processor except games and 3D programs. Games get their rule before the default changes.
/// Returns whether the driver took the new default.
pub fn free(full: bool) -> bool {
    let st = state::read();
    let sorter = Sorter::new(&st);
    let mut rules: Vec<(String, u32)> = vec![];
    let k = Key::open(HKEY_CURRENT_USER, RULES);
    let unset = |key: &str| k.as_ref().and_then(|k| k.text(key)).map_or(0, |v| parse(&v)) == 0;
    for key in library::keep_on_rtx(&sorter, full) {
        if unset(&key) {
            rules.push((key.clone(), chosen(&st, &key).unwrap_or(HIGH)));
        }
    }
    if let Some(card) = card() {
        for a in on_card(&card, &sorter, &st).into_iter().filter(|a| a.rule == 0 && !a.key.is_empty()) {
            let want = chosen(&st, &a.key).or(match a.kind {
                Kind::App => Some(LOW),
                Kind::Game | Kind::Creative => Some(HIGH),
                // Already running there and not recognised: leave it where it works until somebody decides.
                Kind::Unsure if a.mb > 700.0 => Some(HIGH),
                _ => None,
            });
            if let Some(w) = want.filter(|_| !rules.iter().any(|r| r.0.eq_ignore_ascii_case(&a.key))) {
                rules.push((a.key, w));
            }
        }
    }
    // What runs now started under the old rules.
    let newly = !settled(&st);
    let moved: Vec<String> = rules.iter().filter(|r| r.1 == LOW).map(|r| r.0.to_lowercase()).collect();
    set_rules(&rules);
    let driver = driver_automatic();
    state::edit(|v| {
        if newly {
            v["Since"] = sys::now().into();
        }
        // Said of these alone, or whatever has long chosen the card itself would be asked to restart again.
        for key in moved {
            state::map_mut(v, "Moved").insert(key, sys::now().into());
        }
        v["AutoSort"] = true.into();
        v["DriverStamp"] = if driver { stamp().into() } else { Value::Null };
    });
    library::mark_scanned();
    driver
}
/// Back to how it was before Tyto.
pub fn undo() -> bool {
    let mut ok = true;
    for o in state::originals(&state::read(), "driver") {
        let done = Driver::open().is_some_and(|d| d.set(unspell(o.data.as_deref().unwrap_or_default())));
        if done {
            state::forget(&[o]);
        }
        ok &= done;
    }
    undo_rules(state::originals(&state::read(), "gpu"));
    state::edit(|v| {
        v["AutoSort"] = false.into();
        v["DriverStamp"] = Value::Null;
        state::map_mut(v, "Choices").clear();
    });
    ok
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_rule_leaves_its_neighbours_alone() {
        assert_eq!(merge("AppStatus=1;AutoHDREnable=2097;", 2), "AppStatus=1;AutoHDREnable=2097;GpuPreference=2;");
        assert_eq!(merge("AppStatus=0;GpuPreference=2;AutoHDREnable=2096;", 1), "AppStatus=0;AutoHDREnable=2096;GpuPreference=1;");
        assert_eq!(merge("GpuPreference=1; ", 0), "");
        assert_eq!(merge("AutoHDREnable=2097;GpuPreference=2;", 0), "AutoHDREnable=2097;");
        assert_eq!((parse("GpuPreference=1; "), parse("AutoHDREnable=2097;"), parse("SwapEffectUpgradeEnable=256;GpuPreference=2;")), (1, 0, 2));
    }
    #[test]
    fn only_what_was_removed_is_gone() {
        let here = std::env::current_exe().unwrap();
        assert!(!gone(&here.to_string_lossy()) && !gone(&here.with_file_name("being-updated.exe").to_string_lossy()));
        assert!(gone(&here.parent().unwrap().join("no such folder").join("x.exe").to_string_lossy()));
        assert!(!gone("Microsoft.YourPhone_8wekyb3d8bbwe!App") && !gone(r"B:\Games\x\x.exe") && !gone("") && !gone("\u{e9}\u{e9}\u{e9}"));
    }
    #[test]
    fn helpers_count_for_their_program() {
        let toys = r"C:\Users\x\AppData\Local\PowerToys\PowerToys.exe";
        assert!(belongs(r"C:\Users\x\AppData\Local\PowerToys\WinUI3Apps\PowerToys.Peek.UI.exe", toys));
        assert!(belongs(r"C:\Program Files (x86)\Microsoft\EdgeWebView\Application\1\msedgewebview2.exe", r"C:\Windows\SystemApps\SearchHost.exe"));
        assert!(!belongs(r"C:\Program Files\Chat\chat.exe", r"C:\Windows\explorer.exe"));
        assert!(!belongs(r"C:\Program Files\Chat\chat.exe", r"C:\Program Files\launcher.exe"), "a shared folder is no program");
        assert!(!belongs(r"C:\Program Files (x86)\Steam\steamapps\common\Tool\tool.exe", r"C:\Program Files (x86)\Steam\steam.exe"));
        let one = |key: &str, home: &str, mb, root, wait| App { key: key.into(), name: key.into(), mb, kind: Kind::App, rule: 0, home: (home.into(), home.into()), roots: vec![root], wait };
        let r = rows(&[one("web", "Chat", 20.0, 7, Wait::Own), one("Chat", "Chat", 25.0, 7, Wait::Restart), one("web", "Search", 9.0, 8, Wait::SignIn)]);
        assert_eq!(r.iter().map(|a| (a.name.as_str(), a.mb, a.roots.clone(), a.wait)).collect::<Vec<_>>(), [("Chat", 45.0, vec![7], Wait::Restart), ("Search", 9.0, vec![8], Wait::SignIn)]);
    }
    #[test]
    fn a_monitor_on_the_card_draws_apps_there_until_they_have_a_rule() {
        let one = |key: &str, mb, kind, rule| App { key: key.into(), name: key.into(), mb, kind, rule, home: (key.into(), key.into()), roots: vec![1], wait: Wait::Own };
        assert!(stray(&[one("Chat", 90.0, Kind::App, 0)]));
        assert!(!stray(&[one("Chat", 90.0, Kind::App, LOW), one("Game", 900.0, Kind::Game, 0), one("Tiny", 5.0, Kind::App, 0), one("", 300.0, Kind::System, 0)]));
    }
    #[test]
    fn choices_survive_updates() {
        assert_eq!(family(r"C:\Program Files\Razer\RazerAppEngine\app-4.0.896\RazerAppEngine.exe"), r"c:\program files\razer\razerappengine\*\razerappengine.exe");
        assert_eq!(family(r"C:\x\a1d30517cb85d5c6acd42dad49b8adfaaac933fb\Fusion360.exe"), r"c:\x\*\fusion360.exe");
        assert_eq!(family("Microsoft.YourPhone_8wekyb3d8bbwe!App"), "microsoft.yourphone_8wekyb3d8bbwe!app");
    }
    #[test]
    fn the_driver_setting_is_written_down_faithfully() {
        for v in [[Some(1), Some(1)], [None, Some(17)], [None, None]] {
            assert_eq!(unspell(&spell(v)), v);
        }
    }
}
