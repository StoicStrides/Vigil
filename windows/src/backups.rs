//! Copies of the whole set-up. Vigil keeps some for itself, and puts one a day in a folder as well if you've chosen one,
//! where they outlive the app. Nothing's written unless something's changed.

use crate::kit::{self, Pack, END, MOST};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// How many Vigil keeps for itself, and how many days' worth in a folder.
const KEPT: usize = 20;
const OUTSIDE: usize = 30;
const DAY: i64 = 20 * 3_600_000;
const START: &str = "Vigil backup ";
const NAME: &str = "Vigil set-up";

/// One that Vigil's kept for itself. [why] says what it was for.
#[derive(Clone, Debug, PartialEq)]
pub struct Copy {
    pub file: PathBuf,
    pub time: i64,
    pub why: String,
}

/// The newest comes first.
pub fn all(home: &Path) -> Vec<Copy> {
    let mut all: Vec<Copy> = fs::read_dir(home)
        .into_iter()
        .flatten()
        .filter_map(|f| {
            let file = f.ok()?.path();
            let (time, why) = file.file_name()?.to_str()?.strip_suffix(END)?.split_once(' ')?;
            let time = time.bytes().all(|b| b.is_ascii_digit()).then(|| time.parse().ok())??;
            Some(Copy { time, why: why.into(), file })
        })
        .collect();
    all.sort_by_key(|c| std::cmp::Reverse(c.time));
    all
}

/// Never a half-written one: it only gets its name once it's all there.
fn write(half: &Path, to: &Path, text: &str) -> bool {
    let done = (|| {
        let mut f = fs::File::create(half)?;
        f.write_all(text.as_bytes())?;
        f.sync_all()?;
        drop(f);
        fs::rename(half, to)
    })();
    if done.is_err() {
        let _ = fs::remove_file(half);
    }
    done.is_ok()
}

/// Keeps a copy now. The newest [KEPT] stay.
pub fn keep(home: &Path, text: &str, why: &str, now: i64) -> bool {
    if fs::create_dir_all(home).is_err() {
        return false;
    }
    let mut time = now;
    while all(home).iter().any(|c| c.time == time) {
        time += 1;
    }
    let ok = write(&home.join("half"), &home.join(format!("{time} {why}{END}")), text);
    if ok {
        for old in all(home).into_iter().skip(KEPT) {
            let _ = fs::remove_file(old.file);
        }
    }
    ok
}

/// Whether it's been a day, and something's changed since the last one.
pub fn due(home: &Path, changed: i64, now: i64) -> bool {
    let last = all(home).first().map_or(0, |c| c.time);
    changed > last && now - last > DAY
}

/// Whether this is one of the files that [outside] makes, and nothing else that's in the same folder.
fn ours(name: &str) -> bool {
    let day = name.strip_prefix(START).and_then(|n| n.strip_suffix(END)).unwrap_or("");
    day.len() == 10 && day.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() })
}

/// Today's copy in the folder that was chosen, where [day] is like 2026-12-29. Only files that Vigil named are ever replaced
/// or cleared away.
pub fn outside(folder: &Path, text: &str, day: &str) -> bool {
    let name = format!("{START}{day}{END}");
    if !folder.is_dir() || !ours(&name) || !write(&folder.join(format!("{name}.part")), &folder.join(&name), text) {
        return false;
    }
    let there = fs::read_dir(folder).into_iter().flatten().flatten();
    let mut there: Vec<PathBuf> =
        there.map(|f| f.path()).filter(|f| f.is_file() && f.file_name().and_then(|n| n.to_str()).is_some_and(ours)).collect();
    there.sort();
    for old in there.iter().rev().skip(OUTSIDE) {
        let _ = fs::remove_file(old);
    }
    true
}

/// Opens a set-up, wherever it's from.
pub fn read(file: &Path) -> Result<Pack, String> {
    let mut b = vec![];
    let f = fs::File::open(file).and_then(|f| f.take(MOST as u64 + 1).read_to_end(&mut b));
    if f.is_err() {
        return Err("Vigil couldn't open that file.".into());
    }
    if b.len() > MOST {
        return Err("That's too big to be a Vigil set-up.".into());
    }
    kit::read(&String::from_utf8_lossy(&b))
}

/// Puts the set-up in [folder], ready to be sent, and gives back where. One that's come from another device may be waiting
/// there under the same name, so only this laptop's own last one is ever replaced.
pub fn send(folder: &Path, text: &str) -> Option<PathBuf> {
    for n in 1..100 {
        let name = if n == 1 { format!("{NAME}{END}") } else { format!("{NAME} ({n}){END}") };
        let to = folder.join(&name);
        if !to.exists() || read(&to).is_ok_and(|p| p.device == "laptop") {
            return write(&folder.join(format!("{name}.part")), &to, text).then_some(to);
        }
    }
    None
}

/// For when Vigil's being uninstalled. Only what it made itself goes.
pub fn clear(home: &Path) {
    all(home).into_iter().map(|c| c.file).chain([home.join("half")]).for_each(|f| {
        let _ = fs::remove_file(f);
    });
    // This only works if there's nothing else in there.
    let _ = fs::remove_dir(home);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::Look;

    struct Folder(PathBuf);
    impl Folder {
        fn new(name: &str) -> Folder {
            let f = std::env::temp_dir().join(format!("vigil-test-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&f);
            fs::create_dir_all(&f).unwrap();
            Folder(f)
        }
        fn names(&self) -> Vec<String> {
            let mut n: Vec<String> = fs::read_dir(&self.0).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect();
            n.sort();
            n
        }
    }
    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn text(device: &str) -> String {
        kit::write(&Look::default().kit(), device, 7, true)
    }

    #[test]
    fn the_newest_twenty_stay() {
        let f = Folder::new("kept");
        let home = f.0.join("backups");
        for n in 0..25 {
            assert!(keep(&home, &text("laptop"), "Every day", 1000 + n));
        }
        assert!(keep(&home, &text("laptop"), "Saved by you", 1024), "two in the same moment");
        let all = all(&home);
        assert_eq!((20, 1025, "Saved by you"), (all.len(), all[0].time, all[0].why.as_str()));
        assert_eq!("laptop", read(&all[19].file).unwrap().device);
        fs::write(home.join("mine.txt"), "x").unwrap();
        clear(&home);
        assert!(super::all(&home).is_empty() && home.join("mine.txt").exists());
    }

    #[test]
    fn if_it_cant_be_written_it_says_so() {
        let f = Folder::new("full");
        fs::write(f.0.join("backups"), "a file where the folder should be").unwrap();
        assert!(!keep(&f.0.join("backups"), &text("laptop"), "Before a new set-up", 5));
        assert!(!outside(&f.0.join("not there"), &text("laptop"), "2026-12-29"));
    }

    #[test]
    fn once_a_day_and_only_if_something_changed() {
        let f = Folder::new("due");
        let hour = 3_600_000;
        assert!(!due(&f.0, 0, 100 * hour), "nothing has ever changed");
        assert!(due(&f.0, 1, 100 * hour));
        assert!(keep(&f.0, &text("laptop"), "Every day", 100 * hour));
        assert!(!due(&f.0, 101 * hour, 110 * hour));
        assert!(due(&f.0, 101 * hour, 121 * hour));
        assert!(!due(&f.0, 99 * hour, 200 * hour));
    }

    #[test]
    fn in_a_folder_only_its_own_files_are_ever_touched() {
        let f = Folder::new("outside");
        let theirs =
            ["Vigil backup notes.vigil", "Vigil backup 2020-01-01.txt", "Vigil set-up.vigil", "holiday.jpg", "Vigil backup 2020-1-1111.vigil"];
        theirs.iter().for_each(|n| fs::write(f.0.join(n), "theirs").unwrap());
        for d in 1..=31 {
            assert!(outside(&f.0, &text("laptop"), &format!("2026-01-{d:02}")));
        }
        for d in 1..=3 {
            assert!(outside(&f.0, &text("laptop"), &format!("2026-02-{d:02}")));
            assert!(outside(&f.0, &text("laptop"), &format!("2026-02-{d:02}")), "one for each day");
        }
        let names = f.names();
        assert_eq!(30, names.iter().filter(|n| ours(n)).count());
        assert!(names.contains(&"Vigil backup 2026-01-05.vigil".into()) && !names.contains(&"Vigil backup 2026-01-04.vigil".into()));
        assert!(theirs.iter().all(|n| fs::read_to_string(f.0.join(n)).unwrap() == "theirs"));
        assert_eq!(35, names.len(), "nothing half-written is left: {names:?}");
        assert!(!outside(&f.0, "x", "../../2026"), "the day is only ever a day");
    }

    #[test]
    fn a_folder_that_was_chosen_is_where_they_go() {
        // Everything that happens once somebody's chosen one: it's remembered, it's still right after a restart, and today's
        // copy lands there without touching what else there is.
        let f = Folder::new("chosen");
        // Windows can't have one that ends in a space, but it can have one that starts with it.
        for name in ["Copies", "My files = safe; 50% é 🐋", " a.b", if cfg!(windows) { "c" } else { "c " }] {
            let there = f.0.join(name);
            fs::create_dir_all(&there).unwrap();
            fs::write(there.join("theirs.txt"), "theirs").unwrap();
            let mut l = Look::default();
            l.use_folder(&there);
            let l = Look::load(&l.save());
            assert_eq!(there, Path::new(&l.folder), "it's the same place after a restart");
            assert!(outside(Path::new(&l.folder), &kit::write(&l.kit(), "laptop", 7, true), "2026-12-29"));
            assert_eq!("laptop", read(&there.join("Vigil backup 2026-12-29.vigil")).unwrap().device);
            assert_eq!(2, fs::read_dir(&there).unwrap().count());
        }
        // Where backups go never leaves this laptop.
        let mut l = Look::default();
        l.use_folder(&f.0);
        assert!(!kit::write(&l.kit(), "laptop", 7, true).contains("vigil-test"));
    }

    #[test]
    fn sending_never_replaces_what_came_from_another_device() {
        let f = Folder::new("send");
        assert_eq!("Vigil set-up.vigil", send(&f.0, &text("laptop")).unwrap().file_name().unwrap());
        assert_eq!("Vigil set-up.vigil", send(&f.0, &text("laptop")).unwrap().file_name().unwrap());
        fs::write(f.0.join("Vigil set-up.vigil"), text("phone")).unwrap();
        assert_eq!("Vigil set-up (2).vigil", send(&f.0, &text("laptop")).unwrap().file_name().unwrap());
        assert_eq!("phone", read(&f.0.join("Vigil set-up.vigil")).unwrap().device);
        assert_eq!(2, f.names().len());
    }

    #[test]
    fn a_file_thats_too_big_is_turned_away_without_reading_it_all() {
        let f = Folder::new("big");
        let big = f.0.join("big.vigil");
        fs::write(&big, " ".repeat(MOST + 10)).unwrap();
        assert!(read(&big).unwrap_err().contains("too big"));
        assert!(read(&f.0.join("nothing.vigil")).is_err() && read(&f.0).is_err());
        fs::write(&big, [0xFF, 0xFE, 0, 1]).unwrap();
        assert!(read(&big).is_err());
    }
}
