//! The scenes, who lives in them, and how each of them moves. This follows Swim.kt in the phone's version, on a stage
//! with a laptop's shape.

use crate::geom::*;

/// The stage is this tall in its own units, and about 1000 wide on a 16:10 screen. The phone's is 400 by 880, so
/// everything here has more dark above and below it, rather than being stretched.
pub const TALL: f32 = 625.;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Habitat {
    Sea,
    Space,
    Wood,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum World {
    Ocean,
    Deep,
    Orbit,
    Hole,
    Forest,
}

/// [paths] are how high up things cross, with the best first. The last two are further away, and the very last passes
/// behind the time. [clock] is where the time goes and how big.
pub struct Scene {
    pub id: &'static str,
    pub label: &'static str,
    pub habitat: Habitat,
    /// The last of these is the one that it rests on.
    pub colours: &'static [u32],
    pub paths: &'static [f32],
    pub clock: (f32, f32),
}

impl World {
    pub const ALL: [World; 5] = [World::Ocean, World::Deep, World::Orbit, World::Hole, World::Forest];
    pub fn scene(self) -> &'static Scene {
        match self {
            World::Ocean => &Scene { id: "ocean", label: "Ocean", habitat: Habitat::Sea, colours: &[0x9A63FF, 0x3F86FF, 0x2FDFE4], paths: &[452., 372., 96., 532., 236.], clock: (250., 188.) },
            World::Deep => &Scene { id: "deep", label: "Deep space", habitat: Habitat::Space, colours: &[0xFF9A5C, 0xC66BFF, 0x6F92FF], paths: &[456., 376., 92., 534., 236.], clock: (250., 188.) },
            World::Orbit => &Scene { id: "orbit", label: "Planetrise", habitat: Habitat::Space, colours: &[0xFFAE5C, 0x4FA8FF], paths: &[372., 84., 300., 204.], clock: (216., 188.) },
            World::Hole => &Scene { id: "hole", label: "Event horizon", habitat: Habitat::Space, colours: &[0xB185FF, 0xFF6F4A, 0xFFA94F], paths: &[528., 88., 312.], clock: (250., 94.) },
            World::Forest => &Scene { id: "forest", label: "Forest", habitat: Habitat::Wood, colours: &[0xFFB054, 0x8FD66A, 0xBFD3E6], paths: &[465.], clock: (262., 188.) },
        }
    }
    pub fn of(id: &str) -> Option<World> {
        World::ALL.into_iter().find(|w| w.scene().id == id)
    }
    pub fn kinds(self) -> Vec<Kind> {
        Kind::ALL.into_iter().filter(|k| k.about().habitat == self.scene().habitat).collect()
    }
    /// The black hole has the time inside it, so there it's small and never moves over for anyone.
    pub fn hole(self) -> bool {
        self == World::Hole
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub enum Kind {
    Jelly,
    Whale,
    Angler,
    Turtle,
    Manta,
    Squid,
    Astronaut,
    Station,
    Ringed,
    Probe,
    Comet,
    Galaxy,
    Fox,
    Owl,
    Wolf,
    Lynx,
    Stag,
    Other,
}

/// [back], [front], [up] and [down] are how far each drawing reaches from its middle, facing right. [turns] is whether it
/// faces the way it's going, and [eyes] is how high an animal's eyes are.
pub struct About {
    pub id: &'static str,
    pub label: &'static str,
    pub habitat: Habitat,
    pub back: f32,
    pub front: f32,
    pub up: f32,
    pub down: f32,
    pub size: f32,
    pub tag: f32,
    pub ink: u32,
    pub turns: bool,
    pub eyes: f32,
}

#[rustfmt::skip]
macro_rules! about {
    ($id:literal, $label:literal, $h:ident, $back:literal, $front:literal, $up:literal, $down:literal, $size:literal, $tag:literal, $ink:literal, $turns:literal, $eyes:literal) => {
        &About { id: $id, label: $label, habitat: Habitat::$h, back: $back, front: $front, up: $up, down: $down, size: $size, tag: $tag, ink: $ink, turns: $turns, eyes: $eyes }
    };
}

impl Kind {
    #[rustfmt::skip]
    pub const ALL: [Kind; 18] = [
        Kind::Jelly, Kind::Whale, Kind::Angler, Kind::Turtle, Kind::Manta, Kind::Squid,
        Kind::Astronaut, Kind::Station, Kind::Ringed, Kind::Probe, Kind::Comet, Kind::Galaxy,
        Kind::Fox, Kind::Owl, Kind::Wolf, Kind::Lynx, Kind::Stag, Kind::Other,
    ];

    #[rustfmt::skip]
    pub fn about(self) -> &'static About {
        match self {
            Kind::Jelly => about!("jelly", "Jellyfish", Sea, 52., 52., 46., 114., 0.92, -58., 0xD6B2FF, true, 0.),
            Kind::Whale => about!("whale", "Humpback whale", Sea, 140., 118., 30., 64., 0.95, 62., 0xB6DBFF, true, 0.),
            Kind::Angler => about!("angler", "Anglerfish", Sea, 100., 97., 77., 58., 0.8, 60., 0xFFCC5B, true, 0.),
            Kind::Turtle => about!("turtle", "Sea turtle", Sea, 62., 80., 78., 72., 0.72, 56., 0xABFFD4, true, 0.),
            Kind::Manta => about!("manta", "Manta ray", Sea, 143., 76., 83., 65., 0.7, 56., 0x8EE6FF, true, 0.),
            Kind::Squid => about!("squid", "Giant squid", Sea, 203., 117., 38., 38., 0.68, 38., 0xFFAC8B, true, 0.),

            Kind::Astronaut => about!("astronaut", "Astronaut", Space, 92., 60., 62., 84., 0.62, 66., 0xFFC263, false, 0.),
            Kind::Station => about!("station", "Derelict station", Space, 86., 86., 64., 54., 0.82, 58., 0xFFCE72, false, 0.),
            Kind::Ringed => about!("ringed", "Ringed planet", Space, 102., 102., 48., 48., 0.8, 56., 0xFFDA9E, false, 0.),
            Kind::Probe => about!("probe", "Lost probe", Space, 100., 100., 76., 92., 0.64, 70., 0xFF8A68, false, 0.),
            Kind::Comet => about!("comet", "Comet", Space, 236., 14., 26., 66., 0.66, 36., 0xBDF1FF, true, 0.),
            Kind::Galaxy => about!("galaxy", "Far galaxy", Space, 96., 96., 56., 56., 0.62, 48., 0xFFD5A6, false, 0.),

            Kind::Fox => about!("fox", "Fox", Wood, 44., 44., 24., 24., 0.78, 20., 0xFFA64A, false, 483.),
            Kind::Owl => about!("owl", "Eagle owl", Wood, 50., 50., 34., 24., 0.58, 21., 0xFFB02E, false, 487.),
            Kind::Wolf => about!("wolf", "Wolf", Wood, 44., 44., 28., 20., 0.80, 20., 0xF6E08A, false, 455.),
            Kind::Lynx => about!("lynx", "Lynx", Wood, 46., 46., 28., 26., 0.74, 20., 0xB8F07A, false, 471.),
            Kind::Stag => about!("stag", "Stag", Wood, 52., 52., 34., 20., 0.53, 20., 0x86F0DC, false, 433.),
            Kind::Other => about!("other", "Something else", Wood, 38., 38., 18., 18., 0.46, 19., 0xD8ECFA, false, 427.),
        }
    }
    pub fn of(id: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| k.about().id == id)
    }
    pub fn wood(self) -> bool {
        self.about().habitat == Habitat::Wood
    }
    /// Further back in the trees than the rest.
    pub fn behind(self) -> bool {
        matches!(self, Kind::Stag | Kind::Other)
    }
    /// Never seen to walk. It shuts its eyes in one place and opens them in another.
    pub fn still(self) -> bool {
        matches!(self, Kind::Owl | Kind::Other)
    }
}

/// How tightly a jellyfish's bell is squeezed, from 0 to 1.
pub fn squeeze(t: f32) -> f32 {
    (((t * 1.3).sin() + 1.) / 2.).powf(1.6)
}

/// A squid's jet: a sudden squeeze, then a slow refill.
pub const JET: f32 = 5.4;
pub fn jet(t: f32) -> f32 {
    let c = (t / JET).rem_euclid(1.);
    if c < 0.1 {
        c / 0.1
    } else {
        unit(1. - (c - 0.1) / 0.55).powf(1.5)
    }
}

/// Keeps every light on the move, so that no part of the screen wears out before the rest. It goes from side to side and
/// up and down at two paces that don't divide into each other, so it takes a fortnight to come back to the same place. It
/// spends as long in the middle as at the ends, and it never goes far enough in a minute for you to see it.
pub mod roam {
    const ACROSS: i64 = 193;
    const DOWN: i64 = 109;
    fn there(minute: f64, of: i64) -> f32 {
        (4. * ((minute.rem_euclid(of as f64)) / of as f64 - 0.5).abs() - 1.) as f32
    }
    /// How far the time goes each way. There's more room to wander around the big numbers than inside the black hole.
    pub fn reach(hole: bool) -> (f32, f32) {
        if hole {
            (62., 34.)
        } else {
            (88., 46.)
        }
    }
    /// From -1 to 1.
    pub fn x(minute: f64) -> f32 {
        there(minute, ACROSS)
    }
    pub fn y(minute: f64) -> f32 {
        there(minute, DOWN)
    }
    /// Which way round to hang a picture that's always brighter on one side. It changes from one day to the next.
    pub fn flipped(minute: i64) -> bool {
        (minute / 1440).rem_euclid(2) == 1
    }
    /// All of it repeats after this many minutes.
    pub const ROUND: i64 = ACROSS * DOWN;
}

/// The gaps between the trees, which are where animals stop to look at you.
pub mod trees {
    /// Measured by art/gaps.py from the painted trees, from the middle of the picture, in front of each row of animals.
    const NEAR: [f32; 7] = [-350., -235., -99., 12., 154., 277., 388.];
    const FAR: [f32; 5] = [-343., -234., -95., 3., 158.];
    /// The picture is this wide, and the trees can go this far each way before you'd see where it ends.
    pub const PAINTED: f32 = 1200.;
    pub fn room(wide: f32) -> f32 {
        ((PAINTED - wide) / 2. - 1.).clamp(0., 48.)
    }
    fn row(behind: bool) -> &'static [f32] {
        if behind {
            &FAR
        } else {
            &NEAR
        }
    }
    /// How wide a name can be and still be read in any of the gaps.
    pub fn fits(behind: bool) -> f32 {
        if behind {
            44.
        } else {
            47.
        }
    }
    /// [moved] is how far the trees themselves have gone.
    pub fn gaps(wide: f32, behind: bool, moved: f32) -> Vec<f32> {
        row(behind).iter().map(|g| g + wide / 2. + moved).filter(|g| (40. ..=wide - 40.).contains(g)).collect()
    }
    /// Which gap this is in the middle of.
    pub fn gap(x: f32, wide: f32, behind: bool, moved: f32) -> Option<usize> {
        row(behind).iter().position(|g| (g + wide / 2. + moved - x).abs() < 4. && x > 40. && x < wide - 40.)
    }
}

/// What the others need to know about one of them, to keep out of its way.
#[derive(Clone, Copy)]
pub struct Seen {
    pub id: u64,
    pub kind: Kind,
    pub x: f32,
    pub path: f32,
    pub dir: i32,
}

/// One of them, on its way across. Each moves in its own manner until it's completely off the screen, then comes back
/// from the other side, on whichever path is clearest.
pub struct Swimmer {
    pub id: u64,
    pub kind: Kind,
    world: World,
    wide: f32,
    /// How much screen there is above the stage, and below it.
    spare: f32,
    luck: Luck,
    pub x: f32,
    pub y: f32,
    pub dir: i32,
    /// Nose up or down, or how far it has tumbled, in degrees.
    pub pitch: f32,
    /// Its own clock, which every stroke follows.
    pub t: f32,
    /// 1 is near. Smaller is further away, for paths that pass behind the time.
    pub near: f32,
    pub laps: i32,
    pub size: f32,
    path: f32,
    hurry: f32,
    phase: f32,

    // Only for the forest: how far the trees have moved, how far shut its eyes are, where they're looking, and how wide.
    trees: f32,
    pub shut: f32,
    pub look_x: f32,
    pub look_y: f32,
    pub wide_eyed: f32,
    pace: f32,
    staring: f32,
    left: f32,
    blink_in: f32,
    blink: f32,
    to_x: f32,
    to_y: f32,
    look_in: f32,
    lean: f32,
    to_lean: f32,
    hiding: f32,
    caught: f32,
    dash: f32,
    last: Option<usize>,
    watchful: bool,
}

impl Swimmer {
    pub fn new(id: u64, kind: Kind, world: World, wide: f32, spare: f32, seed: u64) -> Swimmer {
        let mut luck = Luck::new(seed);
        let (t, phase, blink_in) = (luck.next() * 30., luck.next() * TAU, 1. + luck.next() * 4.);
        #[rustfmt::skip]
        let s = Swimmer {
            id, kind, world, wide, spare, luck, x: 0., y: 0., dir: 1, pitch: 0., t, near: 1., laps: 0, size: kind.about().size, path: 0., hurry: 0., phase,
            trees: 0., shut: 0., look_x: 0., look_y: 0., wide_eyed: 0.4, pace: 0., staring: 0., left: 0., blink_in, blink: -1., to_x: 0., to_y: 0., look_in: 0.,
            lean: 0., to_lean: 0., hiding: 0., caught: 0., dash: 0., last: None, watchful: false,
        };
        s
    }

    pub fn seen(&self) -> Seen {
        Seen { id: self.id, kind: self.kind, x: self.x, path: self.path, dir: self.dir }
    }

    /// The trees have moved. Whoever's among them goes along.
    pub fn trees(&mut self, moved: f32) {
        if self.kind.wood() {
            self.x += moved - self.trees;
        }
        self.trees = moved;
    }

    /// Comes in from the edge, quickly at first so that you notice.
    pub fn arrive(&mut self, others: &[Seen]) {
        self.choose(others);
        self.start(others);
        self.hurry = 1.;
        if self.kind.still() {
            self.shut = 1.;
            self.hiding = 0.3;
        }
    }

    /// Already on its way across, for when the clock has only just opened.
    pub fn scatter(&mut self, others: &[Seen], share: f32) {
        self.choose(others);
        if self.kind == Kind::Jelly {
            self.x = self.path;
            self.y = lerp(TALL - 90., 90., share);
        } else {
            self.x = lerp(self.wide * 0.12, self.wide * 0.88, if self.dir > 0 { share } else { 1. - share });
            self.y = self.path;
        }
        if self.kind.wood() {
            self.perch(others, Some(share));
        }
        self.staring = 1. + self.luck.next() * 4.;
        self.go(0.);
    }

    fn choose(&mut self, others: &[Seen]) {
        let a = self.kind.about();
        if self.kind == Kind::Jelly {
            let ways = [0.1, 0.9, 0.24, 0.76].map(|k| k * self.wide);
            let mut best = f32::MAX;
            for (i, w) in ways.into_iter().enumerate() {
                let busy = others.iter().filter(|o| o.id != self.id && o.kind == self.kind && (o.path - w).abs() < 60.).count();
                let cost = busy as f32 * 10. + i as f32 + self.luck.next() * 1.8;
                if cost < best {
                    best = cost;
                    self.path = w;
                }
            }
            self.near = 1.;
            self.dir = if self.path > self.wide / 2. { -1 } else { 1 };
            self.size = a.size;
            return;
        }
        let one = [a.eyes];
        let ways: &[f32] = if self.kind.wood() { &one } else { self.world.scene().paths };
        let (mut best, mut i) = (f32::MAX, 0);
        for (n, w) in ways.iter().enumerate() {
            let busy = others.iter().filter(|o| o.id != self.id && o.kind != Kind::Jelly && (o.path - w).abs() < 30.).count();
            let cost = busy as f32 * 10. + n as f32 * 2. + self.luck.next() * 2.;
            if cost < best {
                best = cost;
                i = n;
            }
        }
        self.path = ways[i] + if self.kind.wood() { self.luck.next() * 6. - 3. } else { self.luck.next() * 14. - 7. };
        self.near = match self.world {
            World::Hole => 0.8,
            World::Forest => 1.,
            _ if i == ways.len() - 1 => 0.74,
            _ if i == ways.len() - 2 => 0.86,
            _ => 1.,
        };
        self.size = a.size * self.near;
        if self.laps == 0 {
            let right = others.iter().filter(|o| o.dir > 0).count();
            let left = others.len() - right;
            self.dir = if right > left || others.is_empty() && self.luck.next() < 0.5 { -1 } else { 1 };
        }
    }

    fn start(&mut self, others: &[Seen]) {
        let a = self.kind.about();
        match self.kind {
            Kind::Jelly => {
                self.x = self.path;
                self.y = TALL + self.spare + a.up * self.size + 4.;
            }
            Kind::Owl | Kind::Other => {
                self.y = self.path;
                self.perch(others, None);
            }
            _ => {
                self.last = None;
                self.x = if self.dir > 0 { -a.front * self.size - 4. } else { self.wide + a.front * self.size + 4. };
                self.y = self.path;
            }
        }
        self.go(0.);
    }

    /// Picks a gap where there's nobody else, near [share] of the way across if that matters.
    fn perch(&mut self, others: &[Seen], share: Option<f32>) {
        let was = self.x;
        let behind = self.kind.behind();
        let mut best = f32::MAX;
        for at in trees::gaps(self.wide, behind, self.trees) {
            if share.is_none() && (at - was).abs() <= 60. {
                continue;
            }
            let near = others.iter().filter(|o| o.id != self.id && (o.x - at).abs() <= 62.);
            let busy: f32 = near.map(|o| if o.kind.behind() == behind { 5000. } else { 1000. }).sum();
            let cost = busy + share.map_or_else(|| self.luck.next() * 400., |s| (at - s * self.wide).abs());
            if cost < best {
                best = cost;
                self.x = at;
            }
        }
        self.y = self.path;
        self.last = trees::gap(self.x, self.wide, behind, self.trees);
        self.left = if self.kind == Kind::Other { 34. } else { 22. } + self.luck.next() * 26.;
    }

    /// True once there's nothing of it left on the screen.
    pub fn gone(&self) -> bool {
        let a = self.kind.about();
        match self.kind {
            Kind::Jelly => self.y < -self.spare - a.down * self.size - 4.,
            Kind::Owl | Kind::Other => false,
            _ if self.dir > 0 => self.x > self.wide + a.back * self.size + 4.,
            _ => self.x < -a.back * self.size - 4.,
        }
    }

    pub fn step(&mut self, dt: f32, speed: f32, others: &[Seen]) {
        self.t += dt * lerp(1., speed, 0.5);
        let a = self.kind.about();
        let inside = match self.kind {
            Kind::Jelly => self.y < TALL + self.spare - a.down * self.size * 0.55,
            Kind::Owl | Kind::Other => true,
            _ if self.dir > 0 => self.x > a.front * self.size * 0.8 + 12.,
            _ => self.x < self.wide - a.front * self.size * 0.8 - 12.,
        };
        if inside {
            self.hurry = (self.hurry - dt * 0.55).max(0.);
        }
        if self.kind.wood() {
            self.live(dt, others);
        }
        self.go(dt * speed);
        // Even the slowest of them comes in briskly, so that you notice.
        if self.kind == Kind::Jelly {
            self.y -= dt * 42. * self.hurry;
        } else if !self.kind.still() {
            self.x += self.dir as f32 * dt * 58. * self.hurry;
        }
        if self.gone() {
            self.laps += 1;
            self.choose(others);
            self.start(others);
        }
    }

    /// Turns to face the way it's being sent.
    pub fn face(&mut self, way: i32) {
        self.dir = way;
    }

    /// Keeps breathing and blinking, but stays where it is.
    pub fn idle(&mut self, dt: f32) {
        self.t += dt * 0.8;
        if self.kind.wood() {
            self.eyes(dt);
            self.caught = 1.;
        }
    }

    /// Looks at something, such as your finger.
    pub fn watch(&mut self, px: f32, py: f32) {
        self.to_x = ((px - self.x) / 160.).clamp(-1., 1.);
        self.to_y = ((py - self.y) / 120.).clamp(-1., 1.);
        self.look_in = 1.6;
        self.caught = 1.;
    }

    /// How animals behave when they think you haven't seen them.
    fn live(&mut self, dt: f32, others: &[Seen]) {
        self.eyes(dt);
        if self.kind.still() {
            self.left -= dt;
            if self.left < 0. && self.hiding == 0. {
                self.hiding = 0.01;
            }
            if self.hiding > 0. {
                self.hiding += dt;
                if self.hiding > 0.8 && self.left < 0. {
                    self.laps += 1;
                    self.perch(others, None);
                }
                if self.hiding > 2.2 {
                    self.hiding = 0.;
                }
            }
            return;
        }
        self.staring -= dt;
        self.dash = (self.dash - dt).max(0.);
        let walk = match self.kind {
            Kind::Fox => 20.,
            Kind::Wolf => 15.,
            Kind::Lynx => 12.,
            _ => 8.,
        };
        // They only stop where there's nothing in the way, and not where somebody else already has.
        let at = trees::gap(self.x + self.dir as f32 * self.pace * 0.3, self.wide, self.kind.behind(), self.trees);
        if at.is_some() && at != self.last {
            self.last = at;
            let free = !others.iter().any(|o| o.id != self.id && o.kind.behind() == self.kind.behind() && (o.x - self.x).abs() < 50.);
            if self.luck.next() < 0.8 && free {
                self.staring = if self.kind == Kind::Stag { 6. } else { 3. } + self.luck.next() * 6.;
                self.watchful = true;
            }
        }
        // A lynx creeps, then all at once it doesn't.
        if self.watchful && self.staring < 0. {
            self.watchful = false;
            if self.kind == Kind::Lynx && self.luck.next() < 0.5 {
                self.dash = 0.8;
            }
        }
        let want = if self.dash > 0. {
            58.
        } else if self.staring > 0. {
            0.
        } else {
            walk
        };
        self.pace += (want - self.pace) * (dt * if self.dash > 0. { 7. } else { 3.3 }).min(1.);
    }

    fn eyes(&mut self, dt: f32) {
        self.blink_in -= dt;
        if self.blink_in < 0. && self.blink < 0. {
            self.blink = 0.;
            let every = match self.kind {
                Kind::Other => 14.,
                Kind::Owl => 5.,
                _ => 3.,
            };
            self.blink_in = every + self.luck.next() * 5.;
            if self.luck.next() < 0.22 && self.kind != Kind::Other {
                self.blink_in = 0.22;
            }
        }
        let long = match self.kind {
            Kind::Other => 1.5,
            Kind::Owl => 0.55,
            _ => 0.24,
        };
        if self.blink >= 0. {
            self.blink += dt / long;
            if self.blink > 1. {
                self.blink = -1.;
            }
        }
        let closing = if self.hiding > 0. { unit((self.hiding * 2.6).min((2.2 - self.hiding) * 2.2)) } else { 0. };
        self.shut = closing.max(if self.blink < 0. { 0. } else { (self.blink * PI).sin().max(0.).powf(0.6) });
        self.look_in -= dt;
        if self.look_in < 0. {
            self.look_in = 1.2 + self.luck.next() * 3.5;
            if self.staring > 0. && self.luck.next() < 0.55 || self.kind == Kind::Other {
                self.to_x = 0.;
                self.to_y = 0.;
            } else {
                self.to_x = (self.luck.next() * 1.4 - 0.7 + self.dir as f32 * if self.pace > 4. { 0.5 } else { 0. }).clamp(-1., 1.);
                self.to_y = self.luck.next() * 0.7 - 0.35;
            }
            if self.luck.next() < 0.4 {
                self.to_lean = (self.luck.next() * 2. - 1.) * if self.kind == Kind::Owl { 30. } else { 5. };
            }
        }
        let quick = (dt * 9.).min(1.);
        self.look_x += (self.to_x - self.look_x) * quick;
        self.look_y += (self.to_y - self.look_y) * quick;
        self.lean += (self.to_lean - self.lean) * (dt * 1.8).min(1.);
        self.caught = (self.caught - dt * 0.25).max(0.);
        let want = lerp(0.36 + 0.10 * (self.t * 0.37 + self.phase).sin(), 1., self.caught);
        self.wide_eyed += (want - self.wide_eyed) * (dt * 4.).min(1.);
    }

    /// Where each goes in [dt] seconds, and how. Speeds are in units a second.
    fn go(&mut self, dt: f32) {
        let (t, path) = (self.t, self.path);
        let s = t + self.phase;
        let sin = |every: f32| (s * TAU / every).sin();
        let cos = |every: f32| (s * TAU / every).cos();
        let slope = |vy: f32, vx: f32| vy.atan2(vx).to_degrees();
        let forward;
        match self.kind {
            // Long, heavy swells, pushed along by its tail.
            Kind::Whale => {
                forward = 9. * (1. + 0.14 * (t * 0.75 + 1.).sin());
                self.y = path + 11. * sin(27.);
                self.pitch = slope(11. * TAU / 27. * cos(27.), forward) * 0.55;
            }
            // Flies, banking up and down on each long glide.
            Kind::Manta => {
                forward = 13. * (1. + 0.22 * (t * 0.95 + 0.8).sin());
                self.y = path + 20. * sin(21.);
                self.pitch = slope(20. * TAU / 21. * cos(21.), forward) * 0.6;
            }
            // A surge with every stroke, then a glide.
            Kind::Turtle => {
                forward = 7. * (1. + 0.75 * (t * 1.15 + 0.5).cos());
                self.y = path + 8. * sin(17.);
                self.pitch = 5. * cos(17.) + 2. * (t * 1.15).sin();
            }
            // Shoots forward on each jet, then coasts until it's nearly stopped.
            Kind::Squid => {
                let c = (t / JET).rem_euclid(1.);
                forward = 3.5 + 40. * unit(c / 0.06) * (-c * 4.6).exp();
                self.y = path + 9. * sin(23.);
                self.pitch = 4. * cos(23.);
            }
            // Mostly waits. Now and then it moves on a little.
            Kind::Angler => {
                forward = 1.2 + 9. * sin(31.).max(0.).powi(2);
                self.y = path + 6. * sin(19.) + 1.5 * (t * 0.9).sin();
                self.pitch = 3. * sin(24.);
            }
            // Climbs on every squeeze and sinks a little in between.
            Kind::Jelly => {
                let push = (squeeze(t) - squeeze(t - 0.35)).max(0.) * 2.6;
                self.y -= dt * (24. * push + 1.4);
                self.x = path + 13. * sin(34.);
                self.pitch = 5. * cos(34.) * self.dir as f32;
                return;
            }

            // Nothing in space pushes itself along. Each keeps whatever drift and spin it was left with.
            Kind::Comet => {
                forward = 19.;
                self.y = path + 16. * (self.x / self.wide - 0.5) * self.dir as f32;
                self.pitch = slope(16. / self.wide * 19., 19.);
            }
            Kind::Ringed => {
                forward = 4.;
                self.y = path + 5. * sin(70.);
                self.pitch = 2. * sin(90.);
            }
            Kind::Station => {
                forward = 4.6;
                self.y = path + 5. * sin(60.);
                self.pitch = 7. * sin(75.);
            }
            Kind::Probe => {
                forward = 6.;
                self.y = path + 5. * sin(50.);
                self.pitch = (s * 1.7).rem_euclid(360.);
            }
            Kind::Astronaut => {
                forward = 4.8;
                self.y = path + 7. * sin(44.);
                self.pitch = (-s * 2.3).rem_euclid(360.);
            }
            Kind::Galaxy => {
                forward = 3.4;
                self.y = path + 3. * sin(80.);
                self.pitch = 0.;
            }

            // A trot, a prowl, a stalk or a slow walk, with a bob to each step.
            Kind::Fox => {
                forward = self.pace;
                self.y = path + 1.8 * (t * 5.2).sin().abs() * unit(self.pace / 16.);
                self.pitch = self.lean + 1.5 * (t * 5.2).sin() * unit(self.pace / 16.);
            }
            Kind::Wolf => {
                forward = self.pace;
                self.y = path + 2. * (t * 3.1).sin() * unit(self.pace / 12.) + 1.2 * (s * 0.5).sin();
                self.pitch = self.lean + (t * 1.55).sin() * unit(self.pace / 12.);
            }
            Kind::Lynx => {
                forward = self.pace;
                self.y = path + 1.4 * (t * 2.6).sin() * unit(self.pace / 10.) - 3. * unit((self.pace - 16.) / 40.);
                self.pitch = self.lean;
            }
            Kind::Stag => {
                forward = self.pace;
                self.y = path + 3. * (t * 1.9).sin() * unit(self.pace / 7.) + 2. * (s * 0.4).sin();
                self.pitch = self.lean * 0.8;
            }
            Kind::Owl => {
                self.y = path + 0.8 * (s * 0.8).sin();
                self.pitch = self.lean;
                return;
            }
            Kind::Other => {
                self.y = path + 1.5 * sin(38.);
                self.pitch = 4. * sin(55.);
                return;
            }
        }
        self.x += self.dir as f32 * forward * dt;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    const WIDE: f32 = 1000.;

    fn world(k: Kind) -> World {
        World::ALL.into_iter().find(|w| w.scene().habitat == k.about().habitat).unwrap()
    }
    fn new(kind: Kind, world: World, seed: u64) -> Swimmer {
        Swimmer::new(seed + 1, kind, world, WIDE, 0., seed)
    }

    #[test]
    fn everyone_leaves_one_side_and_comes_back_on_the_other() {
        for kind in Kind::ALL.into_iter().filter(|k| !k.still()) {
            let mut one = new(kind, world(kind), 4);
            one.arrive(&[]);
            let (mut before, first) = ((one.x, one.y), one.dir);
            let (mut time, mut last, mut fastest) = (0., 0., 0f32);
            let mut crossings = vec![];
            while crossings.len() < 3 {
                let me = [one.seen()];
                one.step(0.05, 1., &me);
                time += 0.05;
                assert!(time < 3000., "{kind:?} never came back");
                if one.laps as usize > crossings.len() {
                    crossings.push(time - last);
                    last = time;
                    if kind == Kind::Jelly {
                        assert!(before.1 < 0. && one.y > TALL);
                    } else {
                        assert_eq!(first, one.dir);
                        assert!(if first > 0 { before.0 > WIDE && one.x < 0. } else { before.0 < 0. && one.x > WIDE });
                    }
                } else if !crossings.is_empty() {
                    fastest = fastest.max((one.x - before.0).abs() / 0.05).max((one.y - before.1).abs() / 0.05);
                }
                before = (one.x, one.y);
            }
            println!("{:<9} crosses in {:.0} s, at most {fastest:.0} units a second", kind.about().id, crossings[1]);
            assert!((45. ..460.).contains(&crossings[1]), "{kind:?} isn't slow: {}", crossings[1]);
            assert!(fastest < 70., "{kind:?} jumps: {fastest}");
        }
    }

    #[test]
    fn a_new_one_is_on_screen_within_seconds() {
        for world in World::ALL {
            for kind in world.kinds() {
                for seed in 1..=20 {
                    let mut one = new(kind, world, seed);
                    one.arrive(&[]);
                    for _ in 0..140 {
                        let me = [one.seen()];
                        one.step(0.05, 1., &me);
                    }
                    assert!((0. ..WIDE).contains(&one.x) && (0. ..TALL).contains(&one.y), "{kind:?} hasn't come in: {} {}", one.x, one.y);
                }
            }
        }
    }

    #[test]
    fn they_keep_out_of_each_others_way() {
        for world in [World::Ocean, World::Deep] {
            let mut all: Vec<Seen> = vec![];
            for (n, kind) in world.kinds().into_iter().enumerate() {
                let mut one = new(kind, world, n as u64);
                one.arrive(&all);
                all.push(one.seen());
            }
            let mut paths: Vec<f32> = all.iter().filter(|o| o.kind != Kind::Jelly).map(|o| o.path).collect();
            paths.sort_by(f32::total_cmp);
            assert!(paths.windows(2).filter(|p| p[1] - p[0] < 25.).count() <= 1, "too close: {paths:?}");
        }
    }

    #[test]
    fn animals_stop_where_you_can_see_them() {
        for kind in World::Forest.kinds() {
            for seed in 1..=6 {
                let mut one = new(kind, World::Forest, seed);
                one.scatter(&[], 0.5);
                let gaps = trees::gaps(WIDE, kind.behind(), 0.);
                let (mut still, mut unseen, mut blinks, mut was, mut x) = (0, 0, 0, 0f32, one.x);
                let mut seen = BTreeSet::new();
                for _ in 0..20 * 240 {
                    let me = [one.seen()];
                    one.step(0.05, 1., &me);
                    if (one.x - x).abs() < 0.02 {
                        still += 1;
                        let off = gaps.iter().map(|g| (g - one.x).abs()).fold(f32::MAX, f32::min);
                        if off > 9. && one.x > 0. && one.x < WIDE {
                            unseen += 1;
                        }
                        seen.insert(one.x as i32 / 20);
                    }
                    x = one.x;
                    if one.shut > 0.5 && was <= 0.5 {
                        blinks += 1;
                    }
                    was = one.shut;
                }
                assert!(still > 400, "{kind:?} never stops to look");
                assert!(unseen < still / 20, "{kind:?} stops behind trees: {unseen} of {still}");
                assert!(seen.len() >= 3, "{kind:?} stays put");
                assert!((10..=140).contains(&blinks), "{kind:?} blinks {blinks} times in 4 minutes");
                assert!((400. ..510.).contains(&one.y), "{kind:?} isn't near the ground: {}", one.y);
            }
        }
    }

    #[test]
    fn some_are_never_seen_to_move() {
        for kind in Kind::ALL.into_iter().filter(|k| k.still()) {
            let mut one = new(kind, World::Forest, 2);
            one.scatter(&[], 0.5);
            let mut places = BTreeSet::new();
            let mut x = one.x;
            for _ in 0..20 * 400 {
                let me = [one.seen()];
                one.step(0.05, 1., &me);
                if (one.x - x).abs() > 1. {
                    assert!(one.shut > 0.95, "{kind:?} moved with its eyes open");
                    places.insert(one.x as i32);
                }
                x = one.x;
            }
            assert!(places.len() >= 3, "{kind:?} is only in {} places", places.len());
        }
    }

    #[test]
    fn two_animals_dont_stand_in_the_same_place() {
        let mut all: Vec<Seen> = vec![];
        for (n, kind) in World::Forest.kinds().into_iter().enumerate() {
            let mut one = new(kind, World::Forest, n as u64);
            one.scatter(&all, all.len() as f32 / 6.);
            all.push(one.seen());
        }
        for a in &all {
            for b in &all {
                assert!(a.id == b.id || a.kind.behind() != b.kind.behind() || (a.x - b.x).abs() > 50., "{:?} and {:?} start together", a.kind, b.kind);
            }
        }
    }

    #[test]
    fn every_scene_has_six_kinds_and_every_kind_has_a_scene() {
        for w in World::ALL {
            assert_eq!(6, w.kinds().len());
            assert_eq!(Some(w), World::of(w.scene().id));
        }
        for k in Kind::ALL {
            assert_eq!(Some(k), Kind::of(k.about().id));
        }
    }

    #[test]
    fn the_time_wanders_evenly_and_too_slowly_to_see() {
        let start = 29_700_000i64;
        for hole in [false, true] {
            let (rx, ry) = roam::reach(hole);
            let (mut across, mut down) = ([0i64; 10], [0i64; 10]);
            for m in start..start + roam::ROUND {
                let (a, b) = (m as f64, m as f64 + 1.);
                assert!((roam::x(b) - roam::x(a)).abs() * rx < 2. && (roam::y(b) - roam::y(a)).abs() * ry < 2., "no jumps");
                across[((roam::x(a) + 1.) * 4.999) as usize] += 1;
                down[((roam::y(a) + 1.) * 4.999) as usize] += 1;
            }
            // No tenth of the way gets much more than a tenth of the time.
            for n in across.into_iter().chain(down) {
                assert!((roam::ROUND * 7 / 100..=roam::ROUND * 13 / 100).contains(&n), "not evenly spread: {n}");
            }
        }
        assert_ne!(roam::flipped(start), roam::flipped(start + 1440));
    }

    #[test]
    fn animals_go_with_the_trees() {
        for seed in 0..40 {
            let mut one = new(Kind::Owl, World::Forest, seed);
            one.trees(24.);
            one.scatter(&[], 0.5);
            assert!(trees::gap(one.x, WIDE, false, 24.).is_some());
            one.trees(-20.);
            assert!(trees::gap(one.x, WIDE, false, -20.).is_some(), "it stays in its gap");
            let mut fish = new(Kind::Whale, World::Ocean, seed);
            let x = fish.x;
            fish.trees(9.);
            assert_eq!(x, fish.x);
        }
        assert_eq!(48., trees::room(1000.));
        assert_eq!(0., trees::room(1200.));
    }

    #[test]
    fn on_a_screen_stood_upright_a_jellyfish_still_leaves_by_the_top() {
        let mut one = Swimmer::new(1, Kind::Jelly, World::Ocean, 800., 327., 5);
        one.arrive(&[]);
        assert!(one.y > TALL + 327.);
        let mut top = f32::MAX;
        while one.laps == 0 {
            one.step(0.05, 1., &[]);
            if one.laps == 0 {
                top = one.y;
            }
        }
        assert!(top < -327.);
    }
}
