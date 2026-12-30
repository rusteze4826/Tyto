//! Real names and icons of programs.
use crate::sys;
use std::collections::BTreeMap;
use std::sync::Mutex;
use windows::core::*;
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const KNOWN: &[(&str, &str)] = &[
    ("searchhost", "Windows Search"),
    ("textinputhost", "Windows keyboard and emoji panel"),
    ("startmenuexperiencehost", "Start menu"),
    ("shellexperiencehost", "Windows notifications"),
    ("crossdeviceresume", "Phone resume"),
    ("phoneexperiencehost", "Phone Link"),
    ("msedgewebview2", "Edge web views"),
    ("o+connect", "O+ Connect"),
    ("razerappengine", "Razer Synapse"),
    ("adskaccessuihost", "Autodesk Access"),
    ("wallpaper64", "Wallpaper Engine"),
    ("wallpaper32", "Wallpaper Engine"),
    ("powertoys", "PowerToys"),
    ("powertoys.quickaccess", "PowerToys Quick Access"),
    ("powertoys.colorpickerui", "PowerToys Color Picker"),
    ("cloudflare warp", "Cloudflare WARP"),
];

fn known(path: &str) -> Option<String> {
    let s = sys::stem(path).to_lowercase();
    KNOWN.iter().find(|k| k.0 == s).map(|k| k.1.into())
}
/// The program's own title, or its file name.
pub fn of_path(path: &str) -> String {
    let own = || unsafe {
        let p = HSTRING::from(path);
        let n = GetFileVersionInfoSizeW(&p, None);
        let mut b = vec![0u8; n as usize];
        GetFileVersionInfoW(&p, None, n, b.as_mut_ptr() as _).ok()?;
        let (mut at, mut len) = (std::ptr::null_mut(), 0u32);
        VerQueryValueW(b.as_ptr() as _, w!(r"\VarFileInfo\Translation"), &mut at, &mut len).as_bool().then_some(())?;
        if len < 4 {
            return None;
        }
        let t = *(at as *const [u16; 2]);
        let q = HSTRING::from(format!(r"\StringFileInfo\{:04x}{:04x}\FileDescription", t[0], t[1]));
        VerQueryValueW(b.as_ptr() as _, &q, &mut at, &mut len).as_bool().then_some(())?;
        Some(sys::text(std::slice::from_raw_parts(at as *const u16, len as usize)).trim().to_string()).filter(|s| !s.is_empty() && s.chars().count() <= 48)
    };
    known(path).or_else(own).unwrap_or_else(|| sys::stem(path).into())
}
fn item(key: &str) -> Result<IShellItem> {
    let at = if key.contains('!') && !key.contains('\\') { format!(r"shell:AppsFolder\{key}") } else { key.into() };
    unsafe { SHCreateItemFromParsingName(&HSTRING::from(at), None) }
}
/// `key` is a program path or a Store app id.
pub fn of_key(key: &str) -> String {
    if key.contains('\\') {
        return of_path(key);
    }
    let shown = item(key).and_then(|i| unsafe { i.GetDisplayName(SIGDN_NORMALDISPLAY) }).map(sys::from_pwstr).ok().filter(|s| !s.is_empty());
    shown.unwrap_or_else(|| {
        let s = key.split('_').next().unwrap_or(key);
        s.split_once('.').map_or(s, |x| x.1).into()
    })
}
/// Looked up once; the panel asks again every few seconds.
pub fn of_process(key: &str, path: &str) -> String {
    static SEEN: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());
    let Ok(mut seen) = SEEN.lock() else { return of_key(key) };
    let find = || {
        let file = kept(key).with_extension("txt");
        std::fs::read_to_string(&file).unwrap_or_else(|_| {
            let n = of_key(key);
            let _ = std::fs::write(file, &n);
            n
        })
    };
    seen.entry(key.into()).or_insert_with(|| known(path).unwrap_or_else(find)).clone()
}

/// The picture inside a program file. Ten times quicker than asking the shell for it.
unsafe fn from_program(path: &str, size: i32) -> Option<HBITMAP> {
    let w = sys::wide(path);
    let mut name = [0u16; 260];
    name.get_mut(..w.len())?.copy_from_slice(&w);
    let mut i = [HICON::default()];
    let n = PrivateExtractIconsW(&name, 0, size, size, Some(&mut i), None, 0);
    if n == 0 || n == u32::MAX || i[0].is_invalid() {
        return None;
    }
    let mut info = ICONINFO::default();
    let ok = GetIconInfo(i[0], &mut info);
    let _ = DestroyIcon(i[0]);
    let _ = DeleteObject(info.hbmMask.into());
    ok.ok().map(|_| info.hbmColor).filter(|b| !b.is_invalid())
}
/// The pixels of a program's first picture at a size, premultiplied BGRA.
fn pixels(h: HBITMAP, n: i32) -> Option<Vec<u8>> {
    pixels_of(h, n, n)
}
fn pixels_of(h: HBITMAP, w: i32, n: i32) -> Option<Vec<u8>> {
    unsafe {
        let dc = CreateCompatibleDC(None);
        let mut i = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -n, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut b = vec![0u8; (w * n * 4) as usize];
        let got = GetDIBits(dc, h, 0, n as u32, Some(b.as_mut_ptr() as _), &mut i, DIB_RGB_COLORS);
        let _ = DeleteDC(dc);
        (got == n).then_some(b)
    }
}
/// How things stand, as one of the icons in this program: the owl looks on calmly in green, or sternly in red. The number
/// is the one `build.ps1` gives the icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    /// Nobody has looked yet; the program's own icon.
    New = 1,
    Good,
    /// Something needs fixing.
    Bad,
    /// The same, about the desktop and the file wheel.
    Desk,
    /// Both at once; the owl has a half of each.
    Both,
}
/// Whoever calls destroys the icon in the end.
pub fn owl(mood: Mood) -> Option<HICON> {
    unsafe {
        let own = GetModuleHandleW(None).ok()?;
        LoadImageW(Some(own.into()), PCWSTR(mood as usize as _), IMAGE_ICON, 32, 32, LR_DEFAULTCOLOR).ok().map(|h| HICON(h.0))
    }
}
/// What a file looks like in Windows: its preview, or the icon of its kind. Width, height, premultiplied BGRA.
pub fn picture(key: &str, size: i32, plain: bool) -> Option<(u32, u32, Vec<u8>)> {
    use std::os::windows::fs::MetadataExt;
    // A preview of what is only in the cloud would fetch it.
    const AWAY: u32 = 0x400000 | 0x40000 | 0x1000;
    let away = std::fs::metadata(key).is_ok_and(|m| m.file_attributes() & AWAY != 0);
    let at = if key.contains('\\') && key.as_bytes().get(1) == Some(&b':') || key.starts_with("::") { key.into() } else { format!(r"shell:AppsFolder\{key}") };
    unsafe {
        let i: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(at), None).ok()?;
        let h = i.GetImage(SIZE { cx: size, cy: size }, if away || plain { SIIGBF_ICONONLY } else { SIIGBF_RESIZETOFIT }).ok()?;
        let mut o = BITMAP::default();
        let ok = GetObjectW(h.into(), size_of::<BITMAP>() as i32, Some(&mut o as *mut _ as _)) != 0;
        let b = if ok { pixels_of(h, o.bmWidth, o.bmHeight) } else { None };
        let _ = DeleteObject(h.into());
        let mut b = b?;
        if b.as_chunks::<4>().0.iter().all(|p| p[3] == 0) {
            b.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p[3] = 255);
        }
        Some((o.bmWidth as u32, o.bmHeight as u32, b))
    }
}
/// Sharp at every scale of the screen the panel is drawn at.
pub const ICON: u32 = 48;
/// Where what was found out about a program is kept until the program changes. Store apps take 10 ms each to ask about.
fn kept(key: &str) -> std::path::PathBuf {
    let when = std::fs::metadata(key).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    let id = format!("{}|{when}", key.to_lowercase()).bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
    let dir = sys::env("LOCALAPPDATA").join(r"Tyto\icons");
    let _ = std::fs::create_dir_all(&dir);
    dir.join(format!("{id:016x}"))
}
/// Premultiplied BGRA.
pub fn icon(key: &str) -> Option<Vec<u8>> {
    let file = kept(key);
    if let Some(b) = std::fs::read(&file).ok().filter(|b| b.len() == (ICON * ICON * 4) as usize) {
        return Some(b);
    }
    let b = make_icon(key)?;
    let _ = std::fs::write(file, &b);
    Some(b)
}
fn make_icon(key: &str) -> Option<Vec<u8>> {
    const N: i32 = ICON as i32;
    if key.is_empty() {
        return None;
    }
    unsafe {
        let own = from_program(key, N);
        let plain = own.is_some();
        let h = own.or_else(|| item(key).ok()?.cast::<IShellItemImageFactory>().ok()?.GetImage(SIZE { cx: N, cy: N }, SIIGBF_ICONONLY).ok())?;
        let b = pixels(h, N);
        let _ = DeleteObject(h.into());
        let mut b = b?;

        // An old icon without transparency has no alpha at all.
        if b.as_chunks::<4>().0.iter().all(|p| p[3] == 0) {
            b.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p[3] = 255);
        }
        // Windows' icons have plain colours; painting wants them multiplied by their opacity.
        if plain {
            for p in b.as_chunks_mut::<4>().0 {
                (0..3).for_each(|i| p[i] = (p[i] as u16 * p[3] as u16 / 255) as u8);
            }
        }
        Some(b)
    }
}
