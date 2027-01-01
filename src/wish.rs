//! How long things take and how strong they are: every number somebody may want otherwise, in one place. The pages of the panel
//! are made from this list, and the parts read their numbers through it, so that none is ever out of its range.
use crate::state;
use serde_json::Value;
use std::time::Duration;

const KEY: &str = "Dials";

/// What a number stands for, and so how it is said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Is {
    /// Milliseconds.
    Time,
    /// Of what is usual, in hundredths.
    Share,
    /// Pictures a second.
    Rate,
    /// Lines of a picture.
    Lines,
    /// So many of something.
    Count,
}
#[derive(Debug)]
pub struct Dial {
    pub key: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    pub is: Is,
    /// From the least to the most.
    pub steps: &'static [u32],
    pub usual: u32,
}
/// Longer than anybody waits.
pub const EVER: u32 = u32::MAX;

macro_rules! dials {
    ($($id:ident $key:literal $name:literal $about:literal $is:ident $usual:literal [$($s:expr),*];)*) => {
        $(pub static $id: Dial = Dial { key: $key, name: $name, about: $about, is: Is::$is, steps: &[$($s),*], usual: $usual };)*
        #[allow(dead_code)]
        pub static ALL: &[&Dial] = &[$(&$id),*];
    };
}
dials! {
    WHEEL_HOLD "WheelHold" "Hold before it opens" "How long the pointer rests at the left edge first. Longer if it opens by accident." Time 450 [100, 200, 300, 450, 600, 800, 1000, 1500, 2000];
    WHEEL_STAY "WheelStay" "Stay after you leave" "How long it waits when the pointer slips off the wheel." Time 400 [150, 250, 400, 700, 1000, 2000, 4000];
    WHEEL_SIZE "WheelSize" "Size" "Larger is easier to hit, smaller covers less." Share 100 [75, 85, 100, 115, 130, 150];
    WHEEL_COUNT "WheelCount" "Things at a time" "How many can be seen before you turn it." Count 7 [5, 7, 9];
    ICONS_STAY "IconsStay" "Icons fly back after" "Once you no longer use the desktop." Time 8000 [3000, 5000, 8000, 15000, 30000, 60000, 300000, EVER];
    CORNER_HOLD "CornerHold" "Hold before the player opens" "How long the pointer rests in the top right corner first." Time 1000 [200, 400, 700, 1000, 1500, 2000, 3000];
    PLAYER_STAY "PlayerStay" "Player stays after you leave" "How long it stays open when the pointer has left it." Time 350 [150, 350, 700, 1500, 3000, 6000];
    PAUSED_STAY "PausedStay" "Player stays when paused" "How long the player is still shown after the music has stopped." Time 20000 [3000, 10000, 20000, 60000, 300000, 600000];
    COVER_STAY "CoverStay" "Cover of a new song" "How long the cover hangs out of the corner bar when a song begins." Time 4200 [2000, 3000, 4200, 7000, 12000];
    LIGHT_AFTER "LightAfter" "Light after the desktop is free" "How long the desktop has to be free before the light comes." Time 3000 [0, 1000, 2000, 3000, 5000, 10000, 30000];
    FULL_AFTER "FullAfter" "Fullscreen after" "How long nobody may touch mouse or keyboard before it begins by itself." Time 20000 [5000, 10000, 20000, 30000, 60000, 120000, 300000, 600000];
    KEYS_STAY "KeysStay" "Buttons in fullscreen" "How long they stay once the pointer rests." Time 2800 [1500, 2800, 5000, 10000, 20000];
    SCENE_STAY "SceneStay" "Time per scene" "How long a scene runs before the next one may take over. A change in the music can still end it early." Share 100 [40, 60, 80, 100, 150, 200, 400, EVER];
    BLEND "Blend" "Length of transitions" "How long one scene takes to melt into the next." Share 100 [40, 60, 80, 100, 130, 170, 250];
    SPEED "Speed" "Speed of movement" "How fast scenes move by themselves. The beat stays on the beat." Share 100 [40, 60, 80, 100, 120, 150];
    POWER "Power" "Reaction to the beat" "How hard bass and drums push the picture." Share 100 [40, 60, 80, 100, 120, 145];
    BRIGHT "Bright" "Brightness" "How much light the scenes give." Share 100 [40, 55, 70, 85, 100];
    ROUND "Round" "RGB colours go round in" "One time through all colours, in fullscreen with RGB." Time 30000 [8000, 15000, 30000, 60000, 120000];
    LATE "Late" "Light after the sound" "Sound reaches wireless headphones a little late. Automatic waits for those; change it if the beat and the light do not meet." Time 4294967295 [EVER, 0, 50, 100, 150, 200, 250, 300, 400, 500];
    RATE "Rate" "Pictures a second" "Automatic is smooth on every screen and easy on the battery. More takes more of the graphics chip." Rate 0 [30, 60, 0, 120, EVER];
    DETAIL "Detail" "Detail" "Fine and 4K paint every scene with many more dots, sharper edges and a richer glow, also on a smaller screen. Each scene gets as fine as the graphics chip manages, and that takes far more of it." Lines 0 [0, 1080, 2160];
}

impl Dial {
    /// What it is set to: always one of its steps, whatever the file says.
    pub fn of(&self, st: &Value) -> u32 {
        let v = st[KEY][self.key].as_u64().and_then(|v| u32::try_from(v).ok());
        v.filter(|v| self.steps.contains(v)).unwrap_or(self.usual)
    }
    pub fn time(&self, st: &Value) -> Duration {
        Duration::from_millis(self.of(st) as u64)
    }
    pub fn share(&self, st: &Value) -> f32 {
        match self.of(st) {
            EVER => 1e6,
            v => v as f32 / 100.0,
        }
    }
    fn index(&self, st: &Value) -> usize {
        let v = self.of(st);
        self.steps.iter().position(|s| *s == v).unwrap_or(0)
    }
    /// The next one up or down, if there is one.
    pub fn next(&self, st: &Value, up: bool) -> Option<u32> {
        let i = self.index(st);
        self.steps.get(if up { i + 1 } else { i.checked_sub(1)? }).copied()
    }
    /// How far up it is, 0 to 1.
    pub fn level(&self, st: &Value) -> f32 {
        self.index(st) as f32 / (self.steps.len() - 1).max(1) as f32
    }
    pub fn changed(&self, st: &Value) -> bool {
        self.of(st) != self.usual
    }
    pub fn words(&self, st: &Value) -> String {
        if self.key == LATE.key && self.of(st) == EVER { "automatic".into() } else { say(self.is, self.of(st)) }
    }
    pub fn set(&self, to: u32) {
        state::edit(|v| {
            let all = state::map_mut(v, KEY);
            if to == self.usual {
                all.remove(self.key);
            } else {
                all.insert(self.key.into(), to.into());
            }
        });
    }
}
fn say(is: Is, v: u32) -> String {
    match (is, v) {
        (Is::Time, EVER) => "never".into(),
        (Is::Share, EVER) => "while it fits".into(),
        (Is::Time, 0) => "at once".into(),
        (Is::Time, 1..1000) => format!("{:.2} s", v as f32 / 1000.0),
        (Is::Time, 1000..60000) => format!("{} s", (v as f32 / 100.0).round() / 10.0),
        (Is::Time, _) => format!("{} min", v / 60000),
        (Is::Share, _) => format!("{v}%"),
        (Is::Rate, 0) => "automatic".into(),
        (Is::Rate, EVER) => "all of them".into(),
        (Is::Lines, 0) => "normal".into(),
        (Is::Lines, 2160) => "4K".into(),
        (Is::Lines, _) => "fine".into(),
        (Is::Rate | Is::Count, _) => v.to_string(),
    }
}
/// The movement as a whole, for whoever does not want to turn five of them.
pub const MOODS: [(&str, [u32; 4]); 3] = [("Calm", [150, 170, 80, 80]), ("Normal", [100, 100, 100, 100]), ("Lively", [80, 80, 120, 120])];
static MOVES: [&Dial; 4] = [&SCENE_STAY, &BLEND, &SPEED, &POWER];
pub fn mood(st: &Value) -> Option<usize> {
    MOODS.iter().position(|m| MOVES.iter().zip(m.1).all(|(d, v)| d.of(st) == v))
}
pub fn feel_like(i: usize) {
    MOVES.iter().zip(MOODS[i].1).for_each(|(d, v)| d.set(v));
}
/// Everything back to how it came.
pub fn reset(these: &[&Dial]) {
    state::edit(|v| {
        let all = state::map_mut(v, KEY);
        for d in these {
            all.remove(d.key);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn every_dial_starts_on_one_of_its_steps() {
        for (i, d) in ALL.iter().enumerate() {
            assert!(d.steps.contains(&d.usual), "{}", d.key);
            assert!(ALL[..i].iter().all(|o| o.key != d.key), "{} is there twice", d.key);
            assert!(d.steps.len() > 1 && (d.is == Is::Rate || d.key == LATE.key || d.steps.is_sorted()), "{}", d.key);
            assert_eq!(d.of(&json!({})), d.usual);
        }
    }
    #[test]
    fn nonsense_in_the_file_changes_nothing() {
        for bad in [json!({ KEY: { "WheelHold": -4 } }), json!({ KEY: { "WheelHold": 451 } }), json!({ KEY: { "WheelHold": "x" } }), json!({ KEY: [] }), json!({ KEY: 3 }), json!([])] {
            assert_eq!(WHEEL_HOLD.of(&bad), 450, "{bad}");
        }
        assert_eq!(WHEEL_HOLD.of(&json!({ KEY: { "WheelHold": 1500 } })), 1500);
    }
    #[test]
    fn every_mood_is_made_of_steps_there_are() {
        for m in MOODS {
            assert!(MOVES.iter().zip(m.1).all(|(d, v)| d.steps.contains(&v)), "{}", m.0);
        }
        assert_eq!((mood(&json!({})), mood(&json!({ KEY: { "Speed": 120 } }))), (Some(1), None));
        assert_eq!((LATE.words(&json!({})), LATE.words(&json!({ KEY: { "Late": 100 } }))), ("automatic".into(), "0.10 s".into()));
    }
    #[test]
    fn it_stops_at_its_ends() {
        let at = |v: u32| json!({ KEY: { "WheelHold": v } });
        assert_eq!((WHEEL_HOLD.next(&at(100), false), WHEEL_HOLD.next(&at(100), true)), (None, Some(200)));
        assert_eq!((WHEEL_HOLD.next(&at(2000), true), WHEEL_HOLD.level(&at(2000))), (None, 1.0));
    }
    #[test]
    fn numbers_are_said_the_way_people_say_them() {
        let t = |v| say(Is::Time, v);
        assert_eq!([t(0), t(450), t(1500), t(20000), t(300000), t(EVER)], ["at once", "0.45 s", "1.5 s", "20 s", "5 min", "never"]);
        assert_eq!([say(Is::Share, 80), say(Is::Rate, 0), say(Is::Rate, 60)], ["80%", "automatic", "60"]);
    }
}
