//! Cards that are the same in every program: music, updates, and what to do about an error.
use crate::pages::{Job, Switch};
use crate::ui::{Act, Base, Ui, IN};
use crate::{app, genre, music, state, update};
use smooth_compose::Align;
use smooth_shapes::rect;

pub fn music(ui: &mut Ui, m: &Base) {
    ui.card(|ui| {
        let on = |i: usize| state::unless_off(&m.st, music::SWITCHES[i]);
        ui.choice(m, Switch::Glow, "Music visualiser", "Light that listens to the song and picks a look to match, in your wallpaper's accent colour. It rests while the sound comes from somewhere else, such as your phone.", on(0));
        if on(0) {
            let off = match (on(1) && on(2), on(3)) {
                (true, true) => "Off, the music bar stays in its corner and opens straight into fullscreen when you sit back.",
                (true, false) => "Off, there is light in fullscreen only.",
                _ => "Off, only the music bar in the corner is left.",
            };
            ui.choice(m, Switch::Edges, "Edge glow", &format!("Runs along the edges of your screen a few seconds after your desktop is free, and fades as soon as you open something. {off}"), on(4));
        }
        if on(0) {
            ui.choice(m, Switch::Genre, "Go by the artist's genre too", "Asks MusicBrainz, a free music database, what kind of music an artist makes, once for each. The sound still decides; the genre only tips the scales between looks that suit it about equally. MusicBrainz gets the artist's name and, like any website, your internet address. Off, nothing is asked and the answers kept on your PC are deleted.", state::on(&m.st, genre::SWITCH));
        }
        let grows = match (on(0) && on(4), on(0) && on(1) && on(2)) {
            (true, _) => " When your desktop is free it grows into the edge glow.",
            (_, true) => " When you sit back it opens into fullscreen.",
            _ => "",
        };
        ui.choice(m, Switch::Strip, "Music bar while you work", &format!("A slim light in the top right corner of your main screen that moves with the song while windows are open, and shows the album cover when the song changes. It slips away when your pointer comes near and stays away from fullscreen videos and games.{grows}"), on(3));
        ui.choice(m, Switch::Player, "Player in the top right corner", "Stays there while your desktop is free. When windows are open, hold the pointer in the very corner for a second to bring it out.", on(1));
        if on(1) {
            ui.choice(m, Switch::Centre, "Fullscreen when you sit back", "After 20 seconds without mouse or keyboard the player moves to the middle and the light fills the screen, in album colours or RGB. Moving the mouse shows its buttons; a click outside them sends it back.", on(2));
        }
    });
}
pub fn updates(ui: &mut Ui, m: &Base) {
    ui.heading("Updates");
    ui.card(|ui| {
        let x = ui.x + IN;
        if update::possible() {
            ui.choice(m, Switch::Updates, &format!("Keep {} up to date", app::NAME), "Asks the project's page on GitHub once a day, never during a game. A new version is only taken when its signature is right, and yours comes back if the new one does not start.", state::unless_off(&m.st, update::SWITCH));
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