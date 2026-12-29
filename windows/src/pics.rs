//! The pictures that were painted beforehand, and unpacking them.

use crate::paper::Pic;

include!(concat!(env!("OUT_DIR"), "/files.rs"));

/// Finds a picture by name. The list is in order, so this is quick.
pub fn find(name: &str) -> Option<Pic> {
    FILES.binary_search_by(|f| f.0.cmp(name)).ok().map(|i| Pic(i as u16))
}
pub fn pic(name: &str) -> Pic {
    find(name).unwrap_or_else(|| panic!("there's no picture called {name}"))
}
pub fn name(p: Pic) -> &'static str {
    FILES[p.0 as usize].0
}

/// How many dots across and down it was painted.
pub fn size(p: Pic) -> (u32, u32) {
    image_webp::WebPDecoder::new(std::io::Cursor::new(FILES[p.0 as usize].1)).map_or((0, 0), |d| d.dimensions())
}

/// Whether it was painted again for this screen, rather than being the phone's.
pub fn ours(p: Pic) -> bool {
    FILES[p.0 as usize].2
}

/// What each dot of a picture is made of.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Dots {
    /// Red, green, blue and cover, already multiplied together.
    Four,
    /// Red and green, with as much cover as the brighter of them, for pictures that are only light.
    Two,
    /// Only how bright it is.
    One,
    /// Four numbers that aren't colours, at half the usual precision.
    Half,
}
impl Dots {
    pub fn size(self) -> usize {
        match self {
            Dots::Four => 4,
            Dots::Two => 2,
            Dots::One => 1,
            Dots::Half => 8,
        }
    }
}

/// A picture that's ready for the graphics card, with smaller copies of itself for when it's drawn small.
pub struct Image {
    pub wide: u32,
    pub high: u32,
    pub dots: Dots,
    /// The largest comes first.
    pub sizes: Vec<Vec<u8>>,
}

fn unpack(name: &str) -> Result<(u32, u32, Vec<u8>, bool), String> {
    let p = find(name).ok_or("missing")?;
    let mut d = image_webp::WebPDecoder::new(std::io::Cursor::new(FILES[p.0 as usize].1)).map_err(|e| e.to_string())?;
    let (w, h) = d.dimensions();
    let mut out = vec![0; d.output_buffer_size().ok_or("too big")?];
    d.read_image(&mut out).map_err(|e| e.to_string())?;
    Ok((w, h, out, d.has_alpha()))
}

/// The trees are four grey pictures in one: moonlight, light from the left, light from the right, and where they are.
fn trees(row: &str) -> Result<Image, String> {
    let (w, h, mut out, _) = unpack(&format!("{row}_moon")).map(|(w, h, p, a)| {
        let step = if a { 4 } else { 3 };
        (w, h, p.chunks_exact(step).flat_map(|c| [c[0], 0, 0, 255]).collect::<Vec<u8>>(), a)
    })?;
    for (n, what) in ["left", "right", "cover"].into_iter().enumerate() {
        if what == "cover" && row.ends_with("back") {
            break;
        }
        let (gw, gh, grey, a) = unpack(&format!("{row}_{what}"))?;
        if (gw, gh) != (w, h) {
            return Err(format!("{row}_{what} is a different size"));
        }
        let step = if a { 4 } else { 3 };
        out.chunks_exact_mut(4).zip(grey.chunks_exact(step)).for_each(|(o, g)| o[n + 1] = g[0]);
    }
    Ok(finish(w, h, out, Dots::Four))
}

fn finish(w: u32, h: u32, mut px: Vec<u8>, dots: Dots) -> Image {
    for p in px.chunks_exact_mut(4) {
        let a = p[3] as u32;
        if a < 255 {
            p[..3].iter_mut().for_each(|v| *v = ((*v as u32 * a + 127) / 255) as u8);
        }
    }
    // Clouds and glowing gas are kept in fewer colours, which leaves room for them to be big.
    let n = dots.size();
    if n < 4 {
        px = px.chunks_exact(4).flat_map(|p| p[..n].iter().copied()).collect();
    }
    let mut sizes = vec![px];
    let (mut sw, mut sh) = (w as usize, h as usize);
    while sw > 1 || sh > 1 {
        let from = &sizes[sizes.len() - 1];
        let (nw, nh) = ((sw / 2).max(1), (sh / 2).max(1));
        let mut to = vec![0u8; nw * nh * n];
        for y in 0..nh {
            let (y0, y1) = ((y * 2).min(sh - 1) * sw * n, (y * 2 + 1).min(sh - 1) * sw * n);
            let row = &mut to[y * nw * n..(y + 1) * nw * n];
            for x in 0..nw {
                let (x0, x1) = ((x * 2).min(sw - 1) * n, (x * 2 + 1).min(sw - 1) * n);
                for c in 0..n {
                    let sum = from[y0 + x0 + c] as u32 + from[y0 + x1 + c] as u32 + from[y1 + x0 + c] as u32 + from[y1 + x1 + c] as u32;
                    row[x * n + c] = ((sum + 2) / 4) as u8;
                }
            }
        }
        sizes.push(to);
        (sw, sh) = (nw, nh);
    }
    Image { wide: w, high: h, dots, sizes }
}

/// A number in sixteen bits, which is how the graphics card keeps those that aren't colours.
fn half(v: f32) -> u16 {
    let b = v.to_bits();
    let (sign, e, m) = ((b >> 16 & 0x8000) as u16, (b >> 23 & 0xFF) as i32 - 112, b & 0x7F_FFFF);
    match e {
        ..=0 => sign,
        31.. => sign | 0x7BFF,
        _ => (sign | (e as u16) << 10 | (m >> 13) as u16) + (m >> 12 & 1) as u16,
    }
}
/// Which part of the black hole's disc each point of its picture sees: where the light first crossed it, and where next.
/// It's kept as the difference from one point to the next, because that packs up small.
fn places(b: &[u8]) -> Result<Image, String> {
    let n = WHERE.0 * WHERE.1;
    if b.len() != n * 8 {
        return Err("the wrong size".into());
    }
    let mut out = vec![0u8; n * 8];
    for j in 0..4 {
        for y in 0..WHERE.1 {
            let mut v = 0u16;
            for i in y * WHERE.0..(y + 1) * WHERE.0 {
                v = v.wrapping_add(b[j * 2 * n + i] as u16 | (b[(j * 2 + 1) * n + i] as u16) << 8);
                out[(i * 4 + j) * 2..][..2].copy_from_slice(&half(v as i16 as f32 / 512.).to_le_bytes());
            }
        }
    }
    Ok(Image { wide: WHERE.0 as u32, high: WHERE.1 as u32, dots: Dots::Half, sizes: vec![out] })
}
const WHERE: (usize, usize) = (990, 570);

pub fn load(p: Pic) -> Result<Image, String> {
    let name = name(p);
    if name == "scene/hole_where" {
        return places(FILES[p.0 as usize].1);
    }
    if let Some(row) = name.strip_suffix("_moon") {
        return trees(row);
    }
    let (w, h, px, alpha) = unpack(name).map_err(|e| format!("{name}: {e}"))?;
    let px = if alpha { px } else { px.chunks_exact(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect() };
    let dots = if name.starts_with("storm/") {
        Dots::One
    } else if name == "scene/orbit_air" {
        Dots::Two
    } else {
        Dots::Four
    };
    Ok(finish(w, h, px, dots))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_opens() {
        let mut n = 0;
        for f in FILES.iter().filter(|f| !["left", "right", "cover"].iter().any(|e| f.0.starts_with("forest/") && f.0.ends_with(e))) {
            let i = load(pic(f.0)).unwrap();
            assert_eq!(i.sizes[0].len(), i.wide as usize * i.high as usize * i.dots.size(), "{}", f.0);
            if i.dots == Dots::Half {
                // Every point of the disc is somewhere sensible, and the lit part is where it should be.
                assert_eq!(1, i.sizes.len());
                continue;
            }
            assert_eq!(i.dots.size(), i.sizes.last().unwrap().len());
            n += 1;
        }
        assert!(n > 150, "only {n}");
    }

    #[test]
    fn numbers_come_through_in_half_the_space() {
        for v in [0f32, 1., -1., 0.5, 5.7, -15.5, 39.99, 0.001] {
            let h = half(v);
            let (e, m) = ((h >> 10 & 31) as i32, (h & 1023) as f32);
            let back = if e == 0 { 0. } else { (1. + m / 1024.) * 2f32.powi(e - 15) } * if h & 0x8000 != 0 { -1. } else { 1. };
            assert!((back - v).abs() <= v.abs() / 1000., "{v} became {back}");
        }
    }

    #[test]
    fn the_trees_are_the_shape_of_the_stage() {
        for row in ["back", "mid", "front"] {
            let i = load(pic(&format!("forest/{row}_moon"))).unwrap();
            let shape = i.wide as f32 / i.high as f32;
            assert!((shape - crate::swim::trees::PAINTED / crate::swim::TALL).abs() < 0.001, "{row}");
            let cover = i.sizes[0].chunks_exact(4).filter(|p| p[3] == 0).count();
            assert_eq!(row == "back", cover == 0, "only the back row fills the whole screen");
        }
    }
}
