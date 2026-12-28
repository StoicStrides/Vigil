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

pub trait Paper {
    /// Says which pictures are wanted from now on. The rest may be forgotten.
    fn want(&mut self, all: &[Pic]);
    fn has(&self, p: Pic) -> bool;

    fn pic(&mut self, p: Pic, at: &Place, to: [f32; 4], t: &Tint);
    /// The same, bent: [points] are where the corners of an [across] by [down] grid have gone.
    fn mesh(&mut self, p: Pic, at: &Place, across: usize, down: usize, points: &[[f32; 2]], t: &Tint);
    /// The same again, but [from] says which part of the picture is at each corner, and it goes round and round.
    fn wrapped(&mut self, p: Pic, at: &Place, across: usize, down: usize, points: &[[f32; 2]], from: &[[f32; 2]], t: &Tint);
    fn oval(&mut self, at: &Place, x: f32, y: f32, rx: f32, ry: f32, c: Rgb, alpha: f32);
    /// Filled, or only its edge if [line] is more than 0.
    fn block(&mut self, at: &Place, to: [f32; 4], round: f32, line: f32, c: Rgb, alpha: f32);
    /// One of the three rows of trees by moonlight, and then whatever light falls on it.
    fn trees(&mut self, at: &Place, row: usize, to: [f32; 4], moon: Rgb, lamps: &[Lamp]);

    /// Gets some words ready, on lines no longer than [wrap] if that's given.
    fn set(&mut self, text: &str, font: Font, size: f32, wrap: Option<f32>) -> Card;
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
}
impl Paper for Nothing {
    fn want(&mut self, _: &[Pic]) {}
    fn has(&self, _: Pic) -> bool {
        true
    }
    fn pic(&mut self, p: Pic, _: &Place, _: [f32; 4], t: &Tint) {
        assert!(t.alpha.is_finite() && t.m.iter().flatten().all(|v| v.is_finite()));
        self.drawn += 1;
        self.pics.push((p, self.drawn));
    }
    fn mesh(&mut self, p: Pic, at: &Place, across: usize, down: usize, points: &[[f32; 2]], t: &Tint) {
        assert_eq!((across + 1) * (down + 1), points.len());
        assert!(points.iter().flatten().all(|v| v.is_finite()) && at.x.is_finite());
        self.pic(p, at, [0.; 4], t);
    }
    fn wrapped(&mut self, p: Pic, at: &Place, across: usize, down: usize, points: &[[f32; 2]], _: &[[f32; 2]], t: &Tint) {
        self.mesh(p, at, across, down, points, t);
    }
    fn oval(&mut self, _: &Place, _: f32, _: f32, _: f32, _: f32, _: Rgb, _: f32) {
        self.drawn += 1;
    }
    fn block(&mut self, _: &Place, _: [f32; 4], _: f32, _: f32, _: Rgb, _: f32) {
        self.drawn += 1;
    }
    fn trees(&mut self, _: &Place, _: usize, _: [f32; 4], _: Rgb, _: &[Lamp]) {
        self.drawn += 1;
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
