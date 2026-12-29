//! Everything that can be changed. It's all kept in one small text file on this computer, and nowhere else.

use crate::dates::Dated;
use crate::face::{Battery, Style};
use crate::geom::{rgb, Rgb};
use crate::swim::{Habitat, Kind, World};
use std::collections::BTreeMap;

pub const CLOCK: [(&str, u32); 8] = [
    ("Cyan", 0x2FDFE4),
    ("Blue", 0x3F86FF),
    ("Violet", 0x9A63FF),
    ("Pink", 0xFF5FB0),
    ("Red", 0xFF4A36),
    ("Amber", 0xFFAB3D),
    ("Green", 0x35DD84),
    ("White", 0xDFE8F0),
];
pub const NIGHT: [(&str, u32); 6] =
    [("Red", 0xFF3A26), ("Amber", 0xFF9A2E), ("Violet", 0x9A63FF), ("Blue", 0x3F86FF), ("Green", 0x35DD84), ("White", 0xDFE8F0)];

/// The colour of a message, unless it's been changed.
pub const SOFT_WHITE: u32 = 0xDCE3E7;

/// The scene's own colours come first, then everything else.
pub fn palette(w: World) -> Vec<(String, u32)> {
    let own = w.scene().colours;
    let first = own.iter().zip(["First", "Second", "Third"]).map(|(c, n)| (format!("{n} of the scene's own"), *c));
    first.chain(CLOCK.iter().filter(|c| !own.contains(&c.1)).map(|c| (c.0.to_string(), c.1))).collect()
}

macro_rules! choice {
    ($name:ident { $($item:ident = $text:literal),+ $(,)? }) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum $name { $($item),+ }
        impl $name {
            pub fn text(self) -> &'static str { match self { $($name::$item => $text),+ } }
            pub fn of(t: &str) -> Option<$name> { match t { $($text => Some($name::$item),)+ _ => None } }
        }
    };
}
choice!(Pulse { Always = "always", Arrive = "arrive", Off = "off" });
// How it knows that the room is dim.
choice!(Dim { Sensor = "sensor", Hours = "hours", Always = "always", Never = "never" });
choice!(NightShow { Same = "same", Names = "names", Nothing = "nothing" });
// When the screen is stopped from switching itself off.
choice!(Awake { Always = "always", Plugged = "plugged", Never = "never" });

// When the battery is shown.
choice!(When { Always = "always", Charging = "charging", Low = "low", Touch = "touch" });
// How far everything that's always lit wanders, to protect the screen.
choice!(Drift { Just = "just", Little = "little", Far = "far", All = "all" });
// Whether the small movements carry on when nobody's written.
choice!(Rest { Rest = "rest", Charging = "charging", Always = "always" });
// What the date starts from: the time, or a corner.
choice!(DateAt { Under = "under", Above = "above", TopLeft = "tl", TopRight = "tr", LowLeft = "bl", LowRight = "br" });
// Which letters it's in: whatever suits it, or one of these.
choice!(DateFace { Own = "own", Thin = "thin", Regular = "regular", Bold = "bold", Old = "old" });
// How one minute becomes the next.
choice!(Turn { Roll = "roll", Fade = "fade", Sink = "sink", Dust = "dust" });

/// What colour a name or a message is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ink {
    /// Whatever colour their creature is.
    Theirs,
    Clock,
    Soft,
    Own(u32),
}
impl Ink {
    fn text(self) -> String {
        match self {
            Ink::Theirs => "theirs".into(),
            Ink::Clock => "clock".into(),
            Ink::Soft => "soft".into(),
            Ink::Own(c) => format!("{c:06x}"),
        }
    }
    fn of(t: &str) -> Option<Ink> {
        match t {
            "theirs" => Some(Ink::Theirs),
            "clock" => Some(Ink::Clock),
            "soft" => Some(Ink::Soft),
            _ => hue(t).map(Ink::Own),
        }
    }
}

fn hue(t: &str) -> Option<u32> {
    u32::from_str_radix(t.trim(), 16).ok().filter(|c| *c <= 0xFFFFFF)
}

/// One person, or one app, and whatever's been chosen for them.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Person {
    pub name: String,
    pub hidden: bool,
    /// Which creature they are in each kind of place, in the same order as the places.
    pub(crate) kinds: [Option<Kind>; 6],
    /// Their own colour, or their creature's.
    pub ink: Option<u32>,
    /// -1 for far away, 0 for as usual, and 1 for close.
    pub near: i32,
    /// -1 for slower than everybody else, and 1 for faster.
    pub pace: i32,
    /// The side they come from: -1 for the left, 1 for the right, and 0 for either.
    pub from: i32,
}
impl Person {
    pub fn get(&self, h: Habitat) -> Option<Kind> {
        self.kinds[h as usize]
    }
    pub fn set(&mut self, k: Kind) {
        self.kinds[k.about().habitat as usize] = Some(k);
    }
}

/// What each scene keeps to itself. What you choose in one leaves the others alone.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Own {
    pub style: Style,
    pub battery: Battery,
    /// How far the time has been moved from where it would be.
    pub x: i32,
    pub y: i32,
    pub weight: i32,
    pub size: i32,
    pub date: DateOwn,
}
impl Default for Own {
    fn default() -> Own {
        Own { style: Style::Glass, battery: Battery::Off, x: 0, y: 0, weight: 200, size: 100, date: DateOwn::default() }
    }
}
/// How the date looks, and where it is. [x] and [y] are how far it's been dragged from where it would be.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct DateOwn {
    pub style: Dated,
    pub at: DateAt,
    pub face: DateFace,
    pub size: i32,
    pub x: i32,
    pub y: i32,
    pub ink: Ink,
}
impl Default for DateOwn {
    fn default() -> DateOwn {
        DateOwn { style: Dated::Full, at: DateAt::Under, face: DateFace::Own, size: 100, x: 0, y: 0, ink: Ink::Clock }
    }
}
impl DateOwn {
    pub const SIZES: (i32, i32) = (60, 300);
    pub const REACH: (i32, i32) = (1023, 625);
    fn text(&self) -> String {
        format!("{},{},{},{},{},{},{}", self.style.id(), self.at.text(), self.face.text(), self.size, self.x, self.y, self.ink.text())
    }
    fn of(t: &str) -> Option<DateOwn> {
        let p: Vec<&str> = t.split(',').collect();
        let [style, at, face, size, x, y, ink] = p[..] else { return None };
        let n = |t: &str, or: i32, lo: i32, hi: i32| t.parse::<i32>().map_or(or, |n| n.clamp(lo, hi));
        let (r, z) = (DateOwn::REACH, DateOwn::SIZES);
        Some(DateOwn {
            style: Dated::of(style),
            at: DateAt::of(at)?,
            face: DateFace::of(face)?,
            size: n(size, 100, z.0, z.1),
            x: n(x, 0, -r.0, r.0),
            y: n(y, 0, -r.1, r.1),
            ink: Ink::of(ink)?,
        })
    }
}
pub const SIZES: (i32, i32) = (50, 170);
/// As far as the phone's can go, on a stage of this size.
pub const REACH: (i32, i32) = (341, 266);

/// A whole set-up, kept under a name. [from] is the hour that it puts itself on, or -1 if it never does.
#[derive(Clone, PartialEq, Debug)]
pub struct Saved {
    pub name: String,
    pub from: i32,
    all: String,
}
impl Saved {
    pub fn of(name: &str, from: i32, l: &Look) -> Saved {
        let mut l = l.clone();
        // Only places that mean the same on the phone, so that a look can go there and back unchanged.
        l.own.values_mut().for_each(|o| {
            (o.x, o.y) = crate::kit::settled(o.x, o.y);
            (o.date.x, o.date.y) = crate::kit::settled_date(o.date.x, o.date.y);
        });
        let worn = |k: &str| WORN.contains(&k.split(':').next().unwrap_or(k));
        let all: Vec<String> = l.lines().into_iter().filter(|l| worn(&l.0)).map(|(k, v)| format!("{k}={v}")).collect();
        Saved { name: plain(name), from, all: all.join(";") }
    }
    /// What it is with nothing else set.
    pub fn look(&self) -> Look {
        let mut l = Look::default();
        self.put_on(&mut l);
        l
    }
    fn put_on(&self, l: &mut Look) {
        let worn = |k: &str| WORN.contains(&k.split(':').next().unwrap_or(k));
        for line in self.all.split(';') {
            if let Some((k, v)) = line.split_once('=').filter(|(k, _)| worn(k)) {
                l.put(k, v);
            }
        }
        l.brightest = l.brightest.max(l.darkest);
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Look {
    pub world: World,
    pub pulse: Pulse,
    /// Each scene keeps colours of its own.
    pub(crate) colours: BTreeMap<String, Vec<u32>>,
    pub(crate) own: BTreeMap<String, Own>,
    pub when: When,
    pub turn: Turn,
    pub seconds: bool,
    pub name_ink: Ink,
    pub text_ink: Ink,
    pub text_size: i32,
    pub busy: i32,
    pub darkest: i32,
    pub brightest: i32,
    pub breath: i32,
    pub date: bool,
    pub drift: Drift,
    pub rest: Rest,
    /// How full counts as full, for a laptop that's told to stop before it gets there.
    pub full: i32,
    /// In the forest: how strong the moon is, whether it's tonight's real one, and whether the light from their eyes is
    /// their own colour.
    pub moon: i32,
    pub real_moon: bool,
    pub own_light: bool,
    /// Whether the towns seen from space follow the time of day.
    pub daylight: bool,
    pub bend: bool,
    /// Whether the gas round the black hole keeps turning when nobody's written.
    pub swirl: bool,
    pub meteors: bool,
    pub surge: bool,
    pub wake: bool,
    pub moving: bool,
    pub speed: i32,
    /// Creatures' light matches the clock, rather than being their own.
    pub matching: bool,
    /// How many times a second creatures are drawn while they drift. Anything you touch gets everything the screen has.
    pub frames: i32,
    pub names_only: bool,
    pub dim: Dim,
    pub night_lux: i32,
    pub from: i32,
    pub until: i32,
    pub night_colour: u32,
    pub night_level: i32,
    pub night_show: NightShow,
    pub screen: i32,
    pub awake: Awake,
    /// Draws less often, and stops the screen from being kept on, when it isn't plugged in.
    pub ease: bool,
    /// Opens by itself after this many minutes without being used. 0 is never.
    pub idle: i32,
    /// How the last stretch went, for the settings page.
    pub session: String,
    pub who: BTreeMap<String, Person>,
    pub looks: Vec<Saved>,
    pub wearing: String,
    /// Whether the phone shows its next alarm. Nothing here does, but it goes back with everything else.
    pub alarm: Option<bool>,
    /// When anything that belongs to the set-up was last changed here, in milliseconds since 1970.
    pub changed: i64,
    /// Where backups go besides the ones that Vigil keeps for itself, or nothing.
    pub folder: String,
}

impl Default for Look {
    #[rustfmt::skip]
    fn default() -> Look {
        Look {
            world: World::Ocean, pulse: Pulse::Arrive, colours: BTreeMap::new(), own: BTreeMap::new(), when: When::Always, turn: Turn::Roll, seconds: false,
            name_ink: Ink::Theirs, text_ink: Ink::Soft, text_size: 100, busy: 8, darkest: 55, brightest: 100, breath: 8, date: false, drift: Drift::Little, rest: Rest::Rest, full: 100,
            moon: 50, real_moon: false, own_light: true, daylight: true, bend: true, swirl: true, meteors: true, surge: true, wake: true, moving: true, speed: 100, matching: false, frames: 120, names_only: false,
            dim: Dim::Sensor, night_lux: 8, from: 22, until: 7, night_colour: NIGHT[0].1, night_level: 40, night_show: NightShow::Same,
            screen: 80, awake: Awake::Plugged, ease: true, idle: 0, session: String::new(), who: BTreeMap::new(), looks: vec![], wearing: String::new(), alarm: None, changed: 0, folder: String::new(),
        }
    }
}

/// Names come from other apps, so anything that would break up a line is taken out of them.
pub fn plain(s: &str) -> String {
    s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect()
}

/// Everything that a look remembers. What's private, or about this laptop, is left alone.
const WORN: [&str; 29] = [
    "alarm",
    "drift",
    "scene",
    "own",
    "colours",
    "when",
    "turn",
    "seconds",
    "nameInk",
    "textInk",
    "textSize",
    "busy",
    "realMoon",
    "bend",
    "swirl",
    "meteors",
    "surge",
    "wake",
    "daylight",
    "pulse",
    "moon",
    "ownLight",
    "darkest",
    "brightest",
    "breath",
    "date",
    "moving",
    "speed",
    "matching",
];
const NAMES: [&str; 8] = ["Dusk", "Midnight", "Dawn", "Tide", "Ember", "Hollow", "Drift", "Hush"];

impl Look {
    pub fn colours(&self) -> Vec<u32> {
        self.colours.get(self.world.scene().id).cloned().unwrap_or_else(|| self.world.scene().colours.to_vec())
    }
    pub fn hues(&self) -> Vec<Rgb> {
        self.colours().into_iter().map(rgb).collect()
    }
    pub fn set_colours(&mut self, c: Vec<u32>) {
        if !c.is_empty() {
            self.colours.insert(self.world.scene().id.into(), c);
        }
    }
    /// What this scene keeps to itself.
    pub fn own(&self) -> Own {
        self.own.get(self.world.scene().id).copied().unwrap_or_default()
    }
    pub fn set_own(&mut self, change: impl FnOnce(&mut Own)) {
        let mut o = self.own();
        change(&mut o);
        o.size = o.size.clamp(SIZES.0, SIZES.1);
        o.x = o.x.clamp(-REACH.0, REACH.0);
        o.y = o.y.clamp(-REACH.1, REACH.1);
        let (d, r, z) = (&mut o.date, DateOwn::REACH, DateOwn::SIZES);
        (d.size, d.x, d.y) = (d.size.clamp(z.0, z.1), d.x.clamp(-r.0, r.0), d.y.clamp(-r.1, r.1));
        self.own.insert(self.world.scene().id.into(), o);
    }

    pub fn load(text: &str) -> Look {
        let mut l = Look::default();
        l.take(text);
        l
    }
    fn take(&mut self, text: &str) {
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            self.put(k.trim(), if matches!(k.trim(), "who" | "look" | "folder") { v } else { v.trim() });
        }
        self.brightest = self.brightest.max(self.darkest);
    }

    fn put(&mut self, k: &str, v: &str) {
        let num = |now: i32, lo: i32, hi: i32| v.parse::<i32>().map_or(now, |n| n.clamp(lo, hi));
        let flag = |now: bool| match v {
            "yes" => true,
            "no" => false,
            _ => now,
        };
        match k {
            "scene" => self.world = World::of(v).unwrap_or(self.world),
            "pulse" => self.pulse = Pulse::of(v).unwrap_or(self.pulse),
            "when" => self.when = When::of(v).unwrap_or(self.when),
            "turn" => self.turn = Turn::of(v).unwrap_or(self.turn),
            "seconds" => self.seconds = flag(self.seconds),
            "nameInk" => self.name_ink = Ink::of(v).unwrap_or(self.name_ink),
            "textInk" => self.text_ink = Ink::of(v).unwrap_or(self.text_ink),
            "textSize" => self.text_size = num(self.text_size, 80, 140),
            "busy" => self.busy = num(self.busy, 1, 8),
            "darkest" => self.darkest = num(self.darkest, 10, 80),
            "brightest" => self.brightest = num(self.brightest, 10, 100),
            "breath" => self.breath = num(self.breath, 4, 30),
            // The first version kept these for every scene at once.
            "weight" | "size" => {
                for w in World::ALL {
                    let mut o = self.own.get(w.scene().id).copied().unwrap_or_default();
                    match k {
                        "weight" if matches!(v, "200" | "300" | "400" | "500") => o.weight = v.parse().unwrap_or(200),
                        "size" => o.size = num(o.size, SIZES.0, SIZES.1),
                        _ => return,
                    }
                    self.own.insert(w.scene().id.into(), o);
                }
            }
            "date" => self.date = flag(self.date),
            "drift" => self.drift = Drift::of(v).unwrap_or(self.drift),
            "full" => self.full = num(self.full, 50, 100),
            "rest" => self.rest = Rest::of(v).unwrap_or(self.rest),
            "moon" => self.moon = num(self.moon, 15, 100),
            "realMoon" => self.real_moon = flag(self.real_moon),
            "ownLight" => self.own_light = flag(self.own_light),
            "daylight" => self.daylight = flag(self.daylight),
            "bend" => self.bend = flag(self.bend),
            "swirl" => self.swirl = flag(self.swirl),
            "meteors" => self.meteors = flag(self.meteors),
            "surge" => self.surge = flag(self.surge),
            "wake" => self.wake = flag(self.wake),
            "moving" => self.moving = flag(self.moving),
            "speed" => self.speed = num(self.speed, 40, 250),
            "matching" => self.matching = flag(self.matching),
            "frames" => self.frames = if matches!(v, "30" | "60" | "120") { v.parse().unwrap_or(120) } else { self.frames },
            "namesOnly" => self.names_only = flag(self.names_only),
            "dim" => self.dim = Dim::of(v).unwrap_or(self.dim),
            "nightLux" => self.night_lux = num(self.night_lux, 1, 60),
            "from" => self.from = num(self.from, 0, 23),
            "until" => self.until = num(self.until, 0, 23),
            "nightColour" => self.night_colour = hue(v).unwrap_or(self.night_colour),
            "nightLevel" => self.night_level = num(self.night_level, 5, 100),
            "nightShow" => self.night_show = NightShow::of(v).unwrap_or(self.night_show),
            "screen" => self.screen = num(self.screen, 20, 100),
            "awake" => self.awake = Awake::of(v).unwrap_or(self.awake),
            "ease" => self.ease = flag(self.ease),
            "idle" => self.idle = num(self.idle, 0, 60),
            "session" => self.session = plain(v),
            "wearing" => self.wearing = plain(v),
            "alarm" => self.alarm = Some(v == "yes"),
            "changed" => self.changed = v.parse().unwrap_or(0),
            "folder" => self.folder = plain(v),
            _ if k.starts_with("colours:") => {
                let all: Vec<u32> = v.split(',').filter_map(hue).collect();
                if World::of(&k[8..]).is_some() && !all.is_empty() {
                    self.colours.insert(k[8..].into(), all);
                }
            }
            _ if k.starts_with("date:") => {
                let (Some(w), Some(d)) = (World::of(&k[5..]), DateOwn::of(v)) else { return };
                self.own.entry(w.scene().id.into()).or_default().date = d;
            }
            _ if k.starts_with("own:") => {
                let p: Vec<&str> = v.split(',').collect();
                let (Some(w), [style, battery, x, y, weight, size]) = (World::of(&k[4..]), &p[..]) else { return };
                let n = |t: &str, or: i32, lo: i32, hi: i32| t.parse::<i32>().map_or(or, |n| n.clamp(lo, hi));
                let weight = if matches!(*weight, "200" | "300" | "400" | "500") { weight.parse().unwrap_or(200) } else { 200 };
                let own = Own {
                    style: Style::of(style),
                    battery: Battery::of(battery),
                    x: n(x, 0, -REACH.0, REACH.0),
                    y: n(y, 0, -REACH.1, REACH.1),
                    weight,
                    size: n(size, 100, SIZES.0, SIZES.1),
                    date: self.own.get(w.scene().id).map_or(DateOwn::default(), |o| o.date),
                };
                self.own.insert(w.scene().id.into(), own);
            }
            "who" => {
                // key, name, shown or hidden, colour, near, pace, from, and then their creatures. The first version had only
                // the first three and the creatures.
                let p: Vec<&str> = v.split('\t').collect();
                let [key, name, hidden, rest @ ..] = &p[..] else { return };
                let mut one = Person { name: (*name).into(), hidden: *hidden == "hidden", ..Person::default() };
                let kinds = if let [ink, near, pace, from, kinds @ ..] = rest {
                    let sign = |t: &str| t.parse::<i32>().unwrap_or(0).signum();
                    (one.ink, one.near, one.pace, one.from) = (hue(ink), sign(near), sign(pace), sign(from));
                    kinds
                } else {
                    rest
                };
                kinds.iter().filter_map(|t| Kind::of(t)).for_each(|k| one.set(k));
                self.who.insert((*key).into(), one);
            }
            "look" => {
                if let [name, from, all] = v.splitn(3, '\t').collect::<Vec<_>>()[..] {
                    let from = from.parse().ok().filter(|h| (0..24).contains(h)).unwrap_or(-1);
                    self.looks.retain(|l| l.name != name);
                    self.looks.push(Saved { name: name.into(), from, all: all.into() });
                }
            }
            _ => {}
        }
    }

    pub fn save(&self) -> String {
        self.lines().into_iter().map(|(k, v)| format!("{k}={v}\n")).collect()
    }
    fn lines(&self) -> Vec<(String, String)> {
        let yes = |b: bool| if b { "yes" } else { "no" }.to_string();
        let mut out: Vec<(String, String)> = [
            ("scene", self.world.scene().id.to_string()),
            ("pulse", self.pulse.text().into()),
            ("when", self.when.text().into()),
            ("turn", self.turn.text().into()),
            ("seconds", yes(self.seconds)),
            ("nameInk", self.name_ink.text()),
            ("textInk", self.text_ink.text()),
            ("textSize", self.text_size.to_string()),
            ("busy", self.busy.to_string()),
            ("darkest", self.darkest.to_string()),
            ("brightest", self.brightest.to_string()),
            ("breath", self.breath.to_string()),
            ("date", yes(self.date)),
            ("drift", self.drift.text().into()),
            ("rest", self.rest.text().into()),
            ("full", self.full.to_string()),
            ("moon", self.moon.to_string()),
            ("realMoon", yes(self.real_moon)),
            ("ownLight", yes(self.own_light)),
            ("daylight", yes(self.daylight)),
            ("bend", yes(self.bend)),
            ("swirl", yes(self.swirl)),
            ("meteors", yes(self.meteors)),
            ("surge", yes(self.surge)),
            ("wake", yes(self.wake)),
            ("moving", yes(self.moving)),
            ("speed", self.speed.to_string()),
            ("matching", yes(self.matching)),
            ("frames", self.frames.to_string()),
            ("namesOnly", yes(self.names_only)),
            ("dim", self.dim.text().into()),
            ("nightLux", self.night_lux.to_string()),
            ("from", self.from.to_string()),
            ("until", self.until.to_string()),
            ("nightColour", format!("{:06x}", self.night_colour)),
            ("nightLevel", self.night_level.to_string()),
            ("nightShow", self.night_show.text().into()),
            ("screen", self.screen.to_string()),
            ("awake", self.awake.text().into()),
            ("ease", yes(self.ease)),
            ("idle", self.idle.to_string()),
            ("session", self.session.clone()),
            ("wearing", self.wearing.clone()),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect();
        for (k, v) in [
            ("alarm", self.alarm.map(yes)),
            ("changed", (self.changed > 0).then(|| self.changed.to_string())),
            ("folder", Some(self.folder.clone()).filter(|f| !f.is_empty())),
        ] {
            out.extend(v.map(|v| (k.to_string(), v)));
        }
        for (w, c) in &self.colours {
            out.push((format!("colours:{w}"), c.iter().map(|c| format!("{c:06x}")).collect::<Vec<_>>().join(",")));
        }
        for (w, o) in &self.own {
            out.push((format!("own:{w}"), format!("{},{},{},{},{},{}", o.style.id(), o.battery.id(), o.x, o.y, o.weight, o.size)));
            if o.date != DateOwn::default() {
                out.push((format!("date:{w}"), o.date.text()));
            }
        }
        for l in &self.looks {
            out.push(("look".into(), format!("{}\t{}\t{}", l.name, l.from, l.all)));
        }
        for (key, p) in &self.who {
            let kinds: Vec<&str> = p.kinds.iter().map(|k| k.map_or("", |k| k.about().id)).collect();
            let ink = p.ink.map_or(String::new(), |c| format!("{c:06x}"));
            let hidden = if p.hidden { "hidden" } else { "shown" };
            out.push(("who".into(), format!("{key}\t{}\t{hidden}\t{ink}\t{}\t{}\t{}\t{}", p.name, p.near, p.pace, p.from, kinds.join("\t"))));
        }
        out
    }

    // Looks

    /// Keeps the whole set-up under this name, or under one of its own.
    pub fn keep(&mut self, name: Option<&str>) {
        let name = name.map(str::to_string).unwrap_or_else(|| {
            let taken = |n: &String| self.looks.iter().any(|l| l.name == *n);
            let mut all = (1..).flat_map(|i| NAMES.map(|n| if i == 1 { n.to_string() } else { format!("{n} {i}") }));
            all.find(|n| !taken(n)).unwrap_or_default()
        });
        let new = Saved::of(&name, -1, self);
        match self.looks.iter_mut().find(|l| l.name == name) {
            Some(l) => l.all = new.all,
            None => self.looks.push(new),
        }
        self.wearing = name;
    }
    pub fn wear(&mut self, name: &str) {
        let Some(l) = self.looks.iter().find(|l| l.name == name).cloned() else { return };
        // Everything that a look remembers starts again from nothing, and the rest is carried over.
        let mut new = Look::default();
        let worn = |k: &str| WORN.contains(&k.split(':').next().unwrap_or(k));
        let rest: String = self.lines().into_iter().filter(|l| !worn(&l.0)).map(|(k, v)| format!("{k}={v}\n")).collect();
        new.take(&rest);
        l.put_on(&mut new);
        new.wearing = l.name;
        *self = new;
    }
    pub fn forget(&mut self, name: &str) {
        self.looks.retain(|l| l.name != name);
        if self.wearing == name {
            self.wearing.clear();
        }
    }
    /// The look that puts itself on at this hour, unless it's already on.
    pub fn on_the_hour(&self, hour: i32) -> Option<String> {
        self.looks.iter().find(|l| l.from == hour && l.name != self.wearing).map(|l| l.name.clone())
    }
    /// On to the next look, or the next scene if there aren't any.
    pub fn swipe(&mut self, way: i32) {
        if self.looks.len() > 1 {
            let at = self.looks.iter().position(|l| l.name == self.wearing).map_or(if way > 0 { -1 } else { 0 }, |i| i as i32);
            let name = self.looks[(at + way).rem_euclid(self.looks.len() as i32) as usize].name.clone();
            self.wear(&name);
        } else {
            let at = World::ALL.iter().position(|w| *w == self.world).unwrap_or(0) as i32;
            self.world = World::ALL[(at + way).rem_euclid(World::ALL.len() as i32) as usize];
        }
    }

    /// Backups go here as well from now on.
    pub fn use_folder(&mut self, f: &std::path::Path) {
        self.folder = plain(&f.to_string_lossy());
    }
    /// Whether the two are the same set-up, whatever else has happened since.
    pub fn same(&self, other: &Look) -> bool {
        let mut a = self.clone();
        (a.session, a.wearing, a.changed, a.folder) = (other.session.clone(), other.wearing.clone(), other.changed, other.folder.clone());
        a == *other
    }

    // People

    /// The same person is always the same creature. Somebody new gets whichever is used least. None is for anyone who's
    /// been hidden.
    pub fn creature(&mut self, key: &str, name: &str) -> Option<Kind> {
        let h = self.world.scene().habitat;
        let key = plain(key);
        // Somebody that another device knew already, writing to this one for the first time.
        if !self.who.contains_key(&key) {
            if let Some(p) = self.who.remove(&crate::kit::waiting(&plain(name))) {
                self.who.insert(key.clone(), p);
            }
        }
        if let Some(p) = self.who.get(&key) {
            if p.hidden {
                return None;
            }
            if let Some(k) = p.get(h) {
                return Some(k);
            }
        }
        let used = |k: Kind| self.who.values().filter(|p| p.get(h) == Some(k)).count();
        let k = self.world.kinds().into_iter().min_by_key(|k| used(*k))?;
        let p = self.who.entry(key).or_default();
        p.name = plain(name);
        p.set(k);
        Some(k)
    }
    pub fn person(&self, key: &str) -> Option<&Person> {
        self.who.get(&plain(key))
    }

    /// Whether [hour] is one of those that it counts as night.
    pub fn late(&self, hour: i32) -> bool {
        if self.from <= self.until {
            (self.from..self.until).contains(&hour)
        } else {
            hour >= self.from || hour < self.until
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_saved_comes_back() {
        let mut l =
            Look { world: World::Hole, pulse: Pulse::Off, darkest: 20, dim: Dim::Hours, frames: 60, idle: 10, names_only: true, ..Look::default() };
        l.set_colours(vec![0xFF0000, 0x00FF00]);
        l.creature("whatsapp|Alex", "Alex = \t\n Smith").unwrap();
        l.creature("bank", "Bank").unwrap();
        l.who.get_mut("bank").unwrap().hidden = true;
        let alex = l.who.get_mut("whatsapp|Alex").unwrap();
        (alex.ink, alex.near, alex.pace, alex.from) = (Some(0xFF5FB0), 1, -1, 1);
        l.set_own(|o| *o = Own { style: Style::Serif, battery: Battery::Tide, x: -20, y: 9, weight: 400, size: 120, ..Own::default() });
        l.name_ink = Ink::Own(0x35DD84);
        l.keep(None);
        l.looks[0].from = 22;
        l.session = "2 h on battery".into();
        assert_eq!(l, Look::load(&l.save()));
        assert_eq!(vec![0xFF0000, 0x00FF00], l.colours());
    }

    #[test]
    fn a_broken_file_does_no_harm() {
        assert_eq!(Look::default(), Look::load(""));
        let l = Look::load("scene=mars\nspeed=fast\nweight=9\nframes=1000\nwho=x\n=\nsize=9999\ncolours:ocean=zz,\nnightColour=ffffffffff\nown:ocean=x\nown:koi=glas,,,,,\nlook=\nlook=a\tb\n\0\0\0");
        assert_eq!(170, l.own().size);
        assert_eq!(Look { own: BTreeMap::new(), ..l }, Look::default());
        assert_eq!(80, Look::load("darkest=80\nbrightest=30").brightest);
    }

    #[test]
    fn everybody_keeps_their_creature() {
        let mut l = Look::default();
        let first: Vec<_> = (0..6).map(|n| l.creature(&format!("p{n}"), "x").unwrap()).collect();
        let mut kinds = first.clone();
        kinds.sort();
        kinds.dedup();
        assert_eq!(6, kinds.len(), "the first six are all different");
        for (n, k) in first.iter().enumerate() {
            assert_eq!(Some(*k), l.creature(&format!("p{n}"), "x"));
        }
        l.world = World::Forest;
        assert!(l.creature("p0", "x").unwrap().wood());
        l.who.get_mut("p0").unwrap().hidden = true;
        assert_eq!(None, l.creature("p0", "x"));
        l.world = World::Ocean;
        l.who.get_mut("p1").unwrap().set(Kind::Whale);
        assert_eq!(Some(Kind::Whale), l.creature("p1", "x"));
    }

    #[test]
    fn night_can_go_past_midnight() {
        let l = Look { from: 22, until: 7, ..Look::default() };
        assert!(l.late(22) && l.late(3) && !l.late(7) && !l.late(12));
        let l = Look { from: 1, until: 5, ..Look::default() };
        assert!(l.late(1) && !l.late(5) && !l.late(0));
    }

    #[test]
    fn what_the_first_version_saved_still_works() {
        let l = Look::load("scene=forest\nweight=300\nsize=90\nwho=a|Alex\tAlex\tshown\tangler\tcomet\tfox\nwho=b\tBank\thidden\t\t\t\n");
        assert_eq!((300, 90), (l.own().weight, l.own().size));
        let a = l.person("a|Alex").unwrap();
        assert_eq!((Some(Kind::Angler), Some(Kind::Comet), Some(Kind::Fox)), (a.get(Habitat::Sea), a.get(Habitat::Space), a.get(Habitat::Wood)));
        assert!(l.person("b").unwrap().hidden);
    }

    #[test]
    fn a_look_changes_how_it_looks_and_nothing_else() {
        let mut l = Look { world: World::Koi, night_level: 70, ..Look::default() };
        l.creature("p", "Pat");
        l.set_own(|o| o.style = Style::Orbits);
        l.set_colours(vec![0x123456]);
        l.keep(None);
        assert_eq!("Dusk", l.wearing);
        l.world = World::Gale;
        l.set_own(|o| o.style = Style::Dots);
        l.date = true;
        l.keep(None);
        l.names_only = true;
        l.wear("Dusk");
        assert_eq!((World::Koi, Style::Orbits, false), (l.world, l.own().style, l.date));
        assert_eq!(vec![0x123456], l.colours());
        assert!(l.names_only && l.night_level == 70 && l.who.len() == 1 && l.looks.len() == 2);
        l.swipe(1);
        assert_eq!(("Midnight", World::Gale, Style::Dots), (l.wearing.as_str(), l.world, l.own().style));
        l.looks[0].from = 9;
        assert_eq!((Some("Dusk".to_string()), None), (l.on_the_hour(9), l.on_the_hour(10)));
        l.wear("Dusk");
        assert_eq!(None, l.on_the_hour(9), "it's already on");
        l.forget("Dusk");
        assert!(l.wearing.is_empty() && l.looks.len() == 1);
        l.swipe(1);
        assert_eq!(World::Marks, l.world, "with one look or none, it's the next scene");
    }

    #[test]
    fn each_scene_keeps_its_own_clock() {
        let mut l = Look::default();
        l.set_own(|o| (o.size, o.x, o.style) = (999, -999, Style::Words));
        assert_eq!((170, -REACH.0), (l.own().size, l.own().x));
        l.world = World::Deep;
        assert_eq!(Own::default(), l.own());
    }
}
