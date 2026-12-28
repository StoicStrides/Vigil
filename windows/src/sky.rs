//! What's going on outside, worked out from the time alone, because Vigil can't go online and doesn't ask where you are.

use crate::geom::soft;

/// How much of the moon is lit tonight, from 0 to 1. [minute] is counted from 1970.
pub fn moon(minute: f64) -> f32 {
    let days = minute / 1440. - 10_962.759_7;
    let p = (days / 29.530_588_853).rem_euclid(1.);
    ((1. - (std::f64::consts::TAU * p).cos()) / 2.) as f32
}

/// How dark it is at this hour: 0 through the day, 1 at night, and in between around seven and eighteen.
pub fn dark(hour: f32) -> f32 {
    if hour < 12. {
        1. - soft((hour - 6.) / 2.4)
    } else {
        soft((hour - 16.8) / 2.4)
    }
}

/// Whether something passes tonight. It's always the same nights, but nobody could tell you which.
pub fn rare(day: i64) -> bool {
    (((day.wrapping_mul(2_654_435_761)) as u64) >> 7) % 100 == 41
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_real_moon_and_the_real_night() {
        // A full moon and a new moon that anybody can look up: 14 March 2025 at 7, and 29 March 2025 at 11.
        assert!(moon(1_741_935_600. / 60.) > 0.97 && moon(1_743_246_000. / 60.) < 0.03);
        assert!(dark(13.) < 0.01 && dark(23.) > 0.99 && dark(3.) > 0.99 && (0.3..0.7).contains(&dark(7.2)));
        let nights = (20_000..60_000).filter(|d| rare(*d)).count();
        assert!((320..480).contains(&nights), "about one in a hundred: {nights}");
    }
}
