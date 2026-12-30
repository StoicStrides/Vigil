//! The time, and everybody who's waiting, on a screen that's otherwise switched off. This follows NightView.kt in the
//! phone's version.
//!
//! It only draws when something has changed. With nobody waiting and the clock at rest that's once a minute. Everything
//! lively is a reaction to something, and then it stops.

use crate::art::{Art, HOLE_Y};
use crate::dates::{Date, Dated, Today};
use crate::face::{self, Around, Battery, Charge, Shown, Style};
use crate::geom::*;
use crate::look::{DateAt, DateFace, Drift, Ink, Look, NightShow, Own, Pulse, Rest, Turn, When, SOFT_WHITE};
use crate::mail::Mail;
use crate::paper::*;
use crate::swim::*;
use crate::{sky, wild};
use std::collections::VecDeque;
use std::rc::Rc;

/// The most that are ever on the screen at once.
pub const MOST: usize = 8;
const MOONLIGHT: Rgb = rgb(0xC4DAF2);
const PLAIN: Rgb = rgb(0xD6E2EC);
const FALLING: Rgb = rgb(0xFF3A1E);
const PLANKTON: Rgb = rgb(0x6CF0E4);
const WATER: Rgb = rgb(0xAACDDC);
const DEEP: Rgb = rgb(0x9AB0E0);
const BOLT: Rgb = rgb(0xECF0FF);
/// How strongly the black hole bends light, as the square of the ring that it would bend a star into, and how close to the
/// middle nothing can be seen at all.
const PULL: f32 = 15_840.;
const GONE: f32 = 13_271.;
/// How far something has to be swiped before letting go sends it away.
const AWAY: f32 = 84.;
/// How long a message stays open, how long the buttons do if nobody touches them, and how long a finger has to stay still
/// before everything can be changed.
const READING: f64 = 60.;
const MENU: f64 = 7.;
const HOLD: f64 = 0.52;

/// What time it is, as far as the screen is concerned.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Now {
    /// Minutes since 1970, with how far through this one it is.
    pub minute: f64,
    pub hour: i32,
    pub past: i32,
    /// Whether it goes up to 24.
    pub day: bool,
    pub date: std::rc::Rc<Today>,
}
impl Now {
    pub fn text(&self) -> String {
        let h = if self.day { format!("{:02}", self.hour) } else { ((self.hour + 11) % 12 + 1).to_string() };
        format!("{h}:{:02}", self.past)
    }
    /// How far through the day it is, in hours.
    fn hours(&self) -> f32 {
        self.hour as f32 + self.past as f32 / 60.
    }
}

/// How soon to draw again: this many times a second, or only once this many seconds have gone by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pace {
    pub fps: i32,
    pub wait: f64,
}

/// Something that the view can't do by itself.
#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    Clear(Mail),
    NamesOnly,
    /// Everything about the clock, over the clock itself.
    Edit,
    /// Finished with changing it.
    Done,
    /// Windows' own page about who may see notifications.
    Allow,
    Settings,
    Close,
    /// On to the next look, or back to the last.
    Swipe(i32),
    /// A look that puts itself on at this time of day.
    Wear(String),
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
    tag_y: f32,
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
    /// Where it was last seen, and how clearly, for the light that it gives off. An eye on the great moth looks this way.
    lamp: (f32, f32, f32),
    /// Its name, in one line or two, and how big and how wide that is.
    name: String,
    rest: String,
    point: f32,
    half: f32,
    named: bool,
    /// Whatever's been chosen for this person: their colour, how close they come, and how fast.
    ink: Rgb,
    close: f32,
    pace: f32,
    /// In the storm: its part of the sky, when it was last lit up, whether it should be, and which way the light came from.
    lane: Option<f32>,
    /// How much room its name has there, which line that's on, and how many people are sharing the width.
    space: f32,
    line: usize,
    sharing: usize,
    struck: f32,
    wanted: bool,
    shot: usize,
    side: f32,
    glow: f32,
    /// Which side of it its name is on, from -1 for above to 1 for below.
    lean: f32,
    ringed: bool,
}
impl One {
    fn here(&self) -> bool {
        !self.leaving && self.sent == 0
    }
}

struct Spark {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    born: f32,
    size: f32,
    life: f32,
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
    /// While it's being changed, a finger moves the time and two change its size.
    pub editing: bool,
    mail: Vec<Mail>,
    /// Who's waiting has changed since it was last drawn.
    stale: bool,
    ones: Vec<One>,
    waiting: usize,
    reading: Option<u64>,
    opened: f64,
    page: Option<Card>,
    scroll: f32,
    night: f32,

    // Where the stage is on the screen.
    pub k: f32,
    pub wide: f32,
    tall: f32,
    top: f32,
    size: (f32, f32),

    last: Option<f64>,
    /// Seconds since the clock opened, not counting any that it slept through.
    t: f32,
    noticed: f64,
    touched: f64,
    started: bool,
    /// How big the time is just now, which catches up with how big it's been made.
    sized: f32,
    amp: f32,
    phase: f32,
    high: f32,
    /// The small movements (water, the light on the charging line, the gas round the black hole) have a clock of their own,
    /// which slows to a stop before the screen rests and starts again as gently.
    flow: f32,
    place: f32,
    alive: f32,
    /// How far the time itself has wandered, and where it is.
    went: Option<(f32, f32)>,
    rest: Option<(f32, f32)>,
    /// Where the date is, and whether that's what's being moved.
    dated: [f32; 4],
    on_date: bool,
    shifting: bool,
    /// How much of the screen there is to use while the words for changing it are in the way.
    lifted: Option<f32>,
    floor: f32,
    grown: f32,
    /// Lighting up, and the light that runs across the numbers when something happens.
    lit: f32,
    sweep: f32,
    sweep_way: i32,
    minute: i64,
    time: Now,
    text: String,
    was: Now,
    before: String,
    change: f32,
    roam: Option<(f32, f32)>,
    side: bool,
    menu: f32,
    menu_until: f64,
    buttons: Vec<([f32; 4], Ask)>,
    next_id: u64,
    pub seed: u64,
    luck: Luck,

    // Power
    raw: Option<Charge>,
    mins: f64,
    /// Whether Windows is keeping other apps' notifications to itself.
    pub refused: bool,
    charge: Option<Charge>,
    cell: f32,
    surged: f32,

    // Little things
    rings: VecDeque<[f32; 4]>,
    sparks: Vec<Spark>,
    finger: (f32, f32),
    meteor: f32,
    meteor_seed: u64,
    visitor: Option<f32>,
    stir: f32,
    next_flash: f32,
    turn_of: usize,
    /// Where the middle of the time is, and how big it is.
    pub clock_at: (f32, f32, f32),
    points: Vec<[f32; 2]>,

    // Touch
    from: Option<u64>,
    pressed: Option<f64>,
    down_at: f64,
    down: (f32, f32),
    last_y: f32,
    moved: i32,
    track: Vec<(f64, f32)>,
    pinch: Option<(f32, i32)>,
    began: Own,
}

impl View {
    pub fn new(look: Look) -> View {
        let phase = look.colours().len() as f32 - 0.6;
        #[rustfmt::skip]
        let v = View {
            look: Rc::new(look), learned: false, art: Art::new(), demo: false, asks: vec![], dark: false, most_frames: 120, editing: false, mail: vec![], stale: true, ones: vec![], waiting: 0,
            reading: None, opened: 0., page: None, scroll: 0., night: 0., k: 1., wide: 1000., tall: TALL, top: 0., size: (0., 0.), last: None, t: 0., noticed: f64::MIN, touched: f64::MIN,
            started: false, sized: 0., amp: 1., phase, high: 1., raw: None, mins: 0., refused: false, flow: 0., place: 0., alive: 1., went: None, rest: None, dated: [0.; 4], on_date: false, shifting: false, lifted: None, floor: TALL, grown: 0., lit: 0., sweep: 2., sweep_way: 1, minute: -1, time: Now::default(), text: String::new(), was: Now::default(),
            before: String::new(), change: 1., roam: None, side: false, menu: 0., menu_until: f64::MIN, buttons: vec![], next_id: 1, seed: 1, luck: Luck::new(5), charge: None, cell: 0., surged: -99.,
            rings: VecDeque::new(), sparks: vec![], finger: (0., 0.), meteor: 25., meteor_seed: 0, visitor: None, stir: 0., next_flash: 1.4, turn_of: usize::MAX, clock_at: (500., 306., 188.), points: vec![],
            from: None, pressed: None, down_at: 0., down: (0., 0.), last_y: 0., moved: 0, track: vec![], pinch: None, began: Own::default(),
        };
        v
    }

    /// Fits the stage to a screen of any shape. Most of them only get more or less room at the sides. On one that's stood
    /// upright there's more dark above and below, and what fills the whole screen is brought closer until it does.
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
        self.k = match self.look.world {
            World::Forest => (h / TALL).max(w / (trees::PAINTED - 60.)),
            World::Clouds | World::Gale => h / TALL,
            _ => (h / TALL).min(w / 640.),
        };
        self.wide = w / self.k;
        self.tall = h / self.k;
        // Anything that doesn't fit comes off the tops of the trees.
        self.top = if self.tall < TALL { self.tall - TALL } else { (self.tall - TALL) / 2. };
    }
    /// The top and the bottom of the screen, on the stage.
    fn span(&self) -> (f32, f32) {
        (-self.top, self.tall - self.top)
    }

    /// Everyone's put back where they'd be if it had just been opened.
    fn restart(&mut self) {
        self.ones.clear();
        self.reading = None;
        self.from = None;
        self.pressed = None;
        self.started = false;
        self.roam = None;
        self.minute = -1;
        self.stale = true;
        self.rings.clear();
        self.sparks.clear();
        self.next_flash = self.t + 1.4;
    }

    pub fn set_look(&mut self, look: Look, now: f64) {
        let was = std::mem::replace(&mut self.look, Rc::new(look));
        self.fill();
        self.stale = true;
        if self.look.world != was.world {
            self.fit();
            self.restart();
            self.lit = 0.;
            self.grown = 0.;
            self.high = 1.;
            self.phase = self.look.colours().len() as f32 - 0.6;
        }
        if self.demo {
            self.shimmer(1);
            self.noticed = now;
        }
        let (lens, habitat) = (self.lens(), self.look.world.scene().habitat);
        for o in &mut self.ones {
            o.named = false;
            o.swim.bent = lens;
            choose(o, &self.look, habitat);
        }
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
        self.editing = false;
        self.restart();
    }
    /// Starts or stops changing it.
    /// Keeps the time and the date above this height, in the screen's own dots, while they're being chosen. A finger that moves
    /// one of them puts them back where they belong.
    pub fn above(&mut self, y: Option<f32>) {
        self.lifted = y.filter(|_| self.editing).map(|y| y / self.k - self.top);
    }
    /// Whether that was a tap, rather than the end of something longer.
    pub fn tapped(&self, x: f32, y: f32, slop: f32) -> bool {
        self.moved == 0 && (x - self.down.0).hypot(y - self.down.1) <= slop
    }
    /// Whether something's being moved about.
    pub fn moving(&self) -> bool {
        self.editing && (matches!(self.moved, 1 | 2) && self.lifted.is_none() && self.shifting || self.pinch.is_some())
    }
    /// Brings up the few things that can be done, for long enough to read what's wrong.
    pub fn tell_off(&mut self, now: f64) {
        self.menu_until = now + 25.;
    }
    pub fn edit(&mut self, on: bool, now: f64) {
        self.lifted = None;
        self.editing = on;
        self.menu_until = f64::MIN;
        self.pressed = None;
        self.from = None;
        self.pinch = None;
        self.touched = now;
        if on && self.reading.is_some() {
            self.read(None, now);
        }
    }

    fn shimmer(&mut self, way: i32) {
        self.sweep = -0.25;
        self.sweep_way = way;
    }
    fn lens(&self) -> bool {
        self.look.world == World::Hole && self.look.bend
    }

    /// As full as it's allowed to get counts as full.
    fn fill(&mut self) {
        let full = self.look.full.clamp(50, 100) as f32 / 100.;
        self.charge = self.raw.map(|c| Charge { level: (c.level / full).min(1.), ..c });
    }
    /// The battery has changed. Being plugged in is what sets off the light, and everybody notices when it's unplugged.
    pub fn power(&mut self, c: Option<Charge>) {
        self.raw = c;
        let was = self.charge;
        self.fill();
        let c = self.charge;
        let (Some(a), Some(b)) = (was, c) else { return };
        if b.charging && !a.charging && self.look.surge {
            self.surged = self.t;
            self.shimmer(1);
        }
        if a.charging && !b.charging && self.look.wake {
            let (x, y) = (self.wide / 2., 345.);
            for o in &mut self.ones {
                o.poke = 1.;
                if o.swim.kind.wild() {
                    o.swim.startle(x, y);
                } else {
                    o.swim.watch(x, 590.);
                }
            }
        }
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
        let world = self.look.world;
        let habitat = world.scene().habitat;
        for m in &self.mail {
            let kind = match m.key.strip_prefix("sample:") {
                Some(n) => Some(world.kinds()[n.parse::<usize>().unwrap_or(0) % 6]),
                None => {
                    let new = self.look.person(&m.key).is_none_or(|p| !p.hidden && p.get(habitat).is_none());
                    let k = Rc::make_mut(&mut self.look).creature(&m.key, &m.name);
                    self.learned |= new;
                    k
                }
            };
            all.extend(kind.map(|k| (m.clone(), k)));
        }
        let most = world.room().min(self.look.busy.max(1) as usize).min(MOST);
        let shown = all.split_off(all.len().saturating_sub(most));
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
            let mut s = Swimmer::new(self.next_id, kind, world, self.wide, self.top.max(0.), self.seed);
            s.trees(self.shift());
            s.bent = self.lens();
            s.from = self.look.person(&m.key).map_or(0, |p| p.from);
            s.home = self.home();
            let others: Vec<Seen> = self.ones.iter().filter(|o| o.here()).map(|o| o.swim.seen()).collect();
            let started = self.started;
            if started {
                s.arrive(&others);
                if habitat == Habitat::Storm {
                    self.next_flash = self.t + 0.3;
                }
            } else {
                s.scatter(&others, (i as f32 + 0.7) / (n as f32 + 0.4));
            }
            #[rustfmt::skip]
            let mut one = One {
                mail: m, flip: s.dir as f32, swim: s, read: 0., push: 0., drag: 0., spring: 0., held: false, tag_x: None, tag_y: 0., tag: 0., sent: 0, leaving: false, out: 0., poke: 0.,
                body: if started && kind == Kind::Angler { 0. } else { 1. }, x: 0., y: 0., lamp: (0., 0., 0.), name: String::new(), rest: String::new(), point: 18., half: 0., named: false,
                ink: Rgb::WHITE, close: 1., pace: 1., lane: None, space: 220., line: 0, sharing: 1, struck: -99., wanted: false, shot: 2, side: 0., glow: 0., lean: -1., ringed: false,
            };
            choose(&mut one, &self.look, habitat);
            self.ones.push(one);
            if started {
                self.notice(self.ones.len() - 1, now);
            }
        }
        self.started = true;
        self.dress(c);
    }

    /// Asks for the pictures that everybody needs, and lets the rest go.
    fn dress(&self, c: &mut dyn Paper) {
        let world = self.look.world;
        let mut kinds: Vec<Kind> = self.ones.iter().map(|o| o.swim.kind).collect();
        kinds.sort();
        kinds.dedup();
        let own = self.look.own();
        let mut all = self.art.needs(world, if own.style == Style::Glass { own.weight } else { 0 }, &kinds);
        all.extend(wild::needs(world, &kinds));
        if world.scene().habitat == Habitat::Storm {
            for o in &self.ones {
                all.push(wild::storm(world, o.swim.kind, o.shot));
                if self.reading == Some(o.swim.id) || o.read > 0. {
                    all.push(wild::storm(world, o.swim.kind, 2));
                }
            }
        }
        all.extend(self.visitor.map(|_| wild::visitor()));
        all.sort();
        all.dedup();
        c.want(&all);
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
        // A giant's portrait may not have been asked for yet.
        self.stale = true;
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
        let at =
            self.reading.and_then(|r| ids.iter().position(|i| *i == r)).map_or(if by > 0 { 0 } else { n - 1 }, |i| (i as i32 + by).rem_euclid(n));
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
        self.ones.iter_mut().for_each(|o| o.named = false);
    }
    pub fn is_reading(&self) -> bool {
        self.reading.is_some()
    }
    /// Lets something enormous go by.
    pub fn pass_by(&mut self) {
        self.visitor = Some(0.);
        self.stale = true;
    }

    // Little things

    fn ring(&mut self, x: f32, y: f32, much: f32) {
        if self.look.wake {
            self.rings.push_back([x, y, self.t, much]);
            while self.rings.len() > 6 {
                self.rings.pop_front();
            }
        }
    }
    /// Somebody touched the dark, which in most scenes isn't empty.
    fn disturb(&mut self, x: f32, y: f32, moving: bool) {
        self.finger = (x, y);
        if !self.look.wake {
            return;
        }
        let near = |o: &One, far: f32| (o.swim.x - x).hypot(o.swim.y - y) < far;
        match self.look.world {
            World::Ocean => {
                for _ in 0..if moving { 3 } else { 9 } {
                    let a = self.luck.next() * TAU;
                    let v = self.luck.next() * if moving { 16. } else { 40. };
                    let (size, life) = (0.6 + self.luck.next() * 1.4, 1.1 + self.luck.next() * 1.6);
                    self.sparks.push(Spark { x: x + a.cos() * 5., y: y + a.sin() * 5., vx: a.cos() * v, vy: a.sin() * v, born: self.t, size, life });
                }
                let over = self.sparks.len().saturating_sub(170);
                self.sparks.drain(..over);
            }
            World::Koi | World::Marks => {
                if !moving || self.rings.back().is_none_or(|r| self.t - r[2] > 0.28) {
                    self.ring(x, y, if moving { 0.5 } else { 1. });
                    if !moving {
                        self.ones.iter_mut().filter(|o| near(o, 200.)).for_each(|o| o.swim.startle(x, y));
                    }
                }
            }
            World::Moths if !moving => self.ones.iter_mut().filter(|o| near(o, 260.)).for_each(|o| o.swim.startle(x, y)),
            World::Clouds | World::Gale if !moving => {
                let far = |o: &One| (o.lane.unwrap_or(1e6) - x).abs();
                let one = self.ones.iter_mut().filter(|o| o.here()).min_by(|a, b| far(a).total_cmp(&far(b)));
                if let Some(o) = one.filter(|o| self.t - o.struck > 1.2) {
                    o.wanted = true;
                }
            }
            _ => {}
        }
    }

    // Drawing

    fn shift(&self) -> f32 {
        roam::x(self.mins) * trees::room(self.wide) * if self.look.drift == Drift::Just { 0.4 } else { 1. }
    }
    /// Where the time is, and how wide, for the moths.
    fn home(&self) -> (f32, f32, f32) {
        let own = self.look.own();
        let (y, size) = self.look.world.scene().clock;
        let (x, y) = self.rest.unwrap_or((self.wide / 2. + own.x as f32, y + own.y as f32));
        (x, y, 2.35 * size * self.sized / 100.)
    }

    /// Draws everything, and says how soon it needs to be drawn again.
    pub fn draw(&mut self, c: &mut dyn Paper, now: f64, clock: &Now) -> Pace {
        self.mins = clock.minute;
        if self.look.world == World::Forest {
            let moved = self.shift();
            self.ones.iter_mut().for_each(|o| o.swim.trees(moved));
        }
        let gone = self.last.map_or(0., |l| (now - l).max(0.));
        let dt = gone.min(0.1) as f32;
        self.t += gone.min(20.) as f32;
        if self.t > ROUND {
            self.t -= ROUND;
            self.surged -= ROUND;
            self.next_flash -= ROUND;
            self.ones.iter_mut().for_each(|o| o.struck -= ROUND);
            self.sparks.iter_mut().for_each(|s| s.born -= ROUND);
            self.rings.iter_mut().for_each(|r| r[2] -= ROUND);
        }
        self.last = Some(now);
        let whole = self.look.own().size as f32;
        self.sized = if !self.editing || self.sized == 0. || (self.sized - whole).abs() < 0.05 { whole } else { ease(self.sized, whole, dt, 22.) };
        if self.reading.is_some() && now - self.opened > READING {
            self.reading = None;
            self.stale = true;
        }
        if self.pressed.is_some_and(|p| now - p > HOLD) && self.moved == 0 && self.reading.is_none() && !self.editing {
            self.pressed = None;
            let from = self.from.take();
            if let Some(o) = self.find(from) {
                o.held = false;
            }
            self.moved = 3;
            self.asks.push(Ask::Edit);
        }
        self.tell(clock, dt);
        if self.stale {
            self.sync(c, now);
        }
        let look = self.look.clone();
        let own = look.own();
        let world = look.world;
        let habitat = world.scene().habitat;
        let t = self.t;
        let want = match look.pulse {
            Pulse::Always => 1.,
            Pulse::Off => 0.,
            Pulse::Arrive => (now - self.noticed < 20.) as i32 as f32,
        };
        self.amp = ease(self.amp, want, dt, 0.9);
        self.phase += dt / look.breath as f32 * self.amp;
        self.night = ease(self.night, self.dark as i32 as f32, dt, 1.2);
        self.lit = (self.lit + dt / 1.9).min(1.);
        if self.sweep < 1.4 {
            self.sweep += dt * 1.15;
        }
        let menu = now < self.menu_until && self.reading.is_none();
        self.menu = ease(self.menu, menu as i32 as f32, dt, if menu { 5. } else { 7. });
        let open = self.ones.iter().map(|o| o.read).fold(0., f32::max);
        let o = soft(open);
        let night = self.night;
        let night_level = look.night_level as f32 / 100.;

        // The battery, and how brightly the scene burns if that's what shows it.
        let gentle = self.gentle();
        self.alive = ease(self.alive, gentle as i32 as f32, dt, 1.1);
        if (self.alive - gentle as i32 as f32).abs() < 0.004 {
            self.alive = gentle as i32 as f32;
        }
        self.flow = (self.flow + dt * self.alive) % ROUND;
        self.place = (self.place + dt * self.alive) % crate::art::GAS_ROUND;
        let since = t - self.surged;
        let when = |c: Charge| match look.when {
            When::Always => true,
            When::Charging => c.charging,
            When::Low => c.level < 0.2 && !c.charging,
            When::Touch => now - self.touched < 6.,
        };
        let shows = own.battery != Battery::Off && self.charge.is_some_and(|c| self.editing || when(c));
        self.cell = ease(self.cell, shows as i32 as f32, dt, 2.4);
        let full = self.charge.map_or(1., |c| c.level) * if since < 3.4 { lerp(0.06, 1., soft(since / 2.8)) } else { 1. };
        let burn = if own.battery == Battery::Scene { lerp(1., lerp(0.42, 1.18, full), self.cell) } else { 1. };
        let flare = if since < 4. { (-((since - 1.2) / 0.9).powi(2)).exp() } else { 0. };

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
        let hue = blend(tone, rgb(look.night_colour), night);

        let company = self.ones.iter().any(One::here);
        self.high = ease(self.high, (!company && world.lifts()) as i32 as f32, dt, 1.4);
        // The great moth and the black hole sink back into the dark while nobody's written, which is most of the time.
        self.stir = ease(self.stir, company as i32 as f32, dt, 0.7);
        self.change = (self.change + dt / if look.turn == Turn::Dust { 1.7 } else { 0.7 }).min(1.);

        // It wanders, too slowly to see, which protects the screen.
        let (home_y, home_size) = world.scene().clock;
        let across = own.style.fit() * if own.style == Style::Glass { self.art.across(own.weight, &self.text).max(0.1) } else { own.style.across() };
        let big = (home_size * self.sized / 100.).min((self.wide - 30.) / across);
        let drift = look.drift;
        let (rx, ry) = roam::reach(drift, world.hole());
        // As wide as it could be, so that a 1 doesn't make it move over.
        let widest: String = self.text.chars().map(|c| if c.is_ascii_digit() { '0' } else { c }).collect();
        let widest = if own.style == Style::Glass { self.art.across(own.weight, &widest).max(across) } else { across };
        let free = ((self.wide - widest * big) / 2. - 14.).max(0.);
        let rx = if world.hole() { rx } else { rx.min(free) };
        // Between minutes it only creeps, so that it never jumps while you're looking at it.
        let creep = |was: Option<(f32, f32)>, goal: (f32, f32)| match was {
            Some((x, y)) if dt > 0. && !self.editing && (goal.0 - x).abs() < 60. && (goal.1 - y).abs() < 60. => {
                // However long it's been resting since the last time it was drawn.
                let most = (0.6 * gone as f32).min(0.5);
                (x + (goal.0 - x).clamp(-most, most), y + (goal.1 - y).clamp(-most, most))
            }
            _ => goal,
        };
        let (dx, dy) = creep(self.roam, (roam::x(clock.minute) * rx, roam::y(clock.minute) * ry));
        self.roam = Some((dx, dy));
        let span = self.span();
        // How far it reaches up and down, with what's under it.
        let stacked = own.style == Style::Stacked;
        let date = Date { style: own.date.style, today: &clock.date, font: None, z: self.date_z() };
        let under = if own.battery.under() { (big * 0.20).max(26.) } else { 0. } + if look.date && own.date.at == DateAt::Under && own.date.y < 60 { date.tall() + 8. } else { 0. };
        let goal = self.lifted.unwrap_or(span.1).clamp(span.0 + 200., span.1);
        self.floor = ease(self.floor.min(span.1), goal, dt, 7.);
        if (self.floor - goal).abs() < 0.4 {
            self.floor = goal;
        }
        // Small enough to be seen whole above the words for changing it, for as long as they're there.
        let reach = own.style.fit() * (if stacked { 0.72 } else { 0.40 } + own.style.foot());
        let fits = if self.floor < span.1 { ((self.floor - span.0 - 20. - under) / (big * reach)).clamp(0.3, 1.) } else { 1. };
        let big = big * fits;
        let up = big * own.style.fit() * if stacked { 0.72 } else { 0.40 };
        let down = big * own.style.fit() * own.style.foot() + under;
        let low = match world {
            World::Gale => 362.,
            World::Clouds => 505.,
            _ => span.1,
        }
        .min(self.floor);
        let (top, bottom) = (span.0 + (up + 12.).max(62.), (low - down - 8.).min(span.1 - 62.));
        let (tx, ty) = roam::time(drift, clock.minute);
        // All over the screen, or around where it's been put.
        let all = drift == Drift::All;
        let mid = (top.min(bottom) + bottom) / 2.;
        let (far_x, far_y) = match drift {
            Drift::All => (free, (bottom - mid).max(0.)),
            Drift::Far => (free.min(170.), 80.),
            _ => (rx, ry),
        };
        let (wx, wy) = creep(self.went, (tx * far_x, ty * far_y));
        self.went = Some((wx, wy));
        let edge = if matches!(drift, Drift::All | Drift::Far) { self.wide / 2. - free } else { across * big * 0.3 }.clamp(60., self.wide / 2.);
        // If it's right up against something, it moves over first, so that there's always room to wander.
        let inside = |v: f32, lo: f32, hi: f32, by: f32, most: f32| {
            let room = ((hi - lo) / 2.).max(0.);
            let k = if most > room { room / most } else { 1. };
            v.clamp(lo.min(hi) + most * k, hi.max(lo) - most * k) + by * k
        };
        let rest_x = if all { self.wide / 2. + wx } else { inside(self.wide / 2. + own.x as f32, edge, self.wide - edge, wx, far_x) };
        let y = lerp(home_y, TALL * 0.49, self.high) + own.y as f32;
        let rest_y = if all { mid + wy } else { inside(y, (span.0 + if fits < 1. { up + 8. } else { 62. }).min(bottom), bottom, wy, far_y) };
        self.rest = Some((rest_x, rest_y));
        let cx = lerp(rest_x, self.wide - 92., o);
        let cy = lerp(rest_y, 56., o);
        let size = lerp(big, 54., o);
        self.clock_at = (cx, cy, size);

        let due = company && look.moving && self.reading.is_none() && t > self.next_flash;
        if habitat == Habitat::Storm && (due || self.ones.iter().any(|o| o.wanted)) {
            self.flash(c);
        }
        let home = (rest_x, rest_y, 2.35 * big);
        self.ones.iter_mut().for_each(|o| o.swim.home = home);
        let others: Vec<Seen> = self.ones.iter().filter(|o| o.here()).map(|o| o.swim.seen()).collect();
        let (wide, reading, lens) = (self.wide, self.reading, self.lens());
        let before = self.ones.len();
        self.ones.retain_mut(|o| live(o, dt, open, reading, &look, wide, lens, &others));
        // Their pictures aren't needed any more.
        self.stale |= self.ones.len() != before;

        let at = Place::HERE.scale(self.k, self.k).shift(0., self.top);
        let by = if look.matching { 1. } else { night };
        let shown = soft((self.lit - 0.25) / 0.6);
        let whale = self.ones.iter().find(|o| o.here() && o.swim.kind == Kind::Whale).map(|o| (o.swim.x, o.swim.y));
        let dim = lerp(1., lerp(0.5, 1., night_level), night);
        #[rustfmt::skip]
        let mut d = Drawing { c, look: &look, level, hue, by, shown, night, open, dt, t, cx, cy, wide, dx, dy, at, span, lens, whale, home };

        if let Some(v) = self.visitor {
            let v = v + dt / 74.;
            self.visitor = (v <= 1.).then_some(v);
            self.stale |= v > 1.;
            let much = 0.11 * shown * (1. - o) * soft(v * 7.) * soft((1. - v) * 7.);
            wild::clouds(d.c, &at, wild::visitor(), lerp(-540., wide + 540., v), blend(DEEP, hue, by), much);
        }
        // Behind the black hole, so that its gravity gets hold of their light on the way.
        let bending = lens && !self.ones.is_empty();
        if bending {
            let curved = open < 0.98;
            if curved {
                d.c.sheet();
            }
            self.everyone(&mut d);
            self.shoot(&mut d);
            if curved {
                d.c.lay(&at, &Fx::Bend { x: wide / 2. + dx, y: HOLE_Y + dy, much: PULL * (1. - o) });
            }
        }
        if matches!(world, World::Hole | World::Orbit) {
            let cities = if look.daylight { sky::dark(clock.hours()) } else { 1. };
            let plain = tint(hue, by, 0., 1.);
            let bright = (level * burn + 0.4 * flare).min(1.);
            let rest = if world == World::Hole { lerp(0.8, 1., self.stir) } else { 1. };
            let alpha = (1. - o) * shown * burn.min(1.) * rest;
            self.art.scenery(d.c, &at, world, wide, self.place, dx, dy, bright, alpha, self.side, cities, &plain, &glass(hue, 0., night));
        }
        // Everybody passes behind the time, names and all, so there's always a clock to read.
        match world {
            _ if bending => {}
            World::Forest => {
                let shift = self.shift();
                if self.art.grown(d.c) {
                    self.grown = (self.grown + dt / 1.6).min(1.);
                    self.forest(&mut d, shift, burn, clock.minute);
                }
                for i in 0..self.ones.len() {
                    if self.ones[i].read >= 0.02 {
                        d.one(&mut self.art, &mut self.ones[i]);
                        d.tag(&mut self.ones[i]);
                    }
                }
            }
            World::Great => self.great(&mut d, now, burn),
            _ => self.everyone(&mut d),
        }
        if !bending && habitat == Habitat::Space {
            self.shoot(&mut d);
        }
        if world == World::Koi {
            let k = shown * lerp(1., 0.3, o) * dim * burn;
            let rings = &self.rings;
            wild::pads(d.c, &at, wide, self.flow, dx, dy, &tint(hue, by, 0., 0.60 * k), &tint(hue, by, 0., 0.66 * k), &|x, y| push(rings, t, x, y));
        }
        if habitat == Habitat::Pond {
            self.circles(&mut d);
        }
        if world == World::Ocean {
            self.glimmer(&mut d);
        }
        if since < 3. && look.surge {
            let e = (1. - since / 3.).powi(2) * 0.59 * (1. - open);
            for q in 0..2 {
                let r = size * 0.7 + (since - q as f32 * 0.35).max(0.) * 260.;
                d.c.ring(&at, cx, cy, r, r * 0.6, 1.7, hue, e);
            }
        }
        if world == World::Gale && open < 0.9 {
            d.c.sheet();
            self.show(&mut d, level, 1., false, clock);
            let foot = cy + size * own.style.fit() * if own.style == Style::Stacked { 0.62 } else { 0.36 };
            d.c.lay(&at, &Fx::Swell { t: self.flow, foot, much: 0.30 * (1. - o) * shown, alive: self.alive });
        }
        let fill = if own.battery == Battery::Fill { lerp(1., full, self.cell) } else { 1. };
        let burns = matches!(world, World::Deep | World::Moths) || matches!(habitat, Habitat::Sea | Habitat::Storm);
        let bright = if burns { level * lerp(1., burn, 0.8) } else { level };
        let wet = !self.rings.is_empty() && habitat == Habitat::Pond && open < 0.5;
        if wet {
            d.c.sheet();
        }
        self.show(&mut d, (bright + 0.35 * flare).min(1.), fill, true, clock);
        if let Some(charge) = self.charge.filter(|_| self.cell > 0.01 && open < 1.) {
            let b = if own.battery == Battery::Colon && !own.style.dots() { Battery::Line } else { own.battery };
            let a = Around { x: cx, y: cy, z: size * own.style.fit(), foot: own.style.foot(), wide, span, roam: (dx / rx.max(1.), dy / ry), t: self.flow, alive: self.alive };
            let colour = hue.times(bright.min(1.) * self.cell * (1. - open));
            face::battery(d.c, &at, b, own.style, Charge { level: full, ..charge }, &a, colour);
        }
        if wet {
            let mut rings = [[0.; 4]; 6];
            self.rings.iter().zip(&mut rings).for_each(|(r, to)| *to = [r[0], r[1], t - r[2], r[3]]);
            d.c.lay(&at, &Fx::Ripple { rings, n: self.rings.len() });
        }
        if self.waiting > 0 && open < 1. {
            let card = d.c.words(&format!("+{} more", self.waiting), Font::Regular, 16.);
            d.c.card(&card, &at, 0, 9, wide - 58. - card.w + dx * 0.3, span.0 + 40. - card.base + dy * 0.4, hue, 0.5 * (1. - open));
        }
        self.letter(&mut d);
        self.strip(&mut d);
        self.pace(now, want, company, clock)
    }

    /// Everybody, with whoever's furthest away first, and then their names.
    fn everyone(&mut self, d: &mut Drawing) {
        if d.look.world.scene().habitat == Habitat::Storm {
            self.sky(d);
        } else {
            for far in [true, false] {
                for i in 0..self.ones.len() {
                    if (self.ones[i].swim.near < 0.81) != far {
                        continue;
                    }
                    let k = self.ones[i].swim.kind;
                    if !k.wild() {
                        d.one(&mut self.art, &mut self.ones[i]);
                    } else if k.about().habitat == Habitat::Moth {
                        d.moth(&mut self.ones[i]);
                    } else if let Some((x, y)) = d.koi(&mut self.ones[i], &mut self.points) {
                        self.ring(x, y, 1.);
                    }
                }
            }
        }
        self.ones.iter_mut().for_each(|o| d.tag(o));
    }

    /// Whether the small movements should be going on: while somebody's here, or all the time if you'd rather.
    fn gentle(&self) -> bool {
        let l = &self.look;
        let rest = match l.rest {
            Rest::Rest => false,
            Rest::Charging => self.charge.is_some_and(|c| c.charging),
            Rest::Always => true,
        };
        rest || l.moving && (self.reading.is_some() || self.ones.iter().any(One::here)) || self.turns()
    }
    /// The black hole's gas goes on turning by itself while it's plugged in, and for a couple of minutes after a touch when
    /// it isn't.
    fn turns(&self) -> bool {
        let l = &self.look;
        l.world == World::Hole && l.swirl && l.moving && (self.editing || self.near() || self.charge.is_none_or(|c| c.charging))
    }
    /// Whether somebody's been here lately.
    fn near(&self) -> bool {
        self.last.unwrap_or(0.) - self.touched < 120.
    }
    /// Whether there's anything of that sort to see.
    fn small(&self) -> bool {
        let moves = match self.look.own().battery {
            Battery::Line => self.charge.is_some_and(|c| c.charging),
            b => matches!(b, Battery::Stars | Battery::Tide | Battery::Fill),
        };
        matches!(self.look.world, World::Gale | World::Hole | World::Great | World::Koi) || self.cell > 0.01 && moves
    }
    fn date_z(&self) -> f32 {
        self.look.own().date.size as f32 * 0.22
    }

    /// Works out how soon to draw again.
    fn pace(&self, now: f64, want: f32, company: bool, clock: &Now) -> Pace {
        let l = &self.look;
        let (world, t) = (l.world, self.t);
        let storm = world.scene().habitat == Habitat::Storm;
        let between = |v: f32| v > 0. && v < 1.;
        let lively = now - self.touched < 1.5
            || self.pressed.is_some()
            || self.reading.is_some() && now - self.opened < 2.5
            || self.sweep < 1.4
            || self.lit < 1.
            || self.change < 1.
            || t - self.surged < 3.6
            || !self.sparks.is_empty()
            || world == World::Forest && between(self.grown)
            || between(self.menu)
            || (self.floor - self.lifted.unwrap_or(1e6).clamp(self.span().0 + 200., self.span().1)).abs() > 0.4
            || self
                .ones
                .iter()
                .any(|o| o.held || !o.here() || o.drag != 0. || o.poke > 0. || o.read != (self.reading == Some(o.swim.id)) as i32 as f32);
        let settling = want > 0.
            || self.amp > 0.
            || self.night != self.dark as i32 as f32
            || between(self.high)
            || between(self.cell)
            || !self.rings.is_empty()
            || self.visitor.is_some()
            || matches!(world, World::Great | World::Hole) && (between(self.stir) || (self.stir > 0.5) != company)
            || l.when == When::Touch && l.own().battery != Battery::Off && now - self.touched < 7.;
        // The storm is dark most of the time, and then there's nothing to draw at all until the next flash.
        let busy = if storm {
            self.ones.iter().any(|o| t - o.struck < wild::DARK || o.tag < 1. || o.wanted)
        } else {
            l.moving && company || self.ones.iter().any(|o| o.tag < 1. || !l.moving && entering(&o.swim, self.wide))
        };
        // Moths that have settled only breathe, which doesn't need every frame that the screen has.
        let still = self.small() && (self.gentle() || self.alive > 0.);
        let calm = !still && !settling && self.reading.is_none() && world.scene().habitat == Habitat::Moth && !self.ones.iter().any(|o| o.swim.flying);
        let most = l.frames.min(self.most_frames);
        let fps = if lively {
            120
        } else if settling || busy || self.reading.is_some() || self.menu > 0. || still {
            if calm && self.menu == 0. {
                most.min(30)
            } else if still && !(settling || busy || self.reading.is_some() || self.menu > 0.) {
                most.min(if world == World::Hole && !self.near() { 30 } else { 60 })
            } else {
                most
            }
        } else {
            0
        };
        let seconds = clock.minute.fract() * 60.;
        // One dot at a time as it drifts, so that it never hops.
        let mut wait = (60. - seconds + 0.015).min(if l.drift == Drift::Just { 30. } else { 9. });
        if storm && company && l.moving {
            wait = wait.min((self.next_flash - t).max(0.03) as f64);
        }
        if l.seconds {
            wait = wait.min(1. - seconds.fract() + 0.005);
        }
        Pace { fps, wait }
    }

    /// The trees, whoever's between them, and the light from their eyes on the bark. Names go in and out of the trees with
    /// the eyes that they belong to.
    fn forest(&mut self, d: &mut Drawing, shift: f32, burn: f32, minute: f64) {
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
            let own = if d.look.own_light { o.ink } else { PLAIN };
            lamps.push(Lamp { x: o.lamp.0, y: o.lamp.1, power: rows.map(|r| r * power), tint: blend(own, d.hue, d.by) });
        }
        let real = if d.look.real_moon { lerp(0.45, 1.25, sky::moon(minute)) } else { 1. };
        let moon = blend(MOONLIGHT, rgb(d.look.night_colour), d.night).times(d.look.moon as f32 / 100. * dim * grown * burn * real);
        let to = [d.wide / 2. - trees::PAINTED / 2. + shift, 0., trees::PAINTED, TALL];
        d.c.trees(&d.at, 0, to, moon, &lamps);
        for (row, behind) in [(1, true), (2, false)] {
            for o in self.ones.iter_mut().filter(|o| o.read < 0.02 && o.swim.kind.behind() == behind) {
                d.one(&mut self.art, o);
                d.tag(o);
            }
            d.c.trees(&d.at, row, to, moon, &lamps);
        }
    }

    /// The great moth. It fills the screen and more, so it's drawn once and everybody is somewhere on it.
    fn great(&mut self, d: &mut Drawing, now: f64, burn: f32) {
        let me = self.ones.iter().filter(|o| o.read > 0.).max_by(|a, b| a.read.total_cmp(&b.read));
        let e = soft(me.map_or(0., |o| o.read));
        let eye = wild::EYES[me.map_or(0, |o| o.swim.slot) % 4];
        let drag = me.map_or(0., |o| o.drag);
        let t = self.t;
        let flow = self.flow;
        let breath = 1. - 0.022 * (1. + (flow * 0.55).sin());
        let z = wild::GREAT * lerp(1., wild::CLOSER, e) * (d.wide / 1000.).clamp(0.62, 1.);
        let ox = lerp(d.wide / 2. + d.dx * 0.7, d.wide * 0.215 - eye.0 * breath * z, e) + drag * e;
        let oy = lerp(331. + d.dy * 0.6, 312. - eye.1 * z, e);
        let dim = lerp(1., lerp(0.45, 1., d.look.night_level as f32 / 100.), d.night) * d.shown;
        let base = lerp(0.21, 0.07, soft(d.open)) * lerp(0.5, 1., self.stir) * dim * burn;
        let at = d.at.shift(ox, oy).scale(z / 100., z / 100.);
        wild::moth(d.c, &at, "great", breath, &tint(d.hue, d.by, 0., base), &tint(d.hue, d.by, 0., base * 1.35));
        let seen = (now - self.touched < 1.7) as i32 as f32;
        for o in &mut self.ones {
            let (slot, at) = (o.swim.slot % 4, wild::EYES[o.swim.slot % 4]);
            (o.x, o.y) = (ox + at.0 * breath * z, oy + at.1 * z);
            o.glow = ease(o.glow, 1., d.dt, 1.1);
            let gone = if o.here() { 0. } else { soft(o.out) };
            let hidden = if d.look.night_show == NightShow::Nothing { 1. - d.night } else { 1. };
            let a = o.glow * (1. - gone) * (1. - soft(o.push)) * hidden;
            let swell = lerp(0.80 + 0.20 * (flow * 0.42 + slot as f32 * 1.9).sin(), 1., soft(o.read));
            let blink = (t * 0.19 + slot as f32 * 0.37).rem_euclid(1.) / 0.045;
            let blink = if blink < 1. { (blink * PI).sin() } else { 0. };
            // It looks at your finger, for as long as it's there.
            let (fx, fy) = (self.finger.0 - o.x, self.finger.1 - o.y);
            let far = fx.hypot(fy) + 1.;
            o.lamp.0 = ease(o.lamp.0, seen * fx / far, d.dt, 5.);
            o.lamp.1 = ease(o.lamp.1, seen * fy / far, d.dt, 5.);
            let paint = lit(o.ink, d.hue, d.by, swell * dim * (1. + 0.5 * o.poke * (1. - soft(o.read)))).at(a);
            let glint = blend(Rgb::WHITE, d.hue, d.by * 0.85);
            wild::eye(d.c, &d.at, slot, o.x, o.y, z, (o.lamp.0, o.lamp.1), blink.max(gone), &paint, swell, glint);
        }
        self.ones.iter_mut().for_each(|o| d.tag(o));
    }

    /// Lets the lightning show the next of them, if it's ready to be seen.
    fn flash(&mut self, c: &mut dyn Paper) {
        let up: Vec<usize> = (0..self.ones.len()).filter(|i| self.ones[*i].here()).collect();
        if up.is_empty() {
            self.ones.iter_mut().for_each(|o| o.wanted = false);
            return;
        }
        let i = self.ones.iter().position(|o| o.wanted && o.here()).unwrap_or_else(|| {
            self.turn_of = self.turn_of.wrapping_add(1) % up.len();
            up[self.turn_of]
        });
        let o = &mut self.ones[i];
        o.wanted = false;
        if !c.has(wild::storm(self.look.world, o.swim.kind, o.shot)) {
            self.next_flash = self.t + 0.3;
            return;
        }
        o.struck = self.t;
        o.side = self.luck.next() * 70. - 35.;
        self.next_flash = self.t + (5.5 + self.luck.next() * 5.) / (self.look.speed as f32 / 100.).max(0.4);
    }

    /// What's in the clouds, whenever there's light to see it by.
    fn sky(&mut self, d: &mut Drawing) {
        let up: Vec<u64> = self.ones.iter().filter(|o| o.here()).map(|o| o.swim.id).collect();
        let world = d.look.world;
        let low = d.low();
        let t = self.t;
        let mut later = false;
        for o in &mut self.ones {
            if let Some(i) = up.iter().position(|id| *id == o.swim.id) {
                // Names share out the whole width. If that leaves too little for each, they take turns on two lines or three.
                let each = (d.wide - 24.) / up.len() as f32;
                let lines = ((110. / each).ceil() as usize).clamp(1, 3);
                let space = each * lines as f32 - 22.;
                o.named &= (o.space - space).abs() < 0.5;
                (o.space, o.line, o.sharing) = (space, i % lines, up.len());
                let want = 12. + each * (i as f32 + 0.5);
                let lane = o.lane.unwrap_or(want);
                o.lane = Some(lane + (want - lane) * (d.dt * 6.).min(1.));
            }
            let (e, since) = (soft(o.read), t - o.struck);
            let held = 0.70 + 0.05 * (t * 1.3).sin() + 0.09 * (t * 3.7).sin() * (t * 0.9).sin();
            let mut v = wild::glow(since) * (1. - e) * (1. - soft(o.push)) + e * held;
            if o.sent != 0 {
                v = (v * (1. - o.out)).max(0.9 * wild::glow(o.out * 3.2)) * (1. - soft((o.out - 0.7) / 0.3));
            } else if o.leaving {
                v *= 1. - soft(o.out);
            }
            if d.look.night_show == NightShow::Nothing {
                v *= 1. - d.night;
            }
            o.glow = v;
            let lane = o.lane.unwrap_or(d.wide / 2.);
            // The giants keep further in than their names, so that their clouds always reach both sides.
            let side = (d.wide * 0.3).min(265.);
            o.x = lerp(lane.clamp(side, d.wide - side) + o.side * 0.6 + since.clamp(0., 6.) * 3.8, d.wide * 0.215, e) + o.drag * lerp(0.5, 1., e);
            o.y = 330.;
            let shot = if e > 0.02 { 2 } else { o.shot };
            wild::clouds(d.c, &d.at, wild::storm(world, o.swim.kind, shot), o.x, blend(o.ink, d.hue, d.by), v * 0.88 * d.shown * low);
            if world == World::Gale && o.shot < 2 && since > 0.1 && since < 1.1 && e < 0.02 {
                let x = o.x + if o.shot == 0 { -325. } else { 300. };
                wild::bolt(d.c, &d.at, x, (o.struck.abs() * 97.) as u64 + 1, blend(BOLT, d.hue, d.by), unit(1.15 - since) * 0.92 * d.shown * low);
            }
            // Once it's gone dark again, it gets ready to be seen from somewhere else.
            if since > wild::DARK && since < 60. {
                o.struck = -99.;
                let shot = (self.luck.next() * 3.) as usize % 3;
                later |= shot != o.shot;
                o.shot = shot;
            }
        }
        self.stale |= later;
    }

    /// A shooting star, once in a while, but only when something else is moving already.
    fn shoot(&mut self, d: &mut Drawing) {
        if !d.look.meteors || !d.look.moving || d.open > 0.1 {
            return;
        }
        self.meteor -= d.dt;
        if self.meteor < -1.2 {
            self.meteor = 35. + self.luck.next() * 70.;
            self.meteor_seed += 1;
        }
        if self.meteor > 0. {
            return;
        }
        let mut r = Luck::new(self.seed ^ self.meteor_seed);
        let way = if r.next() < 0.5 { 1. } else { -1. };
        let (x0, y0) = (d.wide * (0.15 + 0.7 * r.next()), 25. + 140. * r.next());
        let t = -self.meteor * 1.1;
        let c = blend(Rgb::WHITE, rgb(d.look.night_colour), d.night);
        for i in 0..26 {
            let (i, u) = (i as f32, t - i as f32 * 0.011);
            if (0. ..=1.).contains(&u) {
                let r = 1.6 * (1. - i / 32.);
                d.c.oval(&d.at, x0 + way * u * 380., y0 + u * 172., r, r, c, 0.82 * (1. - i / 26.) * (u * PI).sin());
            }
        }
    }

    /// What lights up in the sea wherever you touch it.
    fn glimmer(&mut self, d: &mut Drawing) {
        let t = self.t;
        self.sparks.retain(|s| t - s.born < s.life);
        let c = blend(PLANKTON, d.hue, d.by);
        for s in &mut self.sparks {
            let u = (t - s.born) / s.life;
            s.x += s.vx * d.dt;
            s.y += (s.vy - 2.) * d.dt;
            let slow = 1. - 1.6 * d.dt;
            (s.vx, s.vy) = (s.vx * slow, s.vy * slow);
            let r = s.size * (1. - 0.4 * u);
            d.c.oval(&d.at, s.x, s.y, r, r, c, 0.92 * (1. - u).powi(2) * (0.6 + 0.4 * (t * 9. + s.size * 20.).sin()));
        }
    }

    /// The rings themselves, as thin lines on the water.
    fn circles(&mut self, d: &mut Drawing) {
        while self.rings.front().is_some_and(|r| self.t - r[2] > 4.5) {
            self.rings.pop_front();
        }
        let c = blend(WATER, d.hue, d.by);
        for q in &self.rings {
            let t = self.t - q[2];
            for j in 0..3 {
                let r = (t - j as f32 * 0.32) * wild::SPREAD;
                if r > 2. {
                    let a = 0.35 * q[3] * (1. - 0.6 * soft(d.open)) * (1. - t / 4.5).max(0.).powf(1.5) / (1. + j as f32 * 0.6);
                    d.c.ring(&d.at, q[0], q[1], r, r, 1.3, c, a);
                }
            }
        }
    }

    /// It's a new minute.
    fn tell(&mut self, clock: &Now, dt: f32) {
        let text = clock.text();
        if clock.minute as i64 == self.minute && text == self.text {
            return;
        }
        // The bright side of the black hole changes over from day to day, but only while nobody's looking.
        if self.minute < 0 || self.lit < 0.01 {
            self.side = roam::flipped(clock.minute as i64);
        }
        let first = self.minute < 0;
        self.minute = clock.minute as i64;
        let moved = self.shift();
        self.ones.iter_mut().for_each(|o| o.swim.trees(moved));
        if !first && clock.past == 0 {
            self.ones.iter_mut().for_each(|o| o.swim.nod());
            self.asks.extend(self.look.on_the_hour(clock.hour).map(Ask::Wear));
        }
        let late = clock.past == 7 && (clock.hour == 23 || clock.hour < 4);
        if !self.demo && !first && late && sky::rare((self.minute + 720) / 1440) && (self.minute / 60) % 5 == 2 {
            self.pass_by();
        }
        if text != self.text {
            // It may have been asleep, or the clocks may have changed, and then the old time isn't worth seeing off.
            let gently = dt > 0. && self.text.chars().count() == text.chars().count() && self.lit >= 1.;
            self.before = std::mem::replace(&mut self.text, text);
            self.was = self.time.clone();
            self.change = if gently { 0. } else { 1. };
        }
        self.time = clock.clone();
    }

    /// The time, in whichever style it has, and the small print under it. [fill] is how far up it's lit, and [front] is
    /// false for its reflection.
    fn show(&mut self, d: &mut Drawing, level: f32, fill: f32, front: bool, clock: &Now) {
        let own = d.look.own();
        let (x, y, size) = (d.cx, d.cy, self.clock_at.2);
        let calm = if d.look.world == World::Forest { lerp(level, 1., 0.35 * (1. - d.night)) } else { level };
        let k = lerp(calm, level.max(0.75 * lerp(1., 0.6, d.night)), d.open);
        let since = self.t - self.surged;
        let column = (own.battery == Battery::Colon && own.style.dots() && self.cell > 0.5 && d.open < 0.5 && front)
            .then(|| self.charge.map_or(1., |c| c.level) * if since < 3.4 { soft(since / 2.8) } else { 1. });
        let beat = if d.look.seconds && (clock.minute.fract() * 60.) as i64 % 2 == 1 { 0.38 } else { 1. };
        if own.style == Style::Glass {
            if fill < 1. {
                self.glass(d, size, k * 0.26, front, column, beat);
                d.c.between(Some((d.at.of(0., face::cut(y, size, fill, self.t)).1, 1e5)));
                self.glass(d, size, k, false, column, beat);
                d.c.between(None);
            } else {
                self.glass(d, size, k, front, column, beat);
            }
        } else {
            let fit = own.style.fit();
            let z = size * lerp(fit, fit.min(0.8), d.open);
            let on = soft(self.lit * 1.6 - 0.3);
            let sweep = if self.sweep < 1.4 { (-((self.sweep - 0.5) / 0.45).powi(2)).exp() * 0.35 * (1. - d.open) } else { 0. };
            let colour = d.hue.times((k + sweep).min(1.) * on);
            let now = |n: &Now, y: f32, bright: f32| Shown {
                style: own.style,
                hour: n.hour,
                minute: n.past,
                day: n.day,
                x,
                y,
                z,
                colour: colour.times(bright),
                fill,
                t: self.t,
                column,
                dots: beat,
            };
            let e = soft(self.change);
            let turn = d.look.turn;
            if e >= 1. {
                face::time(d.c, &d.at, &now(&self.time, y, 1.));
            } else if turn == Turn::Dust && front {
                d.c.sheet();
                face::time(d.c, &d.at, &now(&self.was, y, 1.));
                d.c.lay(&d.at, &Fx::Dust { gone: self.change });
                if e > 0.45 {
                    face::time(d.c, &d.at, &now(&self.time, y, (e - 0.45) / 0.55));
                }
            } else {
                // There's never a moment with both of them there.
                let far = if turn == Turn::Fade { 0. } else { size * 0.08 };
                if e < 0.5 {
                    face::time(d.c, &d.at, &now(&self.was, y - e * far, 1. - 2. * e));
                } else {
                    face::time(d.c, &d.at, &now(&self.time, y + (1. - e) * far, 2. * e - 1.));
                }
            }
        }
        if front && d.look.date && d.open < 1. {
            self.date(d, clock, k * 0.84 * (1. - d.open) * soft(self.lit * 2. - 1.));
        }
    }

    /// The date, wherever it's been put. Anywhere that isn't by the time, it wanders by itself.
    fn date(&mut self, d: &mut Drawing, clock: &Now, k: f32) {
        let own = d.look.own();
        let (x, y, size, o) = (d.cx, d.cy, self.clock_at.2 * own.style.fit(), own.date);
        let font = match o.face {
            DateFace::Own => None,
            DateFace::Thin => Some(Font::Thin),
            DateFace::Regular => Some(Font::Regular),
            DateFace::Bold => Some(Font::Medium),
            DateFace::Old => Some(Font::Serif),
        };
        let date = Date { style: o.style, today: &clock.date, font, z: self.date_z() };
        let (half, tall) = (date.half(d.c), date.tall());
        let (mx, my) = match d.look.drift {
            Drift::Just => (9., 7.),
            Drift::Little => (28., 16.),
            _ => (80., 40.),
        };
        // It creeps with the minutes, as everything does.
        let (rx, ry) = ((roam::x(clock.minute + 37.) + 1.) * mx, (roam::y(clock.minute + 19.) + 1.) * my);
        let (top, bottom) = d.span;
        let (left, right, high, low) = (30. + half + rx, d.wide - 30. - half - rx, top + 22. + ry, bottom - 22. - tall - ry);
        let (px, py) = match o.at {
            DateAt::Under => {
                let below = if self.cell > 0.1 && own.battery.under() { (self.clock_at.2 * 0.20).max(26.) } else { 0. };
                (x, y + size * own.style.foot() + below + 5.)
            }
            DateAt::Above => {
                let up = match own.style {
                    Style::Stacked => 0.82,
                    Style::Day => 0.64,
                    _ => 0.46,
                };
                (x, y - size * up - tall - 5.)
            }
            DateAt::TopLeft => (left, high),
            DateAt::TopRight => (right, high),
            DateAt::LowLeft => (left, low),
            DateAt::LowRight => (right, low),
        };
        let edge = (half + 8.).min(d.wide / 2.);
        let px = (px + o.x as f32).clamp(edge, d.wide - edge);
        let py = (py + o.y as f32).min(bottom.min(self.floor) - tall - 6.).max(top + 6.);
        let ink = match o.ink {
            Ink::Own(c) => blend(rgb(c), d.hue, d.night),
            Ink::Soft => blend(rgb(SOFT_WHITE), d.hue, d.night),
            _ => d.hue,
        };
        date.draw(d.c, &d.at, px, py, ink, k);
        self.dated = [px - half, py, px + half, py + tall];
    }

    fn glass(&self, d: &mut Drawing, size: f32, k: f32, front: bool, column: Option<f32>, beat: f32) {
        let w = d.look.own().weight;
        let turn = d.look.turn;
        let line = d.cy + size * 0.352;
        let from = d.cx - self.art.across(w, &self.text) * size / 2.;
        let n = self.text.chars().count() as f32;
        let before: Vec<char> = self.before.chars().collect();
        let old = |i: usize, ch: char| before.get(i).copied().filter(|b| self.change < 1. && *b != ch);
        let dusty = turn == Turn::Dust && self.change < 1. && front;
        if dusty {
            d.c.sheet();
            let mut x = from;
            for (i, ch) in self.text.chars().enumerate() {
                if let Some(b) = old(i, ch) {
                    self.art.digit(d.c, &d.at, w, b, x, line, size, &glass(d.hue, 0., d.night).at(k));
                }
                x += self.art.step(w, ch) * size;
            }
            d.c.lay(&d.at, &Fx::Dust { gone: self.change });
        }
        let mut x = from;
        for (i, ch) in self.text.chars().enumerate() {
            // The numbers light up one after another, and any new light passes over them in turn.
            let on = soft(self.lit * 2.1 - i as f32 * 0.2);
            let along = i as f32 / (n - 1.).max(1.);
            let along = if self.sweep_way > 0 { along } else { 1. - along };
            let shine = if self.sweep < 1.4 { (-((along - self.sweep) / 0.20).powi(2)).exp() * (1. - d.open) } else { 0. };
            let step = self.art.step(w, ch) * size;
            if let Some(l) = column.filter(|_| ch == ':') {
                face::colon(d.c, &d.at, x + step / 2., line, size, d.hue.times((k + shine * 0.5).min(1.) * on), l);
                x += step;
                continue;
            }
            let paint = glass(d.hue, shine, d.night);
            let a = (k + shine * 0.5).min(1.) * on * if ch == ':' { beat } else { 1. };
            let was = old(i, ch);
            let e = if was.is_some() { soft(self.change) } else { 1. };
            // How far the old one and the new one are from where they belong.
            let (go, come) = match turn {
                Turn::Roll => (-e * size * 0.10, (1. - e) * size * 0.10),
                Turn::Sink => (e * size * 0.22, -(1. - e) * size * 0.05),
                _ => (0., 0.),
            };
            let new = if dusty && was.is_some() { soft((self.change - 0.4) / 0.6) } else { e };
            // The numbers let some light through, so whatever's behind them has to go first.
            for (t, a) in [(Tint::BLACK, on), (paint, a)] {
                if !front && t == Tint::BLACK {
                    continue;
                }
                if let Some(b) = was.filter(|_| !dusty) {
                    self.art.digit(d.c, &d.at, w, b, x, line + go, size, &t.at(a * (1. - e)));
                }
                self.art.digit(d.c, &d.at, w, ch, x, line + come, size, &t.at(a * new));
            }
            x += step;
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
                let card = d.c.words_in(&words, size * d.look.text_size as f32 / 100., width);
                self.page = Some(card);
                if card.h <= room {
                    break;
                }
            }
        }
        let Some(p) = self.page else { return };
        let h = p.h.min(room);
        let top = (TALL - h) / 2. + 14.;
        self.scroll = self.scroll.clamp(0., (p.h - room).max(0.));
        let first = soft(a * 2.2);
        let who = cut(d.c, &o.mail.name, Font::Medium, 23., d.wide * 0.36);
        let who = d.c.words(&who, Font::Medium, 23.);
        let ink = blend(d.ink(d.look.name_ink, o), d.hue, d.night);
        d.c.card(&who, &d.at, 0, 9, left + (1. - first) * 14., top - 18. - who.base, ink, first);
        let ink = blend(d.ink(d.look.text_ink, o), d.hue, d.night);
        let full = lerp(1., 0.78, d.night);
        if a >= 1. || p.lines > 14 {
            d.c.between(Some((d.at.of(0., top - 4.).1, d.at.of(0., top + h + 4.).1)));
            d.c.card(&p, &d.at, 0, u32::MAX, left, top - self.scroll, ink, full * soft(a * 1.6));
            d.c.between(None);
            return;
        }
        // Line by line, as though it were being told to you.
        for i in 0..p.lines {
            let e = soft((a * 1.7 - 0.12 - i as f32 * 0.12) / 0.6);
            if e > 0. {
                d.c.card(&p, &d.at, i, i + 1, left + (1. - e) * 18., top, ink, full * e);
            }
        }
    }

    /// The buttons, which rise out of the dark one after another when you tap it. There are no boxes, only words.
    fn strip(&mut self, d: &mut Drawing) {
        self.buttons.clear();
        if self.menu <= 0. {
            return;
        }
        let names = d.look.names_only;
        let all = [
            (if names { "Names only" } else { "Whole messages" }, names, Ask::NamesOnly),
            ("Change the clock", false, Ask::Edit),
            ("Set-up", false, Ask::Settings),
            ("Close", false, Ask::Close),
        ];
        let cards = all.each_ref().map(|b| d.c.words(b.0, Font::Regular, 16.));
        let (pad, high) = (19., 46.);
        let total: f32 = cards.iter().map(|c| c.w + pad * 2.).sum::<f32>();
        let mut x = (d.wide - total) / 2.;
        let y = d.span.1 - high - 22.;
        let calm = blend(*d.look.hues().last().unwrap_or(&Rgb::WHITE), Rgb::WHITE, 0.15);
        if self.refused && !self.demo {
            let card = d.c.words("Windows is keeping your notifications from Vigil. Touch here to change that", Font::Regular, 16.);
            let (e, w, y) = (soft(self.menu * 1.6), card.w + pad * 2., y - high - 6.);
            let x = (d.wide - w) / 2.;
            d.c.block(&d.at, [x + 5., y + 6., w - 10., high - 12.], 17., 0., Rgb::BLACK, e * 0.72);
            d.c.card(&card, &d.at, 0, 9, x + pad, y + (high - card.h) / 2., blend(rgb(0xFFC27A), d.hue, d.night), e);
            self.buttons.push(([x, y, w, high], Ask::Allow));
        }
        for (i, ((_, on, ask), card)) in all.into_iter().zip(cards).enumerate() {
            let e = soft(self.menu * 1.6 - i as f32 * 0.2);
            let w = card.w + pad * 2.;
            let to = [x, y + (1. - e) * 14., w, high];
            let ink = blend(if on { calm } else { rgb(0xB4C0C5) }, d.hue, d.night);
            // Dark enough behind them to be read over anything.
            d.c.block(&d.at, [to[0] + 5., to[1] + 6., w - 10., high - 12.], 17., 0., Rgb::BLACK, e * 0.72);
            d.c.card(&card, &d.at, 0, 9, to[0] + pad, to[1] + (high - card.h) / 2., ink, e);
            self.buttons.push(([x, y - 8., w, high + 16.], ask));
            x += w;
        }
    }

    // Touch. Everything arrives in the screen's own dots.

    pub fn stage(&self, x: f32, y: f32) -> (f32, f32) {
        (x / self.k, y / self.k - self.top)
    }

    fn under(&self, x: f32, y: f32) -> Option<u64> {
        if self.look.night_show == NightShow::Nothing && self.night > 0.5 {
            return None;
        }
        let (mut x, mut y) = (x, y);
        let (dx, dy) = self.roam.unwrap_or_default();
        // What's seen here has come from somewhere nearer the middle.
        if self.lens() {
            let (mx, my) = (self.wide / 2. + dx, HOLE_Y + dy);
            let (hx, hy) = (x - mx, y - my);
            let far = hx * hx + hy * hy;
            if far < GONE {
                return None;
            }
            let k = 1. - PULL / far;
            (x, y) = (mx + hx * k, my + hy * k);
        }
        let world = self.look.world;
        let far = |o: &One| (x - o.x).hypot(y - o.y);
        let hit = |o: &&One| {
            if world.scene().habitat == Habitat::Storm {
                let low = if world == World::Gale { 320. } else { 430. };
                return (o.lane.unwrap_or(-1e3) - x).abs() < 100. && y > low || self.t - o.struck < 3.5 && (o.x - x).abs() < 125.;
            }
            if world == World::Great {
                return far(o) < 95.;
            }
            let (s, a) = (&o.swim, o.swim.kind.about());
            let right = s.dir > 0 || !a.turns;
            let (l, r) = if right { (a.back, a.front) } else { (a.front, a.back) };
            let z = s.size * o.close.max(1.);
            let body = x > o.x - l * z - 14. && x < o.x + r * z + 14. && y > o.y - a.up * z - 14. && y < o.y + a.down * z + 14.;
            let name = (x - o.tag_x.unwrap_or(o.x)).abs() < (o.half + 16.).max(50.) && (y - o.tag_y).abs() < 24.;
            body || name
        };
        let away = |o: &One| if world.scene().habitat == Habitat::Storm { (o.lane.unwrap_or(o.x) - x).abs() } else { far(o) };
        self.ones.iter().filter(|o| o.here()).filter(hit).min_by(|a, b| away(a).total_cmp(&away(b))).map(|o| o.swim.id)
    }

    pub fn press(&mut self, x: f32, y: f32, now: f64) {
        self.touched = now;
        self.down_at = now;
        self.down = (x, y);
        self.last_y = y;
        self.moved = 0;
        self.track = vec![(now, x)];
        self.pinch = None;
        if self.editing {
            self.began = self.look.own();
            let (sx, sy) = self.stage(x, y);
            let b = self.dated;
            self.on_date = self.look.date && sx > b[0] - 20. && sx < b[2] + 20. && sy > b[1] - 14. && sy < b[3] + 16.;
            return;
        }
        let (sx, sy) = self.stage(x, y);
        let menu = self.menu > 0.5 && self.button(sx, sy).is_some();
        self.from = if menu { None } else { self.reading.or_else(|| self.under(sx, sy)) };
        if self.reading.is_none() && !menu {
            self.pressed = Some(now);
        }
        let reading = self.reading;
        if let Some(o) = self.find(self.from.filter(|f| reading != Some(*f))) {
            o.poke = o.poke.max(0.5);
        }
        self.ones.iter_mut().for_each(|o| o.swim.watch(sx, sy));
        self.finger = (sx, sy);
        if self.from.is_none() && !menu {
            self.disturb(sx, sy, false);
        }
    }

    /// [slop] is how far a finger can stray without meaning to. If the clock's being changed, this gives back how.
    pub fn drag(&mut self, x: f32, y: f32, slop: f32, now: f64) -> Option<Look> {
        self.touched = now;
        let (dx, dy) = (x - self.down.0, y - self.down.1);
        let k = self.k;
        if self.moved == 0 && dx.hypot(dy) > slop {
            self.moved = if dx.abs() > dy.abs() { 1 } else { 2 };
            self.pressed = None;
        }
        if self.editing {
            if !matches!(self.moved, 1 | 2) || self.pinch.is_some() {
                return None;
            }
            // Near the middle it settles into place.
            let settle = |v: f32, near: i32| if v.round().abs() < near as f32 { 0 } else { v.round() as i32 };
            self.lifted = None;
            self.shifting = true;
            if self.on_date {
                let was = self.began.date;
                let (ax, ay) = (settle(was.x as f32 + dx / k, 10), settle(was.y as f32 + dy / k, 9));
                return self.change(|o| (o.date.x, o.date.y) = (ax, ay));
            }
            let (ax, ay) = (settle(self.began.x as f32 + dx / k, 10), settle(self.began.y as f32 + dy / k, 9));
            return self.change(|o| (o.x, o.y) = (ax, ay));
        }
        let from = self.from;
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
        if from.is_none() && matches!(self.moved, 1 | 2) {
            self.disturb(sx, sy, true);
        }
        self.last_y = y;
        None
    }
    fn change(&self, f: impl FnOnce(&mut Own)) -> Option<Look> {
        let mut l = (*self.look).clone();
        l.set_own(f);
        (l.own() != self.look.own()).then_some(l)
    }
    /// Two fingers are this far apart. Moving them changes how big the time is.
    pub fn pinched(&mut self, apart: f32, now: f64) -> Option<Look> {
        self.touched = now;
        self.pressed = None;
        if !self.editing || apart < 1. {
            return None;
        }
        let own = self.look.own();
        let date = self.on_date;
        let (from, size) = *self.pinch.get_or_insert((apart, if date { own.date.size } else { own.size }));
        let size = (size as f32 * apart / from) as i32;
        self.change(|o| if date { o.date.size = size } else { o.size = size })
    }
    /// A wheel, or two fingers on a touchpad, does the same.
    pub fn wheel(&mut self, by: f32, now: f64) -> Option<Look> {
        self.touched = now;
        self.change(|o| o.size += (by * 4.).round() as i32)
    }
    /// The arrow keys move it along a little.
    pub fn nudge(&mut self, x: i32, y: i32, now: f64) -> Option<Look> {
        self.touched = now;
        self.change(|o| (o.x, o.y) = (o.x + x, o.y + y))
    }
    pub fn scroll_by(&mut self, by: f32, now: f64) {
        if self.reading.is_some() {
            self.scroll += by;
            self.opened = now;
            self.touched = now;
        }
    }
    fn button(&self, x: f32, y: f32) -> Option<Ask> {
        self.buttons.iter().find(|(b, _)| x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3]).map(|b| b.1.clone())
    }

    pub fn lift(&mut self, x: f32, y: f32, slop: f32, now: f64) {
        self.touched = now;
        // Held for long enough, but there was no time to draw while it was.
        let held = self.pressed.take().is_some_and(|p| now - p > HOLD) && (x - self.down.0).hypot(y - self.down.1) <= slop;
        if held && self.moved == 0 && self.reading.is_none() && !self.editing {
            self.moved = 3;
            self.asks.push(Ask::Edit);
        }
        let tapped = self.editing && self.moved == 0 && self.pinch.is_none() && (x - self.down.0).hypot(y - self.down.1) <= slop;
        if tapped {
            self.asks.push(Ask::Done);
        }
        self.pinch = None;
        self.shifting = false;
        if self.editing || self.moved == 3 {
            self.from = None;
            return;
        }
        let k = self.k;
        self.track.push((now, x));
        let recent: Vec<_> = self.track.iter().filter(|p| now - p.0 < 0.1).collect();
        let speed = match (recent.first(), recent.last()) {
            (Some(a), Some(b)) if b.0 - a.0 > 0.004 => (b.1 - a.1) / (b.0 - a.0) as f32 / k,
            _ => 0.,
        };
        let from = self.from.take();
        // A flick can be over before there's been a single move to go by.
        let (fx, fy) = (x - self.down.0, y - self.down.1);
        if self.moved == 0 && fx.hypot(fy) > slop {
            self.moved = if fx.abs() > fy.abs() { 1 } else { 2 };
            if let Some(o) = self.find(from).filter(|_| fx.abs() > fy.abs()) {
                o.drag = fx / k;
            }
        }
        let moved = self.moved;
        if let Some(o) = self.find(from) {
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
        // Across the dark, with nobody under it: on to the next look.
        if moved == 1 && self.reading.is_none() && fx.abs() > self.size.0 * 0.20 && now - self.down_at < 0.9 {
            self.asks.push(Ask::Swipe(if fx < 0. { 1 } else { -1 }));
            return;
        }
        if moved != 0 {
            return;
        }
        let (x, y) = self.stage(self.down.0, self.down.1);
        if self.menu > 0.5 {
            if let Some(ask) = self.button(x, y) {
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
        self.pressed = None;
        let from = self.from.take();
        if let Some(o) = self.find(from) {
            o.held = false;
        }
        self.moved = 0;
        self.pinch = None;
    }
}

/// Whatever's been chosen for whoever this is.
fn choose(o: &mut One, look: &Look, habitat: Habitat) {
    let p = look.person(&o.mail.key).filter(|_| habitat == o.swim.kind.about().habitat);
    o.ink = rgb(p.and_then(|p| p.ink).unwrap_or(o.swim.kind.about().ink));
    o.close = p.map_or(1., |p| [0.80, 1., 1.22][(p.near + 1) as usize]);
    o.pace = p.map_or(1., |p| [0.6, 1., 1.6][(p.pace + 1) as usize]);
    o.swim.from = p.map_or(0, |p| p.from);
}

/// How far the rings on a pond move something that's floating at [x], [y].
fn push(rings: &VecDeque<[f32; 4]>, now: f32, x: f32, y: f32) -> (f32, f32) {
    let mut out = (0., 0.);
    for q in rings {
        let t = now - q[2];
        let (ex, ey) = (x - q[0], y - q[1]);
        let d = ex.hypot(ey) + 1.;
        let f = t * wild::SPREAD - 28.;
        let w = (d - f) / 40.;
        if w.abs() < 3. {
            let m = 9. * q[3] * (-w * w).exp() * ((d - f) * 0.136).sin() * (1. - t / 4.5);
            out = (out.0 + ex / d * m, out.1 + ey / d * m);
        }
    }
    out
}

fn entering(s: &Swimmer, wide: f32) -> bool {
    let a = s.kind.about();
    !s.kind.wild() && (s.x < a.back * s.size || s.x > wide - a.back * s.size || s.y > TALL - 100. && s.kind == Kind::Jelly)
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
fn live(o: &mut One, dt: f32, open: f32, reading: Option<u64>, look: &Look, wide: f32, lens: bool, others: &[Seen]) -> bool {
    let here = reading == Some(o.swim.id);
    let kind = o.swim.kind;
    let moving = look.moving;
    if !o.here() {
        // With gravity on, whatever you swipe away goes into the black hole.
        o.out += dt
            / if o.sent == 0 {
                2.4
            } else if lens {
                3.4
            } else {
                goodbye(kind)
            };
        if o.out >= 1. {
            return false;
        }
        o.swim.idle(dt * if o.sent != 0 { 2.4 } else { 1. });
    } else if here || o.held {
        o.swim.idle(dt);
    } else if kind.wild() && !moving {
        o.swim.idle(dt * 0.0001);
    } else if open < 0.02 && (moving || entering(&o.swim, wide) && o.swim.laps == 0) {
        o.swim.step(dt * (1. + 2.2 * o.poke), look.speed as f32 / 100. * o.pace, others);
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

const LUM: [f32; 3] = [0.36, 0.42, 0.22];
/// A creature's own colours, or [by] as much of the clock's.
fn tint(hue: Rgb, by: f32, gain: f32, shine: f32) -> Tint {
    let times = (1. + gain * 1.4) * shine;
    let row = |n: usize, h: f32| std::array::from_fn(|q| (LUM[q] * by * 1.3 * h + if q == n { 1. - by } else { 0. }) * times);
    Tint { m: [row(0, hue.0), row(1, hue.1), row(2, hue.2)], alpha: 1. }
}
/// An eye on the great moth, lit in the colour of whoever's waiting.
fn lit(ink: Rgb, hue: Rgb, by: f32, shine: f32) -> Tint {
    let k = blend(ink, hue, by);
    let (m, q) = (0.62 * shine * 1.7, 0.38 * shine * (1. - by));
    let row = |n: usize, h: f32| std::array::from_fn(|i| h * LUM[i] * m + if i == n { q } else { 0. });
    Tint { m: [row(0, k.0), row(1, k.1), row(2, k.2)], alpha: 1. }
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
    t: f32,
    cx: f32,
    cy: f32,
    wide: f32,
    dx: f32,
    dy: f32,
    at: Place,
    span: (f32, f32),
    lens: bool,
    /// Where there's a whale, for anybody small enough to feel it go by.
    whale: Option<(f32, f32)>,
    home: (f32, f32, f32),
}

impl Drawing<'_> {
    /// The colour of somebody's name or message, whichever way it has been set.
    fn ink(&self, i: Ink, o: &One) -> Rgb {
        match i {
            Ink::Theirs if self.look.matching => self.hue,
            Ink::Theirs => o.ink,
            Ink::Clock => self.hue,
            Ink::Soft => rgb(SOFT_WHITE),
            Ink::Own(c) => rgb(c),
        }
    }
    fn low(&self) -> f32 {
        lerp(1., lerp(0.45, 1., self.look.night_level as f32 / 100.), self.night)
    }
    /// Whoever isn't being read moves over.
    fn aside(&self, o: &One) -> f32 {
        120. * o.push * o.push * if o.swim.x < self.wide * 0.3 { -1. } else { 1. }
    }
    fn hidden(&self) -> f32 {
        if self.look.night_show == NightShow::Nothing {
            1. - self.night
        } else {
            1.
        }
    }
    /// On a narrow screen, nobody comes as close.
    fn closeness(&self) -> f32 {
        (self.wide / 960.).clamp(0.5, 1.)
    }

    fn one(&mut self, art: &mut Art, o: &mut One) {
        let (s, k) = (&o.swim, o.swim.kind);
        let a = k.about();
        let e = soft(o.read);
        let wood = k.wood();
        let low = self.low();
        let goal_y = match k {
            Kind::Jelly => 262.,
            Kind::Stag => 376.,
            Kind::Owl | Kind::Fox => 346.,
            Kind::Wolf | Kind::Lynx => 338.,
            _ => 322.,
        };
        let still = !self.look.moving && !wood;
        let ahead = match k {
            Kind::Comet => 118.,
            Kind::Squid => 34.,
            _ => 0.,
        };
        o.x = lerp(s.x + self.aside(o) + if still { self.dx } else { 0. }, self.wide * 0.215 + ahead, e) + o.drag;
        o.y = lerp(s.y + if still { self.dy } else { 0. }, goal_y, e) - o.drag.abs() * 0.05;
        // Dimmer ones are darker, not see-through.
        let shine = if wood {
            lerp(1.45, 1., e) * low
        } else {
            let depth = lerp(0.72, 1., unit((s.near - 0.74) / 0.26));
            lerp(0.52 + 0.48 * self.level, 1., e) * lerp(depth, 1., e) * low
        };
        let (mut alpha, mut tilt, mut x, mut y, mut body) = (self.shown * (1. - soft(o.push)), s.pitch, o.x, o.y, o.body);
        let (hx, hy) = (self.wide / 2. + self.dx, HOLE_Y + self.dy);
        let mut fall = 0.;
        if o.sent != 0 && self.lens {
            // Round and in, stretched towards the middle, its light getting redder and slower until it stops.
            let q = soft(o.out);
            let (sin, cos) = ((y - hy).atan2(x - hx) + 5.4 * q * q).sin_cos();
            let far = (x - hx).hypot(y - hy) * (1. - q * 0.87);
            (x, y) = (hx + cos * far * 1.12, hy + sin * far * lerp(1., 0.8, q));
            fall = q;
            alpha *= 1. - soft((o.out - 0.74) / 0.26);
            (o.x, o.y) = (x, y);
        } else if !o.here() {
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
        alpha *= self.hidden();
        o.lamp = (x, y, 0.);
        if alpha < 0.01 || !art.ready(self.c, k) {
            return;
        }
        // Everything lifts a little as a whale goes by.
        if let Some((wx, wy)) = self.whale.filter(|_| a.habitat == Habitat::Sea && self.look.wake && k != Kind::Whale && e < 1.) {
            let d = (wx - x).hypot(wy - y);
            y += (1. - e) * 10. * (-d * d / 60_000.).exp() * (self.t * 1.05 - d * 0.014).sin();
        }
        let paint = if fall > 0. {
            tint(FALLING, fall, 0., shine * (1. - 0.35 * fall))
        } else {
            tint(self.hue, self.by, o.poke * (1. - e) * 0.5 + o.poke * e * 0.18, shine)
        };
        let size = lerp(s.size * o.close, far(k) * self.closeness(), e) * (1. + 0.05 * (o.poke * PI).sin());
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
        let level = if !a.turns && tilt.rem_euclid(360.) > 180. { 360. } else { 0. };
        let spin = lerp(tilt, level, e);
        let flip = if o.flip.abs() < 0.06 { 0.06f32.copysign(o.flip) } else { o.flip };
        // Where the clock's light is, from its own point of view.
        let above = (y - self.cy).atan2((self.cx - x) * flip.signum()).to_degrees();
        let mut at = self.at.shift(x, y);
        if fall > 0. {
            let to = (hy - y).atan2(hx - x).to_degrees();
            at = at.turn(to).scale(1. + 2.7 * fall * fall, 1. - 0.8 * fall).turn(-to);
        }
        art.creature(self.c, &at.scale(flip * size, size).turn(spin), k, s.t, lerp(above, 58., e) + spin, alpha, body, &paint);
    }

    /// The time is the only light that there is, so moths are dark until they come close to it.
    fn moth(&mut self, o: &mut One) {
        let (s, k) = (&o.swim, o.swim.kind);
        let (e, w, out) = (soft(o.read), o.sent as f32, if o.here() { 0. } else { o.out });
        let mut a = self.shown * (1. - soft(o.push)) * self.hidden();
        let mut x = lerp(s.x + self.aside(o), self.wide * 0.215, e) + o.drag;
        let mut y = lerp(s.y, 312., e) - o.drag.abs() * 0.05;
        let mut turn = s.heading * (1. - e) + 0.05 * (self.t * 0.5).sin() * e;
        let mut open = s.open;
        if o.sent != 0 {
            x += w * 730. * out * out;
            y -= 290. * out * out + 14. * (out * 40.).sin();
            turn = lerp(turn, w * 1.1, soft(out * 2.4));
            open = 0.30 + 0.70 * (out * 62.).cos().abs();
            a *= 1. - soft((out - 0.7) / 0.3);
        } else if o.leaving {
            a *= 1. - soft(out);
        }
        let bx = ((x - self.cx).abs() - self.home.2 * 0.45).max(0.);
        let gy = ((y - self.cy).abs() - 56.).max(0.);
        let near = lerp(0.13 + 0.92 / (1. + (bx * bx + gy * gy) / 6500.), 1.08, e);
        (o.glow, o.x, o.y) = (near, x, y);
        if a < 0.01 {
            return;
        }
        let z = lerp(s.size * o.close, MOTH_READ * self.closeness(), e) * (1. + 0.05 * (o.poke * PI).sin());
        let paint = tint(self.hue, self.by, o.poke * (1. - e) * 0.3, near * self.low()).at(a);
        let at = self.at.shift(x, y).turn(turn.to_degrees()).scale(z, z);
        wild::moth(self.c, &at, k.about().id, open, &paint, &paint);
    }

    /// Gives back where a ring should start, if it has just dived.
    fn koi(&mut self, o: &mut One, points: &mut Vec<[f32; 2]>) -> Option<(f32, f32)> {
        let (s, k) = (&o.swim, o.swim.kind);
        let marks = self.look.world == World::Marks;
        let (e, w, out) = (soft(o.read), o.sent as f32, if o.here() { 0. } else { o.out });
        let mut a = self.shown * (1. - soft(o.push)) * self.hidden();
        let still = !self.look.moving as i32 as f32;
        // Never past what it was painted with.
        let long = (if marks { 314. } else { 233. } * s.size * o.close).min(460.);
        let aim = -0.42 - s.heading;
        let mut h = s.heading + aim.sin().atan2(aim.cos()) * e;
        let mut x = lerp(s.x + self.aside(o) + self.dx * still, self.wide * 0.207, e) + o.drag;
        let mut y = lerp(s.y + self.dy * still, 328., e) - o.drag.abs() * 0.05;
        let mut size = lerp(long, KOI_READ * self.closeness(), e);
        let (mut beat, mut much) = (s.sway, lerp(0.20, 0.16, e));
        let mut ring = None;
        if o.sent != 0 {
            // It turns over, dives, and leaves a ring where it was.
            if !o.ringed {
                o.ringed = true;
                ring = Some((x, y));
            }
            h += w * 1.5 * soft(out);
            x += w * 390. * out * out + 48. * h.cos() * out;
            y += 74. * out * out;
            size *= 1. - 0.45 * soft(out);
            beat += out * 26.;
            much = 0.34;
            a *= 1. - soft((out - 0.35) / 0.65);
        } else if o.leaving {
            size *= 1. - 0.3 * out;
            a *= 1. - soft(out);
        }
        (o.x, o.y) = (x - h.cos() * size * 0.10, y - h.sin() * size * 0.10);
        if a < 0.01 {
            return ring;
        }
        // Deeper water further from the light.
        let d = (s.x - self.cx).hypot((s.y - self.cy) * 1.3);
        let shine = lerp(if marks { 0.92 } else { 0.46 + 0.42 * (-d * d / 75_000.).exp() }, 1., e);
        let paint = tint(self.hue, self.by, o.poke * (1. - e) * 0.3, shine * self.low()).at(a);
        let lying = wild::Lying { x, y, heading: h, long: size, curve: lerp(s.curve * 1.3, 0.22, e), sway: beat, much };
        wild::koi(self.c, &self.at, k, marks, &lying, &paint, points);
        ring
    }

    /// Forest names are made to fit between two trees, so that you can read them whenever somebody stops there.
    fn label(&mut self, o: &mut One) {
        let wood = o.swim.kind.wood();
        let big = self.look.text_size as f32 / 100.;
        o.rest.clear();
        o.point = if wood { 16. } else { 18. } * big;
        let all = o.mail.name.trim().to_string();
        if !wood {
            let mut most = 220. * big;
            if o.swim.kind.about().habitat == Habitat::Storm {
                // It gets smaller first, and only what still won't fit beside its neighbours is cut short.
                most = most.min(o.space);
                let w = self.c.words(&all, Font::Regular, o.point).w;
                o.point = (o.point * (most / w.max(1.)).min(1.)).max(13.);
            }
            o.name = cut(self.c, &all, Font::Regular, o.point, most);
            o.half = self.c.words(&o.name, Font::Regular, o.point).w / 2.;
            return;
        }
        let gap = trees::fits(o.swim.kind.behind());
        let full = o.point;
        let mut width = |t: &str| if t.is_empty() { 0. } else { self.c.words(t, Font::Regular, full).w };
        let mid = all.len() as i32 / 2;
        let split = all.match_indices(' ').map(|m| m.0).min_by_key(|i| (*i as i32 - mid).abs());
        o.name = all.clone();
        if let Some(i) = split.filter(|_| width(&all) > gap) {
            o.name = all[..i].trim().into();
            o.rest = all[i..].trim().into();
        }
        let widest = width(&o.name).max(width(&o.rest));
        o.point = (full * (gap / widest.max(1.)).min(1.)).max(11.5);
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
        let (a, habitat, world) = (o.swim.kind.about(), o.swim.kind.about().habitat, self.look.world);
        let wood = habitat == Habitat::Wood;
        let (top, low) = (self.span.0.max(-40.), self.span.1.min(TALL + 40.));
        // While one is off the edge its name waits there, so you never miss that somebody's written. In the forest it stays
        // with the eyes instead, and goes behind the same trees.
        let edge = o.half + if self.lens { 48. } else { 14. };
        let x = match o.lane {
            _ if wood => o.x,
            Some(lane) if habitat == Habitat::Storm => (lane + o.side * 0.3 / o.sharing.max(3) as f32 * 3. / 2. + self.dx * 0.12).clamp(edge, (self.wide - edge).max(edge)),
            _ => o.x.clamp(edge, (self.wide - edge).max(edge)),
        };
        let quick = (self.dt * 2.2).min(1.);
        let lean = |o: &mut One, below: bool| {
            o.lean += (if below { 1. } else { -1. } - o.lean) * quick;
            o.lean
        };
        let y = match habitat {
            Habitat::Wood => {
                let under = o.y + a.tag + 6.;
                // A second line goes above the eyes if it would be lost in the bushes.
                if !o.rest.is_empty() && under > 492. {
                    o.y - 28. - o.point * 1.02
                } else {
                    under
                }
            }
            Habitat::Storm if world == World::Gale => 375. + self.dy * 0.3 - 25. * o.line as f32,
            Habitat::Storm => 534. + self.dy * 0.4 + 25. * o.line as f32,
            Habitat::Pond => (o.y + 38. + 70. * o.swim.heading.sin().abs() * o.close).clamp(top + 26., low - 16.),
            Habitat::Moth if world == World::Great => {
                let up = o.swim.slot < 2;
                (o.y + if lean(o, !up) < 0. { -70. } else { 86. }).clamp(top + 24., low - 16.)
            }
            Habitat::Moth => {
                let below = o.y >= self.home.1;
                let z = o.swim.size * o.close / 0.85;
                (o.y + lerp(-78., 90., (lean(o, below) + 1.) / 2.) * z).clamp(top + 24., low - 16.)
            }
            // Always on the outside, where it's bent the least.
            _ if self.lens => {
                let below = o.y >= HOLE_Y + self.dy;
                o.y + 40. * lean(o, below) + 5.
            }
            _ => (o.y + a.tag * lerp(1., o.swim.near, 0.6) + 6.).clamp(top + 24., low - 14.),
        };
        o.tag_y = y - 5.;
        if o.tag_x.is_none_or(|t| (x - t).abs() > self.wide * 0.12 && !o.held) {
            o.tag = 0.;
        }
        o.tag_x = Some(x);
        o.tag = (o.tag + self.dt / 1.2).min(1.);
        let mut alpha = (0.72 + 0.28 * self.level) * (1. - unit(self.open * 2.4)) * (1. - unit(o.out * 2.5)) * o.tag * self.shown;
        alpha *= lerp(1., lerp(0.4, 1., self.look.night_level as f32 / 100.), self.night) * self.hidden();
        if habitat == Habitat::Storm {
            alpha *= lerp(0.42, 1., unit(o.glow * 1.5));
        } else if world == World::Moths {
            alpha *= lerp(0.55, 1., unit(o.glow));
        }
        if alpha < 0.01 {
            return;
        }
        let ink = blend(self.ink(self.look.name_ink, o), self.hue, self.night);
        for (i, t) in [&o.name, &o.rest].into_iter().enumerate().filter(|t| !t.1.is_empty()) {
            let card = self.c.words(t, Font::Regular, o.point);
            self.c.card(&card, &self.at, 0, 9, x - card.w / 2., y + o.point * 1.02 * i as f32 - card.base, ink, alpha);
        }
    }
}

/// How big each is while it's being read. art/audit.py checks that there's enough of every picture for this.
pub const MOTH_READ: f32 = 1.95;
pub const KOI_READ: f32 = 410.;
pub fn far(k: Kind) -> f32 {
    1.06 * match k {
        Kind::Stag => 1.24,
        Kind::Other => 2.5,
        Kind::Owl => 1.5,
        Kind::Fox | Kind::Wolf | Kind::Lynx => 1.46,
        Kind::Station | Kind::Ringed | Kind::Galaxy => 1.7,
        Kind::Astronaut => 1.8,
        Kind::Probe => 1.45,
        Kind::Comet => 1.05,
        Kind::Whale => 1.28,
        _ => 1.55 * k.about().size,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::{Dim, REACH, SIZES};
    use crate::mail::samples;

    struct Test {
        v: View,
        c: Nothing,
        now: f64,
        pace: Pace,
        /// When it was last drawn.
        drew: f64,
    }
    fn clock(now: f64) -> Now {
        let minute = 29_700_000. + now / 60.;
        let m = minute as i64;
        Now { minute, hour: (m / 60 % 24) as i32, past: (m % 60) as i32, day: true, date: crate::dates::sample().into() }
    }
    impl Test {
        fn new(world: World, people: usize) -> Test {
            let mut v = View::new(Look { world, ..Look::default() });
            v.resize(2880., 1800.);
            v.set_mail(samples().into_iter().take(people).collect());
            let mut t = Test { v, c: Nothing::default(), now: 100., pace: Pace { fps: 0, wait: 0. }, drew: 0. };
            t.frame();
            t
        }
        fn frame(&mut self) {
            self.c.put.clear();
            self.c.pics.clear();
            self.c.fx.clear();
            self.drew = self.now;
            self.pace = self.v.draw(&mut self.c, self.now, &clock(self.now));
        }
        /// As it would really go: drawn as often as it asks to be. Gives back how many pictures that took.
        fn run(&mut self, seconds: f64) -> usize {
            let end = self.now + seconds;
            let mut n = 0;
            loop {
                let next = self.drew + if self.pace.fps > 0 { 1. / self.pace.fps as f64 } else { self.pace.wait };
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
            let (mut x, mut y) = (o.x, o.y);
            if self.v.look.world.scene().habitat == Habitat::Storm {
                (x, y) = (o.lane.unwrap(), 500.);
            } else if self.v.lens() {
                // Where it's seen, rather than where it is.
                let (dx, dy) = self.v.roam.unwrap();
                let (mx, my) = (self.v.wide / 2. + dx, HOLE_Y + dy);
                let far = (x - mx).hypot(y - my);
                let k = (far + (far * far + 4. * PULL).sqrt()) / 2. / far;
                (x, y) = (mx + (x - mx) * k, my + (y - my) * k);
            }
            (x * self.v.k, (y + self.v.top) * self.v.k)
        }
        fn tap(&mut self, x: f32, y: f32) {
            self.v.press(x, y, self.now);
            self.now += 0.05;
            self.v.lift(x, y, 20., self.now);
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
            self.v.lift(x + by, y, 20., self.now);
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
            t.change(|l| l.swirl = false);
            t.run(60.);
            assert_eq!(0, t.pace.fps, "{world:?} never rests");
            let n = t.run(600.);
            assert!(n <= 10 * 100 && n >= 10, "{world:?} drew {n} times in ten minutes");
            t.change(|l| l.pulse = Pulse::Off);
            t.run(60.);
            assert_eq!(0, t.pace.fps);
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
            t.run(90.);
            assert_eq!(0, t.pace.fps, "{world:?}");
        }
        let mut t = Test::new(World::Ocean, 3);
        t.run(60.);
        assert_eq!(120, t.pace.fps);
        t.v.most_frames = 60;
        t.run(1.);
        assert_eq!(60, t.pace.fps, "on battery");
    }

    #[test]
    fn everybody_passes_behind_the_clock() {
        for world in World::ALL {
            let mut t = Test::new(world, 6);
            for _ in 0..40 {
                t.run(20.);
                let digits = |p: &&(Pic, usize)| crate::pics::name(p.0).starts_with("clock/");
                let first = t.c.pics.iter().filter(digits).map(|p| p.1).min().unwrap();
                let others = t.c.pics.iter().filter(|p| !digits(p)).map(|p| p.1).max().unwrap_or(0);
                let names = t.c.put.iter().filter(|p| !p.0.starts_with('+')).map(|p| p.4).max();
                let names = names.unwrap();
                assert!(others < first && names < first, "{world:?}: something's in front of the time");
            }
        }
    }

    #[test]
    fn forest_names_fit_between_the_trees_and_stay_with_their_eyes() {
        let mut t = Test::new(World::Forest, 0);
        let names = ["Al", "Family group", "Christopher Montgomery-Featherstonehaugh", "Neighbourhood Watch Committee", "Supercalifragilistic"];
        t.v.set_mail(
            names
                .iter()
                .enumerate()
                .map(|(n, w)| Mail { key: format!("k{n}"), name: w.to_string(), lines: vec!["x".into()], ids: vec![], time: 0 })
                .collect(),
        );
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
        assert_eq!(0, t.pace.fps, "and then it rests");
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
        assert!(t.says("Set-up") && t.v.buttons.len() == 4);
        let b = t.v.buttons[2].0;
        let k = t.v.k;
        t.tap((b[0] + b[2] / 2.) * k, (b[1] + b[3] / 2.) * k);
        assert_eq!(vec![Ask::Settings], t.v.asks);
        t.run(2.);
        t.tap(1440., 1500.);
        t.run(12.);
        assert!(!t.says("Set-up"), "they go by themselves");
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
    fn however_far_it_drifts_it_stays_on_the_screen_and_never_jumps() {
        for (i, drift) in [Drift::Just, Drift::Little, Drift::Far, Drift::All].into_iter().enumerate() {
            for world in [World::Ocean, World::Gale, World::Hole, World::Clouds] {
                let mut t = Test::new(world, 0);
                t.change(|l| {
                    (l.drift, l.date) = (drift, true);
                    l.set_own(|o| (o.style, o.battery, o.date.style, o.date.at) = (Style::ALL[i * 3], Battery::Line, Dated::ALL[i * 2], [DateAt::Under, DateAt::LowRight][i % 2]));
                });
                t.run(20.);
                let (mut seen, mut was) = ([(1e6f32, -1e6f32); 2], t.v.rest.unwrap());
                for m in 0..900 {
                    // A minute goes by, with long enough at the start of it to creep to where it's going.
                    t.now = ((t.now / 60.).floor() + 1.) * 60.;
                    t.run(8.);
                    let at = t.v.rest.unwrap();
                    assert!((at.0 - was.0).abs() < 4. && (at.1 - was.1).abs() < 4., "{drift:?} jumped from {was:?} to {at:?} at {m}");
                    was = at;
                    seen = [(seen[0].0.min(at.0), seen[0].1.max(at.0)), (seen[1].0.min(at.1), seen[1].1.max(at.1))];
                    let b = t.v.dated;
                    assert!(b[0] > 0. && b[2] < t.v.wide && b[1] > 0. && b[3] < 625., "{drift:?} {world:?} {b:?}");
                }
                let far = seen.map(|s| s.1 - s.0);
                let least = [20., 60., 150., 150.][i];
                assert!(far[0] >= least && far[1] >= 14., "{drift:?} {world:?} only went {far:?}");
            }
        }
    }

    #[test]
    fn nothing_hops_while_it_rests() {
        for drift in [Drift::Just, Drift::Little, Drift::Far, Drift::All] {
            let mut t = Test::new(World::Hole, 0);
            t.change(|l| l.drift = drift);
            t.run(20.);
            let mut was = (t.v.rest.unwrap(), t.v.roam.unwrap());
            for _ in 0..600 {
                t.now = t.drew + t.pace.wait;
                t.frame();
                let now = (t.v.rest.unwrap(), t.v.roam.unwrap());
                for (a, b) in [(was.0, now.0), (was.1, now.1)] {
                    assert!((a.0 - b.0).abs() * t.v.k < 1.7 && (a.1 - b.1).abs() * t.v.k < 1.7, "{drift:?} hopped from {a:?} to {b:?}");
                }
                was = now;
            }
        }
    }

    #[test]
    fn a_tap_anywhere_else_finishes_changing_it() {
        let mut t = Test::new(World::Ocean, 0);
        t.run(5.);
        t.v.edit(true, t.now);
        t.v.press(900., 300., t.now);
        t.v.lift(902., 301., 20., t.now);
        assert!(matches!(t.v.asks.pop(), Some(Ask::Done)));
        // Moving something isn't a tap.
        t.v.press(900., 300., t.now);
        t.v.drag(1100., 400., 20., t.now);
        t.v.lift(1100., 400., 20., t.now);
        assert!(t.v.asks.is_empty());
    }

    #[test]
    fn as_full_as_its_allowed_to_be_is_full() {
        let mut t = Test::new(World::Ocean, 0);
        t.v.power(Some(Charge { level: 0.8, charging: true, minutes: None, held: true }));
        assert_eq!(0.8, t.v.charge.unwrap().level);
        t.change(|l| l.full = 80);
        assert_eq!((1., "full".to_string()), (t.v.charge.unwrap().level, t.v.charge.unwrap().words()));
        t.v.power(Some(Charge { level: 0.4, charging: true, minutes: None, held: false }));
        assert_eq!(0.5, t.v.charge.unwrap().level);
    }

    #[test]
    fn it_says_so_when_windows_wont_let_it_listen() {
        let mut t = Test::new(World::Ocean, 0);
        t.run(5.);
        assert!(!t.says("keeping your notifications"));
        t.v.refused = true;
        t.v.tell_off(t.now);
        t.run(2.);
        assert!(t.says("keeping your notifications") && t.v.buttons.iter().any(|b| matches!(b.1, Ask::Allow)));
        t.run(40.);
        assert!(!t.says("keeping your notifications"), "it doesn't stay there for ever");
    }

    #[test]
    fn small_movements_settle_or_carry_on() {
        for world in [World::Gale, World::Hole, World::Koi, World::Great] {
            let mut t = Test::new(world, 0);
            t.v.power(Some(Charge { level: 0.6, charging: true, minutes: None, held: false }));
            t.change(|l| l.set_own(|o| o.battery = Battery::Line));
            t.change(|l| l.swirl = false);
            t.run(40.);
            assert_eq!((0., 0), (t.v.alive, t.v.pace(t.now, 0., false, &clock(t.now)).fps), "{world:?} rests");
            let was = t.v.flow;
            t.change(|l| l.rest = Rest::Charging);
            t.run(20.);
            assert!(
                t.v.alive == 1. && t.v.flow != was && t.v.pace(t.now, 0., false, &clock(t.now)).fps == if world == World::Hole { 30 } else { 60 },
                "{world:?} carries on"
            );
            t.v.power(Some(Charge { level: 0.6, charging: false, minutes: None, held: false }));
            t.run(20.);
            assert_eq!(0., t.v.alive, "{world:?} settles when it's unplugged");
        }
    }

    #[test]
    fn a_new_size_is_grown_into() {
        let mut t = Test::new(World::Ocean, 0);
        t.run(5.);
        t.v.edit(true, t.now);
        t.run(1.);
        t.change(|l| l.set_own(|o| o.size = 150));
        let mut was = t.v.sized;
        t.run(0.02);
        assert!(t.v.sized > was && t.v.sized < 125., "it doesn't jump, {}", t.v.sized);
        for _ in 0..40 {
            was = t.v.sized;
            t.run(0.02);
            assert!(t.v.sized >= was);
        }
        assert_eq!(150., t.v.sized);
    }

    #[test]
    fn the_gas_keeps_turning_with_nobody_there() {
        let mut t = Test::new(World::Hole, 0);
        t.v.power(Some(Charge { level: 0.8, charging: true, minutes: None, held: true }));
        t.run(600.);
        let was = t.v.place;
        t.run(10.);
        assert!(
            (t.v.place - was - 10.).abs() < 0.2 && t.pace.fps == 30,
            "it turns all day while it's plugged in, {} {}",
            t.v.place - was,
            t.pace.fps
        );
        t.v.power(Some(Charge { level: 0.8, charging: false, minutes: None, held: false }));
        t.run(200.);
        assert_eq!((0., 0), (t.v.alive, t.pace.fps), "on the battery it settles");
        t.v.touched = t.now;
        t.run(20.);
        assert_eq!(1., t.v.alive, "and a touch starts it again");
        t.change(|l| l.swirl = false);
        t.run(20.);
        assert_eq!(0., t.v.alive);
    }

    #[test]
    fn the_date_can_be_dragged_by_itself() {
        let mut t = Test::new(World::Ocean, 0);
        t.change(|l| {
            l.date = true;
            l.set_own(|o| o.date.at = DateAt::TopLeft);
        });
        t.run(5.);
        t.v.edit(true, t.now);
        t.frame();
        let (b, k, top) = (t.v.dated, t.v.k, t.v.top);
        let at = ((b[0] + b[2]) / 2. * k, ((b[1] + b[3]) / 2. + top) * k);
        t.v.press(at.0, at.1, t.now);
        let l = t.v.drag(at.0 + 200. * k, at.1 + 150. * k, 20., t.now).unwrap();
        assert_eq!(((200, 150), (0, 0)), ((l.own().date.x, l.own().date.y), (l.own().x, l.own().y)));
        assert!(t.v.moving());
        t.v.lift(at.0, at.1, 20., t.now);
        assert!(!t.v.moving());
        t.v.press(500. * k, 200. * k, t.now);
        let l = t.v.drag(560. * k, 200. * k, 20., t.now).unwrap();
        assert_eq!((60, 0), (l.own().x, l.own().date.x), "anywhere else moves the time");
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
                let half = v.art.across(v.look.own().weight, &v.text) * v.clock_at.2 / 2.;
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
        t.v.set_mail(
            (0..20).map(|n| Mail { key: format!("k{n}"), name: format!("Person {n}"), lines: vec!["x".into()], ids: vec![], time: n }).collect(),
        );
        t.run(8.);
        assert_eq!(MOST, t.v.ones.len());
        assert!(t.says("+12 more") && t.v.learned);
    }

    #[test]
    fn every_clock_and_battery_can_be_drawn_anywhere() {
        for world in [World::Ocean, World::Forest, World::Gale, World::Koi] {
            for style in Style::ALL {
                for battery in Battery::ALL {
                    let mut t = Test::new(world, 1);
                    t.v.power(Some(Charge { level: 0.63, charging: true, minutes: Some(50), held: false }));
                    t.change(|l| {
                        l.set_own(|o| (o.style, o.battery) = (*style, *battery));
                        l.seconds = true;
                    });
                    t.run(4.);
                    assert!(t.c.drawn > 0);
                }
            }
        }
    }

    #[test]
    fn a_beating_colon_costs_one_picture_a_second() {
        let mut t = Test::new(World::Ocean, 0);
        t.change(|l| l.seconds = true);
        t.run(130.);
        assert_eq!(0, t.pace.fps);
        let n = t.run(30.);
        assert!((29..=32).contains(&n) || (n as f64) < 30. + 120., "{n}");
    }

    #[test]
    fn every_way_for_a_minute_to_change_ends() {
        for turn in [Turn::Roll, Turn::Fade, Turn::Sink, Turn::Dust] {
            for style in [Style::Glass, Style::Words] {
                let mut t = Test::new(World::Deep, 0);
                t.change(|l| {
                    l.turn = turn;
                    l.set_own(|o| o.style = style);
                });
                t.run(70.);
                let mut dust = 0;
                // It drifts by a dot now and then, and then the minute changes.
                for _ in 0..8 {
                    if t.pace.fps == 0 {
                        t.now = t.drew + t.pace.wait;
                        t.frame();
                    }
                }
                assert_eq!(120, t.pace.fps);
                for _ in 0..400 {
                    t.now += 1. / 120.;
                    t.frame();
                    dust += t.c.fx.iter().filter(|f| matches!(f, Fx::Dust { .. })).count();
                }
                assert_eq!(turn == Turn::Dust, dust > 0);
                assert_eq!(0, t.pace.fps, "{turn:?}");
            }
        }
    }

    #[test]
    fn a_storm_draws_nothing_between_the_flashes() {
        let mut t = Test::new(World::Clouds, 2);
        t.change(|l| l.speed = 40);
        t.run(20.);
        let (mut rest, mut busy) = (0, 0);
        for _ in 0..1200 {
            t.run(0.1);
            if t.pace.fps == 0 {
                rest += 1;
            } else {
                busy += 1;
            }
        }
        assert!(rest > 200 && busy > 200, "dark for {rest} and lit for {busy}");
        // With nothing moving it only happens when it's touched.
        t.change(|l| l.moving = false);
        t.run(20.);
        assert!(t.run(50.) < 300);
        let (x, _) = t.first();
        t.v.press(x, 300., t.now);
        t.v.lift(x, 300., 20., t.now + 0.05);
        t.frame();
        t.run(0.5);
        assert!(t.pace.fps > 0 && t.v.ones.iter().any(|o| o.glow > 0.05));
    }

    #[test]
    fn a_flick_with_nothing_in_between_still_counts() {
        let mut t = Test::new(World::Ocean, 1);
        t.run(4.);
        let (x, y) = t.first();
        t.v.press(x, y, t.now);
        t.v.lift(x + 420., y, 20., t.now + 0.04);
        assert_eq!(1, t.v.asks.len(), "{:?}", t.v.asks);
        assert!(!t.v.is_reading());
    }

    #[test]
    fn a_long_press_is_never_a_tap_however_slow_it_is() {
        for people in [0, 2] {
            let mut t = Test::new(World::Deep, people);
            t.run(4.);
            t.v.press(1440., 900., t.now);
            t.v.lift(1441., 900., 20., t.now + 0.9);
            assert_eq!(vec![Ask::Edit], t.v.asks);
            t.run(1.);
            assert!(t.v.buttons.is_empty() && !t.v.is_reading());
        }
        // It's still a tap if it's short, and still a swipe if it goes somewhere.
        let mut t = Test::new(World::Deep, 0);
        t.run(4.);
        t.v.press(1440., 900., t.now);
        t.v.lift(1441., 900., 20., t.now + 0.3);
        t.run(1.);
        assert!(t.v.asks.is_empty() && !t.v.buttons.is_empty());
        t.v.press(2400., 1400., t.now);
        t.v.lift(1200., 1400., 20., t.now + 0.7);
        assert_eq!(vec![Ask::Swipe(1)], t.v.asks);
    }

    #[test]
    fn a_swipe_across_the_dark_changes_the_look() {
        let mut t = Test::new(World::Ocean, 0);
        t.run(4.);
        t.v.press(2000., 1500., t.now);
        t.v.drag(1200., 1510., 20., t.now + 0.1);
        t.v.lift(1000., 1510., 20., t.now + 0.2);
        assert_eq!(vec![Ask::Swipe(1)], t.v.asks);
    }

    #[test]
    fn holding_still_is_how_to_change_it() {
        let mut t = Test::new(World::Koi, 2);
        t.run(4.);
        t.v.press(1440., 900., t.now);
        for _ in 0..80 {
            t.now += 0.01;
            t.frame();
        }
        assert_eq!(vec![Ask::Edit], t.v.asks);
        t.v.lift(1440., 900., 20., t.now);
        assert!(!t.v.is_reading() && t.v.asks.len() == 1);
        t.v.edit(true, t.now);
        // One finger moves it, two change how big it is, and neither can lose it.
        t.v.press(1440., 900., t.now);
        let l = t.v.drag(1440. + 288., 900. - 144., 20., t.now).unwrap();
        assert_eq!((100, -50), (l.own().x, l.own().y));
        t.v.set_look(l, t.now);
        let l = t.v.drag(1440. + 9000., 900., 20., t.now).unwrap();
        assert_eq!((REACH.0, 0), (l.own().x, l.own().y));
        assert_eq!(None, t.v.pinched(400., t.now));
        let l = t.v.pinched(600., t.now).unwrap();
        assert_eq!(150, l.own().size);
        t.v.set_look(l, t.now);
        assert_eq!(SIZES.1, t.v.pinched(9000., t.now).unwrap().own().size);
        assert_eq!(None, t.v.drag(0., 0., 20., t.now), "not while there are two");
        t.v.lift(0., 0., 20., t.now);
        t.run(3.);
        assert!(t.v.asks.len() == 1);
    }

    #[test]
    fn the_time_stays_on_the_screen_wherever_its_put() {
        for style in Style::ALL {
            for (w, h) in [(2880., 1800.), (1800., 2880.)] {
                let mut t = Test::new(World::Ocean, 0);
                t.v.resize(w, h);
                t.change(|l| l.set_own(|o| (o.style, o.x, o.y, o.size) = (*style, 999, 999, 170)));
                t.run(3.);
                let (x, y, _) = t.v.clock_at;
                let (from, to) = t.v.span();
                assert!(x > 50. && x < t.v.wide - 50. && y > from + 50. && y < to - 50., "{style:?}");
            }
        }
    }

    #[test]
    fn each_person_can_be_different() {
        let mut t = Test::new(World::Ocean, 0);
        t.v.set_mail(vec![Mail { key: "a".into(), name: "Pat".into(), lines: vec!["x".into()], ids: vec![], time: 0 }]);
        t.run(2.);
        let was = t.v.ones[0].ink;
        t.change(|l| {
            let p = l.who.get_mut("a").unwrap();
            (p.ink, p.near, p.pace) = (Some(0xFF5FB0), 1, -1);
        });
        let o = &t.v.ones[0];
        assert!(o.ink != was && o.close > 1. && o.pace < 1.);
        t.change(|l| l.who.get_mut("a").unwrap().hidden = true);
        t.run(4.);
        assert!(t.v.ones.is_empty());
    }

    #[test]
    fn the_great_moth_has_room_for_four() {
        let mut t = Test::new(World::Great, 6);
        t.run(6.);
        assert!(t.v.ones.len() == 4 && t.says("+2 more"));
        let mut slots: Vec<_> = t.v.ones.iter().map(|o| o.swim.slot).collect();
        slots.sort();
        assert_eq!(vec![0, 1, 2, 3], slots);
    }

    #[test]
    fn being_plugged_in_shows_and_then_its_over() {
        let mut t = Test::new(World::Deep, 0);
        t.change(|l| l.set_own(|o| o.battery = Battery::Line));
        t.v.power(Some(Charge { level: 0.4, charging: false, minutes: None, held: false }));
        t.run(70.);
        assert_eq!(0, t.pace.fps);
        t.v.power(Some(Charge { level: 0.4, charging: true, minutes: Some(80), held: false }));
        t.frame();
        assert_eq!(120, t.pace.fps);
        t.run(8.);
        assert_eq!(0, t.pace.fps);
    }

    #[test]
    fn whatever_passes_far_below_goes_away_again() {
        let mut t = Test::new(World::Koi, 0);
        t.run(5.);
        t.v.pass_by();
        t.run(10.);
        assert!(t.pace.fps > 0);
        t.run(80.);
        assert!(t.v.visitor.is_none());
        t.run(5.);
        assert_eq!(0, t.pace.fps);
    }

    #[test]
    fn it_can_run_for_weeks() {
        for world in [World::Clouds, World::Koi] {
            let mut t = Test::new(world, 3);
            t.v.t = ROUND - 3.;
            t.v.next_flash = t.v.t + 1.;
            t.run(60.);
            assert!(t.v.t < 60. && t.v.next_flash < t.v.t + 30.);
            assert!(t.v.ones.iter().all(|o| o.swim.t < ROUND));
        }
    }

    /// Draws everything as large as it ever gets, on a screen of 2880 by 1800, and checks that every picture has at least
    /// one dot of its own for each of the screen's. Stood upright, what fills the screen is brought closer until it does, so
    /// there it's only shown how close each comes. art/audit.py runs this and shows the list.
    #[test]
    fn every_picture_is_as_sharp_as_the_screen() {
        let mut short = vec![];
        for (w, h) in [(2880., 1800.), (1800., 2880.)] {
            let mut largest: std::collections::BTreeMap<Pic, (f32, f32)> = Default::default();
            let mut keep = |t: &Test| {
                for (p, v) in &t.c.largest {
                    let was = largest.entry(*p).or_default();
                    *was = (was.0.max(v.0), was.1.max(v.1));
                }
            };
            for world in World::ALL {
                let mut t = Test::new(world, 0);
                t.c.measure = true;
                t.v.resize(w, h);
                let kinds = world.kinds();
                // Six people, each something else, and as close as they can be asked to come.
                t.change(|l| {
                    for (n, k) in kinds.iter().enumerate() {
                        let mut p = crate::look::Person { name: format!("P{n}"), near: 1, ..Default::default() };
                        p.set(*k);
                        l.who.insert(format!("k{n}"), p);
                    }
                    l.pulse = Pulse::Off;
                });
                t.v.set_mail(
                    (0..6).map(|n| Mail { key: format!("k{n}"), name: format!("P{n}"), lines: vec!["x".into()], ids: vec![], time: n }).collect(),
                );
                t.run(60.);
                for _ in 0..6 {
                    t.v.turn_page(1, t.now);
                    t.run(4.);
                }
                t.v.back(t.now);
                t.run(3.);
                keep(&t);
            }
            // The numbers, as big as they'll go, in each thickness.
            for weight in [200, 300, 400, 500] {
                for minute in 0..60 {
                    let mut t = Test::new(World::Deep, 0);
                    t.c.measure = true;
                    t.v.resize(w, h);
                    t.now += minute as f64 * 73. * 60.;
                    t.change(|l| l.set_own(|o| (o.weight, o.size) = (weight, SIZES.1)));
                    t.run(2.);
                    keep(&t);
                }
            }
            for (p, (wide, high)) in &largest {
                let upright = h > w;
                let (w, h) = crate::pics::size(*p);
                let least = (w as f32 / wide.max(1.)).min(h as f32 / high.max(1.));
                println!(
                    "AUDIT {} {} {w} {h} {wide:.0} {high:.0} {least:.2} {}",
                    if upright { "upright" } else { "flat" },
                    crate::pics::name(*p),
                    if crate::pics::ours(*p) { "laptop" } else { "phone" }
                );
                if least < 0.995 && !upright {
                    short.push(format!("{} is only {least:.2}", crate::pics::name(*p)));
                }
            }
        }
        assert!(short.is_empty(), "{short:#?}");
    }

    #[test]
    fn names_in_a_storm_never_run_into_each_other() {
        let long = ["Alex", "Family group", "Christopher Montgomery-Featherstonehaugh", "Neighbourhood Watch Committee", "Mum", "Supercalifragilistic", "Book club", "Dr Oluwaseun Adeyemi-Clarke"];
        for world in [World::Clouds, World::Gale] {
            for (w, h) in [(2880., 1800.), (1800., 2880.), (1920., 1080.)] {
                for people in [2, 3, 6, 8] {
                    for text_size in [100, 140] {
                        let mut t = Test::new(world, 0);
                        t.v.resize(w, h);
                        t.change(|l| l.text_size = text_size);
                        let mail = |n: usize| Mail { key: format!("k{n}"), name: long[n].into(), lines: vec!["x".into()], ids: vec![], time: n as i64 };
                        t.v.set_mail((0..people).map(mail).collect());
                        for _ in 0..12 {
                            t.run(5.);
                            let v = &t.v;
                            assert_eq!(people, v.ones.len());
                            for (i, a) in v.ones.iter().enumerate() {
                                let x = a.tag_x.unwrap();
                                assert!(x - a.half > 0. && x + a.half < v.wide, "{} is off the side", a.name);
                                assert!(a.name.chars().count() > 3 || a.name.len() == a.mail.name.len(), "{} is all that's left of {}", a.name, a.mail.name);
                                for b in &v.ones[i + 1..] {
                                    let apart = (x - b.tag_x.unwrap()).abs() - a.half - b.half;
                                    assert!(apart > 6. || (a.tag_y - b.tag_y).abs() > a.point.max(b.point) * 0.9, "{} and {} are {apart:.0} apart, {world:?} {w} x {h}", a.name, b.name);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
