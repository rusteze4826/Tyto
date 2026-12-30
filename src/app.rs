//! What this program is called, and what its parts are found by. The visualizer on its own has another one of these.
use crate::host::own;
use windows::core::*;

pub const NAME: &str = "Tyto";
pub const VERSION: &str = "5.0.0";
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

pub const WATCH: PCWSTR = own(w!("TytoWatch"), w!("TytoTestWatch"));
pub const WATCHING: PCWSTR = own(w!("TytoWatching"), w!("TytoTestWatching"));
pub const PANEL: PCWSTR = own(w!("TytoPanel"), w!("TytoTestPanel"));
pub const MUSIC: PCWSTR = own(w!("TytoMusic"), w!("TytoTestMusic"));
/// The visualizer on its own, which steps aside for this one.
pub const OTHER: PCWSTR = own(w!("TytoSoloWatch"), w!("TytoTestSoloWatch"));
