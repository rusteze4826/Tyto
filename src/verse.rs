//! Draws the words of a song into the scene of the whole screen, a few at a time and as large as they go, like a film to the music:
//! `words.rs` knows what is sung when and in which manner, the program at the end of `light.hlsl` does the rest.
use crate::light::Said;
use crate::words::{Hand, Line};
use smooth_compose::Gfx;
use windows::core::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::{IDXGIDevice, IDXGISurface};
use windows_numerics::Vector2;

/// How large the sheet is, and what stays empty around it, where words may move.
const WIDE: (u32, u32) = (1152, 512);
const RIM: (f32, f32) = (46.0, 34.0);
/// So many words fit on it, as the program has it.
pub const MOST: usize = 8;
/// Half as high as the sheet hangs in the room; 1 is half the height of the screen.
const HALF: f32 = 0.67;

/// One sheet, with where each word is on it: its middle and half its size, as parts of the whole.
struct Sheet {
    of: ID3D11ShaderResourceView,
    on: ID3D11Texture2D,
    /// Which words, in which manner.
    is: Option<(usize, Hand)>,
    boxes: [[f32; 4]; MOST],
    from: [f32; MOST],
    many: usize,
    /// What was shown of it last.
    rows: [[f32; 4]; 3],
    tilt: [f32; 2],
}
pub struct Verse {
    dev: ID3D11Device,
    write: IDWriteFactory,
    ctx: ID2D1DeviceContext,
    gpu: ID3D11DeviceContext,
    /// Painted here first, since what is looked up has smaller copies of itself as well.
    first: ID3D11Texture2D,
    to: ID2D1Bitmap1,
    /// The one that is there, and the one that goes.
    sheets: [Sheet; 2],
}
/// `k` times as fine as usual.
fn texture(dev: &ID3D11Device, mips: bool, k: u32) -> Result<ID3D11Texture2D> {
    let d = D3D11_TEXTURE2D_DESC {
        Width: WIDE.0 * k, Height: WIDE.1 * k, MipLevels: if mips { 6 } else { 1 }, ArraySize: 1, Format: DXGI_FORMAT_A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_DEFAULT,
        BindFlags: (D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE).0 as u32, MiscFlags: if mips { D3D11_RESOURCE_MISC_GENERATE_MIPS.0 as u32 } else { 0 }, ..Default::default()
    };
    let mut t = None;
    unsafe { dev.CreateTexture2D(&d, None, Some(&mut t))? };
    t.ok_or_else(Error::empty)
}
/// A number from 0 to 1 that belongs to a line.
fn odd(line: usize, n: u32) -> f32 {
    let mut x = (line as u32).wrapping_mul(2654435761).wrapping_add(n.wrapping_mul(1013904223)) ^ 0x5bd1e995;
    x = (x ^ x >> 15).wrapping_mul(2246822519);
    x = (x ^ x >> 13).wrapping_mul(3266489917);
    ((x ^ x >> 16) >> 8) as f32 / (1 << 24) as f32
}
impl Verse {
    /// For the pictures of the chip that paints everywhere.
    pub fn new(gfx: &Gfx) -> Result<Verse> {
        Verse::on(&gfx.d3d(), &gfx.d2d(), 1)
    }
    /// For a card that is made ready on another thread, with sheets for large pictures. Something is written with it at once, since the
    /// first time takes longest.
    pub fn apart(dev: &ID3D11Device) -> Result<Verse> {
        let mut v = unsafe { Verse::on(dev, &D2D1CreateFactory::<ID2D1Factory1>(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?.CreateDevice(&dev.cast::<IDXGIDevice>()?)?, 2)? };
        v.lay(0, &Line { at: 0.0, long: 1.0, words: vec![(0.0, "Tyto".into()), (0.5, "alba".into())] }, Hand::Glow)?;
        v.forget();
        Ok(v)
    }
    pub fn is_on(&self, dev: &ID3D11Device) -> bool {
        self.dev == *dev
    }
    fn on(dev: &ID3D11Device, d2d: &ID2D1Device, k: u32) -> Result<Verse> {
        unsafe {
            let (first, dpi) = (texture(dev, false, k)?, 96.0 * k as f32);
            let ctx = d2d.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            ctx.SetDpi(dpi, dpi);
            let how = D2D1_BITMAP_PROPERTIES1 { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: dpi, dpiY: dpi, bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW, ..Default::default() };
            let to = ctx.CreateBitmapFromDxgiSurface(&first.cast::<IDXGISurface>()?, Some(&how))?;
            ctx.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let sheet = || -> Result<Sheet> {
                let (on, mut of) = (texture(dev, true, k)?, None);
                dev.CreateShaderResourceView(&on, None, Some(&mut of))?;
                Ok(Sheet { of: of.ok_or_else(Error::empty)?, on, is: None, boxes: [[0.0; 4]; MOST], from: [0.0; MOST], many: 0, rows: [[0.0; 4]; 3], tilt: [0.0; 2] })
            };
            Ok(Verse { dev: dev.clone(), write: DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?, gpu: dev.GetImmediateContext()?, ctx, first, to, sheets: [sheet()?, sheet()?] })
        }
    }
    /// Sets the words, as large as they fit. One of several is larger still, so that no two lines look alike.
    fn lay(&mut self, i: usize, line: &Line, hand: Hand) -> Result<()> {
        let (face, weight, slant) = hand.face(odd(i, 1));
        let words = &line.words[..line.words.len().min(MOST)];
        let shout = (hand != Hand::Glow && hand != Hand::Dust && hand != Hand::Melt) && odd(i, 2) < 0.6;
        let (mut text, mut at) = (vec![], vec![]);
        for (n, w) in words.iter().enumerate() {
            if n > 0 {
                text.push(b' ' as u16);
            }
            let from = text.len() as u32;
            let w = if shout { w.1.to_uppercase() } else { w.1.clone() };
            text.extend(w.encode_utf16());
            at.push(DWRITE_TEXT_RANGE { startPosition: from, length: text.len() as u32 - from });
        }
        // The longest of the last ones is what it is about.
        let main = (0..words.len()).max_by_key(|n| (words[*n].1.chars().filter(|c| c.is_alphanumeric()).count() >= 4, words[*n].1.chars().count(), *n)).filter(|_| words.len() > 1 && odd(i, 3) < 0.7);
        let room = (WIDE.0 as f32 - 2.0 * RIM.0, WIDE.1 as f32 - 2.0 * RIM.1);
        let sheet = &mut self.sheets[0];
        unsafe {
            let f = self.write.CreateTextFormat(&HSTRING::from(face), None, DWRITE_FONT_WEIGHT(weight), if slant { DWRITE_FONT_STYLE_ITALIC } else { DWRITE_FONT_STYLE_NORMAL }, DWRITE_FONT_STRETCH_NORMAL, 100.0, w!(""))?;
            f.SetTextAlignment(match odd(i, 4) { x if x < 0.56 => DWRITE_TEXT_ALIGNMENT_CENTER, x if x < 0.8 => DWRITE_TEXT_ALIGNMENT_LEADING, _ => DWRITE_TEXT_ALIGNMENT_TRAILING })?;
            f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
            let l = self.write.CreateTextLayout(&text, &f, room.0, room.1)?;
            let whole = DWRITE_TEXT_RANGE { startPosition: 0, length: text.len() as u32 };
            let (mut size, mut m) = (232.0f32, DWRITE_TEXT_METRICS::default());
            loop {
                l.SetFontSize(size, whole)?;
                if let Some(n) = main {
                    l.SetFontSize(size * 1.5, at[n])?;
                }
                l.GetMetrics(&mut m)?;
                // No word may be broken in two.
                if m.height <= room.1 && m.width <= room.0 && l.DetermineMinWidth()? <= room.0 || size < 26.0 {
                    break;
                }
                size *= 0.93;
            }
            for (n, r) in at.iter().enumerate() {
                let (mut hits, mut many) = ([DWRITE_HIT_TEST_METRICS::default(); 8], 0);
                let _ = l.HitTestTextRange(r.startPosition, r.length, RIM.0, RIM.1, Some(&mut hits), &mut many);
                let h = &hits[..(many as usize).clamp(1, 8)];
                let (x0, y0) = h.iter().fold((f32::MAX, f32::MAX), |a, h| (a.0.min(h.left), a.1.min(h.top)));
                let (x1, y1) = h.iter().fold((0f32, 0f32), |a, h| (a.0.max(h.left + h.width), a.1.max(h.top + h.height)));
                let (w, h) = (WIDE.0 as f32, WIDE.1 as f32);
                sheet.boxes[n] = [(x0 + x1) / 2.0 / w, (y0 + y1) / 2.0 / h, (x1 - x0) / 2.0 / w, (y1 - y0) / 2.0 / h];
                sheet.from[n] = words[n].0;
            }
            sheet.many = words.len();
            self.ctx.SetTarget(&self.to);
            let ink = self.ctx.CreateSolidColorBrush(&D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: 1.0 }, None)?;
            self.ctx.BeginDraw();
            self.ctx.Clear(Some(&D2D1_COLOR_F::default()));
            self.ctx.DrawTextLayout(Vector2 { X: RIM.0, Y: RIM.1 }, &l, &ink, D2D1_DRAW_TEXT_OPTIONS_NONE);
            let done = self.ctx.EndDraw(None, None);
            self.ctx.SetTarget(None);
            done?;
            self.gpu.CopySubresourceRegion(&sheet.on, 0, 0, 0, 0, &self.first, 0, None);
            self.gpu.GenerateMips(&sheet.of);
        }
        sheet.is = Some((i, hand));
        Ok(())
    }
    /// Other words come: what is on the sheets belongs to the last ones.
    pub fn forget(&mut self) {
        self.sheets.iter_mut().for_each(|s| s.is = None);
    }
    /// What there is to see of the words right now, `t` seconds into the song and with `power` in the music, for the look that is there.
    pub fn show(&mut self, lines: &[Line], t: f32, hand: impl Fn(usize) -> Hand, power: f32, there: f32) -> Result<Vec<Said>> {
        let now = crate::words::now(lines, t);
        let mut all = vec![];
        // What was there before is on its way out while the next one comes.
        if let Some((i, since, k)) = now {
            let is = (i, self.sheets.iter().filter_map(|s| s.is).find(|x| x.0 == i).map_or_else(|| hand(i), |x| x.1));
            if self.sheets[0].is != Some(is) {
                self.sheets.swap(0, 1);
                // Mostly it has been set already.
                if self.sheets[0].is != Some(is) {
                    self.lay(i, &lines[i], is.1)?;
                }
            } else if since > 0.25 && lines.len() > i + 1 && self.sheets[1].is.is_none_or(|x| x.0 != i + 1) {
                // The next one is set while nothing else goes on, so that it is there on the beat.
                let next = (i + 1, hand(i + 1));
                self.sheets.swap(0, 1);
                let done = self.lay(next.0, &lines[next.0], next.1);
                self.sheets.swap(0, 1);
                done?;
            }
            let (l, o) = (&lines[i], |n| 2.0 * odd(i, n) - 1.0);
            let left = (l.long + crate::words::STAYS).min(lines.get(i + 1).map_or(f32::MAX, |n| n.at - l.at)) - since;
            let s = &mut self.sheets[0];
            // It swings a little, always towards the middle again, and hangs somewhere else each time.
            let lean = match is.1 { Hand::Cards => 0.10, Hand::Slip | Hand::Dots | Hand::Dust => 0.0, _ => 0.05 } * o(5);
            let far = if is.1 == Hand::Blocks { (0.34, 0.26) } else { (0.20, 0.12) };
            s.tilt = [far.0 * (o(6) * 0.75 + 0.25 * (since * 0.7 + o(6)).sin()), far.1 * (o(7) * 0.6 + 0.4 * (since * 0.9).cos())];
            s.rows = [
                [since, k, is.1 as u32 as f32, odd(i, 8) * 60.0],
                [0.05 * o(9), 0.07 * o(10), HALF * WIDE.0 as f32 / WIDE.1 as f32, HALF],
                [lean, (1.0 - left / 0.30).clamp(0.0, 1.0), 0.35 + 0.75 * power, s.many as f32],
            ];
            all.push(s.said(there));
        }
        Ok(all)
    }
}
impl Sheet {
    fn said(&self, there: f32) -> Said {
        let mut rows = self.rows;
        rows[0][1] *= there;
        let b = |i: usize| self.boxes[i];
        Said { of: self.of.clone(), rows, bars: std::array::from_fn(b), rings: [b(6), b(7), [self.from[0], self.from[1], self.from[2], self.from[3]], [self.from[4], self.from[5], self.from[6], self.from[7]]], tilt: self.tilt }
    }
}
