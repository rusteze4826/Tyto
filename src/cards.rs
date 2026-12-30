//! What is the same in every program: the pages about music, and the cards for updates, for Smooth and for when something fails.
use crate::companion::{self, Is};
use crate::pages::{Job, Page, Switch};
use crate::ui::{Act, Base, Ui, IN};
use crate::wish::{self, Dial};
use crate::{app, genre, music, state, tray, update, watch};
use smooth_compose::Align;
use smooth_shapes::rect;

/// Keeps what these pages can switch. False for what is somewhere else.
pub fn keep(s: Switch, on: bool) -> bool {
    let [glow, player, centre, strip, edges] = music::SWITCHES;
    let [main, shy, plugged] = music::MORE;
    let key = match s {
        Switch::Glow => glow,
        Switch::Player => player,
        Switch::Centre => centre,
        Switch::Strip => strip,
        Switch::Edges => edges,
        Switch::Main => main,
        Switch::Shy => shy,
        Switch::Plugged => plugged,
        Switch::Updates => update::SWITCH,
        Switch::Genre => {
            genre::switched(on);
            watch::tell(watch::RELOAD);
            return true;
        }
        Switch::Keys => {
            state::set(tray::KEYS_OFF, !on);
            watch::tell(watch::RELOAD);
            return true;
        }
        Switch::Rgb | Switch::Vinyl => {
            let (key, to) = if s == Switch::Rgb { (music::TONES, ["album", "rgb"]) } else { (music::SHAPE, ["cover", "vinyl"]) };
            state::edit(|v| v[key] = to[on as usize].into());
            watch::tell(watch::RELOAD);
            return true;
        }
        #[allow(unreachable_patterns)]
        _ => return false,
    };
    state::set(key, on);
    watch::tell(watch::RELOAD);
    true
}
/// All of it as it came, but for what is seen at all: that stays off, for whoever wants everything gone.
pub fn undo() {
    music::SWITCHES.iter().chain(&music::MORE).for_each(|k| state::set(k, false));
    wish::reset(wish::ALL);
    genre::switched(false);
}

// ---- Music ----
static LIGHT: [&Dial; 3] = [&wish::LIGHT_AFTER, &wish::FULL_AFTER, &wish::KEYS_STAY];
static PLAYER: [&Dial; 3] = [&wish::CORNER_HOLD, &wish::PLAYER_STAY, &wish::PAUSED_STAY];
static BAR: [&Dial; 1] = [&wish::COVER_STAY];
static SOUND: [&Dial; 1] = [&wish::LATE];
static MOVES: [&Dial; 4] = [&wish::SCENE_STAY, &wish::BLEND, &wish::SPEED, &wish::POWER];
static PICTURE: [&Dial; 2] = [&wish::BRIGHT, &wish::RATE];
static ROUND: [&Dial; 1] = [&wish::ROUND];

fn different(m: &Base, all: &[&[&Dial]]) -> &'static str {
    if all.iter().any(|a| a.iter().any(|d| d.changed(&m.st))) { "Your own" } else { "" }
}
pub fn music(ui: &mut Ui, m: &Base) {
    let on = |i: usize| state::unless_off(&m.st, music::SWITCHES[i]);
    ui.card(|ui| {
        ui.choice(m, Switch::Glow, "Music visualiser", "Light that listens to the song, in the colour of your wallpaper.", on(0));
        if on(0) {
            ui.choice(m, Switch::Edges, "Edge glow", if on(4) { "Runs along the edges of the screen while your desktop is free." } else { "Off, there is light in the corner bar and in fullscreen only." }, on(4));
        }
        ui.choice(m, Switch::Strip, "Corner bar while you work", "A slim light at the top right. It slips away when your pointer comes near.", on(3));
        ui.choice(m, Switch::Player, "Player in the corner", "Cover and buttons on a free desktop. Over a window, hold the pointer in the very corner to bring it out.", on(1));
        if on(1) {
            let t = format!("Begins after {} without mouse or keyboard. A click or Esc ends it.", wish::FULL_AFTER.words(&m.st));
            ui.choice(m, Switch::Centre, "Fullscreen when you sit back", &t, on(2));
        }
    });
    ui.card(|ui| {
        let mood = match wish::mood(&m.st) {
            Some(i) if different(m, &[&PICTURE, &ROUND]).is_empty() => wish::MOODS[i].0,
            _ => "Your own",
        };
        ui.link(Page::Look, "Movement, brightness, colours", mood);
        ui.link(Page::Timing, "When things come and go", different(m, &[&LIGHT, &PLAYER, &BAR, &SOUND]));
        ui.link(Page::Behaviour, "Screens, battery, genre", "");
    });
}
pub fn look(ui: &mut Ui, m: &Base) {
    ui.card(|ui| {
        ui.y += IN;
        let names: Vec<&str> = wish::MOODS.iter().map(|m| m.0).collect();
        ui.pick(&names, wish::mood(&m.st), Act::Mood);
        ui.y += 10.0;
        ui.y += ui.para("Sets the four below in one go.", ui.x + IN, ui.y, ui.w - 2.0 * IN, 12.0, 400, ui.pal.dim) + 12.0;
    });
    ui.dials(m, "Movement", &MOVES);
    ui.dials(m, "Picture", &PICTURE);
    ui.heading("In fullscreen");
    let rgb = m.st[music::TONES].as_str() == Some("rgb");
    ui.card(|ui| {
        ui.choice(m, Switch::Rgb, "RGB colours", if rgb { "All colours, going round." } else { "Off, it takes the colours of the album cover." }, rgb);
        if rgb {
            ui.dial(m, &wish::ROUND);
        }
        ui.choice(m, Switch::Vinyl, "Spinning vinyl", "The cover as a record that moves with the beat.", m.st[music::SHAPE].as_str() == Some("vinyl"));
    });
}
pub fn timing(ui: &mut Ui, m: &Base) {
    ui.dials(m, "Light", &LIGHT);
    ui.dials(m, "Player", &PLAYER);
    ui.dials(m, "Corner bar", &BAR);
    ui.dials(m, "Sound", &SOUND);
}
pub fn behaviour(ui: &mut Ui, m: &Base) {
    let on = |i: usize| state::on(&m.st, music::MORE[i]);
    ui.card(|ui| {
        ui.choice(m, Switch::Main, "Main screen only", "Off, the edge glow runs on every screen that is free.", on(0));
        ui.choice(m, Switch::Plugged, "Rest on battery", "No light while the laptop is unplugged. It always rests in Windows' battery saver.", on(2));
        ui.choice(m, Switch::Shy, "Leave fullscreen by moving the mouse", "Off, it takes a click or Esc, so a nudge of the desk does not end it.", on(1));
    });
    ui.card(|ui| {
        ui.choice(m, Switch::Genre, "Go by the artist's genre too", "Asks MusicBrainz, a free music database, once for each artist. The sound still decides; the genre only tips the scales. MusicBrainz gets the artist's name and, like any website, your internet address. Off, nothing is asked and what was learned is deleted.", state::on(&m.st, genre::SWITCH));
    });
}

// ---- General ----
/// Smooth: whether it is here, and the way to it if not.
pub fn smooth(ui: &mut Ui, m: &Base) {
    ui.heading("Smooth taskbar");
    ui.card(|ui| {
        let (x, w) = (ui.x + IN, ui.w - 2.0 * IN);
        let (title, t) = match m.smooth {
            Is::Running => ("Installed and running", format!("{} follows its glass, its speed and its colours by itself.", app::NAME)),
            Is::Installed => ("Installed, but not running", format!("{} keeps its look either way.", app::NAME)),
            Is::Missing => ("Install Smooth", format!("The free taskbar by fursonek that {} takes its look from. They fit together, but neither needs the other. The newest version comes from its page on GitHub, is checked against the checksum there, and is about 4 MB. It needs Windows 11.", app::NAME)),
        };
        ui.y += 12.0;
        ui.y += ui.para(title, x, ui.y, w, 13.5, 600, ui.pal.text) + 4.0;
        ui.y += ui.para(&t, x, ui.y, w, 12.0, 400, ui.pal.dim) + 10.0;
        let at = match m.smooth {
            _ if m.is_busy("smooth") => ui.button("Installing", x, false, None),
            Is::Missing => ui.button("Install Smooth", x, true, Some(Act::Do(Job::Smooth(true)))),
            Is::Installed => ui.button("Open Smooth", x, true, Some(Act::Do(Job::Smooth(false)))),
            Is::Running => x,
        };
        ui.button("GitHub page", at, false, Some(Act::Companion));
        ui.y += 32.0 + IN;
    });
}
pub fn do_smooth(install: bool) -> Option<String> {
    Some(if install { companion::install() } else { companion::open() }).filter(|t| !t.is_empty())
}
/// The way out when something hangs.
pub fn restart(ui: &mut Ui, m: &Base) {
    ui.heading("If something hangs");
    ui.card(|ui| {
        ui.choice(m, Switch::Keys, &format!("Restart with {}", tray::KEYS), "Works everywhere, also when the mouse does not. It frees the pointer, brings your desktop icons back and starts everything anew.", !state::on(&m.st, tray::KEYS_OFF));
        ui.button("Restart now", ui.x + IN, false, Some(Act::Again));
        ui.y += 32.0 + IN;
    });
}
pub fn updates(ui: &mut Ui, m: &Base) {
    ui.heading("Updates");
    ui.card(|ui| {
        let x = ui.x + IN;
        if update::possible() {
            ui.choice(m, Switch::Updates, &format!("Keep {} up to date", app::NAME), "Looks on GitHub once a day, never during a game. Only a version with the right signature is taken, and yours comes back if the new one does not start.", state::unless_off(&m.st, update::SWITCH));
        } else {
            ui.y += 12.0;
        }
        let t = if update::possible() { format!("Version {}. {}", app::VERSION, m.updates) } else { format!("Version {}. This copy does not update itself.", app::VERSION) };
        ui.y += ui.para(&t, x, ui.y, ui.w - 2.0 * IN, 12.0, 400, ui.pal.dim) + 10.0;
        if update::possible() {
            let x = if m.is_busy("fetch") { ui.button("Looking", x, false, None) } else { ui.button("Look now", x, false, Some(Act::Do(Job::Fetch))) };
            ui.button("GitHub page", x, false, Some(Act::Web));
            ui.y += 32.0 + IN;
        } else {
            ui.y += 2.0;
        }
    });
    if cfg!(feature = "diag") {
        ui.card(|ui| {
            let x = ui.x + IN;
            ui.line("Test report", rect(x, ui.y + 12.0, 200.0, 20.0), 13.5, 600, ui.pal.text, Align::Left);
            ui.y += 33.0;
            ui.y += ui.para("Tests every part once more and writes \u{201c}Tyto bug report\u{201d} on your desktop anew. Takes up to two minutes.", x, ui.y, ui.w - 2.0 * IN, 12.0, 400, ui.pal.dim) + 10.0;
            let busy = m.is_busy("report");
            ui.button(if busy { "Testing" } else { "Write it again" }, x, false, (!busy).then_some(Act::Do(Job::Setup(crate::setup::Step::Report))));
            ui.y += 32.0 + IN;
        });
    }
}
/// Hands on an error that its own button does not end. Not there as long as nothing is wrong.
pub fn report(ui: &mut Ui, m: &Base) {
    ui.card(|ui| {
        let (x, w) = (ui.x + IN, ui.w - 2.0 * IN);
        ui.y += 12.0;
        let t = if m.copied { "The report is copied. Paste it where you want help with it." } else { "If an error stays, copy its report and hand it to whoever helps you. It names none of your apps or files." };
        ui.y += ui.para(t, x, ui.y, w, 12.0, 400, ui.pal.dim) + 10.0;
        ui.button(if m.copied { "Copied" } else { "Copy report" }, x, false, Some(Act::Copy));
        ui.y += 32.0 + IN;
    });
}
