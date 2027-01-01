//! The pieces every page is made of. A page is a function that runs twice: once to find out how tall things are and where they
//! can be clicked, once to paint.
use crate::companion;
use crate::pages::{Job, Own, Page, Switch};
use crate::setup::{self, Stage};
use crate::wish::Dial;
use smooth_compose::painter::Shared;
use smooth_compose::*;
use smooth_shapes::color::{Color, Palette};
use smooth_shapes::{rect, Rect};
use serde_json::Value;
use std::collections::HashMap;
use std::rc::Rc;
pub const W: f32 = 384.0;
pub const PAD: f32 = 16.0;
pub const IN: f32 = 14.0;
pub const GAP: f32 = 8.0;
/// Where the state of things is told, beside the name.
pub const STATUS: Rect = rect(PAD + 130.0, 14.0, W - 2.0 * PAD - 166.0, 28.0);
/// The cross that closes the window.
pub const CLOSE: Rect = rect(W - PAD - 28.0, 14.0, 28.0, 28.0);
pub const WELL: Rect = rect(PAD, 54.0, W - 2.0 * PAD, 36.0);
/// Where one of so many page names is.
pub fn cell(i: usize, of: usize) -> Rect {
    let w = (WELL.w - 6.0) / of.max(1) as f32;
    rect(WELL.x + 3.0 + i as f32 * w, WELL.y + 3.0, w, WELL.h - 6.0)
}

#[derive(Clone)]
pub enum Act {
    /// Unfolds a row, or folds it again.
    Open(String),
    /// Shows the question before something that cannot be taken back.
    Ask(String),
    Cancel,
    Set(Switch, bool),
    /// One of the choices before installing or removing.
    Pick(usize),
    /// Closes the window; and opens the program that was installed.
    Leave(bool),
    /// Copies the error report.
    Copy,
    /// The page of the project.
    Web,
    Do(Job),
    Own(Own),
    /// Another page: into one that belongs to this one, or back.
    Go(Page),
    /// A number one step down or up.
    Dial(&'static Dial, bool),
    /// These are as they came again.
    Reset(&'static [&'static Dial]),
    /// How lively all of it is.
    Mood(usize),
    /// Whether the words of the songs are shown in fullscreen, and where; and where the player is there.
    Lyrics(usize),
    Seat(usize),
    /// Which scenes there are to see.
    Scenes(usize),
    /// Everything starts anew.
    Again,
    /// The page of Smooth.
    Companion,
}
/// What every page has in common.
pub struct Base {
    pub page: Page,
    pub st: Value,
    pub open: Option<String>,
    pub ask: Option<String>,
    pub busy: Option<String>,
    pub note: Option<String>,
    pub icons: HashMap<String, Rc<Bitmap>>,
    /// The error report is in the clipboard.
    pub copied: bool,
    pub stage: Stage,
    pub picks: [bool; 3],
    pub updates: String,
    /// Whether Smooth is here.
    pub smooth: companion::Is,
}
impl Base {
    pub fn new(page: Page) -> Base {
        let mut b = Base { page, st: Value::Null, open: None, ask: None, busy: None, note: None, icons: HashMap::new(), copied: false, stage: Stage::Install, picks: [true, true, false], updates: String::new(), smooth: companion::Is::Running };
        b.refresh();
        b
    }
    /// The parts that take no time to read.
    pub fn refresh(&mut self) {
        (self.st, self.stage, self.updates) = (crate::state::read(), setup::stage(), crate::update::told());
        self.smooth = companion::is();
    }
    pub fn turn(&mut self, page: Page) {
        self.page = page;
        (self.open, self.ask, self.note, self.copied) = (None, None, None, false);
    }
    pub fn is_busy(&self, id: &str) -> bool {
        self.busy.as_deref() == Some(id)
    }
    pub fn is_open(&self, id: &str) -> bool {
        self.open.as_deref() == Some(id)
    }
    pub fn asks(&self, id: &str) -> bool {
        self.ask.as_deref() == Some(id)
    }
}
pub fn tabs(page: Page) -> usize {
    if page != Page::Setup && Page::ALL.len() > 1 { Page::ALL.len() } else { 0 }
}
/// Which name at the top it belongs to.
pub fn tab(page: Page) -> usize {
    let of = page.parent().unwrap_or(page);
    Page::ALL.iter().position(|p| *p == of).unwrap_or(0)
}
/// How tall the part above the page is.
pub fn above(page: Page) -> f32 {
    if tabs(page) > 0 { 104.0 } else { 54.0 }
}
/// The name of the program, how things stand, and the names of the pages.
pub fn head(ui: &mut Ui, page: Page, status: Option<(String, Color)>) {
    if let Some((t, c)) = status {
        let w = ui.width(&t, 12.5, 400);
        ui.line(&t, STATUS, 12.5, 400, ui.pal.text, Align::Right);
        ui.fill(rect(STATUS.right() - w - 15.0, STATUS.cy() - 4.0, 8.0, 8.0), 4.0, c);
    }
    // The installer has a button for it.
    if tabs(page) > 0 {
        ui.fill(CLOSE, 14.0, ui.pal.well);
        ui.icon('\u{E711}', CLOSE, 10.0, ui.pal.text);
    }
    ui.line(crate::app::NAME, rect(PAD + 4.0, 16.0, 200.0, 24.0), 15.0, 600, ui.pal.text, Align::Left);
    let n = tabs(page);
    for (i, p) in Page::ALL.iter().enumerate().take(n) {
        let on = i == tab(page);
        ui.line(p.name(), cell(i, n), 12.5, if on { 600 } else { 400 }, if on { ui.pal.text } else { ui.pal.dim }, Align::Center);
    }
}

pub struct Hit {
    pub at: Rect,
    pub radius: f32,
    pub act: Act,
}
pub struct Knob {
    pub id: String,
    pub at: Rect,
    pub on: bool,
}
pub struct Ui<'a> {
    pub p: Option<&'a Painter<'a>>,
    sh: &'a Shared,
    pub pal: &'a Palette,
    pub y: f32,
    pub x: f32,
    pub w: f32,
    pub hits: Vec<Hit>,
    pub knobs: Vec<Knob>,
    pub chips: Vec<(Rect, f32)>,
}

pub fn size(mb: f64) -> String {
    match mb {
        m if m >= 1000.0 => format!("{:.1} GB", m / 1024.0),
        m => format!("{m:.0} MB"),
    }
}

impl<'a> Ui<'a> {
    pub fn new(p: Option<&'a Painter<'a>>, sh: &'a Shared, pal: &'a Palette) -> Ui<'a> {
        Ui { p, sh, pal, y: 0.0, x: PAD, w: W - 2.0 * PAD, hits: vec![], knobs: vec![], chips: vec![] }
    }
    pub fn line(&self, s: &str, r: Rect, size: f32, weight: u16, color: Color, align: Align) {
        if let Some(p) = self.p {
            p.text(s, r, TextStyle { size, weight, align, color, wrap: false });
        }
    }
    pub fn width(&self, s: &str, size: f32, weight: u16) -> f32 {
        self.sh.measure(s, size, weight, None).0.ceil() + 1.0
    }
    /// A paragraph at `x`; returns its height.
    pub fn para(&self, s: &str, x: f32, y: f32, w: f32, size: f32, weight: u16, color: Color) -> f32 {
        let h = self.sh.measure(s, size, weight, Some(w)).1.ceil();
        if let Some(p) = self.p {
            p.text(s, rect(x, y, w, h + 1.0), TextStyle { size, weight, align: Align::Left, color, wrap: true });
        }
        h
    }
    pub fn icon(&self, g: char, r: Rect, size: f32, color: Color) {
        if let Some(p) = self.p {
            p.icon(g, r, size, color);
        }
    }
    pub fn fill(&self, r: Rect, radius: f32, color: Color) {
        if let Some(p) = self.p {
            p.fill(r, radius, color);
        }
    }
    pub fn hit(&mut self, at: Rect, radius: f32, act: Act) {
        self.hits.push(Hit { at, radius, act });
    }
    /// Text on its own, in the flow of the page.
    pub fn say(&mut self, s: &str) {
        self.y += self.para(s, self.x + 4.0, self.y, self.w - 8.0, 12.0, 400, self.pal.dim) + 10.0;
    }
    pub fn heading(&mut self, s: &str) {
        self.y += 10.0;
        self.line(s, rect(self.x + 4.0, self.y, self.w - 8.0, 18.0), 12.5, 600, self.pal.dim, Align::Left);
        self.y += 24.0;
    }
    /// A card as tall as what is in it.
    pub fn card(&mut self, f: impl Fn(&mut Ui)) {
        let mut m = Ui { y: self.y, x: self.x, w: self.w, ..Ui::new(None, self.sh, self.pal) };
        f(&mut m);
        self.fill(rect(self.x, self.y, self.w, m.y - self.y), 16.0, self.pal.card);
        f(self);
        self.y += GAP;
    }
    pub fn switch(&mut self, id: &str, x: f32, cy: f32, on: bool) {
        self.fill(rect(x, cy - 12.0, 42.0, 24.0), 12.0, if on { self.pal.accent } else { self.pal.track });
        let at = rect(if on { x + 21.5 } else { x + 3.5 }, cy - 8.5, 17.0, 17.0);
        self.knobs.push(Knob { id: id.into(), at, on });
    }
    /// A switch with its reason and its price right below the name.
    pub fn choice(&mut self, m: &Base, s: Switch, name: &str, what: &str, on: bool) {
        let id = format!("{s:?}");
        let to = if m.is_busy(&id) { on } else { !on };
        self.option(m, &id, Act::Set(s, to), name, what, on);
    }
    /// The name of a page that belongs to another one, and the way back there.
    pub fn back(&mut self, page: Page) {
        let Some(to) = page.parent() else { return };
        let r = rect(self.x, self.y, self.w, 30.0);
        self.icon('\u{E76B}', rect(r.x + 4.0, r.y, 16.0, r.h), 11.0, self.pal.dim);
        self.line(page.name(), rect(r.x + 28.0, r.y, r.w - 28.0, r.h), 15.0, 600, self.pal.text, Align::Left);
        self.line(to.name(), rect(r.x, r.y, r.w - 6.0, r.h), 12.0, 400, self.pal.dim, Align::Right);
        self.hit(r, 10.0, Act::Go(to));
        self.y += 38.0;
    }
    /// The way to such a page: its name, what is there, and how it stands.
    pub fn link(&mut self, to: Page, what: &str, state: &str) {
        let r = rect(self.x, self.y, self.w, 54.0);
        let right = r.right() - IN - 14.0;
        self.icon('\u{E76C}', rect(right, r.y, 14.0, r.h), 10.0, self.pal.dim);
        let sw = if state.is_empty() { 0.0 } else { self.width(state, 12.0, 400) + 8.0 };
        self.line(state, rect(r.x, r.y, right - 8.0 - r.x, r.h), 12.0, 400, self.pal.dim, Align::Right);
        let w = right - 10.0 - sw - r.x - IN;
        self.line(to.name(), rect(r.x + IN, r.y + 9.0, w, 19.0), 13.5, 600, self.pal.text, Align::Left);
        self.line(what, rect(r.x + IN, r.y + 28.0, w, 17.0), 12.0, 400, self.pal.dim, Align::Left);
        self.hit(r, 16.0, Act::Go(to));
        self.y += 54.0;
    }
    /// A number with its two buttons. The one that leads no further is faint.
    pub fn dial(&mut self, m: &Base, d: &'static Dial) {
        const WIDE: f32 = 136.0;
        let (x, w) = (self.x + IN, self.w - 2.0 * IN);
        let y0 = self.y;
        self.line(d.name, rect(x, y0 + 10.0, w - WIDE - 8.0, 28.0), 13.0, 600, self.pal.text, Align::Left);
        let well = rect(x + w - WIDE, y0 + 10.0, WIDE, 28.0);
        self.fill(well, 10.0, self.pal.well);
        for (up, g, at) in [(false, '\u{E738}', well.x + 2.0), (true, '\u{E710}', well.right() - 28.0)] {
            let r = rect(at, well.y + 2.0, 26.0, 24.0);
            let to = d.next(&m.st, up);
            if to.is_some() {
                self.fill(r, 8.0, self.pal.raised);
                self.hit(r, 8.0, Act::Dial(d, up));
            }
            self.icon(g, r, 10.0, if to.is_some() { self.pal.text } else { self.pal.faint });
        }
        let mid = rect(well.x + 30.0, well.y, well.w - 60.0, well.h);
        self.line(&d.words(&m.st), mid, 12.5, if d.changed(&m.st) { 600 } else { 400 }, self.pal.text, Align::Center);
        // How far up it is, as a thin line below the value.
        let line = rect(mid.x + 8.0, well.bottom() - 4.0, mid.w - 16.0, 2.0);
        self.fill(line, 1.0, self.pal.track);
        self.fill(rect(line.x, line.y, line.w * d.level(&m.st), 2.0), 1.0, self.pal.accent);
        self.y = y0 + 42.0;
        self.y += self.para(d.about, x, self.y, w, 12.0, 400, self.pal.dim) + 10.0;
    }
    /// Several of them in one card, and the way back to how they came once one is different.
    pub fn dials(&mut self, m: &Base, name: &str, these: &'static [&'static Dial]) {
        if !name.is_empty() {
            self.heading(name);
        }
        self.card(|ui| {
            ui.y += 2.0;
            for d in these {
                ui.dial(m, d);
            }
            if these.iter().any(|d| d.changed(&m.st)) {
                ui.button("Back to usual", ui.x + IN, false, Some(Act::Reset(these)));
                ui.y += 32.0 + IN;
            }
        });
    }
    /// One of a few.
    pub fn pick(&mut self, names: &[&str], on: Option<usize>, act: impl Fn(usize) -> Act) {
        let well = rect(self.x + IN, self.y, self.w - 2.0 * IN, 32.0);
        self.fill(well, 11.0, self.pal.well);
        for (i, c) in well.inset(3.0, 3.0).columns(names.len(), 0.0).into_iter().enumerate() {
            let is = on == Some(i);
            if is {
                self.fill(c, 8.5, self.pal.raised);
                self.fill(mark(c), 1.25, self.pal.accent);
            }
            self.line(names[i], c, 12.5, if is { 600 } else { 400 }, if is { self.pal.text } else { self.pal.dim }, Align::Center);
            if !is {
                self.hit(c, 8.5, act(i));
            }
        }
        self.y += 32.0;
    }
    /// The same where it cannot be had: faint, with the reason, and nothing happens on a click.
    pub fn denied(&mut self, name: &str, why: &str) {
        let (y0, w) = (self.y, self.w - 2.0 * IN - 54.0);
        let h = self.para(why, self.x + IN, y0 + 33.0, w, 12.0, 400, self.pal.dim);
        self.line(name, rect(self.x + IN, y0 + 12.0, w, 20.0), 13.5, 600, self.pal.dim, Align::Left);
        let x = self.x + self.w - IN - 42.0;
        self.fill(rect(x, y0 + 14.0, 42.0, 24.0), 12.0, self.pal.track);
        self.fill(rect(x + 3.5, y0 + 17.5, 17.0, 17.0), 8.5, self.pal.text.alpha(0.16));
        self.y = y0 + h + 46.0;
    }
    pub fn option(&mut self, m: &Base, id: &str, act: Act, name: &str, what: &str, on: bool) {
        let (y0, w) = (self.y, self.w - 2.0 * IN - 54.0);
        let h = self.para(what, self.x + IN, y0 + 33.0, w, 12.0, 400, self.pal.dim);
        self.line(name, rect(self.x + IN, y0 + 12.0, w, 20.0), 13.5, 600, self.pal.text, Align::Left);
        let r = rect(self.x, y0, self.w, h + 46.0);
        let on = if m.is_busy(id) { !on } else { on };
        self.switch(id, r.right() - IN - 42.0, y0 + 26.0, on);
        self.hit(r, 16.0, act);
        self.y = r.bottom();
    }
    pub fn button(&mut self, label: &str, x: f32, main: bool, act: Option<Act>) -> f32 {
        let r = rect(x, self.y, self.width(label, 13.0, 600) + 28.0, 32.0);
        self.fill(r, 14.0, if main { self.pal.accent } else { self.pal.raised });
        self.line(label, r, 13.0, 600, if main { self.pal.on_accent } else { self.pal.text }, Align::Center);
        if let Some(a) = act {
            self.hit(r, 14.0, a);
        }
        r.right() + GAP
    }
    /// One button; or, once clicked, the question it leads to with its two answers.
    pub fn careful(&mut self, m: &Base, id: &str, label: &str, question: &str, yes: &str, job: Job) {
        let x = self.x + IN;
        if m.is_busy(id) {
            self.button("One moment", x, false, None);
        } else if m.asks(id) {
            self.y += self.para(question, x, self.y, self.w - 2.0 * IN, 12.0, 400, self.pal.text) + 10.0;
            let x = self.button(yes, x, true, Some(Act::Do(job)));
            self.button("Cancel", x, false, Some(Act::Cancel));
        } else {
            self.button(label, x, false, Some(Act::Ask(id.into())));
        }
        self.y += 32.0;
    }
    /// What it does, what you get, what it costs.
    pub fn weigh(&mut self, rows: &[(&str, &str)]) {
        // As wide as the longest word on the left needs.
        let col = if rows.iter().any(|r| r.0.len() > 7) { 82.0 } else { 44.0 };
        for (label, t) in rows {
            self.line(label, rect(self.x + IN, self.y, col, 16.0), 12.0, 600, self.pal.text, Align::Left);
            self.y += self.para(t, self.x + IN + col, self.y, self.w - 2.0 * IN - col, 12.0, 400, self.pal.dim).max(16.0) + 7.0;
        }
    }
    pub fn picture(&self, m: &Base, key: &str, r: Rect) {
        match (self.p, m.icons.get(key)) {
            (Some(p), Some(b)) => p.image_fit(b, r, 1.0),
            _ => self.icon('\u{ECAA}', r, 17.0, self.pal.faint),
        }
    }
    /// An app with its picture, name and one line below. Returns where the row is.
    pub fn app(&self, m: &Base, key: &str, name: &str, sub: &str, right: f32) -> Rect {
        let r = rect(self.x, self.y, self.w, 48.0);
        self.picture(m, key, rect(r.x + IN, r.y + 12.0, 24.0, 24.0));
        let (x, w) = (r.x + IN + 36.0, r.w - 2.0 * IN - 36.0 - right);
        self.line(name, rect(x, r.y + 6.0, w, 19.0), 13.0, 400, self.pal.text, Align::Left);
        self.line(sub, rect(x, r.y + 24.0, w, 17.0), 11.5, 400, self.pal.dim, Align::Left);
        r
    }
}

/// The short line that marks what is chosen.
pub fn mark(c: Rect) -> Rect {
    rect(c.cx() - 8.0, c.bottom() - 4.5, 16.0, 2.5)
}
