//! The moths, the pond and the storm: everything about them that has to be drawn, but not where any of them are. This follows
//! Wild.kt in the phone's version.

use crate::geom::*;
use crate::paper::{Paper, Pic, Tint};
use crate::pics;
use crate::swim::{Kind, World, TALL};

/// Where the great moth's eyes are on its wings, from its middle, when it's one unit big.
pub const EYES: [(f32, f32); 4] = [(-0.44, -0.142), (0.44, -0.142), (-0.388, 0.192), (0.388, 0.192)];
/// How big it is, and how much bigger while one of its eyes is being read.
pub const GREAT: f32 = 650.;
pub const CLOSER: f32 = 1.9;

/// The clouds were painted this much wider than the screen, with the giant this far in, and go from top to bottom.
pub const CLOUD: (f32, f32) = (1750., 887.5);
/// Where the sea meets the sky.
pub const HORIZON: f32 = 397.5;
/// How fast a ring spreads on a pond.
pub const SPREAD: f32 = 88.;

/// Lily pads: where they are, how big, which way round, and which picture. Those on the right are measured from the right.
#[rustfmt::skip]
const PADS: [(f32, f32, f32, f32, usize); 8] = [
    (72., 84., 106., 0.4, 0), (206., 16., 70., 2.1, 1), (20., 532., 94., 4.2, 2), (140., 622., 62., 1.1, 0),
    (-48., 526., 120., 3.0, 1), (-176., 622., 70., 5.2, 2), (-84., 40., 79., 0.9, 0), (-206., -12., 53., 3.6, 1),
];

pub fn storm(world: World, k: Kind, shot: usize) -> Pic {
    pics::pic(&format!("storm/{}_{}_{shot}", if world == World::Gale { "sea" } else { "sky" }, k.about().id))
}
/// Something enormous.
pub fn visitor() -> Pic {
    pics::pic("storm/sky_leviathan_2")
}

/// Everything but the clouds that this scene and these creatures need.
pub fn needs(world: World, kinds: &[Kind]) -> Vec<Pic> {
    let mut all = vec![];
    let mut add = |n: String| all.push(pics::pic(&n));
    match world {
        World::Moths => kinds.iter().for_each(|k| ["wing", "body"].iter().for_each(|p| add(format!("moth/{}_{p}", k.about().id)))),
        World::Great => ["great_wing", "great_body", "eyef", "eyeh"].iter().for_each(|p| add(format!("moth/{p}"))),
        World::Koi => {
            kinds.iter().for_each(|k| add(format!("pond/koi_{}", k.about().id)));
            ["pad0", "pad1", "pad2", "lily"].iter().for_each(|p| add(format!("pond/{p}")));
        }
        World::Marks => kinds.iter().for_each(|k| add(format!("pond/mark_{}", k.about().id))),
        _ => {}
    }
    all
}

/// One moth from above, facing up, with its middle at [at]. A hundred to each wing. [name] is a kind of moth, or the great one.
pub fn moth(c: &mut dyn Paper, at: &Place, name: &str, open: f32, wings: &Tint, body: &Tint) {
    let (wing, middle) = (pics::pic(&format!("moth/{name}_wing")), pics::pic(&format!("moth/{name}_body")));
    if !c.has(wing) || !c.has(middle) {
        return;
    }
    for side in [-1., 1.] {
        c.pic(wing, &at.scale(side * open, 1.), [-3., -86., 116., 192.], wings);
    }
    c.pic(middle, at, [-31., -44., 62., 105.8], body);
}

/// An eye on its wing, lit up. [look] is where it's looking, and [shut] is how far it has closed.
#[allow(clippy::too_many_arguments)]
pub fn eye(c: &mut dyn Paper, at: &Place, slot: usize, x: f32, y: f32, z: f32, look: (f32, f32), shut: f32, paint: &Tint, level: f32, glint: Rgb) {
    let p = pics::pic(if slot < 2 { "moth/eyef" } else { "moth/eyeh" });
    if !c.has(p) {
        return;
    }
    let h = 0.14 * z;
    let way = if slot % 2 == 0 { -1. } else { 1. };
    c.pic(p, &at.shift(x, y).scale(way, 1.), [-h, -h, h * 2., h * 2.], paint);
    let r = z * 0.0212;
    let a = paint.alpha;
    let pupil = r * (1.05 - 0.25 * shut);
    c.oval(at, x + look.0 * r * 0.55, y + look.1 * r * 0.45, pupil, pupil, Rgb::BLACK, a);
    c.oval(at, x - r * 0.62, y - r * 0.66, r * 0.19, r * 0.19, glint, a * level * (1. - shut));
    c.oval(at, x + r * 0.5, y + r * 0.62, r * 0.10, r * 0.10, glint, a * level * 0.35 * (1. - shut));
}

const ALONG: usize = 40;
const ACROSS: usize = 4;

/// How a koi is lying: where, which way it points, how long it is, how it's turning, and where it is in each beat of its tail.
pub struct Lying {
    pub x: f32,
    pub y: f32,
    pub heading: f32,
    pub long: f32,
    pub curve: f32,
    pub sway: f32,
    pub much: f32,
}

/// Bends the straight picture of a koi along its spine.
pub fn koi(c: &mut dyn Paper, at: &Place, k: Kind, marks: bool, l: &Lying, paint: &Tint, points: &mut Vec<[f32; 2]>) {
    let p = pics::pic(&format!("pond/{}_{}", if marks { "mark" } else { "koi" }, k.about().id));
    let step = l.long / ALONG as f32;
    let tall = l.long * 440. / 960.;
    let (s, q) = l.heading.sin_cos();
    let (mut px, mut py) = (l.x + q * l.long * 0.34, l.y + s * l.long * 0.34);
    points.clear();
    points.resize((ALONG + 1) * (ACROSS + 1), [0.; 2]);
    for i in 0..=ALONG {
        let d = i as f32 / ALONG as f32;
        let a = l.heading - l.curve * d + l.much * (0.10 + 1.15 * d * d) * (l.sway - d * 4.6).sin() * if d < 0.12 { 0.7 } else { 1. };
        let (s, q) = a.sin_cos();
        for r in 0..=ACROSS {
            let v = (r as f32 / ACROSS as f32 - 0.5) * tall;
            points[r * (ALONG + 1) + ALONG - i] = [px - s * v, py + q * v];
        }
        px -= q * step;
        py -= s * step;
    }
    c.mesh(p, at, ALONG, ACROSS, points, paint);
}

/// What floats on top. [push] says how far the ripples move something.
#[allow(clippy::too_many_arguments)]
pub fn pads(c: &mut dyn Paper, at: &Place, wide: f32, t: f32, dx: f32, dy: f32, pad: &Tint, flower: &Tint, push: &dyn Fn(f32, f32) -> (f32, f32)) {
    let mut float = |p: Pic, x: f32, y: f32, r: f32, turn: f32, paint: &Tint| {
        if c.has(p) {
            let at = at.shift(x, y).turn(turn);
            let to = [-r, -r, r * 2., r * 2.];
            c.pic(p, &at, to, &Tint::BLACK);
            c.pic(p, &at, to, paint);
        }
    };
    for (i, (x, y, r, turn, which)) in PADS.into_iter().enumerate() {
        let x = if x < 0. || i >= 4 { wide + x } else { x };
        let (px, py) = push(x, y);
        let n = i as f32;
        let along = x + 8. * (t * 0.043 + n * 2.).sin() + px + dx * (0.35 + 0.1 * (i % 3) as f32);
        float(
            pics::pic(&format!("pond/pad{which}")),
            along,
            y + 6. * (t * 0.032 + n * 3.).cos() + py + dy * 0.4,
            r,
            turn * 57.3 + 6. * (t * 0.037 + n).sin(),
            pad,
        );
    }
    let (x, y) = (112., 136.);
    let (px, py) = push(x, y);
    float(
        pics::pic("pond/lily"),
        x + 7. * (t * 0.038).sin() + px + dx * 0.45,
        y + 6. * (t * 0.029).cos() + py + dy * 0.4,
        44.,
        11. * (t * 0.025).sin(),
        flower,
    );
}

/// Lights up the clouds from inside, with whatever's in them at [x].
pub fn clouds(c: &mut dyn Paper, at: &Place, p: Pic, x: f32, ink: Rgb, power: f32) {
    if power < 0.0015 || !c.has(p) {
        return;
    }
    // Until they were painted again for this screen, they only went as far as the phone's.
    let to = if pics::ours(p) { [x - CLOUD.1, 0., CLOUD.0, TALL] } else { [x - CLOUD.1, 62.5, CLOUD.0, 500.] };
    c.glow(p, at, to, blend(ink, Rgb::WHITE, 0.10), power.min(1.));
}

/// A crooked line from the clouds to the water, with a few that don't get there.
pub fn bolt(c: &mut dyn Paper, at: &Place, x: f32, seed: u64, ink: Rgb, a: f32) {
    if a < 0.02 {
        return;
    }
    #[allow(clippy::too_many_arguments)]
    fn go(c: &mut dyn Paper, at: &Place, r: &mut Luck, from: (f32, f32), to: f32, w: f32, lean: f32, a: f32, ink: Rgb, kids: bool) {
        let (mut x, mut y) = from;
        let mut along = vec![[x, y]];
        let mut more = vec![];
        while y < to {
            let s = 5. + 10. * r.next();
            y += s;
            x += (r.next() - 0.5) * 18.5 + lean * s;
            along.push([x, y]);
            if kids && r.next() < 0.15 {
                more.push(((x, y), y + 30. + 75. * r.next(), (r.next() - 0.5) * 2.2));
            }
        }
        c.ribbon(at, &along, w, false, ink, a);
        for (from, to, lean) in more {
            go(c, at, r, from, to.min(HORIZON), 0.8, lean, a * 0.5, ink, false);
        }
    }
    go(c, at, &mut Luck::new(seed), (x, 132.), HORIZON, 1.8, 0., a, ink, true);
}

/// How brightly a flash shows, [t] seconds after it began: two soft swells and a slow fade, never a strobe.
pub fn glow(t: f32) -> f32 {
    if t < 0. {
        0.
    } else if t < 0.16 {
        soft(t / 0.16) * 0.62
    } else if t < 0.42 {
        lerp(0.62, 0.36, soft((t - 0.16) / 0.26))
    } else if t < 0.68 {
        lerp(0.36, 1., soft((t - 0.42) / 0.26))
    } else {
        (-(t - 0.68) * 0.85).exp()
    }
}
/// How long until there's nothing left of a flash.
pub const DARK: f32 = 7.3;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lightning_is_never_a_strobe() {
        // No more than three flashes in any second is the limit for photosensitive people. This has two soft ones, and then waits.
        let mut peaks = 0;
        for i in 1..900 {
            let [a, b, c] = [i - 1, i, i + 1].map(|n| glow(n as f32 / 100.));
            peaks += (b > a && b >= c && b > 0.1) as i32;
            assert!((0. ..=1.).contains(&b) && (b - a).abs() < 0.09, "no jumps");
        }
        assert!(peaks <= 2, "{peaks}");
        assert!(glow(DARK) < 0.01);
    }
}
