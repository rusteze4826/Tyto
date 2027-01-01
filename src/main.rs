//! Tyto: keeps the graphics card's memory for games, on any gaming laptop.
//!
//! One program, several jobs. `--watch` is the small part that stays; without anything it is the panel, which ends when it
//! closes; and a few words that only make sense as administrator do one change each and end.
#![windows_subsystem = "windows"]
mod app;
mod boot;
mod brain;
mod cards;
mod cast;
mod chorus;
#[cfg(feature = "shots")]
mod check;
mod corner;
mod desk;
mod dj;
mod drums;
mod ear;
mod egg;
mod fault;
mod files;
mod focus;
mod genre;
mod gpu;
mod hand;
mod health;
mod host;
mod library;
mod light;
mod look;
mod media;
mod mixes;
mod music;
mod names;
mod pages;
mod panel;
#[cfg(feature = "diag")]
mod report;
mod restart;
mod rig;
mod scout;
mod setup;
mod sing;
mod slider;
mod swell;
mod sorter;
mod startup;
mod state;
mod sys;
mod telemetry;
mod tray;
mod tweaks;
mod ui;
mod update;
mod watch;
mod wheel;
mod companion;
mod verse;
mod wish;
mod words;

use pages::Page;
use windows::Win32::UI::HiDpi::*;

fn main() {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    // Whatever a program works in cannot be deleted, and what it starts works there too. So not in its own folder.
    let _ = std::env::set_current_dir(sys::env("SystemRoot"));
    let args: Vec<String> = std::env::args().skip(1).collect();
    let word = |i: usize| args.get(i).map(String::as_str);
    let after = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let page = after("--page").and_then(|n| Page::EVERY.into_iter().find(|p| p.name().eq_ignore_ascii_case(&n))).unwrap_or(Page::Performance);
    fault::listen(match word(0) {
        Some("--watch") => "watcher",
        Some("--desk") => "wheel",
        Some("--music" | "--card") => "music",
        Some("--look") => "look",
        Some("--check") => "check",
        _ => "panel",
    });
    let code = match (word(0), word(1)) {
        (Some("--watch"), _) => watch::run().is_err() as i32,
        (Some("--desk"), _) => wheel::run().is_err() as i32,
        (Some("--music"), _) => music::run().is_err() as i32,
        (Some("--card"), _) => {
            light::keep_awake();
            0
        }
        #[cfg(feature = "shots")]
        (Some("--hear"), _) => media::probe(),
        #[cfg(feature = "shots")]
        (Some("--light"), Some(to)) => if std::env::var_os("TYTO_STEPS").is_some() { light::steps(to) } else if std::env::var_os("TYTO_EDGES").is_some() { light::edges(to) } else if std::env::var_os("TYTO_MAKE").is_some() { light::making(to) } else if std::env::var_os("TYTO_FEEL").is_some() { light::feel(to) } else { light::pictures(to) }.is_err() as i32,
        (Some("--look"), _) => {
            scout::run();
            0
        }
        (Some("--check"), how) => {
            health::check(how == Some("start"));
            0
        }
        (Some("--tweak"), Some(id)) => tweaks::elevated(id, None),
        (Some("--tweak-back"), Some(id)) => tweaks::elevated(id, Some(word(2).unwrap_or_default())),
        (Some("--early"), _) => {
            boot::early(startup::smooth_now);
            0
        }
        (Some("--opens-with-windows"), to) => {
            startup::with_windows(to == Some("on"));
            0
        }
        (Some("--again"), _) => {
            tray::begin_again();
            0
        }
        (Some("--fetch"), _) => {
            update::fetch();
            0
        }
        #[cfg(feature = "diag")]
        (Some("--report"), _) => report::write(),
        #[cfg(feature = "diag")]
        (Some("--probe"), Some(name)) => report::probe(name, word(2).unwrap_or_default()),
        (Some("--smooth-first"), Some(to)) => !startup::smooth_first(to == "on") as i32,
        (Some("--opens"), Some(name)) => !startup::by_name(name, word(2) == Some("on")) as i32,
        (Some("--startup-switch"), Some(_)) => startup::elevated(&args[1..]),
        #[cfg(feature = "shots")]
        (Some("--do"), Some(what)) => setup::by_word(what, word(2) == Some("on")),
        #[cfg(feature = "shots")]
        (Some("--shot"), Some(out)) => panel::shot(page, after("--open"), after("--ask"), out).is_err() as i32,
        #[cfg(feature = "shots")]
        (Some("--frames"), Some(turn)) => check::frames(turn.parse().unwrap_or(12)).is_err() as i32,
        #[cfg(feature = "shots")]
        (Some("--switch"), Some(to)) => {
            check::switch(to == "on");
            0
        }
        #[cfg(feature = "shots")]
        (Some("--restart"), Some(pid)) => {
            check::restart(pid.parse().unwrap_or(0));
            0
        }
        #[cfg(feature = "shots")]
        (Some("--icons"), _) => {
            check::icons();
            0
        }
        #[cfg(feature = "shots")]
        (Some("--undo"), Some(id)) => {
            check::undo(id);
            0
        }
        (w, _) if setup::wanted(w) => panel::run(None, Page::Setup).is_err() as i32,
        _ => {
            watch::replace_older();
            look::drop_ring();
            if watch::running().is_none() {
                sys::again(&["--watch"], windows::Win32::System::Threading::NORMAL_PRIORITY_CLASS);
            }
            panel::run(panel::place(after("--at")), page).is_err() as i32
        }
    };
    std::process::exit(code);
}
