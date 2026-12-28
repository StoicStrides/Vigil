//! The time, and everybody who's waiting, on a screen that's otherwise switched off. This follows NightView.kt in the
//! phone's version.
//!
//! It only draws when something has changed. With nobody waiting and the clock at rest that's once a minute. Everything
//! lively is a reaction to something, and then it stops.

use crate::art::Art;
use crate::geom::*;
use crate::look::{Look, NightShow, Pulse};
use crate::mail::Mail;
use crate::paper::*;
use crate::swim::*;
use std::rc::Rc;

/// The most that are ever on the screen at once.
pub const MOST: usize = 8;
const MOONLIGHT: Rgb = rgb(0xC4DAF2);
const PLAIN: Rgb = rgb(0xD6E2EC);
/// How far something has to be swiped before letting go sends it away.
const AWAY: f32 = 84.;
/// How long a message stays open, and how long the buttons do, if nobody touches them.
const READING: f64 = 60.;
const MENU: f64 = 7.;

/// What time it is, as far as the screen is concerned.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Now {
    /// Minutes since 1970, with how far through this one it is.
    pub minute: f64,
    pub text: String,
    pub date: String,
}

/// Something that the view can't do by itself.
#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    Clear(Mail),
    NamesOnly,
    Settings,
    Close,
}

struct One {
    mail: Mail,
    swim: Swimmer,
    read: f32,
    push: f32,
    /// How far it has been dragged, and how fast it's springing back.
    drag: f32,
    spring: f32,
    held: bool,
    flip: f32,
    tag_x: Option<f32>,
    tag: f32,
    /// Swiped away, or dealt with somewhere else.
    sent: i32,
    leaving: bool,
    out: f32,
    /// Just been touched, which it notices.
    poke: f32,
    /// The anglerfish keeps to the dark at first, so that all you see is its light.
    body: f32,
    x: f32,
    y: f32,
    /// Where it was last seen, and how clearly, for the light that it gives off.
    lamp: (f32, f32, f32),
    /// Its name, in one line or two, and how big and how wide that is.
    name: String,
    rest: String,
    point: f32,
    half: f32,
    named: bool,
}
impl One {
    fn here(&self) -> bool {
        !self.leaving && self.sent == 0
    }
}

struct Page {
    card: Card,
    size: f32,
}

pub struct View {
    pub look: Rc<Look>,
    /// Somebody new was given a creature, which is worth remembering.
    pub learned: bool,
    pub art: Art,
    /// Shows examples, instead of what's really waiting.
    pub demo: bool,
    pub asks: Vec<Ask>,
    /// Set by whoever knows how dark the room is.
    pub dark: bool,
    /// The most pictures a second that there's enough power for.
    pub most_frames: i32,
    mail: Vec<Mail>,
    /// Who's waiting has changed since it was last drawn.
    stale: bool,
    ones: Vec<One>,
    waiting: usize,
    reading: Option<u64>,
    opened: f64,
    page: Option<Page>,
    scroll: f32,
    night: f32,

    // Where the stage is on the screen.
    pub k: f32,
    pub wide: f32,
    tall: f32,
    top: f32,
    size: (f32, f32),

    last: Option<f64>,
    noticed: f64,
    touched: f64,
    started: bool,
    amp: f32,
    phase: f32,
    high: f32,
    place: f32,
    grown: f32,
    /// Lighting up, and the light that runs across the numbers when something happens.
    lit: f32,
    sweep: f32,
    sweep_way: i32,
    minute: i64,
    text: String,
    today: String,
    before: String,
    change: f32,
    roam: Option<(f32, f32)>,
    side: bool,
    menu: f32,
    menu_until: f64,
    buttons: Vec<([f32; 4], Ask)>,
    next_id: u64,
    pub seed: u64,

    // Touch
    from: Option<u64>,
    down: (f32, f32),
    last_y: f32,
    moved: i32,
    track: Vec<(f64, f32)>,
}

impl View {
    pub fn new(look: Look) -> View {
        let phase = look.colours().len() as f32 - 0.6;
        #[rustfmt::skip]
        let v = View {
            look: Rc::new(look), learned: false, art: Art::new(), demo: false, asks: vec![], dark: false, most_frames: 120, mail: vec![], stale: true, ones: vec![], waiting: 0, reading: None, opened: 0., page: None, scroll: 0., night: 0.,
            k: 1., wide: 1000., tall: TALL, top: 0., size: (0., 0.), last: None, noticed: f64::MIN, touched: f64::MIN, started: false, amp: 1., phase, high: 1., place: 0., grown: 0.,
            lit: 0., sweep: 2., sweep_way: 1, minute: -1, text: String::new(), today: String::new(), before: String::new(), change: 1., roam: None, side: false, menu: 0., menu_until: f64::MIN, buttons: vec![],
            next_id: 1, seed: 1, from: None, down: (0., 0.), last_y: 0., moved: 0, track: vec![],
        };
        v
    }

    /// Fits the stage to a screen of any shape. Most of them only get more or less room at the sides. On one that's stood
    /// upright there's more dark above and below, and the trees are brought closer until they fill it.
    pub fn resize(&mut self, w: f32, h: f32) {
        if self.size == (w, h) || w < 1. || h < 1. {
            return;
        }
        self.size = (w, h);
        self.fit();
        self.restart();
    }
    fn fit(&mut self) {
        let (w, h) = self.size;
        self.k = if self.look.world == World::Forest { (h / TALL).max(w / (trees::PAINTED - 60.)) } else { (h / TALL).min(w / 640.) };
        self.wide = w / self.k;
        self.tall = h / self.k;
        // Anything that doesn't fit comes off the tops of the trees.
        self.top = if self.tall < TALL { self.tall - TALL } else { (self.tall - TALL) / 2. };
    }

    /// Everyone's put back where they'd be if it had just been opened.
    fn restart(&mut self) {
        self.ones.clear();
        self.reading = None;
        self.from = None;
        self.started = false;
        self.roam = None;
        self.minute = -1;
        self.stale = true;
    }

    pub fn set_look(&mut self, look: Look, now: f64) {
        let world = self.look.world;
        self.look = Rc::new(look);
        self.stale = true;
        if self.look.world != world {
            self.fit();
            self.restart();
            self.lit = 0.;
            self.grown = 0.;
            self.phase = self.look.colours().len() as f32 - 0.6;
        }
        if self.demo {
            self.shimmer(1);
            self.noticed = now;
        }
        self.ones.iter_mut().for_each(|o| o.named = false);
    }

    /// It has just come back into view, so time hasn't been passing.
    pub fn wake(&mut self) {
        self.last = None;
    }
    /// Lights up from nothing again.
    pub fn open(&mut self) {
        self.lit = 0.;
        self.grown = 0.;
        self.menu = 0.;
        self.menu_until = f64::MIN;
        self.restart();
    }

    fn shimmer(&mut self, way: i32) {
        self.sweep = -0.25;
        self.sweep_way = way;
    }

    // Who's here

    pub fn set_mail(&mut self, mail: Vec<Mail>) {
        self.stale |= self.mail != mail;
        self.mail = mail;
    }
    pub fn mail(&self) -> &[Mail] {
        &self.mail
    }

    fn sync(&mut self, c: &mut dyn Paper, now: f64) {
        self.stale = false;
        let mut all = vec![];
        for m in &self.mail {
            let kind = match m.key.strip_prefix("sample:") {
                Some(n) => Some(self.look.world.kinds()[n.parse::<usize>().unwrap_or(0) % 6]),
                None => {
                    let habitat = self.look.world.scene().habitat;
                    let new = self.look.who.get(&m.key).is_none_or(|p| !p.hidden && p.get(habitat).is_none());
                    let k = Rc::make_mut(&mut self.look).creature(&m.key, &m.name);
                    self.learned |= new;
                    k
                }
            };
            all.extend(kind.map(|k| (m.clone(), k)));
        }
        let shown = all.split_off(all.len().saturating_sub(MOST));
        self.waiting = all.len();
        for o in &mut self.ones {
            if o.here() && !shown.iter().any(|(m, _)| m.key == o.mail.key) {
                o.leaving = true;
                if self.reading == Some(o.swim.id) {
                    self.reading = None;
                }
            }
        }
        let n = shown.len();
        for (i, (m, kind)) in shown.into_iter().enumerate() {
            if let Some(o) = self.ones.iter().position(|o| o.mail.key == m.key && o.here()) {
                if self.ones[o].swim.kind == kind {
                    if self.ones[o].mail != m {
                        if self.ones[o].mail.lines != m.lines {
                            self.notice(o, now);
                            self.ones[o].poke = 0.6;
                        }
                        self.ones[o].mail = m;
                        self.ones[o].named = false;
                        if self.reading == Some(self.ones[o].swim.id) {
                            self.page = None;
                        }
                    }
                    continue;
                }
                self.ones[o].leaving = true;
            }
            self.next_id += 1;
            self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(self.next_id);
            let mut s = Swimmer::new(self.next_id, kind, self.look.world, self.wide, self.top.max(0.), self.seed);
            s.trees(self.shift());
            let others: Vec<Seen> = self.ones.iter().filter(|o| o.here()).map(|o| o.swim.seen()).collect();
            let started = self.started;
            if started {
                s.arrive(&others);
            } else {
                s.scatter(&others, (i as f32 + 0.7) / (n as f32 + 0.4));
            }
            #[rustfmt::skip]
            self.ones.push(One {
                mail: m, flip: s.dir as f32, swim: s, read: 0., push: 0., drag: 0., spring: 0., held: false, tag_x: None, tag: 0., sent: 0, leaving: false, out: 0., poke: 0.,
                body: if started && kind == Kind::Angler { 0. } else { 1. }, x: 0., y: 0., lamp: (0., 0., 0.), name: String::new(), rest: String::new(), point: 19., half: 0., named: false,
            });
            if started {
                self.notice(self.ones.len() - 1, now);
            }
        }
        self.started = true;
        let mut kinds: Vec<Kind> = self.ones.iter().map(|o| o.swim.kind).collect();
        kinds.sort();
        kinds.dedup();
        c.want(&self.art.needs(self.look.world, self.look.weight, &kinds));
    }

    fn notice(&mut self, one: usize, now: f64) {
        self.noticed = now;
        let left = self.ones[one].swim.x < self.wide / 2.;
        self.shimmer(if left { 1 } else { -1 });
        let from = if self.ones[one].swim.dir > 0 { 0. } else { self.wide };
        for (i, o) in self.ones.iter_mut().enumerate() {
            if i != one {
                o.swim.watch(from, TALL / 2.);
            }
        }
    }

    fn find(&mut self, id: Option<u64>) -> Option<&mut One> {
        id.and_then(|id| self.ones.iter_mut().find(|o| o.swim.id == id))
    }

    fn dismiss(&mut self, id: u64, way: i32, now: f64) {
        self.touched = now;
        let Some(o) = self.ones.iter_mut().find(|o| o.swim.id == id) else { return };
        o.sent = way;
        o.held = false;
        o.swim.face(way);
        let mail = o.mail.clone();
        self.mail.retain(|m| m.key != mail.key);
        if self.reading == Some(id) {
            self.reading = None;
        }
        self.asks.push(Ask::Clear(mail));
    }

    fn read(&mut self, id: Option<u64>, now: f64) {
        self.touched = now;
        self.opened = now;
        self.scroll = 0.;
        self.page = None;
        self.reading = id;
        self.menu_until = f64::MIN;
        if let Some(o) = self.find(id) {
            o.poke = 1.;
            self.shimmer(-1);
        }
    }

    /// Opens the next one along, or the one before, for anybody who's using a keyboard.
    pub fn turn_page(&mut self, by: i32, now: f64) {
        let ids: Vec<u64> = self.ones.iter().filter(|o| o.here()).map(|o| o.swim.id).collect();
        if ids.is_empty() {
            return;
        }
        let n = ids.len() as i32;
        let at = self.reading.and_then(|r| ids.iter().position(|i| *i == r)).map_or(if by > 0 { 0 } else { n - 1 }, |i| (i as i32 + by).rem_euclid(n));
        self.read(Some(ids[at as usize]), now);
    }
    /// Clears whatever's being read.
    pub fn clear(&mut self, now: f64) {
        if let Some(id) = self.reading {
            self.dismiss(id, 1, now);
        }
    }
    /// Closes whatever's open. False if nothing was.
    pub fn back(&mut self, now: f64) -> bool {
        if self.reading.is_some() {
            self.read(None, now);
            return true;
        }
        let open = self.menu_until > now;
        self.menu_until = f64::MIN;
        open
    }
    /// Whatever draws it has changed, so any words that were ready have to be written out again.
    pub fn forget_words(&mut self) {
        self.page = None;
        self.stale = true;
    }
    pub fn is_reading(&self) -> bool {
        self.reading.is_some()
    }
    pub fn menu_open(&self) -> bool {
        self.menu > 0.
    }

    // Drawing

    fn shift(&self) -> f32 {
        roam::x(self.minute.max(0) as f64) * trees::room(self.wide)
    }

    /// Draws everything, and says how many times a second it needs to be drawn from here on. 0 is hardly ever: only when
    /// it's a new minute.
    pub fn draw(&mut self, c: &mut dyn Paper, now: f64, clock: &Now) -> i32 {
        let dt = self.last.map_or(0., |l| (now - l).clamp(0., 0.1)) as f32;
        self.last = Some(now);
        if self.reading.is_some() && now - self.opened > READING {
            self.reading = None;
        }
        self.tell(clock, dt);
        if self.stale {
            self.sync(c, now);
        }
        let look = self.look.clone();
        let want = match look.pulse {
            Pulse::Always => 1.,
            Pulse::Off => 0.,
            Pulse::Arrive => (now - self.noticed < 20.) as i32 as f32,
        };
        let dim = self.dark;
        self.amp = ease(self.amp, want, dt, 0.9);
        self.phase += dt / look.breath as f32 * self.amp;
        self.night = ease(self.night, dim as i32 as f32, dt, 1.2);
        self.lit = (self.lit + dt / 1.9).min(1.);
        if self.sweep < 1.4 {
            self.sweep += dt * 1.15;
        }
        let menu = now < self.menu_until && self.reading.is_none();
        self.menu = ease(self.menu, menu as i32 as f32, dt, if menu { 5. } else { 7. });
        let open = self.ones.iter().map(|o| o.read).fold(0., f32::max);
        let night = self.night;
        let night_level = look.night_level as f32 / 100.;

        // The clock's colour and how bright it is.
        let hues = look.hues();
        let (i, f) = (self.phase.floor() as i32, self.phase - self.phase.floor());
        let off = look.pulse == Pulse::Off;
        let (darkest, brightest) = (look.darkest as f32 / 100., look.brightest.max(look.darkest) as f32 / 100.);
        let lift = darkest + (brightest - darkest) * (0.5 - 0.5 * (f * TAU).cos());
        let mut level = if off { lerp(look.brightest as f32 / 100., lift, self.amp) } else { lerp(darkest, lift, self.amp) };
        level *= lerp(1., lerp(0.5, 1., night_level), night);
        let calm = hues[hues.len() - 1];
        let hue_at = |i: i32| hues[i.rem_euclid(hues.len() as i32) as usize];
        // At rest it settles back to the colour that it's known by.
        let tone = if off { calm } else { blend(calm, blend(hue_at(i - 1), hue_at(i), 1. - (1. - unit(f / 0.22)).powi(3)), self.amp) };
        let night_hue = rgb(look.night_colour);
        let hue = blend(tone, night_hue, night);

        let world = look.world;
        let company = self.ones.iter().any(One::here);
        let settled = company || !matches!(world, World::Ocean | World::Deep);
        self.high = ease(self.high, !settled as i32 as f32, dt, 1.4);
        self.change = (self.change + dt / 0.7).min(1.);

        // It wanders, too slowly to see, which protects the screen.
        let (home_y, home_size) = world.scene().clock;
        let scale = look.size as f32 / 100.;
        let full = home_size * if world.hole() { scale.min(1.04) } else { scale };
        let across = self.art.across(look.weight, &self.text).max(0.1);
        let full = full.min((self.wide - 36.) / across);
        let (rx, ry) = roam::reach(world.hole());
        let rx = if world.hole() { rx } else { rx.min((self.wide - across * full) / 2. - 14.).max(0.) };
        let goal = (roam::x(clock.minute) * rx, roam::y(clock.minute) * ry);
        let (dx, dy) = match self.roam {
            // Between minutes it only creeps, so that it never jumps while you're looking at it.
            Some((x, y)) if dt > 0. && (goal.0 - x).abs() < 4. && (goal.1 - y).abs() < 4. => {
                let most = 0.6 * dt;
                (x + (goal.0 - x).clamp(-most, most), y + (goal.1 - y).clamp(-most, most))
            }
            _ => goal,
        };
        self.roam = Some((dx, dy));
        let o = soft(open);
        let cx = lerp(self.wide / 2. + dx, self.wide - 92., o);
        let cy = lerp(lerp(home_y, TALL * 0.49, self.high) + dy, 56., o).max(full * 0.42 - self.top);
        let size = lerp(full, 54., o);

        let others: Vec<Seen> = self.ones.iter().filter(|o| o.here()).map(|o| o.swim.seen()).collect();
        let moving = look.moving;
        let wide = self.wide;
        let reading = self.reading;
        let before = self.ones.len();
        self.ones.retain_mut(|o| live(o, dt, open, reading, moving, look.speed as f32 / 100., wide, &others));
        // Their pictures aren't needed any more.
        self.stale |= self.ones.len() != before;

        let at = Place::HERE.scale(self.k, self.k).shift(0., self.top);
        let by = if look.matching { 1. } else { night };
        let shown = soft((self.lit - 0.25) / 0.6);
        let mut d = Drawing { c, look: &look, level, hue, by, shown, night, open, dt, cx, cy, wide, dx, dy, at };
        if matches!(world, World::Hole | World::Orbit) {
            if want > 0. || self.amp > 0. || moving && company {
                self.place += dt;
            }
            let plain = tint(hue, by, 0., 1.);
            self.art.scenery(d.c, &at, world, wide, self.place, dx, dy, level, (1. - o) * shown, self.side, &plain, &glass(hue, 0., night));
        }
        // Everybody passes behind the time, names and all, so there's always a clock to read.
        if world == World::Forest {
            let shift = self.shift();
            if self.art.grown(d.c) {
                self.grown = (self.grown + dt / 1.6).min(1.);
                self.forest(&mut d, shift);
            }
            for i in 0..self.ones.len() {
                if self.ones[i].read >= 0.02 {
                    d.one(&mut self.art, &mut self.ones[i]);
                    d.tag(&mut self.ones[i]);
                }
            }
        } else {
            for far in [true, false] {
                for o in self.ones.iter_mut().filter(|o| (o.swim.near < 0.8) == far) {
                    d.one(&mut self.art, o);
                }
            }
            self.ones.iter_mut().for_each(|o| d.tag(o));
        }
        self.time(&mut d, size);
        if self.waiting > 0 && open < 1. {
            let card = d.c.words(&format!("+{} more", self.waiting), Font::Regular, 16.);
            d.c.card(&card, &at, 0, 9, wide - 60. - card.w / 2. + dx * 0.5, 40. - card.base + dy * 0.4, hue, 0.5 * (1. - open));
        }
        self.letter(&mut d);
        self.strip(&mut d);
        self.pace(now, want, company)
    }

    /// Works out how soon to draw again.
    fn pace(&self, now: f64, want: f32, company: bool) -> i32 {
        let l = &self.look;
        let lively = now - self.touched < 1.5
            || self.reading.is_some() && now - self.opened < 2.5
            || self.sweep < 1.4
            || self.lit < 1.
            || self.change < 1.
            || l.world == World::Forest && self.grown > 0. && self.grown < 1.
            || self.menu > 0. && self.menu < 1.
            || self.ones.iter().any(|o| o.held || !o.here() || o.drag != 0. || o.poke > 0. || o.read != (self.reading == Some(o.swim.id)) as i32 as f32);
        let going = want > 0.
            || self.amp > 0.
            || self.night != self.dark as i32 as f32
            || self.high > 0. && self.high < 1.
            || l.moving && company
            || self.reading.is_some()
            || self.menu > 0.
            || self.ones.iter().any(|o| o.tag < 1. || !l.moving && entering(&o.swim, self.wide));
        if lively {
            120
        } else if going {
            l.frames.min(self.most_frames)
        } else {
            0
        }
    }

    /// The trees, whoever's between them, and the light from their eyes on the bark. Names go in and out of the trees with
    /// the eyes that they belong to.
    fn forest(&mut self, d: &mut Drawing, shift: f32) {
        let dim = lerp(1., lerp(0.5, 1., d.look.night_level as f32 / 100.), d.night);
        let grown = soft(self.grown) * d.shown * (1. - 0.72 * soft(d.open));
        let mut lamps = vec![];
        for o in self.ones.iter().filter(|o| o.read < 0.02 && o.lamp.2 > 0.) {
            let k = o.swim.kind;
            let power = o.lamp.2 * (1. - 0.88 * o.swim.shut) * (1. + 0.5 * o.poke) * dim * grown * if k == Kind::Other { 0.45 } else { 0.84 };
            if power < 0.01 || lamps.len() == MOST {
                continue;
            }
            // Hardly any falls on what's behind it, or there'd seem to be nobody there.
            let rows = if k.behind() { [0.62, 0.8, 0.6] } else { [0.34, 0.8, 1.] };
            let own = if d.look.own_light { rgb(k.about().ink) } else { PLAIN };
            lamps.push(Lamp { x: o.lamp.0, y: o.lamp.1, power: rows.map(|r| r * power), tint: blend(own, d.hue, d.by) });
        }
        let moon = blend(MOONLIGHT, rgb(d.look.night_colour), d.night).times(d.look.moon as f32 / 100. * dim * grown);
        let to = [d.wide / 2. - trees::PAINTED / 2. + shift, 0., trees::PAINTED, TALL];
        let anyone = |behind: bool, ones: &[One]| ones.iter().any(|o| o.read < 0.02 && o.swim.kind.behind() == behind);
        d.c.trees(&d.at, 0, to, moon, &lamps);
        for (row, behind) in [(1, true), (2, false)] {
            if anyone(behind, &self.ones) {
                for o in self.ones.iter_mut().filter(|o| o.read < 0.02 && o.swim.kind.behind() == behind) {
                    d.one(&mut self.art, o);
                    d.tag(o);
                }
            }
            d.c.trees(&d.at, row, to, moon, &lamps);
        }
    }

    /// It's a new minute.
    fn tell(&mut self, clock: &Now, dt: f32) {
        if clock.minute as i64 == self.minute && clock.text == self.text {
            return;
        }
        // The bright side of the black hole changes over from day to day, but only while nobody's looking.
        if self.minute < 0 || self.lit < 0.01 {
            self.side = roam::flipped(clock.minute as i64);
        }
        self.minute = clock.minute as i64;
        self.today = clock.date.clone();
        let moved = self.shift();
        self.ones.iter_mut().for_each(|o| o.swim.trees(moved));
        if clock.text != self.text {
            self.before = std::mem::replace(&mut self.text, clock.text.clone());
            self.change = if dt > 0. && self.before.chars().count() == self.text.chars().count() && self.lit >= 1. { 0. } else { 1. };
        }
    }

    fn time(&self, d: &mut Drawing, size: f32) {
        let w = d.look.weight;
        let forest = d.look.world == World::Forest;
        let calm = if forest { lerp(d.level, 1., 0.35 * (1. - d.night)) } else { d.level };
        let k = lerp(calm, d.level.max(0.75 * lerp(1., 0.6, d.night)), d.open);
        let line = d.cy + size * 0.352;
        let mut x = d.cx - self.art.across(w, &self.text) * size / 2.;
        let n = self.text.chars().count() as f32;
        let before: Vec<char> = self.before.chars().collect();
        for (i, ch) in self.text.chars().enumerate() {
            // The numbers light up one after another, and any new light passes over them in turn.
            let on = soft(self.lit * 2.1 - i as f32 * 0.2);
            let along = i as f32 / (n - 1.).max(1.);
            let along = if self.sweep_way > 0 { along } else { 1. - along };
            let shine = if self.sweep < 1.4 { (-((along - self.sweep) / 0.20).powi(2)).exp() * (1. - d.open) } else { 0. };
            let paint = glass(d.hue, shine, d.night);
            let a = (k + shine * 0.5).min(1.) * on;
            let was = before.get(i).copied().filter(|b| self.change < 1. && *b != ch);
            let e = if was.is_some() { soft(self.change) } else { 1. };
            // The numbers let some light through, so whatever's behind them has to go first.
            for (t, a) in [(Tint::BLACK, on), (paint, a)] {
                if let Some(b) = was {
                    self.art.digit(d.c, &d.at, w, b, x, line - e * size * 0.10, size, &t.at(a * (1. - e)));
                }
                self.art.digit(d.c, &d.at, w, ch, x, line + (1. - e) * size * 0.10, size, &t.at(a * e));
            }
            x += self.art.step(w, ch) * size;
        }
        if d.look.date && d.open < 1. {
            let small = d.look.world.hole();
            let card = d.c.words(&self.today, Font::Regular, if small { 15. } else { 20. });
            let a = k * 0.84 * (1. - d.open) * soft(self.lit * 2. - 1.);
            d.c.card(&card, &d.at, 0, 9, d.cx - card.w / 2., line + if small { 26. } else { 42. } - card.base, d.hue, a);
        }
    }

    fn letter(&mut self, d: &mut Drawing) {
        let id = self.reading;
        let Some(o) = id.and_then(|id| self.ones.iter().find(|o| o.swim.id == id)) else { return };
        let hide = d.look.names_only || self.dark && d.look.night_show != NightShow::Same;
        let a = unit((o.read - 0.25) / 0.75);
        if a <= 0. {
            return;
        }
        let room = TALL * 0.66;
        let left = d.wide * 0.445;
        let width = d.wide * 0.47;
        if self.page.is_none() {
            let words = if hide { "Hidden while only names are showing.".to_string() } else { o.mail.lines.join("\n") };
            for size in [28., 25., 22., 19.] {
                let card = d.c.words_in(&words, size, width);
                self.page = Some(Page { card, size });
                if card.h <= room {
                    break;
                }
            }
        }
        let Some(p) = &self.page else { return };
        let h = p.card.h.min(room);
        let top = (TALL - h) / 2. + 14.;
        self.scroll = self.scroll.clamp(0., (p.card.h - room).max(0.));
        let first = soft(a * 2.2);
        let who = cut(d.c, &o.mail.name, Font::Medium, 23., d.wide * 0.36);
        let who = d.c.words(&who, Font::Medium, 23.);
        let ink = blend(rgb(o.swim.kind.about().ink), d.hue, d.night);
        d.c.card(&who, &d.at, 0, 9, left + (1. - first) * 14., top - 18. - who.base, ink, first);
        let ink = blend(rgb(0xDCE3E7), d.hue, d.night);
        let full = lerp(1., 0.78, d.night);
        if a >= 1. || p.card.lines > 14 {
            d.c.between(Some((d.at.of(0., top - 4.).1, d.at.of(0., top + h + 4.).1)));
            d.c.card(&p.card, &d.at, 0, u32::MAX, left, top - self.scroll, ink, full * soft(a * 1.6));
            d.c.between(None);
            return;
        }
        // Line by line, as though it were being told to you.
        for i in 0..p.card.lines {
            let e = soft((a * 1.7 - 0.12 - i as f32 * 0.12) / 0.6);
            if e > 0. {
                d.c.card(&p.card, &d.at, i, i + 1, left + (1. - e) * 18., top, ink, full * e);
            }
        }
        let _ = p.size;
    }

    /// The buttons, which rise out of the dark one after another when you tap it.
    fn strip(&mut self, d: &mut Drawing) {
        self.buttons.clear();
        if self.menu <= 0. {
            return;
        }
        let names = d.look.names_only;
        let all = [(if names { "Names only" } else { "Full messages" }, names, Ask::NamesOnly), ("Settings", false, Ask::Settings), ("Close", false, Ask::Close)];
        let cards = all.each_ref().map(|b| d.c.words(b.0, Font::Regular, 16.));
        let (gap, high) = (12., 44.);
        let total: f32 = cards.iter().map(|c| c.w + 44.).sum::<f32>() + gap * 2.;
        let mut x = (d.wide - total) / 2.;
        let y = TALL + self.top.max(0.) - high - 28.;
        for (i, ((_, on, ask), card)) in all.into_iter().zip(cards).enumerate() {
            let e = soft(self.menu * 1.5 - i as f32 * 0.25);
            let w = card.w + 44.;
            let to = [x, y + (1. - e) * 14., w, high];
            let (line, ink) = if on { (rgb(0xFFC545), rgb(0xFFC545)) } else { (rgb(0x4A565B), rgb(0xC3CED2)) };
            let (line, ink) = (blend(line, d.hue, d.night), blend(ink, d.hue, d.night));
            d.c.block(&d.at, to, 22., 0., Rgb::BLACK, e);
            d.c.block(&d.at, to, 22., 1.2, line, e);
            d.c.card(&card, &d.at, 0, 9, to[0] + 22., to[1] + (high - card.h) / 2., ink, e);
            self.buttons.push(([x - gap / 2., y - 8., w + gap, high + 16.], ask));
            x += w + gap;
        }
    }

    // Touch. Everything arrives in the screen's own dots.

    fn stage(&self, x: f32, y: f32) -> (f32, f32) {
        (x / self.k, y / self.k - self.top)
    }

    fn under(&self, x: f32, y: f32) -> Option<u64> {
        if self.look.night_show == NightShow::Nothing && self.night > 0.5 {
            return None;
        }
        let hit = |o: &&One| {
            let (s, a) = (&o.swim, o.swim.kind.about());
            let right = s.dir > 0 || !a.turns;
            let (l, r) = if right { (a.back, a.front) } else { (a.front, a.back) };
            let z = s.size;
            let body = x > o.x - l * z - 14. && x < o.x + r * z + 14. && y > o.y - a.up * z - 14. && y < o.y + a.down * z + 14.;
            let name = (x - o.tag_x.unwrap_or(o.x)).abs() < (o.half + 16.).max(50.) && (y - (o.y + a.tag)).abs() < 24.;
            body || name
        };
        let far = |o: &One| (x - o.x).hypot(y - o.y);
        self.ones.iter().filter(|o| o.here()).filter(hit).min_by(|a, b| far(a).total_cmp(&far(b))).map(|o| o.swim.id)
    }

    pub fn press(&mut self, x: f32, y: f32, now: f64) {
        self.touched = now;
        self.down = (x, y);
        self.last_y = y;
        self.moved = 0;
        self.track = vec![(now, x)];
        let (sx, sy) = self.stage(x, y);
        self.from = self.reading.or_else(|| self.under(sx, sy));
        let reading = self.reading;
        if let Some(o) = self.find(self.from.filter(|f| reading != Some(*f))) {
            o.poke = o.poke.max(0.5);
        }
        self.ones.iter_mut().for_each(|o| o.swim.watch(sx, sy));
    }

    /// [slop] is how far a finger can stray without meaning to.
    pub fn drag(&mut self, x: f32, y: f32, slop: f32, now: f64) {
        self.touched = now;
        let (dx, dy) = (x - self.down.0, y - self.down.1);
        let k = self.k;
        let from = self.from;
        if self.moved == 0 && dx.hypot(dy) > slop {
            self.moved = if dx.abs() > dy.abs() { 1 } else { 2 };
        }
        self.track.push((now, x));
        if self.track.len() > 24 {
            self.track.remove(0);
        }
        if self.moved == 1 {
            if let Some(o) = self.find(from) {
                o.held = true;
                o.drag = dx / k;
            }
        }
        if self.moved == 2 && self.reading.is_some() {
            self.scroll_by((self.last_y - y) / k, now);
        }
        let (sx, sy) = self.stage(x, y);
        self.ones.iter_mut().for_each(|o| o.swim.watch(sx, sy));
        self.last_y = y;
    }
    pub fn scroll_by(&mut self, by: f32, now: f64) {
        if self.reading.is_some() {
            self.scroll += by;
            self.opened = now;
            self.touched = now;
        }
    }

    pub fn lift(&mut self, now: f64) {
        self.touched = now;
        let k = self.k;
        let recent: Vec<_> = self.track.iter().filter(|p| now - p.0 < 0.1).collect();
        let speed = match (recent.first(), recent.last()) {
            (Some(a), Some(b)) if b.0 - a.0 > 0.004 => (b.1 - a.1) / (b.0 - a.0) as f32 / k,
            _ => 0.,
        };
        let from = self.from.take();
        let moved = self.moved;
        let o = self.find(from);
        if let Some(o) = o {
            o.held = false;
            if moved == 1 {
                let drag = o.drag;
                if drag.abs() > AWAY || speed.abs() > 420. && speed * drag > 0. {
                    self.dismiss(from.unwrap_or(0), if drag > 0. { 1 } else { -1 }, now);
                } else {
                    o.spring = speed.clamp(-900., 900.);
                }
                return;
            }
        }
        if moved != 0 {
            return;
        }
        let (x, y) = self.stage(self.down.0, self.down.1);
        if self.menu > 0.5 {
            let hit = self.buttons.iter().find(|(b, _)| x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3]).map(|b| b.1.clone());
            if let Some(ask) = hit {
                self.menu_until = if ask == Ask::NamesOnly { now + MENU } else { f64::MIN };
                self.asks.push(ask);
                return;
            }
        }
        if self.reading.is_some() {
            self.read(None, now);
        } else if from.is_some() {
            self.read(from, now);
        } else {
            self.shimmer(if x < self.wide / 2. { 1 } else { -1 });
            self.ones.iter_mut().for_each(|o| o.poke = o.poke.max(0.3));
            self.menu_until = if self.menu_until > now { f64::MIN } else { now + MENU };
        }
    }
    /// The finger went somewhere else, so nothing was meant by it.
    pub fn forget(&mut self) {
        let from = self.from.take();
        if let Some(o) = self.find(from) {
            o.held = false;
        }
        self.moved = 0;
    }
}

fn entering(s: &Swimmer, wide: f32) -> bool {
    let a = s.kind.about();
    s.x < a.back * s.size || s.x > wide - a.back * s.size || s.y > TALL - 100. && s.kind == Kind::Jelly
}

/// How long each takes to go, in seconds.
fn goodbye(k: Kind) -> f32 {
    match k {
        Kind::Squid => 0.75,
        Kind::Comet => 0.8,
        Kind::Whale => 2.2,
        Kind::Angler | Kind::Jelly => 1.9,
        Kind::Turtle | Kind::Other => 1.6,
        Kind::Owl | Kind::Fox | Kind::Lynx | Kind::Wolf | Kind::Stag => 0.9,
        _ => 1.4,
    }
}

/// Moves it on by a moment. False once it's gone for good.
#[allow(clippy::too_many_arguments)]
fn live(o: &mut One, dt: f32, open: f32, reading: Option<u64>, moving: bool, speed: f32, wide: f32, others: &[Seen]) -> bool {
    let here = reading == Some(o.swim.id);
    let kind = o.swim.kind;
    if !o.here() {
        o.out += dt / if o.sent != 0 { goodbye(kind) } else { 2.4 };
        if o.out >= 1. {
            return false;
        }
        o.swim.idle(dt * if o.sent != 0 { 2.4 } else { 1. });
    } else if here || o.held {
        o.swim.idle(dt);
    } else if open < 0.02 && (moving || entering(&o.swim, wide) && o.swim.laps == 0) {
        o.swim.step(dt * (1. + 2.2 * o.poke), speed, others);
    }
    o.poke = (o.poke - dt / 1.1).max(0.);
    o.read = ease(o.read, here as i32 as f32, dt, if here { 3.4 } else { 4.2 });
    o.push = ease(o.push, (reading.is_some() && !here) as i32 as f32, dt, 3.6);
    if kind == Kind::Angler && (here || !entering(&o.swim, wide)) {
        o.body = (o.body + dt * if here { 0.8 } else { 0.2 }).min(1.);
    }
    // Let go, and it swings back into place.
    if !o.held && o.sent == 0 && (o.drag != 0. || o.spring != 0.) {
        // In small steps, or a slow computer would throw it off the screen.
        for _ in 0..8 {
            o.spring += (-90. * o.drag - 11. * o.spring) * dt / 8.;
            o.drag += o.spring * dt / 8.;
        }
        if o.drag.abs() < 0.3 && o.spring.abs() < 4. {
            o.drag = 0.;
            o.spring = 0.;
        }
    }
    let way = if !kind.about().turns || o.sent == 0 && (here || o.read > 0.5) {
        1.
    } else if o.sent != 0 {
        o.sent as f32
    } else {
        o.swim.dir as f32
    };
    o.flip = ease(o.flip, way, dt, 4.);
    true
}

/// Turns a picture of light (red for colour, green for white) into the clock's colour.
fn glass(hue: Rgb, gain: f32, night: f32) -> Tint {
    let white = lerp(1., 0.25, night);
    let row = |h: f32| [h + (1. - h) * 0.75 * gain * white, lerp(h, 1., white) * (1. + 0.6 * gain), 0.];
    Tint { m: [row(hue.0), row(hue.1), row(hue.2)], alpha: 1. }
}

/// A creature's own colours, or [by] as much of the clock's.
fn tint(hue: Rgb, by: f32, gain: f32, shine: f32) -> Tint {
    let times = (1. + gain * 1.4) * shine;
    let row = |n: usize, h: f32| {
        let grey = [0.36, 0.42, 0.22].map(|l| l * by * 1.3 * h);
        std::array::from_fn(|q| (grey[q] + if q == n { 1. - by } else { 0. }) * times)
    };
    Tint { m: [row(0, hue.0), row(1, hue.1), row(2, hue.2)], alpha: 1. }
}

/// Shortens a name until it fits.
fn cut(c: &mut dyn Paper, text: &str, font: Font, size: f32, most: f32) -> String {
    let text = text.trim();
    if c.words(text, font, size).w <= most {
        return text.into();
    }
    let all: Vec<char> = text.chars().collect();
    let (mut lo, mut hi) = (1, all.len());
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let t: String = all[..mid].iter().collect::<String>().trim_end().to_string() + "…";
        if c.words(&t, font, size).w <= most {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    all[..lo].iter().collect::<String>().trim_end().to_string() + "…"
}

struct Drawing<'a> {
    c: &'a mut dyn Paper,
    look: &'a Look,
    level: f32,
    hue: Rgb,
    by: f32,
    shown: f32,
    night: f32,
    open: f32,
    dt: f32,
    cx: f32,
    cy: f32,
    wide: f32,
    dx: f32,
    dy: f32,
    at: Place,
}

impl Drawing<'_> {
    fn one(&mut self, art: &mut Art, o: &mut One) {
        let (s, k) = (&o.swim, o.swim.kind);
        let a = k.about();
        let e = soft(o.read);
        let wood = k.wood();
        let night_level = self.look.night_level as f32 / 100.;
        let goal_y = match k {
            Kind::Jelly => 262.,
            Kind::Stag => 376.,
            Kind::Owl | Kind::Fox => 346.,
            Kind::Wolf | Kind::Lynx => 338.,
            _ => 322.,
        };
        // The others move aside while you read.
        let aside = 120. * o.push * o.push * if s.x < self.wide * 0.3 { -1. } else { 1. };
        let still = !self.look.moving && !wood;
        let ahead = match k {
            Kind::Comet => 118.,
            Kind::Squid => 34.,
            _ => 0.,
        };
        o.x = lerp(s.x + aside + if still { self.dx } else { 0. }, self.wide * 0.215 + ahead, e) + o.drag;
        o.y = lerp(s.y + if still { self.dy } else { 0. }, goal_y, e) - o.drag.abs() * 0.05;
        // Dimmer ones are darker, not see-through.
        let shine = if wood {
            lerp(1.45, 1., e) * lerp(1., lerp(0.45, 1., night_level), self.night)
        } else {
            let depth = lerp(0.72, 1., unit((s.near - 0.74) / 0.26));
            lerp(0.52 + 0.48 * self.level, 1., e) * lerp(depth, 1., e) * lerp(1., lerp(0.45, 1., night_level), self.night)
        };
        let (mut alpha, mut tilt, mut x, mut y, mut body) = (self.shown * (1. - soft(o.push)), s.pitch, o.x, o.y, o.body);
        if !o.here() {
            let (q, w) = (o.out, o.sent as f32);
            alpha *= 1. - soft((q - 0.55) / 0.45);
            if o.sent != 0 {
                match k {
                    Kind::Whale => {
                        x += w * 190. * q;
                        y += 260. * q * q;
                        tilt += 38. * soft(q * 1.4);
                    }
                    Kind::Manta => {
                        x += w * 640. * q * q;
                        y -= 170. * q * q;
                        tilt -= 26. * soft(q * 1.5);
                    }
                    Kind::Squid | Kind::Comet => x += w * 1500. * q * q,
                    Kind::Jelly => {
                        x += w * 70. * q;
                        y -= 60. * q + 380. * q * q;
                    }
                    Kind::Turtle => {
                        x += w * 560. * q * q;
                        y += 50. * q;
                        tilt += 9. * q;
                    }
                    // Its light is the last thing to go.
                    Kind::Angler => {
                        x += w * 90. * q;
                        body = 1. - soft(q * 1.9);
                        alpha = self.shown * (1. - soft((q - 0.75) / 0.25));
                    }
                    Kind::Probe | Kind::Astronaut | Kind::Station => {
                        x += w * 620. * q * q;
                        tilt += w * 130. * q * q;
                    }
                    Kind::Ringed | Kind::Galaxy => x += w * 480. * q * q,
                    Kind::Owl => y -= 120. * q * q,
                    Kind::Other => {}
                    _ => x += w * 700. * q * q,
                }
            }
        }
        if self.look.night_show == NightShow::Nothing {
            alpha *= 1. - self.night;
        }
        o.lamp = (x, y, 0.);
        if alpha < 0.01 || !art.ready(self.c, k) {
            return;
        }
        let paint = tint(self.hue, self.by, o.poke * (1. - e) * 0.5 + o.poke * e * 0.18, shine);
        let far = match k {
            Kind::Stag => 1.24,
            Kind::Other => 2.5,
            Kind::Owl => 1.5,
            Kind::Fox | Kind::Wolf | Kind::Lynx => 1.46,
            Kind::Station | Kind::Ringed | Kind::Galaxy => 1.7,
            Kind::Astronaut => 1.8,
            Kind::Probe => 1.45,
            Kind::Comet => 1.05,
            Kind::Whale => 1.28,
            _ => 1.55 * a.size,
        } * 1.06 * (self.wide / 960.).clamp(0.5, 1.);
        let size = lerp(s.size, far, e) * (1. + 0.05 * (o.poke * PI).sin());
        if wood {
            // A touch lifts the face out of the dark for a moment.
            let seen = soft((o.read - 0.12) / 0.88).max(0.30 * o.poke * (1. - e)) * alpha;
            let here = alpha * if k == Kind::Other && o.sent != 0 { 1. - soft(o.out * 1.6) } else { 1. };
            o.lamp.2 = here * (1. - e);
            let at = self.at.shift(x, y).turn(tilt * (1. - 0.7 * e)).scale(size, size);
            if e < 1. {
                art.shadow(self.c, &at, k, here * (1. - e));
            }
            art.face(self.c, &at, s, here, shine.min(1.), seen, unit(0.5 + (self.cx - x) / 500.), &paint);
            return;
        }
        let level = if a.turns {
            0.
        } else if tilt.rem_euclid(360.) > 180. {
            360.
        } else {
            0.
        };
        let spin = lerp(tilt, level, e);
        let flip = if o.flip.abs() < 0.06 { 0.06f32.copysign(o.flip) } else { o.flip };
        // Where the clock's light is, from its own point of view.
        let above = (y - self.cy).atan2((self.cx - x) * flip.signum()).to_degrees();
        let at = self.at.shift(x, y).scale(flip * size, size).turn(spin);
        art.creature(self.c, &at, k, s.t, lerp(above, 58., e) + spin, alpha, body, &paint);
    }

    /// Forest names are made to fit between two trees, so that you can read them whenever somebody stops there.
    fn label(&mut self, o: &mut One) {
        let wood = o.swim.kind.wood();
        o.rest.clear();
        o.point = if wood { 16. } else { 18. };
        let all = o.mail.name.trim().to_string();
        if !wood {
            o.name = cut(self.c, &all, Font::Regular, o.point, 220.);
            o.half = self.c.words(&o.name, Font::Regular, o.point).w / 2.;
            return;
        }
        let gap = trees::fits(o.swim.kind.behind());
        let mut width = |t: &str, p: f32| self.c.words(t, Font::Regular, p).w;
        let mid = all.len() as i32 / 2;
        let split = all.match_indices(' ').map(|m| m.0).min_by_key(|i| (*i as i32 - mid).abs());
        o.name = all.clone();
        if let Some(i) = split.filter(|_| width(&all, 16.) > gap) {
            o.name = all[..i].trim().into();
            o.rest = all[i..].trim().into();
        }
        let widest = width(&o.name, 16.).max(if o.rest.is_empty() { 0. } else { width(&o.rest, 16.) });
        o.point = (16. * (gap / widest.max(1.)).min(1.)).max(11.5);
        // It gets smaller first, and only what still won't fit is cut short.
        o.name = cut(self.c, &o.name, Font::Regular, o.point, gap + 1.);
        if !o.rest.is_empty() {
            o.rest = cut(self.c, &o.rest, Font::Regular, o.point, gap + 1.);
        }
        let mut width = |t: &str| if t.is_empty() { 0. } else { self.c.words(t, Font::Regular, o.point).w };
        o.half = width(&o.name).max(width(&o.rest)) / 2.;
    }

    fn tag(&mut self, o: &mut One) {
        if !o.named {
            o.named = true;
            self.label(o);
        }
        let a = o.swim.kind.about();
        let wood = o.swim.kind.wood();
        // While one is off the edge its name waits there, so you never miss that somebody's written. In the forest it stays
        // with the eyes instead, and goes behind the same trees.
        let edge = o.half + 14.;
        let x = if wood { o.x } else { o.x.clamp(edge, (self.wide - edge).max(edge)) };
        let under = o.y + a.tag * lerp(1., o.swim.near, 0.6) + 6.;
        let under = if wood { under } else { under.clamp(24., TALL - 14.) };
        // A second line goes above the eyes if it would be lost in the bushes.
        let y = if !o.rest.is_empty() && under > 492. { o.y - 28. - o.point * 1.02 } else { under };
        if o.tag_x.is_none_or(|t| (x - t).abs() > self.wide * 0.12 && !o.held) {
            o.tag = 0.;
        }
        o.tag_x = Some(x);
        o.tag = (o.tag + self.dt / 1.2).min(1.);
        let mut alpha = (0.72 + 0.28 * self.level) * (1. - unit(self.open * 2.4)) * (1. - unit(o.out * 2.5)) * o.tag * self.shown;
        alpha *= lerp(1., lerp(0.4, 1., self.look.night_level as f32 / 100.), self.night);
        if self.look.night_show == NightShow::Nothing {
            alpha *= 1. - self.night;
        }
        if alpha < 0.01 {
            return;
        }
        let ink = blend(if self.look.matching { self.hue } else { rgb(a.ink) }, self.hue, self.night);
        for (i, t) in [&o.name, &o.rest].into_iter().enumerate().filter(|t| !t.1.is_empty()) {
            let card = self.c.words(t, Font::Regular, o.point);
            self.c.card(&card, &self.at, 0, 9, x - card.w / 2., y + o.point * 1.02 * i as f32 - card.base, ink, alpha);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::Dim;
    use crate::mail::samples;

    struct Test {
        v: View,
        c: Nothing,
        now: f64,
        pace: i32,
    }
    fn clock(now: f64) -> Now {
        let minute = 29_700_000. + now / 60.;
        let m = minute as i64;
        Now { minute, text: format!("{:02}:{:02}", m / 60 % 24, m % 60), date: "Monday 28 December".into() }
    }
    impl Test {
        fn new(world: World, people: usize) -> Test {
            let mut v = View::new(Look { world, ..Look::default() });
            v.resize(2880., 1800.);
            v.set_mail(samples().into_iter().take(people).collect());
            let mut t = Test { v, c: Nothing::default(), now: 100., pace: 0 };
            t.frame();
            t
        }
        fn frame(&mut self) {
            self.c.put.clear();
            self.c.pics.clear();
            self.pace = self.v.draw(&mut self.c, self.now, &clock(self.now));
        }
        /// As it would really go: drawn as often as it asks to be. Gives back how many pictures that took.
        fn run(&mut self, seconds: f64) -> usize {
            let end = self.now + seconds;
            let mut n = 0;
            loop {
                let next = if self.pace > 0 { self.now + 1. / self.pace as f64 } else { ((self.now / 60.).floor() + 1.) * 60. };
                if next > end {
                    self.now = end;
                    return n;
                }
                self.now = next;
                self.frame();
                n += 1;
            }
        }
        fn change(&mut self, f: impl FnOnce(&mut Look)) {
            let mut l = (*self.v.look).clone();
            f(&mut l);
            self.v.set_look(l, self.now);
            self.frame();
        }
        fn first(&self) -> (f32, f32) {
            let o = self.v.ones.iter().find(|o| o.here()).unwrap();
            (o.x * self.v.k, (o.y + self.v.top) * self.v.k)
        }
        fn tap(&mut self, x: f32, y: f32) {
            self.v.press(x, y, self.now);
            self.now += 0.05;
            self.v.lift(self.now);
            self.frame();
        }
        fn swipe(&mut self, by: f32, seconds: f64) {
            let (x, y) = self.first();
            self.v.press(x, y, self.now);
            for i in 1..=10 {
                self.now += seconds / 10.;
                self.v.drag(x + by * i as f32 / 10., y, 20., self.now);
                self.frame();
            }
            self.v.lift(self.now);
            self.frame();
        }
        fn says(&self, what: &str) -> bool {
            self.c.put.iter().any(|p| p.0.contains(what) && p.3 > 0.2)
        }
    }

    #[test]
    fn with_only_the_clock_on_it_draws_once_a_minute() {
        for world in World::ALL {
            let mut t = Test::new(world, 0);
            t.run(60.);
            assert_eq!(0, t.pace, "{world:?} never rests");
            let n = t.run(600.);
            assert!(n <= 10 * 100 && n >= 10, "{world:?} drew {n} times in ten minutes");
            t.change(|l| l.pulse = Pulse::Off);
            t.run(60.);
            assert_eq!(0, t.pace);
        }
    }

    #[test]
    fn a_minute_changing_is_all_that_it_draws() {
        let mut t = Test::new(World::Ocean, 0);
        t.run(300.);
        // The numbers cross over from one to the next, which takes under a second, and then it stops.
        let one = t.run(60.);
        assert!((1..=100).contains(&one), "{one}");
    }

    #[test]
    fn it_rests_when_nobody_is_allowed_to_move() {
        for world in World::ALL {
            let mut t = Test::new(world, 3);
            t.change(|l| l.moving = false);
            t.run(60.);
            assert_eq!(0, t.pace, "{world:?}");
        }
        let mut t = Test::new(World::Ocean, 3);
        t.run(60.);
        assert_eq!(120, t.pace);
        t.v.most_frames = 60;
        t.run(1.);
        assert_eq!(60, t.pace, "on battery");
    }

    #[test]
    fn everybody_passes_behind_the_clock() {
        for world in World::ALL {
            let mut t = Test::new(world, 6);
            for _ in 0..40 {
                t.run(20.);
                let digits = |p: &&(Pic, usize)| crate::pics::name(p.0).starts_with("clock/");
                let first = t.c.pics.iter().filter(digits).map(|p| p.1).min().unwrap();
                let others = t.c.pics.iter().filter(|p| !digits(p)).map(|p| p.1).max().unwrap();
                let names = t.c.put.iter().map(|p| p.4).max().unwrap();
                assert!(others < first && names < first, "{world:?}: something's in front of the time");
            }
        }
    }

    #[test]
    fn forest_names_fit_between_the_trees_and_stay_with_their_eyes() {
        let mut t = Test::new(World::Forest, 0);
        let names = ["Al", "Family group", "Christopher Montgomery-Featherstonehaugh", "Neighbourhood Watch Committee", "Supercalifragilistic"];
        t.v.set_mail(names.iter().enumerate().map(|(n, w)| Mail { key: format!("k{n}"), name: w.to_string(), lines: vec!["x".into()], ids: vec![], time: 0 }).collect());
        t.run(20.);
        for o in &t.v.ones {
            assert!(o.half * 2. <= trees::fits(o.swim.kind.behind()) + 1.5, "{} is {} wide", o.name, o.half * 2.);
            assert_eq!(Some(o.x), o.tag_x);
            assert!(o.point >= 11.5);
        }
    }

    #[test]
    fn a_tap_reads_it_and_another_puts_it_back() {
        for world in World::ALL {
            let mut t = Test::new(world, 1);
            t.run(4.);
            assert!(t.says("Alex") && !t.says("Thursday"));
            let (x, y) = t.first();
            t.tap(x, y);
            t.run(3.);
            assert!(t.says("Thursday"), "{world:?}");
            t.tap(20., 1700.);
            t.run(3.);
            assert!(!t.says("Thursday") && t.v.asks.is_empty());
        }
    }

    #[test]
    fn a_message_closes_by_itself() {
        let mut t = Test::new(World::Deep, 1);
        t.v.turn_page(1, t.now);
        t.run(5.);
        assert!(t.says("Thursday"));
        t.run(70.);
        assert!(!t.says("Thursday") && !t.v.is_reading());
    }

    #[test]
    fn a_swipe_clears_it_and_a_nudge_doesnt() {
        let mut t = Test::new(World::Ocean, 1);
        t.run(4.);
        t.swipe(90., 0.6);
        t.run(3.);
        assert!(t.v.asks.is_empty() && t.v.ones[0].drag == 0.);
        t.swipe(700., 0.3);
        assert_eq!(vec![Ask::Clear(samples().remove(0))], t.v.asks);
        t.run(4.);
        assert!(t.v.ones.is_empty() && t.v.mail().is_empty());
        t.run(60.);
        assert_eq!(0, t.pace, "and then it rests");
    }

    #[test]
    fn a_flick_is_enough() {
        let mut t = Test::new(World::Ocean, 1);
        t.run(4.);
        t.swipe(-150., 0.06);
        assert_eq!(1, t.v.asks.len());
    }

    #[test]
    fn in_public_only_names_are_shown() {
        let mut t = Test::new(World::Hole, 2);
        t.change(|l| l.names_only = true);
        t.v.turn_page(1, t.now);
        t.run(4.);
        assert!(t.says("Hidden while") && !t.c.cards.iter().any(|c| c.0.contains("Thursday")));
        // It can also be only while the room's dim.
        t.change(|l| {
            l.names_only = false;
            l.dim = Dim::Always;
            l.night_show = NightShow::Names;
        });
        t.v.dark = true;
        t.v.back(t.now);
        t.run(3.);
        t.v.turn_page(1, t.now);
        t.run(3.);
        assert!(!t.c.cards.iter().any(|c| c.0.contains("Thursday")));
    }

    #[test]
    fn the_buttons_come_and_go() {
        let mut t = Test::new(World::Ocean, 0);
        t.run(5.);
        t.tap(1440., 1500.);
        t.run(1.);
        assert!(t.says("Settings") && t.v.buttons.len() == 3);
        let b = t.v.buttons[1].0;
        let k = t.v.k;
        t.tap((b[0] + b[2] / 2.) * k, (b[1] + b[3] / 2.) * k);
        assert_eq!(vec![Ask::Settings], t.v.asks);
        t.run(2.);
        t.tap(1440., 1500.);
        t.run(12.);
        assert!(!t.says("Settings"), "they go by themselves");
    }

    #[test]
    fn it_never_jumps() {
        let mut t = Test::new(World::Ocean, 2);
        t.run(5.);
        let mut was = t.v.roam.unwrap();
        for _ in 0..60 * 60 * 3 {
            t.now += 1. / 60.;
            t.frame();
            let r = t.v.roam.unwrap();
            assert!((r.0 - was.0).abs() < 0.02 && (r.1 - was.1).abs() < 0.02, "{was:?} to {r:?}");
            was = r;
        }
    }

    #[test]
    fn it_fits_any_screen() {
        for (w, h) in [(2880., 1800.), (1800., 2880.), (1920., 1080.), (3440., 1440.), (1024., 768.), (1900., 1800.)] {
            for world in World::ALL {
                let mut t = Test::new(world, 6);
                t.v.resize(w, h);
                t.run(30.);
                let v = &t.v;
                assert!((v.wide * v.k - w).abs() < 1.);
                assert!(world != World::Forest || v.wide <= trees::PAINTED && v.tall <= TALL + 0.01, "{world:?} doesn't cover {w} by {h}");
                let half = v.art.across(v.look.weight, &v.text) * world.scene().clock.1 / 2.;
                assert!(half < v.wide / 2. || w < h || world == World::Forest, "{world:?} at {w} by {h}");
            }
        }
    }

    #[test]
    fn the_date_is_there_if_you_want_it() {
        for world in World::ALL {
            let mut t = Test::new(world, 0);
            t.run(5.);
            assert!(!t.says("December"));
            t.change(|l| l.date = true);
            assert!(t.says("December"));
        }
    }

    #[test]
    fn only_so_many_at_once() {
        let mut t = Test::new(World::Deep, 0);
        t.v.set_mail((0..20).map(|n| Mail { key: format!("k{n}"), name: format!("Person {n}"), lines: vec!["x".into()], ids: vec![], time: n }).collect());
        t.run(8.);
        assert_eq!(MOST, t.v.ones.len());
        assert!(t.says("+12 more") && t.v.learned);
    }
}
