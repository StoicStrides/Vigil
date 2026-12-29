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
    Moth,
    Pond,
    Storm,
}

impl Habitat {
    pub const ALL: [Habitat; 6] = [Habitat::Sea, Habitat::Space, Habitat::Wood, Habitat::Moth, Habitat::Pond, Habitat::Storm];
    /// What the phone calls it, in a set-up that goes from one to the other.
    pub fn id(self) -> &'static str {
        ["SEA", "SPACE", "WOOD", "MOTH", "POND", "STORM"][self as usize]
    }
    /// What several of them are called, and one.
    pub fn words(self) -> (&'static str, &'static str) {
        match self {
            Habitat::Sea => ("Creatures", "creature"),
            Habitat::Space => ("Objects", "object"),
            Habitat::Wood => ("Animals", "animal"),
            Habitat::Moth => ("Moths", "moth"),
            Habitat::Pond => ("Koi", "koi"),
            Habitat::Storm => ("Giants", "giant"),
        }
    }
    /// These don't cross from one side to the other. They live here.
    pub fn wild(self) -> bool {
        matches!(self, Habitat::Moth | Habitat::Pond | Habitat::Storm)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum World {
    Ocean,
    Deep,
    Orbit,
    Hole,
    Forest,
    Moths,
    Great,
    Koi,
    Marks,
    Clouds,
    Gale,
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
    pub const ALL: [World; 11] = [
        World::Ocean,
        World::Deep,
        World::Orbit,
        World::Hole,
        World::Forest,
        World::Moths,
        World::Great,
        World::Koi,
        World::Marks,
        World::Clouds,
        World::Gale,
    ];
    pub fn scene(self) -> &'static Scene {
        match self {
            World::Ocean => &Scene {
                id: "ocean",
                label: "Ocean",
                habitat: Habitat::Sea,
                colours: &[0x9A63FF, 0x3F86FF, 0x2FDFE4],
                paths: &[452., 372., 96., 532., 236.],
                clock: (250., 188.),
            },
            World::Deep => &Scene {
                id: "deep",
                label: "Deep space",
                habitat: Habitat::Space,
                colours: &[0xFF9A5C, 0xC66BFF, 0x6F92FF],
                paths: &[456., 376., 92., 534., 236.],
                clock: (250., 188.),
            },
            World::Orbit => &Scene {
                id: "orbit",
                label: "Planetrise",
                habitat: Habitat::Space,
                colours: &[0xFFAE5C, 0x4FA8FF],
                paths: &[372., 84., 300., 204.],
                clock: (216., 188.),
            },
            World::Hole => &Scene {
                id: "hole",
                label: "Event horizon",
                habitat: Habitat::Space,
                colours: &[0xB185FF, 0xFF6F4A, 0xFFA94F],
                paths: &[528., 88., 312.],
                clock: (250., 94.),
            },
            World::Moths => &Scene {
                id: "moths",
                label: "Moths",
                habitat: Habitat::Moth,
                colours: &[0xFF9A4A, 0xFFE9C8, 0xFFD69E],
                paths: &[312.],
                clock: (308., 188.),
            },
            World::Great => &Scene {
                id: "great",
                label: "The great moth",
                habitat: Habitat::Moth,
                colours: &[0xB98A6A, 0xE8B7A0, 0xECE0D6],
                paths: &[312.],
                clock: (331., 152.),
            },
            World::Koi => &Scene {
                id: "koi",
                label: "Koi pond",
                habitat: Habitat::Pond,
                colours: &[0xFF8E70, 0x7FD8C8, 0xBAD8E8],
                paths: &[312.],
                clock: (312., 188.),
            },
            World::Marks => &Scene {
                id: "marks",
                label: "Black pond",
                habitat: Habitat::Pond,
                colours: &[0xFF6A4A, 0xFFD070, 0xE8ECF0],
                paths: &[312.],
                clock: (312., 170.),
            },
            World::Clouds => &Scene {
                id: "clouds",
                label: "Storm",
                habitat: Habitat::Storm,
                colours: &[0x8E7BFF, 0x7FE0FF, 0xC4CEFF],
                paths: &[330.],
                clock: (290., 188.),
            },
            World::Gale => &Scene {
                id: "gale",
                label: "Storm at sea",
                habitat: Habitat::Storm,
                colours: &[0x6FB6D8, 0xA58CFF, 0xC4CEFF],
                paths: &[330.],
                clock: (232., 176.),
            },
            World::Forest => &Scene {
                id: "forest",
                label: "Forest",
                habitat: Habitat::Wood,
                colours: &[0xFFB054, 0x8FD66A, 0xBFD3E6],
                paths: &[465.],
                clock: (262., 188.),
            },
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
    /// The ones where the time moves up out of the way when somebody arrives.
    pub fn lifts(self) -> bool {
        matches!(self, World::Ocean | World::Deep)
    }
    /// How many can be there at once. The great moth only has so many eyes.
    pub fn room(self) -> usize {
        if self == World::Great {
            4
        } else {
            8
        }
    }
    pub fn wild(self) -> bool {
        self.scene().habitat.wild()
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
    Death,
    Luna,
    Tiger,
    Emperor,
    Hawk,
    Atlas,
    Kohaku,
    Tancho,
    Ogon,
    Showa,
    Asagi,
    Sanke,
    Leviathan,
    Wraith,
    Wyrm,
    Crown,
    Strider,
    Antler,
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
    pub const ALL: [Kind; 36] = [
        Kind::Jelly, Kind::Whale, Kind::Angler, Kind::Turtle, Kind::Manta, Kind::Squid,
        Kind::Astronaut, Kind::Station, Kind::Ringed, Kind::Probe, Kind::Comet, Kind::Galaxy,
        Kind::Fox, Kind::Owl, Kind::Wolf, Kind::Lynx, Kind::Stag, Kind::Other,
        Kind::Death, Kind::Luna, Kind::Tiger, Kind::Emperor, Kind::Hawk, Kind::Atlas,
        Kind::Kohaku, Kind::Tancho, Kind::Ogon, Kind::Showa, Kind::Asagi, Kind::Sanke,
        Kind::Leviathan, Kind::Wraith, Kind::Wyrm, Kind::Crown, Kind::Strider, Kind::Antler,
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

            Kind::Death => about!("death", "Death's-head hawkmoth", Moth, 62., 62., 56., 62., 0.98, 86., 0xF0B85C, false, 0.),
            Kind::Luna => about!("luna", "Luna moth", Moth, 62., 62., 56., 66., 0.92, 86., 0xB2F0BE, false, 0.),
            Kind::Tiger => about!("tiger", "Garden tiger", Moth, 62., 62., 56., 62., 0.85, 80., 0xFF8A54, false, 0.),
            Kind::Emperor => about!("emperor", "Emperor moth", Moth, 62., 62., 56., 62., 0.92, 82., 0xE2CEC8, false, 0.),
            Kind::Hawk => about!("hawk", "Elephant hawk-moth", Moth, 58., 58., 52., 58., 0.83, 76., 0xFF96B8, false, 0.),
            Kind::Atlas => about!("atlas", "Atlas moth", Moth, 66., 66., 60., 64., 1.05, 88., 0xFFA068, false, 0.),

            Kind::Kohaku => about!("kohaku", "Kohaku", Pond, 76., 76., 60., 60., 1.0, 46., 0xFF8E70, false, 0.),
            Kind::Tancho => about!("tancho", "Tancho", Pond, 76., 76., 60., 60., 0.96, 46., 0xFF765C, false, 0.),
            Kind::Ogon => about!("ogon", "Ogon", Pond, 76., 76., 60., 60., 1.08, 46., 0xFFD070, false, 0.),
            Kind::Showa => about!("showa", "Showa", Pond, 76., 76., 60., 60., 1.02, 46., 0xFFA488, false, 0.),
            Kind::Asagi => about!("asagi", "Asagi", Pond, 76., 76., 60., 60., 0.92, 46., 0x96C4E8, false, 0.),
            Kind::Sanke => about!("sanke", "Sanke", Pond, 76., 76., 60., 60., 0.98, 46., 0xF0D6CC, false, 0.),

            Kind::Leviathan => about!("leviathan", "Leviathan", Storm, 88., 88., 162., 162., 1.0, 200., 0xA8BEFF, false, 0.),
            Kind::Wraith => about!("wraith", "Wraith", Storm, 88., 88., 162., 162., 1.0, 200., 0x7EE2E8, false, 0.),
            Kind::Wyrm => about!("wyrm", "Wyrm", Storm, 88., 88., 162., 162., 1.0, 200., 0xCEA0FF, false, 0.),
            Kind::Crown => about!("crown", "The crown", Storm, 88., 88., 162., 162., 1.0, 200., 0xFFAABE, false, 0.),
            Kind::Strider => about!("strider", "Strider", Storm, 88., 88., 162., 162., 1.0, 200., 0xFFCE96, false, 0.),
            Kind::Antler => about!("antler", "The antlered", Storm, 88., 88., 162., 162., 1.0, 200., 0xA6F0B4, false, 0.),
        }
    }
    pub fn of(id: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| k.about().id == id)
    }
    pub fn wood(self) -> bool {
        self.about().habitat == Habitat::Wood
    }
    pub fn wild(self) -> bool {
        self.about().habitat.wild()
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
    use crate::look::Drift;
    const ACROSS: i64 = 193;
    const DOWN: i64 = 109;
    fn there(minute: f64, of: i64) -> f32 {
        (4. * ((minute.rem_euclid(of as f64)) / of as f64 - 0.5).abs() - 1.) as f32
    }
    /// How far everything besides the time goes each way, and the time as well unless it's been told to go further. There's
    /// more room to wander around the big numbers than inside the black hole. The least is enough for the thickest line to
    /// clear where it was.
    pub fn reach(drift: Drift, hole: bool) -> (f32, f32) {
        if drift == Drift::Just {
            (19., 14.)
        } else if hole {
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
    /// How far across and down the time is, from -1 to 1. The further it has to go, the longer it takes.
    pub fn time(drift: Drift, minute: f64) -> (f32, f32) {
        match drift {
            Drift::All => (there(minute, 607), there(minute, 331)),
            Drift::Far => (there(minute, 251), there(minute, 157)),
            _ => (x(minute), y(minute)),
        }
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

/// Where a moth can hold on, as parts of how wide the time is: spread around the edges of the numbers, so that they can
/// still be read.
const PERCHES: [(f32, f32); 8] =
    [(-0.50, -0.13), (0.17, 0.19), (0.47, -0.16), (-0.17, 0.17), (-0.16, -0.20), (0.51, 0.14), (0.17, -0.19), (-0.49, 0.19)];
/// The paths past the black hole when its gravity bends light. They're nearer the middle, because that's not where anything's seen.
const PAST: [f32; 3] = [384., 216., 310.];

/// What the others need to know about one of them, to keep out of its way.
#[derive(Clone, Copy)]
pub struct Seen {
    pub id: u64,
    pub kind: Kind,
    pub x: f32,
    pub y: f32,
    pub path: f32,
    pub dir: i32,
    pub slot: usize,
    pub flying: bool,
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
    /// Where it was before this, so that it doesn't go back and forth between two places.
    lately: f32,

    /// Whether gravity bends its light. It has to pass closer to the middle then.
    pub bent: bool,
    /// The side that it always comes from: -1 for the left, 1 for the right, or 0 for whichever suits.
    pub from: i32,

    // Only for the moths, the koi and the giants: which way it's pointing, how tightly it's turning, where it is in each beat
    // of its tail, how wide a moth's wings look from above, and whether it's in the air.
    pub heading: f32,
    pub curve: f32,
    pub sway: f32,
    pub open: f32,
    pub flying: bool,
    /// Its place, for those that keep one: an eye on the great moth's wings, or a part of the sky.
    pub slot: usize,
    /// The middle of the time and how wide it is, which is what draws the moths.
    pub home: (f32, f32, f32),
    beat: f32,
    rest: f32,
    loops: i32,
    aim: (f32, f32),
    v: (f32, f32),
    fright: f32,
    flee: f32,
    rush: f32,
}

impl Swimmer {
    pub fn new(id: u64, kind: Kind, world: World, wide: f32, spare: f32, seed: u64) -> Swimmer {
        let mut luck = Luck::new(seed);
        let (t, phase, blink_in) = (luck.next() * 30., luck.next() * TAU, 1. + luck.next() * 4.);
        let (sway, beat, rest) = (luck.next() * 9., luck.next() * 9., 6. + luck.next() * 14.);
        #[rustfmt::skip]
        let s = Swimmer {
            id, kind, world, wide, spare, luck, x: 0., y: 0., dir: 1, pitch: 0., t, near: 1., laps: 0, size: kind.about().size, path: 0., hurry: 0., phase,
            trees: 0., shut: 0., look_x: 0., look_y: 0., wide_eyed: 0.4, pace: 0., staring: 0., left: 0., blink_in, blink: -1., to_x: 0., to_y: 0., look_in: 0.,
            lean: 0., to_lean: 0., hiding: 0., caught: 0., dash: 0., last: None, watchful: false, lately: -999., bent: false, from: 0,
            heading: 0., curve: 0., sway, open: 1., flying: false, slot: 0, home: (wide / 2., 308., 442.), beat, rest, loops: 0, aim: (0., 0.), v: (0., 0.), fright: 0., flee: 0., rush: 1.,
        };
        s
    }

    pub fn seen(&self) -> Seen {
        Seen { id: self.id, kind: self.kind, x: self.x, y: self.y, path: self.path, dir: self.dir, slot: self.slot, flying: self.flying }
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
        if self.kind.wild() {
            self.settle(others, None);
            return;
        }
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
        if self.kind.wild() {
            self.settle(others, Some(share));
            return;
        }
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
            for (i, w) in ways.into_iter().enumerate().filter(|(_, w)| self.from == 0 || (*w < self.wide / 2.) == (self.from < 0)) {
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
        let ways: &[f32] = if self.kind.wood() {
            &one
        } else if self.bent {
            &PAST
        } else {
            self.world.scene().paths
        };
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
        if self.from != 0 {
            self.dir = -self.from;
        } else if self.laps == 0 {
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
        let (was, lately) = (self.x, self.lately);
        self.lately = was;
        let behind = self.kind.behind();
        let mut best = f32::MAX;
        for at in trees::gaps(self.wide, behind, self.trees) {
            if share.is_none() && (at - was).abs() <= 60. {
                continue;
            }
            let near = others.iter().filter(|o| o.id != self.id && (o.x - at).abs() <= 62.);
            let busy: f32 = near.map(|o| if o.kind.behind() == behind { 5000. } else { 1000. }).sum();
            let cost = busy
                + share.map_or_else(|| self.luck.next() * 400. + if (at - lately).abs() < 60. { 700. } else { 0. }, |s| (at - s * self.wide).abs());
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
            _ if self.kind.wild() => false,
            _ if self.dir > 0 => self.x > self.wide + a.back * self.size + 4.,
            _ => self.x < -a.back * self.size - 4.,
        }
    }

    pub fn step(&mut self, dt: f32, speed: f32, others: &[Seen]) {
        self.t += dt * lerp(1., speed, 0.5);
        self.t %= ROUND;
        if self.kind.wild() {
            self.roam(dt, speed, others);
            return;
        }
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
        self.t %= ROUND;
        self.sway += dt * 1.6;
        if self.kind.about().habitat == Habitat::Moth {
            if self.flying {
                self.flap(dt, 40.);
            } else {
                self.breathe(dt);
            }
        }
        if self.kind.wood() {
            self.eyes(dt);
            self.caught = 1.;
        }
    }

    /// On the hour, an owl turns its head as far as it will go.
    pub fn nod(&mut self) {
        if self.kind == Kind::Owl {
            self.to_lean = if self.lean > 0. { -46. } else { 46. };
            self.look_in = 4.;
            self.blink_in = 0.1;
        }
    }

    // The moths, the koi and the giants

    /// Finds it a place. It's already there if [share] says how far across, and on its way in if not.
    fn settle(&mut self, others: &[Seen], share: Option<f32>) {
        self.laps = 0;
        self.size = self.kind.about().size;
        self.near = 1.;
        self.pitch = 0.;
        self.slot = (0..).find(|n| !others.iter().any(|o| o.id != self.id && o.slot == *n)).unwrap_or(0);
        let even = self.slot % 2 == 0;
        match (self.kind.about().habitat, share) {
            (Habitat::Moth, _) if self.world == World::Great => (self.x, self.y) = (self.wide / 2., TALL / 2.),
            (Habitat::Moth, Some(_)) => {
                (self.x, self.y) = self.perched();
                self.heading = self.luck.next() * 2.4 - 1.2;
                self.flying = false;
            }
            (Habitat::Moth, None) => {
                let left = if self.from == 0 { even } else { self.from < 0 };
                self.x = if left { -70. } else { self.wide + 70. };
                self.y = 100. + self.luck.next() * 420.;
                self.heading = if left { 1.6 } else { -1.6 };
                self.flying = true;
                self.loops = 2;
                self.wander();
            }
            (Habitat::Pond, Some(share)) => {
                self.x = lerp(self.wide * 0.16, self.wide * 0.84, share);
                self.y = if even { 165. } else { 465. };
                self.heading = if even { 0.3 } else { 3.3 } + self.luck.next() * 0.5;
            }
            (Habitat::Pond, None) => {
                let left = if self.from == 0 { self.luck.next() < 0.5 } else { self.from < 0 };
                self.x = if left { -145. } else { self.wide + 145. };
                self.y = 130. + self.luck.next() * 365.;
                self.heading = if left { 0. } else { PI };
            }
            _ => (self.x, self.y) = (self.wide / 2., 330.),
        }
    }
    fn perched(&self) -> (f32, f32) {
        let p = PERCHES[self.slot % PERCHES.len()];
        (self.home.0 + p.0 * self.home.2, self.home.1 + p.1 * self.home.2)
    }
    /// Picks somewhere out in the dark to fly to.
    fn wander(&mut self) {
        let a = self.luck.next() * TAU;
        let r = self.wide * (0.29 + self.luck.next() * 0.14);
        self.aim = (self.home.0 + a.cos() * r, TALL / 2. + a.sin() * 215.);
    }
    fn flap(&mut self, dt: f32, pace: f32) {
        self.beat += dt * pace;
        self.open += (0.30 + 0.70 * self.beat.cos().abs() - self.open) * (dt * 60.).min(1.);
    }
    fn breathe(&mut self, dt: f32) {
        self.beat += dt;
        self.open += (0.82 + 0.13 * (self.beat * 0.9 + self.phase).sin() - self.open) * (dt * 3.).min(1.);
    }

    /// Something at [px], [py] startled it.
    pub fn startle(&mut self, px: f32, py: f32) {
        self.fright = 1.2 + self.luck.next();
        self.flee = (self.y - py).atan2(self.x - px);
        if self.kind.about().habitat == Habitat::Pond {
            self.rush = 3.4;
        }
        self.rest = self.luck.next() * 0.5;
    }

    fn roam(&mut self, dt: f32, speed: f32, others: &[Seen]) {
        self.fright = (self.fright - dt).max(0.);
        match self.kind.about().habitat {
            Habitat::Pond => self.swim(dt, speed, others),
            Habitat::Moth if self.world != World::Great => self.fly(dt, speed, others),
            _ => {}
        }
    }

    fn swim(&mut self, dt: f32, speed: f32, others: &[Seen]) {
        self.rush += (1. - self.rush) * (dt * 0.8).min(1.);
        let mut want = 0.30 * (self.t * 0.23 + self.phase).sin() + 0.20 * (self.t * 0.41 + self.phase * 2.).sin();
        let (sin, cos) = self.heading.sin_cos();
        for o in others.iter().filter(|o| o.id != self.id) {
            let (ex, ey) = (self.x - o.x, (self.y - o.y) * 1.25);
            let f = ex.hypot(ey) + 1.;
            if f < 200. {
                want += (cos * ey - sin * ex + 1e-6).signum() * 0.7 * (1. - f / 200.);
            }
        }
        let toward = |v: f32, lo: f32, hi: f32| ((v < lo) as i32 - (v > hi) as i32) as f32;
        let (across, up) = (toward(self.x, 108., self.wide - 108.), toward(self.y, 100., TALL - 100.));
        let aim = if self.fright > 0. {
            Some(self.flee)
        } else if across != 0. || up != 0. {
            let (y, x) = (if up != 0. { up } else { sin * 0.4 }, if across != 0. { across } else { cos * 0.8 });
            Some(y.atan2(x))
        } else {
            None
        };
        if let Some(aim) = aim {
            let d = (aim - self.heading).sin().atan2((aim - self.heading).cos());
            want = (d * 1.6).clamp(-1., 1.) * if self.fright > 0. { 1.6 } else { 0.55 };
        }
        self.curve += (want - self.curve) * (dt * 1.6).min(1.);
        self.heading += self.curve * dt * (0.4 + 0.6 * speed);
        let v = 26. * self.rush * speed;
        self.x += self.heading.cos() * v * dt;
        self.y += self.heading.sin() * v * dt;
        self.sway += dt * (2.1 * lerp(1., speed, 0.6) + 2.4 * (self.rush - 1.));
    }

    fn fly(&mut self, dt: f32, speed: f32, others: &[Seen]) {
        let home = self.perched();
        self.rest -= dt;
        if !self.flying && self.rest <= 0. {
            self.flying = true;
            self.loops = if self.fright > 0. { 4 } else { 2 + (self.luck.next() * 3.) as i32 };
            self.wander();
            let free: Vec<usize> = (0..PERCHES.len()).filter(|n| !others.iter().any(|o| o.id != self.id && o.slot == *n)).collect();
            if !free.is_empty() {
                self.slot = free[(self.luck.next() * free.len() as f32) as usize % free.len()];
            }
        }
        if !self.flying {
            self.x += (home.0 - self.x) * (dt * 2.).min(1.);
            self.y += (home.1 - self.y) * (dt * 2.).min(1.);
            self.breathe(dt);
            return;
        }
        if self.loops <= 0 {
            self.aim = home;
        } else if (self.aim.0 - self.x).hypot(self.aim.1 - self.y) < 50. {
            self.loops -= 1;
            self.wander();
        }
        let (ex, ey) = (self.aim.0 - self.x, self.aim.1 - self.y);
        let d = ex.hypot(ey) + 0.001;
        let top = if self.fright > 0. { 240. } else { 120. * lerp(1., speed, 0.5) };
        let v = f32::min(top, 26. + d * 1.6);
        let loose = if self.loops > 0 { 1. } else { (d / 60.).min(1.) };
        let k = (dt * 3.4).min(1.);
        self.v.0 += (ex / d * v + (self.t * 6.1 + self.phase).sin() * 66. * loose - self.v.0) * k;
        self.v.1 += (ey / d * v + (self.t * 7.3 + self.phase).cos() * 62. * loose - self.v.1) * k;
        self.x += self.v.0 * dt;
        self.y += self.v.1 * dt;
        let a = self.v.1.atan2(self.v.0) + PI / 2. - self.heading;
        self.heading += a.sin().atan2(a.cos()) * (dt * 3.2).min(1.);
        self.flap(dt, 46.);
        if self.loops <= 0 && d < 5. {
            self.flying = false;
            self.rest = 16. + self.luck.next() * 24.;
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
            _ => return,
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
        for kind in Kind::ALL.into_iter().filter(|k| !k.still() && !k.wild()) {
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
        for world in World::ALL.into_iter().filter(|w| !w.wild()) {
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
                assert!(
                    a.id == b.id || a.kind.behind() != b.kind.behind() || (a.x - b.x).abs() > 50.,
                    "{:?} and {:?} start together",
                    a.kind,
                    b.kind
                );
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
            let (rx, ry) = roam::reach(crate::look::Drift::Little, hole);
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

    fn all(w: World, n: usize, seed: u64) -> Vec<Swimmer> {
        let mut l: Vec<Swimmer> = vec![];
        for (i, k) in w.kinds().into_iter().take(n).enumerate() {
            let mut s = Swimmer::new(i as u64 + 1, k, w, WIDE, 0., seed * 31 + i as u64);
            let others: Vec<Seen> = l.iter().map(Swimmer::seen).collect();
            s.arrive(&others);
            l.push(s);
        }
        l
    }
    fn step(l: &mut [Swimmer]) {
        for i in 0..l.len() {
            let others: Vec<Seen> = l.iter().map(Swimmer::seen).collect();
            l[i].step(1. / 30., 1., &others);
        }
    }

    #[test]
    fn moths_settle_on_the_time_and_keep_moving_on() {
        for seed in 0..12 {
            let mut moths = all(World::Moths, 6, seed);
            let (mut rested, mut flew, mut since) = ([0; 6], [0; 6], [0; 6]);
            for _ in 0..30 * 300 {
                step(&mut moths);
                for i in 0..6 {
                    let m = &moths[i];
                    assert!(m.x.is_finite() && m.y.is_finite() && (0.2..1.05).contains(&m.open));
                    assert!((-140. ..WIDE + 140.).contains(&m.x) && (-90. ..TALL + 90.).contains(&m.y), "lost: {} {}", m.x, m.y);
                    if m.flying {
                        flew[i] += 1;
                        since[i] = 0;
                        continue;
                    }
                    rested[i] += 1;
                    since[i] += 1;
                    assert!(since[i] < 30 * 60, "none stays put long enough to mark the screen");
                    if since[i] == 60 {
                        assert!((m.x - WIDE / 2.).abs() < 270. && (m.y - 308.).abs() < 125., "by the time");
                        let near = moths.iter().filter(|o| o.id != m.id && !o.flying && (o.x - m.x).hypot(o.y - m.y) < 88.).count();
                        assert_eq!(0, near, "nobody on top of anybody");
                    }
                }
            }
            assert!(rested.iter().all(|n| *n > 300) && flew.iter().all(|n| *n > 60), "{rested:?} {flew:?}");
        }
    }

    #[test]
    fn startled_moths_leave_at_once() {
        for seed in 0..20 {
            let mut m = all(World::Moths, 1, seed);
            (0..30 * 60).for_each(|_| step(&mut m));
            let (x, y) = (m[0].x + 5., m[0].y);
            m[0].startle(x, y);
            (0..20).for_each(|_| step(&mut m));
            assert!(m[0].flying);
        }
    }

    #[test]
    fn koi_stay_in_the_pond_and_apart() {
        for seed in 0..12 {
            let mut koi = all(World::Koi, 6, seed);
            let (mut near, mut n) = (0, 0);
            for f in 0..30 * 240 {
                step(&mut koi);
                if f < 30 * 20 {
                    continue;
                }
                for k in &koi {
                    assert!((-80. ..WIDE + 80.).contains(&k.x) && (-70. ..TALL + 70.).contains(&k.y), "out of the pond: {} {}", k.x, k.y);
                    assert!(k.curve.abs() < 2.2);
                    for o in koi.iter().filter(|o| o.id != k.id) {
                        n += 1;
                        near += ((o.x - k.x).hypot(o.y - k.y) < 48.) as i32;
                    }
                }
            }
            assert!((near as f32) < n as f32 * 0.06, "they mostly keep apart: {near} of {n}");
        }
        let mut k = all(World::Koi, 1, 3);
        (0..600).for_each(|_| step(&mut k));
        let (x, y) = (k[0].x, k[0].y);
        k[0].startle(x + 40., y);
        (0..60).for_each(|_| step(&mut k));
        assert!((k[0].x - x).hypot(k[0].y - y) > 55., "swims off");
    }

    #[test]
    fn everyone_has_a_place_of_their_own() {
        for w in [World::Great, World::Clouds, World::Gale] {
            let l = all(w, w.room().min(6), 2);
            let slots: BTreeSet<usize> = l.iter().map(|s| s.slot).collect();
            assert_eq!(l.len(), slots.len());
            assert!(slots.into_iter().all(|s| s < if w == World::Great { 4 } else { 6 }));
        }
    }

    #[test]
    fn a_chosen_side_is_always_the_side_they_come_from() {
        for kind in [Kind::Whale, Kind::Probe, Kind::Fox, Kind::Jelly, Kind::Kohaku, Kind::Luna] {
            for side in [-1, 1] {
                for seed in 0..15 {
                    let mut one = new(kind, world(kind), seed);
                    one.from = side;
                    one.arrive(&[]);
                    assert_eq!(one.x < WIDE / 2., side < 0, "{kind:?} from {side}: {}", one.x);
                }
            }
        }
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
