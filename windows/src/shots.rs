//! Pictures of every screen, for looking at when there's no laptop to hand. They're drawn by the same code as the real thing.

use crate::dates::Dated;
use crate::edit::Edit;
use crate::face::{Battery, Charge, Style};
use crate::gpu::Gpu;
use crate::look::{DateAt, Dim, Drift, Ink, Look, NightShow, Pulse, Turn};
use crate::mail::{samples, Mail};
use crate::page::{Asked, Facts, Sheet};
use crate::panel::Panel;
use crate::shell;
use crate::swim::{Habitat, World};
use crate::view::{Now, View};
use std::path::Path;
use windows::core::Result;

struct Shot {
    name: String,
    look: Look,
    people: usize,
    seconds: f64,
    dark: bool,
    /// Who's being read, from 1, or nobody.
    read: i32,
    panel: Option<f32>,
    /// One of the pages about the whole set-up.
    page: Option<fn(&mut Panel)>,
    /// Which tab of the words for changing it is open.
    edit: Option<usize>,
    minute: f64,
    clock: (i32, i32),
    /// How long after the minute changed.
    turned: Option<f64>,
    /// Touched here, and how long ago.
    touch: Option<(f32, f32, f64)>,
    visitor: Option<f64>,
}

/// Every screen there is. [only] picks those with that in their names.
fn list(only: Option<&str>) -> Vec<Shot> {
    let mut all = vec![];
    let mut add = |name: String, world, people, change: &dyn Fn(&mut Shot)| {
        #[rustfmt::skip]
        let mut s = Shot {
            name, look: Look { world, screen: 100, ..Look::default() }, people, seconds: 24., dark: false, read: 0, panel: None, page: None, edit: None, minute: 29_700_000. + 37., clock: (22, 41), turned: None,
            touch: None, visitor: None,
        };
        change(&mut s);
        if only.is_none_or(|o| s.name.contains(o)) {
            all.push(s);
        }
    };
    for w in World::ALL {
        let id = w.scene().id;
        let storm = w.scene().habitat == Habitat::Storm;
        add(id.into(), w, if storm { 3 } else { w.room().min(6) }, &|s| s.seconds = if w == World::Forest { 9. } else { 40. });
        add(format!("{id}-clock-only"), w, 0, &|_| {});
        add(format!("{id}-reading"), w, 3, &|s| s.read = 1);
        add(format!("{id}-dim"), w, 4, &|s| {
            s.dark = true;
            s.look.dim = Dim::Always;
        });
        for n in 1..=if w.scene().habitat.wild() || w == World::Great { w.room().min(6) as i32 } else { 0 } {
            add(format!("read-{id}-{n}"), w, 6, &|s| s.read = n);
        }
    }
    // The big ones by daylight, so to speak: each is caught just after its lightning.
    for w in [World::Clouds, World::Gale] {
        for n in 0..4 {
            add(format!("{}-lit-{n}", w.scene().id), w, 6, &|s| {
                s.seconds = 12.;
                s.touch = Some((300. + n as f32 * 130., 200., 0.9));
            });
        }
    }
    for (i, style) in Style::ALL.iter().enumerate() {
        let w = [World::Ocean, World::Deep, World::Koi, World::Moths][i % 4];
        add(format!("style-{}", style.id()), w, 2, &|s| {
            s.look.set_own(|o| o.style = *style);
            s.look.date = i % 3 == 0;
        });
    }
    for (i, b) in Battery::ALL.iter().enumerate() {
        let style = [Style::Glass, Style::Stacked, Style::Orbits, Style::Serif][i % 4];
        add(format!("battery-{}", b.id()), World::Deep, 1, &|s| {
            s.look.set_own(|o| (o.battery, o.style) = (*b, if *b == Battery::Colon { Style::Glass } else { style }))
        });
    }
    for (turn, id) in [(Turn::Roll, "roll"), (Turn::Fade, "fade"), (Turn::Sink, "sink"), (Turn::Dust, "dust")] {
        for style in [Style::Glass, Style::Serif] {
            add(format!("turn-{id}-{}", style.id()), World::Deep, 0, &|s| {
                s.look.turn = turn;
                s.look.set_own(|o| o.style = style);
                s.turned = Some(if turn == Turn::Dust { 0.55 } else { 0.25 });
            });
        }
    }
    for (i, d) in Dated::ALL.iter().enumerate() {
        let w = [World::Ocean, World::Koi, World::Orbit, World::Hole, World::Moths, World::Clouds, World::Great, World::Deep, World::Forest][i];
        let at = [
            DateAt::Under,
            DateAt::LowRight,
            DateAt::TopLeft,
            DateAt::Under,
            DateAt::Above,
            DateAt::TopRight,
            DateAt::Under,
            DateAt::LowLeft,
            DateAt::Above,
        ][i];
        add(format!("date-{}", d.id()), w, 1, &|s| {
            s.look.date = true;
            s.look.drift = [Drift::Just, Drift::Little, Drift::Far, Drift::All][i % 4];
            s.look.set_own(|o| (o.date.style, o.date.at, o.date.size) = (*d, at, [100, 140][i % 2]));
        });
    }
    for tab in 0..9 {
        let w = [World::Forest, World::Ocean, World::Koi, World::Deep, World::Hole, World::Moths, World::Koi, World::Orbit, World::Gale][tab];
        add(format!("edit-{tab}"), w, 3, &|s| {
            s.edit = Some(tab);
            s.look.set_own(|o| o.x = if tab == 1 { 60 } else { 0 });
            s.look.date = tab == 2;
            if tab == 8 {
                s.look.keep(None);
                s.look.date = true;
                s.look.keep(None);
            }
        });
    }
    add("edit-dim".into(), World::Ocean, 3, &|s| {
        (s.edit, s.dark) = (Some(3), true);
        s.look.dim = Dim::Always;
    });
    add("setup".into(), World::Ocean, 3, &|s| s.panel = Some(0.));
    add("setup-lower".into(), World::Koi, 3, &|s| s.panel = Some(700.));
    add("setup-asked".into(), World::Koi, 3, &|s| {
        s.panel = Some(0.);
        s.page = Some(|p: &mut Panel| {
            p.ask(Asked { pack: crate::kit::read(include_str!("from_phone.vigil")).unwrap(), when: "today at 23:40".into(), older: true })
        });
    });
    add("setup-laptop".into(), World::Hole, 3, &|s| {
        s.panel = Some(0.);
        s.page = Some(|p: &mut Panel| {
            p.ask(Asked {
                pack: crate::kit::read(&crate::kit::write(&Look::default().kit(), "laptop", 1, true)).unwrap(),
                when: "yesterday at 09:12".into(),
                older: false,
            })
        });
    });
    add("setup-send".into(), World::Ocean, 3, &|s| {
        s.panel = Some(0.);
        s.page = Some(|p: &mut Panel| p.to(Sheet::Send));
    });
    add("setup-backups".into(), World::Forest, 3, &|s| {
        s.panel = Some(0.);
        s.page = Some(|p: &mut Panel| p.to(Sheet::Backups));
    });
    add("setup-back".into(), World::Moths, 3, &|s| {
        s.panel = Some(0.);
        s.page = Some(|p: &mut Panel| p.to(Sheet::PutBack(1)));
    });
    add("setup-said".into(), World::Deep, 3, &|s| {
        s.panel = Some(0.);
        s.page = Some(|p: &mut Panel| p.say("Saved."));
    });
    add("setup-middle".into(), World::Ocean, 3, &|s| s.panel = Some(330.));
    add("matching".into(), World::Moths, 5, &|s| {
        (s.look.matching, s.look.name_ink) = (true, Ink::Clock);
        s.look.set_colours(vec![0xFF5FB0]);
        s.look.pulse = Pulse::Off;
    });
    add("names-only".into(), World::Ocean, 4, &|s| {
        s.dark = true;
        s.look.dim = Dim::Always;
        s.look.night_show = NightShow::Names;
    });
    add("orbit-noon".into(), World::Orbit, 2, &|s| s.clock = (12, 34));
    add("deep-moved".into(), World::Deep, 3, &|s| s.minute += 96.);
    add("koi-touched".into(), World::Koi, 4, &|s| s.touch = Some((500., 300., 1.1)));
    add("ocean-touched".into(), World::Ocean, 3, &|s| s.touch = Some((820., 520., 0.4)));
    add("ocean-visitor".into(), World::Ocean, 0, &|s| s.visitor = Some(34.));
    all
}

pub fn take(folder: &Path, w: u32, h: u32, only: Option<&str>) -> Result<()> {
    let mut g = Gpu::new(|| {})?;
    g.patient = true;
    g.canvas(w, h)?;
    let dots = h as f32 / 900.;
    let size = (w as f32, h as f32);
    let mut notes = vec![];
    for s in list(only) {
        let (mut v, mut p, mut e) = (View::new(s.look), Panel::default(), Edit::default());
        v.dark = s.dark;
        v.seed = 7;
        v.power(Some(Charge { level: 0.63, charging: true, minutes: Some(48), held: false }));
        let people: Vec<Mail> = samples().into_iter().take(s.people).collect();
        v.set_mail(people);
        if s.panel.is_some() {
            p.show(0.);
        }
        if let Some(f) = s.page {
            f(&mut p);
        }
        v.resize(p.room(w as f32, dots), h as f32);
        g.gain = v.look.screen as f32 / 100.;
        let facts = Facts {
            lux: Some(140.),
            version: env!("VIGIL_VERSION").into(),
            kept: vec![
                ("today at 21:15".into(), "Every day".into()),
                ("yesterday at 08:02".into(), "Before a new set-up".into()),
                ("26 December 2026 at 19:40".into(), "Saved by you".into()),
            ],
            ..Facts::default()
        };
        let (hour, past) = s.clock;
        let day = shell::clock(true).date.as_ref().clone();
        let now = |past| Now { minute: s.minute, hour, past, day: true, date: std::rc::Rc::new(day.clone()) };
        let mut clock = now(past);
        // Most of it needn't really be drawn, only lived through.
        let (mut t, step) = (100., 0.05);
        let end = t + s.seconds;
        while t < end {
            v.draw(&mut crate::paper::Nothing::default(), t, &clock);
            t += step;
        }
        if let Some(tab) = s.edit {
            e.show(0.);
            e.go(tab);
            v.edit(true, t);
        }
        for _ in 0..s.read {
            v.turn_page(1, t);
        }
        if s.visitor.is_some() {
            v.pass_by();
        }
        v.forget_words();
        // Long enough for its pictures to load, and for whatever's being shown to happen.
        let more = s.visitor.unwrap_or(3.);
        let end = t + more;
        let mut first = true;
        let mut nobody = crate::paper::Nothing::default();
        while t < end {
            let was = t;
            t += step;
            let happens = |ago: f64| was <= end - ago && t > end - ago;
            if s.turned.is_some_and(happens) {
                clock = now(past + 1);
            }
            if let Some((x, y, _)) = s.touch.filter(|q| happens(q.2)) {
                let (x, y) = (x * v.k, y * v.k);
                v.press(x, y, t);
                v.forget();
            }
            // Only the first really has to be drawn, so that its pictures load, and then the last few.
            let real = first || t > end - step * 4.;
            if t > end - step * 4. && was <= end - step * 4. {
                v.forget_words();
            }
            if !real {
                if nobody.drawn == 0 {
                    v.forget_words();
                }
                v.draw(&mut nobody, t, &clock);
                e.draw(&mut nobody, size, dots, v.k, &v.look, &facts, 0., step as f32);
                if let Some(y) = e.above() {
                    v.above(y);
                }
                p.draw(&mut nobody, size, dots, v.k, &v.look, &facts, 0., step as f32);
                continue;
            }
            g.begin(v.k)?;
            v.draw(&mut g, t, &clock);
            let night = s.dark as i32 as f32 * 0.9;
            e.draw(&mut g, size, dots, v.k, &v.look, &facts, night, step as f32);
            p.draw(&mut g, size, dots, v.k, &v.look, &facts, night, step as f32);
            if let (true, Some(by)) = (std::mem::take(&mut first), s.panel) {
                p.hands.wheel(by, t);
            }
        }
        save(&folder.join(format!("{}.bmp", s.name)), w, h, &g.copy()?);
        notes.push(format!("{} {:.0} MB", s.name, g.weight()));
    }
    let face = g.typeface();
    std::fs::write(folder.join("graphics.txt"), format!("{}\r\ntypeface {}\r\n{}\r\n", g.name, face, notes.join("\r\n"))).ok();
    Ok(())
}

/// How evenly every scene and every clock wears the screen: thirty days of real minutes with nobody waiting, drawn small,
/// added up as light and not as signal. 1 would be a dot that's fully lit and never goes off.
pub fn wear(folder: &Path) -> Result<()> {
    let (w, h) = (720, 450);
    let mut g = Gpu::new(|| {})?;
    g.patient = true;
    g.canvas(w, h)?;
    let light: Vec<f32> = (0..256).map(|v| (v as f32 / 255.).powf(2.2)).collect();
    let mut lines = vec![];
    let scenes = World::ALL.iter().map(|w| (*w, Style::Glass, Battery::Off));
    let clocks = Style::ALL.iter().map(|s| (World::Deep, *s, Battery::Off));
    let batteries = Battery::ALL.iter().map(|b| (World::Deep, Style::Glass, *b));
    for (world, style, battery) in scenes.chain(clocks).chain(batteries) {
        let mut look = Look { world, screen: 100, ..Look::default() };
        look.set_own(|o| (o.style, o.battery) = (style, battery));
        let mut v = View::new(look);
        v.power(Some(Charge { level: 0.8, charging: true, minutes: None, held: true }));
        v.resize(w as f32, h as f32);
        let (mut all, mut n, mut t) = (vec![0f32; (w * h * 3) as usize], 0, 0.);
        for m in (0..30 * 1440).step_by(97) {
            let clock = Now { minute: 29_700_000. + m as f64, hour: m / 60 % 24, past: m % 60, day: true, date: Default::default() };
            v.open();
            for _ in 0..60 {
                t += 0.1;
                v.draw(&mut crate::paper::Nothing::default(), t, &clock);
            }
            v.forget_words();
            g.begin(v.k)?;
            v.draw(&mut g, t + 0.01, &clock);
            all.iter_mut().zip(g.copy()?).for_each(|(a, p)| *a += light[p as usize]);
            n += 1;
        }
        all.iter_mut().for_each(|a| *a /= n as f32);
        let average = all.iter().sum::<f32>() / all.len() as f32;
        all.sort_by(f32::total_cmp);
        let (hot, top) = (all[all.len() - 1], all[all.len() - all.len() / 1000]);
        lines.push(format!(
            "{:8} {:8} {:8} hottest spot {hot:.3}  top 0.1% {top:.3}  average {average:.4}",
            world.scene().id,
            style.id(),
            battery.id()
        ));
        std::fs::write(folder.join("wear.txt"), lines.join("\r\n") + "\r\n").ok();
    }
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
