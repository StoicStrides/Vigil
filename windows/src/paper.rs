//! What a scene needs from whatever draws it. Windows' graphics card does it in the app, and nothing at all does it in tests.

use crate::geom::{Place, Rgb};

/// One of the pictures that was painted beforehand, by where it is in the list.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Pic(pub u16);

/// How a picture's own colours become the ones on the screen: a row each for red, green and blue.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tint {
    pub m: [[f32; 3]; 3],
    pub alpha: f32,
}
impl Tint {
    pub const AS_IS: Tint = Tint { m: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]], alpha: 1. };
    /// Black in the shape of the picture, to put out whatever's behind it.
    pub const BLACK: Tint = Tint { m: [[0.; 3]; 3], alpha: 1. };
    pub fn at(self, alpha: f32) -> Tint {
        Tint { alpha, ..self }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Font {
    Thin,
    Light,
    Regular,
    Medium,
    Serif,
}

/// Some words that are ready to be put on the screen, in units of the stage.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Card {
    pub id: u32,
    pub w: f32,
    pub h: f32,
    /// How far down the first line stands.
    pub base: f32,
    pub lines: u32,
}

/// Something that shines on the trees near it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lamp {
    pub x: f32,
    pub y: f32,
    pub power: [f32; 3],
    pub tint: Rgb,
}

/// What the graphics card can do to a sheet that's been drawn on, before it's laid down. Everything's in units of the stage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fx {
    /// What gravity does to anything seen past the black hole. Light that arrives at one place on the screen set out from
    /// another, nearer the middle, and close in it comes from the far side, so everything's seen twice.
    Bend { x: f32, y: f32, much: f32 },
    /// Rings spreading on the surface of a pond, which move whatever's seen in it. Each is where, how long ago, and how strong.
    Ripple { rings: [[f32; 4]; 6], n: usize },
    /// The time, seen in a rough sea. [foot] is where the numbers stand.
    /// [alive] is how much the water's moving, down to 0 when it's calm.
    Swell { t: f32, foot: f32, much: f32, alive: f32 },
    /// Numbers turning to dust. [gone] is how much of them has blown away.
    Dust { gone: f32 },
}

pub trait Paper {
    /// Says which pictures are wanted from now on. The rest may be forgotten.
    fn want(&mut self, all: &[Pic]);
    fn has(&self, p: Pic) -> bool;

    fn pic(&mut self, p: Pic, at: &Place, to: [f32; 4], t: &Tint);
    /// The same, bent: [points] are where the corners of an [across] by [down] grid have gone.
    fn mesh(&mut self, p: Pic, at: &Place, across: usize, down: usize, points: &[[f32; 2]], t: &Tint);
    /// The same again, but [from] says which part of the picture is at each corner, and it goes round and round.
    fn wrapped(&mut self, p: Pic, at: &Place, across: usize, down: usize, points: &[[f32; 2]], from: &[[f32; 2]], t: &Tint);
    /// A picture of nothing but light, added to whatever's there already.
    fn glow(&mut self, p: Pic, at: &Place, to: [f32; 4], c: Rgb, alpha: f32);
    /// The gas round the black hole, [t] seconds on. [pics] are how bright it is, where each point sees it, and its streaks.
    fn gas(&mut self, pics: [Pic; 3], at: &Place, to: [f32; 4], t: f32, c: Rgb, white: Rgb, alpha: f32);
    fn oval(&mut self, at: &Place, x: f32, y: f32, rx: f32, ry: f32, c: Rgb, alpha: f32);
    /// Only the line around it.
    #[allow(clippy::too_many_arguments)]
    fn ring(&mut self, at: &Place, x: f32, y: f32, rx: f32, ry: f32, line: f32, c: Rgb, alpha: f32);
    /// What's left of a disc at [x] and [y] when another, as big as [r] says and [off] away from it, has covered some of it.
    #[allow(clippy::too_many_arguments)]
    fn crescent(&mut self, at: &Place, x: f32, y: f32, size: f32, off: (f32, f32), r: f32, c: Rgb, alpha: f32);
    /// A smooth line through all of these.
    fn ribbon(&mut self, at: &Place, points: &[[f32; 2]], line: f32, closed: bool, c: Rgb, alpha: f32);
    /// Straight lines from each to the next, with round corners.
    fn joined(&mut self, at: &Place, points: &[[f32; 2]], line: f32, c: Rgb, alpha: f32) {
        for p in points.windows(2) {
            let (dx, dy) = (p[1][0] - p[0][0], p[1][1] - p[0][1]);
            let at = at.shift(p[0][0], p[0][1]).turn(dy.atan2(dx).to_degrees());
            self.block(&at, [-line / 2., -line / 2., dx.hypot(dy) + line, line], line / 2., 0., c, alpha);
        }
    }
    /// A block that goes from one strength at the top to another at the bottom.
    fn fade(&mut self, at: &Place, to: [f32; 4], c: Rgb, top: f32, low: f32);
    /// Starts drawing on a clear sheet instead, until it's laid down with something done to it.
    fn sheet(&mut self);
    fn lay(&mut self, at: &Place, fx: &Fx);
    /// Filled, or only its edge if [line] is more than 0.
    fn block(&mut self, at: &Place, to: [f32; 4], round: f32, line: f32, c: Rgb, alpha: f32);
    /// One of the three rows of trees by moonlight, and then whatever light falls on it.
    fn trees(&mut self, at: &Place, row: usize, to: [f32; 4], moon: Rgb, lamps: &[Lamp]);

    /// Gets some words ready, on lines no longer than [wrap] if that's given.
    fn set(&mut self, text: &str, font: Font, size: f32, wrap: Option<f32>) -> Card;
    /// Only the outlines of some numbers, this thick.
    fn outline(&mut self, text: &str, font: Font, size: f32, line: f32) -> Card;
    fn words(&mut self, text: &str, font: Font, size: f32) -> Card {
        self.set(text, font, size, None)
    }
    fn words_in(&mut self, text: &str, size: f32, wrap: f32) -> Card {
        self.set(text, Font::Light, size, Some(wrap))
    }
    /// Puts down lines [first] to [last] of a card with its top left at [x] and [y], as though the whole card were there.
    fn card(&mut self, c: &Card, at: &Place, first: u32, last: u32, x: f32, y: f32, colour: Rgb, alpha: f32);
    /// Only draws between these heights from now on, or everywhere again.
    fn between(&mut self, heights: Option<(f32, f32)>);
}

/// Draws nothing, and counts how often it was asked to.
#[derive(Default)]
pub struct Nothing {
    pub drawn: usize,
    pub cards: Vec<(String, Card)>,
    /// Which words were put where in the last picture, how clearly, and how many things had been drawn before them.
    pub put: Vec<(String, f32, f32, f32, usize)>,
    /// When each picture was drawn, in the same way.
    pub pics: Vec<(Pic, usize)>,
    pub fx: Vec<Fx>,
    sheets: usize,
    /// If it's asked to measure: how many dots of the screen the whole of each picture has covered at its largest, across
    /// and down.
    pub measure: bool,
    pub largest: std::collections::BTreeMap<Pic, (f32, f32)>,
}
impl Nothing {
    fn covers(&mut self, p: Pic, wide: f32, high: f32) {
        let was = self.largest.entry(p).or_default();
        *was = (was.0.max(wide), was.1.max(high));
    }
}
impl Paper for Nothing {
    fn want(&mut self, _: &[Pic]) {}
    fn has(&self, _: Pic) -> bool {
        true
    }
    fn pic(&mut self, p: Pic, at: &Place, to: [f32; 4], t: &Tint) {
        assert!(t.alpha.is_finite() && t.m.iter().flatten().all(|v| v.is_finite()));
        if self.measure && t.alpha > 0.02 {
            self.covers(p, to[2].abs() * at.a.hypot(at.b), to[3].abs() * at.c.hypot(at.d));
        }
        self.drawn += 1;
        self.pics.push((p, self.drawn));
    }
    fn mesh(&mut self, p: Pic, at: &Place, across: usize, down: usize, points: &[[f32; 2]], t: &Tint) {
        assert_eq!((across + 1) * (down + 1), points.len());
        assert!(points.iter().flatten().all(|v| v.is_finite()) && at.x.is_finite());
        if self.measure && t.alpha > 0.02 {
            // The longest row and the longest column, following however it's bent.
            let far = |a: [f32; 2], b: [f32; 2]| {
                let (p, q) = (at.of(a[0], a[1]), at.of(b[0], b[1]));
                (p.0 - q.0).hypot(p.1 - q.1)
            };
            let n = across + 1;
            let row = |j: usize| (0..across).map(|i| far(points[j * n + i], points[j * n + i + 1])).sum::<f32>();
            let column = |i: usize| (0..down).map(|j| far(points[j * n + i], points[(j + 1) * n + i])).sum::<f32>();
            let wide = (0..=down).map(row).fold(0., f32::max);
            let high = (0..=across).map(column).fold(0., f32::max);
            self.covers(p, wide, high);
        }
        self.pic(p, at, [0.; 4], t);
    }
    fn wrapped(&mut self, p: Pic, at: &Place, across: usize, down: usize, points: &[[f32; 2]], from: &[[f32; 2]], t: &Tint) {
        if self.measure {
            // Only some of it is seen at once, so what counts is how far apart its dots end up at their widest.
            for (q, u) in points.windows(2).zip(from.windows(2)) {
                let (a, b) = (at.of(q[0][0], q[0][1]), at.of(q[1][0], q[1][1]));
                let share = (u[1][0] - u[0][0]).abs();
                if share > 1e-4 && (u[1][1] - u[0][1]).abs() < 1e-4 {
                    self.covers(p, (a.0 - b.0).hypot(a.1 - b.1) / share, 0.);
                }
            }
            self.drawn += 1;
            return;
        }
        self.mesh(p, at, across, down, points, t);
    }
    fn glow(&mut self, p: Pic, at: &Place, to: [f32; 4], c: Rgb, alpha: f32) {
        assert!(c.0.is_finite());
        self.pic(p, at, to, &Tint::AS_IS.at(alpha));
    }
    fn gas(&mut self, pics: [Pic; 3], at: &Place, to: [f32; 4], t: f32, _: Rgb, _: Rgb, alpha: f32) {
        assert!(t.is_finite() && (0. ..=crate::art::GAS_ROUND).contains(&t), "{t}");
        self.pic(pics[0], at, to, &Tint::AS_IS.at(alpha));
    }
    fn oval(&mut self, _: &Place, x: f32, y: f32, rx: f32, ry: f32, _: Rgb, alpha: f32) {
        assert!([x, y, rx, ry, alpha].iter().all(|v| v.is_finite()));
        self.drawn += 1;
    }
    fn ring(&mut self, at: &Place, x: f32, y: f32, rx: f32, ry: f32, _: f32, c: Rgb, alpha: f32) {
        self.oval(at, x, y, rx, ry, c, alpha);
    }
    fn crescent(&mut self, at: &Place, x: f32, y: f32, size: f32, off: (f32, f32), r: f32, c: Rgb, alpha: f32) {
        self.oval(at, x + off.0, y + off.1, size, r, c, alpha);
    }
    fn ribbon(&mut self, _: &Place, points: &[[f32; 2]], _: f32, _: bool, _: Rgb, alpha: f32) {
        assert!(alpha.is_finite() && points.iter().flatten().all(|v| v.is_finite()));
        self.drawn += 1;
    }
    fn fade(&mut self, _: &Place, _: [f32; 4], _: Rgb, _: f32, _: f32) {
        self.drawn += 1;
    }
    fn sheet(&mut self) {
        assert!(self.sheets < 3, "too many sheets on top of each other");
        self.sheets += 1;
    }
    fn lay(&mut self, _: &Place, fx: &Fx) {
        assert!(self.sheets > 0);
        self.sheets -= 1;
        self.drawn += 1;
        self.fx.push(*fx);
    }
    fn outline(&mut self, text: &str, font: Font, size: f32, _: f32) -> Card {
        self.set(text, font, size, None)
    }
    fn block(&mut self, _: &Place, _: [f32; 4], _: f32, _: f32, _: Rgb, _: f32) {
        self.drawn += 1;
    }
    fn trees(&mut self, at: &Place, row: usize, to: [f32; 4], _: Rgb, _: &[Lamp]) {
        self.drawn += 1;
        if self.measure {
            let p = crate::pics::pic(["forest/back_moon", "forest/mid_moon", "forest/front_moon"][row]);
            self.covers(p, to[2] * at.a, to[3] * at.d);
        }
    }
    fn set(&mut self, text: &str, _: Font, size: f32, wrap: Option<f32>) -> Card {
        let w = text.chars().count() as f32 * size * 0.52;
        let lines = wrap.map_or(1., |m| (w / m).ceil().max(1.));
        let c = Card { id: self.cards.len() as u32, w: wrap.map_or(w, |m| w.min(m)), h: lines * size * 1.35, base: size, lines: lines as u32 };
        self.cards.push((text.into(), c));
        c
    }
    fn card(&mut self, c: &Card, _: &Place, _: u32, _: u32, x: f32, y: f32, _: Rgb, alpha: f32) {
        self.drawn += 1;
        self.put.push((self.cards[c.id as usize].0.clone(), x + c.w / 2., y + c.base, alpha, self.drawn));
    }
    fn between(&mut self, _: Option<(f32, f32)>) {}
}
