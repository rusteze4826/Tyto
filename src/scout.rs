//! Whatever needs Explorer is done by a process of its own that ends soon after.
//!
//! Previews come from add-ons of other programs, and those move in with whoever asks and never leave: after a day of use they
//! would take twice the memory of the wheel itself, and one that crashes would take the wheel along. So the wheel keeps to
//! what Windows says without them, and sends this one for the rest. Between two trips there is no such process.
use crate::desk::{Desktop, Item};
use crate::files::{self, App, Entry, File, Found, Kind, Library, Lying, Used};
use crate::{desk, names, sys};
use std::io::{BufWriter, Read, Write};
use std::os::windows::process::CommandExt;
use std::process::{Child, ChildStdin, Stdio};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub enum Ask {
    Files,
    Desk,
    /// Name, path, size in pixels.
    Picture(String, String, i32),
    Open(String),
    /// Shows a file in its folder.
    Show(String),
    /// A favourite from now on, or no longer.
    Choose(Entry),
    /// Nothing more for now.
    Home,
}
pub enum News {
    Files(Library),
    Desk(Option<Desktop>),
    /// Something came to the desktop or left it.
    Moved,
    Picture(String, Option<(u32, u32, Vec<u8>)>),
    /// Passed by before its turn came; ask again when it is needed.
    Skipped(String),
}

// ---- What goes through the pipe: a letter, a length, and that many bytes ----
#[derive(Default)]
struct Out(Vec<u8>);
impl Out {
    fn n(&mut self, n: u64) -> &mut Self {
        self.0.extend(n.to_le_bytes());
        self
    }
    fn s(&mut self, s: &str) -> &mut Self {
        self.n(s.len() as u64).0.extend(s.as_bytes());
        self
    }
    fn send(&self, to: &mut impl Write, what: u8) -> std::io::Result<()> {
        to.write_all(&[what])?;
        to.write_all(&(self.0.len() as u32).to_le_bytes())?;
        to.write_all(&self.0)?;
        to.flush()
    }
}
struct In<'a>(&'a [u8]);
impl<'a> In<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (a, b) = self.0.split_at_checked(n)?;
        self.0 = b;
        Some(a)
    }
    fn n(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }
    fn s(&mut self) -> Option<&'a str> {
        let n = self.n()? as usize;
        std::str::from_utf8(self.take(n)?).ok()
    }
    fn list<T>(&mut self, mut one: impl FnMut(&mut Self) -> Option<T>) -> Option<Vec<T>> {
        (0..self.n()?).map(|_| one(self)).collect()
    }
}
fn hear(from: &mut impl Read) -> Option<(u8, Vec<u8>)> {
    let mut head = [0; 5];
    from.read_exact(&mut head).ok()?;
    let n = u32::from_le_bytes(head[1..].try_into().ok()?);
    let mut b = vec![0; Some(n as usize).filter(|n| *n < 64 << 20)?];
    from.read_exact(&mut b).ok()?;
    Some((head[0], b))
}
fn write_rest(f: &Found, apps: &[App]) -> Out {
    let mut o = Out::default();
    o.n(f.files.len() as u64);
    for f in &f.files {
        o.s(&f.path).n(f.when).n(f.folder as u64);
    }
    o.n(f.more.len() as u64);
    for (k, n) in &f.more {
        o.n(k.number() as u64).n(*n as u64);
    }
    o.n(apps.len() as u64);
    for a in apps {
        o.s(&a.id).s(&a.name);
    }
    o
}
fn read_rest(b: &[u8]) -> Option<(Found, Vec<App>)> {
    let mut i = In(b);
    let files = i.list(|i| Some(File { path: i.s()?.into(), when: i.n()?, folder: i.n()? == 1, opened: false }))?;
    let more = i.list(|i| Some((Kind::of_number(i.n()? as usize)?, i.n()? as usize)))?;
    Some((Found { files, more }, i.list(|i| Some(App { id: i.s()?.into(), name: i.s()?.into() }))?))
}
fn write_desk(d: Option<&Desktop>) -> Out {
    let mut o = Out::default();
    if let Some(d) = d {
        o.n(d.icon as u64).n(d.cell.0 as u64).n(d.cell.1 as u64).n(d.items.len() as u64);
        for i in &d.items {
            o.s(&i.path).s(&i.name).n(i.at.0 as i64 as u64).n(i.at.1 as i64 as u64);
        }
    }
    o
}
fn read_desk(b: &[u8]) -> Option<Desktop> {
    let mut i = In(b);
    Some(Desktop { icon: i.n()? as i32, cell: (i.n()? as i32, i.n()? as i32), items: i.list(|i| Some(Item { path: i.s()?.into(), name: i.s()?.into(), at: (i.n()? as i32, i.n()? as i32) }))? })
}

// ---- In the wheel ----
/// After so long without a question the process goes.
const LINGER: Duration = Duration::from_secs(20);
/// Your folders are gone through again after so long; it takes a moment and the disk.
const STALE: Duration = Duration::from_secs(300);

/// Answers arrive in the queue; `call` says that one is there.
#[derive(Clone)]
struct Post(Sender<News>, usize, u32);
impl Post {
    fn send(&self, n: News) {
        let _ = self.0.send(n);
        unsafe {
            let _ = PostMessageW(Some(HWND(self.1 as _)), self.2, WPARAM(0), LPARAM(0));
        }
    }
}
/// What the wheel can show, put together from what was opened and what lies around.
#[derive(Default)]
struct Known {
    opened: Vec<File>,
    found: Found,
    apps: Vec<App>,
    lying: Vec<Lying>,
    /// On the desktop, but no file.
    windows: Vec<Lying>,
    used: Used,
    pins: Vec<Entry>,
    /// What was opened from the wheel, which Windows does not count.
    own: Used,
}
impl Known {
    fn library(&self) -> Library {
        let mut used = self.used.clone();
        for (k, t) in &self.own {
            let u = used.entry(k.clone()).or_default();
            *u = *t.max(u);
        }
        let lying: Vec<Lying> = self.lying.iter().chain(&self.windows).cloned().collect();
        Library::new(&self.opened, &self.found, self.apps.clone(), &lying, &used, &self.pins, sys::now())
    }
}
struct Scout {
    child: Child,
    to: Option<BufWriter<ChildStdin>>,
}
impl Scout {
    fn start(post: &Post, known: &Arc<Mutex<Known>>) -> Option<Scout> {
        // At normal priority: programs opened by it would inherit a lower one.
        let mut child = std::process::Command::new(sys::exe()).arg("--look").stdin(Stdio::piped()).stdout(Stdio::piped()).creation_flags(NORMAL_PRIORITY_CLASS.0).spawn().ok()?;
        let (to, mut from) = (child.stdin.take()?, child.stdout.take()?);
        let (post, known) = (post.clone(), known.clone());
        std::thread::spawn(move || {
            while let Some((what, b)) = hear(&mut from) {
                let mut i = In(&b);
                match what {
                    b'R' => {
                        if let (Some((found, apps)), Ok(mut k)) = (read_rest(&b), known.lock()) {
                            (k.found, k.apps) = (found, apps);
                            post.send(News::Files(k.library()));
                        }
                    }
                    b'D' => {
                        let d = read_desk(&b);
                        if let (Some(d), Ok(mut k)) = (&d, known.lock()) {
                            let w: Vec<Lying> = d.items.iter().filter(|i| !i.name.is_empty()).map(|i| (Entry::App(App { id: i.path.clone(), name: i.name.clone() }), 0)).collect();
                            if w != k.windows {
                                k.windows = w;
                                post.send(News::Files(k.library()));
                            }
                        }
                        post.send(News::Desk(d));
                    }
                    b'P' => {
                        let Some(name) = i.s().map(String::from) else { continue };
                        let pic = (|| Some((i.n()? as u32, i.n()? as u32, i.0.to_vec())))().filter(|p| p.2.len() == p.0 as usize * p.1 as usize * 4 && p.0 > 0);
                        post.send(News::Picture(name, pic));
                    }
                    b'S' => {
                        if let Some(n) = i.s() {
                            post.send(News::Skipped(n.into()));
                        }
                    }
                    _ => {}
                }
            }
        });
        Some(Scout { child, to: Some(BufWriter::new(to)) })
    }
    fn tell(&mut self, what: u8, o: &Out) -> bool {
        self.to.as_mut().is_some_and(|t| o.send(t, what).is_ok())
    }
}
impl Drop for Scout {
    fn drop(&mut self) {
        // It ends by itself once nobody is on the line.
        self.to = None;
        let gone = |c: &mut Child| c.try_wait().is_ok_and(|s| s.is_some());
        if !(0..40).any(|_| gone(&mut self.child) || { std::thread::sleep(Duration::from_millis(25)); false }) {
            let _ = self.child.kill();
        }
    }
}
/// The thread of the wheel that waits for the disk and for the other process.
pub fn start(asks: Receiver<Ask>, news: Sender<News>, window: HWND, call: u32) {
    let post = Post(news, window.0 as usize, call);
    std::thread::spawn(move || {
        unsafe {
            let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
        }
        let known = Arc::new(Mutex::new(Known::default()));
        let mut opened = files::Opened::default();
        let mut looked: Option<Instant> = None;
        let mut scout: Option<Scout> = None;
        loop {
            let a = match &scout {
                None => match asks.recv() {
                    Ok(a) => a,
                    Err(_) => return,
                },
                Some(_) => match asks.recv_timeout(LINGER) {
                    Ok(a) => a,
                    Err(RecvTimeoutError::Timeout) => Ask::Home,
                    Err(_) => return,
                },
            };
            let mut o = Out::default();
            let what = match a {
                Ask::Home => {
                    scout = None;
                    continue;
                }
                Ask::Files => {
                    let (last, lying, used, pins) = (opened.read(), files::lying(), files::shortcuts(), files::pins());
                    let mut moved = false;
                    if let Ok(mut k) = known.lock() {
                        // Something came or went, so the others may have moved up.
                        moved = looked.is_some() && !k.lying.iter().map(|l| l.0.name()).eq(lying.iter().map(|l| l.0.name()));
                        // Nothing new, nothing to do.
                        if k.opened != last || k.lying != lying || k.used != used || k.pins != pins || looked.is_none() {
                            (k.opened, k.lying, k.used, k.pins) = (last, lying, used, pins);
                            post.send(News::Files(k.library()));
                        }
                    }
                    if moved {
                        post.send(News::Moved);
                    }
                    if looked.is_some_and(|t| t.elapsed() < STALE) {
                        continue;
                    }
                    looked = Some(Instant::now());
                    b'R'
                }
                Ask::Desk => b'D',
                Ask::Picture(name, path, size) => {
                    o.s(&name).s(&path).n(size as u64);
                    b'P'
                }
                Ask::Open(path) => {
                    if let Ok(mut k) = known.lock() {
                        k.own.insert(path.to_lowercase(), sys::now());
                        post.send(News::Files(k.library()));
                    }
                    o.s(&path);
                    b'O'
                }
                Ask::Choose(e) => {
                    files::choose(&e);
                    if let Ok(mut k) = known.lock() {
                        k.pins = files::pins();
                        post.send(News::Files(k.library()));
                    }
                    continue;
                }
                Ask::Show(path) => {
                    o.s(&path);
                    b'F'
                }
            };
            // One that has crashed is replaced.
            for _ in 0..2 {
                if scout.is_none() {
                    scout = Scout::start(&post, &known);
                }
                let Some(s) = &mut scout else { break };
                if matches!(what, b'O' | b'F') {
                    // Whoever was clicked may put a window in front, and passes that on.
                    unsafe {
                        let _ = AllowSetForegroundWindow(s.child.id());
                    }
                }
                if s.tell(what, &o) {
                    break;
                }
                scout = None;
            }
        }
    });
}

// ---- The process itself ----
fn open(path: String) {
    std::thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let what = HSTRING::from(if path.as_bytes().get(1) == Some(&b':') { path.clone() } else if path.starts_with("::") { format!("shell:{path}") } else { format!(r"shell:AppsFolder\{path}") });
        let dir = HSTRING::from(std::path::Path::new(&path).parent().unwrap_or(std::path::Path::new("")).as_os_str());
        let mut i = SHELLEXECUTEINFOW { cbSize: size_of::<SHELLEXECUTEINFOW>() as u32, fMask: SEE_MASK_NOASYNC, lpFile: PCWSTR(what.as_ptr()), lpDirectory: PCWSTR(dir.as_ptr()), nShow: SW_SHOWNORMAL.0, ..Default::default() };
        let _ = ShellExecuteExW(&mut i);
        CoUninitialize();
    });
}
fn show(path: String) {
    std::thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let id = ILCreateFromPathW(&HSTRING::from(&path));
        if !id.is_null() {
            let _ = SHOpenFolderAndSelectItems(id, None, 0);
            ILFree(Some(id));
        }
        CoUninitialize();
    });
}
pub fn run() {
    let (to, asks) = channel();
    std::thread::spawn(move || {
        let mut from = std::io::stdin().lock();
        while let Some((what, b)) = hear(&mut from) {
            let mut i = In(&b);
            let a = match what {
                b'R' => Some(Ask::Files),
                b'D' => Some(Ask::Desk),
                b'P' => (|| Some(Ask::Picture(i.s()?.into(), i.s()?.into(), i.n()? as i32)))(),
                b'O' => {
                    // Does not wait for pictures.
                    if let Some(p) = i.s() {
                        open(p.into());
                    }
                    None
                }
                b'F' => {
                    if let Some(p) = i.s() {
                        show(p.into());
                    }
                    None
                }
                _ => None,
            };
            if let Some(a) = a {
                let _ = to.send(a);
            }
        }
        // The wheel has hung up. Add-ons are not asked whether they agree.
        unsafe {
            let _ = TerminateProcess(GetCurrentProcess(), 0);
        }
    });
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        // Never in the way of what is drawn.
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
    }
    fn say(what: u8, o: &Out) {
        // Without anybody to tell, the other thread ends all of this.
        let _ = o.send(&mut std::io::stdout().lock(), what);
    }
    let mut pictures: Vec<(String, String, i32)> = vec![];
    loop {
        // The latest wish first: pictures that have gone by can wait.
        let mut heard = if pictures.is_empty() { asks.recv().into_iter().collect() } else { vec![] };
        heard.extend(asks.try_iter());
        let mut desk = false;
        for a in heard {
            match a {
                // Takes the longest, and pictures should not wait for it.
                Ask::Files => {
                    std::thread::spawn(|| unsafe {
                        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
                        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
                        say(b'R', &write_rest(&Found::new(files::mine()), &files::apps(sys::now())));
                    });
                }
                Ask::Desk => desk = true,
                Ask::Picture(n, p, s) => pictures.push((n, p, s)),
                _ => {}
            }
        }
        while pictures.len() > 60 {
            say(b'S', Out::default().s(&pictures.remove(0).0));
        }
        if desk {
            say(b'D', &write_desk(desk::read().ok().as_ref()));
        }
        if let Some((name, path, size)) = pictures.pop() {
            let mut o = Out::default();
            o.s(&name);
            if let Some((w, h, px)) = names::picture(&path, size, name.starts_with('.')) {
                o.n(w as u64).n(h as u64).0.extend(px);
            }
            say(b'P', &o);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_is_said_is_what_is_heard() {
        let f = |p: &str, folder| File { path: p.into(), when: 7, opened: false, folder };
        let found = Found { files: vec![f(r"C:\ä\b.png", false), f(r"C:\d", true)], more: vec![(Kind::Images, 6945)] };
        let apps = vec![App { id: "a!b".into(), name: "A".into() }];
        let (a, b) = read_rest(&write_rest(&found, &apps).0).unwrap();
        assert_eq!((a.files, a.more, b), (found.files, found.more, apps));
        // Icons left of the first screen have places below zero.
        let d = read_desk(&write_desk(Some(&Desktop { icon: 48, cell: (75, 100), items: vec![Item { path: "::{x}".into(), name: "Bin".into(), at: (-1900, 3) }] })).0).unwrap();
        assert_eq!((d.icon, d.cell, d.items[0].at, d.items[0].name.as_str()), (48, (75, 100), (-1900, 3), "Bin"));
        assert!(read_desk(&write_desk(None).0).is_none());
    }
    #[test]
    fn half_a_message_is_none() {
        let mut b = vec![];
        Out::default().s("abc").send(&mut b, b'S').unwrap();
        assert_eq!(hear(&mut &b[..]).unwrap().0, b'S');
        assert!((0..b.len()).all(|n| hear(&mut &b[..n]).is_none()));
        assert!(In(&[255; 20]).s().is_none() && read_rest(&[1, 0, 0, 0, 0, 0, 0, 0, 9]).is_none());
    }
}
