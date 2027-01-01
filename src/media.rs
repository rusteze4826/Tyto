//! What is playing, from whichever app plays it, and how loud it is. Both after Smooth's own `media` and `audio`, without
//! what is not needed here. Windows says when something changes; nothing is asked over and over.
use crate::ear::{parts, Ear, Heard, BANDS, BARS, HEARD, N};
use smooth_shapes::color::{self, Color};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::*;
use windows::Storage::Streams::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::Media::Audio::*;
use windows::Win32::Foundation::ERROR_TIMEOUT;
use windows::Win32::System::Com::StructuredStorage::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
use windows::Win32::System::Variant::VT_BLOB;
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::UI::Shell::SHCreateMemStream;
use windows_future::{AsyncStatus, IAsyncOperation};

type Session = GlobalSystemMediaTransportControlsSession;
type Manager = GlobalSystemMediaTransportControlsSessionManager;

/// Premultiplied BGRA.
#[derive(PartialEq)]
pub struct Cover {
    pub w: u32,
    pub h: u32,
    pub bgra: Vec<u8>,
    /// Its colours for the light and its one for the bars. Found here, once, so that nothing that moves has to wait for them.
    pub tones: Option<[Color; 5]>,
    pub accent: Option<Color>,
    /// The same, sorted for what is drawn.
    pub parts: Option<[Color; 5]>,
}
#[derive(Clone)]
pub struct Song {
    pub title: String,
    pub artist: String,
    pub cover: Option<Arc<Cover>>,
    pub playing: bool,
    /// Seconds at the moment `at`.
    pub position: f64,
    pub duration: f64,
    pub at: Instant,
    pub can_next: bool,
    pub can_prev: bool,
    pub can_seek: bool,
    /// Which set of looks it gets, see `egg.rs`.
    pub set: usize,
    /// What it is about, if its own words tell.
    pub theme: Option<crate::cast::Family>,
    /// Whose kind of music may be asked about, see `genre.rs`.
    pub by: Option<Arc<str>>,
}
impl Song {
    pub fn now(&self) -> f64 {
        let p = self.position + if self.playing { self.at.elapsed().as_secs_f64() } else { 0.0 };
        if self.duration > 0.0 { p.min(self.duration) } else { p }
    }
    pub fn same(&self, o: &Song) -> bool {
        self.title == o.title && self.artist == o.artist && self.same_cover(o)
    }
    pub fn same_cover(&self, o: &Song) -> bool {
        match (&self.cover, &o.cover) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cmd {
    /// Players came or went, or one started or stopped.
    Players,
    /// Something about the current one changed.
    Changed,
    Song,
    Toggle,
    Next,
    Prev,
    Seek(f64),
}

pub fn thread(name: &str, f: impl FnOnce() + Send + 'static) {
    let _ = std::thread::Builder::new().name(name.into()).stack_size(512 * 1024).spawn(move || {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        f()
    });
}
/// The answer of a player or of Windows. One that hangs must not keep this thread for ever.
fn answer<T: RuntimeType + 'static>(asked: Result<IAsyncOperation<T>>) -> Result<T> {
    let (asked, until) = (asked?, Instant::now() + Duration::from_secs(3));
    while asked.Status()? == AsyncStatus::Started {
        if Instant::now() > until {
            let _ = asked.Cancel();
            return Err(Error::from_hresult(windows::Win32::Foundation::E_ABORT));
        }
        std::thread::sleep(Duration::from_millis(4));
    }
    asked.GetResults()
}
/// Windows refuses while players come and go. Without another try there would be no music until the next start.
fn manager() -> Option<Manager> {
    [0, 1, 2, 5, 15, 60, 300].into_iter().find_map(|wait| {
        std::thread::sleep(Duration::from_secs(wait));
        answer(Manager::RequestAsync()).ok()
    })
}
fn plays(s: &Session) -> bool {
    s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).is_ok_and(|p| p == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing)
}

/// One player, and that Windows is to say when it starts or stops.
struct Player {
    session: Session,
    token: i64,
}
impl Player {
    fn new(session: Session, tx: &Sender<Cmd>) -> Option<Player> {
        let tx = tx.clone();
        let token = session.PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| {
            let _ = tx.send(Cmd::Players);
            Ok(())
        }));
        Some(Player { session, token: token.ok()? })
    }
}
impl Drop for Player {
    fn drop(&mut self) {
        let _ = self.session.RemovePlaybackInfoChanged(self.token);
    }
}
fn told_of_players(m: &Manager, tx: &Sender<Cmd>) {
    let to = tx.clone();
    let _ = m.SessionsChanged(&TypedEventHandler::new(move |_, _| {
        let _ = to.send(Cmd::Players);
        Ok(())
    }));
    let to = tx.clone();
    let _ = m.CurrentSessionChanged(&TypedEventHandler::new(move |_, _| {
        let _ = to.send(Cmd::Players);
        Ok(())
    }));
}
/// Those that are there now. One that stays keeps its subscription.
fn players(m: &Manager, had: &mut Vec<Player>, tx: &Sender<Cmd>) {
    let now: Vec<Session> = m.GetSessions().map(|v| v.into_iter().collect()).unwrap_or_default();
    let mut old = std::mem::take(had);
    *had = now.into_iter().filter_map(|s| match old.iter().position(|p| p.session == s) {
        Some(i) => Some(old.swap_remove(i)),
        None => Player::new(s, tx),
    }).collect();
}
/// Players announce every change several times over, on threads of their own that are still busy with it when the first word
/// arrives. Everything of one moment comes together, up to the first thing somebody wants, which does not wait.
fn gather(first: Cmd, rx: &Receiver<Cmd>) -> (bool, bool, Option<Cmd>) {
    let (mut all, mut song, mut next, until) = (false, false, first, Instant::now() + Duration::from_millis(40));
    loop {
        match next {
            Cmd::Players => all = true,
            Cmd::Song => song = true,
            Cmd::Changed => {}
            wish => return (all, song, Some(wish)),
        }
        match rx.recv_timeout(until.saturating_duration_since(Instant::now())) {
            Ok(c) => next = c,
            Err(_) => return (all, song, None),
        }
    }
}

/// Only whether anything plays at all, for the part that is always there.
pub fn notice(tell: impl Fn(bool) + Send + 'static) {
    thread("music", move || {
        let Some(m) = manager() else { return };
        let (tx, rx) = channel();
        told_of_players(&m, &tx);
        let (mut all, mut last) = (vec![], None);
        loop {
            players(&m, &mut all, &tx);
            let now = Some(all.iter().any(|p| plays(&p.session)));
            if std::mem::replace(&mut last, now) != now {
                tell(now == Some(true));
            }
            match rx.recv() {
                Ok(c) => gather(c, &rx),
                Err(_) => return,
            };
        }
    });
}

const TICKS: f64 = 1e7;
/// How large a cover is kept, at most: enough for the middle of the screen.
const COVER: u32 = 640;
fn picture(b: &[u8]) -> Result<Cover> {
    unsafe {
        let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let s = SHCreateMemStream(Some(b)).ok_or_else(Error::empty)?;
        let mut src: IWICBitmapSource = f.CreateDecoderFromStream(&s, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?.GetFrame(0)?.cast()?;
        let (mut w, mut h) = (0, 0);
        src.GetSize(&mut w, &mut h)?;
        if w == 0 || h == 0 || w as u64 * h as u64 > 1 << 27 {
            return Err(Error::empty());
        }
        if w.max(h) > COVER {
            let k = COVER as f64 / w.max(h) as f64;
            (w, h) = (((w as f64 * k) as u32).max(1), ((h as f64 * k) as u32).max(1));
            let small = f.CreateBitmapScaler()?;
            small.Initialize(&src, w, h, WICBitmapInterpolationModeFant)?;
            src = small.cast()?;
        }
        let c = f.CreateFormatConverter()?;
        c.Initialize(&src, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        let mut bgra = vec![0; (w * h * 4) as usize];
        c.CopyPixels(std::ptr::null(), w * 4, &mut bgra)?;
        let rgba = crate::look::rgba(&bgra);
        let (tones, accent) = if crate::look::dull(&rgba) { (None, None) } else { (crate::look::tones(&rgba), color::accent(&rgba)) };
        Ok(Cover { w, h, tones, accent, parts: accent.zip(tones).map(|(a, t)| crate::egg::cover(a, &t)), bgra })
    }
}
fn cover(r: &IRandomAccessStreamReference) -> Option<Cover> {
    let s = answer(r.OpenReadAsync()).ok()?;
    let rd = DataReader::CreateDataReader(&s.GetInputStreamAt(0).ok()?).ok()?;
    // Some players do not know the size beforehand, or hand it over in pieces.
    let mut b = vec![];
    loop {
        let (at, n) = (b.len(), answer::<u32>(rd.LoadAsync(1 << 16).and_then(|a| a.cast())).ok()? as usize);
        if n == 0 {
            return picture(&b).ok();
        }
        if at + n > 20_000_000 {
            return None;
        }
        b.resize(at + n, 0);
        rd.ReadBytes(&mut b[at..]).ok()?;
    }
}

struct Watch {
    session: Session,
    tokens: [i64; 2],
}
impl Watch {
    fn new(session: Session, tx: &Sender<Cmd>) -> Result<Watch> {
        let (a, b) = (tx.clone(), tx.clone());
        let tokens = [
            session.MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| {
                let _ = a.send(Cmd::Song);
                Ok(())
            }))?,
            session.TimelinePropertiesChanged(&TypedEventHandler::new(move |_, _| {
                let _ = b.send(Cmd::Changed);
                Ok(())
            }))?,
        ];
        Ok(Watch { session, tokens })
    }
}
impl Drop for Watch {
    fn drop(&mut self) {
        let _ = self.session.RemoveMediaPropertiesChanged(self.tokens[0]);
        let _ = self.session.RemoveTimelinePropertiesChanged(self.tokens[1]);
    }
}
type About = (String, String, Option<Arc<Cover>>, (usize, Option<crate::cast::Family>), Option<Arc<str>>);
fn read(s: &Session, (title, artist, cover, set, by): &About) -> Result<Song> {
    let i = s.GetPlaybackInfo()?;
    let (c, t, playing) = (i.Controls()?, s.GetTimelineProperties()?, plays(s));
    let end = t.EndTime()?.Duration as f64 / TICKS - t.StartTime()?.Duration as f64 / TICKS;
    // The position is as old as its timestamp says.
    let stamp = t.LastUpdatedTime()?.UniversalTime as f64 / TICKS - 11_644_473_600.0;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64());
    let age = if playing && stamp > 1e9 { (now - stamp).clamp(0.0, 6.0 * 3600.0) } else { 0.0 };
    Ok(Song {
        title: title.clone(), artist: artist.clone(), cover: cover.clone(), playing,
        position: (t.Position()?.Duration as f64 / TICKS + age).max(0.0), duration: end.max(0.0), at: Instant::now(),
        can_next: c.IsNextEnabled()?, can_prev: c.IsPreviousEnabled()?, can_seek: c.IsPlaybackPositionEnabled()? && end > 0.0, set: set.0, theme: set.1, by: by.clone(),
    })
}
/// Follows the one that plays; if several do, the one Windows calls the current one.
pub fn follow(tell: impl Fn(Option<Song>) + Send + 'static) -> Sender<Cmd> {
    let (tx, rx) = channel();
    let own = tx.clone();
    thread("media", move || {
        let Some(m) = manager() else { return };
        told_of_players(&m, &own);
        let (mut all, mut watch, mut song): (Vec<Player>, Option<Watch>, About) = (vec![], None, (String::new(), String::new(), None, (0, None), None));
        // Has a missing cover been asked for a second time?
        let mut again = false;
        let (mut some, mut new, mut wish) = (true, false, None);
        loop {
            if some {
                players(&m, &mut all, &own);
                let current = m.GetCurrentSession().ok();
                let before = watch.as_ref().map(|w| w.session.clone());
                let playing = || current.iter().chain(&before).chain(all.iter().map(|p| &p.session)).find(|s| plays(s)).cloned();
                // Paused, the last one stays until another one plays.
                let there = || before.clone().filter(|b| all.iter().any(|p| p.session == *b));
                let next = playing().or_else(there).or(current.clone());
                if watch.as_ref().map(|w| &w.session) != next.as_ref() {
                    watch = next.and_then(|s| Watch::new(s, &own).ok());
                    new = true;
                }
            }
            if let Some(w) = &watch {
                let s = &w.session;
                let _ = match wish {
                    Some(Cmd::Toggle) => s.TryTogglePlayPauseAsync().map(|_| ()),
                    Some(Cmd::Next) => s.TrySkipNextAsync().map(|_| ()),
                    Some(Cmd::Prev) => s.TrySkipPreviousAsync().map(|_| ()),
                    Some(Cmd::Seek(t)) => s.TryChangePlaybackPositionAsync((t * TICKS) as i64).map(|_| ()),
                    _ => Ok(()),
                };
                if !(new || again || song.0.is_empty()) && song.2.is_none() {
                    (new, again) = (true, true);
                }
                if new {
                    if let Ok(p) = answer(s.TryGetMediaPropertiesAsync()) {
                        let (title, artist) = (p.Title().map(|t| t.to_string()).unwrap_or_default(), p.Artist().map(|t| t.to_string()).unwrap_or_default());
                        let c = p.Thumbnail().ok().and_then(|t| cover(&t));
                        // Keep the same picture object when nothing changed, so nothing is drawn again.
                        let same = song.0 == title && song.1 == artist;
                        let whole = p.AlbumArtist().map(|t| t.to_string()).unwrap_or_default();
                        let album = p.AlbumTitle().map(|t| t.to_string()).unwrap_or_default();
                        let set = crate::egg::set(&title, &[&artist, &whole], &album);
                        // Those with drawings of their own need no more to go by.
                        let by = crate::genre::artist(&artist, &album).filter(|_| set == 0).map(Arc::from);
                        let set = (set, crate::genre::hint(&title, &artist, &album).filter(|_| set == 0));
                        if !(same && song.2.as_deref() == c.as_ref()) {
                            again &= same;
                            song = (title, artist, c.map(Arc::new), set, by);
                        } else {
                            // Some players name the album only later.
                            (song.3, song.4) = (set, by);
                        }
                    }
                }
            }
            tell(watch.as_ref().and_then(|w| read(&w.session, &song).ok()).filter(|t| !t.title.is_empty()));
            match rx.recv() {
                Ok(c) => (some, new, wish) = gather(c, &rx),
                Err(_) => return,
            }
        }
    });
    tx
}

/// For pictures of it without a player.
#[cfg(feature = "shots")]
pub fn made_up(file: &str) -> Song {
    let cover = std::fs::read(file).ok().and_then(|b| picture(&b).ok()).map(Arc::new);
    let long = std::env::var_os("TYTO_LONG").is_some();
    let title = if long { "Everything I Wanted to Tell You Before the Lights Came On" } else { "Lamps Along the Harbour" };
    let set = std::env::var("TYTO_EGG").map_or(0, |v| v.parse().unwrap_or(1));
    let title = std::env::var("TYTO_TITLE").unwrap_or(title.into());
    let artist = std::env::var("TYTO_ARTIST").unwrap_or(["Night Ferry", "Lil Darkie", "Don Toliver"][set].into());
    let duration = std::env::var("TYTO_LASTS").ok().and_then(|t| t.parse().ok()).unwrap_or(212.0);
    Song { set, theme: None, title, artist, cover, playing: true, position: 74.0, duration, at: Instant::now(), can_next: true, can_prev: true, can_seek: true, by: std::env::var("TYTO_BY").ok().map(Arc::from) }
}

/// Writes down for a while what the ear makes of the music, to set its marks by real songs.
#[cfg(feature = "shots")]
static SIGNS_NOW: std::sync::Mutex<[f32; crate::ear::SIGNS]> = std::sync::Mutex::new([0.0; crate::ear::SIGNS]);
#[cfg(feature = "shots")]
pub fn probe() -> i32 {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let to = std::env::var("TYTO_HEAR").unwrap_or_default();
    // Whole songs from files, without a sound: raw 32-bit samples, 48000 a second.
    if let Ok(dir) = std::env::var("TYTO_PCM") {
        let mut files: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|f| f.path()).collect();
        files.sort();
        let mut out = String::new();
        for f in files {
            let pcm: Vec<f32> = std::fs::read(&f).unwrap_or_default().chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
            let name = f.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            // What leads up to the great moments, ten times a second: 16-bit samples.
            if let Some(d) = std::env::var_os("TYTO_RISE") {
                let pcm: Vec<f32> = std::fs::read(&f).unwrap_or_default().chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0).collect();
                let (mut row, mut was) = (String::new(), [0; 2]);
                crate::ear::hear(&pcm, 48000.0, |t, e| {
                    let h = e.tell();
                    if ((t * 50.0) as u32) % 5 == 0 || was != [h.parts, h.drops] {
                        was = [h.parts, h.drops];
                        row += &format!("{t:.2};{};{};{:.2};{}\n", h.parts, h.drops, h.tension, e.swell().map(|v| format!("{v:.1}")).join(";"));
                    }
                });
                // And what there is to hear, to tell afterwards where they really were: the bass and all of it.
                let (mut low, mut raw) = ((0f32, 0f32), String::new());
                for c in pcm.chunks(4800) {
                    let (mut a, mut b) = (0f32, 0f32);
                    for v in c {
                        low.0 += (v - low.0) * 0.0156;
                        low.1 += (low.0 - low.1) * 0.0156;
                        (a, b) = (a + low.1 * low.1, b + v * v);
                    }
                    raw += &format!("{:.1};{:.1}\n", 10.0 * (a / 4800.0).max(1e-9).log10(), 10.0 * (b / 4800.0).max(1e-9).log10());
                }
                let _ = std::fs::write(std::path::Path::new(&d).join(format!("{name}.raw")), raw);
                let told: Vec<u8> = crate::ear::SWELLS.lock().unwrap().drain(..).flat_map(f32::to_le_bytes).collect();
                let _ = std::fs::write(std::path::Path::new(&d).join(format!("{name}.f32")), told);
                let _ = std::fs::write(std::path::Path::new(&d).join(name + ".csv"), row);
                continue;
            }
            // Every step of what was kept before, once more: 16-bit samples then.
            if let Some(d) = std::env::var_os("TYTO_ROWS") {
                if f.extension().is_some_and(|e| e == "pcm") {
                    let pcm: Vec<f32> = std::fs::read(&f).unwrap_or_default().chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0).collect();
                    *crate::ear::TRACE.lock().unwrap() = Some(String::new());
                    crate::ear::hear(&pcm, 48000.0, |_, _| {});
                    let _ = std::fs::write(std::path::Path::new(&d).join(name + ".csv"), crate::ear::TRACE.lock().unwrap().take().unwrap_or_default());
                }
                continue;
            }
            if std::env::var_os("TYTO_DJ").is_some() {
                // What each song would be shown with, from every set.
                for (set, name_) in [(1, "his"), (0, "any"), (2, "race")] {
                    use crate::dj::{Dj, LOOKS};
                    let (mut dj, mut was, mut sum, mut n, mut shown, mut at, mut felt, mut next) = (Dj::new(name.len() as u32 * 7919), 0.0, 0.0, 0, String::new(), usize::MAX, String::new(), 8.0);
                    // And when something drops.
                    let (mut drops, mut fell) = (0, String::new());
                    dj.anew(set);
                    crate::ear::hear(&pcm, 48000.0, |t, e| {
                        let (t, h) = (t as f32, e.tell());
                        if std::mem::replace(&mut drops, h.drops) != h.drops {
                            fell += &format!("{t:.1},");
                        }
                        dj.step(&h, t - was, 0.0);
                        was = t;
                        if t > 6.0 {
                            (sum, n) = (sum + dj.energy, n + 1);
                            if t > next {
                                next += 5.0;
                                felt += &format!("{:.2}/{:.2}/{:.2},", dj.energy, dj.warm, dj.flow);
                            }
                            if dj.to != at {
                                at = dj.to;
                                shown += &format!("{:.0}:{},", t, LOOKS[at].0);
                            }
                        }
                    });
                    out += &format!("{name};{};{:.2};{shown};{felt};{fell}\n", name_, sum / n.max(1) as f32);
                }
                continue;
            }
            // Mastered far too loud; and as from an old tape, dull, hissing and overdriven.
            let hot = |v: f32| (v * 5.0).tanh() * 0.9;
            let (mut dull, mut seed) = (0f32, 5u32);
            let mut tape = |v: f32| {
                dull += (v - dull) * 0.38;
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                ((dull * 3.0).tanh() * 0.8 + ((seed >> 8) as f32 / (1 << 23) as f32 - 1.0) * 0.012).clamp(-1.0, 1.0)
            };
            // And with a bass that drowns everything else, as some are made.
            let mut deep = (0f32, 0f32);
            let mut boom = |v: f32| {
                deep.0 += (v - deep.0) * 0.0137;
                deep.1 += (deep.0 - deep.1) * 0.0137;
                ((v * 0.45 + deep.1 * 4.0) * 1.3).tanh() * 0.9
            };
            let all = [("boom", pcm.iter().map(|v| boom(*v)).collect::<Vec<f32>>()), ("clean", pcm.clone()), ("hot", pcm.iter().map(|v| hot(*v)).collect()), ("tape", pcm.iter().map(|v| tape(*v)).collect::<Vec<f32>>())];
            for (kind, pcm) in all {
                let mut next = 14.0;
                crate::ear::hear(&pcm, 48000.0, |t, e| if t >= next {
                    next += 8.0;
                    let h = e.tell();
                    out += &format!("{name};{kind};{t:.0};{};{:.3};{:.3};{:.3};{:.2};{:.3};{:.2};{};{}\n", e.signs().map(|v| format!("{v:.4}")).join(";"), h.energy, h.warm, h.flow, h.lift, h.every, h.sure, h.parts, h.drops);
                });
            }
        }
        let _ = std::fs::write(to, out);
        return 0;
    }
    if let Ok(f) = std::env::var("TYTO_TRACE") {
        *crate::ear::TRACE.lock().unwrap() = Some(String::new());
        // Only where somebody has asked for it, to find out by ear what was a drum: the sound itself, on this computer.
        let kept = std::env::var("TYTO_KEEP").ok();
        *KEEP.lock().unwrap() = kept.as_ref().map(|_| vec![]);
        listen(true);
        std::thread::sleep(Duration::from_secs_f32(std::env::var("TYTO_DJ").ok().and_then(|m| m.parse().ok()).unwrap_or(0.8) * 60.0));
        if let (Some(to), Some(k)) = (kept, KEEP.lock().unwrap().take()) {
            let _ = std::fs::write(to, k.iter().flat_map(|v| ((v.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()).collect::<Vec<u8>>());
        }
        let _ = std::fs::write(f, crate::ear::TRACE.lock().unwrap().take().unwrap_or_default());
        return 0;
    }
    listen(true);
    let mut out = String::new();
    if let Some(minutes) = std::env::var("TYTO_DJ").ok().and_then(|m| m.parse::<f32>().ok()) {
        // Listens along and writes down every second what it hears and what it would show, as one of his and as any other.
        use crate::dj::{Dj, LOOKS};
        let (mut all, mut signs_out) = ([Dj::new(5), Dj::new(5)], String::new());
        all[0].anew(1);
        for i in 0..(minutes * 60.0 * 50.0) as u32 {
            std::thread::sleep(Duration::from_millis(20));
            let h = heard();
            all.iter_mut().for_each(|d| {
                d.step(&h, 0.02, 0.0);
            });
            if i % 50 == 49 {
                let d = &all[1];
                let leads = (0..h.focus.len()).filter(|r| h.focus[*r] > 0.0).max_by(|a, b| h.focus[*a].total_cmp(&h.focus[*b])).map_or("-", |r| ["deep", "kick", "snare", "hats", "voice"][r]);
                out += &format!("{:.0};{:.2};{:.2};{:.2};{:.2};{:.2};{};{};{};{};{leads}\n", (i + 1) as f32 / 50.0, h.energy, h.warm, h.flow, d.bands[0], h.sure, h.parts, h.drops, LOOKS[all[0].to].0, LOOKS[d.to].0);
                let _ = std::fs::write(&to, &out);
                // What the ear learns from, in the form `learn.py` reads.
                let t = (i + 1) / 50;
                if t >= 14 && (t - 14) % 8 == 0 {
                    let name = std::env::var("TYTO_NAME").unwrap_or_default();
                    let signs = SIGNS_NOW.lock().unwrap().iter().map(|v| format!("{v:.4}")).collect::<Vec<_>>().join(";");
                    signs_out += &format!("{name};clean;{t};{signs};{:.3};{:.3};{:.3};{:.2};{:.3};{:.2};{};{}\n", h.energy, h.warm, h.flow, h.lift, h.every, h.sure, h.parts, h.drops);
                    let _ = std::fs::write(format!("{to}.signs"), &signs_out);
                }
            }
        }
        return 0;
    }
    for _ in 0..28 {
        std::thread::sleep(Duration::from_millis(500));
        let h = heard();
        out += &format!("energy {:.2}  bright {:.2}  flow {:.2}  lift {:.2}  every {:.3}  sure {:.2}  beats {}  parts {}  drops {}  bands {:.2?}\n", h.energy, h.warm, h.flow, h.lift, h.every, h.sure, h.beats, h.parts, h.drops, h.bands);
        let _ = std::fs::write(&to, &out);
    }
    0
}

// ---- How loud it is ----
static LISTENING: AtomicU32 = AtomicU32::new(0);
/// Another song has begun; what the last one was like counts no more.
static ANEW: AtomicU32 = AtomicU32::new(0);
pub fn anew() {
    ANEW.fetch_add(1, Relaxed);
}
// ---- Whether it is heard here ----
/// A player also says that it plays when it only steers another device: a phone, a television, a speaker of its own. Nothing of
/// that can be heard here, and then there is nothing to dance to. So what counts is whether this PC makes any sound at all.
static SOUNDS: AtomicBool = AtomicBool::new(false);
/// When that was last certain, in thousandths of a second.
static SURE: AtomicU64 = AtomicU64::new(0);
static TOLD: std::sync::OnceLock<fn()> = std::sync::OnceLock::new();
/// So long there has to be sound before it counts, so that no chime of Windows brings the light; and so long there has to be
/// none before it is over. Between two songs, and in the middle of some, it is quiet for a while.
const BEGINS: f32 = 0.6;
const ENDS: f32 = 5.0;
/// What is quieter than this is nothing: about 80 dB below the loudest there is.
const NOTHING: f32 = 1e-4;
pub fn sounds() -> bool {
    #[cfg(feature = "shots")]
    if std::env::var_os("TYTO_SONG").is_some() && std::env::var_os("TYTO_REAL").is_none() {
        return true;
    }
    SOUNDS.load(Relaxed)
}
/// `f` is called whenever that changes.
pub fn on_sound(f: fn()) {
    let _ = TOLD.set(f);
}
/// Nobody has listened for a while. What was true then may not be now, so it has to be heard again first.
pub fn doubt() {
    if crate::sys::ticks().saturating_sub(SURE.load(Relaxed)) > 6000 {
        SOUNDS.store(false, Relaxed);
    }
}
fn told(on: bool) {
    SURE.store(crate::sys::ticks(), Relaxed);
    if SOUNDS.swap(on, Relaxed) != on {
        if let Some(f) = TOLD.get() {
            f();
        }
    }
}
/// Makes up its mind about it from the loudest moment of every step.
#[derive(Default)]
struct Presence {
    on: bool,
    /// How long there has been sound, or none, against what is so now.
    other: f32,
}
impl Presence {
    fn step(&mut self, loudest: f32, dt: f32) -> bool {
        let some = loudest > NOTHING;
        if some == self.on {
            // One short gap does not make a tune a chime.
            self.other = if self.on { 0.0 } else { (self.other - dt * 0.5).max(0.0) };
        } else {
            self.other += dt;
        }
        if self.other >= if self.on { ENDS } else { BEGINS } {
            (self.on, self.other) = (!self.on, 0.0);
        }
        self.on
    }
}
/// How long between two looks at the sound.
const HOP: f32 = 0.02;
/// And while it only matters whether there is any.
const DOOR: f32 = 0.1;
/// What there is to hear now.
pub fn heard() -> Heard {
    #[cfg(feature = "shots")]
    if std::env::var_os("TYTO_SONG").is_some() {
        let t = crate::sys::ticks() as f32 / 1000.0;
        let mood = std::env::var("TYTO_MOOD").ok().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|m| m.trim().parse().ok()).unwrap_or(0.5);
        let loud = |i: f32| (0.4 + 0.3 * (t * (1.1 + i * 0.7) + i).sin() + 0.4 * (1.0 - (t * 2.3).fract()) * (1.0 - i / 5.0)).clamp(0.0, 1.0);
        return Heard { bands: std::array::from_fn(|i| loud(i as f32)), bars: std::array::from_fn(|i| loud(i as f32 / 4.8)), beats: (t * 2.3) as u32, kick: 0.9, energy: mood, flow: 1.0 - mood, every: 1.0 / 2.3, phase: (t * 2.3).fract(), sure: 0.9, ..Heard::REST };
    }
    *HEARD.lock().unwrap()
}
/// Listens to what the PC plays, 50 times a second, until told to stop. Only the levels are kept; the sound itself is
/// thrown away at once. Without `ear` it only wants to know whether there is any, which costs next to nothing.
pub fn listen(ear: bool) {
    let me = LISTENING.fetch_add(1, Relaxed) + 1;
    thread("levels", move || {
        while LISTENING.load(Relaxed) == me {
            // The output may change or vanish; start over with whatever is there.
            let done = capture(me, ear);
            if LISTENING.load(Relaxed) == me {
                if done.is_err() {
                    // Who cannot listen cannot know, and then the player is believed.
                    told(true);
                }
                hush();
                std::thread::sleep(Duration::from_millis(500));
            }
        }
    });
}
pub fn stop_listening() {
    LISTENING.fetch_add(1, Relaxed);
    hush();
}
fn hush() {
    let mut h = HEARD.lock().unwrap();
    (h.bands, h.bars, h.sure) = ([0.0; BANDS], [0.0; BARS], 0.0);
}
fn id(d: &IMMDevice) -> Result<String> {
    Ok(crate::sys::from_pwstr(unsafe { d.GetId()? }))
}
/// The usual output, or the loudest one if nothing is to be heard there.
fn output(e: &IMMDeviceEnumerator) -> Result<IMMDevice> {
    unsafe {
        let peak = |d: &IMMDevice| d.Activate::<IAudioMeterInformation>(CLSCTX_ALL, None).and_then(|m| m.GetPeakValue()).unwrap_or(0.0);
        let usual = e.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
        if peak(&usual) > 0.0 {
            return Ok(usual);
        }
        let all = e.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        let loudest = (0..all.GetCount()?).filter_map(|i| all.Item(i).ok()).map(|d| (peak(&d), d)).max_by(|a, b| a.0.total_cmp(&b.0));
        Ok(loudest.filter(|l| l.0 > 0.0).map_or(usual, |l| l.1))
    }
}
/// So much later than here the sound is heard in wireless headphones, less the time that listening and drawing take. Windows
/// does not know it: for these it says zero. A setting replaces it.
const WIRELESS: u64 = 160;
static BEHIND: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// How many seconds after the player says so something is heard.
pub fn behind() -> f32 {
    BEHIND.load(Relaxed) as f32 / 1000.0
}
const ASK: Duration = Duration::from_secs(5);
fn late(e: &IMMDeviceEnumerator) -> Duration {
    // Which way it is connected: BTHENUM and BTHLEENUM are wireless.
    const WAY: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0), pid: 24 };
    let own = crate::wish::LATE.of(&crate::state::read());
    if own != crate::wish::EVER {
        return Duration::from_millis(own as u64);
    }
    let way = || unsafe { Ok::<_, Error>(e.GetDefaultAudioEndpoint(eRender, eMultimedia)?.OpenPropertyStore(STGM_READ)?.GetValue(&WAY)?.to_string()) };
    if !way().is_ok_and(|w| w.to_uppercase().starts_with("BTH")) {
        return Duration::ZERO;
    }
    Duration::from_millis(WIRELESS)
}
/// Whether somebody wants to know when there is a voice, and what was heard of it since they last asked.
static SINGS: AtomicBool = AtomicBool::new(false);
static VOICES: std::sync::Mutex<Vec<(Instant, f32)>> = std::sync::Mutex::new(Vec::new());
/// Listens for a voice from now on, or no longer.
pub fn listen_for_voices(on: bool) {
    if SINGS.swap(on, Relaxed) && !on {
        VOICES.lock().unwrap().clear();
    }
}
/// When something was heard, and how much like singing it was, since the last time.
pub fn voices() -> Vec<(Instant, f32)> {
    std::mem::take(&mut *VOICES.lock().unwrap())
}
/// All channels as one. Headphones that pretend to have eight get music on two of them; the silent ones do not count.
fn together(frame: &[f32]) -> f32 {
    let (sum, loud) = frame.iter().filter(|s| **s != 0.0).fold((0.0, 0), |(sum, n), s| (sum + s, n + 1));
    let v = sum / loud.max(frame.len().min(2)) as f32;
    // A driver may hand over what is no number at all, and that would stay in every filter for good.
    if v.is_finite() { v.clamp(-8.0, 8.0) } else { 0.0 }
}
/// Says that Windows has the sound ready.
#[implement(IActivateAudioInterfaceCompletionHandler)]
struct Ready(Sender<()>);
impl IActivateAudioInterfaceCompletionHandler_Impl for Ready_Impl {
    fn ActivateCompleted(&self, _: Ref<IActivateAudioInterfaceAsyncOperation>) -> Result<()> {
        let _ = self.0.send(());
        Ok(())
    }
}
/// The sound as the programs make it, wherever it goes to, before volume and mute: on this and many other laptops nothing at
/// all is left of it behind a muted speaker.
fn at_the_source() -> Result<(IAudioClient, usize, f32)> {
    unsafe {
        let mut all = AUDIOCLIENT_ACTIVATION_PARAMS {
            ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
            Anonymous: AUDIOCLIENT_ACTIVATION_PARAMS_0 { ProcessLoopbackParams: AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS { TargetProcessId: std::process::id(), ProcessLoopbackMode: PROCESS_LOOPBACK_MODE_EXCLUDE_TARGET_PROCESS_TREE } },
        };
        // What it points at is ours and is not to be freed by it.
        let wish = std::mem::ManuallyDrop::new(PROPVARIANT {
            Anonymous: PROPVARIANT_0 {
                Anonymous: std::mem::ManuallyDrop::new(PROPVARIANT_0_0 { vt: VT_BLOB, Anonymous: PROPVARIANT_0_0_0 { blob: BLOB { cbSize: size_of_val(&all) as u32, pBlobData: &mut all as *mut _ as *mut u8 } }, ..Default::default() }),
            },
        });
        let (tx, rx) = channel();
        let done: IActivateAudioInterfaceCompletionHandler = Ready(tx).into();
        // Asked for by name, so that a Windows without it can still go the other way.
        type Activate = unsafe extern "system" fn(PCWSTR, *const GUID, *const PROPVARIANT, *mut std::ffi::c_void, *mut *mut std::ffi::c_void) -> HRESULT;
        let ask = GetProcAddress(LoadLibraryExW(w!("mmdevapi.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32)?, s!("ActivateAudioInterfaceAsync")).ok_or_else(Error::from_thread)?;
        let mut op = std::ptr::null_mut();
        std::mem::transmute::<_, Activate>(ask)(VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK, &IAudioClient::IID, &*wish, done.as_raw(), &mut op).ok()?;
        let op = IActivateAudioInterfaceAsyncOperation::from_raw(op);
        rx.recv_timeout(Duration::from_secs(2)).map_err(|_| Error::from(ERROR_TIMEOUT))?;
        let (mut how, mut c) = (HRESULT(0), None);
        op.GetActivateResult(&mut how, &mut c)?;
        how.ok()?;
        let c: IAudioClient = c.ok_or_else(Error::empty)?.cast()?;
        let f = WAVEFORMATEX { wFormatTag: 3, nChannels: 2, nSamplesPerSec: 48000, nAvgBytesPerSec: 48000 * 8, nBlockAlign: 8, wBitsPerSample: 32, cbSize: 0 };
        c.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK | AUDCLNT_STREAMFLAGS_EVENTCALLBACK, 2_000_000, 0, &f, None)?;
        Ok((c, 2, 48000.0))
    }
}
/// What comes out of a device, for a Windows that does not know the other way.
fn at_the_output(d: &IMMDevice) -> Result<(IAudioClient, usize, f32)> {
    unsafe {
        let c: IAudioClient = d.Activate(CLSCTX_ALL, None)?;
        let f = c.GetMixFormat()?;
        let (channels, rate, bits) = ((*f).nChannels as usize, (*f).nSamplesPerSec as f32, (*f).wBitsPerSample);
        let r = c.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, 2_000_000, 0, f, None);
        CoTaskMemFree(Some(f as _));
        r?;
        // The shared mix is always 32-bit float.
        if bits != 32 || channels == 0 { Err(Error::empty()) } else { Ok((c, channels, rate)) }
    }
}
/// Which ways there are to the sound here, for the report.
#[cfg(feature = "diag")]
pub fn ways() -> String {
    let e: Result<IMMDeviceEnumerator> = unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) };
    let told = |r: Result<(IAudioClient, usize, f32)>| r.map_or_else(|e| format!("FAILED {e:?}"), |c| format!("works, {} channels at {} Hz", c.1, c.2));
    let first = told(at_the_source());
    let second = told(e.and_then(|e| at_the_output(&output(&e)?)));
    let players = answer(Manager::RequestAsync()).and_then(|m| m.GetSessions()?.Size());
    format!("from the programs: {first}\nfrom the output: {second}\nplayers Windows knows: {players:?}")
}
#[cfg(feature = "shots")]
static KEEP: std::sync::Mutex<Option<Vec<f32>>> = std::sync::Mutex::new(None);
fn capture(me: u32, listens: bool) -> Result<()> {
    unsafe {
        let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let ((c, channels, rate), here) = match at_the_source() {
            Ok(c) => (c, None),
            _ => {
                let d = output(&e)?;
                (at_the_output(&d)?, Some(id(&d)?))
            }
        };
        let cap: IAudioCaptureClient = c.GetService()?;
        // Told as soon as there is sound, instead of looking for it now and then.
        let comes = if here.is_none() { let e = Owned::new(CreateEventW(None, false, false, None)?); c.SetEventHandle(*e)?; Some(e) } else { None };
        c.Start()?;
        let (mut ring, mut at, mut dance, mut fine) = (vec![0f32; N], 0, Dance::<BANDS>::default(), Dance::<BARS>::default());
        let (mut ear, mut song, mut last) = (Ear::default(), ANEW.load(Relaxed), Instant::now());
        let mut voice: Option<crate::sing::Voice> = None;
        // What was heard and is not to be shown yet.
        let (mut past, mut late, mut asked) = (std::collections::VecDeque::<(Instant, Heard)>::new(), late(&e), Instant::now());
        let mut there = Presence { on: SOUNDS.load(Relaxed), other: 0.0 };
        let (mut any, mut new, mut loudest, mut fresh, mut told_) = (false, 0, 0f32, 0, Heard::REST);
        while LISTENING.load(Relaxed) == me {
            match &comes {
                Some(e) if listens => { WaitForSingleObject(**e, (HOP * 1000.0) as u32); }
                _ => std::thread::sleep(Duration::from_secs_f32(if listens { HOP / 2.0 } else { DOOR })),
            }
            while cap.GetNextPacketSize()? > 0 {
                let (mut p, mut n, mut flags) = (std::ptr::null_mut(), 0u32, 0u32);
                cap.GetBuffer(&mut p, &mut n, &mut flags, None, None)?;
                let silent = flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || p.is_null();
                if !listens || !SINGS.load(Relaxed) {
                    voice = None;
                } else {
                    let (v, came) = (voice.get_or_insert_with(|| crate::sing::Voice::new(rate)), Instant::now());
                    for i in 0..n as usize {
                        let (l, r) = if silent { (0.0, 0.0) } else { let f = std::slice::from_raw_parts((p as *const f32).add(i * channels), channels); (f[0], f[(channels > 1) as usize]) };
                        let clean = |v: f32| if v.is_finite() { v.clamp(-8.0, 8.0) } else { 0.0 };
                        if let Some(sings) = v.hear(clean(l), clean(r)) {
                            // All of a packet comes at once, but it did not sound at once.
                            let ago = Duration::from_secs_f32((n as usize - i) as f32 / rate + crate::sing::LAG);
                            let mut all = VOICES.lock().unwrap();
                            if all.len() < 500 {
                                all.extend(came.checked_sub(ago).map(|t| (t, sings)));
                            }
                        }
                    }
                }
                for i in 0..n as usize {
                    ring[at] = if silent { 0.0 } else { together(std::slice::from_raw_parts((p as *const f32).add(i * channels), channels)) };
                    loudest = loudest.max(ring[at].abs());
                    at = (at + 1) % N;
                }
                #[cfg(feature = "shots")]
                if let Some(k) = KEEP.lock().unwrap().as_mut() {
                    k.extend((1..=n as usize).map(|i| ring[(at + 2 * N - (n as usize).min(N) + i - 1) % N]).take((n as usize).min(N)));
                }
                any |= n > 0 && !silent;
                new += n as usize;
                fresh += n as usize;
                cap.ReleaseBuffer(n)?;
            }
            // A hit is passed on at once, the rest of what there is to know every fiftieth of a second.
            let hit = listens && any && fresh > 0 && ear.quick(&ring, at, fresh, rate);
            fresh = 0;
            if listens && last.elapsed().as_secs_f32() < 0.8 * HOP {
                if hit && LISTENING.load(Relaxed) == me {
                    (told_.beats, told_.kick) = (ear.beats, ear.kick);
                    if late.is_zero() { *HEARD.lock().unwrap() = told_ } else { past.push_back((Instant::now(), told_)) }
                }
                continue;
            }
            if std::mem::replace(&mut song, ANEW.load(Relaxed)) != ANEW.load(Relaxed) {
                ear.anew();
            }
            let dt = std::mem::replace(&mut last, Instant::now()).elapsed().as_secs_f32().min(0.1);
            // Behind a muted speaker nothing is left of the sound where only the output can be heard, so that proves nothing.
            let on = there.step(loudest, dt) || here.is_some();
            if LISTENING.load(Relaxed) == me {
                told(on);
            }
            if !listens {
                (any, new, loudest) = (false, 0, 0.0);
                continue;
            }
            // While nothing plays Windows hands over nothing at all.
            if new > 0 { ear.step(&ring, at, new, rate) } else { ear.idle(dt) }
            let (bands, bars) = if any { (dance.within(bands(ear.moving(), rate), bands(ear.mag(), rate)), fine.within(bars(ear.moving(), rate), bars(ear.mag(), rate))) } else { (dance.step([SILENCE; BANDS]), fine.step([SILENCE; BARS])) };
            if LISTENING.load(Relaxed) == me {
                if asked.elapsed() > ASK {
                    (late, asked) = (self::late(&e), Instant::now());
                    BEHIND.store(late.as_millis() as u32, Relaxed);
                }
                told_ = Heard { bands, bars, ..ear.tell() };
                past.push_back((last, told_));
                while past.len() > 1 && past[1].0.elapsed() >= late {
                    past.pop_front();
                }
                if past[0].0.elapsed() >= late {
                    *HEARD.lock().unwrap() = past[0].1;
                }
                #[cfg(feature = "shots")]
                {
                    *SIGNS_NOW.lock().unwrap() = ear.signs();
                }
            }
            (any, new, loudest) = (false, 0, 0.0);
            // Nothing to hear for two seconds: is it playing somewhere else by now?
            if let Some(here) = here.as_ref().filter(|_| dance.quiet > 0 && dance.quiet % 100 == 0) {
                if id(&output(&e)?)? != *here {
                    break;
                }
            }
        }
        c.Stop()
    }
}
const SILENCE: f32 = -120.0;
/// How far below its loudest moments a band can drop before its bar lies flat, in dB. Music as it is sold today stays within
/// a few dB, so measured against full scale the bars would hardly move.
const SPAN: f32 = 22.0;
/// Anything whose peaks are lower than this is shown as quiet, not blown up.
const FAINT: f32 = -38.0;
/// How much lower than all of the sound a part of it may peak and still count as loud, in dB.
const PART: f32 = 6.0;
/// Turns loudness into the height of the bars.
struct Dance<const K: usize> {
    /// The loudest each band has been lately.
    top: [f32; K],
    out: [f32; K],
    quiet: u32,
}
impl<const K: usize> Default for Dance<K> {
    fn default() -> Dance<K> {
        Dance { top: [FAINT; K], out: [0.0; K], quiet: 0 }
    }
}
impl<const K: usize> Dance<K> {
    /// Called about 50 times a second.
    fn step(&mut self, db: [f32; K]) -> [f32; K] {
        self.within(db, db)
    }
    /// A part of the sound, seen against all of it: the little that is left of a voice stays little.
    fn within(&mut self, db: [f32; K], all: [f32; K]) -> [f32; K] {
        for ((t, db), all) in self.top.iter_mut().zip(db).zip(all) {
            // It takes some ten seconds to get used to a quieter song.
            *t = (*t - 0.06).max(db).max(all - PART).max(FAINT);
        }
        let loudest = self.top.iter().copied().fold(FAINT, f32::max);
        for ((o, db), t) in self.out.iter_mut().zip(db).zip(self.top) {
            // Mostly against its own peaks, and a little against the loudest band, so that a deep voice still looks deep.
            let now = ((db - t * 0.8 - loudest * 0.2) / SPAN + 1.0).clamp(0.0, 1.0);
            // Up at once, down gently.
            *o = if now > *o { *o + (now - *o) * 0.47 } else { *o * 0.81 + now * 0.19 };
        }
        if self.out.iter().all(|v| *v < 0.01) {
            self.out = [0.0; K];
            self.quiet = self.quiet.saturating_add(1);
        } else {
            self.quiet = 0;
        }
        self.out
    }
}
/// Loudness of all the fine ones, each a little of its neighbours too, or they would flicker one by one.
fn bars(mag: &[f32], rate: f32) -> [f32; BARS] {
    let p = parts(mag, rate);
    std::array::from_fn(|i| 20.0 * ((0.6 * p[i] + 0.2 * p[i.saturating_sub(1)] + 0.2 * p[(i + 1).min(BARS - 1)]) * (1.0 + i as f32 * 0.17)).max(1e-6).log10())
}
/// Loudness of five bands in dB.
fn bands(mag: &[f32], rate: f32) -> [f32; BANDS] {
    const EDGES: [f32; BANDS + 1] = [50.0, 160.0, 400.0, 1000.0, 3000.0, 10000.0];
    std::array::from_fn(|b| {
        let i = |hz: f32| ((hz * N as f32 / rate) as usize).clamp(1, N / 2 - 1);
        let (lo, hi) = (i(EDGES[b]), i(EDGES[b + 1]).max(i(EDGES[b]) + 1));
        let peak = mag[lo..hi].iter().copied().fold(0.0, f32::max);
        // Music gets quieter towards the treble; lift it so that all bars dance.
        20.0 * (peak * (1.0 + b as f32 * 0.9)).max(1e-6).log10()
    })
}
#[cfg(test)]
pub mod tests {
    use super::*;
    #[test]
    fn what_is_no_number_is_silence() {
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(together(&[bad, 0.4]), 0.0);
        }
        assert_eq!(together(&[f32::MAX, f32::MAX]), 0.0);
        assert_eq!(together(&[1e9, 0.0]), 8.0);
        assert_eq!(together(&[0.5, 0.3]), 0.4);
        // On two of eight channels it is as loud as on two.
        assert_eq!(together(&[0.5, 0.3, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]), 0.4);
    }
    #[test]
    fn a_tone_lights_up_its_band() {
        for (hz, band) in [(90.0, 0), (250.0, 1), (700.0, 2), (2000.0, 3), (6000.0, 4)] {
            let ring: Vec<f32> = (0..N).map(|i| (std::f32::consts::TAU * hz * i as f32 / 48000.0).sin()).collect();
            let b = bands(crate::ear::Spectrum::new(N).of(&ring, 0), 48000.0);
            assert_eq!((0..BANDS).max_by(|x, y| b[*x].total_cmp(&b[*y])), Some(band), "{hz} Hz: {b:?}");
        }
    }
    /// A song is there soon and survives its quiet moments; a chime of Windows is nothing, and neither is what plays elsewhere.
    #[test]
    fn it_knows_whether_anything_is_heard_here() {
        let run = |p: &mut Presence, seconds: f32, loud: &dyn Fn(f32) -> f32| {
            let mut changes = vec![];
            for i in 0..(seconds * 10.0) as usize {
                let was = p.on;
                if p.step(loud(i as f32 / 10.0), 0.1) != was {
                    changes.push(i as f32 / 10.0);
                }
            }
            changes
        };
        let mut p = Presence::default();
        assert!(run(&mut p, 600.0, &|_| 0.0).is_empty(), "nothing is heard while the phone plays");
        assert!(run(&mut p, 120.0, &|t| if t % 30.0 < 0.45 { 0.2 } else { 0.0 }).is_empty(), "a chime every now and then");
        let there = run(&mut p, 60.0, &|t| if (20.0..23.5).contains(&t) { 0.0 } else { 0.01 });
        assert!(there.len() == 1 && there[0] < 1.0, "a quiet song with a pause in it: {there:?}");
        let gone = run(&mut p, 30.0, &|t| if t < 10.0 { 0.3 } else { 0.00003 });
        assert!(gone.len() == 1 && (14.5..15.6).contains(&gone[0]), "it went over to the phone: {gone:?}");
    }
    #[test]
    fn silence_lies_flat() {
        let mut d = Dance { out: [1.0; BANDS], ..Default::default() };
        assert_eq!((0..40).map(|_| d.step([SILENCE; BANDS])).last(), Some([0.0; BANDS]));
        assert!(d.quiet > 0);
    }
    #[test]
    fn a_quiet_song_moves_as_much_as_a_loud_one() {
        let way = |level: f32| {
            let mut d = Dance { top: [0.0; BANDS], ..Default::default() };
            let all: Vec<f32> = (0..900).map(|i| d.step([level - (i % 15) as f32 * 0.8; BANDS])[0]).skip(600).collect();
            all.iter().copied().fold(0.0, f32::max) - all.iter().copied().fold(1.0, f32::min)
        };
        assert!(way(-30.0) > 0.2 && (way(-30.0) - way(-3.0)).abs() < 0.1, "{} {}", way(-30.0), way(-3.0));
    }
    use crate::ear::tests::{made, noise, plucked, tone};
    /// Somebody sings: a throat with formants, four syllables in a second and a half, a trembling pitch, and an S now and then.
    pub fn sung(t: f32, hz: f32, s: &mut u32) -> f32 {
        let (n, k) = ((t / 0.37) as usize, t % 0.37);
        let note = hz * [1.0, 1.122, 1.26, 1.122, 0.891, 1.0][n % 6];
        let swell = (k / 0.05).min(1.0) * ((0.35 - k) / 0.06).clamp(0.0, 1.0);
        let (a, b) = [(700.0, 1200.0), (400.0, 2100.0), (500.0, 900.0), (300.0, 2500.0)][n % 4];
        let turn = note * t + note * 0.02 / 5.5 / std::f32::consts::TAU * tone(t, 5.5);
        let throat: f32 = (1..=(4200.0 / note) as usize).map(|i| {
            let f = i as f32 * note;
            let near = |c: f32, w: f32| 1.0 / (1.0 + ((f - c) / w).powi(2));
            (std::f32::consts::TAU * (turn * i as f32).fract()).sin() * (0.12 + near(a, 130.0) + 0.6 * near(b, 180.0)) / (i as f32).sqrt()
        }).sum();
        let s_ = if n % 3 == 1 && k < 0.07 { noise(s) * 0.10 } else { 0.0 };
        throat * swell * 0.30 + s_
    }
    fn drums(t: f32, s: &mut u32) -> f32 {
        let (k, h) = (t % 1.0, t % 0.25);
        let kick = tone(k, 52.0 + 60.0 * (-30.0 * k).exp()) * (-11.0 * k).exp();
        let snare = noise(s) * (-20.0 * ((t + 0.5) % 1.0)).exp();
        0.75 * kick + 0.40 * snare + 0.12 * noise(s) * (-60.0 * h).exp()
    }
    /// The heights of the fine bars, and how many beats, of the last seconds.
    fn dance(pcm: &[f32], only: bool) -> (Vec<[f32; BARS]>, u32) {
        let (mut ear, mut fine, mut out) = (Ear::default(), Dance::<BARS>::default(), vec![]);
        ear.all = !only;
        let mut first = 0;
        for (i, at) in (0..pcm.len() - N).step_by(960).enumerate() {
            ear.quick(&pcm[at..at + N], 0, 960, 48000.0);
            ear.step(&pcm[at..at + N], 0, 960, 48000.0);
            let b = fine.within(bars(ear.moving(), 48000.0), bars(ear.mag(), 48000.0));
            if i == 400 { first = ear.beats }
            if i >= 400 { out.push(b) }
        }
        (out, ear.beats - first)
    }
    fn alike(a: &[[f32; BARS]], b: &[[f32; BARS]], r: std::ops::Range<usize>) -> f32 {
        let line = |v: &[[f32; BARS]]| v.iter().map(|b| b[r.clone()].iter().sum::<f32>() / r.len() as f32).collect::<Vec<_>>();
        let (a, b) = (line(a), line(b));
        let mean = |v: &[f32]| v.iter().sum::<f32>() / v.len() as f32;
        let (ma, mb) = (mean(&a), mean(&b));
        let (ab, aa, bb) = a.iter().zip(&b).fold((0.0, 1e-9f32, 1e-9f32), |(x, y, z), (p, q)| (x + (p - ma) * (q - mb), y + (p - ma).powi(2), z + (q - mb).powi(2)));
        ab / (aa * bb).sqrt()
    }
    /// How high the bars of the middle stand where no drum is struck.
    fn left(v: &[[f32; BARS]]) -> f32 {
        let all: Vec<f32> = v.iter().enumerate().filter(|(i, _)| { let k = (*i % 50) as f32 / 50.0 % 0.5; (0.26..0.44).contains(&k) }).map(|(_, b)| b[8..19].iter().sum::<f32>() / 11.0).collect();
        all.iter().sum::<f32>() / all.len() as f32
    }
    #[test]
    fn it_dances_to_the_drums_and_not_to_the_singer() {
        let alone = dance(&made(20.0, drums), true);
        for hz in [115.0, 230.0, 420.0] {
            let song = made(20.0, |t, s| drums(t, s) + sung(t, hz, s));
            let (all, beat) = (dance(&song, false), dance(&song, true));
            let (was, is) = (alike(&all.0, &alone.0, 8..19), alike(&beat.0, &alone.0, 8..19));
            println!("{hz} Hz: like the drums alone {was:.2} -> {is:.2}; stands between them {:.2} -> {:.2} (drums alone {:.2}); beats {} -> {}, drums alone {}", left(&all.0), left(&beat.0), left(&alone.0), all.1, beat.1, alone.1);
            assert!(is > 0.5 && is > was + 0.3 && left(&beat.0) < 0.12 && beat.1.abs_diff(alone.1) <= 4, "{hz}");
        }
    }
    #[test]
    fn without_drums_the_melody_still_moves() {
        let range = |v: &[[f32; BARS]]| { let l: Vec<f32> = v.iter().map(|b| b.iter().sum::<f32>() / BARS as f32).collect(); l.iter().copied().fold(0.0, f32::max) - l.iter().copied().fold(1.0, f32::min) };
        for (what, song) in [("strings", made(20.0, plucked)), ("a singer alone", made(20.0, |t, s| sung(t, 230.0, s))), ("a singer and strings", made(20.0, |t, s| sung(t, 230.0, s) * 0.7 + plucked(t, s)))] {
            let (all, beat) = (dance(&song, false), dance(&song, true));
            println!("{what}: moves {:.2} -> {:.2}, beats {} -> {}", range(&all.0), range(&beat.0), all.1, beat.1);
            assert!(range(&beat.0) > 0.8 * range(&all.0), "{what} stands still");
        }
    }
    #[test]
    fn wishes_do_not_wait() {
        let (tx, rx) = channel();
        [Cmd::Changed, Cmd::Song, Cmd::Players].iter().for_each(|c| tx.send(*c).unwrap());
        assert_eq!(gather(Cmd::Changed, &rx), (true, true, None));
        [Cmd::Toggle, Cmd::Changed].iter().for_each(|c| tx.send(*c).unwrap());
        assert_eq!(gather(Cmd::Players, &rx), (true, false, Some(Cmd::Toggle)));
        assert_eq!(rx.try_recv(), Ok(Cmd::Changed), "what came later is still there");
    }
}
