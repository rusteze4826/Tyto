//! What kind of laptop this is: its maker, its chips and how they are wired, its memory and its screens.
//!
//! Nothing else in here knows a brand by heart. Whoever needs a word for a chip, or the name of the program in which the
//! maker keeps the graphics switch, asks this. Everything is read from Windows, nothing is changed, and the graphics card is
//! not woken up for it.
use crate::sys;
use std::sync::OnceLock;
use windows::core::*;
use windows::Win32::Foundation::LUID;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Power::*;
use windows::Win32::System::Registry::HKEY_LOCAL_MACHINE;
use windows::Win32::System::SystemInformation::*;

pub const NVIDIA: u32 = 0x10de;
const AMD: u32 = 0x1002;
const INTEL: u32 = 0x8086;

/// One graphics chip.
#[derive(Clone, Debug, PartialEq)]
pub struct Chip {
    pub vendor: u32,
    pub id: u32,
    pub name: String,
    /// Memory of its own, in MB.
    pub mb: f64,
    /// A screen hangs on it.
    pub screen: bool,
    pub luid: LUID,
}
/// The program of a maker in which the graphics switch is, and what its settings are called there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Maker {
    pub name: &'static str,
    pub app: &'static str,
    /// Both chips work, and programs can choose.
    both: &'static str,
    /// The graphics card is switched off, if there is such a setting.
    off: &'static str,
}
const MAKERS: &[(&str, Maker)] = &[
    ("asus", Maker { name: "ASUS", app: "Armoury Crate", both: "Standard or Optimized", off: "Eco" }),
    ("lenovo", Maker { name: "Lenovo", app: "Lenovo Vantage or Legion Space", both: "Hybrid", off: "Hybrid-iGPU" }),
    ("hp", Maker { name: "HP", app: "OMEN Gaming Hub", both: "Hybrid", off: "" }),
    ("hewlett", Maker { name: "HP", app: "OMEN Gaming Hub", both: "Hybrid", off: "" }),
    ("alienware", Maker { name: "Alienware", app: "Alienware Command Center or the BIOS", both: "Hybrid", off: "" }),
    ("dell", Maker { name: "Dell", app: "Alienware Command Center or the BIOS", both: "Hybrid", off: "" }),
    ("micro-star", Maker { name: "MSI", app: "MSI Center", both: "MSHybrid", off: "Integrated" }),
    ("msi", Maker { name: "MSI", app: "MSI Center", both: "MSHybrid", off: "Integrated" }),
    ("acer", Maker { name: "Acer", app: "PredatorSense or NitroSense", both: "Optimus or Auto", off: "" }),
    ("gigabyte", Maker { name: "Gigabyte", app: "Gigabyte Control Center", both: "Auto or Optimus", off: "" }),
    ("aorus", Maker { name: "Gigabyte", app: "Gigabyte Control Center", both: "Auto or Optimus", off: "" }),
    ("razer", Maker { name: "Razer", app: "Razer Synapse", both: "Optimus", off: "" }),
];
const OTHER: Maker = Maker { name: "", app: "your laptop's control app or the BIOS", both: "the one with both chips, often called hybrid", off: "" };
fn maker(name: &str) -> Maker {
    let n = name.trim().to_lowercase();
    MAKERS.iter().find(|m| n.starts_with(m.0)).map_or(OTHER, |m| m.1)
}

#[derive(Clone, Debug)]
pub struct Rig {
    pub maker: Maker,
    pub model: String,
    /// The processor, by its full name.
    pub cpu: String,
    /// The graphics chip inside the processor.
    pub inner: Option<Chip>,
    /// The graphics card.
    pub card: Option<Chip>,
}

/// Every graphics chip once. Windows lists one twice when a virtual screen is there.
fn chips() -> Vec<Chip> {
    let Ok(f) = (unsafe { CreateDXGIFactory1::<IDXGIFactory1>() }) else { return vec![] };
    let mut out: Vec<Chip> = vec![];
    for a in (0..).map_while(|i| unsafe { f.EnumAdapters1(i).ok() }) {
        let Ok(d) = (unsafe { a.GetDesc1() }) else { continue };
        if d.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 || out.iter().any(|c| (c.vendor, c.id) == (d.VendorId, d.DeviceId)) {
            continue;
        }
        let screen = unsafe { a.EnumOutputs(0) }.is_ok();
        out.push(Chip { vendor: d.VendorId, id: d.DeviceId, name: sys::text(&d.Description), mb: d.DedicatedVideoMemory as f64 / 1048576.0, screen, luid: d.AdapterLuid });
    }
    out
}
/// Which one is inside the processor and which one is the card. An NVIDIA chip in a PC is always a card; of several others
/// the one with the most memory of its own is, if it is a good deal of memory.
fn sort(all: Vec<Chip>) -> (Option<Chip>, Option<Chip>) {
    let most = |v: &[Chip]| v.iter().max_by(|a, b| a.mb.total_cmp(&b.mb)).cloned();
    let (nvidia, mut rest): (Vec<Chip>, Vec<Chip>) = all.into_iter().filter(|c| [NVIDIA, AMD, INTEL].contains(&c.vendor)).partition(|c| c.vendor == NVIDIA);
    let card = most(&nvidia).or_else(|| most(&rest).filter(|c| rest.len() > 1 && c.mb >= 3000.0));
    if let Some(c) = &card {
        rest.retain(|r| r != c);
    }
    (rest.into_iter().min_by(|a, b| a.mb.total_cmp(&b.mb)), card)
}

const BIOS: &str = r"HARDWARE\DESCRIPTION\System\BIOS";
impl Rig {
    pub fn read() -> Rig {
        #[cfg(feature = "shots")]
        if let Some(r) = pretended() {
            return r;
        }
        let text = |path: &str, name: &str| sys::Key::open(HKEY_LOCAL_MACHINE, path).and_then(|k| k.text(name)).unwrap_or_default().trim().to_string();
        let (inner, card) = sort(chips());
        Rig { maker: maker(&text(BIOS, "SystemManufacturer")), model: text(BIOS, "SystemProductName"), cpu: text(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0", "ProcessorNameString"), inner, card }
    }
    /// The short word for the chip inside the processor.
    pub fn low(&self) -> &'static str {
        let c = self.cpu.to_lowercase();
        match () {
            _ if c.contains("ryzen") => "Ryzen",
            _ if c.contains("intel") => "Intel",
            _ if c.contains("amd") => "AMD",
            _ => match self.inner.as_ref().map(|c| c.vendor) {
                Some(AMD) => "AMD",
                Some(INTEL) => "Intel",
                _ => "the processor",
            },
        }
    }
    /// The short word for the graphics card.
    pub fn high(&self) -> &'static str {
        let Some(c) = &self.card else { return "graphics card" };
        let n = c.name.to_lowercase();
        match () {
            _ if n.contains("rtx") => "RTX",
            _ if n.contains("gtx") => "GTX",
            _ if n.contains("geforce") => "GeForce",
            _ if c.vendor == NVIDIA => "NVIDIA card",
            _ if n.contains("radeon") => "Radeon",
            _ if n.contains("arc") => "Arc",
            _ => "graphics card",
        }
    }
    pub fn nvidia(&self) -> bool {
        self.card.as_ref().is_some_and(|c| c.vendor == NVIDIA)
    }
    /// Whether programs have a choice at all. Without the chip in the processor, everything is on the card.
    pub fn choice(&self) -> bool {
        self.inner.is_some() && self.card.is_some()
    }
    /// The card makes frames of its own from the RTX 40 series on, and needs Windows' GPU scheduling for that.
    pub fn makes_frames(&self) -> bool {
        self.card.as_ref().filter(|c| c.vendor == NVIDIA).is_some_and(|c| {
            let n: String = c.name.split("RTX ").nth(1).unwrap_or_default().chars().take_while(char::is_ascii_digit).collect();
            n.len() == 4 && n.as_str() >= "4000"
        })
    }
    /// How to get to where both chips work.
    pub fn both(&self) -> String {
        format!("In {}, set the graphics mode to {}, then restart.", self.maker.app, self.maker.both)
    }
    /// Where to look when the card does not answer.
    pub fn asleep(&self) -> String {
        match self.maker.off {
            "" => format!("Check in {} that the graphics card is not switched off, then restart the laptop.", self.maker.app),
            off => format!("Check that {} is not in {off} mode, then restart the laptop.", self.maker.app),
        }
    }
}
/// Read once; this process sees the same laptop for as long as it lives.
pub fn here() -> &'static Rig {
    static R: OnceLock<Rig> = OnceLock::new();
    R.get_or_init(Rig::read)
}
/// The chip in the processor and the card as they are now. A maker's switch can take one away and bring it back at any time,
/// and a monitor that is plugged in may hang on either.
pub fn now() -> (Option<Chip>, Option<Chip>) {
    #[cfg(feature = "shots")]
    if let Some(r) = pretended() {
        let real = sort(chips()).1;
        return (r.inner, r.card.map(|c| Chip { luid: real.map_or(LUID::default(), |x| x.luid), ..c }));
    }
    sort(chips())
}
/// Another laptop, for looking at how that turns out: maker|model|processor|chip in it|card|its MB|screen on the card (0/1).
#[cfg(feature = "shots")]
fn pretended() -> Option<Rig> {
    let v = std::env::var("TYTO_RIG").ok()?;
    let p: Vec<&str> = v.split('|').collect();
    let of = |name: &str, mb: f64, screen| (!name.is_empty()).then(|| {
        let n = name.to_lowercase();
        Chip { vendor: if n.contains("nvidia") { NVIDIA } else if n.contains("intel") { INTEL } else { AMD }, id: 0, name: name.into(), mb, screen, luid: LUID::default() }
    });
    // 1: the laptop's own screen hangs on the card. 2: only a monitor does.
    let on_card = p.get(6).is_some_and(|s| ["1", "2"].contains(s));
    let own = p.get(6) == Some(&"1");
    Some(Rig { maker: maker(p.first()?), model: p.get(1)?.to_string(), cpu: p.get(2)?.to_string(), inner: of(p.get(3)?, 512.0, !own), card: of(p.get(4)?, p.get(5)?.parse().ok()?, on_card) })
}

// ---- Memory ----
/// The memory modules, from the table every BIOS fills in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Memory {
    /// The size of each, in MB.
    pub modules: Vec<u32>,
    pub slots: usize,
    /// Million transfers a second.
    pub speed: u32,
    /// Soldered in. Those chips always work side by side.
    pub fixed: bool,
}
impl Memory {
    pub fn read() -> Memory {
        const RSMB: FIRMWARE_TABLE_PROVIDER = FIRMWARE_TABLE_PROVIDER(0x52534D42);
        unsafe {
            let n = GetSystemFirmwareTable(RSMB, 0, None);
            let mut b = vec![0u8; n as usize];
            let n = GetSystemFirmwareTable(RSMB, 0, Some(&mut b)) as usize;
            Memory::of(b.get(8..n.min(b.len())).unwrap_or_default())
        }
    }
    fn of(mut t: &[u8]) -> Memory {
        let mut m = Memory::default();
        while t.len() > 4 {
            let (kind, len) = (t[0], t[1] as usize);
            if len < 4 || len > t.len() {
                break;
            }
            let (s, rest) = t.split_at(len);
            let word = |i: usize| s.get(i..i + 2).map_or(0, |b| u16::from_le_bytes([b[0], b[1]]) as u32);
            if kind == 17 {
                m.slots += 1;
                let mb = match word(0x0c) {
                    0 | 0xffff => 0,
                    0x7fff => s.get(0x1c..0x20).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) & 0x7fff_ffff),
                    n if n & 0x8000 != 0 => (n & 0x7fff) / 1024,
                    n => n,
                };
                if mb > 0 {
                    m.modules.push(mb);
                    m.speed = m.speed.max(if word(0x20) > 0 { word(0x20) } else { word(0x15) });
                    // The low power kinds only exist soldered.
                    m.fixed |= matches!(s.get(0x12), Some(0x1b..=0x1e | 0x23));
                }
            }
            // The words of an entry follow it and end with two zeros.
            let end = rest.windows(2).position(|w| w == [0, 0]).map_or(rest.len(), |i| i + 2);
            t = &rest[end..];
        }
        m
    }
    /// One module where a second would fit: the processor reads half as fast as it could.
    pub fn half(&self) -> bool {
        !self.fixed && self.modules.len() == 1 && self.slots > 1
    }
    pub fn text(&self) -> String {
        let gb = |mb: u32| (mb as f32 / 1024.0).round() as u32;
        let all: u32 = self.modules.iter().sum();
        match self.modules.as_slice() {
            [] => "unknown".into(),
            _ if self.fixed => format!("{} GB, {} MT/s, soldered", gb(all), self.speed),
            [one] => format!("{} GB in one module, {} MT/s", gb(*one), self.speed),
            m => format!("{} GB in {} modules, {} MT/s", gb(all), m.len(), self.speed),
        }
    }
}

// ---- Screens ----
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub size: (u32, u32),
    pub hz: u32,
    /// The most it can show at this size.
    pub best: u32,
}
impl Shown {
    /// 59 is 60 for Windows, and 143 is 144.
    pub fn slow(&self) -> bool {
        self.hz > 1 && self.best > self.hz + 5
    }
}
pub fn screens() -> Vec<Shown> {
    unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut windows::Win32::Foundation::RECT, to: windows::Win32::Foundation::LPARAM) -> BOOL {
        let mut i = MONITORINFOEXW::default();
        i.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        if GetMonitorInfoW(m, &mut i as *mut _ as _).as_bool() {
            let name = PCWSTR(i.szDevice.as_ptr());
            let mode = |n| {
                let mut d = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
                EnumDisplaySettingsW(name, n, &mut d).as_bool().then_some(d)
            };
            if let Some(now) = mode(ENUM_CURRENT_SETTINGS) {
                let size = (now.dmPelsWidth, now.dmPelsHeight);
                let best = (0..).map_while(|n| mode(ENUM_DISPLAY_SETTINGS_MODE(n))).filter(|d| (d.dmPelsWidth, d.dmPelsHeight) == size).map(|d| d.dmDisplayFrequency).max().unwrap_or(0);
                (*(to.0 as *mut Vec<Shown>)).push(Shown { size, hz: now.dmDisplayFrequency, best });
            }
        }
        true.into()
    }
    let mut out = vec![];
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(each), windows::Win32::Foundation::LPARAM(&mut out as *mut _ as isize));
    }
    out
}
pub fn plugged_in() -> bool {
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut s) }.is_ok() && s.ACLineStatus == 1
}
/// `None` on battery, where a slower screen is the right thing.
pub fn screens_fast() -> Option<bool> {
    plugged_in().then(|| !screens().iter().any(Shown::slow))
}

// ---- Performance mode ----
/// Which mode the laptop runs in. ASUS writes its own down; everywhere else it is the power mode or the power plan of
/// Windows, which the makers' programs switch along. Tyto never changes any of them.
pub fn mode() -> String {
    let asus = match sys::number(HKEY_LOCAL_MACHINE, r"SOFTWARE\ASUS\Armoury Crate Service\ThrottlePlugin\External", "SelectedMode") {
        Some(2) => "Silent",
        Some(4) => "Performance",
        Some(8) => "Turbo",
        Some(16) => "Manual",
        _ => "",
    };
    if !asus.is_empty() {
        return asus.into();
    }
    match plan() {
        Some((id, name)) if id != BALANCED && !name.is_empty() => name,
        _ => overlay().map_or("Unknown".into(), |g| match g {
            EFFICIENCY => "Best efficiency".into(),
            BETTER => "Better performance".into(),
            BEST => "Best performance".into(),
            _ => "Balanced".into(),
        }),
    }
}
const BALANCED: GUID = GUID::from_u128(0x381b4222_f694_41f0_9685_ff5bb260df2e);
const EFFICIENCY: GUID = GUID::from_u128(0x961cc777_2547_4f9d_8174_7d86181b8a7a);
const BETTER: GUID = GUID::from_u128(0x3af9b8d9_7c97_431d_ad78_34a8bfea439f);
const BEST: GUID = GUID::from_u128(0xded574b5_45a0_4f42_8737_46345c09c238);
fn overlay() -> Option<GUID> {
    let mut g = GUID::zeroed();
    let ask: unsafe extern "system" fn(*mut GUID) -> u32 = unsafe { std::mem::transmute(sys::export(w!("powrprof.dll"), s!("PowerGetEffectiveOverlayScheme"))?) };
    (unsafe { ask(&mut g) } == 0).then_some(g)
}
fn plan() -> Option<(GUID, String)> {
    unsafe {
        let ask: unsafe extern "system" fn(usize, *mut *mut GUID) -> u32 = std::mem::transmute(sys::export(w!("powrprof.dll"), s!("PowerGetActiveScheme"))?);
        let name: unsafe extern "system" fn(usize, *const GUID, *const GUID, *const GUID, *mut u8, *mut u32) -> u32 = std::mem::transmute(sys::export(w!("powrprof.dll"), s!("PowerReadFriendlyName"))?);
        let mut p = std::ptr::null_mut();
        if ask(0, &mut p) != 0 || p.is_null() {
            return None;
        }
        let g = *p;
        let _ = windows::Win32::Foundation::LocalFree(Some(windows::Win32::Foundation::HLOCAL(p as _)));
        let (mut b, mut n) = ([0u16; 128], 256u32);
        let ok = name(0, &g, std::ptr::null(), std::ptr::null(), b.as_mut_ptr() as _, &mut n) == 0;
        Some((g, if ok { sys::text(&b) } else { String::new() }))
    }
}

// ---- Windows ----
const NT: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
pub fn build() -> u32 {
    static B: OnceLock<u32> = OnceLock::new();
    *B.get_or_init(|| sys::Key::open(HKEY_LOCAL_MACHINE, NT).and_then(|k| k.text("CurrentBuild")).and_then(|b| b.parse().ok()).unwrap_or(0))
}
/// The build, which every update raises.
pub fn windows() -> String {
    format!("{}.{}", build(), sys::number(HKEY_LOCAL_MACHINE, NT, "UBR").unwrap_or(0))
}
/// The first build of Windows 11. Glass that shows what is behind a window is new in it.
pub const ELEVEN: u32 = 22000;

#[cfg(test)]
mod tests {
    use super::*;
    fn chip(vendor: u32, name: &str, mb: f64) -> Chip {
        Chip { vendor, id: name.len() as u32, name: name.into(), mb, screen: false, luid: LUID::default() }
    }
    fn rig(cpu: &str, all: Vec<Chip>) -> Rig {
        let (inner, card) = sort(all);
        Rig { maker: OTHER, model: String::new(), cpu: cpu.into(), inner, card }
    }
    #[test]
    fn chips_are_told_apart_on_every_kind_of_laptop() {
        let (amd, intel) = (|| chip(AMD, "AMD Radeon(TM) Graphics", 512.0), || chip(INTEL, "Intel(R) UHD Graphics", 128.0));
        for (cpu, all, low, high, choice, frames) in [
            ("AMD Ryzen 9 5900HX with Radeon Graphics", vec![chip(NVIDIA, "NVIDIA GeForce RTX 3070 Laptop GPU", 7970.0), amd()], "Ryzen", "RTX", true, false),
            ("12th Gen Intel(R) Core(TM) i7-12700H", vec![intel(), chip(NVIDIA, "NVIDIA GeForce RTX 4060 Laptop GPU", 7950.0)], "Intel", "RTX", true, true),
            ("Intel(R) Core(TM) Ultra 9 275HX", vec![chip(NVIDIA, "NVIDIA GeForce RTX 5090 Laptop GPU", 24100.0)], "Intel", "RTX", false, true),
            ("Intel(R) Core(TM) i5-10300H CPU @ 2.50GHz", vec![intel(), chip(NVIDIA, "NVIDIA GeForce GTX 1650", 3950.0)], "Intel", "GTX", true, false),
            ("AMD Ryzen 7 5800H with Radeon Graphics", vec![amd(), chip(AMD, "AMD Radeon RX 6700M", 10200.0)], "Ryzen", "Radeon", true, false),
            ("AMD Ryzen 7 5800H with Radeon Graphics", vec![amd()], "Ryzen", "graphics card", false, false),
            ("11th Gen Intel(R) Core(TM) i7-11800H", vec![intel(), chip(NVIDIA, "NVIDIA RTX A5000 Laptop GPU", 16000.0)], "Intel", "RTX", true, false),
            ("", vec![], "the processor", "graphics card", false, false),
        ] {
            let r = rig(cpu, all);
            assert_eq!((r.low(), r.high(), r.choice(), r.makes_frames()), (low, high, choice, frames), "{cpu}");
        }
        // What only pretends to be a chip is left out.
        assert_eq!(sort(vec![chip(0x1414, "Microsoft Basic Render Driver", 0.0)]), (None, None));
    }
    #[test]
    fn every_maker_has_a_way_back_to_both_chips() {
        for (says, name) in [("ASUSTeK COMPUTER INC.", "ASUS"), ("LENOVO", "Lenovo"), ("HP", "HP"), ("Alienware", "Alienware"), ("Dell Inc.", "Dell"), ("Micro-Star International Co., Ltd.", "MSI"), ("Acer", "Acer"), ("GIGABYTE", "Gigabyte"), ("Razer", "Razer"), ("SchenkerTechnologiesGmbH", "")] {
            let r = Rig { maker: maker(says), ..rig("", vec![]) };
            assert_eq!(r.maker.name, name, "{says}");
            assert!(r.both().ends_with("then restart.") && r.asleep().contains(r.maker.app));
        }
    }
    #[test]
    fn memory_modules_are_counted() {
        let module = |mb: u16, kind: u8, more: u32| {
            let mut s = vec![0u8; 0x28];
            (s[0], s[1], s[0x12]) = (17, 0x28, kind);
            s[0x0c..0x0e].copy_from_slice(&mb.to_le_bytes());
            s[0x1c..0x20].copy_from_slice(&more.to_le_bytes());
            s[0x20..0x22].copy_from_slice(&3200u16.to_le_bytes());
            s.extend(b"Slot 1\0Maker\0\0");
            s
        };
        let other = [vec![1u8, 4, 0, 0], b"\0\0".to_vec()].concat();
        let two = Memory::of(&[other.clone(), module(8192, 0x1a, 0), module(8192, 0x1a, 0)].concat());
        assert_eq!((two.text().as_str(), two.half()), ("16 GB in 2 modules, 3200 MT/s", false));
        let one = Memory::of(&[module(0x7fff, 0x22, 32768), other, module(0, 0, 0)].concat());
        assert_eq!((one.text().as_str(), one.half(), one.slots), ("32 GB in one module, 3200 MT/s", true, 2));
        assert!(!Memory::of(&[module(4096, 0x23, 0)].concat()).half(), "soldered");
        assert_eq!(Memory::of(&[17, 200, 0, 0, 0]), Memory::default(), "cut off");
    }
    #[test]
    fn a_screen_is_only_slow_when_it_could_do_more() {
        let s = |hz, best| Shown { size: (1920, 1080), hz, best }.slow();
        assert!(s(60, 165) && s(120, 144) && !s(143, 144) && !s(59, 60) && !s(300, 300) && !s(1, 165));
    }
}
