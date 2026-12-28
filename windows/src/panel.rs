//! Every setting, down the right of the screen, with the clock beside it changing as you go. It's made for fingers first,
//! because the keyboard may be folded away behind.

use crate::geom::*;
use crate::look::*;
use crate::paper::*;
use crate::swim::*;

const BRIGHT: Rgb = rgb(0x8FDBE6);
const WORDS: Rgb = rgb(0xD3DADE);
const SOFT: Rgb = rgb(0x93A0A6);
const EDGE: Rgb = rgb(0x3C474C);
const TRACK: Rgb = rgb(0x7A868B);
/// How wide it is, in Windows' own units, and how far its words are from its sides.
const WIDE: f32 = 452.;
const SIDE: f32 = 26.;

/// What the page needs to know about the laptop.
#[derive(Clone, Default, Debug)]
pub struct Facts {
    pub lux: Option<f32>,
    pub refused: bool,
    pub demo: bool,
    pub version: String,
}

/// What was asked for.
#[derive(Clone, Debug, PartialEq)]
pub enum Do {
    Look(Box<Look>),
    Demo(bool),
    /// Opens Windows' own page about who may see notifications.
    Allow,
    Close,
}

type Set = fn(&mut Look, i32);

#[derive(Clone)]
enum Hit {
    Set(Set, i32),
    /// Its least and most, and where its line starts and ends.
    Slide(Set, i32, i32, i32, f32, f32),
    Hue(bool, u32),
    Who(bool),
    Person(String),
    Creature(String, Option<Kind>),
    Forget,
    Do(Do),
}

pub struct Panel {
    pub open: bool,
    /// How far out it is, from 0 to 1.
    pub out: f32,
    scroll: f32,
    speed: f32,
    tall: f32,
    seen: f32,
    who: bool,
    person: Option<String>,
    hits: Vec<([f32; 4], Hit)>,
    focus: Option<usize>,
    // Where it is, in dots, and how many dots there are to one of Windows' units.
    left: f32,
    dots: f32,

    held: Option<usize>,
    down: (f32, f32),
    last: (f64, f32),
    moved: i32,
    pub touched: f64,
}

impl Default for Panel {
    fn default() -> Panel {
        #[rustfmt::skip]
        let p = Panel {
            open: false, out: 0., scroll: 0., speed: 0., tall: 0., seen: 0., who: false, person: None, hits: vec![], focus: None, left: 0., dots: 1.,
            held: None, down: (0., 0.), last: (0., 0.), moved: 0, touched: 0.,
        };
        p
    }
}

/// Puts one thing under another, and remembers what can be pressed.
struct Page<'a> {
    c: &'a mut dyn Paper,
    at: Place,
    /// Units of the stage to one of Windows' units.
    e: f32,
    x: f32,
    w: f32,
    y: f32,
    hits: Vec<([f32; 4], Hit)>,
    focus: Option<usize>,
    seen: f32,
    night: f32,
    hue: Rgb,
}

impl Page<'_> {
    fn ink(&self, c: Rgb) -> Rgb {
        let grey = 0.3 * c.0 + 0.55 * c.1 + 0.15 * c.2;
        blend(c, self.hue.times(grey.max(0.25)), self.night)
    }
    fn there(&self, h: f32) -> bool {
        self.y + h > -20. && self.y < self.seen + 20.
    }
    fn card(&mut self, t: &str, font: Font, size: f32, wrap: Option<f32>) -> Card {
        self.c.set(t, font, size * self.e, wrap.map(|w| w * self.e))
    }
    fn put(&mut self, card: &Card, x: f32, y: f32, c: Rgb) {
        let e = self.e;
        let c = self.ink(c);
        self.c.card(card, &self.at, 0, u32::MAX, x * e, y * e, c, 1.);
    }
    fn block(&mut self, to: [f32; 4], round: f32, line: f32, c: Rgb, a: f32) {
        let e = self.e;
        let c = self.ink(c);
        self.c.block(&self.at, to.map(|v| v * e), round * e, line * e, c, a);
    }
    fn text(&mut self, t: &str, font: Font, size: f32, c: Rgb) {
        let card = self.card(t, font, size, Some(self.w));
        let h = card.h / self.e;
        if self.there(h) {
            self.put(&card, self.x, self.y, c);
        }
        self.y += h;
    }
    fn head(&mut self, t: &str) {
        self.y += 34.;
        self.text(t, Font::Light, 22., BRIGHT);
    }
    fn note(&mut self, t: &str) {
        self.y += 8.;
        self.text(t, Font::Regular, 14., SOFT);
    }
    fn hit(&mut self, to: [f32; 4], h: Hit) {
        if self.focus == Some(self.hits.len()) {
            self.block([to[0] - 4., to[1] - 4., to[2] + 8., to[3] + 8.], 18., 2., WORDS, 1.);
        }
        self.hits.push((to, h));
    }
    /// Buttons side by side, all as wide as each other.
    fn row(&mut self, all: Vec<(String, bool, Hit)>, high: f32, each: usize) {
        let gap = 8.;
        let w = (self.w - gap * (each as f32 - 1.)) / each as f32;
        for some in all.chunks(each) {
            for (i, (t, on, h)) in some.iter().enumerate() {
                let to = [self.x + (w + gap) * i as f32, self.y, w, high];
                if self.there(high) {
                    self.block(to, high.min(28.) / 2., 1.2, if *on { BRIGHT } else { EDGE }, 1.);
                    let mut size = 15.;
                    let mut card = self.card(t, Font::Regular, size, None);
                    while card.w / self.e > w - 8. && size > 11. {
                        size -= 1.;
                        card = self.card(t, Font::Regular, size, None);
                    }
                    let (cw, ch) = (card.w / self.e, card.h / self.e);
                    self.put(&card, to[0] + (w - cw) / 2., to[1] + (high - ch) / 2., if *on { BRIGHT } else { SOFT });
                }
                self.hit(to, h.clone());
            }
            self.y += high + gap;
        }
        self.y -= gap;
    }
    fn choose(&mut self, label: &str, all: &[(&str, i32)], now: i32, set: Set, each: usize) {
        self.y += 18.;
        if !label.is_empty() {
            self.text(label, Font::Regular, 16., WORDS);
            self.y += 6.;
        }
        self.row(all.iter().map(|(t, v)| (t.to_string(), *v == now, Hit::Set(set, *v))).collect(), 46., each);
    }
    fn slide(&mut self, label: &str, lo: i32, hi: i32, now: i32, says: &str, set: Set) {
        self.y += 18.;
        let value = self.card(says, Font::Regular, 16., None);
        let card = self.card(label, Font::Regular, 16., None);
        let (vw, h) = (value.w / self.e, card.h / self.e);
        let (x0, x1) = (self.x + 12., self.x + self.w - 12.);
        if self.there(h + 44.) {
            self.put(&card, self.x, self.y, WORDS);
            self.put(&value, self.x + self.w - vw, self.y, BRIGHT);
            let mid = self.y + h + 22.;
            let at = lerp(x0, x1, (now - lo) as f32 / (hi - lo) as f32);
            self.block([x0, mid - 1.5, x1 - x0, 3.], 1.5, 0., TRACK, 0.6);
            self.block([x0, mid - 1.5, (at - x0).max(3.), 3.], 1.5, 0., BRIGHT, 1.);
            self.block([at - 11., mid - 11., 22., 22.], 11., 0., BRIGHT, 1.);
        }
        self.hit([self.x, self.y + h, self.w, 44.], Hit::Slide(set, lo, hi, now, x0, x1));
        self.y += h + 44.;
    }
    fn switch(&mut self, label: &str, on: bool, about: &str, set: Set) {
        self.y += 14.;
        let card = self.card(label, Font::Regular, 16., Some(self.w - 64.));
        let h = (card.h / self.e).max(44.);
        if self.there(h) {
            self.put(&card, self.x, self.y + (h - card.h / self.e) / 2., WORDS);
            let to = [self.x + self.w - 50., self.y + h / 2. - 13., 50., 26.];
            self.block(to, 13., if on { 0. } else { 1.5 }, if on { BRIGHT } else { TRACK }, if on { 0.45 } else { 1. });
            let x = if on { to[0] + 27. } else { to[0] + 5. };
            self.block([x, to[1] + 4., 18., 18.], 9., 0., if on { BRIGHT } else { TRACK }, 1.);
        }
        self.hit([self.x, self.y, self.w, h], Hit::Set(set, !on as i32));
        self.y += h;
        if !about.is_empty() {
            self.y -= 4.;
            self.note(about);
        }
    }
    fn colours(&mut self, label: &str, all: &[(String, u32)], chosen: &[u32], night: bool) {
        self.y += 18.;
        self.text(label, Font::Regular, 16., WORDS);
        self.y += 4.;
        let each = 46.;
        let fit = (self.w / each).floor().max(1.) as usize;
        for some in all.chunks(fit) {
            for (i, (_, c)) in some.iter().enumerate() {
                let to = [self.x - 8. + each * i as f32, self.y, each, each];
                let on = chosen.contains(c);
                if self.there(each) {
                    // Shown as they really are, even while everything else is red.
                    let (e, mid) = (self.e, [to[0] + each / 2., to[1] + each / 2.]);
                    let c = rgb(*c);
                    self.c.oval(&self.at, mid[0] * e, mid[1] * e, 12. * e, 12. * e, c, if on { 1. } else { 0.45 });
                    if on {
                        let ring = [mid[0] - 19., mid[1] - 19., 38., 38.].map(|v| v * e);
                        self.c.block(&self.at, ring, 19. * e, 2. * e, c, 1.);
                    }
                }
                self.hit(to, Hit::Hue(night, *c));
            }
            self.y += each;
        }
    }
    fn link(&mut self, label: &str, about: &str, h: Hit) {
        self.y += 16.;
        let to = [self.x, self.y, self.w, 66.];
        if self.there(66.) {
            self.block(to, 14., 1.2, EDGE, 1.);
            let a = self.card(label, Font::Regular, 16., None);
            let b = self.card(about, Font::Regular, 13.5, None);
            self.put(&a, self.x + 16., self.y + 10., WORDS);
            self.put(&b, self.x + 16., self.y + 34., SOFT);
        }
        self.hit(to, h);
        self.y += 66.;
    }
}

impl Panel {
    pub fn show(&mut self, now: f64) {
        *self = Panel { open: true, out: self.out, touched: now, ..Panel::default() };
    }
    /// How much of the screen is left for the clock, in dots. Nothing's left on a narrow one, so there it goes on top.
    pub fn room(&self, w: f32, dots: f32) -> f32 {
        let panel = (WIDE * dots).min(w);
        if self.open && w - panel > w * 0.45 {
            w - panel
        } else {
            w
        }
    }
    pub fn covers(&self, x: f32) -> bool {
        self.open && x >= self.left
    }

    /// Draws it, and says whether it's still moving.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&mut self, c: &mut dyn Paper, size: (f32, f32), dots: f32, k: f32, look: &Look, facts: &Facts, night: f32, dt: f32) -> bool {
        self.out = ease(self.out, self.open as i32 as f32, dt, 9.);
        if self.out <= 0. {
            return false;
        }
        let wide = (WIDE * dots).min(size.0);
        self.left = size.0 - wide;
        self.dots = dots;
        self.seen = size.1 / dots;
        if self.moved == 0 && self.speed != 0. {
            self.scroll += self.speed * dt;
            self.speed *= (-dt * 3.2).exp();
            if self.speed.abs() < 8. {
                self.speed = 0.;
            }
        }
        let most = (self.tall - self.seen).max(0.);
        if self.scroll < 0. || self.scroll > most {
            self.speed = 0.;
        }
        self.scroll = self.scroll.clamp(0., most);

        let e = dots / k;
        let at = Place::HERE.shift(self.left + wide * (1. - soft(self.out)), 0.).scale(k, k);
        c.block(&at, [0., 0., wide / k, size.1 / k], 0., 0., Rgb::BLACK, 1.);
        let line = blend(EDGE, rgb(look.night_colour).times(0.3), night);
        c.block(&at, [0., 0., e.max(1. / k), size.1 / k], 0., 0., line, 0.8);
        let mut p = Page {
            c,
            at,
            e,
            x: SIDE,
            w: wide / dots - SIDE * 2.,
            y: 24. - self.scroll,
            hits: vec![],
            focus: self.focus,
            seen: self.seen,
            night,
            hue: rgb(look.night_colour),
        };
        if self.who {
            who(&mut p, look, &self.person);
        } else {
            settings(&mut p, look, facts);
        }
        self.tall = p.y + self.scroll + 40.;
        self.hits = p.hits;
        self.speed != 0. || self.out != self.open as i32 as f32
    }

    // Touch and keys

    fn find(&self, x: f32, y: f32) -> Option<usize> {
        let (x, y) = ((x - self.left) / self.dots, y / self.dots);
        self.hits.iter().position(|(b, _)| x >= b[0] && x <= b[0] + b[2] && y >= b[1] && y <= b[1] + b[3])
    }
    pub fn press(&mut self, x: f32, y: f32, now: f64) {
        self.touched = now;
        self.focus = None;
        // Touching a page that's still sliding only stops it.
        self.held = if self.speed.abs() > 60. { None } else { self.find(x, y) };
        self.speed = 0.;
        self.down = (x, y);
        self.last = (now, y);
        self.moved = 0;
    }
    pub fn drag(&mut self, x: f32, y: f32, slop: f32, look: &Look, now: f64) -> Option<Do> {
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
    fn slide(&self, x: f32, look: &Look) -> Option<Do> {
        let Hit::Slide(set, lo, hi, now, x0, x1) = &self.hits.get(self.held?)?.1 else { return None };
        let share = unit(((x - self.left) / self.dots - x0) / (x1 - x0));
        let v = lerp(*lo as f32, *hi as f32, share).round() as i32;
        (v != *now).then(|| change(look, *set, v))
    }
    pub fn lift(&mut self, look: &Look, now: f64) -> Option<Do> {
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
    pub fn wheel(&mut self, by: f32, now: f64) {
        self.touched = now;
        self.scroll += by;
        self.speed = 0.;
    }

    fn act(&mut self, i: usize, look: &Look) -> Option<Do> {
        let hit = self.hits.get(i)?.1.clone();
        let with = |f: &dyn Fn(&mut Look)| {
            let mut l = look.clone();
            f(&mut l);
            Some(Do::Look(Box::new(l)))
        };
        match hit {
            Hit::Set(set, v) => Some(change(look, set, v)),
            Hit::Slide(..) => None,
            Hit::Hue(true, c) => with(&|l| l.night_colour = c),
            Hit::Hue(false, c) => with(&|l| {
                let mut all = l.colours();
                let had = all.contains(&c);
                all.retain(|a| *a != c);
                if l.pulse == Pulse::Off || !had {
                    all.push(c);
                }
                l.set_colours(all);
            }),
            Hit::Who(on) => {
                self.who = on;
                self.person = None;
                self.scroll = 0.;
                self.focus = None;
                None
            }
            Hit::Person(key) => {
                self.person = if self.person.as_ref() == Some(&key) { None } else { Some(key) };
                None
            }
            Hit::Creature(key, k) => {
                self.person = None;
                with(&|l| l.set_who(&key, k))
            }
            Hit::Forget => with(&|l| l.who.clear()),
            Hit::Do(d) => Some(d),
        }
    }

    /// Moves to the next thing that can be pressed, or the one before.
    pub fn next(&mut self, by: i32, now: f64) {
        self.touched = now;
        let n = self.hits.len() as i32;
        if n == 0 {
            return;
        }
        let i = self.focus.map_or(if by > 0 { 0 } else { n - 1 }, |f| (f as i32 + by).rem_euclid(n));
        self.focus = Some(i as usize);
        let b = self.hits[i as usize].0;
        if b[1] < 40. {
            self.scroll += b[1] - 40.;
        } else if b[1] + b[3] > self.seen - 40. {
            self.scroll += b[1] + b[3] - self.seen + 40.;
        }
    }
    pub fn enter(&mut self, look: &Look, now: f64) -> Option<Do> {
        self.touched = now;
        self.act(self.focus?, look)
    }
    /// Moves whichever slider it's on along a bit.
    pub fn nudge(&mut self, by: i32, look: &Look, now: f64) -> Option<Do> {
        self.touched = now;
        let Hit::Slide(set, lo, hi, v, ..) = &self.hits.get(self.focus?)?.1 else { return None };
        let step = ((hi - lo) / 20).max(1);
        Some(change(look, *set, (v + by * step).clamp(*lo, *hi)))
    }
    /// Goes back from the list of people. False if it was already on the main page.
    pub fn back(&mut self) -> bool {
        let was = self.who;
        self.who = false;
        self.scroll = 0.;
        was
    }
}

fn change(look: &Look, set: Set, v: i32) -> Do {
    let mut l = look.clone();
    set(&mut l, v);
    l.brightest = l.brightest.max(l.darkest);
    Do::Look(Box::new(l))
}

fn settings(p: &mut Page, l: &Look, f: &Facts) {
    let demo = if f.demo { "Stop the examples" } else { "Try with examples" };
    p.row(vec![("Done".into(), true, Hit::Do(Do::Close)), (demo.into(), f.demo, Hit::Do(Do::Demo(!f.demo)))], 50., 2);
    if f.refused {
        p.head("Before you start");
        p.note("Windows isn't letting Vigil see your notifications. In the page that this opens, turn on notification access, and let desktop apps have it too. Vigil can't go online, so they stay on this laptop.");
        p.y += 12.;
        p.row(vec![("Open Windows' setting".into(), true, Hit::Do(Do::Allow))], 50., 1);
    }

    p.head("Scene");
    let all: Vec<_> = World::ALL.iter().enumerate().map(|(i, w)| (w.scene().label, i as i32)).collect();
    let now = World::ALL.iter().position(|w| *w == l.world).unwrap_or(0) as i32;
    p.y -= 6.;
    p.choose("", &all, now, |l, v| l.world = World::ALL[v as usize], 3);
    if l.world == World::Forest {
        p.slide("Moonlight", 15, 100, l.moon, &format!("{}%", l.moon), |l, v| l.moon = v);
        p.choose("Light from their eyes", &[("Their colour", 1), ("Plain", 0)], l.own_light as i32, |l, v| l.own_light = v == 1, 2);
    }

    p.head("Clock");
    let pulse = [Pulse::Always, Pulse::Arrive, Pulse::Off];
    let now = pulse.iter().position(|q| *q == l.pulse).unwrap_or(1) as i32;
    p.choose("Pulse", &[("Always", 0), ("On arrival", 1), ("Off", 2)], now, |l, v| l.pulse = [Pulse::Always, Pulse::Arrive, Pulse::Off][v as usize], 3);
    let all = l.colours();
    if l.pulse == Pulse::Off {
        p.colours("Colour", &palette(l.world), &all[all.len() - 1..], false);
        p.slide("Brightness", 10, 100, l.brightest, &format!("{}%", l.brightest), |l, v| {
            l.brightest = v;
            l.darkest = l.darkest.min(v);
        });
    } else {
        p.colours("Colours it breathes through", &palette(l.world), &all, false);
        p.slide("Darkest", 10, 80, l.darkest, &format!("{}%", l.darkest), |l, v| l.darkest = v);
        p.slide("Brightest", 30, 100, l.brightest.max(30), &format!("{}%", l.brightest), |l, v| l.brightest = v);
        p.slide("One breath", 4, 30, l.breath, &format!("{} seconds", l.breath), |l, v| l.breath = v);
    }
    p.choose("Numbers", &[("Thin", 200), ("Light", 300), ("Regular", 400), ("Bold", 500)], l.weight, |l, v| l.weight = v, 4);
    p.slide("Size", 60, 115, l.size, &format!("{}%", l.size), |l, v| l.size = v);
    p.switch("Show the date", l.date, "", |l, v| l.date = v == 1);

    let (many, one) = match l.world.scene().habitat {
        Habitat::Sea => ("Creatures", "creature"),
        Habitat::Space => ("Objects", "object"),
        Habitat::Wood => ("Animals", "animal"),
    };
    p.head(many);
    p.switch("Keep them moving", l.moving, "They cross slowly, leave one side and come back on the other. Turning this off uses less battery.", |l, v| l.moving = v == 1);
    if l.moving {
        p.slide("Speed", 40, 250, l.speed, &format!("{}%", l.speed), |l, v| l.speed = v);
    }
    p.choose("Colours", &[("Their own", 0), ("Match the clock", 1)], l.matching as i32, |l, v| l.matching = v == 1, 2);
    let known = l.who.len();
    let about = if known == 0 { "Fills in as people write to you".to_string() } else { format!("{known} so far") };
    p.link(&format!("Who's which {one}"), &about, Hit::Who(true));

    p.head("Notifications");
    p.choose("When you tap one", &[("Full message", 0), ("Name only", 1)], l.names_only as i32, |l, v| l.names_only = v == 1, 2);
    p.note("You can also switch this from the clock: tap the dark, then the first button.");

    p.head("In a dim room");
    let dims = [Dim::Sensor, Dim::Hours, Dim::Always, Dim::Never];
    let now = dims.iter().position(|d| *d == l.dim).unwrap_or(0) as i32;
    let set: Set = |l, v| l.dim = [Dim::Sensor, Dim::Hours, Dim::Always, Dim::Never][v as usize];
    p.choose("Change colour when it's dim", &[("By the light", 0), ("By the hour", 1), ("Always", 2), ("Never", 3)], now, set, 4);
    if l.dim == Dim::Sensor {
        if let Some(lux) = f.lux {
            p.slide("Change when the room is darker than", 1, 60, l.night_lux, &l.night_lux.to_string(), |l, v| l.night_lux = v);
            p.note(&format!("The room is at {} now.", lux.round()));
        } else {
            p.note("Vigil can't find a light sensor, so it goes by the hour.");
        }
    }
    if l.dim == Dim::Hours || l.dim == Dim::Sensor && f.lux.is_none() {
        p.slide("From", 0, 23, l.from, &format!("{:02}:00", l.from), |l, v| l.from = v);
        p.slide("Until", 0, 23, l.until, &format!("{:02}:00", l.until), |l, v| l.until = v);
    }
    if l.dim != Dim::Never {
        let all: Vec<_> = NIGHT.iter().map(|c| (c.0.to_string(), c.1)).collect();
        p.colours("Colour", &all, &[l.night_colour], true);
        p.slide("Brightness", 5, 100, l.night_level, &format!("{}%", l.night_level), |l, v| l.night_level = v);
        let shows = [NightShow::Same, NightShow::Names, NightShow::Nothing];
        let now = shows.iter().position(|s| *s == l.night_show).unwrap_or(0) as i32;
        let set: Set = |l, v| l.night_show = [NightShow::Same, NightShow::Names, NightShow::Nothing][v as usize];
        p.choose("Notifications", &[("As usual", 0), ("Names only", 1), ("Hide them", 2)], now, set, 3);
    }

    p.head("Screen and battery");
    p.slide("Overall brightness", 20, 100, l.screen, &format!("{}%", l.screen), |l, v| l.screen = v);
    p.choose("Smoothness while they drift", &[("30 Hz", 30), ("60 Hz", 60), ("120 Hz", 120)], l.frames, |l, v| l.frames = v, 3);
    p.note("Lower is cooler and easier on the battery. Anything you touch is always as smooth as the screen can go, and with only the clock on it draws once a minute.");
    p.switch("Ease off on battery", l.ease, "No more than 60 Hz when it isn't plugged in, and 30 Hz while Windows is saving energy.", |l, v| l.ease = v == 1);
    let awake = [Awake::Always, Awake::Plugged, Awake::Never];
    let now = awake.iter().position(|a| *a == l.awake).unwrap_or(1) as i32;
    let set: Set = |l, v| l.awake = [Awake::Always, Awake::Plugged, Awake::Never][v as usize];
    p.choose("Keep the screen on", &[("Always", 0), ("When plugged in", 1), ("Never", 2)], now, set, 3);
    p.note("While Vigil keeps the screen on, the laptop doesn't lock itself either. To lock it, press Windows and L, or its power button.");
    let last = if l.session.is_empty() { "After the clock has been on for a few minutes, how the battery went shows here.".into() } else { format!("Last time: {}", l.session) };
    p.note(&last);

    p.head("Opening by itself");
    p.choose("When nobody has used the laptop for", &[("Never", 0), ("5 min", 5), ("10 min", 10), ("20 min", 20)], l.idle, |l, v| l.idle = v, 4);
    p.note("Only while it's plugged in, and not during a video or a call. It closes again when you use the keyboard or the mouse. For this, Vigil starts with Windows and waits by the clock at the bottom of the screen.");

    p.head("About");
    p.note(&format!("Vigil {} for Windows. It has no way to go online, and messages are never written down. What's kept is these settings, and which {one} belongs to which name.", f.version));
    p.note("The typeface is Saira, under the SIL Open Font License.");
}

fn who(p: &mut Page, l: &Look, open: &Option<String>) {
    let h = l.world.scene().habitat;
    let one = match h {
        Habitat::Sea => "creature",
        Habitat::Space => "object",
        Habitat::Wood => "animal",
    };
    p.row(vec![("Back".into(), true, Hit::Who(false)), ("Forget everyone".into(), false, Hit::Forget)], 50., 2);
    p.head(&format!("Who's which {one}"));
    if l.who.is_empty() {
        p.note(&format!("Nobody yet. Everyone who writes to you gets {} {one} of their own, and you can change it here.", if one == "creature" { "a" } else { "an" }));
    }
    let mut all: Vec<_> = l.who.iter().collect();
    all.sort_by_key(|(_, w)| w.name.to_lowercase());
    for (key, w) in all {
        let now = if w.hidden { None } else { w.get(h) };
        let says = if w.hidden { "Not shown" } else { now.map_or("Not met here yet", |k| k.about().label) };
        p.link(&w.name, says, Hit::Person(key.clone()));
        if open.as_ref() == Some(key) {
            p.y += 8.;
            let mut row: Vec<_> = l.world.kinds().into_iter().map(|k| (k.about().label.to_string(), now == Some(k), Hit::Creature(key.clone(), Some(k)))).collect();
            row.push(("Don't show".into(), w.hidden, Hit::Creature(key.clone(), None)));
            p.row(row, 46., 2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SIZE: (f32, f32) = (2880., 1800.);

    fn draw(p: &mut Panel, l: &Look) -> Nothing {
        let mut c = Nothing::default();
        for _ in 0..40 {
            c = Nothing::default();
            p.draw(&mut c, SIZE, 2., 2.88, l, &Facts { lux: Some(120.), version: "0".into(), ..Facts::default() }, 0., 0.05);
        }
        c
    }
    fn shown() -> Panel {
        let mut p = Panel::default();
        p.show(0.);
        p
    }
    /// Presses the middle of whatever [which] finds, scrolling to it first.
    fn tap(p: &mut Panel, l: &Look, which: impl Fn(&Hit) -> bool) -> Option<Do> {
        let b = p.hits.iter().find(|h| which(&h.1)).expect("it's on the page").0;
        p.scroll += b[1] - 300.;
        draw(p, l);
        let b = p.hits.iter().find(|h| which(&h.1)).unwrap().0;
        let (x, y) = (p.left + (b[0] + b[2] / 2.) * p.dots, (b[1] + b[3] / 2.) * p.dots);
        p.press(x, y, 1.);
        p.lift(l, 1.05)
    }

    #[test]
    fn every_setting_can_be_reached_and_changes_something() {
        for world in World::ALL {
            for pulse in [Pulse::Arrive, Pulse::Off] {
                let l = Look { world, pulse, dim: Dim::Hours, ..Look::default() };
                let mut p = shown();
                draw(&mut p, &l);
                let n = p.hits.len();
                assert!(n > 40);
                for i in 0..n {
                    let mut p = shown();
                    draw(&mut p, &l);
                    let (b, h) = p.hits[i].clone();
                    assert!(b[0] >= 0. && b[0] + b[2] <= WIDE && b[3] >= 44., "too small or off the side: {b:?}");
                    if let Hit::Set(set, v) = h {
                        assert!(matches!(change(&l, set, v), Do::Look(_)));
                    }
                }
            }
        }
    }

    #[test]
    fn tapping_a_scene_changes_it() {
        let l = Look::default();
        let mut p = shown();
        draw(&mut p, &l);
        let r = tap(&mut p, &l, |h| matches!(h, Hit::Set(_, 4)));
        let Some(Do::Look(n)) = r else { panic!("{r:?}") };
        assert_eq!(World::Forest, n.world);
    }

    #[test]
    fn a_slider_follows_your_finger_and_a_scroll_leaves_it_alone() {
        let l = Look::default();
        let mut p = shown();
        draw(&mut p, &l);
        let size = |h: &Hit| matches!(h, Hit::Slide(_, 60, 115, ..));
        let i = p.hits.iter().position(|h| size(&h.1)).unwrap();
        p.scroll += p.hits[i].0[1] - 300.;
        draw(&mut p, &l);
        let b = p.hits[i].0;
        let at = |s: f32| (p.left + (b[0] + b[2] * s) * p.dots, (b[1] + 20.) * p.dots);
        let ((x0, y0), (x1, _)) = (at(0.7), at(0.));
        p.press(x0, y0, 1.);
        let Some(Do::Look(n)) = p.drag(x1, y0, 10., &l, 1.1) else { panic!() };
        assert_eq!(60, n.size);
        assert_eq!(None, p.lift(&l, 1.2));
        let was = p.scroll;
        p.press(x0, y0, 2.);
        assert_eq!(None, p.drag(x0 + 5., y0 - 200., 10., &l, 2.1));
        assert_eq!(None, p.lift(&l, 2.2));
        draw(&mut p, &l);
        assert!((p.scroll - was - 100.).abs() < 1.);
    }

    #[test]
    fn the_last_colour_cant_be_taken_away() {
        let mut l = Look::default();
        l.set_colours(vec![0x2FDFE4]);
        let mut p = shown();
        draw(&mut p, &l);
        let Some(Do::Look(n)) = tap(&mut p, &l, |h| matches!(h, Hit::Hue(false, 0x2FDFE4))) else { panic!() };
        assert_eq!(vec![0x2FDFE4], n.colours());
    }

    #[test]
    fn someone_can_become_something_else() {
        let mut l = Look::default();
        l.creature("a", "Alex");
        let mut p = shown();
        draw(&mut p, &l);
        assert_eq!(None, tap(&mut p, &l, |h| matches!(h, Hit::Who(true))));
        let c = draw(&mut p, &l);
        assert!(c.put.iter().any(|t| t.0 == "Alex"));
        tap(&mut p, &l, |h| matches!(h, Hit::Person(_)));
        draw(&mut p, &l);
        let Some(Do::Look(n)) = tap(&mut p, &l, |h| matches!(h, Hit::Creature(_, Some(Kind::Whale)))) else { panic!() };
        assert_eq!(Some(Kind::Whale), n.who["a"].get(Habitat::Sea));
        assert!(p.back() && !p.back());
    }

    #[test]
    fn it_can_be_used_with_only_a_keyboard() {
        let l = Look::default();
        let mut p = shown();
        draw(&mut p, &l);
        for _ in 0..p.hits.len() {
            p.next(1, 1.);
            draw(&mut p, &l);
            let b = p.hits[p.focus.unwrap()].0;
            assert!(b[1] >= 0. && b[1] + b[3] <= p.seen, "it's off the page: {b:?}");
        }
        p.focus = Some(0);
        assert_eq!(Some(Do::Close), p.enter(&l, 1.));
    }
}
