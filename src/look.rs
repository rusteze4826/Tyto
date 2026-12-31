//! Smooth's glass and movement in the accent colour of Windows, and always strong enough to read what is on it.
use crate::sys;
use smooth_motion::{Motion, Speed, Style};
use smooth_shapes::color::{self, rgb, Color, Palette};
use std::path::PathBuf;
use windows::core::*;
use windows::Win32::Foundation::GENERIC_READ;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Registry::HKEY_CURRENT_USER;
use windows::Win32::UI::WindowsAndMessaging::*;

pub struct Look {
    pub pal: Palette,
    /// The glass of the wheels. It carries pictures and no words, so more of what is behind may show.
    pub clear: (Color, Color),
    pub motion: Motion,
    pub live: bool,
    pub font: String,
    /// Smooth's own size setting; comes on top of the scale of the screen.
    pub size: f32,
    pub bottom: bool,
    pub magnify: bool,
    /// How much icons near the pointer grow.
    pub growth: f32,
    pub stamp: u64,
}

pub fn config() -> PathBuf {
    sys::env("LOCALAPPDATA").join(r"Smooth\config.toml")
}
/// One simple value of a TOML file.
fn value<'a>(t: &'a str, section: &str, key: &str) -> Option<&'a str> {
    let mut here = false;
    for l in t.lines().map(str::trim) {
        if let Some(s) = l.strip_prefix('[') {
            here = s.trim_end_matches(']') == section;
        } else if here {
            if let Some((k, v)) = l.split_once('=').filter(|x| x.0.trim() == key) {
                let _ = k;
                return Some(v.trim().trim_matches('"'));
            }
        }
    }
    None
}

fn is_dark(theme: &str) -> bool {
    match theme {
        "dark" => true,
        "light" => false,
        _ => sys::number(HKEY_CURRENT_USER, THEME, "SystemUsesLightTheme") != Some(1),
    }
}

impl Look {
    /// Only that, for what Windows draws for us.
    pub fn dark() -> bool {
        is_dark(value(&std::fs::read_to_string(config()).unwrap_or_default(), "look", "theme").unwrap_or_default())
    }
    pub fn read() -> Look {
        let t = std::fs::read_to_string(config()).unwrap_or_default();
        let get = |s: &str, k: &str| value(&t, s, k).unwrap_or_default();
        let dark = is_dark(get("look", "theme"));
        let (pal, clear) = palette(dark, accent(get("look", "accent")), get("look", "tint").parse().unwrap_or(0.62));
        let mut moves = BOOL(1);
        let _ = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut moves as *mut _ as _), Default::default()) };
        Look {
            pal,
            clear,
            motion: Motion {
                style: if get("look", "style") == "calm" { Style::Calm } else { Style::Springy },
                speed: match get("look", "speed") {
                    "relaxed" => Speed::Relaxed,
                    "snappy" => Speed::Snappy,
                    _ => Speed::Normal,
                },
                reduced: !moves.as_bool(),
            },
            // Before Windows 11 there is no brush for what is behind a window.
            live: crate::rig::build() >= crate::rig::ELEVEN && get("look", "glass") != "solid" && sys::number(HKEY_CURRENT_USER, THEME, "EnableTransparency") != Some(0),
            font: get("look", "font").into(),
            size: match get("general", "size") {
                "small" => 0.88,
                "large" => 1.14,
                "larger" => 1.3,
                // Since 0.7.1 it is a percentage.
                n => n.parse::<f32>().map_or(1.0, |n| (n / 100.0).clamp(0.6, 1.8)),
            },
            bottom: get("bar", "edge") != "top",
            magnify: get("bar", "magnify") != "false",
            growth: get("bar", "growth").parse::<f32>().unwrap_or(1.4).clamp(1.0, 1.6),
            stamp: Self::stamp(),
        }
    }
    /// Another number when something it is made from has changed. Smooth keeps more in its file than its looks.
    pub fn stamp() -> u64 {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let t = std::fs::read_to_string(config()).unwrap_or_default();
        let mut h = DefaultHasher::new();
        for (s, k) in [("look", "theme"), ("look", "accent"), ("look", "tint"), ("look", "glass"), ("look", "font"), ("look", "style"), ("look", "speed"), ("general", "size"), ("bar", "edge"), ("bar", "magnify"), ("bar", "growth")] {
            value(&t, s, k).hash(&mut h);
        }
        for k in ["SystemUsesLightTheme", "EnableTransparency"] {
            sys::number(HKEY_CURRENT_USER, THEME, k).hash(&mut h);
        }
        shades().hash(&mut h);
        // Wallpaper Engine puts a new picture under a new name; others write over the old one.
        let p = wallpaper();
        std::fs::metadata(&p).and_then(|m| m.modified()).ok().hash(&mut h);
        p.hash(&mut h);
        h.finish()
    }
}
const THEME: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";

/// The accent of Windows in its eight shades, from light to dark, as it keeps them for its own programs.
fn shades() -> Option<Vec<u8>> {
    sys::Key::open(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent")?.bytes("AccentPalette").filter(|b| b.len() >= 32)
}
/// How much colour there is in it.
fn chroma(c: Color) -> f32 {
    c.r.max(c.g).max(c.b) - c.r.min(c.g).min(c.b)
}
/// The accent itself, not one of its lighter shades: those turn orange into yellow and red into pink. Wallpaper Engine hands Windows whatever colour a wallpaper
/// comes with, and with some that is next to black: then it is the main colour of the picture, found the way Smooth finds it.
fn accent(smooth: &str) -> Color {
    #[cfg(feature = "shots")]
    if let Some(c) = std::env::var("TYTO_ACCENT").ok().and_then(|c| Color::parse(&c)) {
        return c;
    }
    let shades = shades();
    let shade = |i: usize| shades.as_ref().map(|b| rgb(u32::from_be_bytes([0, b[4 * i], b[4 * i + 1], b[4 * i + 2]])));
    let own = shade(3);
    if let Some(c) = own.filter(|c| chroma(*c) >= 0.15) {
        return c;
    }
    Color::parse(smooth).or_else(|| color::accent(&small(&wallpaper())?)).or(own).unwrap_or(rgb(0x0078d4))
}
/// Where Windows and Wallpaper Engine keep the picture on the desktop.
pub fn themes() -> PathBuf {
    sys::env("APPDATA").join(r"Microsoft\Windows\Themes")
}
fn wallpaper() -> PathBuf {
    #[cfg(feature = "shots")]
    if let Some(p) = std::env::var_os("TYTO_WALLPAPER") {
        return p.into();
    }
    let own = sys::Key::open(HKEY_CURRENT_USER, r"Control Panel\Desktop").and_then(|k| k.text("WallPaper")).map(PathBuf::from).filter(|p| p.is_file());
    own.unwrap_or_else(|| themes().join("TranscodedWallpaper"))
}
/// A picture, small, as RGBA.
fn small(path: &std::path::Path) -> Option<Vec<u8>> {
    const W: u32 = 320;
    const H: u32 = 180;
    let load = || -> Result<Vec<u8>> {
        unsafe {
            let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
            let frame = f.CreateDecoderFromFilename(&HSTRING::from(path), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)?.GetFrame(0)?;
            let small = f.CreateBitmapScaler()?;
            small.Initialize(&frame, W, H, WICBitmapInterpolationModeFant)?;
            let rgba = f.CreateFormatConverter()?;
            rgba.Initialize(&small, &GUID_WICPixelFormat32bppRGBA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
            let mut out = vec![0u8; (W * H * 4) as usize];
            rgba.CopyPixels(std::ptr::null(), W * 4, &mut out)?;
            Ok(out)
        }
    };
    load().ok()
}
/// From the order Windows keeps pictures in to the one of the colour finder.
pub fn rgba(bgra: &[u8]) -> Vec<u8> {
    bgra.as_chunks::<4>().0.iter().flat_map(|p| [p[2], p[1], p[0], p[3]]).collect()
}
/// Strong enough to be light, whatever the picture is like.
fn light(h: f32, s: f32, l: f32) -> Color {
    Color::from_hsl(h.rem_euclid(360.0), s.clamp(0.62, 0.95), l.clamp(0.48, 0.62))
}
/// Whether a picture has hardly any colour: not even its most colourful tenth is more than muted. It then counts as grey.
pub fn dull(rgba: &[u8]) -> bool {
    let (mut much, mut n) = ([0u32; 256], 0u32);
    for p in rgba.as_chunks::<4>().0.iter().step_by(3).filter(|p| p[3] > 128) {
        much[(p[0].max(p[1]).max(p[2]) - p[0].min(p[1]).min(p[2])) as usize] += 1;
        n += 1;
    }
    let mut left = n / 10;
    let tenth = (0..256).rev().find(|i| { left = left.saturating_sub(much[*i]); left == 0 }).unwrap_or(0);
    tenth < 56
}
/// Up to five colours of a picture, in the order of the rainbow, so that each passes to its neighbour without mud between
/// them. One of a single colour gets its nearest relatives. `None` for a grey one.
pub fn tones(rgba: &[u8]) -> Option<[Color; 5]> {
    let (mut w, mut sum, mut n) = ([0f32; 36], [(0f32, 0f32, 0f32); 36], 0f32);
    // Every third dot will do.
    for p in rgba.as_chunks::<4>().0.iter().step_by(3).filter(|p| p[3] > 128) {
        let (h, s, l) = rgb(u32::from_be_bytes([0, p[0], p[1], p[2]])).hsl();
        n += 1.0;
        let k = s * (1.0 - (2.0 * l - 1.0).abs()).powf(0.7);
        if k >= 0.06 {
            let i = (h / 10.0) as usize % 36;
            w[i] += k;
            // How far from the middle of its part of the rainbow, so that 359 and 1 are neighbours.
            sum[i] = (sum[i].0 + (h - i as f32 * 10.0) * k, sum[i].1 + s * k, sum[i].2 + l * k);
        }
    }
    let soft = |i: usize| w[i] + 0.6 * (w[(i + 1) % 36] + w[(i + 35) % 36]);
    let mut order: Vec<usize> = (0..36).filter(|i| w[*i] > n * 0.002).collect();
    order.sort_by(|a, b| soft(*b).total_cmp(&soft(*a)));
    let most = soft(*order.first()?);
    if most < n * 0.004 {
        return None;
    }
    let mut had: Vec<(f32, f32, f32)> = vec![];
    for i in order {
        let h = i as f32 * 10.0 + sum[i].0 / w[i];
        let apart = |o: f32| { let d = (h - o).abs(); d.min(360.0 - d) };
        if had.len() < 5 && soft(i) > most * 0.05 && had.iter().all(|o| apart(o.0) >= 26.0) {
            had.push((h, sum[i].1 / w[i], sum[i].2 / w[i]));
        }
    }
    if let [(h, s, l)] = had[..] {
        return Some([(-24.0, -0.04), (-10.0, 0.04), (0.0, 0.0), (12.0, 0.05), (26.0, -0.03)].map(|(d, k)| light(h + d, s, l + k)));
    }
    had.sort_by(|a, b| a.0.total_cmp(&b.0));
    let n = had.len() as f32;
    Some(std::array::from_fn(|i| {
        let x = i as f32 * n / 5.0;
        let c = |i: usize| { let (h, s, l) = had[i % had.len()]; light(h, s, l) };
        c(x as usize).mix(c(x as usize + 1), x.fract())
    }))
}
/// The accent that Windows has from the wallpaper, and its nearest relatives.
pub fn relatives(accent: Color) -> [Color; 5] {
    let (h, s, l) = accent.hsl();
    // A grey one stays as grey as it is.
    [(-14.0, -0.05), (-6.0, 0.04), (0.0, 0.0), (3.0, 0.10), (7.0, 0.02)].map(|(d, k)| if s < 0.1 { Color::from_hsl(h, s, 0.7 + k) } else { light(h + d, s, l + k) })
}
/// All around, evenly.
pub fn rainbow() -> [Color; 5] {
    [350.0, 45.0, 140.0, 205.0, 275.0].map(|h| Color::from_hsl(h, 0.85, 0.58))
}
/// A colour as the music wears it: pastel when it is calm, at full strength when it rages.
pub fn dress(c: Color, mood: f32) -> Color {
    let (h, s, l) = c.hsl();
    let (soft, loud) = (Color::from_hsl(h, s * 0.94, l.max(0.66)), Color::from_hsl(h, (s * 1.35).min(1.0), l.clamp(0.5, 0.56)));
    if mood < 0.5 { soft.mix(c, mood * 2.0) } else { c.mix(loud, mood * 2.0 - 1.0) }
}
/// Text on it has to have this much contrast, and signs that much. Colour that only underlines what is written next to it
/// may do with less.
const WORDS: f32 = 4.5;
const SIGNS: f32 = 3.0;
const MARKS: f32 = 2.2;
const LINES: f32 = 1.8;
fn on(under: Color, over: Color) -> Color {
    under.mix(over.alpha(1.0), over.a)
}
/// The least contrast that something has on this glass, whatever window is behind it. `layers`: what may lie in between.
fn worst(dark: bool, tint: Color, layers: &[Color], ink: Color) -> f32 {
    let behind = if dark { Color::WHITE } else { Color::BLACK };
    [Color::WHITE, Color::BLACK, behind].into_iter().map(|b| {
        let ground = layers.iter().fold(on(b, tint), |g, l| on(g, *l));
        on(ground, ink).contrast(ground)
    }).fold(f32::MAX, f32::min)
}
/// The same glass, only as much denser as it takes to read everything on it.
fn dense(dark: bool, tint: (Color, Color), all: &[(&[Color], Color, f32)]) -> (Color, Color) {
    let one = |mut c: Color| {
        while c.a < 1.0 && all.iter().any(|(layers, ink, least)| worst(dark, c, layers, *ink) < *least) {
            c.a = (c.a + 0.01).min(1.0);
        }
        c
    };
    (one(tint.0), one(tint.1))
}
fn palette(dark: bool, mut accent: Color, strength: f32) -> (Palette, (Color, Color)) {
    // The same hue and strength of colour, only as light as it has to be on dark glass. Light glass is seen to below.
    let (h, s, mut l) = accent.hsl();
    while dark && l < 1.0 && accent.contrast(rgb(0x1c1c22)) < WORDS {
        l += 0.01;
        accent = Color::from_hsl(h, s, l);
    }
    let mut p = Palette::new(dark, accent, strength);
    if s < 0.06 {
        // Grey has no hue that the glass could take on.
        let grey = |c: Color| { let l = c.hsl().2; Color { r: l, g: l, b: l, a: c.a } };
        (p.tint, p.solid) = ((grey(p.tint.0), grey(p.tint.1)), grey(p.solid));
    }
    (p.dim, p.faint) = if dark { (Color::WHITE.alpha(0.78), Color::WHITE.alpha(0.5)) } else { (Color::BLACK.alpha(0.74), Color::BLACK.alpha(0.52)) };
    let clear = dense(dark, p.tint, &[(&[p.raised], p.text, SIGNS), (&[p.track], p.text, SIGNS), (&[], p.accent, LINES)]);
    p.tint = dense(dark, p.tint, &[
        (&[], p.dim, WORDS), (&[p.card], p.dim, WORDS), (&[p.well], p.dim, WORDS), (&[p.card, p.glow], p.dim, WORDS),
        (&[p.card, p.raised], p.text, WORDS), (&[p.well, p.raised], p.text, WORDS),
        (&[p.card], p.accent, MARKS), (&[p.card], p.bad, MARKS), (&[p.card], p.warn, MARKS), (&[p.card], p.good, MARKS),
    ]);
    (p, clear)
}
// ---- Before 3.2 there was a ring with the RTX's memory on Smooth's bar. It landed among the AI limits, so it is taken off. ----
const RING: &str = "rtx-memory.json";
/// Smooth writes paths its own way when it saves, so the file is recognised by its name.
fn ours(source: &str) -> bool {
    source.trim_matches(['"', '\'']).ends_with(RING)
}
/// Smooth's settings without our file on the list of sources; `None` when it is not on it. Everything else stays letter
/// for letter.
fn without_ring(t: &str) -> Option<String> {
    let ai = t.find("[ai]")?;
    let at = ai + t[ai..].find("\nsources")? + 1;
    let open = at + t[at..].find('[')? + 1;
    let close = open + t[open..].find(']')?;
    let all: Vec<&str> = t[open..close].split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
    let left: Vec<&str> = all.iter().copied().filter(|s| !ours(s)).collect();
    (left.len() < all.len()).then(|| format!("{}{}{}", &t[..open], left.join(", "), &t[close..]))
}
pub fn edit_ring_away() -> bool {
    let p = config();
    let Some(new) = std::fs::read_to_string(&p).ok().and_then(|t| without_ring(&t)) else { return false };
    let tmp = p.with_extension("tyto");
    std::fs::write(&tmp, new).is_ok() && std::fs::rename(&tmp, &p).is_ok()
}
/// Smooth reads its settings when it starts and writes all of them when one changes. So it is asked to end the way its own
/// menu does it, the line is taken out, and it starts again. Does nothing when there is no ring.
pub fn drop_ring() {
    if std::fs::read_to_string(config()).ok().and_then(|t| without_ring(&t)).is_none() {
        return;
    }
    let running = || sys::processes().into_iter().find(|p| p.1.eq_ignore_ascii_case("smooth.exe")).and_then(|p| sys::path_of(p.0));
    let exe = running();
    if let Some(exe) = &exe {
        let _ = std::process::Command::new(exe).arg("--quit").status();
    }
    // Its second process, which puts the taskbar back, takes a moment longer.
    let gone = (0..30).any(|_| running().is_none() || { std::thread::sleep(std::time::Duration::from_millis(100)); false });
    if gone {
        if edit_ring_away() {
            let _ = std::fs::remove_file(sys::env("LOCALAPPDATA").join("Tyto").join(RING));
            crate::state::edit(|v| drop(v.as_object_mut().map(|o| o.remove("Ring"))));
        }
        if let Some(exe) = exe {
            use std::os::windows::process::CommandExt;
            let _ = std::process::Command::new(&exe).creation_flags(windows::Win32::System::Threading::NORMAL_PRIORITY_CLASS.0).spawn();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const T: &str = "[general]\nsize = \"small\"\n\n[look]\ntint = 0.4163158\naccent = \"\"\n\n[ai]\nt3 = true\nsources = []\nnumber = \"fullest\"\n\n[ai.accounts]\nclaude = \"bar\"\n";
    #[test]
    fn how_dense() {
        for (a, dark) in [(0x4f4869, true), (0x2d293c, false), (0xffb900, true), (0x0078d4, true), (0x0067c0, false)] {
            let (p, c) = palette(dark, rgb(a), 0.4163);
            println!("DENSE {a:06x} dark {dark}: accent {} glass {:.2} wheel {:.2} dim {:.1}", p.accent.hex(), p.tint.0.a, c.0.a, worst(dark, p.tint.0, &[p.card], p.dim));
        }
    }
    #[test]
    fn everything_can_be_read_with_every_accent() {
        for (i, dark) in (0..720).flat_map(|i| [(i, true), (i, false)]) {
            let a = Color::from_hsl((i % 36) as f32 * 10.0, [0.0, 0.19, 0.6, 1.0][i / 36 % 4], [0.04, 0.3, 0.5, 0.75, 0.97][i / 144]);
            for strength in [0.3, 0.42, 0.95] {
                let (p, clear) = palette(dark, a, strength);
                let least = |tint: (Color, Color), layers: &[Color], ink: Color| worst(dark, tint.0, layers, ink).min(worst(dark, tint.1, layers, ink));
                let what = format!("{} dark {dark} strength {strength}", a.hex());
                assert!(least(p.tint, &[p.card], p.dim) >= WORDS && least(p.tint, &[p.card, p.raised], p.text) >= WORDS, "words, {what}");
                assert!(least(p.tint, &[p.card], p.accent) >= MARKS && least(clear, &[p.raised], p.text) >= SIGNS, "signs, {what}");
                assert!(p.on_accent.contrast(p.accent) >= WORDS, "button, {what}: {}", p.on_accent.contrast(p.accent));
                assert!(strength > 0.9 || p.tint.0.a < 0.84 && clear.0.a < 0.76, "still glass, {what}: {} {}", p.tint.0.a, clear.0.a);
                let (was, is) = (a.hsl(), p.accent.hsl());
                assert!(was.1 < 0.1 || is.2 > 0.95 || is.2 < 0.05 || (was.0 - is.0).abs() < 4.0 || (was.0 - is.0).abs() > 356.0, "another hue, {what}: {was:?} {is:?}");
            }
        }
    }
    #[test]
    fn reads_single_values() {
        assert_eq!((value(T, "general", "size"), value(T, "look", "tint"), value(T, "look", "accent"), value(T, "ai", "size")), (Some("small"), Some("0.4163158"), Some(""), None));
    }
    #[test]
    fn a_picture_gives_its_own_colours() {
        let dots = |all: &[(u32, usize)]| -> Vec<u8> { all.iter().flat_map(|(c, n)| { let b = c.to_be_bytes(); std::iter::repeat_n([b[1], b[2], b[3], 255], n * 3).flatten() }).collect() };
        let near = |c: Color, h: f32| { let d = (c.hsl().0 - h).abs(); d.min(360.0 - d) < 32.0 };
        // Orange on almost black, as on "unspoken verdict": only its relatives.
        assert!(tones(&dots(&[(0x0c0b10, 900), (0xe07010, 60)])).unwrap().iter().all(|c| near(*c, 26.0)));
        let two = tones(&dots(&[(0x1040d0, 200), (0xd02060, 150)])).unwrap();
        assert!(two.iter().any(|c| near(*c, 225.0)) && two.iter().any(|c| near(*c, 338.0)), "{two:?}");
        assert!(tones(&dots(&[(0x808080, 300), (0x101010, 100)])).is_none(), "grey");
        for c in two.into_iter().chain(rainbow()).chain(relatives(rgb(0xe07b2a))) {
            assert!(chroma(c) > 0.3, "{c:?}");
        }
    }
    #[test]
    fn takes_only_the_ring_off_smooths_list() {
        assert_eq!(without_ring(T), None);
        assert_eq!(without_ring("[look]\n"), None);
        let with = |l: &str| T.replace("sources = []", &format!("sources = [{l}]"));
        assert_eq!(without_ring(&with(r#""C:\\x\\rtx-memory.json""#)).as_deref(), Some(T));
        // As Smooth itself saves it.
        assert_eq!(without_ring(&with("\n    'C:\\x\\rtx-memory.json',\n")).as_deref(), Some(T));
        assert_eq!(without_ring(&with(r#""https://a.b/c", "C:\\x\\rtx-memory.json""#)), Some(with(r#""https://a.b/c""#)));
        assert_eq!(without_ring(&with(r#""https://a.b/c""#)), None);
    }
}
