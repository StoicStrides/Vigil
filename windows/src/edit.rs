//! Changing the clock while you look at it. There are no boxes and no pages, only words over the scene itself: what's
//! chosen is lit, and everything else waits in the dark. Whatever you touch happens straight away.

use crate::dates::Dated;
use crate::face::{Battery, Style};
use crate::geom::*;
use crate::look::*;
use crate::page::*;
use crate::paper::*;
use crate::swim::*;
use std::rc::Rc;

const DIM: Rgb = rgb(0xA3AFB5);
const FAINT: Rgb = rgb(0x7D8A90);
const TABS: [&str; 9] = ["Scene", "Clock", "Date", "Battery", "Colour", "Messages", "Alive", "Night", "Looks"];
/// Where the date can be put.
const PUT: [DateAt; 6] = [DateAt::Under, DateAt::Above, DateAt::TopLeft, DateAt::TopRight, DateAt::LowLeft, DateAt::LowRight];
/// How tall each line of words is, in Windows' own units.
const LINE: f32 = 48.;
const TAB: f32 = 54.;
/// How far down the dark behind them starts.
const VEIL: f32 = 46.;

pub struct Edit {
    pub open: bool,
    pub out: f32,
    tab: usize,
    tall: f32,
    /// Where the words start, from the top of the screen.
    top: f32,
    /// Something's just been chosen, so whatever it changed ought to be somewhere that it can be seen.
    fresh: bool,
    /// Out of the way while something's being moved.
    pub hush: bool,
    quiet: f32,
    /// Another page of them comes in gently, instead of being there all at once.
    turned: f32,
    luck: Luck,
    pub hands: Hands,
}
impl Default for Edit {
    fn default() -> Edit {
        Edit { open: false, out: 0., tab: 1, tall: 0., top: 1e6, fresh: true, hush: false, quiet: 0., turned: 1., luck: Luck::new(3), hands: Hands::default() }
    }
}

/// One word, or one dot of colour, that can be chosen.
enum Bit {
    Word(String, bool, Hit),
    Spot(u32, bool, Hit),
}

struct Lines<'a, 'b> {
    p: &'a mut Page<'b>,
    lit: Rgb,
    /// Only finding out how tall it'll be.
    dry: bool,
}

impl Lines<'_, '_> {
    /// Words side by side in the middle, on as many lines as they need.
    fn bits(&mut self, label: &str, all: Vec<Bit>, font: Font, size: f32, high: f32) {
        let p = &mut *self.p;
        let label = (!label.is_empty()).then(|| p.card(label, Font::Light, 14.5, None));
        let e = p.e;
        let first = label.map_or(0., |c| c.w / e + 22.);
        let mut cards = vec![];
        for b in &all {
            cards.push(match b {
                Bit::Word(t, ..) => {
                    let c = p.card(t, font, size, None);
                    (Some(c), (c.w / e + 26.).max(46.))
                }
                Bit::Spot(..) => (None, 46.),
            });
        }
        let mut lines: Vec<(usize, usize, f32)> = vec![(0, 0, first)];
        for (i, (_, w)) in cards.iter().enumerate() {
            let now = lines.last_mut().unwrap();
            if now.2 + w > p.w && now.1 > now.0 {
                lines.push((i, i + 1, *w));
            } else {
                *now = (now.0, i + 1, now.2 + w);
            }
        }
        let mut all = all.into_iter();
        for (n, (from, to, w)) in lines.into_iter().enumerate() {
            let mut x = p.x + (p.w - w).max(0.) / 2.;
            if let Some(c) = label.filter(|_| n == 0) {
                if !self.dry {
                    p.put(&c, x + 10., p.y + (high - c.h / e) / 2., FAINT);
                }
                x += first;
            }
            for (card, w) in &cards[from..to] {
                let to = [x, p.y, *w, high];
                match (all.next(), card) {
                    _ if self.dry => {}
                    (Some(Bit::Word(_, on, hit)), Some(c)) => {
                        p.put(c, x + (w - c.w / e) / 2., p.y + (high - c.h / e) / 2., if on { self.lit } else { DIM });
                        p.hit(to, hit);
                    }
                    (Some(Bit::Spot(c, on, hit)), _) => {
                        p.spot(x + w / 2., p.y + high / 2., c, on, 8.);
                        p.hit(to, hit);
                    }
                    _ => {}
                }
                x += w;
            }
            p.y += high;
        }
    }
    fn some(&mut self, label: &str, all: Vec<Bit>) {
        self.bits(label, all, Font::Regular, 16., LINE);
    }
    fn pick(&mut self, label: &str, all: &[(&str, i32)], now: i32, set: Set) {
        self.some(label, all.iter().map(|(t, v)| Bit::Word(t.to_string(), *v == now, Hit::Set(set, *v))).collect());
    }
    /// Any number of them can be on.
    fn many(&mut self, label: &str, all: &[(&str, bool, Set)]) {
        self.some(label, all.iter().map(|(t, on, set)| Bit::Word(t.to_string(), *on, Hit::Set(*set, !*on as i32))).collect());
    }
    #[allow(clippy::too_many_arguments)]
    fn dial(&mut self, label: &str, lo: i32, hi: i32, now: i32, unit: &str, set: Set) {
        let (lit, p) = (self.lit, &mut *self.p);
        if !self.dry {
            let (e, mid) = (p.e, p.x + p.w / 2.);
            let long = (p.w * 0.36).min(270.);
            let (x0, x1, y) = (mid - long / 2., mid + long / 2., p.y + LINE / 2.);
            let name = p.card(label, Font::Light, 14.5, Some((p.w - long) / 2. - 26.));
            let value = p.card(&format!("{now}{unit}"), Font::Regular, 15., None);
            p.put(&name, x0 - 18. - name.w / e, y - name.h / e / 2., FAINT);
            p.put(&value, x1 + 18., y - value.h / e / 2., lit);
            let share = p.pull.filter(|h| h.0 == p.hits.len()).map_or(unit_of(now, lo, hi), |h| h.1);
            let at = lerp(x0, x1, share);
            p.block([x0, y - 1., long, 2.], 1., 0., TRACK, 0.55);
            p.block([x0, y - 1., (at - x0).max(2.), 2.], 1., 0., lit, 1.);
            p.block([at - 7., y - 7., 14., 14.], 7., 0., lit, 1.);
            p.hit([x0 - 14., p.y, long + 28., LINE], Hit::Slide(set, lo, hi, now, x0, x1));
        }
        self.p.y += LINE;
    }
    fn dots(&mut self, label: &str, all: Vec<(u32, bool, Hit)>) {
        self.some(label, all.into_iter().map(|(c, on, h)| Bit::Spot(c, on, h)).collect());
    }
    /// What colour some words are: a rule, or a colour of their own.
    fn inks(&mut self, label: &str, now: Ink, set: fn(&mut Look, Ink)) {
        self.colours(label, now, set, true);
    }
    /// The same for something that doesn't belong to anybody.
    fn some_inks(&mut self, label: &str, now: Ink, set: fn(&mut Look, Ink)) {
        self.colours(label, now, set, false);
    }
    fn colours(&mut self, label: &str, now: Ink, set: fn(&mut Look, Ink), theirs: bool) {
        let hit = |i: Ink| Hit::Tap(Rc::new(move |l: &mut Look| set(l, i)));
        let rules = [("Match them", Ink::Theirs), ("Match the clock", Ink::Clock), ("Soft white", Ink::Soft)];
        let mut all: Vec<Bit> = rules.iter().skip(!theirs as usize).map(|(t, i)| Bit::Word(t.to_string(), now == *i, hit(*i))).collect();
        all.extend(CLOCK[..7].iter().map(|c| Bit::Spot(c.1, now == Ink::Own(c.1), hit(Ink::Own(c.1)))));
        self.some(label, all);
    }
}

fn unit_of(v: i32, lo: i32, hi: i32) -> f32 {
    unit((v - lo) as f32 / (hi - lo) as f32)
}

impl Edit {
    pub fn show(&mut self, now: f64) {
        // It opens where it was left.
        *self = Edit { open: true, out: self.out, tab: self.tab, luck: Luck::new(now.to_bits()), hands: Hands::new(now), ..Edit::default() };
    }
    pub fn go(&mut self, tab: usize) {
        if tab != self.tab {
            self.turned = 0.;
        }
        self.tab = tab;
        self.fresh = true;
        self.hands.top();
        self.hands.focus = None;
    }
    /// Once after anything's been chosen: how far down the clock can be seen, in the screen's own dots, or nothing if it doesn't
    /// matter.
    pub fn above(&mut self) -> Option<Option<f32>> {
        let lifts = self.open && matches!(self.tab, 1..=3);
        std::mem::take(&mut self.fresh).then(|| lifts.then(|| (self.top + VEIL * 0.5) * self.hands.dots))
    }
    /// Whether a finger here is for these words, rather than for the clock.
    pub fn covers(&self, x: f32, y: f32) -> bool {
        self.open && (y / self.hands.dots > self.top + VEIL * 0.6 || self.hands.find(x, y).is_some())
    }

    /// Draws them, and says whether they're still moving.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&mut self, c: &mut dyn Paper, size: (f32, f32), dots: f32, k: f32, look: &Look, facts: &Facts, night: f32, dt: f32) -> bool {
        self.out = ease(self.out, self.open as i32 as f32, dt, 7.);
        if self.out <= 0. {
            return false;
        }
        let (e, wide, high) = (dots / k, size.0 / dots, size.1 / dots);
        let hue = look.hues().last().copied().unwrap_or(Rgb::WHITE);
        let lit = blend(hue, Rgb::WHITE, 0.25);
        let at = Place::HERE.scale(k, k);
        self.quiet = ease(self.quiet, self.hush as i32 as f32, dt, 9.);
        let show = soft(self.out) * (1. - 0.9 * self.quiet);
        self.turned = (self.turned + dt * 5.).min(1.);
        let turned = 1. - (1. - self.turned).powi(3);
        #[rustfmt::skip]
        let mut p = Page { pull: self.hands.pulled(), c, at, e, x: 14., w: wide - 28., y: 0., hits: vec![], focus: self.hands.focus, seen: (0., high), night, hue: rgb(look.night_colour), alpha: show };

        // How tall it all is comes first, because it stands on the bottom of the screen.
        let mut l = Lines { p: &mut p, lit, dry: true };
        tab(&mut l, self.tab, look, facts);
        self.tall = l.p.y;
        l.p.y = 0.;
        tabs(&mut l, self.tab);
        let foot = high - l.p.y - 8.;
        let room = self.tall.min(high * 0.42).max(LINE * 2.).min(self.tall);
        let from = foot - room;
        self.top = from - VEIL;

        let y = self.top * e;
        let to = [0., y, wide * e, VEIL * e];
        let black = Rgb::BLACK;
        p.c.fade(&at, to, black, 0., 0.66 * show);
        p.c.fade(&at, [0., y + VEIL * e, wide * e, (high - from) * e + 1.], black, 0.66 * show, 0.94 * show);

        let h = &mut self.hands;
        h.left = 0.;
        h.dots = dots;
        h.seen = (from, foot);
        h.drift(self.tall, dt);
        p.seen = h.seen;
        p.y = from - h.scroll + 16. * (1. - show) + 12. * (1. - turned);
        p.alpha = show * turned;
        let clip = self.tall > room + 0.5;
        if clip {
            p.c.between(Some((from * dots, foot * dots)));
        }
        let mut l = Lines { p: &mut p, lit, dry: false };
        tab(&mut l, self.tab, look, facts);
        if clip {
            l.p.c.between(None);
        }
        h.moving = l.p.hits.len();
        l.p.y = foot;
        l.p.alpha = show;
        tabs(&mut l, self.tab);

        // These two wait at the top, out of the way.
        for (t, on, hit, right) in [("Surprise me", false, Hit::Go(Go::Surprise), false), ("Done", true, Hit::Do(Do::Close), true)] {
            let card = p.card(t, Font::Regular, 16., None);
            let w = card.w / e + 28.;
            let to = [if right { wide - w - 18. } else { 18. }, 10., w, 48.];
            p.block([to[0] + 4., to[1] + 7., w - 8., 34.], 17., 0., Rgb::BLACK, 0.6);
            p.put(&card, to[0] + 14., to[1] + (48. - card.h / e) / 2., if on { lit } else { DIM });
            p.hit(to, hit);
        }
        h.hits = p.hits;
        h.drifting() || self.turned < 1. || self.out != self.open as i32 as f32 || self.quiet != self.hush as i32 as f32
    }

    pub fn then(&mut self, t: Option<Then>, look: &Look) -> Option<Do> {
        let t = t?;
        self.fresh = true;
        match t {
            Then::Do(d) => Some(d),
            Then::Go(Go::Tab(i)) => {
                self.go(i);
                None
            }
            Then::Go(Go::Surprise) => Some(self.surprise(look)),
            Then::Go(_) => None,
        }
    }

    fn surprise(&mut self, look: &Look) -> Do {
        let mut up_to = |n: usize| (self.luck.next() * n as f32) as usize % n;
        let style = Style::ALL[up_to(Style::ALL.len())];
        let batteries: Vec<Battery> = Battery::ALL.iter().copied().filter(|b| *b != Battery::Off).collect();
        let battery = batteries[up_to(batteries.len())];
        let turn = [Turn::Roll, Turn::Fade, Turn::Sink, Turn::Dust][up_to(4)];
        let size = 80 + up_to(45) as i32;
        let mut left: Vec<u32> = palette(look.world).into_iter().map(|c| c.1).collect();
        let colours = (0..1 + up_to(3)).map(|_| left.swap_remove(up_to(left.len()))).collect();
        change(look, |l| {
            l.set_own(|o| (o.style, o.battery, o.size) = (style, battery, size));
            l.turn = turn;
            l.set_colours(colours);
        })
    }
}

fn tabs(l: &mut Lines, now: usize) {
    let mut all: Vec<Bit> = TABS.iter().enumerate().map(|(i, t)| Bit::Word(t.to_string(), i == now, Hit::Go(Go::Tab(i)))).collect();
    all.push(Bit::Word("Set-up".into(), false, Hit::Do(Do::Setup)));
    l.bits("", all, Font::Medium, 17., TAB);
}

fn tab(p: &mut Lines, which: usize, l: &Look, f: &Facts) {
    let own = l.own();
    let habitat = l.world.scene().habitat;
    let many = habitat.words().0;
    match which {
        0 => {
            if l.world == World::Forest {
                p.dial("Moonlight", 15, 100, l.moon, "%", |l, v| l.moon = v);
                p.pick("The moon", &[("Always the same", 0), ("Tonight's real one", 1)], l.real_moon as i32, |l, v| l.real_moon = v == 1);
                p.pick("Light from their eyes", &[("Their colour", 1), ("Plain", 0)], l.own_light as i32, |l, v| l.own_light = v == 1);
            }
            if l.world == World::Orbit {
                p.pick("City lights", &[("Follow the time of day", 1), ("Always on", 0)], l.daylight as i32, |l, v| l.daylight = v == 1);
            }
            if l.moving {
                p.dial("Speed", 40, 250, l.speed, "%", |l, v| l.speed = v);
            }
            let set: Set = |l, v| l.moving = v == 1;
            if habitat == Habitat::Storm {
                p.pick("Lightning", &[("Comes and goes", 1), ("Only when touched", 0)], l.moving as i32, set);
            } else {
                p.pick(many, &[("Keep moving", 1), ("Stay still", 0)], l.moving as i32, set);
            }
            p.pick("At most", &[("2", 2), ("3", 3), ("4", 4), ("6", 6), ("8", 8)], l.busy, |l, v| l.busy = v);
            let all: Vec<_> = World::ALL.iter().enumerate().map(|(i, w)| (w.scene().label, i as i32)).collect();
            let now = World::ALL.iter().position(|w| *w == l.world).unwrap_or(0) as i32;
            p.pick("", &all, now, |l, v| l.world = World::ALL[v as usize]);
        }
        1 => {
            p.many("Also show", &[("Beating colon", l.seconds, |l, v| l.seconds = v == 1)]);
            let turns = [Turn::Roll, Turn::Fade, Turn::Sink, Turn::Dust];
            let now = turns.iter().position(|t| *t == l.turn).unwrap_or(0) as i32;
            let set: Set = |l, v| l.turn = [Turn::Roll, Turn::Fade, Turn::Sink, Turn::Dust][v as usize];
            p.pick("When the minute changes", &[("Roll", 0), ("Fade", 1), ("Sink", 2), ("Turn to dust", 3)], now, set);
            if own.style == Style::Glass {
                p.pick("Weight", &[("Thin", 200), ("Light", 300), ("Regular", 400), ("Bold", 500)], own.weight, |l, v| l.set_own(|o| o.weight = v));
            }
            p.dial("Size", SIZES.0, SIZES.1, own.size, "%", |l, v| l.set_own(|o| o.size = v));
            let drifts = [Drift::Just, Drift::Little, Drift::Far, Drift::All];
            let now = drifts.iter().position(|d| *d == l.drift).unwrap_or(1) as i32;
            let set: Set = |l, v| l.drift = [Drift::Just, Drift::Little, Drift::Far, Drift::All][v as usize];
            p.pick("To protect the screen, everything drifts", &[("Just enough", 0), ("A little", 1), ("Further", 2), ("All over", 3)], now, set);
            if (own.x, own.y) != (0, 0) && l.drift != Drift::All {
                p.pick("Drag it anywhere", &[("Back to the middle", 1)], 0, |l, _| l.set_own(|o| (o.x, o.y) = (0, 0)));
            }
            let all: Vec<_> = Style::ALL.iter().enumerate().map(|(i, s)| (s.label(), i as i32)).collect();
            let now = Style::ALL.iter().position(|s| *s == own.style).unwrap_or(0) as i32;
            p.pick("", &all, now, |l, v| l.set_own(|o| o.style = Style::ALL[v as usize]));
        }
        2 => {
            let d = own.date;
            if l.date {
                p.some_inks("Colour", if d.ink == Ink::Theirs { Ink::Clock } else { d.ink }, |l, i| l.set_own(|o| o.date.ink = i));
                let faces = [DateFace::Own, DateFace::Thin, DateFace::Regular, DateFace::Bold, DateFace::Old];
                let now = faces.iter().position(|f| *f == d.face).unwrap_or(0) as i32;
                let set: Set = |l, v| l.set_own(|o| o.date.face = [DateFace::Own, DateFace::Thin, DateFace::Regular, DateFace::Bold, DateFace::Old][v as usize]);
                p.pick("Lettering", &[("Its own", 0), ("Thin", 1), ("Regular", 2), ("Bold", 3), ("Old style", 4)], now, set);
                p.dial("Size", DateOwn::SIZES.0, DateOwn::SIZES.1, d.size, "%", |l, v| l.set_own(|o| o.date.size = v));
                let now = PUT.iter().position(|a| *a == d.at).unwrap_or(0) as i32;
                let set: Set = |l, v| l.set_own(|o| (o.date.at, o.date.x, o.date.y) = (PUT[v as usize], 0, 0));
                let label = if (d.x, d.y) == (0, 0) { "Drag it, or put it" } else { "Moved from" };
                p.pick(label, &[("Under the time", 0), ("Above it", 1), ("Top left", 2), ("Top right", 3), ("Bottom left", 4), ("Bottom right", 5)], now, set);
            }
            let mut all = vec![("Off", -1)];
            all.extend(Dated::ALL.iter().enumerate().map(|(i, s)| (s.label(), i as i32)));
            let now = if l.date { Dated::ALL.iter().position(|s| *s == d.style).unwrap_or(0) as i32 } else { -1 };
            p.pick("", &all, now, |l, v| {
                l.date = v >= 0;
                if let Some(s) = Dated::ALL.get(v.max(0) as usize).filter(|_| v >= 0) {
                    l.set_own(|o| o.date.style = *s);
                }
            });
        }
        3 => {
            if own.battery != Battery::Off {
                let now = [When::Always, When::Charging, When::Low, When::Touch].iter().position(|w| *w == l.when).unwrap_or(0) as i32;
                let set: Set = |l, v| l.when = [When::Always, When::Charging, When::Low, When::Touch][v as usize];
                p.pick("Shown", &[("Always", 0), ("While charging", 1), ("When it's low", 2), ("When touched", 3)], now, set);
            }
            p.pick("Counts as full", &[("80%", 80), ("85%", 85), ("90%", 90), ("95%", 95), ("100%", 100)], l.full, |l, v| l.full = v);
            let all: Vec<_> = Battery::ALL.iter().enumerate().map(|(i, b)| (b.label(), i as i32)).collect();
            let now = Battery::ALL.iter().position(|b| *b == own.battery).unwrap_or(0) as i32;
            p.pick("", &all, now, |l, v| l.set_own(|o| o.battery = Battery::ALL[v as usize]));
        }
        4 => {
            let off = l.pulse == Pulse::Off;
            if off {
                p.dial("Brightness", 10, 100, l.brightest, "%", |l, v| (l.brightest, l.darkest) = (v, l.darkest.min(v)));
            } else {
                p.dial("One breath", 4, 30, l.breath, " s", |l, v| l.breath = v);
                p.dial("Brightest", 30, 100, l.brightest.max(30), "%", |l, v| l.brightest = v);
                p.dial("Darkest", 10, 80, l.darkest, "%", |l, v| l.darkest = v);
            }
            let now = [Pulse::Always, Pulse::Arrive, Pulse::Off].iter().position(|q| *q == l.pulse).unwrap_or(1) as i32;
            let set: Set = |l, v| l.pulse = [Pulse::Always, Pulse::Arrive, Pulse::Off][v as usize];
            p.pick("Breathes", &[("Always", 0), ("When someone writes", 1), ("Never", 2)], now, set);
            p.pick(many, &[("Their own colours", 0), ("Match the clock", 1)], l.matching as i32, |l, v| l.matching = v == 1);
            let chosen = l.colours();
            let last = chosen.last().copied();
            let hue = |c: u32| {
                let hit = Hit::Tap(Rc::new(move |l: &mut Look| {
                    let mut all = l.colours();
                    let had = all.contains(&c);
                    all.retain(|a| *a != c);
                    if l.pulse == Pulse::Off || !had {
                        all.push(c);
                    }
                    l.set_colours(all);
                }));
                (c, if off { last == Some(c) } else { chosen.contains(&c) }, hit)
            };
            p.dots(if off { "" } else { "Through" }, palette(l.world).into_iter().map(|c| hue(c.1)).collect());
        }
        5 => {
            p.pick("Tapping shows", &[("The whole message", 0), ("Only who it's from", 1)], l.names_only as i32, |l, v| l.names_only = v == 1);
            p.dial("Text size", 80, 140, l.text_size, "%", |l, v| l.text_size = v);
            p.inks("Messages", l.text_ink, |l, i| l.text_ink = i);
            p.inks("Names", l.name_ink, |l, i| l.name_ink = i);
        }
        6 => {
            let now = [Rest::Rest, Rest::Charging, Rest::Always].iter().position(|r| *r == l.rest).unwrap_or(0) as i32;
            let set: Set = |l, v| l.rest = [Rest::Rest, Rest::Charging, Rest::Always][v as usize];
            p.pick("With nobody there, small movements", &[("Settle and rest", 0), ("Carry on while charging", 1), ("Always carry on", 2)], now, set);
            if l.world == World::Hole {
                p.pick("The gas", &[("Keeps turning", 1), ("Only when someone's written", 0)], l.swirl as i32, |l, v| l.swirl = v == 1);
            }
            p.many(
                "Little things",
                &[
                    ("Gravity bends light", l.bend, |l, v| l.bend = v == 1),
                    ("Shooting stars", l.meteors, |l, v| l.meteors = v == 1),
                    ("Light when it's plugged in", l.surge, |l, v| l.surge = v == 1),
                    ("Everything notices you", l.wake, |l, v| l.wake = v == 1),
                ],
            );
        }
        7 => {
            if l.dim != Dim::Never {
                let shows = [NightShow::Same, NightShow::Names, NightShow::Nothing];
                let now = shows.iter().position(|s| *s == l.night_show).unwrap_or(0) as i32;
                let set: Set = |l, v| l.night_show = [NightShow::Same, NightShow::Names, NightShow::Nothing][v as usize];
                p.pick("Messages", &[("As usual", 0), ("Names only", 1), ("Hidden", 2)], now, set);
                if l.dim == Dim::Sensor && f.lux.is_some() {
                    p.dial("Changes below this much light", 1, 60, l.night_lux, "", |l, v| l.night_lux = v);
                } else if l.dim != Dim::Always {
                    p.dial("From", 0, 23, l.from, ":00", |l, v| l.from = v);
                    p.dial("Until", 0, 23, l.until, ":00", |l, v| l.until = v);
                }
                p.dial("Brightness", 5, 100, l.night_level, "%", |l, v| l.night_level = v);
                let hit = |c: u32| Hit::Tap(Rc::new(move |l: &mut Look| l.night_colour = c));
                p.dots("Colour", NIGHT.iter().map(|c| (c.1, c.1 == l.night_colour, hit(c.1))).collect());
            }
            p.dial("Overall brightness", 20, 100, l.screen, "%", |l, v| l.screen = v);
            let now = [Dim::Sensor, Dim::Hours, Dim::Always, Dim::Never].iter().position(|d| *d == l.dim).unwrap_or(0) as i32;
            let set: Set = |l, v| l.dim = [Dim::Sensor, Dim::Hours, Dim::Always, Dim::Never][v as usize];
            p.pick("Change colour", &[("When the room is dim", 0), ("By the hour", 1), ("Always", 2), ("Never", 3)], now, set);
        }
        _ => {
            if let Some(now) = l.looks.iter().find(|s| s.name == l.wearing) {
                let hours = [("Never", -1), ("At 7", 7), ("At 9", 9), ("At noon", 12), ("At 17", 17), ("At 20", 20), ("At 22", 22), ("At midnight", 0)];
                let set: Set = |l, v| {
                    let name = l.wearing.clone();
                    // Only one of them at a time.
                    l.looks.iter_mut().filter(|s| v >= 0 && s.from == v).for_each(|s| s.from = -1);
                    l.looks.iter_mut().filter(|s| s.name == name).for_each(|s| s.from = v);
                };
                p.pick(&format!("{} puts itself on", now.name), &hours, now.from, set);
                let (a, b) = (now.name.clone(), now.name.clone());
                let update = Hit::Tap(Rc::new(move |l: &mut Look| l.keep(Some(&a))));
                let forget = Hit::Tap(Rc::new(move |l: &mut Look| l.forget(&b)));
                p.some("", vec![Bit::Word(format!("Update {}", now.name), false, update), Bit::Word(format!("Forget {}", now.name), false, forget)]);
            }
            let label = if l.looks.is_empty() { "Keep this whole set-up, then swipe across the dark to change between them" } else { "" };
            let mut all = vec![Bit::Word("Save this as new".into(), false, Hit::Tap(Rc::new(|l: &mut Look| l.keep(None))))];
            for s in &l.looks {
                let name = s.name.clone();
                all.push(Bit::Word(s.name.clone(), s.name == l.wearing, Hit::Tap(Rc::new(move |l: &mut Look| l.wear(&name)))));
            }
            p.some(label, all);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw(e: &mut Edit, l: &Look, size: (f32, f32)) -> Nothing {
        let mut c = Nothing::default();
        for _ in 0..40 {
            c = Nothing::default();
            e.draw(&mut c, size, 2., 2.88, l, &Facts { lux: Some(20.), ..Facts::default() }, 0., 0.05);
        }
        c
    }
    fn shown(tab: usize) -> Edit {
        let mut e = Edit::default();
        e.show(0.);
        e.tab = tab;
        e
    }
    fn tap(e: &mut Edit, l: &Look, i: usize) -> Option<Do> {
        let b = e.hands.hits[i].0;
        let (x, y) = ((b[0] + b[2] / 2.) * 2., (b[1] + b[3] / 2.) * 2.);
        assert!(e.covers(x, y));
        e.hands.press(x, y, 1.);
        let t = e.hands.lift(l, 1.05);
        e.then(t, l)
    }

    #[test]
    fn every_word_can_be_touched_and_does_something() {
        for size in [(2880., 1800.), (1800., 2880.), (1920., 1080.)] {
            for world in World::ALL {
                for pulse in [Pulse::Arrive, Pulse::Off] {
                    let mut l = Look { world, pulse, dim: Dim::Hours, ..Look::default() };
                    l.keep(None);
                    for n in 0..TABS.len() {
                        let mut e = shown(n);
                        draw(&mut e, &l, size);
                        assert!(e.top > size.1 / 2. * 0.35, "it leaves room for the clock");
                        for (i, (b, h)) in e.hands.hits.iter().enumerate() {
                            assert!(b[0] >= 0. && b[0] + b[2] <= size.0 / 2. && b[2] >= 44. && b[3] >= 44., "{} {i}: {b:?}", TABS[n]);
                            if let Hit::Set(set, v) = h {
                                assert!(matches!(change(&l, |l| set(l, *v)), Do::Look(_)));
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn each_tab_opens() {
        let l = Look::default();
        let mut e = shown(1);
        for n in 0..TABS.len() {
            draw(&mut e, &l, (2880., 1800.));
            let i = e.hands.hits.iter().position(|h| matches!(h.1, Hit::Go(Go::Tab(t)) if t == n)).unwrap();
            assert_eq!(None, tap(&mut e, &l, i));
            assert_eq!(n, e.tab);
        }
    }

    #[test]
    fn a_surprise_changes_the_clock_and_not_the_scene() {
        let l = Look::default();
        let mut e = shown(1);
        let mut seen = vec![];
        for _ in 0..40 {
            let Do::Look(n) = e.surprise(&l) else { panic!() };
            assert!(n.world == l.world && n.own().battery != Battery::Off && !n.colours().is_empty());
            seen.push(n.own().style.id());
        }
        seen.sort();
        seen.dedup();
        assert!(seen.len() > 6);
    }

    #[test]
    fn the_last_colour_cant_be_taken_away() {
        let mut l = Look::default();
        l.set_colours(vec![0x2FDFE4]);
        let mut e = shown(4);
        let mut c = Nothing::default();
        e.out = 1.;
        e.draw(&mut c, (2880., 1800.), 2., 2.88, &l, &Facts::default(), 0., 0.05);
        let first = palette(l.world).iter().position(|c| c.1 == 0x2FDFE4).unwrap();
        // The dots are the last things before the tabs.
        let i = e.hands.moving - palette(l.world).len() + first;
        let Some(Do::Look(n)) = tap(&mut e, &l, i) else { panic!() };
        assert_eq!(vec![0x2FDFE4], n.colours());
    }

    #[test]
    fn a_look_can_be_kept_and_forgotten() {
        let l = Look::default();
        let mut e = shown(8);
        draw(&mut e, &l, (2880., 1800.));
        let Some(Do::Look(l)) = tap(&mut e, &l, 0) else { panic!() };
        assert_eq!(1, l.looks.len());
        let c = draw(&mut e, &l, (2880., 1800.));
        let i = c.put.iter().filter(|p| !p.0.contains("itself")).position(|p| p.0.starts_with("Forget")).unwrap();
        let Some(Do::Look(l)) = tap(&mut e, &l, i) else { panic!() };
        assert!(l.looks.is_empty());
    }

    #[test]
    fn it_works_from_a_keyboard_on_a_small_screen() {
        let l = Look { world: World::Forest, ..Look::default() };
        let size = (1280., 800.);
        let mut e = shown(0);
        draw(&mut e, &l, size);
        for _ in 0..e.hands.hits.len() {
            e.hands.next(1, 1.);
            draw(&mut e, &l, size);
            let i = e.hands.focus.unwrap();
            let b = e.hands.hits[i].0;
            let (from, to) = if i < e.hands.moving { e.hands.seen } else { (0., 400.) };
            assert!(b[1] >= from - 0.5 && b[1] + b[3] <= to + 0.5, "{i} is out of sight: {b:?} {from} {to}");
        }
    }
}
