//! Windows settings worth changing for games, and what still reports to Microsoft and to the maker of the laptop.
//!
//! Each one says what it does, what you get and what it costs before anything happens. Only settings somebody has measured
//! are in here; popular ones without a measurable effect are not. What needs an administrator is done by a short-lived
//! elevated copy that knows these settings by name and can do nothing else.
use crate::state::{self, Original};
use crate::sys::{self, Key};
use crate::rig;
use windows::core::*;
use windows::Win32::System::Registry::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Group {
    Games,
    Privacy,
}
/// One value that makes up a tweak, and what it should be.
#[derive(Clone, Copy)]
enum Step {
    /// Registry number: machine-wide?, path, name, wanted.
    Number(bool, &'static str, &'static str, u32),
    /// Scheduled task, switched off.
    Task(&'static str),
    /// Service that no longer starts by itself.
    Service(&'static str),
}
/// What a click on the row leads to.
#[derive(Clone, Copy)]
enum How {
    Steps(&'static [Step]),
    /// Only shown: whoever wants to change it does so in the program that owns it.
    Page(&'static str, fn() -> Option<bool>),
}
pub struct Tweak {
    pub id: &'static str,
    pub group: Group,
    pub name: &'static str,
    /// What it does, what it brings, what it costs.
    pub what: &'static str,
    pub gain: &'static str,
    pub cost: &'static str,
    /// The words on the button that applies it.
    pub button: &'static str,
    pub restart: bool,
    how: How,
}

const GRAPHICS: &str = r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers";
const COLLECT: &str = r"SOFTWARE\Policies\Microsoft\Windows\DataCollection";

pub const ALL: &[Tweak] = &[
    Tweak {
        id: "gpu-scheduling",
        group: Group::Games,
        name: "Free the memory GPU scheduling holds",
        what: "Windows lets the graphics card plan its own work, and the card sets memory aside for that. This hands the planning back to the processor.",
        gain: "On another 8 GB card, XDA got close to 1 GB of video memory back. That helps most in games that run out of it and stutter.",
        cost: "The same test lost 3 to 5 FPS in games that had enough memory. Pictures look the same. Play a game before and after and compare the recordings.",
        button: "Turn off scheduling",
        restart: true,
        how: How::Steps(&[Step::Number(true, GRAPHICS, "HwSchMode", 1)]),
    },
    Tweak {
        id: "nvidia-filters",
        group: Group::Games,
        name: "NVIDIA game filters",
        what: "The NVIDIA App hooks a filter layer into every game, even when no filter is on. Look for Settings, Features, Overlay, Game Filters and Photo Mode.",
        gain: "Tom's Hardware measured 2 to 12% more FPS with it off, depending on the game. PC Gamer saw no difference in Cyberpunk.",
        cost: "No filters or photo mode with Alt+F3. Pictures look the same.",
        button: "Open NVIDIA App",
        restart: false,
        how: How::Page("nvidia-app", || None),
    },
    Tweak {
        id: "screen-speed",
        group: Group::Games,
        name: "Full screen refresh rate",
        what: "Your screen can show more pictures a second than Windows asks it for. Look for Choose a refresh rate.",
        gain: "Movement gets smoother and the game answers sooner. Without this, frames above the lower rate are never seen.",
        cost: "Uses more power, so some laptops lower it on battery on purpose.",
        button: "Open setting",
        restart: false,
        how: How::Page("ms-settings:display-advanced", rig::screens_fast),
    },
    Tweak {
        id: "memory-integrity",
        group: Group::Games,
        name: "Memory integrity",
        what: "Windows can run its security checks in a separate virtual machine. Every game pays a little for that. Updates may turn it back on.",
        gain: "About 5% more FPS with it off, averaged over 15 games by HotHardware.",
        cost: "With it off, a bad driver can reach deeper into Windows. If you would rather have the protection, turn it on in Windows Security.",
        button: "Open Windows Security",
        restart: true,
        how: How::Page("windowsdefender://coreisolation", || Some(sys::number(HKEY_LOCAL_MACHINE, r"SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity", "Enabled") != Some(1))),
    },
    Tweak {
        id: "background-recording",
        group: Group::Games,
        name: "Xbox background recording",
        what: "Game Bar can film everything you play so you can save the last minutes.",
        gain: "PCWorld measured 58 FPS without and 54 FPS with recording in Metro: Last Light.",
        cost: "No instant clips from Game Bar. OBS and NVIDIA recordings are not affected.",
        button: "Turn off recording",
        restart: false,
        how: How::Steps(&[Step::Number(false, r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled", 0), Step::Number(false, r"System\GameConfigStore", "GameDVR_Enabled", 0)]),
    },
    Tweak {
        id: "update-sharing",
        group: Group::Games,
        name: "Sharing updates with other PCs",
        what: "Windows can upload its updates to other computers from yours. Look for Allow downloads from other PCs or devices.",
        gain: "Your upload stays free for the game, so online play has one reason less to lag. FPS stay the same.",
        cost: "Updates only come from Microsoft, which can be slower with several PCs at home.",
        button: "Open setting",
        restart: false,
        how: How::Page("ms-settings:delivery-optimization", || None),
    },
    Tweak {
        id: "windows-telemetry",
        group: Group::Privacy,
        name: "Windows telemetry service",
        what: "The service that collects how you use Windows and sends it to Microsoft.",
        gain: "Less is sent, and one background service less runs. No measurable FPS.",
        cost: "Windows Insider builds and some fault finding by Microsoft support need it.",
        button: "Turn off service",
        restart: false,
        how: How::Steps(&[Step::Service("DiagTrack"), Step::Number(true, COLLECT, "AllowTelemetry", 0)]),
    },
    Tweak {
        id: "usage-reports",
        group: Group::Privacy,
        name: "Scheduled usage reports",
        what: "Six scheduled tasks that gather usage, USB, disk check, feedback and energy data and send it to Microsoft.",
        gain: "They no longer wake up in the background. No measurable FPS.",
        cost: "Nothing you would notice. Windows no longer asks for feedback.",
        button: "Turn off reports",
        restart: false,
        how: How::Steps(&[
            Step::Task(r"\Microsoft\Windows\Customer Experience Improvement Program\Consolidator"),
            Step::Task(r"\Microsoft\Windows\Customer Experience Improvement Program\UsbCeip"),
            Step::Task(r"\Microsoft\Windows\Autochk\Proxy"),
            Step::Task(r"\Microsoft\Windows\Feedback\Siuf\DmClient"),
            Step::Task(r"\Microsoft\Windows\Feedback\Siuf\DmClientOnScenarioDownload"),
            Step::Task(r"\Microsoft\Windows\Sustainability\SustainabilityTelemetry"),
        ]),
    },
    Tweak {
        id: "asus-analysis",
        group: Group::Privacy,
        name: "ASUS analysis and diagnosis",
        what: "Two ASUS services that run all day for the analysis pages in MyASUS. Armoury Crate, fans and keys use other services and stay as they are.",
        gain: "About 33 MB of memory and two background services less. No measurable FPS.",
        cost: "The diagnosis pages in MyASUS stop working until you put this back.",
        button: "Turn off both",
        restart: false,
        how: How::Steps(&[Step::Service("ASUSSystemAnalysis"), Step::Service("ASUSSystemDiagnosis")]),
    },
    Tweak {
        id: "hp-analytics",
        group: Group::Privacy,
        name: "HP usage analytics",
        what: "An HP service that collects how the laptop is used and sends it to HP. OMEN Gaming Hub, fans and keys use other services and stay as they are.",
        gain: "Less is sent, and one background service less runs. No measurable FPS.",
        cost: "Some HP support pages know less about your laptop. An HP update may turn it on again; Tyto tells you then.",
        button: "Turn off service",
        restart: false,
        how: How::Steps(&[Step::Service("HpTouchpointAnalyticsService")]),
    },
    Tweak {
        id: "dell-data",
        group: Group::Privacy,
        name: "Dell Data Vault",
        what: "Three services that gather data for Dell SupportAssist all day. Alienware Command Center, fans and keys use other services and stay as they are.",
        gain: "Fewer services run in the background. Dell's own forum has reports of high processor use by them.",
        cost: "SupportAssist finds fewer faults by itself until you put this back.",
        button: "Turn off all three",
        restart: false,
        how: How::Steps(&[Step::Service("DDVDataCollector"), Step::Service("DDVRulesProcessor"), Step::Service("DDVCollectorSvcApi")]),
    },
    Tweak {
        id: "acer-program",
        group: Group::Privacy,
        name: "Acer improvement program",
        what: "A service that sends Acer how the laptop is used. PredatorSense, NitroSense, fans and keys use other services and stay as they are.",
        gain: "Less is sent, and one background service less runs. No measurable FPS.",
        cost: "Nothing you would notice.",
        button: "Turn off service",
        restart: false,
        how: How::Steps(&[Step::Service("UEIPSvc")]),
    },
    Tweak {
        id: "intel-program",
        group: Group::Privacy,
        name: "Intel improvement program",
        what: "Services that come with Intel's driver assistant and send Intel how the processor is used. Drivers are not affected.",
        gain: "Less is sent, and fewer services run in the background. No measurable FPS.",
        cost: "Nothing you would notice. Intel's own way is to uninstall its Computing Improvement Program, which works as well.",
        button: "Turn off services",
        restart: false,
        how: How::Steps(&[Step::Service("SystemUsageReportSvc_QUEENCREEK"), Step::Service("ESRV_SVC_QUEENCREEK"), Step::Service("USER_ESRV_SVC_QUEENCREEK")]),
    },
    Tweak {
        id: "ad-id",
        group: Group::Privacy,
        name: "Advertising ID and suggestions",
        what: "Windows gives apps a number to recognise you by, and uses what it knows for tips and ads.",
        gain: "Fewer ads made for you. No measurable FPS.",
        cost: "Ads and tips are less personal.",
        button: "Turn off",
        restart: false,
        how: How::Steps(&[
            Step::Number(false, r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo", "Enabled", 0),
            Step::Number(false, r"Software\Microsoft\Windows\CurrentVersion\Privacy", "TailoredExperiencesWithDiagnosticDataEnabled", 0),
        ]),
    },
];

pub fn find(id: &str) -> Option<&'static Tweak> {
    ALL.iter().find(|t| t.id == id)
}

const SERVICES: &str = r"SYSTEM\CurrentControlSet\Services\";
const DISABLED: u32 = 4;
fn root(machine: bool) -> HKEY {
    if machine {
        HKEY_LOCAL_MACHINE
    } else {
        HKEY_CURRENT_USER
    }
}
fn task_off(path: &str) -> Option<bool> {
    // The state is in the task's own file, which everybody may read.
    let b = std::fs::read(sys::env("WINDIR").join(r"System32\Tasks").join(path.trim_start_matches('\\'))).ok()?;
    let t = String::from_utf16_lossy(&b.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect::<Vec<_>>());
    let settings = &t[t.find("<Settings>")?..];
    Some(settings.contains("<Enabled>false</Enabled>"))
}
impl Step {
    fn machine(&self) -> bool {
        !matches!(self, Step::Number(false, ..))
    }
    /// Now, in the form undo needs. `None`: not on this computer, or not set.
    fn now(&self) -> Option<String> {
        match self {
            Step::Number(m, path, name, _) => sys::number(root(*m), path, name).map(|n| n.to_string()),
            Step::Task(p) => task_off(p).map(|off| if off { "off".into() } else { "on".into() }),
            Step::Service(s) => sys::number(HKEY_LOCAL_MACHINE, &format!("{SERVICES}{s}"), "Start").map(|n| n.to_string()),
        }
    }
    fn exists(&self) -> bool {
        matches!(self, Step::Number(..)) || self.now().is_some()
    }
    fn done(&self) -> bool {
        match self {
            Step::Number(.., want) => self.now() == Some(want.to_string()),
            Step::Task(_) => self.now().as_deref() == Some("off"),
            Step::Service(_) => self.now() == Some(DISABLED.to_string()),
        }
    }
    /// Goes to the wanted value, or back to `to`.
    fn go(&self, back: Option<Option<&str>>) -> bool {
        match self {
            Step::Number(m, path, name, want) => {
                let Some(k) = Key::create(root(*m), path) else { return false };
                match back {
                    None => k.set(name, REG_DWORD, &want.to_le_bytes()),
                    Some(Some(old)) => old.parse::<u32>().is_ok_and(|n| k.set(name, REG_DWORD, &n.to_le_bytes())),
                    Some(None) => k.remove(name) || k.number(name).is_none(),
                }
            }
            Step::Task(p) => {
                let on = back.is_some_and(|b| b == Some("on"));
                sys::run("schtasks.exe", &format!("/Change /TN \"{p}\" /{}", if on { "Enable" } else { "Disable" }))
            }
            Step::Service(s) => {
                let start = match back {
                    None => "disabled",
                    Some(Some("2")) => "auto",
                    Some(Some("3")) => "demand",
                    Some(Some("4")) => "disabled",
                    _ => return false,
                };
                let ok = sys::run("sc.exe", &format!("config {s} start= {start}"));
                sys::run("sc.exe", &format!("{} {s}", if start == "auto" { "start" } else { "stop" }));
                ok
            }
        }
    }
    fn place(&self) -> String {
        match self {
            Step::Number(_, p, n, _) => format!("{p}\\{n}"),
            Step::Task(p) | Step::Service(p) => p.to_string(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Now {
    /// Already as it should be, without Tyto.
    Already,
    /// Done by Tyto; can be put back.
    Ours,
    Open,
    /// Only the program that owns it knows.
    Look,
    /// Not on this computer.
    Absent,
}
impl Tweak {
    fn steps(&self) -> Vec<&Step> {
        match &self.how {
            How::Steps(s) => s.iter().filter(|s| s.exists()).collect(),
            How::Page(..) => vec![],
        }
    }
    pub fn feature(&self) -> String {
        format!("tweak:{}", self.id)
    }
    /// Whether it has a place on this laptop.
    fn fits(&self) -> bool {
        match self.id {
            // From the RTX 40 series on, frame generation does not work without the scheduling.
            "gpu-scheduling" => rig::here().nvidia() && !rig::here().makes_frames(),
            "nvidia-filters" => nvidia_app().is_file(),
            _ => true,
        }
    }
    pub fn now(&self, st: &serde_json::Value) -> Now {
        let ours = !state::originals(st, &self.feature()).is_empty();
        if !ours && !self.fits() {
            return Now::Absent;
        }
        if let How::Page(_, check) = &self.how {
            return match check() {
                Some(true) => Now::Already,
                Some(false) => Now::Open,
                None => Now::Look,
            };
        }
        let s = self.steps();
        match s.iter().all(|s| s.done()) {
            _ if s.is_empty() => Now::Absent,
            true if ours => Now::Ours,
            true => Now::Already,
            false => Now::Open,
        }
    }
    /// Whether Windows will ask for permission.
    pub fn asks(&self) -> bool {
        self.steps().iter().any(|s| s.machine())
    }
    pub fn apply(&self) -> bool {
        if let How::Page(at, _) = &self.how {
            return open(at);
        }
        let todo: Vec<_> = self.steps().into_iter().filter(|s| !s.done()).collect();
        let old: Vec<_> = todo.iter().map(|s| Original::new(&self.feature(), &s.place(), "", s.now())).collect();
        if !state::remember(&old) {
            return false;
        }
        let admin = todo.iter().any(|s| s.machine());
        for s in todo.iter().filter(|s| !s.machine()) {
            s.go(None);
        }
        if admin {
            elevate(&format!("--tweak {}", self.id));
        }
        // Forget what did not happen, or undo would promise something that is not there.
        let undone: Vec<_> = todo.iter().zip(old).filter(|(s, _)| !s.done()).map(|x| x.1).collect();
        if !undone.is_empty() {
            state::forget(&undone);
        }
        undone.is_empty()
    }
    pub fn undo(&self, st: &serde_json::Value) -> bool {
        let old = state::originals(st, &self.feature());
        let of = |s: &Step| old.iter().find(|o| o.place == s.place());
        let steps: Vec<_> = self.steps().into_iter().filter(|s| of(s).is_some()).collect();
        for s in steps.iter().filter(|s| !s.machine()) {
            s.go(Some(of(s).unwrap().data.as_deref()));
        }
        if steps.iter().any(|s| s.machine()) {
            elevate(&format!("--tweak-back {} {}", self.id, words(&self.steps(), &old)));
        }
        let back: Vec<_> = steps.iter().filter(|s| s.now() == of(s).unwrap().data).map(|s| of(s).unwrap().clone()).collect();
        state::forget(&back);
        back.len() == steps.len()
    }
}

/// What the admin copy goes back to: a word for every step it knows, also for those that were right from the start.
fn words(steps: &[&Step], old: &[Original]) -> String {
    let word = |s: &&&Step| old.iter().find(|o| o.place == s.place()).map_or(LEAVE.into(), |o| o.data.clone().unwrap_or("-".into()));
    steps.iter().filter(|s| s.machine()).map(|s| word(&s)).collect::<Vec<_>>().join(",")
}
const LEAVE: &str = "=";

/// The admin copy. It gets the name of a tweak and, to go back, plain old values; everything else is fixed in here.
pub fn elevated(id: &str, back: Option<&str>) -> i32 {
    let Some(t) = find(id) else { return 2 };
    let steps: Vec<_> = t.steps().into_iter().filter(|s| s.machine()).collect();
    let ok = match back {
        // One that fails does not keep the others from it.
        None => steps.iter().filter(|s| !s.done()).fold(true, |ok, s| s.go(None) && ok),
        Some(w) => {
            let words: Vec<_> = w.split(',').collect();
            words.len() == steps.len() && steps.iter().zip(words).filter(|x| x.1 != LEAVE).fold(true, |ok, (s, w)| s.go(Some(Some(w).filter(|w| *w != "-"))) && ok)
        }
    };
    !ok as i32
}

/// Runs this program as administrator and waits for it. False when the answer was no.
pub fn elevate(args: &str) -> bool {
    unsafe {
        let (file, args) = (HSTRING::from(sys::exe()), HSTRING::from(args));
        let mut i = SHELLEXECUTEINFOW { cbSize: size_of::<SHELLEXECUTEINFOW>() as u32, fMask: SEE_MASK_NOCLOSEPROCESS, lpVerb: w!("runas"), lpFile: PCWSTR(file.as_ptr()), lpParameters: PCWSTR(args.as_ptr()), nShow: SW_HIDE.0, ..Default::default() };
        if ShellExecuteExW(&mut i).is_err() || i.hProcess.is_invalid() {
            return false;
        }
        let h = sys::Handle(i.hProcess);
        WaitForSingleObject(h.0, INFINITE);
        let mut code = 1;
        GetExitCodeProcess(h.0, &mut code).is_ok() && code == 0
    }
}
fn nvidia_app() -> std::path::PathBuf {
    sys::env("ProgramFiles").join(r"NVIDIA Corporation\NVIDIA App\CEF\NVIDIA App.exe")
}
/// Opens a page or program that owns a setting.
pub fn open(at: &str) -> bool {
    sys::open(&if at == "nvidia-app" { nvidia_app().to_string_lossy().into_owned() } else { at.into() })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_tweak_explains_itself() {
        for t in ALL {
            assert!(!t.what.is_empty() && !t.gain.is_empty() && !t.cost.is_empty() && t.button.len() < 24, "{}", t.id);
            assert!(ALL.iter().filter(|o| o.id == t.id).count() == 1);
            assert!(t.id.bytes().all(|c| c.is_ascii_lowercase() || c == b'-'));
        }
    }
    #[test]
    fn the_admin_copy_only_knows_its_own() {
        assert_eq!(elevated("format-c", None), 2);
        assert_eq!(elevated("usage-reports", Some("on")), 1, "a wrong number of values changes nothing");
    }
    #[test]
    fn what_was_right_before_is_left_alone_on_the_way_back() {
        let (a, b, c) = (Step::Task("a"), Step::Number(true, "b", "n", 1), Step::Service("c"));
        let old = [Original::new("t", "a", "", Some("on".into())), Original::new("t", "b\\n", "", None)];
        assert_eq!(words(&[&a, &b, &c], &old), "on,-,=");
        assert_eq!(words(&[&Step::Number(false, "u", "n", 1), &c], &old), "=", "only what needs an administrator");
    }
    #[test]
    fn a_value_goes_there_and_back() {
        let s = Step::Number(false, r"Software\TytoTest", "Value", 7);
        assert_eq!(s.now(), None);
        assert!(s.go(None) && s.done());
        assert!(s.go(Some(Some("3"))));
        assert_eq!(s.now().as_deref(), Some("3"));
        assert!(s.go(Some(None)));
        assert_eq!(s.now(), None);
        unsafe {
            let _ = RegDeleteKeyW(HKEY_CURRENT_USER, w!(r"Software\TytoTest"));
        }
    }
}
