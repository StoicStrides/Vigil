//! Small sums that everything else uses.

pub const TAU: f32 = std::f32::consts::TAU;
pub const PI: f32 = std::f32::consts::PI;

pub fn lerp(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}
pub fn unit(v: f32) -> f32 {
    v.clamp(0., 1.)
}
pub fn soft(v: f32) -> f32 {
    let v = unit(v);
    v * v * (3. - 2. * v)
}
/// Goes most of the way from [a] to [b], however long the last frame took, and arrives in the end.
pub fn ease(a: f32, b: f32, dt: f32, k: f32) -> f32 {
    let v = a + (b - a) * (1. - (-dt * k).exp());
    if (v - b).abs() < 0.003 {
        b
    } else {
        v
    }
}

/// A colour, as it's sent to the screen.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rgb(pub f32, pub f32, pub f32);

pub const fn rgb(v: u32) -> Rgb {
    Rgb(((v >> 16) & 255) as f32 / 255., ((v >> 8) & 255) as f32 / 255., (v & 255) as f32 / 255.)
}
impl Rgb {
    pub const BLACK: Rgb = Rgb(0., 0., 0.);
    pub const WHITE: Rgb = Rgb(1., 1., 1.);
    pub fn times(self, k: f32) -> Rgb {
        Rgb(self.0 * k, self.1 * k, self.2 * k)
    }
    pub fn code(self) -> u32 {
        let b = |v: f32| (unit(v) * 255. + 0.5) as u32;
        b(self.0) << 16 | b(self.1) << 8 | b(self.2)
    }
}
pub fn blend(a: Rgb, b: Rgb, k: f32) -> Rgb {
    let k = unit(k);
    Rgb(lerp(a.0, b.0, k), lerp(a.1, b.1, k), lerp(a.2, b.2, k))
}

/// Where a picture goes: moved, turned and scaled. The last thing asked for happens first, as when drawing by hand.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub x: f32,
    pub y: f32,
}
impl Place {
    pub const HERE: Place = Place { a: 1., b: 0., c: 0., d: 1., x: 0., y: 0. };
    pub fn shift(self, dx: f32, dy: f32) -> Place {
        Place { x: self.a * dx + self.c * dy + self.x, y: self.b * dx + self.d * dy + self.y, ..self }
    }
    pub fn scale(self, sx: f32, sy: f32) -> Place {
        Place { a: self.a * sx, b: self.b * sx, c: self.c * sy, d: self.d * sy, ..self }
    }
    pub fn turn(self, degrees: f32) -> Place {
        let (s, k) = degrees.to_radians().sin_cos();
        Place { a: self.a * k + self.c * s, b: self.b * k + self.d * s, c: self.c * k - self.a * s, d: self.d * k - self.b * s, ..self }
    }
    pub fn of(&self, x: f32, y: f32) -> (f32, f32) {
        (self.a * x + self.c * y + self.x, self.b * x + self.d * y + self.y)
    }
}

/// Chance, from a seed, so that a test can have the same luck twice.
pub struct Luck(u64);
impl Luck {
    pub fn new(seed: u64) -> Luck {
        let mut l = Luck(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        for _ in 0..4 {
            l.next();
        }
        l
    }
    /// Between 0 and 1.
    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_are_worked_out_from_the_inside() {
        let p = Place::HERE.shift(100., 50.).scale(2., 2.).turn(90.);
        let (x, y) = p.of(10., 0.);
        assert!((x - 100.).abs() < 1e-3 && (y - 70.).abs() < 1e-3, "{x} {y}");
    }

    #[test]
    fn luck_is_fair() {
        let mut l = Luck::new(3);
        let mean = (0..20_000).map(|_| l.next()).sum::<f32>() / 20_000.;
        assert!((mean - 0.5).abs() < 0.01, "{mean}");
    }
}

/// Moving things go by a clock that starts again after this many seconds, or it would lose count of the small ones after a
/// day or so. It's a whole number of turns for anything that sways at a rate with up to three decimals, so nothing jumps.
pub const ROUND: f32 = 1000. * TAU;
