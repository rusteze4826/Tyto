//! Only in builds for checking: does recording disturb a game, and does the big switch go there and back.
use crate::telemetry::Recorder;
use crate::{gpu, sys};
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;

/// Draws on the RTX as fast as it can, by turns with and without a recording, and compares the frame times.
pub fn frames(turn: u64) -> Result<()> {
    unsafe {
        let f: IDXGIFactory1 = CreateDXGIFactory1()?;
        let a = (0..).map_while(|i| f.EnumAdapters1(i).ok()).find(|a| a.GetDesc1().is_ok_and(|d| d.VendorId == 0x10de)).ok_or_else(Error::empty)?;
        let (mut dev, mut ctx) = (None, None);
        D3D11CreateDevice(&a.cast::<IDXGIAdapter>()?, D3D_DRIVER_TYPE_UNKNOWN, HMODULE::default(), Default::default(), None, D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut ctx))?;
        let (dev, ctx) = (dev.unwrap(), ctx.unwrap());
        let d = D3D11_TEXTURE2D_DESC { Width: 3840, Height: 2160, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_R16G16B16A16_FLOAT, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_DEFAULT, BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32, ..Default::default() };
        let (mut x, mut y, mut q) = (None, None, None);
        dev.CreateTexture2D(&d, None, Some(&mut x))?;
        dev.CreateTexture2D(&d, None, Some(&mut y))?;
        dev.CreateQuery(&D3D11_QUERY_DESC { Query: D3D11_QUERY_EVENT, MiscFlags: 0 }, Some(&mut q))?;
        let (x, y, q) = (x.unwrap(), y.unwrap(), q.unwrap());
        let mut all = [vec![], vec![]];
        let mut cost = String::new();
        // Off, on, on, off: slow changes such as heat fall on both alike.
        for (n, on) in [false, false, true, true, false].into_iter().enumerate() {
            let rec = on.then(|| Recorder::start("Test"));
            let end = Instant::now() + Duration::from_secs(turn);
            let warm = Instant::now() + Duration::from_millis(1500);
            while Instant::now() < end {
                let t = Instant::now();
                for _ in 0..6 {
                    ctx.CopyResource(&y, &x);
                    ctx.CopyResource(&x, &y);
                }
                // Some work for the processor, as a game has.
                let mut h = 1u64;
                for i in 0..400_000u64 {
                    h = std::hint::black_box(h.wrapping_mul(31).wrapping_add(i));
                }
                ctx.End(&q);
                let mut done = 0u32;
                while ctx.GetData(&q, Some(&mut done as *mut _ as _), 4, 0).is_err() || done == 0 {
                    std::hint::spin_loop();
                }
                // The first round only warms the card up.
                if t > warm && n > 0 {
                    all[on as usize].push(t.elapsed().as_secs_f64() * 1000.0);
                }
            }
            if let Some(s) = rec.and_then(Recorder::finish) {
                cost += &format!("reading took {} microseconds a second on average, {} MHz\n", s.cost_us, s.gpu_mhz);
            }
        }
        let mut out = String::new();
        for (name, v) in ["without", "with"].iter().zip(&mut all) {
            v.sort_by(f64::total_cmp);
            let at = |p: f64| v[((v.len() - 1) as f64 * p) as usize];
            out += &format!("{name}: {} frames, average {:.3} ms, median {:.3}, 99% {:.3}, 99.9% {:.3}, slowest {:.3}\n", v.len(), v.iter().sum::<f64>() / v.len() as f64, at(0.5), at(0.99), at(0.999), at(1.0));
        }
        let _ = std::fs::write(sys::home().join("frames.txt"), out + &cost);
        Ok(())
    }
}
pub fn switch(on: bool) {
    let t = Instant::now();
    let ok = if on { gpu::free(true) } else { gpu::undo() };
    let _ = std::fs::write(sys::home().join("switch.txt"), format!("on {on}: {ok}, {:?}, driver {:?}\n", t.elapsed(), gpu::driver_now()));
}/// Changes one Windows option and puts it back, and the same for the line in Smooth's settings.
pub fn undo(id: &str) {
    use crate::{look, state, tweaks};
    let mut out = String::new();
    if let Some(t) = tweaks::find(id) {
        out += &format!("{id}: {:?}", t.now(&state::read()));
        out += &format!(", apply {} -> {:?}", t.apply(), t.now(&state::read()));
        out += &format!(", undo {} -> {:?}\n", t.undo(&state::read()), t.now(&state::read()));
    }
    out += &format!("ring taken off: {}, again: {}\n", look::edit_ring_away(), look::edit_ring_away());
    let _ = std::fs::write(sys::home().join("undo.txt"), out);
}
/// Closes one program and opens it again.
pub fn restart(pid: u32) {
    let t = Instant::now();
    let ok = crate::restart::one(pid);
    let _ = std::fs::write(sys::home().join("restart.txt"), format!("{ok} after {:?}\n", t.elapsed()));
}
/// The five icons beside each other as raw pixels, drawn by Windows itself, the way a taskbar does it.
pub fn icons() {
    use crate::names::{owl, Mood};
    use windows::Win32::Graphics::Gdi::*;
    use windows::Win32::UI::WindowsAndMessaging::*;
    unsafe {
        let dc = CreateCompatibleDC(None);
        let i = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: 40, biWidth: 160, biHeight: -32, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut bits = std::ptr::null_mut();
        if let Ok(b) = CreateDIBSection(Some(dc), &i, DIB_RGB_COLORS, &mut bits, None, 0) {
            let select: unsafe extern "system" fn(HDC, HGDIOBJ) -> HGDIOBJ = std::mem::transmute(sys::export(w!("gdi32.dll"), s!("SelectObject")).unwrap());
            select(dc, b.into());
            for (n, m) in [Mood::New, Mood::Good, Mood::Bad, Mood::Desk, Mood::Both].into_iter().enumerate() {
                if let Some(h) = owl(m) {
                    let _ = DrawIconEx(dc, n as i32 * 32, 0, h, 32, 32, 0, None, DI_NORMAL);
                }
            }
            let _ = std::fs::write(sys::home().join("icons.raw"), std::slice::from_raw_parts(bits as *const u8, 160 * 32 * 4));
        }
    }
}
