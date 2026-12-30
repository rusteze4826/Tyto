//! What this program is called, and what its parts are found by. The visualizer on its own has another one of these.
use crate::host::own;
use windows::core::*;

pub const NAME: &str = "Tyto";
pub const VERSION: &str = "5.2.0";
pub const FILE: &str = "Tyto.exe";
/// What a release is made of: the program, which installs itself, and the note that says it is genuine.
pub const SETUP: &str = "Tyto-Setup.exe";
pub const GENUINE: &str = "Tyto.update";
/// What its error codes start with.
pub const SHORT: &str = "TY";
/// The picture it has, in `icons`. The build script puts it in.
#[allow(dead_code)]
pub const ICON: &str = "app";
/// Where new versions are, as owner/name. Empty: nowhere.
pub const HOME: &str = include_str!("repo.txt");
pub const PROMISE: &str = "For you alone, without an administrator. Nothing in Windows changes until you switch it on, and all of it can be put back.";
/// For whoever installs it.
pub const ABOUT: &[(&str, &str)] = &[
    ("Video memory for games", "Apps start on the graphics chip in the processor. Games and 3D programs keep the graphics card."),
    ("Settings with proof", "Windows options for games and privacy, each with its gain and its cost, and each can be put back."),
    ("A nicer desktop", "A file wheel at the left edge, and light that moves with your music. Both can be switched off."),
];

/// What is different right after that, and would puzzle whoever was not told.
pub const AFTER: Option<(&str, &str)> = Some(("Your desktop icons are still there", "They stay out of sight until you want them. Hold the pointer at the left edge of the screen for a moment to get the file wheel, and click its middle to let the icons fly out. To have them back for good, open Tyto, go to More and switch off \u{201c}File wheel and hidden desktop icons\u{201d}."));

pub const WATCH: PCWSTR = own(w!("TytoWatch"), w!("TytoTestWatch"));
pub const WATCHING: PCWSTR = own(w!("TytoWatching"), w!("TytoTestWatching"));
pub const PANEL: PCWSTR = own(w!("TytoPanel"), w!("TytoTestPanel"));
/// The window that installs. It has a name of its own: it is still there when the first real one is asked for.
pub const INSTALL: PCWSTR = own(w!("TytoSetup"), w!("TytoTestSetup"));
pub const MUSIC: PCWSTR = own(w!("TytoMusic"), w!("TytoTestMusic"));
/// The visualizer on its own, which steps aside for this one.
pub const OTHER: PCWSTR = own(w!("TytoSoloWatch"), w!("TytoTestSoloWatch"));
