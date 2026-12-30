//! Setting it up: everything that isn't about how the clock looks. It's down the right of the screen, with the clock beside
//! it, and made for fingers first, because the keyboard may be folded away behind.

use crate::geom::*;
use crate::look::*;
use crate::page::*;
use crate::paper::*;
use std::rc::Rc;

const BRIGHT: Rgb = rgb(0x8FDBE6);
const SOFT: Rgb = rgb(0x93A0A6);
const EDGE: Rgb = rgb(0x3C474C);
/// How wide it is, in Windows' own units, and how far its words are from its sides.
const WIDE: f32 = 452.;
const SIDE: f32 = 26.;

#[derive(Default)]
pub struct Panel {
    pub open: bool,
    /// How far out it is, from 0 to 1.
    pub out: f32,
    tall: f32,
    sheet: Sheet,
    person: Option<String>,
    asked: Option<Asked>,
    said: String,
    pub hands: Hands,
}

impl Page<'_> {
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
    /// Everybody's colour, with "their own" first.
    fn colours(&mut self, label: &str, all: Vec<(u32, bool, Hit)>) {
        self.y += 18.;
        self.text(label, Font::Regular, 16., WORDS);
        self.y += 4.;
        let each = 46.;
        let fit = (self.w / each).floor().max(1.) as usize;
        for some in all.chunks(fit) {
            for (i, (c, on, h)) in some.iter().enumerate() {
                let to = [self.x - 8. + each * i as f32, self.y, each, each];
                if self.there(each) {
                    self.spot(to[0] + each / 2., to[1] + each / 2., *c, *on, 11.);
                }
                self.hit(to, h.clone());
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
        *self = Panel { open: true, out: self.out, hands: Hands::new(now), ..Panel::default() };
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
    pub fn to(&mut self, s: Sheet) {
        self.sheet = s;
        self.person = None;
        self.hands.top();
        self.hands.focus = None;
    }
    /// Asks whether to use a set-up. Nothing's ever used without asking.
    pub fn ask(&mut self, a: Asked) {
        self.asked = Some(a);
        self.to(Sheet::Asked);
    }
    pub fn say(&mut self, t: &str) {
        self.said = t.into();
        self.to(Sheet::Said);
    }
    pub fn sheet(&self) -> Sheet {
        self.sheet
    }
    pub fn covers(&self, x: f32) -> bool {
        self.open && x >= self.hands.left
    }

    /// Draws it, and says whether it's still moving.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&mut self, c: &mut dyn Paper, size: (f32, f32), dots: f32, k: f32, look: &Look, facts: &Facts, night: f32, dt: f32) -> bool {
        self.out = ease(self.out, self.open as i32 as f32, dt, 9.);
        if self.out <= 0. {
            return false;
        }
        let wide = (WIDE * dots).min(size.0);
        let h = &mut self.hands;
        h.left = size.0 - wide;
        h.dots = dots;
        h.seen = (0., size.1 / dots);
        h.drift(self.tall, dt);

        let e = dots / k;
        let at = Place::HERE.shift(h.left + wide * (1. - soft(self.out)), 0.).scale(k, k);
        c.block(&at, [0., 0., wide / k, size.1 / k], 0., 0., Rgb::BLACK, 1.);
        let hue = rgb(look.night_colour);
        c.block(&at, [0., 0., e.max(1. / k), size.1 / k], 0., 0., blend(EDGE, hue.times(0.3), night), 0.8);
        #[rustfmt::skip]
        let mut p = Page { pull: None, c, at, e, x: SIDE, w: wide / dots - SIDE * 2., y: 24. - h.scroll, hits: vec![], focus: h.focus, seen: h.seen, night, hue, alpha: 1. };
        match (self.sheet, &self.asked) {
            (Sheet::People, _) => people(&mut p, look, &self.person),
            (Sheet::Send, _) => send(&mut p),
            (Sheet::Backups, _) => backups(&mut p, facts),
            (Sheet::PutBack(i), _) if i < facts.kept.len() => put_back(&mut p, i, &facts.kept[i].0),
            (Sheet::Asked, Some(a)) => asked(&mut p, a),
            (Sheet::Said, _) => said(&mut p, &self.said),
            _ => setup(&mut p, look, facts),
        }
        self.tall = p.y + h.scroll + 40.;
        h.hits = p.hits;
        h.drifting() || self.out != self.open as i32 as f32
    }

    /// Goes wherever something that was pressed leads, and gives back whatever has to be done by somebody else.
    pub fn then(&mut self, t: Option<Then>) -> Option<Do> {
        match t? {
            Then::Do(d) => return Some(d),
            Then::Go(Go::To(s)) => self.to(s),
            Then::Go(Go::Person(key)) => self.person = if self.person.as_ref() == Some(&key) { None } else { Some(key) },
            Then::Go(_) => {}
        }
        None
    }
    /// Goes back a page. False if it was already on the main one.
    pub fn back(&mut self) -> bool {
        let was = self.sheet;
        self.to(if matches!(was, Sheet::PutBack(_)) { Sheet::Backups } else { Sheet::Main });
        was != Sheet::Main
    }
}

fn some(one: &str) -> String {
    format!("{} {one}", if one.starts_with(['a', 'o']) { "an" } else { "a" })
}

fn setup(p: &mut Page, l: &Look, f: &Facts) {
    let demo = if f.demo { "Stop the examples" } else { "Try with examples" };
    p.row(vec![("Done".into(), true, Hit::Do(Do::Close)), (demo.into(), f.demo, Hit::Do(Do::Demo(!f.demo)))], 50., 2);
    if f.refused {
        p.head("Before you start");
        p.note("Windows isn't letting Vigil see your notifications. In the page that this opens, turn on notification access, and let desktop apps have it too. Vigil can't go online, so they stay on this laptop.");
        p.y += 12.;
        p.row(vec![("Open Windows' setting".into(), true, Hit::Do(Do::Allow))], 50., 1);
    }

    p.head("How it looks");
    p.note("Hold a finger or the mouse on the clock. Everything about it can be changed there while you watch: the scene, the numbers, the battery, colours, messages and what happens at night. Swipe across the dark for the next look.");
    p.y += 12.;
    p.row(vec![("Change it now".into(), true, Hit::Do(Do::Edit))], 50., 1);

    p.head("People");
    let one = l.world.scene().habitat.words().1;
    let known = l.who.len();
    let about = if known == 0 { "Fills in as they do".to_string() } else { format!("{known} so far. Choose which {one} they are, and more") };
    p.y -= 4.;
    p.link("Everyone who writes to you", &about, Hit::Go(Go::To(Sheet::People)));

    p.head("Your set-up");
    p.note("Take your scenes, clocks, colours, looks and people to another device, or get them from one. Vigil has no way to go online, so it makes a file and Filex carries it.");
    p.y += 12.;
    p.row(vec![("Send it".into(), false, Hit::Go(Go::To(Sheet::Send))), ("Open one".into(), false, Hit::Do(Do::Open))], 50., 2);
    let last = match f.kept.first() {
        None => "One a day, when something's changed".into(),
        Some((when, _)) => format!("The last was {when}"),
    };
    p.link("Backups", &last, Hit::Go(Go::To(Sheet::Backups)));
    p.y += 10.;
    let folder = if f.folder.is_empty() { "Also use a folder" } else { "Change folder" };
    p.row(vec![("Back up now".into(), false, Hit::Do(Do::BackUp)), (folder.into(), false, Hit::Do(Do::Folder))], 50., 2);
    p.note(&if f.folder.is_empty() { "Vigil's own backups go if you uninstall it. Ones in a folder don't.".to_string() } else { format!("Also kept in {}, one for each day.", f.folder) });

    p.head("Screen and battery");
    p.choose("Smoothness while they drift", &[("30 Hz", 30), ("60 Hz", 60), ("120 Hz", 120)], l.frames, |l, v| l.frames = v, 3);
    p.note("Lower is cooler and easier on the battery. Anything you touch is always as smooth as the screen can go, and with only the clock on it draws a few times a minute.");
    p.switch("Ease off on battery", l.ease, "No more than 60 Hz when it isn't plugged in, and 30 Hz while Windows is saving energy.", |l, v| l.ease = v == 1);
    let awake = [Awake::Always, Awake::Plugged, Awake::Never];
    let now = awake.iter().position(|a| *a == l.awake).unwrap_or(1) as i32;
    let set: Set = |l, v| l.awake = [Awake::Always, Awake::Plugged, Awake::Never][v as usize];
    p.choose("Keep the screen on", &[("Always", 0), ("When plugged in", 1), ("Never", 2)], now, set, 3);
    p.note("While Vigil keeps the screen on, the laptop doesn't lock itself either. To lock it, press Windows and L, or its power button.");
    if let Some(lux) = f.lux {
        p.note(&format!("The light sensor says that the room is at {} now.", lux.round()));
    }
    let last = if l.session.is_empty() { "After the clock has been on for a few minutes, how the battery went shows here.".into() } else { format!("Last time: {}", l.session) };
    p.note(&last);

    p.head("Opening by itself");
    p.choose("When nobody has used the laptop for", &[("Never", 0), ("5 min", 5), ("10 min", 10), ("20 min", 20)], l.idle, |l, v| l.idle = v, 4);
    p.note("Only while it's plugged in, and not during a video or a call. It closes again when you use the keyboard or the mouse. For this, Vigil starts with Windows and waits by the clock at the bottom of the screen.");

    p.head("About");
    p.note(&format!("Vigil {} for Windows. It has no way to go online, and messages are never written down. What's kept is these settings, their backups, and what belongs to which name.", f.version));
    if f.hertz > 0 {
        let speed = if f.most < f.hertz + 20 {
            format!("The screen's running at {} a second.", f.hertz)
        } else if f.boosted {
            format!("The screen rests at {} a second to save power, and Vigil asks for all {} whenever something's moving.", f.hertz, f.most)
        } else {
            format!("The screen rests at {} a second. It can do {}, but Windows didn't take any notice when Vigil asked for it.", f.hertz, f.most)
        };
        let menu = if f.smooth > 0 { format!(" The controls last slid at {} pictures a second.", f.smooth) } else { String::new() };
        p.note(&format!("{speed}{menu}"));
    }
    p.note("The typefaces are Saira and Cormorant, under the SIL Open Font License.");
}

fn send(p: &mut Page) {
    p.head("Send your set-up");
    p.note("It makes one small file in your Downloads, and shows it to you there. Drag it into Filex, then open the file on the other device.");
    p.note("It never has any messages in it. Including people adds the names of everyone who's written to you.");
    p.y += 16.;
    p.row(vec![("Send".into(), true, Hit::Do(Do::Send(true))), ("Without people".into(), false, Hit::Do(Do::Send(false))), ("Cancel".into(), false, Hit::Go(Go::To(Sheet::Main)))], 50., 3);
}

fn backups(p: &mut Page, f: &Facts) {
    p.row(vec![("Back".into(), true, Hit::Go(Go::To(Sheet::Main))), ("Back up now".into(), false, Hit::Do(Do::BackUp))], 50., 2);
    p.head("Backups");
    if f.kept.is_empty() {
        p.note("There aren't any yet. Vigil keeps one a day by itself when you've changed something.");
    } else {
        p.note("Choose one to put it back.");
    }
    for (i, (when, why)) in f.kept.iter().enumerate() {
        let mut c = when.chars();
        let when: String = c.next().into_iter().flat_map(char::to_uppercase).chain(c).collect();
        p.link(&when, why, Hit::Go(Go::To(Sheet::PutBack(i))));
    }
}

fn put_back(p: &mut Page, i: usize, when: &str) {
    p.head("Put this one back?");
    p.note(&format!("Everything goes back to how it was {when}. A copy of what's here now is kept first."));
    p.y += 16.;
    p.row(vec![("Put it back".into(), true, Hit::Do(Do::PutBack(i))), ("Cancel".into(), false, Hit::Go(Go::To(Sheet::Backups)))], 50., 2);
}

fn asked(p: &mut Page, a: &Asked) {
    let k = &a.pack;
    let laptop = k.device == "laptop";
    p.head("Use this set-up?");
    p.y += 6.;
    p.text(&format!("{}, saved {}.", if laptop { "From a laptop" } else { "From your phone" }, a.when), Font::Regular, 16., WORDS);
    if a.older {
        p.y += 6.;
        p.text("You've changed things here since then.", Font::Regular, 16., WORDS);
    }
    let mut all = vec!["scenes".to_string(), "clocks".into(), "colours".into()];
    match k.looks.len() {
        0 => {}
        1 => all.push("1 saved look".into()),
        n => all.push(format!("{n} saved looks")),
    }
    if !k.people.is_empty() {
        all.push("who's which creature".into());
    }
    let last = all.pop().unwrap_or_default();
    p.note(&format!("It brings its {} and {last}. A copy of what's here now is kept first, under Backups.", all.join(", ")));
    p.y += 16.;
    let using = |whole| Hit::Do(Do::Use(Box::new(k.clone()), whole));
    p.row(vec![("Use it".into(), true, using(false)), ("Cancel".into(), false, Hit::Do(Do::Close))], 50., 2);
    if laptop && !k.own.is_empty() {
        p.y += 8.;
        p.row(vec![("Put back everything".into(), false, using(true))], 50., 1);
        p.note("Everything also brings what's about the laptop itself, such as how bright it is and when it opens.");
    }
}

fn said(p: &mut Page, t: &str) {
    p.head("Your set-up");
    p.y += 6.;
    p.text(t, Font::Regular, 16., WORDS);
    p.y += 18.;
    p.row(vec![("OK".into(), true, Hit::Go(Go::To(Sheet::Main)))], 50., 1);
}

fn people(p: &mut Page, l: &Look, open: &Option<String>) {
    let h = l.world.scene().habitat;
    let one = h.words().1;
    p.row(vec![("Back".into(), true, Hit::Go(Go::To(Sheet::Main))), ("Forget everyone".into(), false, Hit::Tap(Rc::new(|l| l.who.clear())))], 50., 2);
    p.head("People");
    if l.who.is_empty() {
        p.note(&format!("Nobody yet. Everyone who writes to you gets {} of their own, and you can change it here.", some(one)));
    }
    let mut all: Vec<_> = l.who.iter().collect();
    all.sort_by_key(|(_, w)| w.name.to_lowercase());
    for (key, w) in all {
        let now = if w.hidden { None } else { w.get(h) };
        let says = if w.hidden { "Not shown" } else { now.map_or("Not met here yet", |k| k.about().label) };
        p.link(&w.name, says, Hit::Go(Go::Person(key.clone())));
        if open.as_ref() != Some(key) {
            continue;
        }
        let one = |f: Rc<dyn Fn(&mut Person)>| {
            let key = key.clone();
            Hit::Tap(Rc::new(move |l: &mut Look| {
                if let Some(p) = l.who.get_mut(&key) {
                    f(p);
                }
            }))
        };
        p.y += 8.;
        let kinds = l.world.kinds().into_iter();
        let mut row: Vec<_> = kinds.map(|k| (k.about().label.to_string(), now == Some(k), one(Rc::new(move |p| (p.hidden, _) = (false, p.set(k)))))).collect();
        row.push(("Don't show".into(), w.hidden, one(Rc::new(|p| p.hidden = true))));
        p.row(row, 46., 2);
        if w.hidden {
            continue;
        }
        let own = now.map_or(0xFFFFFF, |k| k.about().ink);
        let mut row = vec![(own, w.ink.is_none(), one(Rc::new(|p| p.ink = None)))];
        row.extend(CLOCK.iter().map(|c| (c.1, w.ink == Some(c.1), one(Rc::new(|p| p.ink = Some(c.1))))));
        p.colours("Colour. The first is its own", row);
        let mut three = |label: &str, says: [&str; 3], now: i32, set: fn(&mut Person, i32)| {
            p.y += 14.;
            p.text(label, Font::Regular, 16., WORDS);
            p.y += 6.;
            p.row((0..3).map(|i| (says[i as usize].to_string(), now == i - 1, one(Rc::new(move |p| set(p, i - 1))))).collect(), 46., 3);
        };
        three("How close they come", ["Far away", "As usual", "Close"], w.near, |p, v| p.near = v);
        three("How they move", ["Slowly", "As usual", "Quickly"], w.pace, |p, v| p.pace = v);
        three("Where they come from", ["The left", "Either side", "The right"], w.from, |p, v| p.from = v);
        p.y += 14.;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::swim::*;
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
        let n = p.hands.hits.iter().position(|h| which(&h.1)).expect("it's on the page");
        press(p, l, n)
    }
    fn press(p: &mut Panel, l: &Look, n: usize) -> Option<Do> {
        p.hands.scroll += p.hands.hits[n].0[1] - 300.;
        draw(p, l);
        let b = p.hands.hits[n].0;
        let (x, y) = (p.hands.left + (b[0] + b[2] / 2.) * p.hands.dots, (b[1] + b[3] / 2.) * p.hands.dots);
        p.hands.press(x, y, 1.);
        let t = p.hands.lift(l, 1.05);
        p.then(t)
    }

    #[test]
    fn everything_can_be_reached() {
        let mut l = Look::default();
        l.creature("a", "Alex");
        for who in [false, true] {
            let mut p = shown();
            p.sheet = if who { Sheet::People } else { Sheet::Main };
            p.person = who.then(|| "a".to_string());
            draw(&mut p, &l);
            assert!(p.hands.hits.len() > 14);
            for (b, h) in &p.hands.hits {
                assert!(b[0] >= 0. && b[0] + b[2] <= WIDE && b[3] >= 44., "too small or off the side: {b:?}");
                if let Hit::Set(set, v) = h {
                    assert!(matches!(change(&l, |l| set(l, *v)), Do::Look(_)));
                }
            }
        }
    }

    #[test]
    fn a_wheel_glides_instead_of_jumping() {
        let mut h = Hands::default();
        h.seen = (0., 100.);
        h.wheel(90., 1.);
        let (mut was, mut most) = (0f32, 0f32);
        for _ in 0..60 {
            h.drift(2000., 1. / 120.);
            most = most.max(h.scroll - was);
            assert!(h.scroll >= was);
            was = h.scroll;
        }
        assert!((h.scroll - 90.).abs() < 0.01 && most < 14. && !h.drifting(), "{} {most}", h.scroll);
        h.wheel(90., 2.);
        h.wheel(-30., 2.);
        for _ in 0..60 {
            h.drift(2000., 1. / 120.);
        }
        assert!((h.scroll - 60.).abs() < 0.01, "turning back stops it at once");
    }

    #[test]
    fn a_scroll_presses_nothing() {
        let l = Look::default();
        let mut p = shown();
        draw(&mut p, &l);
        let was = p.hands.scroll;
        p.hands.press(2500., 1200., 2.);
        assert!(p.hands.drag(2505., 1000., 10., &l, 2.1).is_none());
        assert!(p.hands.lift(&l, 2.2).is_none());
        draw(&mut p, &l);
        assert!((p.hands.scroll - was - 100.).abs() < 1.);
    }

    #[test]
    fn everything_about_somebody_can_be_changed() {
        let mut l = Look::default();
        l.creature("a", "Alex");
        let mut p = shown();
        draw(&mut p, &l);
        assert_eq!(None, tap(&mut p, &l, |h| matches!(h, Hit::Go(Go::To(Sheet::People)))));
        let c = draw(&mut p, &l);
        assert!(c.put.iter().any(|t| t.0 == "Alex"));
        tap(&mut p, &l, |h| matches!(h, Hit::Go(Go::Person(_))));
        draw(&mut p, &l);
        let first = p.hands.hits.iter().position(|h| matches!(h.1, Hit::Go(Go::Person(_)))).unwrap() + 1;
        let at = World::Ocean.kinds().iter().position(|k| *k == Kind::Whale).unwrap();
        // Which creature, then hidden, then its colours, how close, how fast and which side.
        for (n, right) in [
            (at, (|p| p.get(Habitat::Sea) == Some(Kind::Whale)) as fn(&Person) -> bool),
            (6, |p| p.hidden),
            (8, |p| p.ink == Some(CLOCK[0].1)),
            (16, |p| p.near == -1),
            (21, |p| p.pace == 1),
            (22, |p| p.from == -1),
        ] {
            let Some(Do::Look(n)) = press(&mut p, &l, first + n) else { panic!("{n}") };
            assert!(right(&n.who["a"]), "{:?}", n.who["a"]);
            draw(&mut p, &l);
        }
        assert!(p.back() && !p.back());
    }

    #[test]
    fn it_can_be_used_with_only_a_keyboard() {
        let l = Look::default();
        let mut p = shown();
        draw(&mut p, &l);
        for _ in 0..p.hands.hits.len() {
            p.hands.next(1, 1.);
            draw(&mut p, &l);
            let b = p.hands.hits[p.hands.focus.unwrap()].0;
            assert!(b[1] >= 0. && b[1] + b[3] <= p.hands.seen.1, "it's off the page: {b:?}");
        }
        p.hands.focus = Some(0);
        let t = p.hands.enter(&l, 1.);
        assert_eq!(Some(Do::Close), p.then(t));
    }

    fn says(c: &Nothing, what: &str) -> bool {
        c.cards.iter().any(|t| t.0.contains(what))
    }

    #[test]
    fn a_set_up_is_never_used_without_asking() {
        let l = Look::default();
        let pack = crate::kit::read(include_str!("from_phone.vigil")).unwrap();
        let mut p = shown();
        p.ask(Asked { pack: pack.clone(), when: "today at 23:40".into(), older: true });
        let c = draw(&mut p, &l);
        assert!(says(&c, "From your phone, saved today at 23:40.") && says(&c, "You've changed things here since then.") && says(&c, "2 saved looks and who's which creature"));
        assert!(!says(&c, "Put back everything"), "a phone's can't be a backup of this");
        assert_eq!(2, p.hands.hits.len());
        assert_eq!(Some(Do::Use(Box::new(pack), false)), press(&mut p, &l, 0));
        assert_eq!(Some(Do::Close), press(&mut p, &l, 1));
        let pack = crate::kit::read(&crate::kit::write(&l.kit(), "laptop", 5, false)).unwrap();
        p.ask(Asked { pack: pack.clone(), when: "yesterday at 09:00".into(), older: false });
        let c = draw(&mut p, &l);
        assert!(says(&c, "From a laptop") && says(&c, "scenes, clocks and colours. A") && !says(&c, "since then") && !says(&c, "saved look") && !says(&c, "creature"));
        assert_eq!(Some(Do::Use(Box::new(pack), true)), press(&mut p, &l, 2));
    }

    #[test]
    fn a_backup_can_be_put_back() {
        let l = Look::default();
        let mut p = shown();
        let f = Facts { kept: vec![("today at 10:00".into(), "Saved by you".into()), ("yesterday at 09:00".into(), "Every day".into())], folder: "Copies".into(), ..Facts::default() };
        let draw = |p: &mut Panel| {
            let mut c = Nothing::default();
            (0..40).for_each(|_| {
                c = Nothing::default();
                p.draw(&mut c, SIZE, 2., 2.88, &l, &f, 0., 0.05);
            });
            c
        };
        let c = draw(&mut p);
        assert!(says(&c, "The last was today at 10:00") && says(&c, "Also kept in Copies"));
        p.to(Sheet::Backups);
        assert!(says(&draw(&mut p), "Yesterday at 09:00"));
        p.to(Sheet::PutBack(1));
        assert!(says(&draw(&mut p), "how it was yesterday at 09:00"));
        assert!(matches!(&p.hands.hits[0].1, Hit::Do(Do::PutBack(1))));
        assert!(p.back() && p.sheet() == Sheet::Backups && p.back() && p.sheet() == Sheet::Main && !p.back());
        // If they've been cleared away meanwhile, it's only the main page.
        p.to(Sheet::PutBack(7));
        assert!(says(&draw(&mut p), "How it looks"));
    }

    #[test]
    fn every_page_fits() {
        let l = Look::default();
        for s in [Sheet::Send, Sheet::Backups, Sheet::Said] {
            let mut p = shown();
            p.say("Vigil couldn't keep a copy of what's here now, so it hasn't changed anything. The laptop may be full.");
            p.to(s);
            draw(&mut p, &l);
            assert!(!p.hands.hits.is_empty() && p.hands.hits.iter().all(|(b, _)| b[0] >= 0. && b[0] + b[2] <= WIDE && b[3] >= 44.));
        }
    }
}
