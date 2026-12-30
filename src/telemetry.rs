//! Recording clocks, heat and power while a game runs, without the game noticing.
//!
//! Once a second one thread of the lowest priority asks the drivers for ten numbers and puts them into memory that was
//! set aside beforehand. Nothing is allocated, drawn or written to disk until the game is over. The thread also times
//! itself, so what the recording costs is a measured number in every recording.
use crate::{rig, state, sys};
use serde_json::json;
use std::ffi::c_void;
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::*;
use windows::Win32::System::Performance::*;
use windows::Win32::System::Registry::*;
use windows::Win32::System::SystemInformation::*;
use windows::Win32::System::Threading::*;

/// One second, 24 bytes.
#[derive(Clone, Copy, Default, Debug)]
pub struct Row {
    /// Seconds since the start.
    pub at: u32,
    pub gpu_mhz: u16,
    pub gpu_c: u8,
    pub gpu_busy: u8,
    /// Tenths of a watt.
    pub gpu_dw: u16,
    pub vram_mb: u16,
    pub cpu_mhz: u16,
    pub cpu_c: u8,
    pub cpu_busy: u8,
    pub cpu_dw: u16,
    pub ram_mb: u16,
    pub hot: bool,
    /// What reading this row took, in microseconds.
    pub cost_us: u16,
}

// ---- NVIDIA's sensors (reading only) ----
type Dev = *mut c_void;
struct Nvml {
    lib: HMODULE,
    dev: Dev,
    stop: unsafe extern "C" fn() -> i32,
    temp: unsafe extern "C" fn(Dev, i32, *mut u32) -> i32,
    clock: unsafe extern "C" fn(Dev, i32, *mut u32) -> i32,
    power: unsafe extern "C" fn(Dev, *mut u32) -> i32,
    memory: unsafe extern "C" fn(Dev, *mut [u64; 3]) -> i32,
    busy: unsafe extern "C" fn(Dev, *mut [u32; 2]) -> i32,
    limits: unsafe extern "C" fn(Dev, *mut u64) -> i32,
}
impl Nvml {
    fn open() -> Option<Nvml> {
        unsafe {
            let m = LoadLibraryExW(w!("nvml.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
            macro_rules! get {
                ($n:literal) => {
                    std::mem::transmute(GetProcAddress(m, s!($n))?)
                };
            }
            let init: unsafe extern "C" fn() -> i32 = get!("nvmlInit_v2");
            let count: unsafe extern "C" fn(*mut u32) -> i32 = get!("nvmlDeviceGetCount_v2");
            let device: unsafe extern "C" fn(u32, *mut Dev) -> i32 = get!("nvmlDeviceGetHandleByIndex_v2");
            let memory: unsafe extern "C" fn(Dev, *mut [u64; 3]) -> i32 = get!("nvmlDeviceGetMemoryInfo");
            if init() != 0 {
                return None;
            }
            // Of several, such as one in a box beside the laptop, the one with the most memory plays.
            let mut n = 0;
            count(&mut n);
            let all = (0..n).filter_map(|i| {
                let (mut dev, mut m) = (std::ptr::null_mut(), [0u64; 3]);
                (device(i, &mut dev) == 0).then(|| { memory(dev, &mut m); (m[0], dev) })
            });
            let Some((_, dev)) = all.max_by_key(|x| x.0) else {
                let stop: unsafe extern "C" fn() -> i32 = get!("nvmlShutdown");
                stop();
                return None;
            };
            Some(Nvml {
                lib: m,
                dev,
                stop: get!("nvmlShutdown"),
                temp: get!("nvmlDeviceGetTemperature"),
                clock: get!("nvmlDeviceGetClockInfo"),
                power: get!("nvmlDeviceGetPowerUsage"),
                memory,
                busy: get!("nvmlDeviceGetUtilizationRates"),
                limits: get!("nvmlDeviceGetCurrentClocksThrottleReasons"),
            })
        }
    }
    fn read(&self, r: &mut Row) {
        // Hardware slowdown, software thermal, hardware thermal.
        const HEAT: u64 = 0x8 | 0x20 | 0x40;
        let (mut t, mut c, mut p, mut m, mut u, mut l) = (0, 0, 0, [0; 3], [0; 2], 0);
        unsafe {
            (self.temp)(self.dev, 0, &mut t);
            (self.clock)(self.dev, 0, &mut c);
            (self.power)(self.dev, &mut p);
            (self.memory)(self.dev, &mut m);
            (self.busy)(self.dev, &mut u);
            (self.limits)(self.dev, &mut l);
        }
        (r.gpu_c, r.gpu_mhz, r.gpu_dw, r.vram_mb, r.gpu_busy, r.hot) = (t as u8, c as u16, (p / 100) as u16, (m[2] >> 20).min(65535) as u16, u[0] as u8, l & HEAT != 0);
    }
}
impl Drop for Nvml {
    /// Let go of the card, so it may sleep again, and of the 20 MB its library takes.
    fn drop(&mut self) {
        unsafe {
            (self.stop)();
            let _ = FreeLibrary(self.lib);
        }
    }
}

// ---- Processor sensors ----
struct Cpu {
    query: PDH_HQUERY,
    speed: Option<PDH_HCOUNTER>,
    watts: Option<PDH_HCOUNTER>,
    heat: Option<PDH_HCOUNTER>,
    /// Room for the answers with several values.
    room: Vec<u64>,
    mhz: f64,
    /// Idle and total time at the last reading.
    last: (u64, u64),
}
impl Cpu {
    fn open() -> Cpu {
        unsafe {
            let mut query = PDH_HQUERY::default();
            PdhOpenQueryW(None, 0, &mut query);
            let add = |p: &str| {
                let mut c = PDH_HCOUNTER::default();
                (PdhAddEnglishCounterW(query, &HSTRING::from(p), 0, &mut c) == 0).then_some(c)
            };
            let speed = add(r"\Processor Information(_Total)\% Processor Performance");
            // Whatever their names are: they differ from laptop to laptop, and a missing one stays empty.
            let watts = add(r"\Energy Meter(*)\Power");
            let heat = add(r"\Thermal Zone Information(*)\Temperature");
            let mhz = sys::number(HKEY_LOCAL_MACHINE, r"HARDWARE\DESCRIPTION\System\CentralProcessor\0", "~MHz").unwrap_or(3300) as f64;
            PdhCollectQueryData(query);
            let mut c = Cpu { query, speed, watts, heat, room: vec![0; 1024], mhz, last: (0, 0) };
            c.busy();
            c
        }
    }
    fn busy(&mut self) -> f64 {
        let (mut i, mut k, mut u) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
        let n = |t: FILETIME| (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64;
        let _ = unsafe { GetSystemTimes(Some(&mut i), Some(&mut k), Some(&mut u)) };
        // Kernel time includes the idle time.
        let (idle, all) = (n(i), n(k) + n(u));
        let (di, da) = (idle - self.last.0, all - self.last.1);
        self.last = (idle, all);
        100.0 * (1.0 - di as f64 / da.max(1) as f64)
    }
    fn read(&mut self, r: &mut Row) {
        let value = |c: PDH_HCOUNTER| unsafe {
            let mut v = PDH_FMT_COUNTERVALUE::default();
            if PdhGetFormattedCounterValue(c, PDH_FMT_DOUBLE, None, &mut v) == 0 {
                v.Anonymous.doubleValue
            } else {
                0.0
            }
        };
        r.cpu_busy = self.busy().round() as u8;
        if unsafe { PdhCollectQueryData(self.query) } == 0 {
            r.cpu_mhz = self.speed.map_or(0.0, |c| value(c) / 100.0 * self.mhz) as u16;
            // The meter counts in milliwatts.
            let most = |c: Option<PDH_HCOUNTER>, room: &mut Vec<u64>, of: fn(&str) -> bool| c.map_or(0.0, |c| most(c, room, of));
            // The whole processor, not its cores or its graphics.
            r.cpu_dw = (most(self.watts, &mut self.room, |n| n.contains("PKG") || n.contains("Package")) / 100.0) as u16;
            r.cpu_c = (most(self.heat, &mut self.room, |_| true) - 273.0).clamp(0.0, 250.0) as u8;
        }
        let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
        if unsafe { GlobalMemoryStatusEx(&mut m) }.is_ok() {
            r.ram_mb = ((m.ullTotalPhys - m.ullAvailPhys) >> 20).min(65535) as u16;
        }
    }
}
impl Drop for Cpu {
    fn drop(&mut self) {
        unsafe {
            PdhCloseQuery(self.query);
        }
    }
}
/// The highest of the values a counter has, among those whose names fit.
fn most(c: PDH_HCOUNTER, room: &mut Vec<u64>, fits: fn(&str) -> bool) -> f64 {
    unsafe {
        let (mut size, mut n) = (room.len() as u32 * 8, 0);
        let mut e = PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE, &mut size, &mut n, Some(room.as_mut_ptr() as _));
        if e == PDH_MORE_DATA {
            room.resize(size as usize / 8 + 64, 0);
            size = room.len() as u32 * 8;
            e = PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE, &mut size, &mut n, Some(room.as_mut_ptr() as _));
        }
        if e != 0 {
            return 0.0;
        }
        let all = std::slice::from_raw_parts(room.as_ptr() as *const PDH_FMT_COUNTERVALUE_ITEM_W, n as usize);
        all.iter().filter(|i| i.FmtValue.CStatus == 0 && i.szName.to_string().is_ok_and(|s| fits(&s))).map(|i| i.FmtValue.Anonymous.doubleValue).fold(0.0, f64::max)
    }
}

/// Out of everybody's way: the last thread to get processor time, and at efficient clocks.
pub fn step_back() {
    unsafe {
        let me = GetCurrentThread();
        let _ = SetThreadPriority(me, THREAD_PRIORITY_LOWEST);
        let t = THREAD_POWER_THROTTLING_STATE { Version: THREAD_POWER_THROTTLING_CURRENT_VERSION, ControlMask: THREAD_POWER_THROTTLING_EXECUTION_SPEED, StateMask: THREAD_POWER_THROTTLING_EXECUTION_SPEED };
        let _ = SetThreadInformation(me, ThreadPowerThrottling, &t as *const _ as _, size_of_val(&t) as u32);
    }
}

/// Every sensor twice, a second apart, for the report.
#[cfg(feature = "diag")]
pub fn probe() -> String {
    let t = Instant::now();
    let (gpu, mut cpu) = (Nvml::open(), Cpu::open());
    let mut out = format!("NVIDIA sensors {}, opened in {} ms\n", if gpu.is_some() { "there" } else { "missing" }, t.elapsed().as_millis());
    for _ in 0..2 {
        std::thread::sleep(Duration::from_secs(1));
        let (now, mut r) = (Instant::now(), Row::default());
        if let Some(g) = &gpu {
            g.read(&mut r);
        }
        cpu.read(&mut r);
        r.cost_us = now.elapsed().as_micros().min(65535) as u16;
        out += &format!("{r:?}\n");
    }
    out + &format!("power mode {}", rig::mode())
}

/// The panel shows the newest 20; the rest is there for comparing.
const KEPT: usize = 100;
/// Only ever a recording of our own.
fn drop_file(path: &str) {
    let p = std::path::Path::new(path);
    if p.parent() == Some(&state::dir()) && p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("run-")) {
        let _ = std::fs::remove_file(p);
    }
}

pub struct Recorder {
    stop: Sender<()>,
    thread: JoinHandle<Vec<Row>>,
    game: String,
    mode: String,
    began: SYSTEMTIME,
}
impl Recorder {
    pub fn start(game: &str) -> Recorder {
        let (stop, wait) = channel::<()>();
        let thread = std::thread::spawn(move || {
            step_back();
            // Room for four hours; the pages behind it are only taken as they fill.
            let mut rows: Vec<Row> = Vec::with_capacity(4 * 3600);
            // Without NVIDIA's sensors there is still everything about the processor.
            let (gpu, mut cpu) = (Nvml::open(), Cpu::open());
            let t0 = Instant::now();
            let mut next = t0 + Duration::from_secs(1);
            while let Err(RecvTimeoutError::Timeout) = wait.recv_timeout(next.saturating_duration_since(Instant::now())) {
                let now = Instant::now();
                let mut r = Row { at: (now - t0).as_secs() as u32, ..Default::default() };
                if let Some(g) = &gpu {
                    g.read(&mut r);
                }
                cpu.read(&mut r);
                r.cost_us = now.elapsed().as_micros().min(65535) as u16;
                rows.push(r);
                // After a pause (sleep, a busy moment) go on from now instead of catching up.
                next = (next + Duration::from_secs(1)).max(now + Duration::from_millis(500));
            }
            rows
        });
        Recorder { stop, thread, game: game.into(), mode: rig::mode(), began: unsafe { GetLocalTime() } }
    }
    /// Ends the recording and saves it, unless it is too short to mean anything.
    pub fn finish(self) -> Option<Summary> {
        let _ = self.stop.send(());
        let rows = self.thread.join().ok()?;
        let s = Summary::of(&rows)?;
        let d = self.began;
        let file = state::dir().join(format!("run-{:04}{:02}{:02}-{:02}{:02}{:02}.csv", d.wYear, d.wMonth, d.wDay, d.wHour, d.wMinute, d.wSecond));
        let start = d.wHour as u32 * 3600 + d.wMinute as u32 * 60 + d.wSecond as u32;
        let mut t = String::from("time,gpu_mhz,gpu_c,gpu_w,gpu_busy,vram_mb,heat_limited,cpu_ghz,cpu_c,cpu_busy,ram_gb,cpu_w,cost_us\r\n");
        for r in &rows {
            let c = (start + r.at) % 86400;
            t += &format!(
                "{:02}:{:02}:{:02},{},{},{:.1},{},{},{},{:.2},{},{},{:.1},{:.1},{}\r\n",
                c / 3600, c / 60 % 60, c % 60, r.gpu_mhz, r.gpu_c, r.gpu_dw as f32 / 10.0, r.gpu_busy, r.vram_mb, r.hot as u8, r.cpu_mhz as f32 / 1000.0, r.cpu_c, r.cpu_busy, r.ram_mb as f32 / 1024.0, r.cpu_dw as f32 / 10.0, r.cost_us
            );
        }
        let _ = std::fs::create_dir_all(state::dir());
        std::fs::write(&file, t).ok()?;
        const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
        let when = format!("{} {}, {:02}:{:02}", d.wDay, MONTHS[(d.wMonth as usize).clamp(1, 12) - 1], d.wHour, d.wMinute);
        state::edit(|v| {
            let run = json!({
                "When": when, "Game": self.game, "Mode": self.mode, "Seconds": s.seconds, "GpuClock": s.gpu_mhz, "GpuMaxTemp": s.gpu_c, "GpuWatts": s.gpu_w, "HeatLimitedPercent": s.hot,
                "CpuMaxTemp": s.cpu_c, "CpuWatts": s.cpu_w, "StallSeconds": s.stalls, "Score": 0.0, "CpuGHz": s.cpu_ghz, "VramGB": s.vram_gb, "CostUs": s.cost_us,
                "AverageFps": "", "LowFps": "", "File": file.to_string_lossy()
            });
            let all = state::list_mut(v, "Runs");
            all.insert(0, run);
            for old in all.split_off(all.len().min(KEPT)) {
                drop_file(old["File"].as_str().unwrap_or_default());
            }
        });
        Some(s)
    }
}

#[derive(Debug, PartialEq)]
pub struct Summary {
    pub seconds: u32,
    pub gpu_mhz: u32,
    pub gpu_c: u8,
    pub gpu_w: u32,
    pub hot: u32,
    pub cpu_c: u8,
    pub cpu_w: u32,
    pub cpu_ghz: f64,
    pub stalls: usize,
    pub vram_gb: f64,
    pub cost_us: u32,
}
impl Summary {
    pub fn of(rows: &[Row]) -> Option<Summary> {
        let seconds = rows.last()?.at - rows.first()?.at;
        if seconds < 20 {
            return None;
        }
        let load: Vec<&Row> = rows.iter().filter(|r| r.gpu_busy >= 50).collect();
        let load = if load.len() < 5 { rows.iter().collect() } else { load };
        let mean = |f: fn(&Row) -> f64| load.iter().map(|r| f(r)).sum::<f64>() / load.len() as f64;
        Some(Summary {
            seconds,
            gpu_mhz: mean(|r| r.gpu_mhz as f64) as u32,
            gpu_c: rows.iter().map(|r| r.gpu_c).max()?,
            gpu_w: mean(|r| r.gpu_dw as f64 / 10.0) as u32,
            hot: mean(|r| if r.hot { 100.0 } else { 0.0 }) as u32,
            cpu_c: rows.iter().map(|r| r.cpu_c).max()?,
            cpu_w: mean(|r| r.cpu_dw as f64 / 10.0) as u32,
            cpu_ghz: mean(|r| r.cpu_mhz as f64 / 1000.0),
            stalls: rows.iter().filter(|r| r.gpu_busy >= 80 && r.gpu_mhz < 1000).count(),
            vram_gb: rows.iter().map(|r| r.vram_mb).max()? as f64 / 1024.0,
            cost_us: mean(|r| r.cost_us as f64) as u32,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sums_up_the_time_under_load() {
        let mut rows: Vec<Row> = (0..60).map(|i| Row { at: i, gpu_mhz: 1500, gpu_c: 80, gpu_busy: 97, gpu_dw: 1100, vram_mb: 5120, hot: i % 2 == 0, cpu_mhz: 4000, cost_us: 300, ..Default::default() }).collect();
        rows.extend((60..70).map(|i| Row { at: i, gpu_mhz: 210, gpu_c: 87, gpu_busy: 3, ..Default::default() }));
        let s = Summary::of(&rows).unwrap();
        assert_eq!((s.seconds, s.gpu_mhz, s.gpu_c, s.gpu_w, s.hot, s.stalls, s.cost_us), (69, 1500, 87, 110, 50, 0, 300));
        assert_eq!(s.vram_gb, 5.0);
        assert_eq!(Summary::of(&rows[..10]), None);
        assert_eq!(Summary::of(&[]), None);
    }
    #[test]
    fn a_row_stays_small() {
        assert!(size_of::<Row>() <= 24);
    }
}
