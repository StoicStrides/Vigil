//! A whole set-up as one small file, for your other devices and for backups. It's plain text, and has everything that you've
//! chosen and who is which creature, but nothing that anybody has ever written. It's the same file as the phone's, and this
//! follows Kit.kt line by line.
//!
//! Whatever's read is checked against what each setting can be, because a file can come from anywhere.

use crate::dates::Dated;
use crate::face::{Battery, Style};
use crate::json::{Json, Map};
use crate::look::*;
use crate::swim::{Habitat, Kind, World};

pub const END: &str = ".vigil";
/// Far more than any set-up needs.
pub const MOST: usize = 1 << 20;
const VERSION: i32 = 1;

/// [own] is what's about the device itself, like how smooth it is. [device] is "phone" or "laptop", and [saved] is in
/// milliseconds.
#[derive(Clone, Debug, PartialEq)]
pub struct Pack {
    pub device: String,
    pub saved: i64,
    pub settings: Map,
    pub own: Map,
    pub looks: Vec<Map>,
    pub people: Vec<Map>,
}

#[rustfmt::skip]
const FLAGS: [&str; 17] = [
    "alarm", "seconds", "realMoon", "bend", "swirl", "meteors", "surge", "wake", "daylight", "date", "moving", "night", "haptics", "buzz", "namesOnly", "silentToo", "autoOpen",
];
#[rustfmt::skip]
const NUMBERS: [(&str, i32, i32); 18] = [
    ("textSize", 80, 140), ("busy", 1, 8), ("moon", 15, 100), ("darkest", 10, 80), ("brightest", 10, 100), ("breath", 4, 30), ("weight", 200, 500), ("clockSize", 50, 170),
    ("atX", -300, 300), ("atY", -150, 170), ("speed", 40, 250), ("nightLux", 1, 60), ("nightLevel", 5, 100), ("screen", 30, 200),
    ("full", 50, 100), ("dateSize", 60, 300), ("dateX", -900, 900), ("dateY", -400, 400),
];
const CHOICES: [(&str, &[&str]); 11] = [
    ("pulse", &["always", "arrive", "off"]),
    ("powerWhen", &["always", "charging", "low", "touch"]),
    ("turn", &["roll", "fade", "sink", "dust"]),
    ("eyeLight", &["own", "plain"]),
    ("tint", &["own", "clock"]),
    ("nightShow", &["same", "names", "nothing"]),
    ("drift", &["just", "little", "far", "all"]),
    ("idle", &["rest", "charging", "always"]),
    // Only a phone does anything with this one.
    ("chargeNotice", &["show", "hide", "clear"]),
    ("dateAt", &["under", "above", "tl", "tr", "bl", "br"]),
    ("dateFace", &["own", "thin", "regular", "bold", "old"]),
];
const INKS: [&str; 4] = ["nameInk", "textInk", "nightColour", "dateInk"];
/// Each scene has its own of these.
#[rustfmt::skip]
const EACH: [&str; 17] = [
    "style", "power", "atX", "atY", "weight", "clockSize", "dateStyle", "dateAt", "dateFace", "dateSize", "dateX", "dateY", "dateInk", "laptopX", "laptopY", "laptopDateX", "laptopDateY",
];
/// What's private, or about one device, so it stays behind when the rest goes to another. The second half is what only a
/// laptop has, which a phone takes no notice of.
#[rustfmt::skip]
const OWN: [&str; 23] = [
    "frames", "screen", "nightLux", "haptics", "buzz", "silentToo", "autoOpen", "namesOnly", "nightShow",
    "idle", "chargeNotice", "full", "laptopX", "laptopY", "laptopDateX", "laptopDateY", "laptopScreen", "laptopDim", "laptopFrom", "laptopUntil", "laptopAwake", "laptopEase", "laptopIdle",
];
/// What a look remembers, by the phone's names.
#[rustfmt::skip]
const WORN: [&str; 41] = [
    "scene", "style", "power", "powerWhen", "atX", "atY", "turn", "alarm", "seconds", "nameInk", "textInk", "textSize", "busy", "realMoon", "bend", "swirl", "meteors", "surge", "wake", "daylight",
    "pulse", "colours", "moon", "eyeLight", "darkest", "brightest", "breath", "weight", "clockSize", "date", "moving", "speed", "tint",
    "drift", "dateStyle", "dateAt", "dateFace", "dateSize", "dateX", "dateY", "dateInk",
];

fn base(k: &str) -> &str {
    k.split('@').next().unwrap_or(k)
}
fn scene(id: &str) -> bool {
    World::ALL.iter().any(|w| w.scene().id == id)
}
fn own(k: &str) -> bool {
    OWN.contains(&base(k))
}
fn solid(c: i32) -> i32 {
    c | 0xFF << 24
}
/// As many of its characters as fit in [n] of the phone's.
fn take(s: &str, n: usize) -> String {
    let mut left = n;
    s.trim().chars().take_while(|c| left.checked_sub(c.len_utf16()).map(|l| left = l).is_some()).collect()
}

/// What [v] is allowed to be for this setting, or None if there's no such setting or it makes no sense.
pub fn clean(k: &str, v: &Json) -> Option<Json> {
    if let Some(at) = k.strip_prefix("colours:") {
        let Json::Text(v) = v else { return None };
        let mut all: Vec<i32> = vec![];
        for c in v.split(',').filter_map(|c| c.trim().parse().ok()).map(solid) {
            if !all.contains(&c) && all.len() < 8 {
                all.push(c);
            }
        }
        return (scene(at) && !all.is_empty()).then(|| Json::Text(all.iter().map(i32::to_string).collect::<Vec<_>>().join(",")));
    }
    let b = base(k);
    if let Some((_, at)) = k.split_once('@') {
        if !EACH.contains(&b) || !scene(at) {
            return None;
        }
    }
    // The phone's own sums, down to how a number that's far too big comes out.
    let n = match v {
        Json::Num(n) if n.is_finite() => Some((*n as i64).clamp(i32::MIN as i64, 0xFFFF_FFFF) as i32),
        _ => None,
    };
    let num = |n: i32| Some(Json::Num(n as f64));
    let text = |all: &[&str]| match v {
        Json::Text(t) if all.contains(&t.as_str()) => Some(v.clone()),
        _ => None,
    };
    let flag = || matches!(v, Json::Flag(_)).then(|| v.clone());
    if FLAGS.contains(&b) {
        return flag();
    }
    if let Some((_, lo, hi)) = NUMBERS.iter().find(|r| r.0 == b) {
        let n = n?.clamp(*lo, *hi);
        return num(if b == "weight" { (n + 50) / 100 * 100 } else { n });
    }
    if INKS.contains(&b) {
        return n.and_then(|n| num(if (0..3).contains(&n) && b != "nightColour" { n } else { solid(n) }));
    }
    if let Some((_, all)) = CHOICES.iter().find(|c| c.0 == b) {
        return text(all);
    }
    match b {
        "frames" => n.filter(|n| matches!(n, 30 | 60 | 120)).and_then(num),
        "scene" => text(&World::ALL.map(|w| w.scene().id)),
        "style" => text(&Style::ALL.iter().map(|s| s.id()).collect::<Vec<_>>()),
        "power" => text(&Battery::ALL.iter().map(|b| b.id()).collect::<Vec<_>>()),
        "dateStyle" => text(&Dated::ALL.map(|d| d.id())),
        // This laptop's.
        "laptopDateX" => num(n?.clamp(-DateOwn::REACH.0, DateOwn::REACH.0)),
        "laptopDateY" => num(n?.clamp(-DateOwn::REACH.1, DateOwn::REACH.1)),
        "laptopX" => num(n?.clamp(-REACH.0, REACH.0)),
        "laptopY" => num(n?.clamp(-REACH.1, REACH.1)),
        "laptopScreen" => num(n?.clamp(20, 100)),
        "laptopFrom" | "laptopUntil" => num(n?.clamp(0, 23)),
        "laptopIdle" => num(n?.clamp(0, 60)),
        "laptopEase" => flag(),
        "laptopDim" => text(&["sensor", "hours", "always", "never"]),
        "laptopAwake" => text(&["always", "plugged", "never"]),
        _ => None,
    }
}
pub fn known(k: &str) -> bool {
    let b = base(k);
    k.starts_with("colours:")
        || FLAGS.contains(&b)
        || INKS.contains(&b)
        || OWN.contains(&b)
        || NUMBERS.iter().any(|r| r.0 == b)
        || CHOICES.iter().any(|c| c.0 == b)
        || matches!(b, "scene" | "style" | "power" | "dateStyle")
}
fn all(o: Option<&Json>) -> Map {
    let o = o.and_then(Json::map);
    o.into_iter().flatten().filter_map(|(k, v)| clean(k, v).map(|v| (k.clone(), v))).collect()
}

// Reading something that may not be what it should be, in the same forgiving way as the phone does
fn text(o: &Map, k: &str) -> String {
    match o.get(k) {
        Some(Json::Text(t)) => t.clone(),
        Some(v @ (Json::Num(_) | Json::Flag(_))) => {
            let mut s = String::new();
            v.put(&mut s, 0);
            s
        }
        _ => String::new(),
    }
}
fn long(o: &Map, k: &str, or: i64) -> i64 {
    match o.get(k) {
        Some(Json::Num(n)) => *n as i64,
        Some(Json::Text(t)) => t.trim().parse::<f64>().map_or(or, |n| n as i64),
        _ => or,
    }
}
fn int(o: &Map, k: &str, or: i32) -> i32 {
    long(o, k, or as i64).clamp(i32::MIN as i64, i32::MAX as i64) as i32
}
fn yes(o: &Map, k: &str) -> bool {
    match o.get(k) {
        Some(Json::Flag(b)) => *b,
        Some(Json::Text(t)) => t.eq_ignore_ascii_case("true"),
        _ => false,
    }
}

fn look(o: &Map) -> Option<Map> {
    let name = Some(take(&text(o, "name"), 40)).filter(|n| !n.is_empty())?;
    let from = Some(int(o, "from", -1)).filter(|h| (0..24).contains(h)).unwrap_or(-1);
    let all: Map = all(o.get("all")).into_iter().filter(|(k, _)| !own(k)).collect();
    Some(Map::from([("name".into(), Json::Text(name)), ("from".into(), Json::Num(from as f64)), ("all".into(), Json::Map(all))]))
}
fn person(o: &Map) -> Option<Map> {
    let name = Some(take(&text(o, "name"), 120)).filter(|n| !n.is_empty())?;
    let mut p = Map::from([("name".into(), Json::Text(name))]);
    let mut put = |k: &str, v: Json| p.insert(k.into(), v);
    let key = take(&text(o, "key"), 400);
    if !key.is_empty() {
        put("key", Json::Text(key));
    }
    for h in Habitat::ALL {
        let id = text(o, h.id());
        if Kind::of(&id).is_some_and(|k| k.about().habitat == h) {
            put(h.id(), Json::Text(id));
        }
    }
    for k in ["hidden", "buzz"] {
        if yes(o, k) {
            put(k, Json::Flag(true));
        }
    }
    for k in ["near", "pace", "from"] {
        let v = int(o, k, 0).clamp(-1, 1);
        if v != 0 {
            put(k, Json::Num(v as f64));
        }
    }
    let ink = int(o, "ink", 0);
    if ink != 0 {
        put("ink", Json::Num(solid(ink) as f64));
    }
    Some(p)
}
fn each(a: Option<&Json>, most: usize, one: fn(&Map) -> Option<Map>) -> Vec<Map> {
    a.map_or(&[][..], Json::list).iter().take(most).filter_map(|v| v.map().and_then(one)).collect()
}

/// Everything in [here], which is this device's settings by the phone's names, as a file.
pub fn write(here: &Map, device: &str, now: i64, people: bool) -> String {
    let (own, shared): (Map, Map) = here.iter().filter_map(|(k, v)| clean(k, v).map(|v| (k.clone(), v))).partition(|(k, _)| own(k));
    let list = |l: Vec<Map>| Json::List(l.into_iter().map(Json::Map).collect());
    let mut parts = vec![
        ("vigil", Json::Num(VERSION as f64)),
        ("device", Json::Text(device.into())),
        ("saved", Json::Num(now as f64)),
        ("settings", Json::Map(shared)),
        ("own", Json::Map(own)),
        ("looks", list(each(here.get("looks"), 200, look))),
    ];
    if people {
        let who = here.get("who").and_then(Json::map).into_iter().flatten();
        let all = who.filter_map(|(k, v)| {
            let mut p = v.map()?.clone();
            p.insert("key".into(), Json::Text(k.clone()));
            person(&p)
        });
        parts.push(("people", list(all.collect())));
    }
    // What it is comes first, for anybody who opens it to have a look.
    let mut out = String::from("{");
    for (i, (k, v)) in parts.into_iter().enumerate() {
        out.push_str(if i > 0 { ",\n \"" } else { "\n \"" });
        out.push_str(k);
        out.push_str("\": ");
        v.put(&mut out, 1);
    }
    out + "\n}\n"
}

pub fn read(text_: &str) -> Result<Pack, String> {
    let Some(Json::Map(o)) = Json::read(text_) else { return Err("That isn't a Vigil set-up, or it didn't all arrive.".into()) };
    let v = int(&o, "vigil", 0);
    if v < 1 {
        return Err("That isn't a Vigil set-up.".into());
    }
    if v > VERSION {
        return Err("That's from a newer Vigil. Update this one first, then open it again.".into());
    }
    Ok(Pack {
        device: if text(&o, "device") == "laptop" { "laptop" } else { "phone" }.into(),
        saved: long(&o, "saved", 0),
        settings: all(o.get("settings")).into_iter().filter(|(k, _)| !own(k)).collect(),
        own: all(o.get("own")).into_iter().filter(|(k, _)| own(k)).collect(),
        looks: each(o.get("looks"), 200, look),
        people: each(o.get("people"), 5000, person),
    })
}

/// What this device's settings become. From another device, its looks and people join the ones here, and win where both have
/// the same name, and what's about this device stays. A backup ([whole]) puts back exactly what it had.
pub fn merge(old: &Map, p: &Pack, whole: bool) -> Map {
    let mut new: Map = old.iter().filter(|(k, _)| !known(k) || !whole && own(k)).map(|(k, v)| (k.clone(), v.clone())).collect();
    new.extend(p.settings.clone());
    if whole {
        new.extend(p.own.clone());
    }
    let mine = if whole { vec![] } else { each(old.get("looks"), 200, look) };
    let mut looks = p.looks.clone();
    looks.extend(mine.into_iter().filter(|l| p.looks.iter().all(|n| n["name"] != l["name"])));
    new.insert("looks".into(), Json::List(looks.into_iter().map(Json::Map).collect()));
    let mut who = if whole { Map::new() } else { old.get("who").and_then(Json::map).cloned().unwrap_or_default() };
    for q in &p.people {
        // Another device may know the same person by something else, so go by the name.
        let (name, key) = (text(q, "name"), text(q, "key"));
        let same = |k: &String, v: &Json| *k == key || v.map().is_some_and(|v| text(v, "name").to_lowercase() == name.to_lowercase());
        let mut keys: Vec<String> = who.iter().filter(|(k, v)| same(k, v)).map(|(k, _)| k.clone()).collect();
        if keys.is_empty() {
            keys.push(if whole && !key.is_empty() { key.clone() } else { waiting(&name) });
        }
        for k in keys {
            let mut it = who.get(&k).and_then(Json::map).cloned().unwrap_or_else(|| Map::from([("name".into(), Json::Text(name.clone()))]));
            it.retain(|f, _| !(matches!(f.as_str(), "hidden" | "ink" | "near" | "pace" | "from") || whole && f == "buzz"));
            it.extend(q.iter().filter(|(f, _)| *f != "key" && *f != "name" && (whole || *f != "buzz")).map(|(f, v)| (f.clone(), v.clone())));
            who.insert(k, Json::Map(it));
        }
    }
    new.insert("who".into(), Json::Map(who));
    new
}

/// Where somebody waits who's only known by name, until they write to this device for the first time.
pub fn waiting(name: &str) -> String {
    format!("name:{}", name.trim().to_lowercase())
}

// Between this laptop's names and the phone's. Its stage is 880 by 400 and this one's is 1000 by 625.

fn to_phone(x: i32, y: i32) -> (i32, i32) {
    (((x as f32 * 0.88).round() as i32).clamp(-300, 300), ((y as f32 * 0.64).round() as i32).clamp(-150, 170))
}
fn from_phone(x: i32, y: i32) -> (i32, i32) {
    (((x as f32 / 0.88).round() as i32).clamp(-REACH.0, REACH.0), ((y as f32 / 0.64).round() as i32).clamp(-REACH.1, REACH.1))
}
/// The nearest place that means the same on both.
pub fn settled(x: i32, y: i32) -> (i32, i32) {
    let (x, y) = to_phone(x, y);
    from_phone(x, y)
}
fn date_to_phone(x: i32, y: i32) -> (i32, i32) {
    (((x as f32 * 0.88).round() as i32).clamp(-900, 900), ((y as f32 * 0.64).round() as i32).clamp(-400, 400))
}
fn date_from_phone(x: i32, y: i32) -> (i32, i32) {
    let (r, s) = (DateOwn::REACH, |v: i32, by: f32| (v as f32 / by).round() as i32);
    (s(x, 0.88).clamp(-r.0, r.0), s(y, 0.64).clamp(-r.1, r.1))
}
pub fn settled_date(x: i32, y: i32) -> (i32, i32) {
    let (x, y) = date_to_phone(x, y);
    date_from_phone(x, y)
}
fn argb(c: u32) -> Json {
    Json::Num(solid(c as i32) as f64)
}
fn hue(v: i32) -> u32 {
    v as u32 & 0xFFFFFF
}
fn ink(i: Ink) -> Json {
    match i {
        Ink::Theirs => Json::Num(0.),
        Ink::Clock => Json::Num(1.),
        Ink::Soft => Json::Num(2.),
        Ink::Own(c) => argb(c),
    }
}

impl Look {
    /// Everything here, by the phone's names.
    pub fn kit(&self) -> Map {
        let mut m = self.kit_only();
        let looks = self.looks.iter().map(|l| {
            let worn = |k: &String| WORN.contains(&base(k).split(':').next().unwrap_or(k));
            let all = l.look().kit_only().into_iter().filter(|(k, _)| worn(k)).collect();
            Json::Map(Map::from([
                ("name".into(), Json::Text(l.name.clone())),
                ("from".into(), Json::Num(l.from as f64)),
                ("all".into(), Json::Map(all)),
            ]))
        });
        m.insert("looks".into(), Json::List(looks.collect()));
        let who = self.who.iter().map(|(key, p)| {
            let mut o = Map::from([("name".into(), Json::Text(p.name.clone()))]);
            for h in Habitat::ALL {
                if let Some(k) = p.get(h) {
                    o.insert(h.id().into(), Json::Text(k.about().id.into()));
                }
            }
            for (k, v) in [("near", p.near), ("pace", p.pace), ("from", p.from)] {
                o.insert(k.into(), Json::Num(v as f64));
            }
            o.insert("hidden".into(), Json::Flag(p.hidden));
            if let Some(c) = p.ink {
                o.insert("ink".into(), argb(c));
            }
            (key.clone(), Json::Map(o))
        });
        m.insert("who".into(), Json::Map(who.collect()));
        m
    }
    fn kit_only(&self) -> Map {
        let (n, t, f) = (|v: i32| Json::Num(v as f64), |v: &str| Json::Text(v.into()), Json::Flag);
        let mut m: Map = [
            ("scene", t(self.world.scene().id)),
            ("pulse", t(self.pulse.text())),
            ("powerWhen", t(self.when.text())),
            ("turn", t(self.turn.text())),
            ("seconds", f(self.seconds)),
            ("nameInk", ink(self.name_ink)),
            ("textInk", ink(self.text_ink)),
            ("textSize", n(self.text_size)),
            ("busy", n(self.busy)),
            ("realMoon", f(self.real_moon)),
            ("bend", f(self.bend)),
            ("swirl", f(self.swirl)),
            ("meteors", f(self.meteors)),
            ("surge", f(self.surge)),
            ("wake", f(self.wake)),
            ("daylight", f(self.daylight)),
            ("moon", n(self.moon)),
            ("eyeLight", t(if self.own_light { "own" } else { "plain" })),
            ("darkest", n(self.darkest)),
            ("brightest", n(self.brightest)),
            ("breath", n(self.breath)),
            ("date", f(self.date)),
            ("drift", t(self.drift.text())),
            ("moving", f(self.moving)),
            ("speed", n(self.speed)),
            ("tint", t(if self.matching { "clock" } else { "own" })),
            ("night", f(self.dim != Dim::Never)),
            ("nightColour", argb(self.night_colour)),
            ("nightLevel", n(self.night_level)),
            // What stays here.
            ("idle", t(self.rest.text())),
            ("full", n(self.full)),
            ("frames", n(self.frames)),
            ("nightLux", n(self.night_lux)),
            ("nightShow", t(self.night_show.text())),
            ("namesOnly", f(self.names_only)),
            ("laptopScreen", n(self.screen)),
            ("laptopDim", t(self.dim.text())),
            ("laptopFrom", n(self.from)),
            ("laptopUntil", n(self.until)),
            ("laptopAwake", t(self.awake.text())),
            ("laptopEase", f(self.ease)),
            ("laptopIdle", n(self.idle)),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect();
        // Only a phone has this, so it's looked after until it goes back to one.
        if let Some(a) = self.alarm {
            m.insert("alarm".into(), f(a));
        }
        for (w, c) in &self.colours {
            m.insert(format!("colours:{w}"), Json::Text(c.iter().map(|c| solid(*c as i32).to_string()).collect::<Vec<_>>().join(",")));
        }
        for (w, o) in &self.own {
            let (x, y) = to_phone(o.x, o.y);
            let (dx, dy) = date_to_phone(o.date.x, o.date.y);
            for (k, v) in [
                ("style", t(o.style.id())),
                ("power", t(o.battery.id())),
                ("atX", n(x)),
                ("atY", n(y)),
                ("weight", n(o.weight)),
                ("clockSize", n(o.size)),
                ("laptopX", n(o.x)),
                ("laptopY", n(o.y)),
                ("dateStyle", t(o.date.style.id())),
                ("dateAt", t(o.date.at.text())),
                ("dateFace", t(o.date.face.text())),
                ("dateSize", n(o.date.size)),
                ("dateX", n(dx)),
                ("dateY", n(dy)),
                ("dateInk", ink(o.date.ink)),
                ("laptopDateX", n(o.date.x)),
                ("laptopDateY", n(o.date.y)),
            ] {
                m.insert(format!("{k}@{w}"), v);
            }
        }
        m
    }

    /// The set-up that [p] makes of this one. What a file can't have in it, like how the last stretch went, is kept.
    pub fn with(&self, p: &Pack, whole: bool) -> Look {
        let new = merge(&self.kit(), p, whole);
        let mut l = Look::from_kit(&new);
        l.looks = each(new.get("looks"), usize::MAX, look)
            .into_iter()
            .map(|o| {
                let from = int(&o, "from", -1);
                Saved::of(&text(&o, "name"), from, &Look::from_kit(o["all"].map().unwrap_or(&Map::new())))
            })
            .collect();
        for (key, v) in new.get("who").and_then(Json::map).into_iter().flatten() {
            let Some(o) = v.map().and_then(person) else { continue };
            let mut one = Person { name: plain(&text(&o, "name")), hidden: yes(&o, "hidden"), ..Person::default() };
            (one.near, one.pace, one.from) = (int(&o, "near", 0), int(&o, "pace", 0), int(&o, "from", 0));
            one.ink = Some(int(&o, "ink", 0)).filter(|c| *c != 0).map(hue);
            Habitat::ALL.iter().filter_map(|h| Kind::of(&text(&o, h.id()))).for_each(|k| one.set(k));
            l.who.insert(plain(key), one);
        }
        (l.session, l.folder, l.changed, l.wearing) = (self.session.clone(), self.folder.clone(), self.changed, self.wearing.clone());
        if !l.looks.iter().any(|s| s.name == l.wearing) {
            l.wearing.clear();
        }
        l
    }

    /// Whatever isn't there is as it would be if nobody had ever changed it.
    fn from_kit(m: &Map) -> Look {
        let mut l = Look::default();
        let m: Map = m.iter().filter_map(|(k, v)| clean(k, v).map(|v| (k.clone(), v))).collect();
        let num = |k: &str, to: &mut i32| {
            if let Some(Json::Num(n)) = m.get(k) {
                *to = *n as i32;
            }
        };
        let flag = |k: &str, to: &mut bool| {
            if let Some(Json::Flag(b)) = m.get(k) {
                *to = *b;
            }
        };
        let word = |k: &str| match m.get(k) {
            Some(Json::Text(t)) => t.as_str(),
            _ => "",
        };
        for (k, to) in [
            ("textSize", &mut l.text_size),
            ("busy", &mut l.busy),
            ("moon", &mut l.moon),
            ("darkest", &mut l.darkest),
            ("brightest", &mut l.brightest),
            ("breath", &mut l.breath),
            ("speed", &mut l.speed),
            ("nightLevel", &mut l.night_level),
            ("nightLux", &mut l.night_lux),
            ("full", &mut l.full),
            ("frames", &mut l.frames),
            ("laptopScreen", &mut l.screen),
            ("laptopFrom", &mut l.from),
            ("laptopUntil", &mut l.until),
            ("laptopIdle", &mut l.idle),
        ] {
            num(k, to);
        }
        for (k, to) in [
            ("seconds", &mut l.seconds),
            ("realMoon", &mut l.real_moon),
            ("bend", &mut l.bend),
            ("swirl", &mut l.swirl),
            ("meteors", &mut l.meteors),
            ("surge", &mut l.surge),
            ("wake", &mut l.wake),
            ("daylight", &mut l.daylight),
            ("date", &mut l.date),
            ("moving", &mut l.moving),
            ("namesOnly", &mut l.names_only),
            ("laptopEase", &mut l.ease),
        ] {
            flag(k, to);
        }
        l.brightest = l.brightest.max(l.darkest);
        l.alarm = matches!(m.get("alarm"), Some(Json::Flag(_))).then(|| m.get("alarm") == Some(&Json::Flag(true)));
        l.world = World::of(word("scene")).unwrap_or(l.world);
        l.pulse = Pulse::of(word("pulse")).unwrap_or(l.pulse);
        l.when = When::of(word("powerWhen")).unwrap_or(l.when);
        l.turn = Turn::of(word("turn")).unwrap_or(l.turn);
        l.drift = Drift::of(word("drift")).unwrap_or(l.drift);
        l.rest = Rest::of(word("idle")).unwrap_or(l.rest);
        l.night_show = NightShow::of(word("nightShow")).unwrap_or(l.night_show);
        l.awake = Awake::of(word("laptopAwake")).unwrap_or(l.awake);
        l.own_light = word("eyeLight") != "plain";
        l.matching = word("tint") == "clock";
        // The phone only has whether it changes at all, and this has when.
        let mut night = true;
        flag("night", &mut night);
        l.dim = match Dim::of(word("laptopDim")).unwrap_or(l.dim) {
            _ if !night => Dim::Never,
            Dim::Never => Dim::Sensor,
            d => d,
        };
        let colour = |k: &str, or: Ink| match m.get(k) {
            Some(Json::Num(n)) if *n == 0. => Ink::Theirs,
            Some(Json::Num(n)) if *n == 1. => Ink::Clock,
            Some(Json::Num(n)) if *n == 2. => Ink::Soft,
            Some(Json::Num(n)) => Ink::Own(hue(*n as i32)),
            _ => or,
        };
        (l.name_ink, l.text_ink) = (colour("nameInk", l.name_ink), colour("textInk", l.text_ink));
        if let Some(Json::Num(n)) = m.get("nightColour") {
            l.night_colour = hue(*n as i32);
        }
        for w in World::ALL {
            let id = w.scene().id;
            if let Some(Json::Text(t)) = m.get(&format!("colours:{id}")) {
                l.colours.insert(id.into(), t.split(',').filter_map(|c| c.parse().ok()).map(hue).collect());
            }
            // An older phone kept one of these for every scene at once.
            let get = |k: &str| m.get(&format!("{k}@{id}")).or_else(|| m.get(k));
            let n = |k: &str, or: i32| if let Some(Json::Num(n)) = get(k) { *n as i32 } else { or };
            if !EACH[..13].iter().any(|k| get(k).is_some()) {
                continue;
            }
            let mut o = Own { weight: n("weight", 200), size: n("clockSize", 100), ..Own::default() };
            if let Some(Json::Text(t)) = get("style") {
                o.style = Style::of(t);
            }
            if let Some(Json::Text(t)) = get("power") {
                o.battery = Battery::of(t);
            }
            // Exactly where it was on this laptop, unless it has been moved on the phone since.
            let there = (n("atX", 0), n("atY", 0));
            let mine = (n("laptopX", i32::MAX), n("laptopY", i32::MAX));
            (o.x, o.y) =
                if mine.0 != i32::MAX && mine.1 != i32::MAX && to_phone(mine.0, mine.1) == there { mine } else { from_phone(there.0, there.1) };
            let words = |k: &str| match get(k) {
                Some(Json::Text(t)) => t.as_str(),
                _ => "",
            };
            let d = &mut o.date;
            (d.style, d.size) = (Dated::of(words("dateStyle")), n("dateSize", 100));
            d.at = DateAt::of(words("dateAt")).unwrap_or(d.at);
            d.face = DateFace::of(words("dateFace")).unwrap_or(d.face);
            d.ink = match get("dateInk") {
                Some(Json::Num(n)) if *n == 2. => Ink::Soft,
                Some(Json::Num(n)) if *n != 0. && *n != 1. => Ink::Own(hue(*n as i32)),
                _ => Ink::Clock,
            };
            let there = (n("dateX", 0), n("dateY", 0));
            let mine = (n("laptopDateX", i32::MAX), n("laptopDateY", i32::MAX));
            (d.x, d.y) = if mine.0 != i32::MAX && mine.1 != i32::MAX && date_to_phone(mine.0, mine.1) == there {
                mine
            } else {
                date_from_phone(there.0, there.1)
            };
            l.own.insert(id.into(), o);
        }
        l
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(t: &str) -> Map {
        Json::read(t).unwrap().map().unwrap().clone()
    }
    fn t(s: &str) -> Json {
        Json::Text(s.into())
    }
    fn n(v: i32) -> Json {
        Json::Num(v as f64)
    }
    const WHO: &str =
        r#"{"wa:1":{"name":"Priya","SEA":"whale","ink":-5635841,"near":1,"buzz":true},"wa:2":{"name":"Flat 4","SEA":"jelly","hidden":true}}"#;
    /// The same as in the phone's own tests.
    fn here() -> Map {
        let mut m = map(
            r#"{"scene":"koi","style@koi":"serif","atX@koi":40,"colours:koi":"-26020,-3773441","textInk":-5635841,"moving":true,"frames":60,"screen":150,"namesOnly":true,"autoOpen":true,"session":"5 min",
                "folder":"content://x","changed":5,"looks":[{"name":"Dusk","from":20,"all":{"scene":"koi","style@koi":"words","namesOnly":false}},{"name":"Mine","from":-1,"all":{"scene":"hole"}}]}"#,
        );
        m.insert("who".into(), Json::Map(map(WHO)));
        m
    }
    fn names(l: &[Json]) -> Vec<String> {
        l.iter().map(|l| text(l.map().unwrap(), "name")).collect()
    }

    // The phone's tests, one by one

    #[test]
    fn it_goes_there_and_back_unchanged() {
        let p = read(&write(&here(), "phone", 123, true)).unwrap();
        assert_eq!(("phone", 123), (p.device.as_str(), p.saved));
        let back = merge(&Map::new(), &p, true);
        for k in ["scene", "style@koi", "atX@koi", "colours:koi", "textInk", "moving", "frames", "screen", "namesOnly", "autoOpen"] {
            assert_eq!(here().get(k), back.get(k), "{k}");
        }
        assert_eq!(Json::Map(map(WHO)), back["who"]);
        assert_eq!(2, back["looks"].list().len());
        assert_eq!(write(&here(), "phone", 123, true), write(&back, "phone", 123, true), "written again, it's the same file");
    }

    #[test]
    fn whats_about_one_device_stays_on_it() {
        let m = map(r#"{"scene":"hole","frames":120,"screen":50,"namesOnly":false,"nightShow":"same","buzz":true,"autoOpen":true}"#);
        let new = merge(&here(), &read(&write(&m, "laptop", 9, true)).unwrap(), false);
        assert_eq!((&t("hole"), &n(60), &n(150)), (&new["scene"], &new["frames"], &new["screen"]));
        assert_eq!(Json::Flag(true), new["namesOnly"], "names stay hidden");
        assert_eq!((None, &t("5 min"), &t("content://x")), (new.get("buzz"), &new["session"], &new["folder"]));
        assert_eq!(None, new.get("style@koi"), "what the other one doesn't have goes");
    }

    #[test]
    fn messages_and_the_rest_are_never_in_it() {
        let mut m = here();
        m.insert("text".into(), t("Dinner at 7?"));
        m.insert("lines".into(), t("secret"));
        let f = write(&m, "phone", 1, true);
        for s in ["Dinner", "secret", "5 min", "content://"] {
            assert!(!f.contains(s), "{s}");
        }
        let none = write(&here(), "phone", 1, false);
        assert!(!none.contains("Priya") && !none.contains("Flat 4") && read(&none).unwrap().people.is_empty());
    }

    #[test]
    fn people_are_matched_by_name() {
        let laptop = map(r#"{"who":{"toast:9":{"name":"priya","SEA":"manta","pace":-1},"toast:3":{"name":"Sam","SEA":"squid","MOTH":"luna"}}}"#);
        let new = merge(&here(), &read(&write(&laptop, "laptop", 1, true)).unwrap(), false);
        let w = new["who"].map().unwrap();
        let priya = w["wa:1"].map().unwrap();
        assert_eq!((&t("Priya"), &t("manta"), &n(-1)), (&priya["name"], &priya["SEA"], &priya["pace"]));
        assert_eq!(None, priya.get("ink"), "her colour was reset there");
        assert_eq!(Json::Flag(true), priya["buzz"], "buzzing is this phone's own business");
        assert_eq!(t("squid"), w[&waiting("Sam")].map().unwrap()["SEA"], "whoever isn't here yet waits under their name");
        assert!(w.contains_key("wa:2") && !w.contains_key("toast:9"));
    }

    #[test]
    fn looks_join_and_the_new_one_wins() {
        let p = read(&write(&map(r#"{"looks":[{"name":"Dusk","from":21,"all":{"scene":"gale"}}]}"#), "laptop", 1, true)).unwrap();
        let new = merge(&here(), &p, false);
        let l = new["looks"].list();
        assert_eq!(vec!["Dusk", "Mine"], names(l));
        assert_eq!(n(21), l[0].map().unwrap()["from"]);
        let p = read(&write(&here(), "phone", 1, true)).unwrap();
        assert!(!p.looks.iter().any(|l| l["all"].map().unwrap().contains_key("namesOnly")), "a look never turns privacy off");
    }

    #[test]
    fn nonsense_is_turned_away() {
        let whole = write(&here(), "phone", 1, true);
        for f in ["", "hello", "[]", "{}", r#"{"vigil":0}"#, r#"{"vigil":2,"settings":{}}"#, &whole[..whole.len() - 40], "PK\u{3}\u{4}"] {
            let e = read(f).expect_err(f);
            assert!((10..=120).contains(&e.len()), "{e}");
        }
        let p = read(
            r#"{"vigil":1,"settings":{"scene":"mars","style@koi":7,"style@mars":"serif","speed":99999,"weight":333,"moving":"yes","textInk":1e99,"frames":61,"atX@koi":-1000,"colours:koi":"red,,5",
                "colours:mars":"1","who":"x","session":"x","folder":"file:///etc","breath@koi":5},"own":{"scene":"hole","frames":61},"looks":[7,{"name":""},{"name":"A","from":99,"all":7}],
                "people":[{"SEA":"whale"},{"name":"B","SEA":"wolf","near":50,"ink":"x"},"x"]}"#,
        )
        .unwrap();
        let mut good = map(r#"{"speed":250,"weight":300,"atX@koi":-300,"textInk":-1}"#);
        good.insert("colours:koi".into(), t(&solid(5).to_string()));
        assert_eq!(good, p.settings);
        assert!(p.own.is_empty() && p.looks.len() == 1 && p.people.len() == 1);
        assert_eq!(n(-1), p.looks[0]["from"]);
        let b = &p.people[0];
        assert_eq!((&t("B"), None, &n(1)), (&b["name"], b.get("SEA"), &b["near"]));
        // Whatever was here is still sound afterwards, even if it wasn't before.
        let broken = Map::from([("who".into(), t("{broken")), ("looks".into(), t("["))]);
        assert!(merge(&broken, &p, false)["who"].map().is_some());
    }

    #[test]
    fn every_setting_that_a_look_can_have_is_known() {
        for w in World::ALL {
            let id = w.scene().id;
            assert!(clean("scene", &t(id)).is_some());
            for s in Style::ALL {
                assert_eq!(Some(t(s.id())), clean(&format!("style@{id}"), &t(s.id())));
            }
            for b in Battery::ALL {
                assert_eq!(Some(t(b.id())), clean(&format!("power@{id}"), &t(b.id())));
            }
        }
    }

    // And this laptop's own

    /// A laptop with everything changed.
    fn mine() -> Look {
        let mut l = Look {
            world: World::Koi,
            pulse: Pulse::Off,
            when: When::Low,
            turn: Turn::Dust,
            seconds: true,
            name_ink: Ink::Own(0x35DD84),
            text_ink: Ink::Clock,
            text_size: 120,
            busy: 3,
            darkest: 20,
            brightest: 90,
            breath: 12,
            date: true,
            moon: 70,
            real_moon: true,
            own_light: false,
            daylight: false,
            bend: false,
            swirl: false,
            meteors: false,
            surge: false,
            wake: false,
            moving: false,
            speed: 150,
            matching: true,
            frames: 60,
            names_only: true,
            dim: Dim::Hours,
            night_lux: 5,
            from: 21,
            until: 6,
            night_colour: 0xFF9A2E,
            night_level: 30,
            night_show: NightShow::Names,
            screen: 25,
            awake: Awake::Always,
            ease: false,
            idle: 10,
            session: "2 h on battery".into(),
            changed: 77,
            folder: "D:\\Copies".into(),
            alarm: Some(true),
            ..Look::default()
        };
        l.set_colours(vec![0xFF0000, 0x00FF00]);
        l.set_own(|o| *o = Own { style: Style::Serif, battery: Battery::Tide, x: 57, y: -99, weight: 400, size: 120, ..Own::default() });
        l.creature("app|Alex", "Alex");
        l.creature("bank", "Bank");
        l.who.get_mut("bank").unwrap().hidden = true;
        let a = l.who.get_mut("app|Alex").unwrap();
        (a.ink, a.near, a.pace, a.from) = (Some(0xFF5FB0), 1, -1, 1);
        l.keep(None);
        l.looks[0].from = 22;
        l
    }

    #[test]
    fn a_backup_puts_back_everything() {
        let l = mine();
        let p = read(&write(&l.kit(), "laptop", 5, true)).unwrap();
        let mut other = Look { session: l.session.clone(), changed: 77, folder: l.folder.clone(), wearing: l.wearing.clone(), ..Look::default() };
        other.creature("x", "Somebody else");
        other.keep(None);
        assert_eq!(l, other.with(&p, true));
        // Whatever this laptop's settings are, they're only ever in the part that's about one device.
        assert!(
            p.settings.keys().all(|k| !k.starts_with("laptop"))
                && p.looks.iter().all(|l| l["all"].map().unwrap().keys().all(|k| !k.starts_with("laptop")))
        );
        assert!(p.own.keys().any(|k| k == "laptopX@koi"));
    }

    #[test]
    fn it_opens_what_the_phone_wrote() {
        let p = read(include_str!("from_phone.vigil")).unwrap();
        assert_eq!(("phone", 2, 4), (p.device.as_str(), p.looks.len(), p.people.len()));
        let was = mine();
        let l = was.with(&p, false);
        assert_eq!((World::Gale, 9, 38, 130, false), (l.world, l.breath, l.darkest, l.text_size, l.matching));
        assert_eq!((Ink::Theirs, Ink::Soft, Dim::Never), (l.name_ink, l.text_ink, l.dim));
        assert_eq!(vec![0xFF9A5C, 0xC66BFF, 0x6F92FF, 0x3F86FF], l.colours["deep"]);
        let own = |w: World| Look { world: w, ..l.clone() }.own();
        assert_eq!((Style::Words, Battery::Scene, 0), (own(World::Ocean).style, own(World::Forest).battery, own(World::Koi).x));
        // What's about this laptop, or private, is as it was.
        assert_eq!(
            (60, true, NightShow::Names, 25, Awake::Always, 10, 5),
            (l.frames, l.names_only, l.night_show, l.screen, l.awake, l.idle, l.night_lux)
        );
        assert_eq!((was.folder.as_str(), was.session.as_str()), (l.folder.as_str(), l.session.as_str()));
        // Both have a Dusk, and the one that came wins.
        assert_eq!(vec!["Dusk", "Midnight"], l.looks.iter().map(|l| l.name.as_str()).collect::<Vec<_>>());
        assert_eq!((World::Koi, -1), (l.looks[0].look().world, l.looks[0].from));
        assert!(l.who.contains_key("app|Alex") && l.who.contains_key("name:jo") && l.who.len() == 6);
        assert_eq!(l, Look::load(&l.save()), "and it's still all there after it's been saved");
    }

    #[test]
    fn somebody_from_the_phone_waits_until_they_write() {
        let mut l = Look::default().with(&read(include_str!("from_phone.vigil")).unwrap(), false);
        l.world = World::Ocean;
        assert_eq!(Some(Kind::Turtle), l.creature("WhatsApp|Jo", "Jo"));
        assert!(!l.who.contains_key("name:jo"));
        assert_eq!(1, l.who["WhatsApp|Jo"].pace);
        l.world = World::Koi;
        assert_eq!(Some("kohaku"), l.creature("WhatsApp|Jo", "Jo").map(|k| k.about().id));
    }

    #[test]
    fn a_trip_to_the_phone_and_back_changes_nothing() {
        let mut l = mine();
        for w in World::ALL {
            l.world = w;
            l.set_own(|o| (o.x, o.y) = (200 - 37 * w as i32, 41 * w as i32 - 150));
        }
        // The phone keeps what it knows and drops the rest.
        let p = read(&write(&l.kit(), "laptop", 5, true)).unwrap();
        let there = merge(&map(r#"{"frames":120,"screen":80,"haptics":true}"#), &p, false);
        assert!(there.keys().all(|k| !k.starts_with("laptop")));
        let p = read(&write(&there, "phone", 6, true)).unwrap();
        assert_eq!(l, l.with(&p, false));
        // Moved on the phone, it moves here, about as far across this bigger stage.
        let mut there = there;
        there.insert("atX@gale".into(), n(-300));
        there.insert("atY@gale".into(), n(170));
        let l2 = l.with(&read(&write(&there, "phone", 7, true)).unwrap(), false);
        let o = Look { world: World::Gale, ..l2 }.own();
        assert_eq!((-341, 266), (o.x, o.y));
    }

    #[test]
    fn a_phone_finds_nothing_wrong_with_what_this_writes() {
        // Its own rules, copied out of Kit.kt rather than shared with what's above, so that a slip in one can't hide in both.
        let phone = |k: &str, v: &Json| -> bool {
            let whole = |lo: f64, hi: f64| matches!(v, Json::Num(n) if n.fract() == 0. && (lo..=hi).contains(n));
            let one = |all: &str| matches!(v, Json::Text(t) if all.split(' ').any(|a| a == t));
            let colour = |n: f64| n.fract() == 0. && (-16777216. ..0.).contains(&n);
            match k.split(['@', ':']).next().unwrap() {
                "alarm" | "seconds" | "realMoon" | "bend" | "swirl" | "meteors" | "surge" | "wake" | "daylight" | "date" | "moving" | "night"
                | "namesOnly" => matches!(v, Json::Flag(_)),
                "textSize" => whole(80., 140.),
                "busy" => whole(1., 8.),
                "moon" => whole(15., 100.),
                "darkest" => whole(10., 80.),
                "brightest" => whole(10., 100.),
                "breath" => whole(4., 30.),
                "weight" => whole(200., 500.),
                "clockSize" => whole(50., 170.),
                "atX" => whole(-300., 300.),
                "atY" => whole(-150., 170.),
                "speed" => whole(40., 250.),
                "nightLux" => whole(1., 60.),
                "nightLevel" => whole(5., 100.),
                "frames" => whole(30., 120.),
                "pulse" => one("always arrive off"),
                "powerWhen" => one("always charging low touch"),
                "turn" => one("roll fade sink dust"),
                "eyeLight" | "tint" => one("own plain clock"),
                "nightShow" => one("same names nothing"),
                "scene" => one("ocean deep orbit hole forest moths great koi marks clouds gale"),
                "full" => whole(50., 100.),
                "dateSize" => whole(60., 300.),
                "dateX" => whole(-900., 900.),
                "dateY" => whole(-400., 400.),
                "dateStyle" => one("full short numbers day words roman stacked week year"),
                "dateAt" => one("under above tl tr bl br"),
                "dateFace" => one("own thin regular bold old"),
                "drift" => one("just little far all"),
                "idle" => one("rest charging always"),
                "style" => one("glass thin serif outline stacked hour words orbits stars dots roman eclipse day"),
                "power" => one("off number line fill colon moon stars orbit tide edge words scene"),
                "nameInk" | "textInk" | "dateInk" => matches!(v, Json::Num(n) if colour(*n) || [0., 1., 2.].contains(n)),
                "nightColour" => matches!(v, Json::Num(n) if colour(*n)),
                "colours" => matches!(v, Json::Text(t) if t.split(',').all(|c| c.parse::<i32>().is_ok_and(|c| colour(c as f64)))),
                k => k.starts_with("laptop"),
            }
        };
        let mut l = mine();
        for (i, w) in World::ALL.into_iter().enumerate() {
            l.world = w;
            l.set_own(|o| {
                *o = Own {
                    style: Style::ALL[i],
                    battery: Battery::ALL[i],
                    x: 999 * (i as i32 - 5),
                    y: 999 * (5 - i as i32),
                    weight: 300,
                    size: 170,
                    date: DateOwn {
                        style: Dated::ALL[i % 9],
                        at: [DateAt::Above, DateAt::LowRight][i % 2],
                        face: DateFace::Old,
                        size: 9 * i as i32,
                        x: 401 * (i as i32 - 5),
                        y: -299 * (i as i32 - 5),
                        ink: [Ink::Soft, Ink::Own(0x123456)][i % 2],
                    },
                }
            });
            l.keep(None);
        }
        let f = write(&l.kit(), "laptop", 1, true);
        assert!(f.len() < 60_000, "{}", f.len());
        if let Ok(to) = std::env::var("VIGIL_KIT") {
            std::fs::write(to, &f).unwrap();
        }
        let o = Json::read(&f).unwrap();
        let o = o.map().unwrap();
        for part in ["settings", "own"] {
            for (k, v) in o[part].map().unwrap() {
                assert!(phone(k, v), "{part}: {k} is {v:?}");
                assert!(part == "own" || !k.starts_with("laptop"), "{k}");
            }
        }
        for look in o["looks"].list() {
            assert!(look.map().unwrap()["all"].map().unwrap().iter().all(|(k, v)| phone(k, v) && !k.starts_with("laptop")));
        }
        assert_eq!((12, 2), (o["looks"].list().len(), o["people"].list().len()));
    }

    #[test]
    fn a_broken_file_never_gets_in() {
        // Whatever's done to a real one, it's either turned away or everything that it leaves is allowed.
        let f = include_str!("from_phone.vigil").as_bytes();
        let mut l = crate::geom::Luck::new(9);
        let mut opened = 0;
        for _ in 0..3000 {
            let mut b = f.to_vec();
            for _ in 0..1 + (l.next() * 3.) as usize {
                let (i, j) = ((l.next() * b.len() as f32) as usize % b.len(), (l.next() * b.len() as f32) as usize % b.len());
                b[i] = b[j];
            }
            if let Ok(p) = read(&String::from_utf8_lossy(&b)) {
                opened += 1;
                let new = mine().with(&p, l.next() < 0.5);
                assert_eq!(new, Look::load(&new.save()));
                let own = new.own();
                assert!(own.x.abs() <= REACH.0 && own.y.abs() <= REACH.1 && (SIZES.0..=SIZES.1).contains(&own.size) && !new.colours().is_empty());
            }
        }
        assert!(opened > 100, "{opened}");
        // Names can't break up the lines of the settings file.
        let p = read(r#"{"vigil":1,"looks":[{"name":"a\tb\nscene=hole","all":{}}],"people":[{"name":"x\nwho=y\tz","key":"k\n\t1","SEA":"whale"}]}"#)
            .unwrap();
        let new = Look::default().with(&p, true);
        assert_eq!((new.clone(), 1, 1), (Look::load(&new.save()), new.looks.len(), new.who.len()));
    }
}
