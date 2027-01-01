//! The words of a song, for the scenes on the whole screen: where they come from, when each of them is sung, and in which manner a
//! scene writes them. Only if somebody wants them, they are looked for beside the music on this PC, and then at LRCLIB.
use crate::cast::{part, Family};
use crate::sing::Sung;
use crate::{app, genre, mixes, state, sys, update};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Whether they are shown, and LRCLIB may be asked for them. Off until somebody wants it.
pub const SWITCH: &str = "MusicLyrics";
/// So many songs are kept, so that nobody is asked twice about what is heard every day.
const MOST: usize = 150;
/// So long nobody is asked again about a song that nobody knows.
const UNKNOWN: u64 = 14 * 24 * 3600 * 10_000_000;
/// Whoever skips through songs asks about none of them.
const SETTLE: Duration = Duration::from_millis(900);
/// The most files that are looked through for the one that plays.
const FILES: usize = 40_000;

/// What is asked for.
#[derive(Clone, PartialEq, Debug)]
pub struct Song {
    pub title: String,
    pub artist: String,
    pub duration: f64,
}
/// A line, with every word and the second it begins, counted from the first.
#[derive(Clone, PartialEq, Debug)]
pub struct Line {
    pub at: f32,
    /// How long it takes to sing.
    pub long: f32,
    pub words: Vec<(f32, String)>,
}
/// The words of a song: in the small parts a scene shows, and line by line as the player lists them, with a line without words where
/// nobody sings for a while.
#[derive(Default, Debug)]
pub struct Text {
    pub parts: Vec<Line>,
    pub whole: Vec<Line>,
    /// What to listen for, to find out whether the lines come when they are sung.
    pub sung: Vec<Sung>,
    /// How far they had to be moved the last time.
    pub by: Option<f32>,
}
pub type Lines = Arc<Text>;
impl Text {
    pub fn of(lines: Vec<Line>, by: Option<f32>) -> Text {
        let mut sung: Vec<Sung> = vec![];
        for (i, l) in lines.iter().enumerate() {
            let until = lines.get(i + 1).map_or(l.at + l.long + 4.0, |n| n.at);
            let letters: usize = l.words.iter().map(|w| w.1.chars().filter(|c| c.is_alphanumeric()).count()).sum();
            // For so long somebody sings for certain, whoever it is.
            let long = (0.075 * letters as f32 + 0.3).min((until - l.at) * 0.88);
            sung.push(Sung { at: l.at, long, words: l.long, before: sung.last().map_or(0.0, |b: &Sung| b.at + b.long).min(l.at), until });
        }
        let mut whole: Vec<Line> = vec![];
        for l in &lines {
            let end = whole.last().map_or(0.0, |b| b.at + b.long + 0.6);
            if l.at - end > BREAK {
                whole.push(Line { at: end, long: l.at - end - 0.25, words: vec![] });
            }
            whole.push(l.clone());
        }
        Text { parts: cut(lines), whole, sung, by }
    }
    pub fn is_empty(&self) -> bool {
        self.parts.is_empty()
    }
}
/// From so many seconds on it is worth saying that nobody sings.
const BREAK: f32 = 5.0;

// ---- Reading them ----
/// The time in `mm:ss.xx`.
fn stamp(t: &str) -> Option<f32> {
    let (m, s) = t.trim().split_once(':')?;
    let (m, s) = (m.parse::<u32>().ok()?, s.replace(':', ".").parse::<f32>().ok()?);
    ((0.0..6000.0).contains(&s) && m < 600).then_some(m as f32 * 60.0 + s)
}
/// What stands between the signs, and what comes after.
fn between(t: &str, a: char, b: char) -> Option<(&str, &str)> {
    t.strip_prefix(a)?.split_once(b)
}
/// Every line that says when it is sung. Where the words do not say it themselves, they are spread over the time there is, the long ones
/// getting more of it.
pub fn parse(text: &str) -> Vec<Line> {
    let mut shift = 0.0;
    let mut found: Vec<(f32, &str)> = vec![];
    for l in text.lines().take(4000) {
        let (mut rest, mut at) = (l.trim_start_matches('\u{feff}').trim(), vec![]);
        while let Some((t, after)) = between(rest, '[', ']') {
            if let Some(ms) = t.trim().strip_prefix("offset:").and_then(|o| o.trim().parse::<f32>().ok()).filter(|ms| ms.abs() < 1e6) {
                shift = ms / 1000.0;
            }
            at.extend(stamp(t));
            rest = after.trim_start();
        }
        found.extend(at.into_iter().map(|t| (t, rest.trim())));
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    let heavy = |w: &str| 1.2 + w.chars().filter(|c| c.is_alphanumeric()).count().min(12) as f32;
    // How long this singer takes for a letter: as in most lines. A ballad takes its time, a rapper does not.
    let mut paces: Vec<f32> = found.windows(2).map(|w| (w[1].0 - w[0].0, w[0].1.split_whitespace().map(heavy).sum::<f32>())).filter(|(gap, w)| (0.4..9.0).contains(gap) && *w > 2.0).map(|(gap, w)| gap / w).collect();
    paces.sort_by(f32::total_cmp);
    let pace = paces.get(paces.len() / 2).copied().unwrap_or(0.075).clamp(0.04, 0.25);
    let mut all = vec![];
    for (i, (at, line)) in found.iter().enumerate() {
        let next = found[i + 1..].iter().map(|n| n.0).find(|n| *n > at + 0.05).unwrap_or(at + 6.0);
        // Each word may have its own time in front of it.
        let (mut words, mut own, mut rest) = (vec![], None, *line);
        while let Some(i) = rest.find('<') {
            let Some((t, after)) = between(&rest[i..], '<', '>') else { break };
            let Some(t) = stamp(t) else { break };
            words.extend(rest[..i].split_whitespace().map(|w| (own, w.to_string())));
            (own, rest) = (Some(t - at), after);
        }
        words.extend(rest.split_whitespace().map(|w| (own, w.to_string())));
        // A note alone says that nobody sings.
        if words.iter().all(|w| w.1.chars().all(|c| !c.is_alphanumeric())) {
            continue;
        }
        // Whoever sings draws breath after a comma.
        let weight = |w: &str| heavy(w) + if w.ends_with([',', '.', '!', '?', ';', ')']) { 1.5 } else { 0.0 };
        let all_of_it: f32 = words.iter().map(|w| weight(&w.1)).sum();
        // Measured with real songs: a line is sung nearly until the next one comes, but nobody drags it over a whole solo.
        let (gap, own) = (next - at, words.iter().any(|w| w.0.is_some()));
        let long = (gap * 0.94).min(all_of_it * pace * 2.0 + 0.3).max(0.3);
        let mut passed = 0.0;
        let words: Vec<(f32, String)> = words.into_iter().map(|(t, w)| {
            let even = long * passed / all_of_it;
            passed += weight(&w);
            (if own { t.unwrap_or(even).max(0.0) } else { even }, w)
        }).collect();
        let long = if own { words.last().map_or(long, |w| w.0 + 0.4).min(gap) } else { long };
        all.push(Line { at: (at - shift).max(0.0), long, words });
    }
    all
}
impl Line {
    #[cfg(test)]
    pub fn text(&self) -> String {
        self.words.iter().map(|w| w.1.as_str()).collect::<Vec<_>>().join(" ")
    }
}
/// Cuts the lines into what is there at once: a few words, so that they can be large. But nothing flits by, however fast somebody is.
pub fn cut(lines: Vec<Line>) -> Vec<Line> {
    const LETTERS: usize = 21;
    const SHORTEST: f32 = 0.75;
    let mut all: Vec<Line> = vec![];
    for (i, l) in lines.iter().enumerate() {
        let size = |w: &(f32, String)| w.1.chars().count() + 1;
        let (n, letters): (usize, usize) = (l.words.len(), l.words.iter().map(size).sum());
        let next = lines.get(i + 1).map_or(f32::MAX, |n| n.at) - l.at;
        let many = letters.div_ceil(LETTERS).max(n.div_ceil(4)).min((l.long / SHORTEST) as usize).max(n.div_ceil(crate::verse::MOST)).clamp(1, n.max(1));
        let (mut from, mut passed) = (0, 0);
        for k in 1..=many {
            // As even as it gets, but rather after a comma than before one; and at least one word for each that is to come.
            let mut to = from + 1;
            passed += size(&l.words[from]);
            while to < n - (many - k) && (k == many || to - from < crate::verse::MOST && {
                let goal = letters * k / many;
                let stop = l.words[to - 1].1.ends_with([',', '.', '!', '?', ';', ')']) && passed + 6 >= goal;
                !stop && passed + size(&l.words[to]) / 2 <= goal
            } || n - to > (many - k) * crate::verse::MOST) {
                passed += size(&l.words[to]);
                to += 1;
            }
            let begins = l.words[from].0;
            let ends = l.words.get(to).map_or(l.long.min(next), |w| w.0);
            all.push(Line { at: l.at + begins, long: (ends - begins).max(0.1), words: l.words[from..to].iter().map(|w| ((w.0 - begins).max(0.0), w.1.clone())).collect() });
            from = to;
        }
    }
    all
}
/// The words come in by themselves, a moment before they are sung: seeing takes longer than hearing.
pub const EARLY: f32 = 0.07;
/// So long a line is there after its last word.
pub const STAYS: f32 = 1.3;
/// Which line belongs to this moment, how long ago it began, and how far it is there. It is gone before the next one comes, or a while
/// after its last word.
pub fn now(lines: &[Line], t: f32) -> Option<(usize, f32, f32)> {
    let i = lines.partition_point(|l| l.at - EARLY <= t).checked_sub(1)?;
    let (l, since) = (&lines[i], t - lines[i].at + EARLY);
    let end = (l.long + STAYS).min(lines.get(i + 1).map_or(f32::MAX, |n| n.at - l.at));
    let there = ((end - since) / 0.13).clamp(0.0, 1.0);
    (there > 0.0).then_some((i, since, there * there * (3.0 - 2.0 * there)))
}

// ---- Beside the music ----
fn big(b: &[u8]) -> usize {
    b.iter().fold(0, |n, b| n << 8 | *b as usize)
}
fn small(b: &[u8]) -> usize {
    b.iter().rev().fold(0, |n, b| n << 8 | *b as usize)
}
/// What a FLAC file says about itself: the words that say when they are sung.
fn in_flac(b: &[u8]) -> Option<String> {
    let mut at = 4;
    b.starts_with(b"fLaC").then_some(())?;
    loop {
        let (kind, len) = (*b.get(at)?, big(b.get(at + 1..at + 4)?));
        if kind & 127 == 4 {
            let c = b.get(at + 4..at + 4 + len)?;
            let mut p = 4 + small(c.get(..4)?);
            let n = small(c.get(p..p + 4)?);
            p += 4;
            for _ in 0..n.min(4000) {
                let len = small(c.get(p..p + 4)?);
                let one = c.get(p + 4..(p + 4).checked_add(len)?)?;
                p += 4 + len;
                let i = one.iter().position(|b| *b == b'=')?;
                let key = String::from_utf8_lossy(&one[..i]).to_uppercase();
                if ["LYRICS", "SYNCEDLYRICS", "UNSYNCEDLYRICS", "UNSYNCED LYRICS"].contains(&key.as_str()) {
                    let t = String::from_utf8_lossy(&one[i + 1..]).into_owned();
                    if !parse(&t).is_empty() {
                        return Some(t);
                    }
                }
            }
            return None;
        }
        if kind > 127 {
            return None;
        }
        at += 4 + len;
    }
}
fn told(b: &[u8], how: u8) -> String {
    match how {
        1 | 2 => {
            let little = if b.starts_with(&[0xFF, 0xFE]) { true } else { !(how == 2 || b.starts_with(&[0xFE, 0xFF])) };
            let u: Vec<u16> = b.chunks_exact(2).map(|c| if little { u16::from_le_bytes([c[0], c[1]]) } else { u16::from_be_bytes([c[0], c[1]]) }).filter(|c| *c != 0xFEFF).collect();
            String::from_utf16_lossy(&u)
        }
        3 => String::from_utf8_lossy(b).into_owned(),
        _ => b.iter().map(|b| *b as char).collect(),
    }
}
/// The same for an MP3 file.
fn in_mp3(b: &[u8]) -> Option<String> {
    b.starts_with(b"ID3").then_some(())?;
    let (v, seven) = (*b.get(3)?, |b: &[u8]| b.iter().fold(0, |n, b| n << 7 | (*b & 127) as usize));
    let end = (10 + seven(b.get(6..10)?)).min(b.len());
    let mut at = 10;
    while v >= 3 && at + 10 <= end {
        let len = if v == 4 { seven(&b[at + 4..at + 8]) } else { big(&b[at + 4..at + 8]) };
        let f = b.get(at + 10..(at + 10).checked_add(len)?)?;
        if &b[at..at + 4] == b"USLT" && len > 4 {
            // How it is written, three letters for the language, a title, and then the words.
            let (how, rest) = (f[0], &f[4..]);
            let cut = if how == 1 || how == 2 { rest.chunks_exact(2).position(|c| c == [0, 0]).map(|i| 2 * i + 2) } else { rest.iter().position(|b| *b == 0).map(|i| i + 1) };
            let t = told(&rest[cut.unwrap_or(0)..], how);
            if !parse(&t).is_empty() {
                return Some(t);
            }
        }
        if len == 0 {
            break;
        }
        at += 10 + len;
    }
    None
}
/// Where the music of this PC is, as Windows knows it.
fn places() -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = sys::music().into_iter().collect();
    let list = std::env::var_os("APPDATA").and_then(|a| std::fs::read_to_string(PathBuf::from(a).join(r"Microsoft\Windows\Libraries\Music.library-ms")).ok()).unwrap_or_default();
    all.extend(list.split("<url>").skip(1).filter_map(|p| p.split_once("</url>")).map(|p| PathBuf::from(p.0.replace("&amp;", "&"))).filter(|p| p.is_absolute()));
    all.dedup();
    all
}
/// The file a song may be in, or the one with its words. The name of the song has to be in its name, and the artist somewhere on the way.
fn look_for(song: &Song, places: &[PathBuf], sings: &dyn Fn(&Path) -> Option<String>) -> Option<String> {
    let (title, artist) = (genre::plain(&song.title), genre::plain(genre::names(&song.artist).last().unwrap_or(&"")));
    if title.is_empty() {
        return None;
    }
    let (mut left, mut open, mut found) = (FILES, places.to_vec(), vec![]);
    while let Some(d) = open.pop() {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let (Some(left_), Ok(kind)) = (left.checked_sub(1), e.file_type()) else { return None };
            left = left_;
            let p = e.path();
            // What Windows only links to may lead in circles.
            if kind.is_dir() {
                open.push(p);
            } else if p.extension().and_then(|x| x.to_str()).is_some_and(|x| ["lrc", "flac", "mp3"].contains(&x.to_lowercase().as_str())) {
                let stem = genre::plain(&p.file_stem().unwrap_or_default().to_string_lossy());
                let bare = stem.trim_start_matches(|c: char| c.is_ascii_digit());
                let whole = genre::plain(&p.to_string_lossy());
                if stem.contains(&title) && (whole.contains(&artist) && !artist.is_empty() || bare == title) {
                    // Words of their own first, and the name that says least besides.
                    found.push((!p.extension().is_some_and(|x| x.eq_ignore_ascii_case("lrc")), stem.len(), p));
                }
            }
        }
    }
    found.sort();
    found.iter().take(4).find_map(|f| sings(&f.2))
}
fn sung(p: &Path) -> Option<String> {
    use std::io::Read;
    // They stand at the beginning, but a large cover may come before them.
    let mut b = vec![];
    std::fs::File::open(p).ok()?.take(12 << 20).read_to_end(&mut b).ok()?;
    let t = if p.extension()?.eq_ignore_ascii_case("lrc") { Some(told(&b, if b.starts_with(&[0xFF, 0xFE]) || b.starts_with(&[0xFE, 0xFF]) { 1 } else { 3 })) } else { in_flac(&b).or_else(|| in_mp3(&b)) };
    t.filter(|t| !parse(t).is_empty())
}

// ---- On the web ----
/// The name without what is only said about this copy of it: who else is on it, and when it was made anew.
fn bare(title: &str) -> &str {
    const SAID: [&str; 12] = ["feat", "ft.", "with ", "remaster", "version", "edit", "from ", "deluxe", "bonus", "explicit", "mono", "stereo"];
    let says = |rest: &str| { let r = rest.to_lowercase(); SAID.iter().any(|w| r.contains(w)) };
    let cut = [" (", " [", " - "].iter().filter_map(|s| title.find(s)).filter(|i| says(&title[*i..])).min();
    cut.map_or(title, |i| &title[..i]).trim()
}
/// First for the very song, then for one of that name by the first of its artists.
fn question(s: &Song, again: bool) -> String {
    let q = if again {
        format!("search?track_name={}&artist_name={}", update::safe(bare(&s.title)), update::safe(genre::names(&s.artist).last().unwrap_or(&"")))
    } else {
        format!("get?artist_name={}&track_name={}&duration={}", update::safe(&s.artist), update::safe(&s.title), s.duration.round() as u64)
    };
    #[cfg(feature = "shots")]
    if let Ok(at) = std::env::var("TYTO_WORDS") {
        return format!("{at}/{q}");
    }
    format!("https://lrclib.net/api/{q}")
}
/// `None`: that was no answer. Empty: nobody knows them, or nobody sings.
fn answered(status: u32, answer: &[u8]) -> Option<String> {
    match status {
        200 => Some(serde_json::from_slice::<Value>(answer).ok()?["syncedLyrics"].as_str().unwrap_or_default().into()),
        404 => Some(String::new()),
        _ => None,
    }
}
/// Of all with that name the one that is as long as this: the words of another version come at other times.
fn closest(answer: &[u8], long: f64) -> Option<String> {
    let v: Value = serde_json::from_slice(answer).ok()?;
    let off = |v: &Value| (v["duration"].as_f64().unwrap_or(0.0) - long).abs();
    let all = v.as_array()?.iter().filter(|v| off(v) <= 3.0).filter_map(|v| Some((off(v), v["syncedLyrics"].as_str().filter(|t| !t.is_empty())?)));
    Some(all.min_by(|a, b| a.0.total_cmp(&b.0)).map_or_else(String::new, |x| x.1.into()))
}
fn ask(s: &Song) -> Option<String> {
    let get = |again| update::get_as(&format!("{}/{}", app::NAME.replace(' ', "-"), app::VERSION), &question(s, again), 2 << 20).ok();
    let (status, answer) = get(false)?;
    let text = answered(status, &answer)?;
    if !text.is_empty() {
        return Some(text);
    }
    match get(true)? {
        (200, answer) => closest(&answer, s.duration),
        (404, _) => Some(text),
        _ => None,
    }
}

// ---- What is known ----
fn file() -> PathBuf {
    state::dir().join("words.json")
}
fn read() -> Value {
    std::fs::read_to_string(file()).ok().and_then(|t| serde_json::from_str(&t).ok()).filter(Value::is_object).unwrap_or(json!({}))
}
fn key(s: &Song) -> String {
    format!("{} {}", genre::plain(&s.artist), genre::plain(&s.title))
}
fn known(all: &Value, s: &Song, now: u64) -> Option<String> {
    let a = &all[key(s)];
    let t = a["Text"].as_str()?;
    (!t.is_empty() || now.saturating_sub(a["When"].as_u64()?) < UNKNOWN).then(|| t.into())
}
/// How far the lines of this song had to be moved.
fn moved(all: &Value, s: &Song) -> Option<f32> {
    all[key(s)]["By"].as_i64().map(|ms| ms as f32 / 1000.0)
}
/// One at a time may change what is kept.
static KEPT: Mutex<()> = Mutex::new(());
/// Keeps how far the lines of a song belong from where they were written down. Only for songs that are kept anyway.
pub fn learned(s: Song, by: f32) {
    crate::media::thread("words kept", move || {
        let _one = KEPT.lock();
        let mut all = read();
        let (k, ms) = (key(&s), (by * 1000.0).round() as i64);
        if let Some(a) = all.get_mut(&k).and_then(Value::as_object_mut).filter(|a| a.get("By").and_then(Value::as_i64).is_none_or(|b| (b - ms).abs() > 30)) {
            a.insert("By".into(), ms.into());
            let _ = std::fs::write(file(), all.to_string());
        }
    });
}
fn keep(all: &mut Value, s: &Song, text: &str, now: u64) {
    let Some(m) = all.as_object_mut() else { return };
    m.shift_remove(&key(s));
    while m.len() >= MOST {
        let Some(k) = m.keys().next().cloned() else { break };
        m.shift_remove(&k);
    }
    m.insert(key(s), json!({ "Text": text, "When": now }));
}
/// Whether they are wanted has changed. What was kept goes when they are not.
pub fn switched(on: bool) {
    state::set(SWITCH, on);
    if !on {
        let _ = std::fs::remove_file(file());
    }
}

/// Finds the words of one song after the other and tells of them, or that there are none. Of several that come quickly only the last one
/// counts.
pub fn follow(rx: Receiver<Song>, tell: impl Fn(Song, Lines)) {
    let web = || state::on(&state::read(), SWITCH);
    let mut rest: Option<Instant> = None;
    while let Ok(mut song) = rx.recv() {
        while let Ok(s) = rx.recv_timeout(SETTLE) {
            song = s;
        }
        let (mut text, mut by) = (look_for(&song, &places(), &sung), None);
        // Without its length it may be another version, whose words come at other times.
        if text.is_none() && web() && song.duration > 20.0 && !song.artist.trim().is_empty() {
            let mut all = read();
            (text, by) = (known(&all, &song, sys::now()), moved(&all, &song));
            if text.is_none() && rest.is_none_or(|r| r < Instant::now()) {
                match ask(&song) {
                    Some(t) if web() => {
                        let _one = KEPT.lock();
                        all = read();
                        keep(&mut all, &song, &t, sys::now());
                        let _ = std::fs::write(file(), all.to_string());
                        text = Some(t);
                    }
                    Some(_) => {}
                    // It has trouble, or the PC is not on the web. Later, then.
                    None => rest = Some(Instant::now() + Duration::from_secs(120)),
                }
            }
        }
        tell(song, Arc::new(Text::of(parse(&text.unwrap_or_default()), by)));
    }
}
/// Where they are shown: in the scene itself, or beside the player. Only what was chosen last is kept.
pub const WHERE: &str = "LyricsIn";
pub fn beside(st: &Value) -> bool {
    st[WHERE].as_str() == Some("player")
}
/// What the scene of the whole screen shows of them, when that is a good moment for solid letters now and then.
pub fn written(look: usize, line: usize, power: f32) -> Hand {
    let h = hand(look);
    if power > 0.42 && line % 5 == 3 && !matches!(h, Hand::Dots | Hand::Melt | Hand::Dust) { Hand::Blocks } else { h }
}
/// What was found last, and for which song.
pub static FOUND: Mutex<Option<(Song, Lines)>> = Mutex::new(None);

// ---- In which manner ----
/// How a scene writes them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hand {
    /// Letters of light.
    Glow,
    /// Cut out of paper, slanted.
    Cards,
    /// In coarse dots.
    Dots,
    /// Swimming, and melting in the end.
    Melt,
    /// A picture that slips on every beat.
    Slip,
    /// Thick, with a rough brush.
    Brush,
    /// Solid blocks that stand in the room.
    Blocks,
    /// Out of dust, and back into it.
    Dust,
}
pub fn hand(look: usize) -> Hand {
    use Hand::*;
    if let Some(t) = mixes::theme_of(look) {
        return match mixes::called(t) {
            "moontower" | "royalroad" | "tatamimaze" | "endlessstair" | "noirstreet" | "vinylroom" | "funfair" => Cards,
            "pixelquest" | "torchkeep" | "neonarcade" | "voxelisle" | "gravehill" => Dots,
            "mushroomwood" | "slimejungle" | "reef" | "greenhouse" | "riverbridge" | "campfire" => Melt,
            "staticfog" | "undercity" | "neonmoon" | "orbitstation" | "redsea" | "nightdrive" => Slip,
            "hellforge" | "inkcarnival" | "bloodalley" | "nightshrine" | "greatwave" | "greatwall" | "blacksun" | "whaleport" => Brush,
            "concert" | "streetrun" | "garagebay" | "palmracer" | "starfighter" | "mechbay" | "powerup" | "highsea" => Blocks,
            "desert" | "ghats" | "bonfire" | "colossus" | "whitedesert" | "belltower" | "lighthouse" => Dust,
            _ => Glow,
        };
    }
    match part(look).family {
        Family::Light | Family::Nature | Family::Glass | Family::India => Glow,
        Family::Shape | Family::Sound => Cards,
        Family::Game => Dots,
        Family::Haze | Family::Water => Melt,
        Family::Lab | Family::Fractal => Slip,
        Family::Ink | Family::Haunt | Family::Anime | Family::Force => Brush,
        Family::Drive | Family::Engine | Family::Tunnel => Blocks,
        Family::Space => Dust,
    }
}
impl Hand {
    /// One of the typefaces that suit it, all of them Windows' own: its name, how heavy, and whether it leans. `odd` goes from 0 to 1.
    pub fn face(self, odd: f32) -> (&'static str, i32, bool) {
        let all: &[(&str, i32, bool)] = match self {
            Hand::Glow => &[("Segoe UI Variable Display", 700, false), ("Candara", 700, true), ("Segoe UI Variable Display", 300, false), ("Trebuchet MS", 700, false)],
            Hand::Cards => &[("Impact", 400, false), ("Franklin Gothic Medium", 400, false), ("Georgia", 700, true), ("Arial Black", 900, false)],
            Hand::Dots => &[("Consolas", 700, false), ("Lucida Console", 700, false)],
            Hand::Melt => &[("Ink Free", 700, false), ("Gabriola", 700, false), ("Segoe Script", 700, false), ("Comic Sans MS", 700, true)],
            Hand::Slip => &[("Bahnschrift", 700, false), ("Consolas", 700, true), ("Bahnschrift", 300, false), ("Arial Black", 900, false)],
            Hand::Brush => &[("Impact", 400, false), ("Segoe Print", 700, false), ("Ink Free", 700, false), ("Impact", 400, true)],
            Hand::Blocks => &[("Arial Black", 900, false), ("Impact", 400, false), ("Bahnschrift", 700, false)],
            Hand::Dust => &[("Sitka Banner", 600, false), ("Palatino Linotype", 700, true), ("Constantia", 400, false)],
        };
        all[((odd * all.len() as f32) as usize).min(all.len() - 1)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_come_with_their_times() {
        let l = parse("\u{feff}[ti:A song]\n[offset:+500]\n[00:10.50] one two three\r\n[00:14.00][00:30.00]again\n[00:18.00]\u{266a}\n[00:20.00] <00:20.00>first <00:21.00> second\nno time\n[bad]x\n[00:33.123]");
        let t: Vec<_> = l.iter().map(|l| (l.at, l.text())).collect();
        assert_eq!(t, [(10.0, "one two three".into()), (13.5, "again".into()), (19.5, "first second".into()), (29.5, "again".into())]);
        assert!(l[0].words.windows(2).all(|w| w[0].0 < w[1].0) && l[0].words[0].0 == 0.0 && l[0].words[2].0 < l[0].long);
        assert_eq!(l[2].words[1].0, 1.0);
        assert!(parse("").is_empty() && parse("just words\nwithout times").is_empty() && parse("[99:99:99]\n[-1:3]x\n[").is_empty());
    }
    #[test]
    fn whatever_a_file_says_it_is_read_and_sung() {
        // Anybody may have written it. Made up of what such files have, in every wrong order.
        let bits = ["[00:12.34]", "[00:12.34]", "[00:00]", "[99:99.99]", "[599:59]", "[1:inf]", "[1:nan]", "[-1:3]", "[offset:-9000]", "[offset:1e9]", "[offset:nan]", "[ar:]", "[", "]", "<", ">", "<00:13>", "<00:01.5>",
            "<9:99999>", "one two", "a", "éè", "夜の歌", "مرحبا", "🎵", "…", " ", "\u{feff}", "\0", "\n", "\n", "\n", "w".repeat(3000).leak(), "a,b.c!"];
        let mut seed = 77u32;
        let mut roll = |n: usize| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) as usize % n
        };
        for round in 0..3000 {
            let text: String = (0..roll(60)).map(|_| bits[roll(bits.len())]).collect();
            let known = [None, Some(0.4), Some(-90.0)][round % 3];
            let t = Text::of(parse(&text), known);
            for l in t.parts.iter().chain(&t.whole) {
                assert!(l.at.is_finite() && l.at >= 0.0 && l.long.is_finite() && l.words.iter().all(|w| w.0.is_finite()), "{l:?}");
            }
            let mut f = crate::sing::Follow::new(t.sung.clone(), known);
            for i in 0..40 {
                let at = [i as f32 * 0.7, roll(40_000) as f32, -1.0][roll(3)];
                (0..20).for_each(|k| f.hear(at + k as f32 * 0.02, roll(40) as f32 / 10.0 - 2.0));
                let says = f.clock(at, [0.013, 0.0, 2.0][roll(3)]);
                assert!(says.is_finite() && (says - at).abs() < 12.0, "{says} at {at}");
                for all in [&t.parts, &t.whole] {
                    if let Some((n, a, b)) = now(all, says) {
                        assert!(n < all.len() && a.is_finite() && b.is_finite());
                    }
                }
            }
        }
    }
    #[test]
    fn one_line_at_a_time_and_none_in_a_solo() {
        let l = parse("[00:05.00]one two\n[00:08.00]three four\n[01:00.00]five\n");
        assert_eq!(now(&l, 0.0), None);
        assert_eq!((now(&l, 5.5).unwrap().0, now(&l, 5.5).unwrap().2), (0, 1.0));
        assert_eq!(now(&l, 9.0).unwrap().0, 1);
        assert_eq!(now(&l, 30.0), None);
        // Never two at once, and nothing jumps.
        let mut was = (0, 0.0f32);
        for i in 0..70 * 60 {
            let n = now(&l, i as f32 / 60.0).map_or((was.0, 0.0), |n| (n.0, n.2));
            // What is sung comes at once, what was sung goes softly.
            assert!(was.1 - n.1 < 0.22 && (n.0 == was.0 || was.1 < 0.2), "{i}: {was:?} {n:?}");
            was = n;
        }
        assert_eq!(now(&[], 3.0), None);
    }
    #[test]
    fn few_words_at_once_but_never_too_short() {
        let mut r = 11u32;
        let mut n = || { r = r.wrapping_mul(1664525).wrapping_add(1013904223); r >> 9 };
        for _ in 0..400 {
            let (mut text, mut at) = (String::new(), 1.0f32);
            for _ in 0..12 {
                text += &format!("[{:02}:{:05.2}]", at as u32 / 60, at % 60.0);
                (0..1 + n() % 24).for_each(|_| text += &format!("{}{} ", "abcdefghijklmnopq".split_at(1 + n() as usize % 14).0, if n() % 5 == 0 { "," } else { "" }));
                text += "\n";
                at += 0.4 + (n() % 700) as f32 / 100.0;
            }
            let whole = parse(&text);
            let few = cut(whole.clone());
            // Nothing is lost and nothing changes its place.
            let all = |l: &[Line]| l.iter().map(|l| l.text()).collect::<Vec<_>>().join(" ");
            assert_eq!(all(&whole), all(&few));
            assert!(few.windows(2).all(|w| w[0].at <= w[1].at + 0.01), "{few:?}");
            assert!(few.iter().all(|l| (1..=crate::verse::MOST).contains(&l.words.len()) && l.words[0].0 == 0.0 && l.words.windows(2).all(|w| w[0].0 <= w[1].0)));
        }
        let l = cut(parse("[00:10.00]one two three four, five six seven eight\n[00:18.00]x"));
        assert_eq!(l.iter().map(Line::text).collect::<Vec<_>>(), ["one two three four,", "five six seven eight", "x"]);
    }
    #[test]
    fn they_are_found_in_the_files() {
        let words = "[00:01.00]la\n[00:02.00]lala";
        let one = |k: &str, v: &str| { let t = format!("{k}={v}"); [&(t.len() as u32).to_le_bytes()[..], t.as_bytes()].concat() };
        let c = [&3u32.to_le_bytes()[..], b"abc", &2u32.to_le_bytes(), &one("TITLE", "x"), &one("Lyrics", words)].concat();
        let flac = [&b"fLaC"[..], &[0, 0, 0, 2, 9, 9], &[0x84], &(c.len() as u32).to_be_bytes()[1..], &c].concat();
        assert_eq!(in_flac(&flac).as_deref(), Some(words));
        // The same words in an MP3 file, as many programs write them.
        let u: Vec<u8> = [0xFEFFu16, 0].into_iter().chain([0xFEFF]).chain(words.encode_utf16()).flat_map(|c| c.to_le_bytes()).collect();
        let f = [&[1u8][..], b"eng", &u].concat();
        let frame = [&b"USLT"[..], &(f.len() as u32).to_be_bytes(), &[0, 0], &f].concat();
        let n = frame.len();
        let mp3 = [&b"ID3\x03\0\0"[..], &[(n >> 21) as u8 & 127, (n >> 14) as u8 & 127, (n >> 7) as u8 & 127, n as u8 & 127], &frame].concat();
        assert_eq!(in_mp3(&mp3).as_deref(), Some(words));
        // Whatever a broken file says, it only has no words.
        let mut r = 7u32;
        for f in [&flac, &mp3] {
            for i in 0..f.len() {
                assert!(in_flac(&f[..i]).is_none() || i == f.len());
                let _ = in_mp3(&f[..i]);
                let mut b = f.to_vec();
                r = r.wrapping_mul(1664525).wrapping_add(1013904223);
                b[i] = (r >> 13) as u8;
                let _ = (in_flac(&b), in_mp3(&b), sys::now());
            }
        }
    }
    #[test]
    fn whole_lines_know_where_nobody_sings() {
        let t = Text::of(parse("[00:12.00]one two three\n[00:15.00]four five six\n[00:40.00]seven\n"), Some(0.4));
        // A pause at the beginning, and one before the last line.
        assert_eq!(t.whole.iter().map(|l| l.words.len()).collect::<Vec<_>>(), [0, 3, 3, 0, 1]);
        assert!(t.whole.windows(2).all(|w| w[0].at + w[0].long <= w[1].at) && t.by == Some(0.4) && t.sung.len() == 3);
        assert!(t.sung.iter().all(|s| s.long > 0.0 && s.at + s.long <= s.until && s.before <= s.at));
        assert!(Text::of(vec![], None).is_empty());
    }
    #[test]
    fn how_far_a_song_was_moved_is_kept() {
        let s = Song { title: "a".into(), artist: "b".into(), duration: 100.0 };
        let mut all = json!({});
        keep(&mut all, &s, "[00:01.00]x", 1000);
        assert_eq!(moved(&all, &s), None);
        all[key(&s)]["By"] = json!(-420);
        assert_eq!(moved(&all, &s), Some(-0.42));
        all[key(&s)]["By"] = json!("x");
        assert_eq!(moved(&all, &s), None);
    }
    #[test]
    fn the_right_file_is_found() {
        let d = std::env::temp_dir().join(format!("tyto-words-{}", std::process::id()));
        let _ = std::fs::create_dir_all(d.join("Nobody").join("Record"));
        for f in ["Nobody/Record/01 - Sea Song.flac", "Nobody/Record/02 - Sea Song (Live).lrc", "Nobody/Record/03 - Other.lrc", "Sea Song.mp3"] {
            std::fs::write(d.join(f), "").unwrap();
        }
        let ask = |title: &str, artist: &str| look_for(&Song { title: title.into(), artist: artist.into(), duration: 0.0 }, &[d.clone()], &|p| Some(p.file_name().unwrap().to_string_lossy().into_owned()));
        assert_eq!(ask("Sea Song (Live)", "Nobody & Friends").as_deref(), Some("02 - Sea Song (Live).lrc"));
        assert_eq!(ask("Other", "Nobody").as_deref(), Some("03 - Other.lrc"));
        assert_eq!(ask("Sea Song", "Somebody").as_deref(), Some("Sea Song.mp3"));
        assert_eq!((ask("Sea", "Somebody"), ask("", "Nobody")), (None, None));
        let _ = std::fs::remove_dir_all(d);
    }
    #[test]
    fn the_web_is_asked_well_and_once() {
        let s = Song { title: "A & B?".into(), artist: "J\u{f6}rg".into(), duration: 201.6 };
        assert!(question(&s, false).ends_with("get?artist_name=J%C3%B6rg&track_name=A%20%26%20B%3F&duration=202"));
        // A second time in plainer words, and only what is as long as the song.
        for (is, to) in [("One (feat. Two)", "One"), ("One - 2011 Remaster", "One"), ("One (Two) - Single Version", "One"), ("One - Two", "One - Two"), ("One (Part 2)", "One (Part 2)"), ("(Two) One", "(Two) One"), ("feat", "feat")] {
            assert_eq!(bare(is), to);
        }
        let t = Song { title: "One (feat. Two)".into(), artist: "Somebody, Two".into(), duration: 200.0 };
        assert!(question(&t, true).ends_with("search?track_name=One&artist_name=Somebody"));
        let all = br#"[{"duration":190.0,"syncedLyrics":"a"},{"duration":202.0,"syncedLyrics":"b"},{"duration":200.5,"syncedLyrics":"c"},{"duration":200.0,"syncedLyrics":null}]"#;
        assert_eq!((closest(all, 200.0).as_deref(), closest(all, 300.0).as_deref(), closest(b"[]", 1.0).as_deref(), closest(b"<", 1.0)), (Some("c"), Some(""), Some(""), None));
        assert_eq!(answered(200, br#"{"syncedLyrics":"[00:01.00]x"}"#).as_deref(), Some("[00:01.00]x"));
        assert_eq!((answered(200, br#"{"syncedLyrics":null}"#).as_deref(), answered(404, b""), answered(500, b""), answered(200, b"<html>")), (Some(""), Some(String::new()), None, None));
        let mut all = json!({});
        keep(&mut all, &s, "", 1000);
        assert_eq!((known(&all, &s, 1001).as_deref(), known(&all, &s, 1001 + UNKNOWN)), (Some(""), None));
        for i in 0..300 {
            keep(&mut all, &Song { title: format!("t{i}"), ..s.clone() }, "[00:01.00]x", 1000);
        }
        assert_eq!(all.as_object().unwrap().len(), MOST);
    }
    #[test]
    fn every_hand_is_used() {
        let mut n = [0; 8];
        (0..crate::dj::LOOKS.len()).for_each(|l| n[hand(l) as usize] += 1);
        println!("HANDS {n:?}");
        assert!(n.iter().all(|n| *n > 12), "{n:?}");
    }
}
