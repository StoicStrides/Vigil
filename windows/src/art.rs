//! Drawing the creatures, the numbers and the scenery. tools/art worked out every wrinkle and highlight beforehand, so all
//! that's left is to bend the finished pictures as they swim. This follows Art.kt and Places.kt in the phone's version.

use crate::geom::*;
use crate::paper::{Paper, Pic, Tint};
use crate::pics;
use crate::swim::*;

/// One moving part of a creature, lit from each direction in turn.
struct Part {
    kind: Kind,
    name: &'static str,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    lit: Vec<Pic>,
}

struct Digit {
    weight: i32,
    ch: char,
    at: [f32; 4],
    step: f32,
    pic: Pic,
}

struct Face {
    kind: Kind,
    at: Vec<f32>,
    eye: Pic,
    dark: Pic,
    body: Pic,
    face: Option<[Pic; 2]>,
}

pub struct Art {
    parts: Vec<Part>,
    digits: Vec<Digit>,
    faces: Vec<Face>,
    globe: Globe,
    towns: Pic,
    air: Pic,
    hole: Vec<Pic>,
    pub rows: [Pic; 3],
    points: Vec<[f32; 2]>,
}

/// The black hole is this much bigger than on the phone, and this is where its middle is.
pub const HOLE: f32 = 1.2;
pub const HOLE_Y: f32 = 300.;

impl Default for Art {
    fn default() -> Art {
        Art::new()
    }
}

impl Art {
    pub fn new() -> Art {
        let num = |s: &str| s.parse::<f32>().unwrap();
        let parts = pics::PARTS.lines().filter(|l| !l.trim().is_empty()).map(|l| {
            let p: Vec<&'static str> = l.split_whitespace().collect();
            let lit = (0..p[6].parse().unwrap()).map(|i: usize| pics::pic(&format!("art/{}_{}_{i}", p[0], p[1]))).collect();
            Part { kind: Kind::of(p[0]).unwrap(), name: p[1], x: num(p[2]), y: num(p[3]), w: num(p[4]), h: num(p[5]), lit }
        });
        let digits = pics::DIGITS.lines().filter(|l| !l.trim().is_empty()).map(|l| {
            let p: Vec<&str> = l.split_whitespace().collect();
            let name = if p[1] == ":" { "colon" } else { p[1] };
            Digit {
                weight: p[0].parse().unwrap(),
                ch: p[1].chars().next().unwrap(),
                at: [num(p[2]), num(p[3]), num(p[4]), num(p[5])],
                step: num(p[6]) - 0.02,
                pic: pics::pic(&format!("clock/{}_{name}", p[0])),
            }
        });
        let faces = pics::FACES.lines().filter(|l| !l.trim().is_empty()).map(|l| {
            let p: Vec<&str> = l.split_whitespace().collect();
            let one = |what: &str| pics::pic(&format!("forest/{}_{what}", p[0]));
            let kind = Kind::of(p[0]).unwrap();
            let face = (kind != Kind::Other).then(|| [one("face_0"), one("face_1")]);
            Face { kind, at: p[1..].iter().map(|s| num(s)).collect(), eye: one("eye"), dark: one("dark"), body: one("body"), face }
        });
        Art {
            parts: parts.collect(),
            digits: digits.collect(),
            faces: faces.collect(),
            globe: Globe::new(),
            towns: pics::pic("scene/orbit_towns"),
            air: pics::pic("scene/orbit_air"),
            hole: (0..6).map(|i| pics::pic(&format!("scene/hole_{i}"))).collect(),
            rows: ["back", "mid", "front"].map(|r| pics::pic(&format!("forest/{r}_moon"))),
            points: vec![],
        }
    }

    /// Every picture that these need.
    pub fn needs(&self, world: World, weight: i32, kinds: &[Kind]) -> Vec<Pic> {
        let mut all: Vec<Pic> = self.digits.iter().filter(|d| d.weight == weight).map(|d| d.pic).collect();
        match world {
            World::Orbit => all.extend([self.towns, self.air]),
            World::Hole => all.extend(&self.hole),
            World::Forest => all.extend(self.rows),
            _ => {}
        }
        for k in kinds {
            all.extend(self.of(*k));
        }
        all
    }
    fn of(&self, k: Kind) -> Vec<Pic> {
        let mut all: Vec<Pic> = self.parts.iter().filter(|p| p.kind == k).flat_map(|p| p.lit.clone()).collect();
        if k == Kind::Ringed {
            all.push(self.globe.map);
        }
        if let Some(f) = self.faces.iter().find(|f| f.kind == k) {
            all.extend([f.eye, f.dark, f.body]);
            all.extend(f.face.iter().flatten());
        }
        all
    }
    pub fn ready(&self, c: &dyn Paper, k: Kind) -> bool {
        self.of(k).into_iter().all(|p| c.has(p))
    }
    pub fn grown(&self, c: &dyn Paper) -> bool {
        self.rows.into_iter().all(|p| c.has(p))
    }

    // The clock's numbers, rendered as lit glass by tools/art/digits.py.

    pub fn step(&self, weight: i32, ch: char) -> f32 {
        self.digits.iter().find(|d| d.weight == weight && d.ch == ch).map_or(0.28, |d| d.step)
    }
    pub fn across(&self, weight: i32, text: &str) -> f32 {
        text.chars().map(|c| self.step(weight, c)).sum()
    }
    /// [x] is the left of its space and [y] is the line that it stands on.
    #[allow(clippy::too_many_arguments)]
    pub fn digit(&self, c: &mut dyn Paper, at: &Place, weight: i32, ch: char, x: f32, y: f32, size: f32, t: &Tint) {
        let Some(d) = self.digits.iter().find(|d| d.weight == weight && d.ch == ch) else { return };
        if c.has(d.pic) {
            c.pic(d.pic, at, [x + d.at[0] * size, y + d.at[1] * size, d.at[2] * size, d.at[3] * size], t);
        }
    }

    // Creatures

    /// Draws it at the middle of [at]. [light] is where the light is, in degrees: 0 is ahead of it, 90 is above. [body]
    /// fades everything except the anglerfish's lure.
    #[allow(clippy::too_many_arguments)]
    pub fn creature(&mut self, c: &mut dyn Paper, at: &Place, kind: Kind, t: f32, light: f32, alpha: f32, body: f32, paint: &Tint) {
        let turn = light.rem_euclid(360.) / 60.;
        let (one, between) = (turn as usize % 6, turn.fract());
        for p in self.parts.iter().filter(|p| p.kind == kind) {
            let to = [p.x, p.y, p.w, p.h];
            if kind == Kind::Galaxy {
                // Seen face on, then tipped over, so that it can go round the way that a real one does.
                c.pic(p.lit[0], &at.turn(-24.).scale(1., 0.40).turn(-t * 1.5), to, &paint.at(alpha));
                continue;
            }
            let a = alpha
                * match p.name {
                    "lure" => 1.,
                    "lamp" => body * blinking(kind, t),
                    _ => body,
                };
            if p.name == "shade" {
                self.globe.draw(c, at, t, &paint.at(a));
            }
            if a < 0.008 {
                continue;
            }
            let second = p.lit.len() > 1 && between > 0.03;
            let (first, next) = (p.lit[one % p.lit.len()], p.lit[(one + 1) % p.lit.len()]);
            if kind.about().habitat == Habitat::Space && kind != Kind::Comet && kind != Kind::Astronaut {
                // Nothing about these bends, so there's nothing to work out.
                c.pic(first, at, to, &paint.at(a));
                if second {
                    c.pic(next, at, to, &paint.at(a * between));
                }
                continue;
            }
            let (across, down) = (((p.w / 9.) as usize).max(2), ((p.h / 9.) as usize).max(2));
            self.points.clear();
            for r in 0..=down {
                for q in 0..=across {
                    self.points.push(bend(kind, p.name, p.x + p.w * q as f32 / across as f32, p.y + p.h * r as f32 / down as f32, t));
                }
            }
            c.mesh(first, at, across, down, &self.points, &paint.at(a));
            // The light is between two of the pictures, so the second is laid over the first by however far it has got.
            if second {
                c.mesh(next, at, across, down, &self.points, &paint.at(a * between));
            }
        }
    }

    // Animals. Until one steps forward, there's nothing to see but its eyes.

    /// The rest of it, which only shows by what it hides.
    pub fn shadow(&self, c: &mut dyn Paper, at: &Place, k: Kind, alpha: f32) {
        if let Some(f) = self.faces.iter().find(|f| f.kind == k) {
            c.pic(f.body, at, [-110., -170., 220., 330.], &Tint::AS_IS.at(alpha));
        }
    }

    /// [seen] is how far it has come out of the dark, and [right] is how much of the light comes from the right.
    #[allow(clippy::too_many_arguments)]
    pub fn face(&self, c: &mut dyn Paper, at: &Place, s: &Swimmer, alpha: f32, shine: f32, seen: f32, right: f32, paint: &Tint) {
        let Some(f) = self.faces.iter().find(|f| f.kind == s.kind) else { return };
        let a = &f.at;
        let (ex, ey, ew, eh) = (a[8], a[9], a[10], a[11]);
        let r = ew.max(eh) * 0.99;
        let other = s.kind == Kind::Other;
        // How much of the iris each pupil covers, across and down, when it's at its smallest.
        let (pw, ph) = match s.kind {
            Kind::Fox => (0.17, 0.74),
            Kind::Wolf => (0.30, 0.30),
            Kind::Lynx => (0.24, 0.24),
            Kind::Stag => (0.62, 0.30),
            Kind::Owl => (0.34, 0.34),
            _ => (0.10, 0.62),
        };
        let w = s.wide_eyed;
        for side in [-1., 1.] {
            // One of these isn't quite in time with itself.
            let shut = if other && side < 0. { unit(s.shut * 1.5 - 0.4) } else { s.shut };
            let x = side * ex;
            let (gx, gy) = (x + s.look_x * r * 0.20, ey + s.look_y * r * 0.14);
            c.pic(f.eye, at, [gx - r, gy - r, r * 2., r * 2.], &paint.at(alpha));
            let px = r * lerp(pw, if other { 0.22 } else { f32::max(pw, 0.58) }, w * w);
            let py = r * lerp(ph, f32::max(ph, 0.66), w * w);
            c.oval(at, gx, gy, px, py, Rgb::BLACK, 1.);
            let glint = alpha * shine * (1. - unit(shut * 2.));
            if glint > 0.01 {
                c.oval(at, x - r * 0.34 + s.look_x, ey - r * 0.34, r * 0.105, r * 0.105, Rgb::WHITE, glint * 0.92);
                c.oval(at, x + r * 0.30, ey + r * 0.36, r * 0.07, r * 0.07, Rgb::WHITE, glint * 0.27);
            }
            if shut > 0.02 {
                let h = eh.max(r * 0.8) * 1.08;
                let lid = match s.kind {
                    Kind::Fox => rgb(0x2A130A),
                    Kind::Owl => rgb(0x2A1D12),
                    Kind::Wolf => rgb(0x151516),
                    Kind::Lynx => rgb(0x241A10),
                    Kind::Stag => rgb(0x1E120A),
                    _ => Rgb::BLACK,
                };
                let lid = if seen > 0.1 { lid.times(seen) } else { Rgb::BLACK };
                let top = ey - h * 1.2;
                c.block(at, [x - r * 1.2, top, r * 2.4, ey - h + h * 1.62 * shut - top], 0., 0., lid, 1.);
                let low = ey + h - h * 0.40 * shut;
                c.block(at, [x - r * 1.2, low, r * 2.4, ey + h * 1.2 - low], 0., 0., lid, 1.);
            }
        }
        c.pic(f.dark, at, [a[4], a[5], a[6], a[7]], &Tint::AS_IS.at(alpha));
        if let Some([left, other]) = f.face.filter(|_| seen > 0.01) {
            let to = [a[0], a[1], a[2], a[3]];
            let (main, second) = if right > 0.5 { (left, other) } else { (other, left) };
            c.pic(main, at, to, &paint.at(seen));
            let k = 1. - (right * 2. - 1.).abs();
            if k > 0.04 {
                c.pic(second, at, to, &paint.at(seen * k * 0.5));
            }
        }
    }

    // What's behind everything in the two scenes that have something there: a planet's edge, and a black hole.

    /// [plain] keeps the picture's own colours, and [glass] turns it into the clock's.
    #[allow(clippy::too_many_arguments)]
    pub fn scenery(&self, c: &mut dyn Paper, at: &Place, world: World, wide: f32, t: f32, dx: f32, dy: f32, level: f32, alpha: f32, flipped: bool, cities: f32, plain: &Tint, glass: &Tint) {
        if alpha < 0.01 {
            return;
        }
        let mid = wide / 2. + dx;
        if world == World::Orbit {
            if !c.has(self.towns) || !c.has(self.air) {
                return;
            }
            let w = (wide + 200.).max(1360.);
            let h = w * 0.124;
            let top = TALL - h * 0.96 + dy * 0.3;
            let to = [mid - w / 2., top, w, h];
            c.oval(at, mid, top + w * 0.008 + w, w, w, Rgb::BLACK, 1.);
            // The lights come on as it gets dark, and the air is brighter while it isn't.
            c.pic(self.towns, at, to, &plain.at(alpha * lerp(0.10, 1., cities) * lerp(0.5, 0.85, level)));
            c.pic(self.air, at, to, &glass.at(alpha * lerp(1., 0.86, cities) * lerp(0.45, 1., level)));
        } else if world == World::Hole {
            if !self.hole.iter().all(|p| c.has(*p)) {
                return;
            }
            // Anything that passes behind it is gone.
            if alpha > 0.5 {
                c.oval(at, mid, HOLE_Y + dy, 114. * HOLE, 114. * HOLE, Rgb::BLACK, 1.);
            }
            let at = at.shift(mid, HOLE_Y + dy).scale(if flipped { -HOLE } else { HOLE }, HOLE);
            let to = [-389.4, -224.2, 778.8, 448.4];
            let f = (t / 3.2).rem_euclid(6.);
            let (i, k) = (f as usize % 6, f.fract());
            let a = alpha * lerp(0.34, 0.80, level);
            c.pic(self.hole[i], &at, to, &glass.at(a));
            if k > 0.02 {
                c.pic(self.hole[(i + 1) % 6], &at, to, &glass.at(a * k));
            }
        }
    }
}

fn blinking(kind: Kind, t: f32) -> f32 {
    if kind == Kind::Probe {
        0.12 + 0.88 * (t * 1.4).sin().max(0.).powi(12)
    } else {
        0.10 + 0.90 * (t * 1.1).sin().max(0.).powi(18).max((t * 1.1 + 0.35).sin().max(0.).powi(18))
    }
}

fn turn(x: f32, y: f32, cx: f32, cy: f32, a: f32) -> [f32; 2] {
    let (s, k) = a.sin_cos();
    [cx + (x - cx) * k - (y - cy) * s, cy + (x - cx) * s + (y - cy) * k]
}

fn oar(x: f32, y: f32, cx: f32, cy: f32, side: f32, t: f32) -> [f32; 2] {
    let out = unit(((x - cx).abs() + (y - cy).abs()) / 80.);
    turn(x, y, cx, cy, side * ((t * 1.15).sin() * 0.36 + out * 0.3 * (t * 1.15 - 1.1).sin()))
}

/// Where a point of the drawing has moved to, [t] seconds in.
fn bend(kind: Kind, part: &str, x: f32, y: f32, t: f32) -> [f32; 2] {
    match kind {
        Kind::Jelly => {
            let k = squeeze(t);
            let (sx, sy) = ((52. - 8. * k) / 50.4, (43. + 8. * k) / 44.6);
            if part == "bell" {
                [x * sx * (1. - 0.07 * k * unit((y + 20.) / 30.)), 5. + (y - 5.) * sy]
            } else {
                let v = unit((y + 5.) / 118.);
                let sway = (t * 1.1 - v * 4. + x * 0.05).sin() * v * 9. + (t * 0.6 - v * 2.2).sin() * v * 6.;
                [x * lerp(sx * 0.95, 1., v) + sway, 5. + (y - 5.) * (1. + 0.07 * squeeze(t - 0.5))]
            }
        }
        Kind::Manta => {
            let a = unit(y.abs() / 80.);
            let f = (t * 0.95 - a * 0.5).sin();
            let lift = if y < 0. { 0.13 } else { -0.18 };
            let mut ny = y * (1. + lift * f * a);
            if x < -46. {
                let v = (-46. - x) / 96.;
                ny += (t * 0.95 - v * 4.).sin() * v * 10.;
            }
            [x - a * a * 7. * (t * 0.95 - a * 0.5).cos(), ny]
        }
        Kind::Angler => match part {
            "pect" => {
                let p = turn(x, y, -4., 12., (t * 2.2).sin() * 0.2);
                [p[0], 12. + (p[1] - 12.) * (1. + 0.12 * (t * 2.2 + 1.).sin())]
            }
            "lure" => {
                let far = unit((x - 24.) / 62.);
                let hang = if y > -32. { (t * 1.9 + y * 0.3).sin() * (y + 32.) * 0.12 } else { 0. };
                [x + 5. * (t * 0.7).sin() * far + hang, y + 6. * (t * 1.1).sin() * far]
            }
            _ if x < -58. => {
                let u = (-58. - x) / 40.;
                [-58. + (x + 58.) * (0.85 + 0.15 * (t * 1.3).cos()), y * (1. + 0.05 * (t * 1.3).sin() * u)]
            }
            _ if x > 20. && y > 9. => [x, y + 3.5 * (t * 0.55).sin().max(-0.3) * unit((x - 20.) / 50.) * unit((y - 9.) / 8.)],
            _ => [x, y],
        },
        Kind::Squid => {
            let k = jet(t);
            if part == "arms" {
                let v = unit((-24. - x) / 178.);
                [
                    -24. + (x + 24.) * (1. + 0.07 * k),
                    y * (1. - 0.4 * k * unit(v * 3.)) + (t * 1.05 - v * 5.2).sin() * v * 11. * (1. - 0.6 * k),
                ]
            } else {
                let mut ny = y * (1. - 0.13 * k * unit((x + 4.) / 30.));
                if x > 54. && y.abs() > 13. {
                    ny += y.signum() * (t * 1.7 + x * 0.07).sin() * 5. * unit((y.abs() - 13.) / 18.) * (1. - 0.8 * k);
                }
                [x, ny]
            }
        }
        Kind::Turtle => match part {
            "far" => oar(x, y, 27., -21., -1., t),
            "near" => oar(x, y, 23., 21., 1., t),
            "rear1" => turn(x, y, -36., -17., (t * 1.15 + 2.).sin() * 0.16),
            "rear2" => turn(x, y, -36., 19., -(t * 1.15 + 2.).sin() * 0.16),
            _ if x > 44. => [x, y + 2.4 * (t * 0.4).sin() * unit((x - 44.) / 32.)],
            _ => [x, y],
        },
        Kind::Whale => {
            if part == "fin" {
                turn(x, y, 38., 18., (t * 0.5).sin() * 0.17 + 0.08 * (t * 0.5 - 1.).sin() * unit((y - 18.) / 40.))
            } else if x < 10. {
                let k = (10. - x) / 120.;
                [x, y + (t * 0.75 - k * 1.5).sin() * k * k * 15.]
            } else {
                [x, y]
            }
        }
        Kind::Comet if part == "tail" && x < -20. => {
            let far = (-20. - x) / 230.;
            [x, y + (t * 0.9 + x * 0.021).sin() * far * 7. + (t * 2.1 + x * 0.06).sin() * far * 1.6]
        }
        // The torn line trails after him, and his legs swing a little.
        Kind::Astronaut if x < -34. => {
            let far = (-34. - x) / 68.;
            [x + (t * 0.5).cos() * far * 5., y + (t * 0.7 + x * 0.05).sin() * far * 11.]
        }
        Kind::Astronaut if y > 26. => {
            let far = unit((y - 26.) / 54.);
            [x + (t * 0.45).sin() * far * far * 5., y]
        }
        _ => [x, y],
    }
}

/// A map of a planet's clouds, wrapped round a ball so that it can turn.
struct Globe {
    map: Pic,
    at: Vec<[f32; 2]>,
    on: Vec<[f32; 2]>,
    now: Vec<[f32; 2]>,
}
impl Globe {
    const ACROSS: usize = 22;
    const DOWN: usize = 14;
    fn new() -> Globe {
        let (r, lean) = (41.2f32, -0.36f32);
        let (s, k) = lean.sin_cos();
        let (mut at, mut on) = (vec![], vec![]);
        // Closer together near the edge, where the ball curves away fastest.
        let spread = |i: usize, n: usize| ((i as f32 / n as f32 * 2. - 1.) * (1. - 1e-4)).asin();
        for v in 0..=Self::DOWN {
            for h in 0..=Self::ACROSS {
                let (la, lo) = (spread(v, Self::DOWN), spread(h, Self::ACROSS));
                let (x, y) = (r * la.cos() * lo.sin(), r * la.sin());
                at.push([x * k - y * s, x * s + y * k]);
                on.push([lo / TAU, la / PI + 0.5]);
            }
        }
        Globe { map: pics::pic("art/ringed_map"), at, now: on.clone(), on }
    }
    fn draw(&mut self, c: &mut dyn Paper, at: &Place, t: f32, paint: &Tint) {
        let turned = (2. + t * 0.045) / TAU;
        self.now.iter_mut().zip(&self.on).for_each(|(n, o)| n[0] = o[0] + turned);
        c.wrapped(self.map, at, Self::ACROSS, Self::DOWN, &self.at, &self.now, paint);
    }
}
