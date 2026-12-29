//! What the time can look like, and the battery. The glass numbers have pictures of their own, in art.rs, and everything else
//! is drawn here. This follows Face.kt in the phone's version.

use crate::geom::*;
use crate::paper::{Font, Paper};

macro_rules! listed {
    ($name:ident, $first:ident { $($item:ident = $id:literal, $label:literal);+ $(;)? }) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum $name { $($item),+ }
        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$item),+];
            pub fn id(self) -> &'static str { match self { $($name::$item => $id),+ } }
            pub fn label(self) -> &'static str { match self { $($name::$item => $label),+ } }
            pub fn of(id: &str) -> $name { match id { $($id => $name::$item,)+ _ => $name::$first } }
        }
    };
}
listed!(Style, Glass {
    Glass = "glass", "Glass"; Thin = "thin", "Thin"; Serif = "serif", "Serif"; Outline = "outline", "Outline"; Stacked = "stacked", "Stacked";
    Hour = "hour", "Big hour"; Words = "words", "Words"; Orbits = "orbits", "Orbits"; Stars = "stars", "Stars"; Dots = "dots", "Dots";
    Roman = "roman", "Roman"; Eclipse = "eclipse", "Eclipse"; Day = "day", "Daylight";
});
listed!(Battery, Off {
    Off = "off", "Off"; Number = "number", "Number"; Line = "line", "Line"; Fill = "fill", "Fill"; Colon = "colon", "Colon"; Moon = "moon", "Moon";
    Stars = "stars", "Stars"; Orbit = "orbit", "Orbit"; Tide = "tide", "Tide"; Edge = "edge", "Edge"; Words = "words", "Words"; Scene = "scene", "The scene";
});

impl Style {
    /// How big each needs to be to feel the same size as the others.
    pub fn fit(self) -> f32 {
        match self {
            Style::Stacked => 0.72,
            Style::Hour | Style::Roman => 0.80,
            Style::Words => 0.86,
            Style::Orbits => 1.1,
            Style::Eclipse => 1.05,
            Style::Day => 0.9,
            _ => 1.,
        }
    }
    /// How far under its middle there's room for something else.
    pub fn foot(self) -> f32 {
        match self {
            Style::Stacked => 0.96,
            Style::Hour | Style::Words => 0.74,
            Style::Orbits => 0.84,
            Style::Stars => 0.56,
            Style::Dots => 0.54,
            Style::Roman => 0.52,
            Style::Eclipse | Style::Day => 0.70,
            _ => 0.62,
        }
    }
    /// Whether there are two dots between the numbers for the battery to fill.
    pub fn dots(self) -> bool {
        matches!(self, Style::Glass | Style::Thin | Style::Serif | Style::Outline | Style::Day)
    }
    /// About how wide it is, for each unit that it's big. It's never let off the screen.
    pub fn across(self) -> f32 {
        match self {
            Style::Stacked => 1.05,
            Style::Hour => 2.3,
            Style::Words => 3.3,
            Style::Orbits => 1.3,
            Style::Stars => 2.1,
            Style::Dots => 2.3,
            Style::Roman => 4.4,
            Style::Eclipse => 1.,
            Style::Day => 2.1,
            Style::Serif => 2.5,
            _ => 2.95,
        }
    }
    /// How far an orbit has to reach to go round it, and how far down its middle is.
    fn around(self) -> (f32, f32, f32) {
        match self {
            Style::Stacked => (1.10, 0.98, 0.05),
            Style::Hour => (1.55, 0.82, 0.),
            Style::Words => (1.95, 0.84, 0.10),
            Style::Orbits => (1.05, 0.80, 0.),
            Style::Roman => (2.55, 0.80, 0.),
            Style::Eclipse => (1.05, 0.78, 0.),
            Style::Day => (1.62, 0.98, 0.),
            _ => (1.50, 0.56, 0.),
        }
    }
}
impl Battery {
    /// The ones that sit under the time, and need the date to move down.
    pub fn under(self) -> bool {
        matches!(self, Battery::Number | Battery::Words | Battery::Line | Battery::Moon | Battery::Stars)
    }
}

/// What's left in the battery, whether it's going up, and how many minutes until it's full if that's known.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Charge {
    pub level: f32,
    /// Whether it's plugged in.
    pub charging: bool,
    pub minutes: Option<i32>,
    /// Plugged in but not filling up, as when the laptop stops at 80% to look after its battery.
    pub held: bool,
}
impl Charge {
    pub fn percent(self) -> i32 {
        (self.level * 100.).round() as i32
    }
    pub fn words(self) -> String {
        let p = self.percent();
        match self.minutes {
            _ if !self.charging => format!("{p}% left"),
            _ if p >= 100 => "full".into(),
            _ if self.held => format!("plugged in, {p}%"),
            None => format!("charging, {p}%"),
            Some(m) if m < 2 => "nearly full".into(),
            Some(m) if m < 60 => format!("full in {m} minutes"),
            Some(m) => format!("full in {} h {} min", m / 60, m % 60),
        }
    }
}

// The time in words

const ONES: [&str; 20] = [
    "twelve",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
];
const TENS: [&str; 6] = ["", "", "twenty", "thirty", "forty", "fifty"];
pub fn say_hour(h: i32) -> String {
    ONES[(h % 12) as usize].into()
}
pub fn say_minute(m: i32) -> String {
    let u = m as usize;
    match m {
        0 => "o'clock".into(),
        1..=9 => format!("oh {}", ONES[u]),
        10..=19 => ONES[u].into(),
        _ if m % 10 == 0 => TENS[u / 10].into(),
        _ => format!("{}-{}", TENS[u / 10], ONES[u % 10]),
    }
}
pub fn roman(n: i32) -> String {
    let (mut left, mut out) = (n, String::new());
    for (v, t) in [(50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")] {
        while left >= v {
            out += t;
            left -= v;
        }
    }
    if out.is_empty() {
        "·".into()
    } else {
        out
    }
}

/// Each number as a few stars, joined up.
fn sign(c: char) -> &'static [f32] {
    match c {
        '0' => &[0., 0., 1., 0., 1., 2., 0., 2., 0., 0.],
        '1' => &[0.2, 0.4, 0.6, 0., 0.6, 2.],
        '2' => &[0., 0.3, 0.5, 0., 1., 0.5, 0., 2., 1., 2.],
        '3' => &[0., 0., 1., 0.2, 0.45, 0.95, 1., 1.5, 0., 2.],
        '4' => &[0.7, 2., 0.7, 0., 0., 1.35, 1., 1.35],
        '5' => &[1., 0., 0.1, 0., 0., 0.9, 1., 1.25, 0.7, 2., 0., 1.9],
        '6' => &[0.8, 0., 0., 1.2, 0.3, 2., 1., 1.6, 0.6, 1., 0., 1.2],
        '7' => &[0., 0., 1., 0., 0.4, 2.],
        '8' => &[0.5, 1., 0., 0.4, 0.5, 0., 1., 0.4, 0.5, 1., 0., 1.6, 0.5, 2., 1., 1.6, 0.5, 1.],
        '9' => &[1., 0.8, 0.4, 1., 0., 0.4, 0.7, 0., 1., 0.8, 0.2, 2.],
        _ => &[],
    }
}
fn grid(c: char) -> Option<&'static [u8]> {
    Some(match c {
        '0' => b"111101101101111",
        '1' => b"010110010010111",
        '2' => b"111001111100111",
        '3' => b"111001111001111",
        '4' => b"101101111001001",
        '5' => b"111100111001111",
        '6' => b"111100111101111",
        '7' => b"111001001001001",
        '8' => b"111101111101111",
        '9' => b"111101111001111",
        _ => return None,
    })
}
/// Always the same for the same number, but no two are alike.
fn chance(n: i32) -> f32 {
    ((n as f32 * 127.1 + 311.7).sin() * 43758.547).abs().fract()
}
fn arc(x: f32, y: f32, r: f32, from: f32, sweep: f32) -> Vec<[f32; 2]> {
    let n = (sweep.abs() / 2.5).ceil().max(2.) as usize;
    (0..=n)
        .map(|i| {
            let (s, c) = (from + sweep * i as f32 / n as f32).to_radians().sin_cos();
            [x + c * r, y + s * r]
        })
        .collect()
}

/// Everything about the moment that's being shown.
#[derive(Clone, Copy, Debug)]
pub struct Shown {
    pub style: Style,
    pub hour: i32,
    pub minute: i32,
    pub day: bool,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    /// Already as bright as it should be, so that everything drawn here is solid.
    pub colour: Rgb,
    /// How full the numbers are, or 1.
    pub fill: f32,
    pub t: f32,
    /// How full the column is that takes the place of the two dots, if there is one, and how bright the dots are if not.
    pub column: Option<f32>,
    pub dots: f32,
}

struct Bit {
    text: String,
    x: f32,
    y: f32,
    size: f32,
    font: Font,
}
fn bit(text: impl Into<String>, x: f32, y: f32, size: f32, font: Font) -> Bit {
    Bit { text: text.into(), x, y, size, font }
}

pub fn time(c: &mut dyn Paper, at: &Place, f: &Shown) {
    let Shown { x, y, z, colour, fill, t, .. } = *f;
    let (h, m) = (f.hour, f.minute);
    let hour = if f.day { h } else { (h + 11) % 12 + 1 }.to_string();
    let minute = format!("{m:02}");
    let both = format!("{hour}:{minute}");
    let foot = y + z * 0.352;
    match f.style {
        Style::Glass => {}
        Style::Thin => write(c, at, f, &[bit(both, x, foot, z, Font::Thin)], y, z, 0.),
        Style::Serif => write(c, at, f, &[bit(both, x, foot, z * 1.14, Font::Serif)], y, z, 0.),
        Style::Outline => write(c, at, f, &[bit(both, x, foot, z, Font::Medium)], y, z, (z * 0.010).max(1.1)),
        Style::Stacked => {
            let bits = [bit(hour, x, y - z * 0.06, z * 0.82, Font::Thin), bit(minute, x, y + z * 0.62, z * 0.82, Font::Thin)];
            write(c, at, f, &bits, y + z * 0.28, z * 1.9, 0.);
        }
        Style::Hour => {
            let along = if hour.len() > 1 { 0.82 } else { 0.52 };
            let bits = [bit(hour, x - z * 0.34, y + z * 0.47, z * 1.35, Font::Thin), bit(minute, x + z * along, y - z * 0.10, z * 0.5, Font::Light)];
            write(c, at, f, &bits, y, z * 1.35, 0.);
        }
        Style::Words => {
            let bits = [bit(say_hour(h), x, y - z * 0.06, z * 0.52, Font::Thin), bit(say_minute(m), x, y + z * 0.46, z * 0.52, Font::Thin)];
            write(c, at, f, &bits, y + z * 0.1, z * 1.4, 0.);
        }
        Style::Roman => {
            let hour = roman((h + 11) % 12 + 1);
            // On the hour it's only the hour.
            let text = if m == 0 { hour } else { format!("{hour}  ·  {}", roman(m)) };
            write(c, at, f, &[bit(text, x, y + z * 0.24, z * 0.74, Font::Serif)], y, z * 0.74, 0.);
        }
        Style::Orbits => {
            for r in [0.30, 0.52] {
                c.ring(at, x, y, z * r, z * r, 1., colour.times(0.34), 1.);
            }
            for i in 0..12 {
                let (s, k) = (i as f32 / 12. * TAU).sin_cos();
                let big = i % 3 == 0;
                let r = if big { 1.8 } else { 1. };
                c.oval(at, x + k * z * 0.62, y + s * z * 0.62, r, r, colour.times(if big { 0.85 } else { 0.5 }), 1.);
            }
            for (k, a) in [((h % 12) as f32 + m as f32 / 60.) / 12., m as f32 / 60.].into_iter().enumerate() {
                let (r, line, dot) = if k == 0 { (z * 0.30, 2., 0.06) } else { (z * 0.52, 1.4, 0.034) };
                let end = a * 360. - 90.;
                for j in (1..=25).rev() {
                    c.ribbon(at, &arc(x, y, r, end - j as f32 * 2., 2.1), line, false, colour.times(0.34 + 0.5 * (1. - j as f32 / 26.)), 1.);
                }
                let (s, k) = end.to_radians().sin_cos();
                c.oval(at, x + k * r, y + s * r, z * dot, z * dot, colour, 1.);
            }
        }
        Style::Stars => {
            let (w, gap) = (z * 0.30, z * 0.50);
            let mut px = x - gap * 2. + if hour.len() < 2 { -gap / 2. } else { 0. } + gap * 0.06;
            let mut n = 0;
            for (i, ch) in format!("{hour:>2}{minute}").chars().enumerate() {
                if i == 2 {
                    px += z * 0.14;
                }
                let p: Vec<[f32; 2]> = sign(ch).chunks(2).map(|p| [px + p[0] * w, y - w + p[1] * w]).collect();
                c.joined(at, &p, 1.1, colour.times(0.36), 1.);
                for q in p {
                    let bright = 0.66 + 0.34 * (t * (1. + chance(n) * 1.4) + n as f32 * 2.1).sin();
                    let r = (1.4 + 2.1 * chance(n + 3)) * (z / 170.).max(0.5);
                    c.oval(at, q[0], q[1], r, r, colour.times(bright), 1.);
                    n += 1;
                }
                px += gap;
            }
        }
        Style::Dots => {
            let u = z * 0.125;
            let step = |ch: char| if ch == ':' { 2. } else { 4. };
            let mut px = x - (both.chars().map(step).sum::<f32>() - 1.) * u / 2.;
            for ch in both.chars() {
                let on = grid(ch);
                for r in 0..5 {
                    for q in 0..if on.is_none() { 1 } else { 3 } {
                        let lit = on.map_or(r == 1 || r == 3, |g| g[r * 3 + q] == b'1');
                        if !lit && on.is_none() {
                            continue;
                        }
                        let k = if !lit {
                            0.09
                        } else if (4.5 - r as f32) / 5. > fill {
                            0.25
                        } else if on.is_none() {
                            f.dots
                        } else {
                            1.
                        };
                        let size = u * if lit { 0.34 } else { 0.14 };
                        c.oval(at, px + (q as f32 + 0.5) * u, y + (r as f32 - 2.) * u, size, size, colour.times(k), 1.);
                    }
                }
                px += step(ch) * u;
            }
        }
        Style::Eclipse => {
            let r = z * 0.46;
            c.oval(at, x, y, r, r, Rgb::BLACK, 1.);
            c.crescent(at, x, y, r, (lerp(-0.02, 2.03, m as f32 / 60.) * r, -r * 0.04), r * 1.01, colour, 1.);
            c.ring(at, x, y, r, r, 1., colour.times(0.55), 1.);
            let (px, py, size) = (x + r * 0.42, y + z * 0.12, z * 0.34);
            let halo = c.outline(&hour, Font::Thin, size, 6.);
            c.card(&halo, at, 0, 9, px - halo.w / 2., py - halo.base, Rgb::BLACK, 1.);
            letters(c, at, &hour, px, py, size, Font::Thin, colour, 0.);
        }
        Style::Day => {
            let r = z * 1.02;
            let k = (h as f32 + m as f32 / 60.) / 24.;
            let by = y + z * 0.46;
            c.ribbon(at, &arc(x, by, r, 180., 180.), 1.2, false, colour.times(0.28), 1.);
            c.ribbon(at, &arc(x, by, r, 180., 180. * k), 2., false, colour, 1.);
            let (s, q) = (PI * (1. + k)).sin_cos();
            c.oval(at, x + q * r, by + s * r, z * 0.045, z * 0.045, colour, 1.);
            write(c, at, f, &[bit(both, x, by - z * 0.06, z * 0.52, Font::Thin)], by - z * 0.24, z * 0.52, 0.);
        }
    }
}

/// Some big letters, with their middle at [x] and standing on [y]. They're written out a little larger than they're wanted,
/// at one of a few sizes, so that they don't have to be written again for every step while somebody's making them bigger.
#[allow(clippy::too_many_arguments)]
fn letters(c: &mut dyn Paper, at: &Place, text: &str, x: f32, y: f32, size: f32, font: Font, colour: Rgb, line: f32) -> f32 {
    let made = 12. * 1.09f32.powi(((size.max(12.) / 12.).ln() / 1.09f32.ln() - 1e-3).ceil() as i32);
    let k = size / made;
    let card = if line > 0. { c.outline(text, font, made, line / k) } else { c.words(text, font, made) };
    c.card(&card, &at.shift(x, y).scale(k, k), 0, 9, -card.w / 2., -card.base, colour, 1.);
    card.w * k
}
fn across(c: &mut dyn Paper, text: &str, size: f32, font: Font) -> f32 {
    c.words(text, font, 24.).w * size / 24.
}

/// Anything written can be the battery as well, lit as far up as there's charge.
fn write(c: &mut dyn Paper, at: &Place, f: &Shown, bits: &[Bit], y: f32, z: f32, line: f32) {
    if f.fill >= 1. {
        spell(c, at, f, bits, f.colour, line);
        return;
    }
    spell(c, at, f, bits, f.colour.times(0.24), line);
    c.between(Some((at.of(0., cut(y, z, f.fill, f.t)).1, 1e5)));
    spell(c, at, f, bits, f.colour, line);
    c.between(None);
}
fn spell(c: &mut dyn Paper, at: &Place, f: &Shown, bits: &[Bit], colour: Rgb, line: f32) {
    for b in bits {
        match b.text.split_once(':').filter(|_| f.column.is_some() || f.dots < 1.) {
            None => {
                letters(c, at, &b.text, b.x, b.y, b.size, b.font, colour, line);
            }
            Some((left, right)) => {
                let (l, m, r) = (across(c, left, b.size, b.font), across(c, ":", b.size, b.font), across(c, right, b.size, b.font));
                let from = b.x - (l + m + r) / 2.;
                letters(c, at, left, from + l / 2., b.y, b.size, b.font, colour, line);
                match f.column {
                    Some(k) => colon(c, at, from + l + m / 2., b.y, b.size, colour, k),
                    None => drop(letters(c, at, ":", from + l + m / 2., b.y, b.size, b.font, colour.times(f.dots), line)),
                }
                letters(c, at, right, from + l + m + r / 2., b.y, b.size, b.font, colour, line);
            }
        }
    }
}

/// Where the lit part of the numbers begins.
pub fn cut(y: f32, z: f32, fill: f32, t: f32) -> f32 {
    lerp(y + z * 0.36, y - z * 0.36, fill) + 1.4 * (t * 1.3).sin()
}

/// The two dots, as a little column that fills.
pub fn colon(c: &mut dyn Paper, at: &Place, x: f32, foot: f32, z: f32, colour: Rgb, l: f32) {
    let line = z * 0.035;
    c.joined(at, &[[x, foot - z * 0.62], [x, foot - z * 0.06]], line, colour.times(0.24), 1.);
    c.joined(at, &[[x, foot - z * 0.06], [x, foot - z * lerp(0.061, 0.62, l)]], line, colour, 1.);
}

/// Where everything is, for a battery that goes around it.
pub struct Around {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub foot: f32,
    pub wide: f32,
    /// The top and the bottom of the screen.
    pub span: (f32, f32),
    /// How far everything has wandered, from -1 to 1 each way.
    pub roam: (f32, f32),
    pub t: f32,
    /// How much the small movements are going on. They settle before the screen rests.
    pub alive: f32,
}

/// The battery on its own, around the time.
pub fn battery(c: &mut dyn Paper, at: &Place, b: Battery, style: Style, charge: Charge, a: &Around, colour: Rgb) {
    let Around { x, y, z, t, wide, .. } = *a;
    let (low, l) = (y + z * a.foot, charge.level);
    match b {
        Battery::Off | Battery::Fill | Battery::Scene | Battery::Colon => {}
        Battery::Number | Battery::Words => {
            let text = if b == Battery::Words { charge.words() } else { format!("{}%", charge.percent()) };
            let size = (z * 0.12).max(15.);
            letters(c, at, &text, x, low + z * 0.07, size, Font::Light, colour.times(0.85), 0.);
        }
        Battery::Line => {
            let r = z * 1.05;
            c.joined(at, &[[x - r, low], [x + r, low]], 1.8, colour.times(0.24), 1.);
            c.joined(at, &[[x - r, low], [x - r + 2. * r * l, low]], 1.8, colour, 1.);
            if charge.charging && a.alive > 0.01 {
                let k = (t * 2.417 / TAU).rem_euclid(1.);
                let r2 = 1.7 + 1.2 * (k * PI).sin();
                c.oval(at, x - r + 2. * r * l * k, low, r2, r2, colour.times(a.alive), 1.);
            }
        }
        Battery::Moon => {
            let r = (z * 0.105).max(8.);
            let by = low + z * 0.05;
            c.oval(at, x, by, r, r, Rgb::BLACK, 1.);
            c.crescent(at, x, by, r, (-2.05 * r * l, 0.), r * 1.02, colour, 1.);
            c.ring(at, x, by, r, r, 1., colour.times(0.34), 1.);
        }
        Battery::Stars => {
            let g = z * 0.19;
            let place = |i: i32| [x + (i as f32 - 4.5) * g, low + z * 0.05 * (i as f32 * 2.3 + 1.).sin()];
            for i in 0..10 {
                let on = (i as f32) < l * 10.;
                if i > 0 && on {
                    c.joined(at, &[place(i - 1), place(i)], 0.9, colour.times(0.26), 1.);
                }
            }
            for i in 0..10 {
                let on = (i as f32) < l * 10.;
                let [px, by] = place(i);
                let pace = ((1. + chance(i)) * 1000.).floor() / 1000.;
                let k = if on { lerp(0.84, 0.68 + 0.32 * (t * pace + i as f32 * 2.).sin(), a.alive) } else { 0.18 };
                let r = if on { 1.7 + 1.5 * chance(i + 5) } else { 1.2 };
                c.oval(at, px, by, r, r, colour.times(k), 1.);
            }
        }
        Battery::Orbit => {
            let (kx, ky, down) = style.around();
            let (rx, ry) = ((z * kx).min(wide * 0.47), z * ky);
            let at = at.shift(x, y + z * down).turn(-5.7);
            c.ring(&at, 0., 0., rx, ry, 1.1, colour.times(0.18), 1.);
            let n = (120. * l).ceil().max(2.) as usize;
            let along: Vec<[f32; 2]> = (0..=n)
                .map(|i| {
                    let (s, k) = (-PI / 2. + TAU * l * i as f32 / n as f32).sin_cos();
                    [k * rx, s * ry]
                })
                .collect();
            c.ribbon(&at, &along, 1.6, false, colour.times(0.78), 1.);
            let r = (z * 0.026).max(2.8);
            let end = along[n];
            c.oval(&at, end[0], end[1], r, r, colour, 1.);
        }
        // These two reach right across, so they're faint, and they move with everything else.
        Battery::Tide => {
            let (top, bottom) = a.span;
            let level = lerp(bottom - 6., lerp(top, bottom, 0.16), l) + a.roam.1 * 16.;
            for j in 0..3 {
                let k = j as f32;
                let along: Vec<[f32; 2]> = (0..=110)
                    .map(|i| {
                        let px = i as f32 / 110. * (wide + 8.) - 4.;
                        [px, level + k * 9. + (px * 0.016 + t * (0.8 - k * 0.2) + k + a.roam.0 * 2.4).sin() * (4. + k) * lerp(0.35, 1., a.alive)]
                    })
                    .collect();
                c.ribbon(at, &along, 1.5, false, colour.times([0.62, 0.27, 0.14][j]), 1.);
            }
        }
        Battery::Edge => {
            let (g, v, r) = (10. + 5. * a.roam.0, 10. + 5. * a.roam.1, 28.);
            let (x0, y0, x1, y1) = (g, a.span.0 + v, wide - g, a.span.1 - v);
            // Round from the middle of the bottom, by way of the left.
            let mut p = vec![[wide / 2., y1]];
            p.extend(arc(x0 + r, y1 - r, r, 90., 90.));
            p.extend(arc(x0 + r, y0 + r, r, 180., 90.));
            p.extend(arc(x1 - r, y0 + r, r, 270., 90.));
            p.extend(arc(x1 - r, y1 - r, r, 0., 90.));
            c.ribbon(at, &p, 1.6, true, colour.times(0.10), 1.);
            p.push(p[0]);
            let long = |q: &[[f32; 2]]| (q[1][0] - q[0][0]).hypot(q[1][1] - q[0][1]);
            let mut left = p.windows(2).map(long).sum::<f32>() * l;
            let mut lit = vec![p[0]];
            for q in p.windows(2) {
                let d = long(q);
                if d > left {
                    let k = left / d;
                    lit.push([lerp(q[0][0], q[1][0], k), lerp(q[0][1], q[1][1], k)]);
                    break;
                }
                left -= d;
                lit.push(q[1]);
            }
            c.ribbon(at, &lit, 1.6, false, colour.times(0.62), 1.);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paper::Nothing;

    #[test]
    fn the_time_in_words_and_roman_numerals() {
        assert_eq!(("ten", "forty-two"), (say_hour(22).as_str(), say_minute(42).as_str()));
        assert_eq!("twelve", say_hour(0));
        assert_eq!(["o'clock", "oh five", "thirty"].map(String::from), [say_minute(0), say_minute(5), say_minute(30)]);
        assert_eq!(["XLII", "LIX", "XII", "IX"].map(String::from), [roman(42), roman(59), roman(12), roman(9)]);
        assert!((0..60).all(|m| !say_minute(m).is_empty() && !roman(m).is_empty()));
        let c = |level, charging, minutes| Charge { level, charging, minutes, held: false }.words();
        assert_eq!("full in 33 minutes", c(0.6, true, Some(33)));
        assert_eq!("full in 1 h 5 min", c(0.2, true, Some(65)));
        assert_eq!("41% left", c(0.41, false, None));
        assert_eq!(("full", "charging, 60%"), (c(1., true, Some(0)).as_str(), c(0.6, true, None).as_str()));
    }

    #[test]
    fn every_clock_and_battery_can_be_drawn_at_any_time_and_size() {
        for style in Style::ALL {
            for z in [60., 188., 320.] {
                for (hour, minute) in [(0, 0), (9, 7), (12, 59), (23, 38)] {
                    for (fill, column, dots) in [(1., None, 1.), (0.4, None, 0.38), (1., Some(0.3), 1.)] {
                        let mut c = Nothing::default();
                        let f = Shown { style: *style, hour, minute, day: true, x: 500., y: 312., z, colour: Rgb::WHITE, fill, t: 3., column, dots };
                        time(&mut c, &Place::HERE, &f);
                        assert_eq!(*style == Style::Glass, c.drawn == 0, "{style:?}");
                    }
                }
            }
            for b in Battery::ALL {
                for level in [0., 0.03, 0.5, 1.] {
                    let mut c = Nothing::default();
                    let a =
                        Around { x: 500., y: 312., z: 188., foot: style.foot(), wide: 1000., span: (0., 625.), roam: (1., -1.), t: 9., alive: 1. };
                    battery(&mut c, &Place::HERE, *b, *style, Charge { level, charging: true, minutes: Some(20), held: false }, &a, Rgb::WHITE);
                    let nothing = matches!(b, Battery::Off | Battery::Fill | Battery::Scene | Battery::Colon);
                    assert_eq!(nothing, c.drawn == 0, "{b:?}");
                }
            }
        }
    }

    #[test]
    fn they_all_have_names() {
        assert_eq!((13, 12), (Style::ALL.len(), Battery::ALL.len()));
        for s in Style::ALL {
            assert_eq!(*s, Style::of(s.id()));
        }
        for b in Battery::ALL {
            assert_eq!(*b, Battery::of(b.id()));
        }
        assert_eq!(Style::Glass, Style::of("sundial"));
    }
}
