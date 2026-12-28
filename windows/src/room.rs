//! Works out whether the room is dim, how hard to work on battery, and when to open by itself.

use crate::look::{Awake, Dim, Look};

/// The sensor only speaks when the light changes, so this carries on by itself until it has made up its mind.
#[derive(Default)]
pub struct Room {
    seen: f32,
    lux: Option<f32>,
    dark_since: Option<f64>,
    light_since: Option<f64>,
    pub dark: bool,
}
impl Room {
    /// A new reading, or None when there's only the time to go by.
    pub fn judge(&mut self, now: f64, reading: Option<f32>, below: f32) {
        if let Some(r) = reading {
            self.seen = r;
        }
        let was = self.lux.unwrap_or(self.seen);
        let mut lux = was + (self.seen - was) * 0.4;
        if (lux - self.seen).abs() < 0.3 + self.seen * 0.02 {
            lux = self.seen;
        }
        self.lux = Some(lux);
        // Waits a few seconds and leaves a gap between the two, so that a passing shadow doesn't set it off.
        let (dim, clear) = (lux < below, lux > below * 1.5 + 2.);
        self.dark_since = if dim { self.dark_since.or(Some(now)) } else { None };
        self.light_since = if clear { self.light_since.or(Some(now)) } else { None };
        if self.dark_since.is_some_and(|t| now - t > 2.5) {
            self.dark = true;
        }
        if self.light_since.is_some_and(|t| now - t > 2.5) {
            self.dark = false;
        }
    }
    /// Whether it's still making up its mind, and so needs asking again before long.
    pub fn unsure(&self) -> bool {
        self.lux.is_some_and(|l| l != self.seen) || self.dark_since.is_some() && !self.dark || self.light_since.is_some() && self.dark
    }
    pub fn lux(&self) -> Option<f32> {
        self.lux.map(|_| self.seen)
    }
}

/// Whether to use the dim colours. Without a sensor, the hours decide.
pub fn dim(l: &Look, room: &Room, hour: i32) -> bool {
    match l.dim {
        Dim::Always => true,
        Dim::Never => false,
        Dim::Sensor if room.lux().is_some() => room.dark,
        Dim::Sensor | Dim::Hours => l.late(hour),
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Power {
    pub battery: bool,
    /// Windows' own energy saver.
    pub saving: bool,
    pub percent: Option<u8>,
}

/// How many times a second to draw while things drift.
pub fn frames(l: &Look, p: Power) -> i32 {
    match (l.ease, p.battery, p.saving) {
        (true, _, true) => 30,
        (true, true, _) => l.frames.min(60),
        _ => l.frames,
    }
}

/// Whether to stop the screen from switching itself off. When it's nearly flat it never does.
pub fn awake(l: &Look, p: Power) -> bool {
    match l.awake {
        Awake::Never => false,
        Awake::Plugged => !p.battery,
        Awake::Always => !p.battery || !p.saving && p.percent.is_none_or(|n| n > 15),
    }
}

/// How many of the screen's own frames each picture stays for.
pub fn hold(screen: f32, want: i32) -> u32 {
    if want <= 0 {
        return 1;
    }
    ((screen / want as f32).round() as u32).clamp(1, 4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shadow_doesnt_turn_it_red() {
        let mut r = Room::default();
        r.judge(0., Some(200.), 8.);
        r.judge(10., Some(2.), 8.);
        r.judge(11., Some(200.), 8.);
        for t in 12..30 {
            r.judge(t as f64, None, 8.);
        }
        assert!(!r.dark && !r.unsure());
    }

    #[test]
    fn a_dark_room_does_and_it_settles() {
        let mut r = Room::default();
        r.judge(0., Some(200.), 8.);
        r.judge(1., Some(1.), 8.);
        let mut t = 1.;
        while r.unsure() {
            t += 0.6;
            r.judge(t, None, 8.);
            assert!(t < 60., "never settles");
        }
        assert!(r.dark && t < 20., "took {t}");
        // Slightly brighter isn't enough to turn it back.
        r.judge(100., Some(11.), 8.);
        r.judge(110., None, 8.);
        assert!(r.dark);
        r.judge(200., Some(60.), 8.);
        for i in 0..20 {
            r.judge(201. + i as f64, None, 8.);
        }
        assert!(!r.dark);
    }

    #[test]
    fn it_works_without_a_sensor() {
        let l = Look::default();
        let none = Room::default();
        assert!(dim(&l, &none, 23) && !dim(&l, &none, 12));
        assert!(!dim(&Look { dim: Dim::Never, ..l.clone() }, &none, 23));
        assert!(dim(&Look { dim: Dim::Always, ..l.clone() }, &none, 12));
        let mut bright = Room::default();
        bright.judge(0., Some(300.), 8.);
        assert!(!dim(&l, &bright, 23), "the sensor knows better than the clock");
    }

    #[test]
    fn it_eases_off_on_battery() {
        let l = Look::default();
        let (mains, battery) = (Power::default(), Power { battery: true, percent: Some(80), ..Power::default() });
        let saving = Power { saving: true, ..battery };
        assert_eq!((120, 60, 30), (frames(&l, mains), frames(&l, battery), frames(&l, saving)));
        assert!(awake(&l, mains) && !awake(&l, battery));
        let always = Look { awake: Awake::Always, ..l };
        assert!(awake(&always, battery) && !awake(&always, saving) && !awake(&always, Power { percent: Some(9), ..battery }));
    }

    #[test]
    fn frames_fit_the_screen() {
        assert_eq!((1, 2, 4), (hold(120., 120), hold(120., 60), hold(120., 30)));
        assert_eq!((1, 1, 2, 1), (hold(60., 120), hold(59.94, 60), hold(60., 30), hold(60., 0)));
    }
}
