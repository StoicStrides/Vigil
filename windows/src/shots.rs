//! Pictures of every screen, for looking at when there's no laptop to hand. They're drawn by the same code as the real thing.

use crate::gpu::Gpu;
use crate::look::{Dim, Look, NightShow};
use crate::mail::{samples, Mail};
use crate::panel::{Facts, Panel};
use crate::swim::World;
use crate::view::{Now, View};
use std::path::Path;
use windows::core::Result;

struct Shot {
    name: &'static str,
    look: Look,
    people: usize,
    seconds: f64,
    dark: bool,
    /// Who's being read, from 1, or nobody.
    read: i32,
    panel: Option<f32>,
    minute: f64,
}

pub fn take(folder: &Path, w: u32, h: u32) -> Result<()> {
    let mut all = vec![];
    let mut add = |name, world, people, change: &dyn Fn(&mut Shot)| {
        let mut s = Shot { name, look: Look { world, screen: 100, ..Look::default() }, people, seconds: 24., dark: false, read: 0, panel: None, minute: 29_700_000. + 37. };
        change(&mut s);
        all.push(s);
    };
    add("ocean", World::Ocean, 4, &|_| {});
    add("ocean-clock-only", World::Ocean, 0, &|s| s.look.date = true);
    add("ocean-six", World::Ocean, 6, &|s| s.seconds = 70.);
    add("ocean-reading", World::Ocean, 3, &|s| s.read = 2);
    add("ocean-settings", World::Ocean, 3, &|s| s.panel = Some(0.));
    add("ocean-behind", World::Ocean, 6, &|s| s.seconds = 48.);
    add("deep", World::Deep, 6, &|_| {});
    add("orbit", World::Orbit, 5, &|_| {});
    add("hole", World::Hole, 5, &|_| {});
    add("hole-reading", World::Hole, 3, &|s| s.read = 1);
    add("forest", World::Forest, 6, &|s| s.seconds = 9.);
    add("forest-clock-only", World::Forest, 0, &|_| {});
    add("forest-reading", World::Forest, 4, &|s| s.read = 1);
    add("forest-dim", World::Forest, 5, &|s| {
        s.dark = true;
        s.look.dim = Dim::Always;
    });
    add("ocean-dim", World::Ocean, 4, &|s| {
        s.dark = true;
        s.look.dim = Dim::Always;
        s.look.night_show = NightShow::Names;
    });
    add("forest-settings", World::Forest, 4, &|s| s.panel = Some(900.));
    add("deep-moved", World::Deep, 3, &|s| s.minute += 96.);

    let mut g = Gpu::new(|| {})?;
    g.patient = true;
    g.canvas(w, h)?;
    let dots = h as f32 / 900.;
    for s in all {
        let (mut v, mut p) = (View::new(s.look), Panel::default());
        v.dark = s.dark;
        v.seed = 7;
        let people: Vec<Mail> = samples().into_iter().take(s.people).collect();
        v.set_mail(people);
        if s.panel.is_some() {
            p.show(0.);
        }
        v.resize(p.room(w as f32, dots), h as f32);
        g.gain = v.look.screen as f32 / 100.;
        let facts = Facts { lux: Some(140.), version: env!("VIGIL_VERSION").into(), ..Facts::default() };
        let clock = Now { minute: s.minute, text: "22:41".into(), date: "Monday 28 December".into() };
        // Most of it needn't really be drawn, only lived through.
        let mut nobody = crate::paper::Nothing::default();
        let (mut t, step) = (100., 0.05);
        let end = t + s.seconds;
        while t < end {
            v.draw(&mut nobody, t, &clock);
            nobody = Default::default();
            t += step;
        }
        if s.read > 0 {
            for _ in 0..s.read {
                v.turn_page(1, t);
            }
        }
        v.forget_words();
        for i in 0..60 {
            t += step;
            g.begin(v.k)?;
            v.draw(&mut g, t, &clock);
            p.draw(&mut g, (w as f32, h as f32), dots, v.k, &v.look, &facts, s.dark as i32 as f32 * 0.9, step as f32);
            if let (0, Some(by)) = (i, s.panel) {
                p.wheel(by, t);
            }
        }
        save(&folder.join(format!("{}.bmp", s.name)), w, h, &g.copy()?);
    }
    let face = g.typeface();
    std::fs::write(folder.join("graphics.txt"), format!("{}, {:.0} MB of pictures at the end\r\ntypeface {}\r\n", g.name, g.weight(), face)).ok();
    Ok(())
}

/// The simplest kind of picture file there is.
fn save(path: &Path, w: u32, h: u32, rgb: &[u8]) {
    let row = (w as usize * 3).next_multiple_of(4);
    let size = row * h as usize;
    let mut out = Vec::with_capacity(54 + size);
    out.extend(b"BM");
    for v in [54 + size as u32, 0, 54, 40, w, h, 24 << 16 | 1, 0, size as u32, 0, 0, 0, 0] {
        out.extend(v.to_le_bytes());
    }
    for y in (0..h as usize).rev() {
        let line = &rgb[y * w as usize * 3..(y + 1) * w as usize * 3];
        out.extend(line.chunks_exact(3).flat_map(|p| [p[2], p[1], p[0]]));
        out.resize(54 + row * (h as usize - y), 0);
    }
    let _ = std::fs::write(path, out);
}
