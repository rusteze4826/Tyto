//! Surprises. One for an artist, whatever name he goes by: his songs get drawings of their own, in the manner of his covers and
//! videos. Flat colours, thick ink, and lines that are drawn anew all the time, as in an old cartoon. And one for an album about
//! a race car and a laboratory: machines, fuel and speed. `light.hlsl` draws them,
//! and which one it is `dj.rs` decides by the sound alone. On the desktop they wear the accent of Windows, on the whole screen
//! the colours of the cover or all in turn, as everything else does.
use crate::dj::{ALBUM, HAZY, HIS};
use smooth_shapes::color::{rgb, Color};

/// His own name, the ones he goes by, and his groups. One of them has to stand there as a whole, alone or among others.
const NAMES: [&str; 7] = ["lil darkie", "joshua hamilton", "joshua jagan hamilton", "brahman", "godhandusa", "spider gang", "gunk rock"];
/// One of his bands, whose name is not for printing.
fn band(name: &str) -> bool {
    name.len() == 11 && name.starts_with("the f") && name.ends_with("ggets")
}
/// Whether a song is one of his. Videos often have the name in the title and somebody else as the artist.
pub fn his(title: &str, artists: &[&str]) -> bool {
    let plain = |s: &str| s.to_lowercase().replace(" - topic", "").replace(" feat. ", ",").replace(" ft. ", ",").replace(" x ", ",");
    let named = |s: &str| plain(s).split([',', '&', ';', '/', '+', '|']).any(|p| NAMES.contains(&p.trim()) || band(p.trim()));
    artists.iter().any(|a| named(a)) || plain(title).contains(NAMES[0])
}

/// The set of `dj.rs` that a song gets.
pub fn set(title: &str, artists: &[&str], album: &str) -> usize {
    let don = artists.iter().any(|a| a.to_lowercase().contains("don toliver")) || title.to_lowercase().contains("don toliver");
    let nitrous = [album, title].iter().any(|t| t.to_lowercase().contains("nitrous"));
    if his(title, artists) { 1 } else if don && nitrous { 2 } else { 0 }
}

/// The ground, the main colour, the second, the paler one and the spark of each drawing. They are worn only where all colours
/// are wanted; otherwise there is nothing but the accent and the cover.
const COLOURS: [[u32; 5]; ALBUM - HIS] = [
    [0x2a2140, 0xffc4dc, 0x9fd9b4, 0xfffaf0, 0xdcc9ff], // clocks
    [0x0b1a30, 0xff4d5e, 0x35e0a1, 0xfff3d6, 0xb26bff], // woods
    [0x160a33, 0x7a35f0, 0xff4fb8, 0xfff6ea, 0x4fc0ff], // space
    [0x2f4259, 0xc8553d, 0x8fb0c4, 0xf2f6f7, 0xf2b56b], // peaks
    [0x230507, 0xe0161f, 0x5e0a10, 0xf7efe0, 0xffd23f], // web
    [0x0b0b10, 0xe5162b, 0x2a50c8, 0xfbf4e6, 0xffd91a], // eyes
    [0x12161c, 0xe8402f, 0x2fa8a0, 0xf3ead2, 0xf2c12e], // tube
    [0x7a1206, 0xf2471b, 0xff8a1f, 0xfff1cf, 0xffd21f], // rays
    [0x2a0203, 0xe3170a, 0xff6a00, 0xfff3b0, 0xffc400], // fire
    [0xdcd5b4, 0xd8141c, 0x3a3836, 0xfffdf4, 0xf0912d], // slash
    [0x2a0004, 0xe8112d, 0x7d0014, 0xfff8ea, 0xffe500], // jaws
    [0x0a0a0c, 0xee1c25, 0x1f5fd0, 0xfffdf6, 0xffd400], // ruff
    [0x8e0b12, 0xee1c25, 0x1f5fd0, 0xfffdf6, 0xffd400], // clown
    [0x3f8fe0, 0xe8574a, 0x9cd3ff, 0xffffff, 0xffd95e], // clouds
    [0x0c1f18, 0x8a4b2a, 0x2f7a4a, 0xe9efc9, 0xd9e021], // swamp
    [0xdcd5b4, 0xd8141c, 0x7d0014, 0xfffdf4, 0xf2c12e], // vinyl
    [0x1a1030, 0xd63a8c, 0x5a3aa8, 0xfff6e0, 0xffb648], // crowd
    [0x3a1c78, 0xe5162b, 0x2a50c8, 0xfffdf6, 0xffd400], // hands
    [0x0a0a0c, 0xe8112d, 0x2a62e0, 0xfff8ea, 0xffe500], // scrawl
    [0x5fa4dc, 0x86c232, 0x2f6cb0, 0xf2f7ff, 0xf497b6], // billboard
    [0x16301a, 0xf5921c, 0x4f8f2a, 0xfff6d8, 0xffd430], // garden
    [0x1a1236, 0x8b4dff, 0x4a2a9c, 0xf6f3ff, 0xff5a3c], // racer
    [0x150c30, 0x8b4dff, 0x5a35c8, 0xf6f3ff, 0xc9a6ff], // purge
    [0x130d2c, 0x7a3cf0, 0x45259c, 0xf4efff, 0xd08bff], // flask
    [0x0f0b22, 0x8b4dff, 0x3d2590, 0xf6f3ff, 0xff9d5c], // lamps
    [0x130c2a, 0x8b4dff, 0x4a2a9c, 0xf6f3ff, 0xff4a3c], // road
    [0x110c24, 0x9a5cff, 0x3f2a86, 0xf6f3ff, 0xff4a3c], // dial
    [0x120d22, 0x8b4dff, 0x4a3a7a, 0xeeeaf8, 0xffb14a], // pistons
    [0x0e0820, 0x6f35ff, 0x3a2ad0, 0xf6f3ff, 0xff6aa8], // exhaust
    [0x110c24, 0x8b4dff, 0x4a2a9c, 0xf6f3ff, 0xff5a3c], // shift
    [0x120d22, 0x8b4dff, 0x4a3a7a, 0xf1edfb, 0xff8a3c], // turbo
    [0x140e28, 0x9a5cff, 0x4a2a9c, 0xf6f3ff, 0xff4a3c], // circuit
    [0x0f0b22, 0x7a3cf0, 0x3d2590, 0xf4efff, 0xff9d5c], // wipers
    [0x130c2a, 0x8b4dff, 0x4a2a9c, 0xf6f3ff, 0xff5a8a], // drift
    [0x130d2c, 0x8b4dff, 0x45259c, 0xf6f3ff, 0xd08bff], // aero
];
/// One colour in five parts, for the desktop, and for the whole screen when it goes through the rainbow.
pub fn parts(c: Color) -> [Color; 5] {
    let (h, s, l) = c.hsl();
    // A wallpaper without colour stays without.
    let s = if s < 0.1 { s } else { s.max(0.6) };
    let l = l.clamp(0.46, 0.62);
    [Color::from_hsl(h, s * 0.8, 0.14), Color::from_hsl(h, s, l), Color::from_hsl(h - 8.0, s * 0.9, l * 0.56), Color::from_hsl(h + 4.0, s, 0.92), Color::from_hsl(h + 6.0, s, (l + 0.16).min(0.76))]
}
/// The colours of a cover, each in its part: `main` is the one that stands out, `all` what else there is.
pub fn cover(main: Color, all: &[Color; 5]) -> [Color; 5] {
    let mut p = parts(main);
    let h = main.hsl().0;
    let far = |a: f32, b: f32| ((a - b + 540.0).rem_euclid(360.0) - 180.0).abs();
    // The second is what differs most from the main one, and the spark what differs most from both.
    let most = |from: &[f32]| all.iter().map(|c| (c.hsl().0, from.iter().map(|f| far(c.hsl().0, *f)).fold(360.0, f32::min))).fold((0.0, 0.0), |a, b| if b.1 > a.1 { b } else { a });
    let (second, d) = most(&[h]);
    if d > 24.0 {
        p[2] = Color::from_hsl(second, 0.7, 0.42);
        let (spark, d) = most(&[h, second]);
        p[4] = if d > 24.0 { Color::from_hsl(spark, 0.9, 0.62) } else { Color::from_hsl(second, 0.85, 0.7) };
    }
    p
}
/// What the drawings go by, besides which one it is.
pub struct Dress {
    pub accent: Color,
    /// How far it fills the screen.
    pub full: f32,
    /// The colours of the cover, and how far there are any.
    pub cover: ([Color; 5], f32),
    /// Where it is on its way through all colours, and how far those are wanted instead.
    pub around: (Color, f32),
}
impl Dress {
    pub fn tones(&self, look: usize) -> [Color; 5] {
        let (desk, mut all) = (parts(self.accent), parts(self.around.0));
        if (ALBUM..HAZY).contains(&look) {
            // Here one colour in turn would be far too sober: they all come at once and go round.
            let h = self.around.0.hsl().0;
            all = [(230.0, 0.7, 0.15), (0.0, 0.95, 0.56), (240.0, 0.8, 0.40), (60.0, 0.95, 0.84), (130.0, 0.95, 0.60)].map(|(by, s, l)| Color::from_hsl(h + by, s, l));
        }
        if let Some(own) = COLOURS.get(look - HIS) {
            // Only here may a drawing wear what it has of its own, and that goes round with the rest.
            let by = self.around.0.hsl().0 - rgb(own[1]).hsl().0;
            all = own.map(|c| {
                let (h, s, l) = rgb(c).hsl();
                Color::from_hsl(h + by, s, l)
            });
        }
        // Otherwise it is the cover, whatever it is that is drawn, and what Windows has when the cover has no colours.
        std::array::from_fn(|i| desk[i].mix(desk[i].mix(self.cover.0[i], self.cover.1).mix(all[i], self.around.1), self.full))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn dress(full: f32, cover: f32, round: f32) -> Dress {
        Dress { accent: rgb(0xe07b2a), full, cover: (super::cover(rgb(0x2a70d0), &[rgb(0x2a70d0), rgb(0x2a70d0), rgb(0xd04040), rgb(0x40c080), rgb(0x2a70d0)]), cover), around: (rgb(0x30d060), round) }
    }
    /// All drawings, on the desktop only in the accent, on the whole screen in the colours that were chosen.
    #[test]
    fn he_keeps_to_the_colours_of_the_house() {
        let near = |c: Color, h: f32| c.hsl().1 < 0.12 || ((c.hsl().0 - h + 540.0).rem_euclid(360.0) - 180.0).abs() < 14.0;
        for look in HIS..ALBUM {
            assert!(dress(0.0, 1.0, 1.0).tones(look).iter().all(|c| near(*c, rgb(0xe07b2a).hsl().0)), "{look}: only the accent on the desktop");
            assert!(near(dress(1.0, 1.0, 1.0).tones(look)[1], rgb(0x30d060).hsl().0), "{look}: all in turn");
            let album = dress(1.0, 1.0, 0.0).tones(look);
            assert!(near(album[1], rgb(0x2a70d0).hsl().0) && [album[2], album[4]].iter().all(|c| near(*c, 0.0) || near(*c, 150.0)), "{look}: {album:?}");
        }
    }
    /// Those for everybody too: on the desktop only the accent, and with a cover its colours, whatever song it is.
    #[test]
    fn so_do_the_ones_for_everybody() {
        let near = |c: Color, h: f32| c.hsl().1 < 0.12 || ((c.hsl().0 - h + 540.0).rem_euclid(360.0) - 180.0).abs() < 14.0;
        for look in HIS..crate::dj::LOOKS.len() {
            assert!(dress(0.0, 1.0, 1.0).tones(look).iter().all(|c| near(*c, rgb(0xe07b2a).hsl().0)), "{look}: only the accent on the desktop");
            // The cover of this check is blue, red and green. Nothing else may be there, and without a cover only the accent.
            assert!(dress(1.0, 1.0, 0.0).tones(look).iter().all(|c| [214.0, 0.0, 150.0].iter().any(|h| near(*c, *h))), "{look}: the cover");
            assert!(dress(1.0, 0.0, 0.0).tones(look).iter().all(|c| near(*c, rgb(0xe07b2a).hsl().0)), "{look}: a grey cover");
            let all = dress(1.0, 1.0, 1.0).tones(look);
            let hues = all.iter().filter(|c| !near(**c, all[1].hsl().0)).count();
            assert!(near(all[1], rgb(0x30d060).hsl().0) && (look < ALBUM || (hues >= 3) == (look < HAZY)), "{look}: all in turn, and the wild ones all at once: {hues}");
        }
    }
    #[test]
    fn what_is_drawn_can_be_told_from_its_ground() {
        for hue in 0..36 {
            let p = parts(Color::from_hsl(hue as f32 * 10.0, 0.8, 0.5));
            let l = |c: Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
            assert!(l(p[3]) - l(p[1]) > 0.1 && l(p[1]) - l(p[0]) > 0.04, "{hue}: {p:?}");
        }
    }
    #[test]
    fn he_is_known_by_all_his_names() {
        for a in ["Lil Darkie", "LIL DARKIE - Topic", "Brahman", "Joshua Hamilton", "BRUHMANEGOD, Lil Darkie", "GODHANDUSA", "SPIDER GANG", "Someone feat. Lil Darkie"] {
            assert!(his("x", &[a]), "{a}");
        }
        assert!(his("lil darkie - a song (official video)", &["Somebody's channel"]));
        assert_eq!([set("x", &["Lil Darkie"], "y"), set("Tiramisu", &["Don Toliver"], "NITROUS (Deluxe)"), set("Body", &["Don Toliver"], "OCTANE"), set("Nitrous", &["Joji"], "NITROUS"), set("Don Toliver - Nitrous (visualizer)", &["Some channel"], "")], [1, 2, 0, 0, 2]);
        assert!(!his("Darkness", &["Johannes Brahms", "Spiders", "Hamilton", "Joshua", ""]) && !his("Brahman", &["Another"]));
    }
}
