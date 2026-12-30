//! What the wheels turn through. The first one has what lies on the desktop, what was used lately before the rest, and three
//! doors: to the files opened last, to all files by kind, and to the apps. Every wheel is divided the same way, so what is
//! wanted most often is always at its beginning. Only names and dates are read, never what is in a file, and nothing of it is
//! written down or leaves this program.
//!
//! What comes first is decided by use. A kind of file counts for as often as files of it were opened, and an opening counts
//! half after two weeks; kinds never opened follow by how many there are. A kind without files does not appear.
use crate::sys;
use std::collections::{HashMap, HashSet};
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use windows::core::*;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::Globalization::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Registry::HKEY_CURRENT_USER;
use windows::Win32::UI::Shell::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Folders,
    Documents,
    Images,
    Videos,
    Music,
    Models,
    Projects,
    Code,
    Archives,
    Installers,
    Fonts,
    Other,
}
use Kind::*;
const KINDS: &[(Kind, &str, char, &str)] = &[
    (Folders, "Folders", '\u{E8B7}', ""),
    (Documents, "Documents", '\u{E8A5}', "pdf doc docx docm dotx rtf txt odt pages xls xlsx xlsm xlsb csv tsv ods numbers ppt pptx ppsx odp key md epub mobi azw3 djvu tex bib one xps msg eml ics vcf log"),
    (Images, "Images", '\u{E8B9}', "jpg jpeg jfif png gif webp bmp heic heif avif tif tiff svg ico psd psb ai eps indd xcf kra raw cr2 cr3 nef arw dng orf rw2 exr hdr tga dds fig sketch"),
    (Videos, "Videos", '\u{E714}', "mp4 mkv mov avi webm wmv m4v flv mpg mpeg 3gp mts m2ts vob srt vtt"),
    (Music, "Music", '\u{E8D6}', "mp3 wav flac m4a ogg oga opus aac wma aif aiff alac mid midi"),
    (Models, "3D files", '\u{F158}', "blend stl obj fbx 3mf gltf glb ply dae abc usd usda usdc usdz 3ds max ma mb c4d skp 3dm step stp iges igs f3d f3z ipt iam idw sldprt sldasm slddrw catpart prt dwg dxf dgn rvt gcode ztl zpr"),
    (Projects, "Editing projects", '\u{E70F}', "prproj aep drp veg kdenlive fcpxml als flp logicx rpp cpr ptx aup aup3 sesx"),
    (Code, "Code", '\u{E943}', "rs py ipynb js mjs ts tsx jsx html htm css scss json jsonc toml yaml yml xml c cc cpp cxx h hpp cs java kt go rb php swift lua sql ps1 bat cmd sh r m vue svelte ini cfg conf env sln csproj vcxproj ino v sv vhd wat asm"),
    (Archives, "Archives", '\u{F012}', "zip rar 7z tar gz tgz bz2 xz zst cab iso img vhdx"),
    (Installers, "Installers", '\u{E896}', "exe msi msix msixbundle appx appxbundle apk"),
    (Fonts, "Fonts", '\u{E8D2}', "ttf otf ttc woff woff2 fon"),
    (Other, "Other files", '\u{E7C3}', ""),
];
/// Parts of programs and leftovers, which nobody opens.
const PARTS: &str = "dll sys drv ocx pdb lib exp ilk o so pyc pyd pak bin dat cso dxil dxbc spv views ress res assets asset bundle manifest interface cache db db-wal db-shm sqlite idx lock tmp temp part crdownload partial download bak orig old blend1 blend2 3dmbak mtl thumb lnk url library-ms scr winmd nupkg nib tlb mui";

impl Kind {
    fn row(self) -> &'static (Kind, &'static str, char, &'static str) {
        KINDS.iter().find(|k| k.0 == self).unwrap()
    }
    pub fn title(self) -> &'static str {
        self.row().1
    }
    pub fn glyph(self) -> char {
        self.row().2
    }
    pub fn number(self) -> usize {
        KINDS.iter().position(|k| k.0 == self).unwrap()
    }
    pub fn of_number(n: usize) -> Option<Kind> {
        KINDS.get(n).map(|k| k.0)
    }
}
fn ending(path: &str) -> String {
    let f = path.rsplit('\\').next().unwrap_or(path);
    f.rsplit_once('.').map_or(String::new(), |x| x.1.to_lowercase())
}
/// `None` for what is no file of yours.
fn kind(ending: &str) -> Option<Kind> {
    let of = |l: &str| l.split(' ').any(|e| e == ending);
    if ending.is_empty() || of(PARTS) {
        return None;
    }
    Some(KINDS.iter().find(|k| of(k.3)).map_or(Other, |k| k.0))
}

#[derive(Clone, Debug, PartialEq)]
pub struct File {
    /// The same words are in several lists.
    pub path: Arc<str>,
    /// When it was opened or else changed, as Windows counts time.
    pub when: u64,
    pub opened: bool,
    pub folder: bool,
}
impl File {
    pub fn name(&self) -> &str {
        self.path.rsplit('\\').next().unwrap_or(&self.path)
    }
    fn kind(&self) -> Option<Kind> {
        if self.folder { Some(Folders) } else { kind(&ending(&self.path)) }
    }
    /// The line below its name.
    fn about(&self, now: u64) -> String {
        let dir = self.path.rsplit('\\').nth(1).unwrap_or_default();
        format!("{} {}, in {}", if self.opened { "Opened" } else { "Changed" }, sys::ago(self.when, now), dir)
    }
    /// Pictures that differ from file to file; all others look like their kind.
    fn looks(&self) -> String {
        let e = ending(&self.path);
        if self.folder || matches!(kind(&e), Some(Images | Videos | Music | Models | Installers)) || e == "pdf" { self.path.to_string() } else { format!(".{e}") }
    }
}
/// What a wheel can show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Desktop,
    Recent,
    Files,
    Apps,
    Of(Kind),
}
impl Place {
    pub fn title(self) -> &'static str {
        match self {
            Place::Desktop => "Desktop",
            Place::Recent => "Recent",
            Place::Files => "Files",
            Place::Apps => "Apps",
            Place::Of(k) => k.title(),
        }
    }
    pub fn glyph(self) -> char {
        match self {
            Place::Desktop => '\u{E7F4}',
            Place::Recent => '\u{E81C}',
            Place::Files => '\u{E838}',
            Place::Apps => '\u{E71D}',
            Place::Of(k) => k.glyph(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct App {
    /// What Windows calls it, or a file on the desktop.
    pub id: String,
    pub name: String,
}
/// One place on a wheel.
#[derive(Clone, Debug, PartialEq)]
pub enum Entry {
    File(File),
    App(App),
    /// Leads to another wheel, with so many things on it.
    Door(Place, usize),
}
impl Entry {
    pub fn name(&self) -> &str {
        match self {
            Entry::File(f) => f.name(),
            Entry::App(a) => &a.name,
            Entry::Door(p, _) => p.title(),
        }
    }
    pub fn about(&self, now: u64) -> String {
        match self {
            Entry::File(f) => f.about(now),
            Entry::App(a) if a.id.starts_with("::") => "Part of Windows".into(),
            Entry::App(a) if ["lnk", "url"].contains(&ending(&a.id).as_str()) => "Shortcut".into(),
            Entry::App(_) => "App".into(),
            Entry::Door(p, n) => {
                let what = match p {
                    Place::Apps => "app",
                    Place::Of(Folders) => "folder",
                    _ => "file",
                };
                format!("{n} {what}{}", if *n == 1 { "" } else { "s" })
            }
        }
    }
    /// Which picture it has, and what to take that picture from. A door is drawn instead.
    pub fn looks(&self) -> Option<(String, String)> {
        match self {
            Entry::File(f) => Some((f.looks(), f.path.to_string())),
            Entry::App(a) => Some((a.id.clone(), a.id.clone())),
            Entry::Door(..) => None,
        }
    }
    pub fn same(&self, o: &Entry) -> bool {
        match (self, o) {
            (Entry::File(a), Entry::File(b)) => a.path == b.path,
            (Entry::App(a), Entry::App(b)) => a.id == b.id,
            (a, b) => a == b,
        }
    }
}

/// Everything on one wheel, divided into parts.
#[derive(Clone, Debug, Default)]
pub struct Page {
    pub all: Vec<Entry>,
    /// Where each part begins, and what it is.
    pub parts: Vec<(usize, &'static str)>,
}
impl Page {
    fn add(&mut self, name: &'static str, l: impl IntoIterator<Item = Entry>) {
        let n = self.all.len();
        self.all.extend(l);
        // The same part goes on.
        if self.all.len() > n && self.parts.last().is_none_or(|p| p.1 != name) {
            self.parts.push((n, name));
        }
    }
    /// Which part an entry belongs to.
    pub fn part(&self, i: usize) -> usize {
        self.parts.partition_point(|p| p.0 <= i).saturating_sub(1)
    }
    /// The place where the next part begins; backwards first where this one does. Places go on for ever.
    pub fn leap(&self, k: i64, on: bool) -> i64 {
        let n = self.all.len() as i64;
        if n == 0 {
            return k;
        }
        let (i, p) = (k.rem_euclid(n), self.part(k.rem_euclid(n) as usize));
        let begin = |p: usize| self.parts[p].0 as i64;
        k - i + match (on, p) {
            (true, p) if p + 1 < self.parts.len() => begin(p + 1),
            (true, _) => n,
            (false, p) if i > begin(p) => begin(p),
            (false, 0) => begin(self.parts.len() - 1) - n,
            (false, p) => begin(p - 1),
        }
    }
}
#[derive(Clone, Debug)]
pub struct Group {
    pub kind: Kind,
    /// How many there are, even when not all are kept.
    pub n: usize,
    /// Files of it have been opened lately.
    used: bool,
    /// Newest first.
    files: Vec<File>,
}
#[derive(Clone, Debug, Default)]
pub struct Library {
    /// What lies on the desktop: used lately, and the rest by name.
    desk: (Vec<Entry>, Vec<Entry>),
    recent: Vec<File>,
    pub groups: Vec<Group>,
    apps: Vec<App>,
}
/// What lies in your folders: the newest of each kind, and how many more there are.
#[derive(Clone, Debug, Default)]
pub struct Found {
    pub files: Vec<File>,
    pub more: Vec<(Kind, usize)>,
}
impl Found {
    pub fn new(mut all: Vec<File>) -> Found {
        all.sort_by(|a, b| b.when.cmp(&a.when));
        let mut n: HashMap<Kind, usize> = HashMap::new();
        all.retain(|f| {
            f.kind().is_some_and(|k| {
                let n = n.entry(k).or_default();
                *n += 1;
                *n <= KEPT
            })
        });
        all.shrink_to_fit();
        Found { files: all, more: n.into_iter().filter(|x| x.1 > KEPT).map(|x| (x.0, x.1 - KEPT)).collect() }
    }
}
/// More than anybody turns through.
const KEPT: usize = 1000;
/// Used lately is what comes before the first divider: no more than can be seen at once.
const LATELY: usize = 6;
const MONTH: u64 = 30 * 864_000_000_000;
const WEEK: u64 = 7 * 864_000_000_000;
/// An opening this long ago counts half.
const HALF: f64 = 14.0 * 864e9;

/// Something on the desktop, and when it came or was changed.
pub type Lying = (Entry, u64);
/// When something was used last, by its path or, for shortcuts, its name; in small letters.
pub type Used = HashMap<String, u64>;

impl Library {
    /// `opened` and `found` may name the same file.
    pub fn new(opened: &[File], found: &Found, apps: Vec<App>, lying: &[Lying], used: &Used, now: u64) -> Library {
        let mut of: HashMap<Kind, (f64, Vec<File>)> = HashMap::new();
        let mut seen = HashSet::new();
        for f in opened.iter().chain(&found.files) {
            if let Some(k) = f.kind().filter(|_| seen.insert(f.path.to_lowercase())) {
                let g = of.entry(k).or_default();
                g.0 += if f.opened { 0.5f64.powf(now.saturating_sub(f.when) as f64 / HALF) } else { 0.0 };
                g.1.push(f.clone());
            }
        }
        let more = |k: Kind| found.more.iter().find(|m| m.0 == k).map_or(0, |m| m.1);
        let mut all: Vec<_> = of.into_iter().map(|(k, (use_, l))| (k, use_, l.len() + more(k), l)).collect();
        // Whatever belongs nowhere comes last.
        all.sort_by(|a, b| (a.0 == Other).cmp(&(b.0 == Other)).then(b.1.total_cmp(&a.1)).then(b.2.cmp(&a.2)));
        let keep = |mut l: Vec<File>| {
            l.sort_by(|a, b| b.when.cmp(&a.when));
            l.truncate(KEPT);
            l.shrink_to_fit();
            l
        };
        let groups: Vec<Group> = all.into_iter().map(|(kind, use_, n, l)| Group { kind, n, used: use_ > 0.1, files: keep(l) }).collect();
        let mut recent: Vec<File> = opened.iter().filter(|f| f.kind().is_some_and(|k| k != Folders)).cloned().collect();
        if recent.is_empty() {
            // Windows was told not to remember; what was changed last is the next best.
            recent = groups.iter().filter(|g| g.kind != Folders).flat_map(|g| g.files.iter().take(20)).cloned().collect();
        }

        let mut near = vec![];
        let mut rest = vec![];
        for (e, came) in lying {
            let (mut e, id) = (e.clone(), match e {
                Entry::File(f) => f.path.to_lowercase(),
                Entry::App(a) => a.id.to_lowercase(),
                Entry::Door(..) => continue,
            });
            let by_name = || used.get(id.rsplit('\\').next()?).filter(|_| id.ends_with(".lnk"));
            let last = opened.iter().filter(|f| f.path.to_lowercase() == id).map(|f| f.when).chain(used.get(&id).or_else(by_name).copied()).max().unwrap_or(0);
            if let Entry::File(f) = &mut e {
                (f.when, f.opened) = (last.max(*came), last >= *came);
            }
            // Used within a month, or new.
            if now.saturating_sub(last) < MONTH || now.saturating_sub(*came) < WEEK { near.push((last.max(*came), e)) } else { rest.push(e) }
        }
        near.sort_by_key(|x| std::cmp::Reverse(x.0));
        let mut near: Vec<Entry> = near.into_iter().map(|x| x.1).collect();
        rest.extend(near.drain(near.len().min(LATELY)..));
        rest.sort_by_key(|e| e.name().to_lowercase());
        Library { desk: (near, rest), recent: keep(recent), groups, apps }
    }
    /// What a wheel shows.
    pub fn page(&self, p: Place, now: u64) -> Page {
        let mut out = Page::default();
        match p {
            Place::Desktop => {
                out.add("Used lately", self.desk.0.iter().cloned());
                out.add("On the desktop", self.desk.1.iter().cloned());
                // Right before the beginning, so all three can be seen as soon as it opens; the nearest is Recent.
                let doors = [(Place::Apps, self.apps.len()), (Place::Files, self.groups.iter().map(|g| g.n).sum()), (Place::Recent, self.recent.len())];
                let mut doors: Vec<_> = doors.into_iter().filter(|d| d.1 > 0).map(|d| Entry::Door(d.0, d.1)).collect();
                if out.all.is_empty() {
                    doors.reverse();
                }
                out.add("More", doors);
            }
            Place::Recent => self.recent.iter().for_each(|f| out.add(span(f.when, now), [Entry::File(f.clone())])),
            Place::Files => {
                let door = |used: bool| self.groups.iter().filter(move |g| g.used == used).map(|g| Entry::Door(Place::Of(g.kind), g.n));
                out.add("Used most", door(true));
                out.add("More kinds", door(false));
            }
            Place::Apps => {
                let (a, b) = self.apps.split_at(self.apps.len().min(LATELY));
                out.add("Used most", a.iter().cloned().map(Entry::App));
                out.add("More apps", b.iter().cloned().map(Entry::App));
            }
            Place::Of(k) => {
                let Some(g) = self.groups.iter().find(|g| g.kind == k) else { return out };
                let near: Vec<usize> = (0..g.files.len()).filter(|i| g.files[*i].opened && now.saturating_sub(g.files[*i].when) < MONTH).take(LATELY).collect();
                out.add("Recent", near.iter().map(|i| Entry::File(g.files[*i].clone())));
                for (_, f) in g.files.iter().enumerate().filter(|(i, _)| !near.contains(i)) {
                    out.add(span(f.when, now), [Entry::File(f.clone())]);
                }
            }
        }
        out
    }
}
/// How long ago in one word, by the days of the calendar.
fn span(when: u64, now: u64) -> &'static str {
    const DAY: u64 = 864_000_000_000;
    let here = |t: u64| {
        let (t, mut l) = (FILETIME { dwLowDateTime: t as u32, dwHighDateTime: (t >> 32) as u32 }, FILETIME::default());
        let _ = unsafe { FileTimeToLocalFileTime(&t, &mut l) };
        ((l.dwHighDateTime as u64) << 32 | l.dwLowDateTime as u64) / DAY
    };
    match here(now).saturating_sub(here(when)) {
        0 => "Today",
        1 => "Yesterday",
        2..8 => "Last 7 days",
        8..31 => "Last 30 days",
        _ => "Older",
    }
}

// ---- Reading ----
fn folder(id: &GUID) -> Option<PathBuf> {
    unsafe { SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None) }.map(sys::from_pwstr).ok().filter(|s| !s.is_empty()).map(PathBuf::from)
}
#[cfg(feature = "diag")]
pub fn desktop() -> Option<PathBuf> {
    folder(&FOLDERID_Desktop)
}
/// A place that can be asked at once. A network drive that is not there would keep us waiting for half a minute.
fn at_hand(path: &str) -> bool {
    const FIXED: u32 = 3;
    let b = path.as_bytes();
    b.len() > 3 && b[1] == b':' && unsafe { GetDriveTypeW(&HSTRING::from(&path[..3])) } == FIXED
}

/// What Windows remembers as opened last. A link is read once; it changes when its file is opened again.
#[derive(Default)]
pub struct Opened(HashMap<(PathBuf, u64), Option<String>>);
impl Opened {
    pub fn read(&mut self) -> Vec<File> {
        // Asking Windows for this folder would bring half of Explorer into the memory.
        let usual = sys::env("APPDATA").join(r"Microsoft\Windows\Recent");
        let Some(dir) = Some(usual).filter(|d| d.is_dir()).or_else(|| folder(&FOLDERID_Recent)) else { return vec![] };
        let mut now = HashMap::new();
        let mut out = vec![];
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let (p, Ok(m)) = (e.path(), e.metadata()) else { continue };
            if !p.extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk")) {
                continue;
            }
            let when = m.last_write_time();
            let key = (p, when);
            let to = self.0.remove(&key).unwrap_or_else(|| target(&std::fs::read(&key.0).ok()?).filter(|p| at_hand(p)));
            if let Some((path, m)) = to.as_ref().and_then(|t| Some((t, std::fs::metadata(t).ok()?))) {
                out.push(File { path: path.as_str().into(), when, opened: true, folder: m.is_dir() });
            }
            now.insert(key, to);
        }
        self.0 = now;
        out.sort_by(|a, b| b.when.cmp(&a.when));
        out
    }
}
/// Folders nobody looks for a file in.
fn dull(name: &str) -> bool {
    name.starts_with(['.', '$', '~']) || ["node_modules", "target", "__pycache__", "venv", "site-packages", "my games"].contains(&name.to_lowercase().as_str())
}
fn walk(dir: &Path, deep: u32, left: &mut u32, out: &mut Vec<File>) {
    const HIDDEN: u32 = 0x2 | 0x4;
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if *left == 0 {
            return;
        }
        *left -= 1;
        // Comes with the listing; the file itself is not touched, so nothing is fetched from OneDrive.
        let (Ok(m), Ok(name)) = (e.metadata(), e.file_name().into_string()) else { continue };
        if m.file_attributes() & HIDDEN != 0 || dull(&name) {
            continue;
        }
        if m.is_dir() {
            if deep > 0 {
                walk(&e.path(), deep - 1, left, out);
            }
        } else if let Some(path) = e.path().to_str().filter(|p| kind(&ending(p)).is_some()) {
            out.push(File { path: path.into(), when: m.last_write_time(), opened: false, folder: false });
        }
    }
}
/// Where a link leads, read from the link itself: what the shell would say, at a seventh of the time and without its help.
fn target(b: &[u8]) -> Option<String> {
    let two = |at: usize| Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?) as usize);
    let four = |at: usize| Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?) as usize);
    let how = four(20)?;
    if four(0)? != 0x4c || how & 2 == 0 {
        return None;
    }
    let at = 76 + if how & 1 != 0 { 2 + two(76)? } else { 0 };
    // Only what is on a drive of this computer.
    if four(at + 8)? & 1 == 0 {
        return None;
    }
    let part = |field: usize, wide: bool| -> Option<String> {
        let b = b.get(at + four(at + field)?..)?;
        if wide {
            return Some(String::from_utf16_lossy(&b.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).take_while(|c| *c != 0).collect::<Vec<_>>()));
        }
        let b = &b[..b.iter().position(|c| *c == 0)?];
        let mut w = vec![0u16; b.len()];
        let n = if b.is_empty() { 0 } else { unsafe { MultiByteToWideChar(CP_ACP, MULTI_BYTE_TO_WIDE_CHAR_FLAGS(0), b, Some(&mut w)) } };
        Some(String::from_utf16_lossy(&w[..n.max(0) as usize]))
    };
    if four(at + 4)? >= 0x24 { Some(part(28, true)? + &part(32, true)?) } else { Some(part(16, false)? + &part(24, false)?) }
}

/// Everything in your own folders, and those folders themselves.
pub fn mine() -> Vec<File> {
    let (mut out, mut left) = (vec![], 40_000);
    let dir = |p: &Path| Some(File { path: p.to_str()?.into(), when: std::fs::metadata(p).ok()?.last_write_time(), opened: false, folder: true });
    for id in [&FOLDERID_Desktop, &FOLDERID_Downloads, &FOLDERID_Documents, &FOLDERID_Pictures, &FOLDERID_Videos, &FOLDERID_Music] {
        let Some(d) = folder(id).filter(|d| d.to_str().is_some_and(at_hand)) else { continue };
        out.extend(dir(&d));
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let ok = e.metadata().is_ok_and(|m| m.is_dir() && m.file_attributes() & 0x6 == 0) && !e.file_name().to_str().is_none_or(dull);
            out.extend(ok.then(|| dir(&e.path())).flatten());
        }
        walk(&d, 3, &mut left, &mut out);
    }
    out
}

/// What lies on the desktop, yours and that of everybody. Quick enough to be looked at every time.
pub fn lying() -> Vec<Lying> {
    const HIDDEN: u32 = 0x2 | 0x4;
    // Read where Windows notes it, for the same reason as above. It may have been moved to OneDrive.
    let own = sys::Key::open(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders").and_then(|k| k.text("Desktop"));
    let own = own.map(|d| PathBuf::from(d.replace("%USERPROFILE%", sys::env("USERPROFILE").to_str().unwrap_or_default()))).filter(|d| d.is_dir()).or_else(|| folder(&FOLDERID_Desktop));
    let mut out = vec![];
    for d in own.into_iter().chain([sys::env("PUBLIC").join("Desktop")]) {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let (Ok(m), p) = (e.metadata(), e.path()) else { continue };
            let (Some(id), Some(stem)) = (p.to_str(), p.file_stem().and_then(|s| s.to_str())) else { continue };
            if m.file_attributes() & HIDDEN != 0 {
                continue;
            }
            let when = m.last_write_time().max(m.creation_time());
            let app = !m.is_dir() && ["lnk", "url", "exe", "appref-ms"].contains(&ending(id).as_str());
            out.push((if app { Entry::App(App { id: id.into(), name: stem.into() }) } else { Entry::File(File { path: id.into(), when, opened: false, folder: m.is_dir() }) }, when));
        }
    }
    out
}
/// When each shortcut was used last, which Windows counts for its Start menu.
pub fn shortcuts() -> Used {
    const COUNTS: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\UserAssist\{F4E57C4B-2036-45F0-A9AB-443BCFE33D9F}\Count";
    let Some(k) = sys::Key::open(HKEY_CURRENT_USER, COUNTS) else { return Used::new() };
    let mut out = Used::new();
    for n in k.names() {
        let last = k.bytes(&n).filter(|b| b.len() == 72).map_or(0, |b| u64::from_le_bytes(b[60..68].try_into().unwrap()));
        let name = turned(n.rsplit('\\').next().unwrap_or(&n)).to_lowercase();
        let e = out.entry(name).or_default();
        *e = last.max(*e);
    }
    out
}

/// Windows keeps the names in its list turned by thirteen letters.
fn turned(s: &str) -> String {
    let by = |c: char, a: u8| ((c as u8 - a + 13) % 26 + a) as char;
    s.chars()
        .map(|c| match c {
            'a'..='z' => by(c, b'a'),
            'A'..='Z' => by(c, b'A'),
            _ => c,
        })
        .collect()
}
/// How much an app is used, from what Windows counts for its own Start menu: runs, minutes in front, and how long ago.
fn use_of(b: &[u8], now: u64) -> Option<f64> {
    let four = |at: usize| Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?));
    let last = four(60)? as u64 | (four(64)? as u64) << 32;
    let (runs, minutes) = (four(4)? as f64, four(12)? as f64 / 60_000.0);
    (last != 0).then(|| 0.5f64.powf(now.saturating_sub(last) as f64 / HALF) * (1.0 + (1.0 + runs).ln() + (1.0 + minutes).ln()))
}
/// The apps in use, most used first, and every app that lies on the desktop.
pub fn apps(now: u64) -> Vec<App> {
    const MOST: usize = 20;
    const COUNTS: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\UserAssist\{CEBFF5CD-ACE2-4F4F-9178-9926F41749EA}\Count";
    let used: HashMap<String, f64> = sys::Key::open(HKEY_CURRENT_USER, COUNTS).map_or(HashMap::new(), |k| k.names().into_iter().filter_map(|n| Some((turned(&n), use_of(&k.bytes(&n)?, now)?))).collect());
    let mut out: Vec<(f64, App)> = vec![];
    let all = || -> Result<IEnumShellItems> {
        unsafe {
            let dir: IShellItem = SHCreateItemFromParsingName(w!("shell:AppsFolder"), None)?;
            dir.BindToHandler(None, &BHID_EnumItems)
        }
    };
    if let Ok(all) = all() {
        let mut one = [None];
        while unsafe { all.Next(&mut one, None) }.is_ok() {
            let Some(i) = one[0].take() else { break };
            let text = |how| unsafe { i.GetDisplayName(how) }.map(sys::from_pwstr).unwrap_or_default();
            let id = text(SIGDN_PARENTRELATIVEPARSING);
            if let Some(u) = used.get(&id) {
                out.push((*u, App { name: text(SIGDN_NORMALDISPLAY), id }));
            }
        }
    }
    out.sort_by(|a, b| b.0.total_cmp(&a.0));
    out.truncate(MOST);
    let mut out: Vec<App> = out.into_iter().map(|a| a.1).filter(|a| !a.name.to_lowercase().contains("uninstall")).collect();
    for d in [&FOLDERID_Desktop, &FOLDERID_PublicDesktop].into_iter().filter_map(folder) {
        for p in std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()) {
            let (Some(id), Some(name)) = (p.to_str(), p.file_stem().and_then(|s| s.to_str())) else { continue };
            if ["lnk", "url", "exe", "appref-ms"].contains(&ending(id).as_str()) && !out.iter().any(|a| a.name.eq_ignore_ascii_case(name)) {
                out.push(App { id: id.into(), name: name.into() });
            }
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    const DAY: u64 = 864_000_000_000;
    const NOW: u64 = 1000 * DAY;
    fn file(path: &str, days: u64, opened: bool) -> File {
        File { path: path.into(), when: NOW - days * DAY, opened, folder: false }
    }
    #[test]
    fn times_read_well() {
        let min = 600_000_000u64;
        for (m, t) in [(0, "just now"), (1, "1 minute ago"), (59, "59 minutes ago"), (60, "1 hour ago"), (1500, "1 day ago"), (90000, "2 months ago"), (1_100_000, "2 years ago")] {
            assert_eq!(sys::ago(5, 5 + m * min), t);
        }
        assert_eq!(sys::ago(9, 5), "just now", "a clock that was set back");
    }
    #[test]
    fn every_ending_has_one_kind() {
        for (e, k) in [("pdf", Some(Documents)), ("blend", Some(Models)), ("webp", Some(Images)), ("rs", Some(Code)), ("prproj", Some(Projects)), ("7z", Some(Archives)), ("xyz", Some(Other)), ("dll", None), ("blend1", None), ("", None)] {
            assert_eq!(kind(e), k, "{e}");
        }
        let all: Vec<&str> = KINDS.iter().flat_map(|k| k.3.split(' ')).chain(PARTS.split(' ')).filter(|e| !e.is_empty()).collect();
        let one: HashSet<_> = all.iter().collect();
        assert_eq!(all.len(), one.len(), "an ending is listed twice");
    }
    fn library(opened: &[File], found: Vec<File>, apps: Vec<App>, lying: &[Lying]) -> Library {
        Library::new(opened, &Found::new(found), apps, lying, &Used::from([("b.lnk".into(), NOW - DAY), (r"c:\d\own.url".into(), NOW)]), NOW)
    }
    fn parts(p: &Page) -> Vec<(&str, Vec<&str>)> {
        (0..p.parts.len()).map(|i| (p.parts[i].1, p.all[p.parts[i].0..p.parts.get(i + 1).map_or(p.all.len(), |x| x.0)].iter().map(Entry::name).collect())).collect()
    }
    #[test]
    fn use_decides_what_comes_first() {
        let opened = [file(r"C:\a\new.stl", 1, true), file(r"C:\a\b.pdf", 2, true), file(r"C:\a\c.pdf", 3, true), file(r"C:\a\old.zip", 90, true)];
        let found = vec![file(r"C:\a\B.pdf", 9, false), file(r"C:\a\1.png", 1, false), file(r"C:\a\2.png", 5, false), file(r"C:\a\s.mp3", 5, false), file(r"C:\a\q.xyz", 0, false), file(r"C:\a\x.dll", 0, false)];
        let l = library(&opened, found, vec![], &[]);
        assert_eq!(l.groups.iter().map(|g| (g.kind, g.n)).collect::<Vec<_>>(), [(Documents, 2), (Models, 1), (Archives, 1), (Images, 2), (Music, 1), (Other, 1)]);
        assert_eq!(parts(&l.page(Place::Files, NOW)), [("Used most", vec!["Documents", "3D files"]), ("More kinds", vec!["Archives", "Images", "Music", "Other files"])]);
        assert_eq!(parts(&l.page(Place::Recent, NOW)), [("Yesterday", vec!["new.stl"]), ("Last 7 days", vec!["b.pdf", "c.pdf"]), ("Older", vec!["old.zip"])]);
        assert!(l.page(Place::Of(Fonts), NOW).all.is_empty(), "and it has no place on the wheel either");
    }
    #[test]
    fn the_first_wheel_is_the_desktop() {
        let app = |n: &str| (Entry::App(App { id: format!(r"C:\d\{n}"), name: n.into() }), NOW - 400 * DAY);
        let old = |n: &str| (Entry::File(file(&format!(r"C:\d\{n}"), 400, false)), NOW - 400 * DAY);
        let lying = [old("z.txt"), app("b.lnk"), old("read.pdf"), app("a.lnk"), app("own.url"), (Entry::File(file(r"C:\d\just came.png", 0, false)), NOW)];
        let l = library(&[file(r"C:\D\read.pdf", 2, true)], vec![], vec![App { id: "x".into(), name: "x".into() }], &lying);
        let p = l.page(Place::Desktop, NOW);
        assert_eq!(parts(&p), [("Used lately", vec!["own.url", "just came.png", "b.lnk", "read.pdf"]), ("On the desktop", vec!["a.lnk", "z.txt"]), ("More", vec!["Apps", "Files", "Recent"])]);
        assert_eq!(p.all[3].about(NOW), "Opened 2 days ago, in d");
        // With nothing on the desktop, or nothing at all.
        assert_eq!(parts(&library(&[file(r"C:\a\1.pdf", 1, true)], vec![], vec![], &[]).page(Place::Desktop, NOW)), [("More", vec!["Recent", "Files"])]);
        assert!(library(&[], vec![], vec![], &[]).page(Place::Desktop, NOW).all.is_empty());
        let without = library(&[], vec![file(r"C:\a\1.png", 1, false)], vec![], &[]);
        assert_eq!(parts(&without.page(Place::Recent, NOW)), [("Yesterday", vec!["1.png"])], "when Windows remembers nothing");
    }
    #[test]
    fn no_more_is_used_lately_than_can_be_seen() {
        let lying: Vec<Lying> = (0..10).map(|i| (Entry::File(file(&format!(r"C:\d\{i}.pdf"), i % 5, false)), NOW - (i % 5) * DAY)).collect();
        let p = library(&[], vec![], vec![], &lying).page(Place::Desktop, NOW);
        assert_eq!((p.parts.clone(), p.all.len()), (vec![(0, "Used lately"), (LATELY, "On the desktop")], 10));
    }
    #[test]
    fn one_kind_begins_with_what_was_opened() {
        let opened = [file(r"C:\a\o1.png", 2, true), file(r"C:\a\o2.png", 60, true)];
        let l = library(&opened, vec![file(r"C:\a\n.png", 0, false), file(r"C:\a\w.png", 5, false)], vec![], &[]);
        assert_eq!(parts(&l.page(Place::Of(Images), NOW)), [("Recent", vec!["o1.png"]), ("Today", vec!["n.png"]), ("Last 7 days", vec!["w.png"]), ("Older", vec!["o2.png"])]);
    }
    #[test]
    fn leaps_from_part_to_part() {
        let p = Page { all: vec![Entry::Door(Place::Files, 1); 10], parts: vec![(0, "a"), (3, "b"), (7, "c")] };
        assert_eq!([0, 2, 3, 9, 13].map(|k| p.leap(k, true)), [3, 3, 7, 10, 17]);
        assert_eq!([0, 2, 3, 9, 10, -1].map(|k| p.leap(k, false)), [-3, 0, 0, 7, 7, -3]);
        assert_eq!([0, 2, 3, 9].map(|i| p.part(i)), [0, 0, 1, 2]);
        assert_eq!(Page::default().leap(4, true), 4);
    }
    #[test]
    fn apps_in_use_come_first() {
        let b = |runs: u32, ms: u32, last: u64| [&[0; 4][..], &runs.to_le_bytes(), &[0; 4], &ms.to_le_bytes(), &[0; 44], &last.to_le_bytes()].concat();
        let u = |r, m, d| use_of(&b(r, m, NOW - d * DAY), NOW).unwrap();
        assert!(u(9, 600_000, 1) > u(1, 600_000, 1) && u(1, 0, 1) > u(1, 0, 40));
        assert_eq!((use_of(&b(3, 9, 0), NOW), use_of(&[0; 8], NOW)), (None, None), "never started");
        assert_eq!(turned("Puebzr"), "Chrome");
    }
    #[test]
    fn many_files_are_counted_but_not_kept() {
        let all = (0..KEPT as u64 + 7).map(|i| file(&format!(r"C:\a\{i}.png"), i, false)).chain([file(r"C:\a\x.dll", 0, false)]).collect();
        let f = Found::new(all);
        assert_eq!((f.files.len(), f.more.clone()), (KEPT, vec![(Images, 7)]));
        let l = Library::new(&[], &f, vec![], &[], &Used::new(), NOW);
        assert_eq!((l.groups[0].kind, l.groups[0].n, l.page(Place::Of(Images), NOW).all.len()), (Images, KEPT + 7, KEPT));
    }
    #[test]
    fn links_are_read() {
        let mut b = vec![0u8; 76];
        (b[0], b[20]) = (0x4c, 3);
        b.extend([4, 0, 9, 9, 9, 9]);
        // Its size, its head, what it holds, the drive, the path, a network place, the rest of the path.
        let text = b"C:\\a\\b.pdf\0\0";
        b.extend([28 + text.len() as u32, 28, 1, 28, 28, 0, 28 + text.len() as u32 - 1].iter().flat_map(|n| n.to_le_bytes()));
        b.extend(text);
        assert_eq!(target(&b).as_deref(), Some(r"C:\a\b.pdf"));
        assert!((0..b.len() - 2).all(|n| target(&b[..n]).is_none()), "one that was cut off");
    }
    #[test]
    fn words_and_pictures() {
        let f = Entry::File(file(r"C:\Users\x\Downloads\b.DOCX", 2, true));
        assert_eq!((f.about(NOW).as_str(), f.looks().unwrap().0.as_str()), ("Opened 2 days ago, in Downloads", ".docx"));
        assert_eq!(Entry::File(file(r"C:\a\b.png", 0, false)).looks().unwrap().0, r"C:\a\b.png");
        assert_eq!((Entry::Door(Place::Of(Images), 1).about(0), Entry::Door(Place::Of(Folders), 2).about(0), Entry::Door(Place::Apps, 1).about(0)), ("1 file".into(), "2 folders".into(), "1 app".into()));
    }
}
