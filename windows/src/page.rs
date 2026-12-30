//! What the set-up page and the words for changing the clock have in common: putting one thing under another, knowing
//! what's under a finger, and doing it all from a keyboard too.

use crate::geom::*;
use crate::kit::Pack;
use crate::look::Look;
use crate::paper::*;
use std::rc::Rc;

pub const WORDS: Rgb = rgb(0xD3DADE);
pub const TRACK: Rgb = rgb(0x7A868B);

/// What the pages need to know about the laptop.
#[derive(Clone, Default, Debug)]
pub struct Facts {
    pub lux: Option<f32>,
    pub refused: bool,
    pub demo: bool,
    pub version: String,
    /// How many times a second the screen changes, and how many the controls managed the last time they slid.
    pub hertz: i32,
    pub most: i32,
    pub boosted: bool,
    pub smooth: i32,
    /// When each of Vigil's own backups was made, and why. The newest comes first.
    pub kept: Vec<(String, String)>,
    /// What the folder's called that they also go to, or nothing.
    pub folder: String,
}

/// A set-up that somebody has opened, and what there is to say about it.
#[derive(Clone, Debug, PartialEq)]
pub struct Asked {
    pub pack: Pack,
    /// When it was saved.
    pub when: String,
    /// Things here have changed since then.
    pub older: bool,
}

/// What was asked for.
#[derive(Clone, Debug, PartialEq)]
pub enum Do {
    Look(Box<Look>),
    Demo(bool),
    /// Opens Windows' own page about who may see notifications.
    Allow,
    /// Changing how it looks, over the clock itself.
    Edit,
    Setup,
    Close,
    /// Puts the whole set-up where it can be sent from, with everybody in it or without.
    Send(bool),
    /// Lets you find one that has come from another device.
    Open,
    BackUp,
    Folder,
    /// Uses this set-up from now on: all of it if it's a backup, or else all but what's about this laptop.
    Use(Box<Pack>, bool),
    /// Puts back one of Vigil's own, by where it is in the list.
    PutBack(usize),
}

/// Somewhere else in the same page.
#[derive(Clone, Debug, PartialEq)]
pub enum Go {
    Tab(usize),
    Surprise,
    To(Sheet),
    Person(String),
}

/// The set-up page is a few pages.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Sheet {
    #[default]
    Main,
    People,
    Send,
    Backups,
    PutBack(usize),
    /// Whether to use a set-up that's been opened.
    Asked,
    /// Something that went well, or didn't.
    Said,
}

pub type Set = fn(&mut Look, i32);

#[derive(Clone)]
pub enum Hit {
    Set(Set, i32),
    Tap(Rc<dyn Fn(&mut Look)>),
    /// Its least and most, where it is now, and where its line starts and ends.
    Slide(Set, i32, i32, i32, f32, f32),
    Go(Go),
    Do(Do),
}

pub enum Then {
    Do(Do),
    Go(Go),
}

/// Whatever a finger, a pen, a mouse or a keyboard is up to.
pub struct Hands {
    pub hits: Vec<([f32; 4], Hit)>,
    pub focus: Option<usize>,
    /// Where the page starts, in dots, and how many dots there are to one of Windows' units.
    pub left: f32,
    pub dots: f32,
    pub scroll: f32,
    speed: f32,
    /// How much further a wheel, a touchpad or a key has asked it to go. It glides there instead of jumping.
    owed: f32,
    /// How many of them scroll, and between which heights those can be seen.
    pub moving: usize,
    pub seen: (f32, f32),
    held: Option<usize>,
    /// How far along its line a finger has pulled something, from 0 to 1. What it sets is in whole numbers, but the handle
    /// stays under the finger.
    pull: f32,
    down: (f32, f32),
    last: (f64, f32),
    moved: i32,
    pub touched: f64,
}
impl Default for Hands {
    fn default() -> Hands {
        #[rustfmt::skip]
        let h = Hands {
            hits: vec![], focus: None, left: 0., dots: 1., scroll: 0., speed: 0., owed: 0., moving: usize::MAX, seen: (0., 1e6), held: None, pull: 0., down: (0., 0.), last: (0., 0.), moved: 0, touched: 0.,
        };
        h
    }
}

impl Hands {
    pub fn new(now: f64) -> Hands {
        Hands { touched: now, ..Hands::default() }
    }
    /// Lets it carry on after a flick. [tall] is how long everything that scrolls is altogether.
    pub fn drift(&mut self, tall: f32, dt: f32) {
        if self.moved == 0 && self.speed != 0. {
            self.scroll += self.speed * dt;
            self.speed *= (-dt * 3.2).exp();
            if self.speed.abs() < 8. {
                self.speed = 0.;
            }
        }
        let part = if self.owed.abs() < 0.3 { self.owed } else { self.owed * (1. - (-dt * 16.).exp()) };
        self.scroll += part;
        self.owed -= part;
        let most = (tall - (self.seen.1 - self.seen.0)).max(0.);
        if self.scroll < 0. || self.scroll > most {
            self.speed = 0.;
            self.owed = 0.;
        }
        self.scroll = self.scroll.clamp(0., most);
    }
    pub fn drifting(&self) -> bool {
        self.speed != 0. || self.owed != 0.
    }

    pub fn find(&self, x: f32, y: f32) -> Option<usize> {
        let (x, y) = ((x - self.left) / self.dots, y / self.dots);
        let there = |i: usize| i >= self.moving || y >= self.seen.0 && y <= self.seen.1;
        self.hits.iter().enumerate().position(|(i, (b, _))| there(i) && x >= b[0] && x <= b[0] + b[2] && y >= b[1] && y <= b[1] + b[3])
    }
    pub fn press(&mut self, x: f32, y: f32, now: f64) {
        self.touched = now;
        self.focus = None;
        // Touching a page that's still sliding only stops it.
        self.held = if self.speed.abs() > 60. || self.owed.abs() > 8. { None } else { self.find(x, y) };
        self.speed = 0.;
        self.owed = 0.;
        self.down = (x, y);
        self.last = (now, y);
        self.moved = 0;
    }
    pub fn drag(&mut self, x: f32, y: f32, slop: f32, look: &Look, now: f64) -> Option<Then> {
        self.touched = now;
        let (dx, dy) = (x - self.down.0, y - self.down.1);
        if self.moved == 0 && dx.hypot(dy) > slop {
            self.moved = if dx.abs() > dy.abs() { 1 } else { 2 };
        }
        if self.moved == 2 {
            let by = (self.last.1 - y) / self.dots;
            self.scroll += by;
            let dt = (now - self.last.0).max(0.001) as f32;
            self.speed = lerp(self.speed, by / dt, 0.5).clamp(-4000., 4000.);
        }
        self.last = (now, y);
        if self.moved == 1 {
            return self.slide(x, look);
        }
        None
    }
    /// Which slider's being pulled, and how far along it is.
    pub fn pulled(&self) -> Option<(usize, f32)> {
        self.held.filter(|_| self.moved == 1).map(|i| (i, self.pull))
    }
    fn slide(&mut self, x: f32, look: &Look) -> Option<Then> {
        let Hit::Slide(set, lo, hi, now, x0, x1) = &self.hits.get(self.held?)?.1 else { return None };
        let share = unit(((x - self.left) / self.dots - x0) / (x1 - x0));
        self.pull = share;
        let v = lerp(*lo as f32, *hi as f32, share).round() as i32;
        (v != *now).then(|| Then::Do(change(look, |l| set(l, v))))
    }
    pub fn lift(&mut self, look: &Look, now: f64) -> Option<Then> {
        self.touched = now;
        let (held, moved) = (self.held.take(), self.moved);
        self.moved = 0;
        if now - self.last.0 > 0.08 {
            self.speed = 0.;
        }
        if moved != 0 {
            return None;
        }
        self.speed = 0.;
        let i = held?;
        if matches!(self.hits.get(i)?.1, Hit::Slide(..)) {
            self.held = Some(i);
            let r = self.slide(self.down.0, look);
            self.held = None;
            return r;
        }
        self.act(i, look)
    }
    /// Back to the start, with nothing still on its way.
    pub fn top(&mut self) {
        (self.scroll, self.speed, self.owed) = (0., 0., 0.);
    }
    pub fn wheel(&mut self, by: f32, now: f64) {
        self.touched = now;
        // Turning back stops it at once, rather than after it has finished going the other way.
        self.owed = if self.owed * by < 0. { by } else { self.owed + by };
        self.speed = 0.;
    }
    fn act(&self, i: usize, look: &Look) -> Option<Then> {
        match self.hits.get(i)?.1.clone() {
            Hit::Set(set, v) => Some(Then::Do(change(look, |l| set(l, v)))),
            Hit::Tap(f) => Some(Then::Do(change(look, |l| f(l)))),
            Hit::Slide(..) => None,
            Hit::Go(g) => Some(Then::Go(g)),
            Hit::Do(d) => Some(Then::Do(d)),
        }
    }

    /// Moves to the next thing that can be pressed, or the one before.
    pub fn next(&mut self, by: i32, now: f64) {
        self.touched = now;
        let n = self.hits.len() as i32;
        if n == 0 {
            return;
        }
        let i = self.focus.map_or(if by > 0 { 0 } else { n - 1 }, |f| (f as i32 + by).rem_euclid(n)) as usize;
        self.focus = Some(i);
        let b = self.hits[i].0;
        if i >= self.moving {
            return;
        }
        let gap = 40f32.min((self.seen.1 - self.seen.0) * 0.15);
        if b[1] < self.seen.0 + gap {
            self.owed = b[1] - self.seen.0 - gap;
        } else if b[1] + b[3] > self.seen.1 - gap {
            self.owed = b[1] + b[3] - self.seen.1 + gap;
        }
    }
    pub fn enter(&mut self, look: &Look, now: f64) -> Option<Then> {
        self.touched = now;
        self.act(self.focus?, look)
    }
    /// Moves whichever slider it's on along a bit. None if it isn't on one.
    pub fn nudge(&mut self, by: i32, look: &Look, now: f64) -> Option<Then> {
        self.touched = now;
        let Hit::Slide(set, lo, hi, v, ..) = &self.hits.get(self.focus?)?.1 else { return None };
        let (step, set) = (((hi - lo) / 20).max(1), *set);
        let v = (v + by * step).clamp(*lo, *hi);
        Some(Then::Do(change(look, |l| set(l, v))))
    }
}

pub fn change(look: &Look, f: impl FnOnce(&mut Look)) -> Do {
    let mut l = look.clone();
    f(&mut l);
    l.brightest = l.brightest.max(l.darkest);
    Do::Look(Box::new(l))
}

/// Puts one thing under another, and remembers what can be pressed. Everything's in Windows' own units.
pub struct Page<'a> {
    pub pull: Option<(usize, f32)>,
    pub c: &'a mut dyn Paper,
    pub at: Place,
    /// Units of the stage to one of Windows' units.
    pub e: f32,
    pub x: f32,
    pub w: f32,
    pub y: f32,
    pub hits: Vec<([f32; 4], Hit)>,
    pub focus: Option<usize>,
    /// Between which heights anything can be seen.
    pub seen: (f32, f32),
    pub night: f32,
    pub hue: Rgb,
    pub alpha: f32,
}

impl Page<'_> {
    pub fn ink(&self, c: Rgb) -> Rgb {
        if c == Rgb::BLACK {
            return c;
        }
        let grey = 0.3 * c.0 + 0.55 * c.1 + 0.15 * c.2;
        blend(c, self.hue.times(grey.max(0.25)), self.night)
    }
    pub fn there(&self, h: f32) -> bool {
        self.y + h > self.seen.0 - 20. && self.y < self.seen.1 + 20.
    }
    pub fn card(&mut self, t: &str, font: Font, size: f32, wrap: Option<f32>) -> Card {
        self.c.set(t, font, size * self.e, wrap.map(|w| w * self.e))
    }
    pub fn put(&mut self, card: &Card, x: f32, y: f32, c: Rgb) {
        let e = self.e;
        let c = self.ink(c);
        self.c.card(card, &self.at, 0, u32::MAX, x * e, y * e, c, self.alpha);
    }
    pub fn block(&mut self, to: [f32; 4], round: f32, line: f32, c: Rgb, a: f32) {
        let e = self.e;
        let c = self.ink(c);
        self.c.block(&self.at, to.map(|v| v * e), round * e, line * e, c, a * self.alpha);
    }
    /// A dot of colour, shown as it really is even while everything else is red.
    pub fn spot(&mut self, x: f32, y: f32, c: u32, on: bool, big: f32) {
        let (e, c, a) = (self.e, rgb(c), self.alpha);
        self.c.oval(&self.at, x * e, y * e, big * e, big * e, c, a * if on { 1. } else { 0.5 });
        if on {
            self.c.ring(&self.at, x * e, y * e, (big + 6.5) * e, (big + 6.5) * e, 1.4 * e, c, a);
        }
    }
    pub fn hit(&mut self, to: [f32; 4], h: Hit) {
        if self.focus == Some(self.hits.len()) {
            self.block([to[0] - 2., to[1] - 2., to[2] + 4., to[3] + 4.], 16., 1.5, WORDS, 0.8);
        }
        self.hits.push((to, h));
    }
}
