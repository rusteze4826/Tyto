//! What the panel shows. Every page is one function that runs twice: once to find out how tall things are and where they
//! can be clicked, once to paint. Whatever changes something says what you get and what it costs before you click it.
use crate::gpu::{self, App, Wait};
use crate::health::{self, Fix, Issue};
use crate::sorter::{Kind, Sorter};
use crate::startup::Item;
use crate::tweaks::{self, Group, Now, Tweak};
use crate::ui::{mark, size, Act, Base, Ui, GAP, IN, PAD};
use crate::wish::{self, Dial};
use crate::{cards, fault, names, restart, rig, setup, startup, state, sys, update, watch};
use serde_json::Value;
use smooth_compose::*;
use smooth_shapes::color::{rgb, Color};
use smooth_shapes::rect;
use std::ops::{Deref, DerefMut};
use windows::Win32::System::Registry::HKEY_CURRENT_USER;
use windows::Win32::System::Shutdown::*;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Performance,
    Apps,
    Games,
    Windows,
    Desktop,
    Music,
    Look,
    Timing,
    Behaviour,
    General,
    Startup,
    Files,
    Laptop,
    Setup,
}
impl Page {
    /// The ones with a name at the top. The others belong to one of these.
    pub const ALL: [Page; 4] = [Page::Performance, Page::Desktop, Page::Music, Page::General];
    #[allow(dead_code)]
    pub const EVERY: [Page; 14] = [Page::Performance, Page::Apps, Page::Games, Page::Windows, Page::Desktop, Page::Music, Page::Look, Page::Timing, Page::Behaviour, Page::General, Page::Startup, Page::Files, Page::Laptop, Page::Setup];
    pub fn name(self) -> &'static str {
        ["Performance", "Apps", "Games", "Windows settings", "Desktop", "Music", "Look and motion", "Timing", "Behaviour", "General", "Programs at startup", "Old files", "This laptop", "Setup"][self as usize]
    }
    pub fn parent(self) -> Option<Page> {
        match self {
            Page::Apps | Page::Games | Page::Windows => Some(Page::Performance),
            Page::Look | Page::Timing | Page::Behaviour => Some(Page::Music),
            Page::Startup | Page::Files | Page::Laptop => Some(Page::General),
            _ => None,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Switch {
    Auto,
    Quiet,
    Record,
    WithWindows,
    First,
    Desktop,
    Glow,
    Edges,
    Genre,
    Strip,
    Player,
    Centre,
    Updates,
    Main,
    Shy,
    Plugged,
    Keys,
    Rgb,
    Vinyl,
    Card,
}
#[derive(Clone)]
pub enum Job {
    Free(bool),
    WithWindows(bool),
    Desk,
    Tweak(&'static str),
    TweakBack(&'static str),
    Startup(Item, bool),
    Clean(bool),
    /// Closes programs and opens them again; the word is what shows as busy.
    Restart(Vec<(u32, String)>, String),
    /// Leaves something the way it is.
    Keep(String),
    Recover,
    Forget,
    SignOut,
    UndoAll,
    Fetch,
    /// Installs Smooth, or opens it.
    Smooth(bool),
    Setup(setup::Step),
}
impl Job {
    /// What shows as busy meanwhile.
    pub fn id(&self) -> String {
        match self {
            Job::Free(_) => "Auto".into(),
            Job::WithWindows(_) => "WithWindows".into(),
            Job::Desk => "Desk".into(),
            Job::Tweak(id) | Job::TweakBack(id) => id.to_string(),
            Job::Startup(i, _) => format!("start:{}", i.name),
            Job::Clean(s) => clean_id(*s).into(),
            Job::Restart(_, id) | Job::Keep(id) => id.clone(),
            Job::Recover => "state".into(),
            Job::Forget => "fault".into(),
            Job::SignOut => "sign-out".into(),
            Job::UndoAll => "undo".into(),
            Job::Fetch => "fetch".into(),
            Job::Smooth(_) => "smooth".into(),
            Job::Setup(s) => s.id().into(),
        }
    }
}
fn clean_id(shaders: bool) -> &'static str {
    ["temp", "shaders"][shaders as usize]
}
/// What only these pages can do.
#[derive(Clone)]
pub enum Own {
    /// Which chip a program gets.
    Rule(String, u32),
}
/// What the other threads send back.
pub enum News {
    Memory(Option<gpu::Card>, f64, Vec<App>, Vec<Issue>),
    Rules(Vec<App>),
    Startup(Vec<Item>),
    Old(u64, u64),
    Laptop(Vec<(&'static str, String)>, bool),
}
pub struct Model {
    base: Base,
    pub ready: bool,
    pub card: Option<gpu::Card>,
    pub used: f64,
    pub apps: Vec<App>,
    /// What needs fixing; `None` until it is known.
    pub wrong: Option<Vec<Issue>>,
    /// Programs without a rule start on the chip in the processor.
    pub auto: bool,
    pub rules: Option<Vec<App>>,
    pub startup: Option<Vec<Item>>,
    pub old: Option<(u64, u64)>,
    /// What this laptop is made of, and whether half of its memory's speed lies idle.
    laptop: Option<(Vec<(&'static str, String)>, bool)>,
    tweaks: Vec<(&'static Tweak, Now)>,
    /// There is a Smooth that opens with Windows.
    smooth_opens: bool,
}
impl Deref for Model {
    type Target = Base;
    fn deref(&self) -> &Base {
        &self.base
    }
}
impl DerefMut for Model {
    fn deref_mut(&mut self) -> &mut Base {
        &mut self.base
    }
}
impl Model {
    pub fn new(page: Page) -> Model {
        let mut m = Model { base: Base::new(page), ready: false, card: None, used: 0.0, apps: vec![], wrong: None, auto: false, rules: None, startup: None, old: None, laptop: None, tweaks: vec![], smooth_opens: false };
        if page != Page::Setup {
            m.refresh();
        }
        m
    }
    /// The parts that take no time to read.
    pub fn refresh(&mut self) {
        self.base.refresh();
        if self.page == Page::Setup {
            return;
        }
        self.auto = gpu::settled(&self.st);
        self.smooth_opens = startup::has_smooth();
        self.tweaks = tweaks::ALL.iter().map(|t| (t, t.now(&self.base.st))).filter(|t| t.1 != Now::Absent).collect();
        // What can still be done comes first.
        self.tweaks.sort_by_key(|t| [Now::Open, Now::Look, Now::Ours, Now::Already].iter().position(|n| *n == t.1));
    }
    pub fn take(&mut self, n: News) {
        match n {
            News::Memory(card, used, apps, found) => {
                (self.card, self.used, self.apps, self.wrong, self.ready) = (card, used, apps, Some(found), true);
                // The watcher may have finished something meanwhile.
                self.st = state::read();
                self.auto = gpu::settled(&self.st);
            }
            News::Rules(all) => self.rules = Some(all),
            News::Startup(all) => self.startup = Some(all),
            News::Old(a, b) => self.old = Some((a, b)),
            News::Laptop(all, half) => self.laptop = Some((all, half)),
        }
    }
    /// Does what is quick, or returns what takes longer.
    pub fn set(&mut self, s: Switch, on: bool) -> Option<Job> {
        match s {
            Switch::Auto => return Some(Job::Free(on)),
            Switch::WithWindows => return Some(Job::WithWindows(on)),
            Switch::First => {
                startup::smooth_first(on);
            }
            _ if cards::keep(s, on) => {}
            _ => {
                state::set(match s { Switch::Quiet => "GameMode", Switch::Desktop => "DesktopIcons", _ => "AutoRecord" }, on);
                watch::tell(watch::RELOAD);
            }
        }
        self.refresh();
        None
    }
    pub fn own(&mut self, Own::Rule(key, rule): Own) {
        gpu::choose(&key, rule);
        for a in self.rules.iter_mut().flatten().chain(&mut self.apps).filter(|a| a.key.eq_ignore_ascii_case(&key)) {
            a.rule = rule;
        }
        watch::tell(watch::RELOAD);
    }
    pub fn report(&self) -> String {
        fault::report(&self.wrong.iter().flatten().map(|i| i.id.as_str()).collect::<Vec<_>>())
    }
    pub fn status(&self, pal: &smooth_shapes::color::Palette) -> Option<(String, Color)> {
        if self.page == Page::Setup {
            return None;
        }
        let w = self.wrong.as_ref()?;
        Some(match w.len() {
            0 => ("All good".into(), pal.good),
            n => (format!("{n} to fix"), if w.iter().all(|i| health::about_desk(&i.id)) { pal.warn } else { pal.bad }),
        })
    }
}

// ---- What is read, away from the window ----
/// Tells news, and which pictures of programs go with them.
pub type Send<'a> = &'a dyn Fn(News, Vec<String>);
/// Again and again while the page is open; `every` page has the state of things above it once.
pub fn often(page: Page) -> bool {
    page == Page::Performance
}
pub fn read_now(send: Send) {
    let (card, st) = (gpu::card(), state::read());
    let (used, apps) = card.as_ref().map_or((0.0, vec![]), |c| (gpu::used(c), gpu::on_card(c, &Sorter::new(&st), &st)));
    let found = health::issues(&st, card.as_ref(), &apps);
    let keys = apps.iter().flat_map(|a| [a.key.clone(), a.home.0.clone()]).collect::<std::collections::BTreeSet<_>>().into_iter().filter(|k| !k.is_empty()).collect();
    send(News::Memory(card, used, apps, found), keys);
}
/// What a page needs is read when it is first looked at.
pub fn read_page(page: Page, send: Send) {
    match page {
        Page::Apps => {
            let all = ruled();
            let keys = all.iter().map(|a| a.key.clone()).collect();
            send(News::Rules(all), keys);
        }
        Page::Laptop => {
            let (all, half) = laptop();
            send(News::Laptop(all, half), vec![]);
        }
        Page::Startup => {
            let all = startup::list();
            let keys = all.iter().filter_map(|i| i.target.clone()).collect();
            send(News::Startup(all), keys);
        }
        Page::Files => send(News::Old(startup::old(&startup::temp(), 7).1, startup::old(&startup::shaders(), 60).1), vec![]),
        _ => {}
    }
}
/// What is in this laptop, as far as it matters for games; and whether a second memory module is missing.
pub fn laptop() -> (Vec<(&'static str, String)>, bool) {
    let (r, mem) = (rig::here(), rig::Memory::read());
    let mut all = vec![];
    let model = if r.model.to_lowercase().starts_with(&r.maker.name.to_lowercase()) { r.model.clone() } else { format!("{} {}", r.maker.name, r.model).trim().to_string() };
    // Some say it twice.
    let model = model.split('_').next().unwrap_or_default().to_string();
    if !model.is_empty() {
        all.push(("Laptop", model));
    }
    all.push(("Processor", r.cpu.replace("(R)", "").replace("(TM)", "").replace(" CPU", "").split(" @").next().unwrap_or_default().split(" with ").next().unwrap_or_default().trim().to_string()));
    if let Some(c) = &r.card {
        let gb = (c.mb / 1024.0).ceil();
        all.push(("Graphics card", format!("{}, {gb:.0} GB", c.name.trim_start_matches("NVIDIA ").trim_end_matches(" Laptop GPU"))));
    }
    if let Some(c) = &r.inner {
        all.push(("In the processor", c.name.replace("(R)", "").replace("(TM)", "")));
    }
    all.push(("Memory", mem.text()));
    let screens: Vec<String> = rig::screens().iter().map(|s| format!("{} \u{d7} {}, {} Hz", s.size.0, s.size.1, s.hz)).collect();
    all.push((if screens.len() == 1 { "Screen" } else { "Screens" }, screens.join("\n")));
    if let (Some(c), Some(i)) = (&r.card, &r.inner) {
        all.push(("Screen runs on", match (c.screen, i.screen) { (true, true) => format!("{} and {}", r.high(), r.low()), (true, false) => r.high().into(), _ => r.low().into() }));
    }
    all.push(("Power mode", rig::mode()));
    (all, mem.half())
}
fn short(c: &rig::Chip) -> &str {
    c.name.trim_start_matches("NVIDIA ").trim_end_matches(" Laptop GPU")
}
/// Before installing: how far it suits this computer.
pub fn fits() -> Option<String> {
    let r = rig::here();
    Some(match (&r.card, r.choice()) {
        (Some(c), true) => format!("Found a {} with {:.0} GB and {} graphics in the processor. Everything in Tyto works here.", short(c), (c.mb / 1024.0).ceil(), r.low()),
        (Some(c), false) => format!("Found a {}, but no second graphics chip to move apps to. {} Everything else works as it is.", short(c), r.both()),
        _ => "Found no graphics card of its own here, so there is no video memory to free. Everything else in Tyto works.".into(),
    })
}
pub const BACK: Option<&str> = Some("Graphics choices, the driver's default, Windows settings and startup programs go back to how they were before Tyto. Windows may ask for permission.");
pub fn put_back() {
    perform(Job::UndoAll);
}

/// Returns what to tell when it did not go as asked.
pub fn perform(j: Job) -> Option<String> {
    let told = |ok: bool, t: &str| (!ok).then(|| t.to_string());
    let low = rig::here().low();
    match j {
        Job::Free(true) => told(gpu::free(true), "The NVIDIA driver did not accept the change. Programs with a rule still move."),
        Job::Free(false) => told(gpu::undo(), &format!("The NVIDIA driver did not answer, so its default is still {low}. Try again in a moment.")),
        Job::WithWindows(on) => {
            startup::with_windows(on);
            None
        }
        Job::Desk => {
            health::repair_desk();
            None
        }
        Job::Restart(who, _) => {
            let (back, left) = restart::all(&who);
            let done = if back == 1 { "1 app has closed and opened again.".into() } else { format!("{back} apps have closed and opened again.") };
            match left.as_slice() {
                [] => None,
                l => Some(format!("{}{} did not close and open by itself. Quit it yourself; it starts on {low} the next time.", if back > 0 { done + " " } else { String::new() }, l.join(", "))),
            }
        }
        Job::Keep(id) => {
            health::keep(&id);
            None
        }
        Job::Forget => {
            fault::clear();
            None
        }
        Job::Recover => told(state::recover(), "There is no good copy either. Close Tyto, delete state.json in its data folder, and set it up again."),
        Job::Tweak(id) => told(tweaks::find(id)?.apply(), "Nothing was changed. Windows needs your permission for this one."),
        Job::TweakBack(id) => told(tweaks::find(id)?.undo(&state::read()), "Not everything could be put back. Windows needs your permission for this one."),
        Job::Startup(i, on) => told(startup::switch(&i, on), "Nothing was changed. Windows needs your permission for this one."),
        Job::Clean(shaders) => {
            let (d, days) = if shaders { (startup::shaders(), 60) } else { (startup::temp(), 7) };
            Some(format!("{} cleared. Files in use were left alone.", size(startup::delete(&startup::old(&d, days).0) as f64 / 1048576.0)))
        }
        Job::SignOut => {
            let ok = unsafe { ExitWindowsEx(EWX_LOGOFF, SHTDN_REASON_MAJOR_OTHER) }.is_ok();
            told(ok, "Windows did not sign out. Do it from the Start menu.")
        }
        Job::UndoAll => {
            let st = state::read();
            let mut ok = gpu::undo();
            for t in tweaks::ALL.iter().filter(|t| t.now(&st) == Now::Ours) {
                ok &= t.undo(&st);
            }
            ok &= startup::undo();
            // Smooth is on its own list again.
            state::set(startup::FIRST, false);
            // The desktop icons are back as soon as the wheel is gone.
            state::set("DesktopIcons", false);
            cards::undo();
            watch::tell(watch::RELOAD);
            Some(if ok { "Everything is back to how it was." } else { "Some things could not be put back. Try again and allow the change when Windows asks." }.into())
        }
        Job::Fetch => Some(update::fetch()),
        Job::Smooth(install) => cards::do_smooth(install),
        Job::Setup(s) => setup::perform(s),
    }
}

pub fn body(ui: &mut Ui, m: &Model) {
    ui.back(m.page);
    if let Some(n) = &m.note {
        ui.card(|ui| {
            let h = ui.para(n, ui.x + IN, ui.y + 12.0, ui.w - 2.0 * IN, 12.5, 400, ui.pal.text);
            ui.y += h + 24.0;
        });
    }
    // On the first page it comes after what is wrong.
    if m.page == Page::General {
        update_card(ui, m);
    }
    match m.page {
        Page::Performance => memory(ui, m),
        Page::Apps => apps(ui, m),
        Page::Games => games(ui, m),
        Page::Windows => windows(ui, m),
        Page::Desktop => desktop(ui, m),
        Page::Music => cards::music(ui, m),
        Page::Look => cards::look(ui, m),
        Page::Timing => cards::timing(ui, m),
        Page::Behaviour => cards::behaviour(ui, m),
        Page::General => general(ui, m),
        Page::Startup => programs(ui, m),
        Page::Files => old_files(ui, m),
        Page::Laptop => this_laptop(ui, m),
        Page::Setup => setup::page(ui, m),
    }
    ui.y += PAD - GAP;
}
/// What needs fixing, each with its way out. Nothing is shown when there is nothing to do.
fn fixes(ui: &mut Ui, m: &Model) {
    for i in m.wrong.iter().flatten() {
        ui.card(|ui| {
            let (x, w) = (ui.x + IN, ui.w - 2.0 * IN);
            ui.y += 12.0;
            ui.fill(rect(x, ui.y + 5.0, 8.0, 8.0), 4.0, if crate::health::about_desk(&i.id) { ui.pal.warn } else { ui.pal.bad });
            ui.y += ui.para(&i.title, x + 16.0, ui.y, w - 16.0, 13.5, 600, ui.pal.text).max(18.0) + 3.0;
            ui.y += ui.para(&i.text, x, ui.y, w, 12.0, 400, ui.pal.dim) + 10.0;
            let job = match &i.fix {
                Fix::None => {
                    ui.y += 2.0;
                    return;
                }
                Fix::Restart(who) => {
                    ui.careful(m, "restart", i.button, "Save your work in these apps first. An app that does not want to close is left alone.", "Restart now", Job::Restart(who.clone(), "restart".into()));
                    ui.y += IN;
                    return;
                }
                Fix::Driver => Job::Free(true),
                Fix::Tweak(id) => Job::Tweak(id),
                Fix::Startup => Job::WithWindows(true),
                Fix::State => Job::Recover,
                Fix::Desk => Job::Desk,
                Fix::Fault => Job::Forget,
            };
            if m.is_busy(&job.id()) || m.is_busy(&i.id) {
                ui.button("One moment", x, false, None);
            } else {
                let x = ui.button(i.button, x, true, Some(Act::Do(job)));
                if i.keep {
                    ui.button("Leave it", x, false, Some(Act::Do(Job::Keep(i.id.clone()))));
                }
            }
            ui.y += 32.0 + IN;
        });
    }
}

fn update_card(ui: &mut Ui, m: &Model) {
    if m.wrong.as_ref().is_some_and(|w| !w.is_empty()) {
        cards::report(ui, m);
    }
}
// ---- Memory: the chips around the graphics card ----
fn ways(ui: &mut Ui, m: &Model) {
    ui.card(|ui| {
        if rig::here().card.is_some() {
            ui.link(Page::Apps, "Which graphics chip each one uses", "");
        }
        let runs = state::list(&m.st, "Runs").len();
        ui.link(Page::Games, "Quiet background, recordings", &if runs > 0 { format!("{runs} recorded") } else { String::new() });
        let open = m.tweaks.iter().filter(|t| t.1 == Now::Open).count();
        ui.link(Page::Windows, "For games and for privacy", &if open > 0 { format!("{open} to look at") } else { String::new() });
    });
}
fn memory(ui: &mut Ui, m: &Model) {
    let r = rig::here();
    let (low, high) = (r.low(), r.high());
    fixes(ui, m);
    update_card(ui, m);
    if !m.ready || m.card.is_none() {
        ways(ui, m);
    }
    let Some(card) = m.card.filter(|_| m.ready) else {
        if !m.ready {
            ui.say("Reading the card");
            ui.y += 60.0;
        } else if !m.st["Card"].is_string() {
            ui.card(|ui| {
                ui.y += 12.0;
                ui.y += ui.para("No graphics card of its own", ui.x + IN, ui.y, ui.w - 2.0 * IN, 13.5, 600, ui.pal.text) + 5.0;
                ui.y += ui.para("This computer draws with the chip in its processor, so there is no video memory to keep free. The other pages work as they do everywhere.", ui.x + IN, ui.y, ui.w - 2.0 * IN, 12.0, 400, ui.pal.dim) + 14.0;
            });
        }
        return;
    };
    let total = card.total();
    let kept = total - card.usable;
    ui.card(|ui| {
        let (x, w) = (ui.x + IN, ui.w - 2.0 * IN);
        let free = format!("{:.1} GB", (card.usable - m.used).max(0.0) / 1024.0);
        ui.line(&free, rect(x, ui.y + 10.0, w, 40.0), 30.0, 600, ui.pal.text, Align::Left);
        let after = x + ui.width(&free, 30.0, 600) + 8.0;
        ui.line(&format!("free of {:.0} GB on the {high}", total / 1024.0), rect(after, ui.y + 21.0, w - after + x, 24.0), 13.0, 400, ui.pal.dim, Align::Left);
        // Each chip holds one gigabyte, or two where there are very many; the last one ends with what the driver keeps.
        let (n, each) = chips_for(total);
        let (gap, rim) = if n > 10 { (4.0, 3.0) } else { (6.0, 4.0) };
        let rows = rect(x, ui.y + 60.0, w, 44.0).columns(n, gap);
        for (i, r) in rows.iter().enumerate() {
            ui.fill(*r, 5.0, ui.pal.track);
            let die = r.inset(rim, rim);
            ui.chips.push((die, ((m.used - i as f64 * each) / each).clamp(0.0, 1.0) as f32));
            if i + 1 == n {
                ui.fill(rect(die.x, die.y, die.w, die.h * (kept / each).clamp(0.0, 1.0) as f32), 0.0, ui.pal.faint);
            }
        }
        let y = ui.y + 112.0;
        let key = |x: f32, c: Color, t: String| {
            ui.fill(rect(x, y + 4.0, 8.0, 8.0), 2.0, c);
            ui.line(&t, rect(x + 14.0, y, w, 16.0), 12.0, 400, ui.pal.dim, Align::Left);
            x + 14.0 + ui.width(&t, 12.0, 400) + 16.0
        };
        let x2 = key(x, ui.pal.accent, format!("{} in use", size(m.used)));
        if kept > 1.0 {
            key(x2, ui.pal.faint, format!("{} the driver always keeps", size(kept)));
        }
        ui.y += 142.0;
    });
    if card.two {
        ui.card(|ui| {
            let what = format!("Leaves the memory of the {high} to games and 3D programs. Apps that draw heavily get a little slower; give those the {high} back under Apps.");
            ui.choice(m, Switch::Auto, &format!("Start everything else on {low}"), &what, m.auto);
            if card.screen {
                let own: f64 = m.apps.iter().filter(|a| a.key.is_empty()).map(|a| a.mb).sum();
                let holds = if own >= 1.0 { format!("{} there", size(own)) } else { "some of its memory".into() };
                let end = if card.alone { format!("If it is a monitor, that ends when you unplug it. If it is the laptop's own screen: {}", r.both()) } else { "That ends when you unplug the monitor.".into() };
                ui.y += ui.para(&format!("Your screen runs on the {high} right now, so Windows itself holds {holds}. Apps still move. {end}"), ui.x + IN, ui.y, ui.w - 2.0 * IN, 12.0, 400, ui.pal.text) + 14.0;
            }
        });
    } else {
        ui.card(|ui| {
            let kept = if m.auto { " Your choice is kept and counts again as soon as both are on." } else { "" };
            ui.denied(&format!("Start everything else on {low}"), &format!("Not possible now: only the {high} is switched on, so apps have no other chip to start on and share its memory with your games. That mode is the fastest for games. {} Some laptops only have the card.{kept}", r.both()));
        });
    }
    ways(ui, m);
    if m.auto && !state::on(&m.st, "OpenWithWindows") {
        ui.card(|ui| {
            let x = ui.x + IN;
            ui.line("Get told when an update undoes this", rect(x, ui.y + 12.0, ui.w - 2.0 * IN, 20.0), 13.5, 600, ui.pal.text, Align::Left);
            ui.y += 33.0;
            ui.y += ui.para("Tyto can only look while it runs. Opening with Windows takes 2 MB of memory and no processor time between checks.", x, ui.y, ui.w - 2.0 * IN, 12.0, 400, ui.pal.dim) + 10.0;
            if m.is_busy("WithWindows") {
                ui.button("One moment", x, false, None);
            } else {
                ui.button("Open with Windows", x, false, Some(Act::Do(Job::WithWindows(true))));
            }
            ui.y += 32.0 + IN;
        });
    }
    let rows = gpu::rows(&m.apps);
    let parts: f64 = rows.iter().filter(|a| a.wait == Wait::SignIn).map(|a| a.mb).sum();
    if parts > 20.0 && card.two {
        ui.card(|ui| {
            ui.y += 12.0;
            let t = format!("Parts of Windows such as the Start menu still hold {}. Only signing out and in again moves them, and it moves every other app as well.", size(parts));
            ui.y += ui.para(&t, ui.x + IN, ui.y, ui.w - 2.0 * IN, 12.0, 400, ui.pal.dim) + 10.0;
            ui.careful(m, "sign-out", "Sign out", "Save your work first. Signing out closes every open program.", "Sign out now", Job::SignOut);
            ui.y += IN;
        });
    }
    if !rows.is_empty() {
        ui.heading(&format!("On the {high} now"));
        ui.card(|ui| {
            ui.y += 4.0;
            for a in rows.iter().filter(|a| a.mb >= 1.0) {
                let id = format!("restart:{}", a.key);
                let sub = match a.wait {
                    _ if a.key.is_empty() => "Window manager and system".into(),
                    _ if m.is_busy(&id) => "Closing and opening".into(),
                    _ if !card.two => "Uses the only chip there is".into(),
                    Wait::Restart => format!("Click to restart it on {low}"),
                    Wait::SignIn => "Moves when you sign in again".into(),
                    Wait::Own => format!("Set to {low}, uses the {high} anyway"),
                    Wait::No if a.rule == gpu::HIGH || matches!(a.kind, Kind::Game | Kind::Creative) => format!("Keeps the {high}"),
                    Wait::No => format!("Starts on the {high}"),
                };
                let r = ui.app(m, &a.key, &a.name, &sub, 64.0);
                ui.line(&size(a.mb), rect(r.right() - IN - 64.0, r.y, 64.0, r.h), 13.0, 400, ui.pal.text, Align::Right);
                ui.y += 48.0;
                if a.wait == Wait::Restart && card.two && !m.is_busy(&id) {
                    if m.asks(&id) {
                        ui.hit(r, 12.0, Act::Cancel);
                        ui.y += 2.0;
                        let who = a.roots.iter().map(|p| (*p, a.name.clone())).collect();
                        ui.careful(m, &id, "", &format!("Save your work in {} first. It closes and opens again.", a.name), "Restart it", Job::Restart(who, id.clone()));
                        ui.y += IN;
                    } else {
                        ui.hit(r, 12.0, Act::Ask(id));
                    }
                }
            }
            ui.y += 4.0;
        });
    }
}
/// How many chips stand for this much memory, and how much each holds.
fn chips_for(total: f64) -> (usize, f64) {
    let each = if total > 16.0 * 1024.0 { 2048.0 } else { 1024.0 };
    ((total / each).round().max(1.0) as usize, each)
}
// ---- Apps: which chip ----
/// Every program on Windows' list that is still there.
pub fn ruled() -> Vec<App> {
    let sorter = Sorter::new(&state::read());
    let Some(k) = sys::Key::open(HKEY_CURRENT_USER, gpu::RULES) else { return vec![] };
    let mut seen = std::collections::HashSet::new();
    let mut out: Vec<App> = k
        .names()
        .into_iter()
        .filter(|n| if n.contains('\\') { std::path::Path::new(n).is_file() } else { n.contains('!') })
        .filter_map(|n| Some((gpu::parse(&k.text(&n)?), n)).filter(|x| x.0 != 0))
        .map(|(rule, key)| App { name: names::of_process(&key, &key), kind: sorter.kind(&key, None, 0.0), key, mb: 0.0, rule, home: Default::default(), roots: vec![], wait: Wait::No })
        .filter(|a| a.kind != Kind::Helper && seen.insert((a.name.to_lowercase(), a.rule)))
        .collect();
    out.sort_by_key(|a| a.name.to_lowercase());
    out
}
fn chip_rows(ui: &mut Ui, m: &Model, all: &[&App]) {
    let names = [(rig::here().low(), gpu::LOW), (rig::here().high(), gpu::HIGH)];
    ui.card(|ui| {
        ui.y += 4.0;
        for a in all {
            let sub = match a.kind {
                Kind::Game => "Game",
                Kind::Creative => "3D or video program",
                _ => "App",
            };
            let r = ui.app(m, &a.key, &a.name, sub, 122.0);
            let well = rect(r.right() - IN - 114.0, r.y + 10.0, 114.0, 28.0);
            ui.fill(well, 10.0, ui.pal.well);
            for (c, (name, rule)) in well.inset(2.0, 2.0).columns(2, 0.0).into_iter().zip(names) {
                let on = a.rule == rule;
                if on {
                    ui.fill(c, 8.0, ui.pal.raised);
                    ui.fill(mark(c), 1.25, ui.pal.accent);
                }
                ui.line(name, c, 12.0, if on { 600 } else { 400 }, if on { ui.pal.text } else { ui.pal.dim }, Align::Center);
                if !on {
                    ui.hit(c, 8.0, Act::Own(Own::Rule(a.key.clone(), rule)));
                }
            }
            ui.y += 48.0;
        }
        ui.y += 4.0;
    });
}
fn apps(ui: &mut Ui, m: &Model) {
    let r = rig::here();
    if r.card.is_none() {
        return ui.say("This computer draws everything with the chip in its processor, so there is nothing to choose.");
    }
    if !r.choice() {
        ui.say("Only one graphics chip is switched on, so all programs run on that. What you choose here counts as soon as there are two again.");
    } else {
        ui.say(&format!("{} leaves video memory to your games and uses less power. {} is faster in games, 3D and video work. A change counts the next time the program starts.", r.low(), r.high()));
    }
    let Some(rules) = &m.rules else {
        ui.say("Reading the list");
        ui.y += 60.0;
        return;
    };
    let known = |a: &&App| !rules.iter().any(|r| r.key.eq_ignore_ascii_case(&a.key));
    let mut new: Vec<&App> = m.apps.iter().filter(|a| a.rule == 0 && !a.key.is_empty() && !matches!(a.kind, Kind::System | Kind::Helper)).filter(known).collect();
    // Web views run in several programs, but follow one rule.
    let mut had = std::collections::HashSet::new();
    new.retain(|a| had.insert(a.key.to_lowercase()));
    let (games, rest): (Vec<&App>, Vec<&App>) = rules.iter().partition(|a| matches!(a.kind, Kind::Game | Kind::Creative));
    for (name, list) in [("Running, not decided yet", new), ("Apps", rest), ("Games, 3D and video", games)] {
        if !list.is_empty() {
            ui.heading(name);
            chip_rows(ui, m, &list);
        }
    }
}

// ---- Games ----
/// The makers' names for how fast a laptop runs, quiet ones first, each always in its colour. Others come after them.
const MODES: [(&str, Color); 3] = [("Performance", rgb(0xE8661B)), ("Turbo", rgb(0x3987E5)), ("Manual", rgb(0x15A383))];
const OTHERS: [Color; 3] = [rgb(0x9085E9), rgb(0xC98500), rgb(0xD55181)];
/// All modes that were ever recorded, in the order they are shown in, with their colours.
fn modes(st: &Value) -> Vec<(String, Color)> {
    let mut out: Vec<(String, Color)> = MODES.iter().map(|m| (m.0.to_string(), m.1)).collect();
    let mut more: Vec<&str> = state::list(st, "Runs").iter().filter_map(|r| r["Mode"].as_str()).filter(|n| !["", "Unknown"].contains(n) && !MODES.iter().any(|m| m.0 == *n)).collect();
    more.sort_unstable();
    more.dedup();
    out.extend(more.into_iter().enumerate().map(|(i, n)| (n.to_string(), OTHERS[i.min(2)])));
    out
}
fn number(v: &Value) -> f64 {
    v.as_f64().or_else(|| v.as_str()?.parse().ok()).unwrap_or(0.0)
}
/// Average result per mode, for everything that was measured in more than one.
fn compared(st: &Value) -> Vec<(String, &'static str, Vec<(usize, f64)>)> {
    let (runs, modes) = (state::list(st, "Runs"), modes(st));
    let mut out: Vec<(String, &'static str, Vec<(usize, f64)>)> = vec![];
    for r in runs {
        let game = r["Game"].as_str().unwrap_or_default();
        if out.iter().any(|o| o.0 == game) {
            continue;
        }
        let (key, unit) = if number(&r["AverageFps"]) > 0.0 { ("AverageFps", "FPS") } else { ("Score", "points") };
        let bars: Vec<_> = modes
            .iter()
            .enumerate()
            .filter_map(|(i, mode)| {
                let all: Vec<f64> = runs.iter().filter(|x| x["Game"] == game && x["Mode"] == mode.0.as_str()).map(|x| number(&x[key])).filter(|n| *n > 0.0).collect();
                (!all.is_empty()).then(|| (i, all.iter().sum::<f64>() / all.len() as f64))
            })
            .collect();
        if bars.len() > 1 {
            out.push((game.into(), unit, bars));
        }
    }
    out
}
/// Two columns of a recording, thinned to what fits on the screen.
fn curves(file: &str) -> Option<[Vec<f32>; 2]> {
    let t = std::fs::read_to_string(file).ok()?;
    let mut lines = t.lines();
    let head: Vec<&str> = lines.next()?.split(',').collect();
    let col = ["gpu_mhz", "gpu_c"].map(|n| head.iter().position(|h| *h == n));
    let rows: Vec<[f32; 2]> = lines.filter_map(|l| {
        let c: Vec<&str> = l.split(',').collect();
        Some([c.get(col[0]?)?.parse().ok()?, c.get(col[1]?)?.parse().ok()?])
    }).collect();
    let n = rows.len().div_ceil(120).max(1);
    (rows.len() > 2).then(|| [0, 1].map(|i| rows.chunks(n).map(|c| c.iter().map(|r| r[i]).sum::<f32>() / c.len() as f32).collect()))
}
fn games(ui: &mut Ui, m: &Model) {
    let on = |k| state::on(&m.st, k);
    ui.card(|ui| {
        ui.choice(m, Switch::Quiet, "Quiet other apps while you play", "Steadier frames when something works in the background. Those apps take turns behind the game and can feel slow until you quit it. Voice chat, sound and mouse software are left alone.", on("GameMode"));
        ui.choice(m, Switch::Record, "Record every game", "Notes clocks, heat, power and memory once a second, so you can see what held a game back. Kept in memory and saved after you quit.", on("AutoRecord"));
    });
    let all = compared(&m.st);
    if !all.is_empty() {
        let modes = modes(&m.st);
        ui.heading(if rig::here().maker.name == "ASUS" { "Armoury Crate modes compared" } else { "Power modes compared" });
        for (game, unit, bars) in &all {
            ui.card(|ui| {
                ui.line(game, rect(ui.x + IN, ui.y + 12.0, 200.0, 18.0), 13.0, 600, ui.pal.text, Align::Left);
                ui.line(&format!("average {unit}"), rect(ui.x + IN, ui.y + 12.0, ui.w - 2.0 * IN, 18.0), 12.0, 400, ui.pal.dim, Align::Right);
                ui.y += 38.0;
                let most = bars.iter().map(|b| b.1).fold(1.0, f64::max);
                for (i, v) in bars {
                    let (x, w) = (ui.x + IN + 86.0, ui.w - 2.0 * IN - 86.0 - 48.0);
                    ui.line(&modes[*i].0, rect(ui.x + IN, ui.y, 84.0, 22.0), 12.5, 400, ui.pal.text, Align::Left);
                    let bar = rect(x, ui.y + 5.0, w * (v / most) as f32, 12.0);
                    ui.fill(bar, 4.0, modes[*i].1);
                    // Square at the start, round where the value is.
                    ui.fill(rect(bar.x, bar.y, 6.0, bar.h), 0.0, modes[*i].1);
                    ui.line(&format!("{v:.0}"), rect(ui.x, ui.y, ui.w - IN, 22.0), 12.5, 600, ui.pal.text, Align::Right);
                    ui.y += 24.0;
                }
                ui.y += 10.0;
            });
        }
    }
    let runs = state::list(&m.st, "Runs");
    ui.heading("Recordings");
    if runs.is_empty() {
        ui.say("Play a game with recording on, and it shows up here.");
        return;
    }
    ui.card(|ui| {
        ui.y += 4.0;
        for (i, r) in runs.iter().take(20).enumerate() {
            let id = format!("run:{i}");
            let s = |k: &str| r[k].as_str().unwrap_or_default();
            let at = rect(ui.x, ui.y, ui.w, 48.0);
            ui.line(s("Game"), rect(at.x + IN, at.y + 6.0, at.w - 130.0, 19.0), 13.0, 400, ui.pal.text, Align::Left);
            ui.line(&format!("{}, {}", s("When"), s("Mode")), rect(at.x + IN, at.y + 24.0, at.w - 130.0, 17.0), 11.5, 400, ui.pal.dim, Align::Left);
            let main = if number(&r["AverageFps"]) > 0.0 { format!("{:.0} FPS", number(&r["AverageFps"])) } else if number(&r["GpuClock"]) > 0.0 { format!("{:.0} MHz", number(&r["GpuClock"])) } else { format!("{:.1} GHz", number(&r["CpuGHz"])) };
            ui.line(&main, rect(at.x, at.y, at.w - IN - 24.0, at.h), 13.0, 400, ui.pal.text, Align::Right);
            ui.icon(if m.is_open(&id) { '\u{E70E}' } else { '\u{E70D}' }, rect(at.right() - IN - 14.0, at.y, 14.0, at.h), 10.0, ui.pal.dim);
            ui.hit(at, 12.0, Act::Open(id.clone()));
            ui.y += 48.0;
            if m.is_open(&id) {
                recording(ui, r);
            }
        }
        ui.y += 4.0;
    });
}
fn recording(ui: &mut Ui, r: &Value) {
    let (x, w) = (ui.x + IN, ui.w - 2.0 * IN);
    let (low, high) = (rig::here().low(), rig::here().high());
    if let Some(c) = curves(r["File"].as_str().unwrap_or_default()) {
        for (name, v, unit, col) in [("clock", &c[0], "MHz", ui.pal.accent), ("temperature", &c[1], "°C", ui.pal.accent)] {
            let (lo, hi) = v.iter().fold((f32::MAX, 0f32), |a, b| (a.0.min(*b), a.1.max(*b)));
            // Not every card tells.
            if hi <= 0.0 {
                continue;
            }
            ui.line(&format!("{high} {name}"), rect(x, ui.y, w, 16.0), 12.0, 400, ui.pal.dim, Align::Left);
            ui.line(&format!("{lo:.0} to {hi:.0} {unit}"), rect(x, ui.y, w, 16.0), 12.0, 400, ui.pal.text, Align::Right);
            // From the lowest to the highest value, with some air.
            let room = (hi - lo).max(hi * 0.05);
            let part: Vec<f32> = v.iter().map(|n| 0.1 + 0.8 * (n - lo) / room).collect();
            if let Some(p) = ui.p {
                p.chart(rect(x, ui.y + 20.0, w, 44.0), &part, 2.0, col, true);
            }
            ui.y += 74.0;
        }
    }
    let n = |k: &str| number(&r[k]);
    let clock = n("GpuClock");
    // A sensor this laptop does not have leaves nothing behind, instead of a zero.
    let facts: Vec<(String, String)> = [
        (clock, format!("{high} clock"), format!("{clock:.0} MHz")),
        (n("GpuWatts"), format!("{high} power"), format!("{:.0} W", n("GpuWatts"))),
        (n("GpuMaxTemp"), format!("Hottest {high}"), format!("{:.0} °C", n("GpuMaxTemp"))),
        (n("CpuMaxTemp"), format!("Hottest {low}"), format!("{:.0} °C", n("CpuMaxTemp"))),
        (clock, "Slowed by heat".into(), format!("{:.0}% of the time", n("HeatLimitedPercent"))),
        (n("VramGB"), "Video memory".into(), format!("{:.1} GB", n("VramGB"))),
        (n("CpuGHz"), format!("{low} clock"), format!("{:.1} GHz", n("CpuGHz"))),
        (n("CpuWatts"), format!("{low} power"), format!("{:.0} W", n("CpuWatts"))),
    ].into_iter().filter(|f| f.0 > 0.0).map(|f| (f.1, f.2)).collect();
    for pair in facts.chunks(2) {
        for (c, (k, v)) in rect(x, ui.y, w, 34.0).columns(2, 12.0).into_iter().zip(pair) {
            ui.line(k, rect(c.x, c.y, c.w, 16.0), 11.5, 400, ui.pal.dim, Align::Left);
            ui.line(v, rect(c.x, c.y + 15.0, c.w, 18.0), 13.0, 400, ui.pal.text, Align::Left);
        }
        ui.y += 40.0;
    }
    ui.y += 6.0;
}

// ---- Windows: settings with a measured effect, and what still reports home ----
fn windows(ui: &mut Ui, m: &Model) {
    ui.say("Open a row to see what it brings and what it costs. Nothing changes until you press its button, and every change can be put back.");
    for (g, name) in [(Group::Games, "Faster games"), (Group::Privacy, "Less reporting")] {
        ui.heading(name);
        ui.card(|ui| {
            ui.y += 4.0;
            for (t, now) in m.tweaks.iter().filter(|t| t.0.group == g) {
                tweak(ui, m, t, *now);
            }
            ui.y += 4.0;
        });
    }
}
fn tweak(ui: &mut Ui, m: &Model, t: &'static Tweak, now: Now) {
    let at = rect(ui.x, ui.y, ui.w, 42.0);
    let open = m.is_open(t.id);
    let status = match now {
        Now::Already => "Already set",
        Now::Ours => "Changed",
        Now::Look => "Check",
        _ => "",
    };
    let sw = ui.width(status, 12.0, 400);
    ui.line(t.name, rect(at.x + IN, at.y, at.w - 2.0 * IN - 28.0 - sw, at.h), 13.0, 400, ui.pal.text, Align::Left);
    ui.line(status, rect(at.x, at.y, at.w - IN - 24.0, at.h), 12.0, 400, ui.pal.dim, Align::Right);
    ui.icon(if open { '\u{E70E}' } else { '\u{E70D}' }, rect(at.right() - IN - 14.0, at.y, 14.0, at.h), 10.0, ui.pal.dim);
    ui.hit(at, 12.0, Act::Open(t.id.into()));
    ui.y += 42.0;
    if !open {
        return;
    }
    ui.y += 2.0;
    ui.weigh(&[("Does", t.what), ("Gain", t.gain), ("Cost", t.cost)]);
    let x = ui.x + IN;
    let mut hint = vec![];
    if now != Now::Already && t.asks() {
        hint.push("Windows asks for permission.");
    }
    if t.restart && now != Now::Already {
        hint.push("Counts after a restart.");
    }
    let hint = match now {
        Now::Already => "Your PC already has this set, so there is nothing to do.".into(),
        _ => hint.join(" "),
    };
    if !hint.is_empty() {
        ui.y += ui.para(&hint, x, ui.y, ui.w - 2.0 * IN, 12.0, 400, ui.pal.text) + 10.0;
    }
    if m.is_busy(t.id) {
        ui.button("One moment", x, false, None);
        ui.y += 32.0 + IN;
    } else if now != Now::Already {
        let (label, main, job) = if now == Now::Ours { ("Put back", false, Job::TweakBack(t.id)) } else { (t.button, true, Job::Tweak(t.id)) };
        ui.button(label, x, main, Some(Act::Do(job)));
        ui.y += 32.0 + IN;
    } else {
        ui.y += 4.0;
    }
}

// ---- Desktop: the wheel and the icons ----
static WHEEL: [&Dial; 4] = [&wish::WHEEL_HOLD, &wish::WHEEL_STAY, &wish::WHEEL_COUNT, &wish::WHEEL_SIZE];
static ICONS: [&Dial; 1] = [&wish::ICONS_STAY];
fn desktop(ui: &mut Ui, m: &Model) {
    let on = state::on(&m.st, "DesktopIcons");
    ui.card(|ui| {
        ui.choice(m, Switch::Desktop, "File wheel and hidden icons", "Hold the pointer at the left edge of the screen and your newest files, folders and apps open as a wheel. Desktop icons stay out of sight until you ask for them. No file is ever moved.", on);
    });
    if !on {
        return;
    }
    ui.dials(m, "Wheel", &WHEEL);
    ui.dials(m, "Desktop icons", &ICONS);
    ui.heading("In the wheel");
    ui.card(|ui| {
        ui.y += 12.0;
        ui.weigh(&[
            ("Scroll", "Turns it, and so does dragging. Over the centre it jumps from part to part."),
            ("Click", "Opens what you point at. The four signs change what the wheel shows."),
            ("Right click", "Adds it to your favourites or takes it off. Anywhere else it goes back."),
            ("Middle click", "Shows it in its folder."),
            ("Centre", "Lets your desktop icons fly out. In a folder it leads back."),
        ]);
        ui.y += 5.0;
    });
}

// ---- General ----
fn general(ui: &mut Ui, m: &Model) {
    ui.card(|ui| {
        ui.choice(m, Switch::WithWindows, "Open with Windows", "Needed to notice games and music. Sits in the tray and does nothing in between.", state::on(&m.st, "OpenWithWindows"));
        if m.smooth_opens && state::on(&m.st, "OpenWithWindows") {
            ui.choice(m, Switch::First, "Open Smooth first", "Right after sign-in, instead of near the end of Windows' own list. Tyto adds a task to Windows' Task Scheduler for it.", state::on(&m.st, crate::startup::FIRST));
        }
    });
    ui.card(|ui| {
        ui.link(Page::Startup, "What else opens with Windows", "");
        ui.link(Page::Files, "Disk space to get back", "");
        ui.link(Page::Laptop, "What is in it", "");
    });
    cards::restart(ui, m);
    cards::updates(ui, m);
    cards::smooth(ui, m);
    ui.heading("Undo");
    ui.card(|ui| {
        ui.y += 12.0;
        ui.y += ui.para("Puts back every setting Tyto has changed: graphics choices, the driver's default, Windows settings and startup programs. Deleted files stay deleted.", ui.x + IN, ui.y, ui.w - 2.0 * IN, 12.0, 400, ui.pal.dim) + 10.0;
        ui.careful(m, "undo", "Put everything back", "Programs go back to the chip they used before Tyto, and the video memory fills up again.", "Put back", Job::UndoAll);
        ui.y += IN;
    });
}
fn this_laptop(ui: &mut Ui, m: &Model) {
    let Some((facts, half)) = &m.laptop else {
        ui.say("Looking");
        return;
    };
    {
        ui.card(|ui| {
            const COL: f32 = 112.0;
            ui.y += 12.0;
            for (k, v) in facts {
                ui.line(k, rect(ui.x + IN, ui.y, COL, 17.0), 12.0, 400, ui.pal.dim, Align::Left);
                ui.y += ui.para(v, ui.x + IN + COL, ui.y, ui.w - 2.0 * IN - COL, 12.0, 400, ui.pal.text).max(16.0) + 6.0;
            }
            if *half {
                ui.y += 4.0;
                ui.y += ui.para("One memory module works at half the speed of two. A second one of the same kind is the cheapest way to more FPS: a test with a GTX 1660 Ti laptop measured 2 to 17%.", ui.x + IN, ui.y, ui.w - 2.0 * IN, 12.0, 400, ui.pal.text) + 6.0;
            }
            ui.y += 6.0;
        });
    }
}
fn programs(ui: &mut Ui, m: &Model) {
    ui.say("Fewer of these make Windows ready sooner. A program that is off here still opens when you click it.");
    match &m.startup {
        None => ui.say("Reading the list"),
        Some(all) => ui.card(|ui| {
            ui.y += 4.0;
            for i in all {
                let r = ui.app(m, i.target.as_deref().unwrap_or_default(), &i.title, i.note(), 54.0);
                let id = format!("start:{}", i.name);
                let on = i.on != m.is_busy(&id);
                ui.switch(&id, r.right() - IN - 42.0, r.cy(), on);
                ui.hit(r, 12.0, Act::Do(Job::Startup(i.clone(), !i.on)));
                ui.y += 48.0;
            }
            ui.y += 4.0;
        }),
    }
}
fn old_files(ui: &mut Ui, m: &Model) {
    for (shaders, name, what, ask) in [
        (false, "Temporary files", "Left over by programs and not touched for a week. Gives you disk space back, not FPS.", "These files are deleted for good. Files in use stay."),
        (true, "Old game shaders", "Prepared by games you have not played for two months. Such a game stutters a little the first time you play it again.", "These files are deleted for good. Games build them again when they need them."),
    ] {
        ui.card(|ui| {
            let bytes = m.old.map(|o| if shaders { o.1 } else { o.0 });
            ui.line(name, rect(ui.x + IN, ui.y + 12.0, 200.0, 20.0), 13.5, 600, ui.pal.text, Align::Left);
            ui.line(&bytes.map_or("Counting".into(), |b| size(b as f64 / 1048576.0)), rect(ui.x, ui.y + 12.0, ui.w - IN, 20.0), 13.0, 400, ui.pal.text, Align::Right);
            ui.y += 33.0;
            ui.y += ui.para(what, ui.x + IN, ui.y, ui.w - 2.0 * IN, 12.0, 400, ui.pal.dim) + 10.0;
            if bytes.is_some_and(|b| b > 1 << 20) || m.is_busy(clean_id(shaders)) {
                ui.careful(m, clean_id(shaders), "Clear", ask, "Delete", Job::Clean(shaders));
                ui.y += IN;
            } else {
                ui.y += 4.0;
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn modes_are_compared_by_their_average() {
        let st = json!({ "Runs": [
            { "Game": "A", "Mode": "Turbo", "AverageFps": "100" }, { "Game": "A", "Mode": "Turbo", "AverageFps": "110" }, { "Game": "A", "Mode": "Manual", "AverageFps": "120" },
            { "Game": "B", "Mode": "Turbo", "AverageFps": "", "Score": 5.0 }
        ] });
        assert_eq!(compared(&st), [("A".to_string(), "FPS", vec![(1, 105.0), (2, 120.0)])]);
        let other = json!({ "Runs": [{ "Game": "A", "Mode": "Quiet", "Score": 5 }, { "Game": "A", "Mode": "Extreme", "Score": 9 }, { "Game": "A", "Mode": "Unknown", "Score": 1 }] });
        assert_eq!(compared(&other), [("A".to_string(), "points", vec![(3, 9.0), (4, 5.0)])], "names of other makers");
    }
    #[test]
    fn every_card_fits_into_the_row() {
        for (gb, n) in [(2.0, 2), (4.0, 4), (6.0, 6), (8.0, 8), (12.0, 12), (16.0, 16), (24.0, 12)] {
            assert_eq!(chips_for(gb * 1024.0).0, n);
        }
    }
    #[test]
    fn sizes_read_well() {
        assert_eq!((size(65.4), size(1536.0), size(0.0)), ("65 MB".into(), "1.5 GB".into(), "0 MB".into()));
    }
    #[test]
    fn the_pages_fill_the_switch() {
        use crate::ui::{cell, tab, tabs, WELL};
        assert!(cell(0, 4).x > WELL.x && cell(3, 4).right() < WELL.right());
        assert_eq!((tabs(Page::Performance), tabs(Page::Look), tabs(Page::Setup)), (4, 4, 0));
        assert_eq!((tab(Page::Performance), tab(Page::Timing), tab(Page::Laptop)), (0, 2, 3));
        for (i, p) in Page::EVERY.into_iter().enumerate() {
            assert_eq!(p as usize, i);
            assert!(p == Page::Setup || Page::ALL.contains(&p) != p.parent().is_some_and(|o| Page::ALL.contains(&o)), "{}", p.name());
        }
    }
}
