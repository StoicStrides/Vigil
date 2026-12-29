//! The ways that the date can be written, and drawing them. This follows Dates.kt in the phone's version.

use crate::geom::*;
use crate::paper::{Font, Paper};

macro_rules! styles {
    ($($item:ident $id:literal $label:literal),+ $(,)?) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum Dated { $($item),+ }
        impl Dated {
            pub const ALL: [Dated; 9] = [$(Dated::$item),+];
            pub fn id(self) -> &'static str { match self { $(Dated::$item => $id),+ } }
            pub fn label(self) -> &'static str { match self { $(Dated::$item => $label),+ } }
            pub fn of(t: &str) -> Dated { match t { $($id => Dated::$item,)+ _ => Dated::Full } }
        }
    };
}
styles! {
    Full "full" "Tuesday 29 December", Short "short" "Tue 29 Dec", Numbers "numbers" "29 · 12", Day "day" "Tuesday", Words "words" "The twenty-ninth",
    Roman "roman" "XXIX · XII", Stacked "stacked" "Stacked", Week "week" "The week", Year "year" "The year",
}

/// Everything about a day that any of them needs, in the words that this computer uses.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Today {
    pub day: i32,
    pub month: i32,
    /// How many days of the year have gone, counting this one, and how many there are.
    pub of_year: i32,
    pub year_days: i32,
    /// Where it is in the week, from whichever day that starts on here, and a letter for each.
    pub of_week: usize,
    pub letters: Vec<String>,
    pub full: String,
    pub short: String,
    pub weekday: String,
    pub month_name: String,
    /// In capitals, and cut short.
    pub weekday_short: String,
    pub month_short: String,
    /// The day and the month, in the order that they go in here.
    pub numbers: String,
    pub little: String,
    /// Whether these are the words for a day written out in full.
    pub english: bool,
}

pub fn leap(y: i32) -> bool {
    y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)
}
/// How many days have gone before the first of each month.
pub fn before(y: i32) -> [i32; 12] {
    let mut sum = 0;
    [31, 28 + leap(y) as i32, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31].map(|d| {
        sum += d;
        sum - d
    })
}

pub fn nth(d: i32) -> String {
    const ONES: [&str; 20] = [
        "",
        "first",
        "second",
        "third",
        "fourth",
        "fifth",
        "sixth",
        "seventh",
        "eighth",
        "ninth",
        "tenth",
        "eleventh",
        "twelfth",
        "thirteenth",
        "fourteenth",
        "fifteenth",
        "sixteenth",
        "seventeenth",
        "eighteenth",
        "nineteenth",
    ];
    match d {
        0..=19 => ONES[d as usize].into(),
        20 => "twentieth".into(),
        21..=29 => format!("twenty-{}", ONES[d as usize - 20]),
        30 => "thirtieth".into(),
        _ => "thirty-first".into(),
    }
}
pub fn roman(mut n: i32) -> String {
    let mut out = String::new();
    for (v, s) in [(10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")] {
        while n >= v {
            out += s;
            n -= v;
        }
    }
    out
}

const BIG: f32 = 3.1;

/// The date, ready to be drawn [z] tall, in a font of its own choosing unless it's been given one.
pub struct Date<'a> {
    pub style: Dated,
    pub today: &'a Today,
    pub font: Option<Font>,
    pub z: f32,
}
impl Date<'_> {
    pub fn words(&self) -> String {
        let t = self.today;
        match self.style {
            Dated::Full | Dated::Week => t.full.clone(),
            Dated::Short => t.short.clone(),
            Dated::Numbers => t.numbers.clone(),
            Dated::Day => t.weekday.clone(),
            Dated::Words if t.english => format!("the {} of {}", nth(t.day), t.month_name),
            Dated::Words => t.full.clone(),
            Dated::Roman => format!("{} · {}", roman(t.day), roman(t.month)),
            Dated::Stacked => t.day.to_string(),
            Dated::Year => t.little.clone(),
        }
    }
    fn font(&self) -> Font {
        self.font.unwrap_or(match self.style {
            Dated::Words | Dated::Roman => Font::Serif,
            Dated::Stacked => Font::Thin,
            _ => Font::Regular,
        })
    }
    /// The old letters have to be taller to look the same size.
    fn size(&self, of: f32) -> f32 {
        self.z * of * if self.font() == Font::Serif { 1.28 } else { 1. }
    }
    pub fn tall(&self) -> f32 {
        self.z
            * match self.style {
                Dated::Stacked => BIG * 0.78 + 2.1,
                Dated::Week => 1.45,
                Dated::Year => 1.75,
                _ => 0.95,
            }
    }
    /// How far it reaches each side of its middle.
    pub fn half(&self, c: &mut dyn Paper) -> f32 {
        let z = self.z;
        match self.style {
            Dated::Stacked => (c.words(&self.words(), self.font(), self.size(BIG)).w / 2.).max(z * 1.3),
            Dated::Week => z * 5.2,
            Dated::Year => z * 7.5,
            _ => c.words(&self.words(), self.font(), self.size(1.)).w / 2.,
        }
    }

    /// Draws it with its middle at [x] and its top at [y].
    pub fn draw(&self, c: &mut dyn Paper, at: &Place, x: f32, y: f32, ink: Rgb, k: f32) {
        if k < 0.004 {
            return;
        }
        let (z, font, words) = (self.z, self.font(), self.words());
        // Dim, but not see-through, with a dark edge, so that whatever passes behind can be told from it.
        let solid = (k * 3.).min(1.);
        let write = |c: &mut dyn Paper, t: &str, font: Font, size: f32, x: f32, base: f32, k: f32| {
            // The old letters are too fine for one.
            if font != Font::Serif {
                let edge = c.outline(t, font, size, 5.);
                c.card(&edge, at, 0, 9, x - edge.w / 2., base - edge.base, Rgb::BLACK, solid);
            }
            let card = c.words(t, font, size);
            c.card(&card, at, 0, 9, x - card.w / 2., base - card.base, ink.times((k / solid).min(1.)), solid);
        };
        let small = if font == Font::Serif { Font::Serif } else { Font::Regular };
        match self.style {
            Dated::Stacked => {
                write(c, &words, font, self.size(BIG), x, y + z * (1.05 + BIG * 0.74), k);
                write(c, &self.today.weekday_short, small, self.size(0.78), x, y + z * 0.66, k * 0.72);
                write(c, &self.today.month_short, small, self.size(0.78), x, y + z * (BIG * 0.78 + 1.95), k * 0.72);
            }
            Dated::Week => {
                let now = self.today.of_week;
                for (i, l) in self.today.letters.iter().enumerate() {
                    let px = x + (i as f32 - 3.) * z * 1.6;
                    let lit = if i == now { 1. } else { [0.46, 0.26][(i < now) as usize] };
                    write(c, l, font, self.size(1.), px, y + z * 0.76, k * lit);
                    if i == now {
                        c.oval(at, px, y + z * 1.28, z * 0.085, z * 0.085, ink, k);
                    }
                }
            }
            Dated::Year => {
                let t = self.today;
                let all = t.year_days.max(365) as f32;
                let (l, w, by) = (x - z * 7.3, z * 14.6, y + z * 1.42);
                let mid = l + w * (t.of_year as f32 - 0.5) / all;
                let line = (z * 0.055).max(1.);
                c.joined(at, &[[l, by], [l + w, by]], line, ink.times(k * 0.24), solid);
                for b in &before(if t.year_days == 366 { 4 } else { 1 })[1..] {
                    let px = l + w * *b as f32 / all;
                    c.joined(at, &[[px, by - z * 0.16], [px, by + z * 0.16]], line, ink.times(k * 0.24), solid);
                }
                c.joined(at, &[[l, by], [mid, by]], line, ink.times(k * 0.85), solid);
                c.oval(at, mid, by, z * 0.16, z * 0.16, ink.times(k), solid);
                let half = c.words(&words, font, self.size(0.82)).w / 2.;
                write(c, &words, font, self.size(0.82), mid.clamp(l + half, (l + w - half).max(l + half)), y + z * 0.72, k);
            }
            _ => write(c, &words, font, self.size(1.), x, y + z * 0.76, k),
        }
    }
}

#[cfg(test)]
pub fn sample() -> Today {
    let t = |s: &str| s.to_string();
    Today {
        day: 28,
        month: 12,
        of_year: 362,
        year_days: 365,
        of_week: 0,
        letters: ["M", "T", "W", "T", "F", "S", "S"].map(t).to_vec(),
        full: t("Monday 28 December"),
        short: t("Mon 28 Dec"),
        weekday: t("Monday"),
        month_name: t("December"),
        weekday_short: t("MON"),
        month_short: t("DEC"),
        numbers: t("28 · 12"),
        little: t("28 Dec"),
        english: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paper::Nothing;

    #[test]
    fn every_day_has_its_words() {
        assert_eq!(("twenty-ninth", "thirty-first", "twentieth", "twelfth"), (&*nth(29), &*nth(31), &*nth(20), &*nth(12)));
        assert_eq!(("XXIX", "XIV", "XII", "IX"), (&*roman(29), &*roman(14), &*roman(12), &*roman(9)));
        let all: std::collections::BTreeSet<_> = (1..=31).map(|d| (nth(d), roman(d))).collect();
        assert_eq!(31, all.len());
    }
    #[test]
    fn months_start_when_they_should() {
        assert_eq!(([0, 31, 59], 334), (before(2026)[..3].try_into().unwrap(), before(2026)[11]));
        assert_eq!((60, 335), (before(2028)[2], before(2028)[11]));
        assert!(leap(2000) && !leap(2100) && !leap(2026));
    }
    #[test]
    fn every_style_can_be_drawn_and_stays_in_its_box() {
        let t = sample();
        for style in Dated::ALL {
            assert_eq!(style, Dated::of(style.id()));
            for font in [None, Some(Font::Thin), Some(Font::Serif)] {
                let mut c = Nothing::default();
                let d = Date { style, today: &t, font, z: 20. };
                let half = d.half(&mut c);
                d.draw(&mut c, &Place::HERE, 500., 100., Rgb::BLACK, 0.8);
                assert!(!c.put.is_empty() && half > 5.);
                assert!(
                    c.put.iter().all(|p| (p.1 - 500.).abs() <= half + 1. && p.2 > 100. && p.2 <= 100. + d.tall() + 1.),
                    "{style:?} {half} {:?}",
                    c.put
                );
            }
        }
    }
}
