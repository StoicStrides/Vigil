//! Everything that can be changed. It's all kept in one small text file on this computer, and nowhere else.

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
            fn of(t: &str) -> Option<$name> { match t { $($text => Some($name::$item),)+ _ => None } }
        }
    };
}
choice!(Pulse { Always = "always", Arrive = "arrive", Off = "off" });
// How it knows that the room is dim.
choice!(Dim { Sensor = "sensor", Hours = "hours", Always = "always", Never = "never" });
choice!(NightShow { Same = "same", Names = "names", Nothing = "nothing" });
// When the screen is stopped from switching itself off.
choice!(Awake { Always = "always", Plugged = "plugged", Never = "never" });

/// One person, or one app, and which creature they are in each kind of place.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Person {
    pub name: String,
    pub hidden: bool,
    pub sea: Option<Kind>,
    pub space: Option<Kind>,
    pub wood: Option<Kind>,
}
impl Person {
    pub fn get(&self, h: Habitat) -> Option<Kind> {
        match h {
            Habitat::Sea => self.sea,
            Habitat::Space => self.space,
            Habitat::Wood => self.wood,
        }
    }
    fn set(&mut self, k: Kind) {
        match k.about().habitat {
            Habitat::Sea => self.sea = Some(k),
            Habitat::Space => self.space = Some(k),
            Habitat::Wood => self.wood = Some(k),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Look {
    pub world: World,
    pub pulse: Pulse,
    /// Each scene keeps colours of its own.
    pub(crate) colours: BTreeMap<String, Vec<u32>>,
    pub darkest: i32,
    pub brightest: i32,
    pub breath: i32,
    pub weight: i32,
    pub size: i32,
    pub date: bool,
    /// In the forest: how strong the moon is, and whether the light from their eyes is their own colour.
    pub moon: i32,
    pub own_light: bool,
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
}

impl Default for Look {
    #[rustfmt::skip]
    fn default() -> Look {
        Look {
            world: World::Ocean, pulse: Pulse::Arrive, colours: BTreeMap::new(), darkest: 55, brightest: 100, breath: 8, weight: 200, size: 100, date: false,
            moon: 50, own_light: true, moving: true, speed: 100, matching: false, frames: 120, names_only: false,
            dim: Dim::Sensor, night_lux: 8, from: 22, until: 7, night_colour: NIGHT[0].1, night_level: 40, night_show: NightShow::Same,
            screen: 80, awake: Awake::Plugged, ease: true, idle: 0, session: String::new(), who: BTreeMap::new(),
        }
    }
}

/// Names come from other apps, so anything that would break up a line is taken out of them.
fn plain(s: &str) -> String {
    s.chars().map(|c| if c.is_control() || c == '\t' { ' ' } else { c }).collect()
}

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

    pub fn load(text: &str) -> Look {
        let mut l = Look::default();
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            l.put(k.trim(), if k == "who" { v } else { v.trim() });
        }
        l.brightest = l.brightest.max(l.darkest);
        l
    }

    fn put(&mut self, k: &str, v: &str) {
        let num = |now: i32, lo: i32, hi: i32| v.parse::<i32>().map_or(now, |n| n.clamp(lo, hi));
        let flag = |now: bool| match v {
            "yes" => true,
            "no" => false,
            _ => now,
        };
        let hue = |t: &str| u32::from_str_radix(t.trim(), 16).ok().filter(|c| *c <= 0xFFFFFF);
        match k {
            "scene" => self.world = World::of(v).unwrap_or(self.world),
            "pulse" => self.pulse = Pulse::of(v).unwrap_or(self.pulse),
            "darkest" => self.darkest = num(self.darkest, 10, 80),
            "brightest" => self.brightest = num(self.brightest, 10, 100),
            "breath" => self.breath = num(self.breath, 4, 30),
            "weight" => self.weight = if matches!(v, "200" | "300" | "400" | "500") { v.parse().unwrap_or(200) } else { self.weight },
            "size" => self.size = num(self.size, 60, 115),
            "date" => self.date = flag(self.date),
            "moon" => self.moon = num(self.moon, 15, 100),
            "ownLight" => self.own_light = flag(self.own_light),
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
            _ if k.starts_with("colours:") => {
                let all: Vec<u32> = v.split(',').filter_map(hue).collect();
                if World::of(&k[8..]).is_some() && !all.is_empty() {
                    self.colours.insert(k[8..].into(), all);
                }
            }
            "who" => {
                let p: Vec<&str> = v.split('\t').collect();
                if let [key, name, hidden, sea, space, wood] = p[..] {
                    let mut one = Person { name: name.into(), hidden: hidden == "hidden", ..Person::default() };
                    [sea, space, wood].into_iter().filter_map(Kind::of).for_each(|k| one.set(k));
                    self.who.insert(key.into(), one);
                }
            }
            _ => {}
        }
    }

    pub fn save(&self) -> String {
        let yes = |b: bool| if b { "yes" } else { "no" }.to_string();
        let mut out = vec![
            ("scene".to_string(), self.world.scene().id.to_string()),
            ("pulse".into(), self.pulse.text().into()),
            ("darkest".into(), self.darkest.to_string()),
            ("brightest".into(), self.brightest.to_string()),
            ("breath".into(), self.breath.to_string()),
            ("weight".into(), self.weight.to_string()),
            ("size".into(), self.size.to_string()),
            ("date".into(), yes(self.date)),
            ("moon".into(), self.moon.to_string()),
            ("ownLight".into(), yes(self.own_light)),
            ("moving".into(), yes(self.moving)),
            ("speed".into(), self.speed.to_string()),
            ("matching".into(), yes(self.matching)),
            ("frames".into(), self.frames.to_string()),
            ("namesOnly".into(), yes(self.names_only)),
            ("dim".into(), self.dim.text().into()),
            ("nightLux".into(), self.night_lux.to_string()),
            ("from".into(), self.from.to_string()),
            ("until".into(), self.until.to_string()),
            ("nightColour".into(), format!("{:06x}", self.night_colour)),
            ("nightLevel".into(), self.night_level.to_string()),
            ("nightShow".into(), self.night_show.text().into()),
            ("screen".into(), self.screen.to_string()),
            ("awake".into(), self.awake.text().into()),
            ("ease".into(), yes(self.ease)),
            ("idle".into(), self.idle.to_string()),
            ("session".into(), self.session.clone()),
        ];
        for (w, c) in &self.colours {
            out.push((format!("colours:{w}"), c.iter().map(|c| format!("{c:06x}")).collect::<Vec<_>>().join(",")));
        }
        for (key, p) in &self.who {
            let id = |k: Option<Kind>| k.map_or("", |k| k.about().id);
            let hidden = if p.hidden { "hidden" } else { "shown" };
            out.push(("who".into(), format!("{key}\t{}\t{hidden}\t{}\t{}\t{}", p.name, id(p.sea), id(p.space), id(p.wood))));
        }
        out.into_iter().map(|(k, v)| format!("{k}={v}\n")).collect()
    }

    /// The same person is always the same creature. Somebody new gets whichever is used least. None is for anyone who's
    /// been hidden.
    pub fn creature(&mut self, key: &str, name: &str) -> Option<Kind> {
        let h = self.world.scene().habitat;
        let key = plain(key);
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

    /// Makes somebody a different creature, or hides them altogether.
    pub fn set_who(&mut self, key: &str, k: Option<Kind>) {
        if let Some(p) = self.who.get_mut(key) {
            p.hidden = k.is_none();
            if let Some(k) = k {
                p.set(k);
            }
        }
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
        let mut l = Look { world: World::Hole, pulse: Pulse::Off, darkest: 20, dim: Dim::Hours, frames: 60, idle: 10, names_only: true, ..Look::default() };
        l.set_colours(vec![0xFF0000, 0x00FF00]);
        l.creature("whatsapp|Alex", "Alex = \t\n Smith").unwrap();
        l.creature("bank", "Bank").unwrap();
        l.set_who("bank", None);
        l.session = "2 h on battery".into();
        assert_eq!(l, Look::load(&l.save()));
        assert_eq!(vec![0xFF0000, 0x00FF00], l.colours());
    }

    #[test]
    fn a_broken_file_does_no_harm() {
        assert_eq!(Look::default(), Look::load(""));
        let l = Look::load("scene=mars\nspeed=fast\nweight=9\nframes=1000\nwho=x\n=\nsize=9999\ncolours:ocean=zz,\nnightColour=ffffffffff\n\0\0\0");
        assert_eq!(Look { size: 115, ..Look::default() }, l);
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
        l.set_who("p0", None);
        assert_eq!(None, l.creature("p0", "x"));
        l.world = World::Ocean;
        l.set_who("p1", Some(Kind::Whale));
        assert_eq!(Some(Kind::Whale), l.creature("p1", "x"));
    }

    #[test]
    fn night_can_go_past_midnight() {
        let l = Look { from: 22, until: 7, ..Look::default() };
        assert!(l.late(22) && l.late(3) && !l.late(7) && !l.late(12));
        let l = Look { from: 1, until: 5, ..Look::default() };
        assert!(l.late(1) && !l.late(5) && !l.late(0));
    }
}
