//! Turns what Windows says is waiting into one creature for each person or app. It's only ever in memory.

/// One notification, as Windows gives it.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Note {
    pub id: u32,
    /// Which app it's from, as Windows knows it and as people do.
    pub app: String,
    pub label: String,
    pub words: Vec<String>,
    pub time: i64,
}

/// Everything waiting from one person or one app, which is one creature.
#[derive(Clone, Debug, PartialEq)]
pub struct Mail {
    pub key: String,
    pub name: String,
    pub lines: Vec<String>,
    pub ids: Vec<u32>,
    pub time: i64,
}

/// Apps where the first line is who it's from. Windows doesn't say which those are, so this has to know them.
const PEOPLE: [&str; 21] = [
    "whatsapp",
    "telegram",
    "signal",
    "discord",
    "slack",
    "msteams",
    "microsoftteams",
    "skype",
    "messenger",
    "instagram",
    "messages",
    "yourphone",
    "phonelink",
    "outlook",
    "windowscommunicationsapps",
    "thunderbird",
    "proton",
    "zoom",
    "viber",
    "wechat",
    "element",
];

fn person(app: &str, label: &str) -> bool {
    let squash = |s: &str| s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect::<String>();
    let (app, label) = (squash(app), squash(label));
    PEOPLE.iter().any(|p| app.contains(p) || label.contains(p))
}

pub fn sort(mut all: Vec<Note>) -> Vec<Mail> {
    all.sort_by_key(|n| (n.time, n.id));
    let mut out: Vec<Mail> = vec![];
    for n in all {
        let words: Vec<String> = n.words.iter().map(|w| w.trim().to_string()).filter(|w| !w.is_empty()).collect();
        let label = if n.label.trim().is_empty() { short(&n.app) } else { n.label.trim().to_string() };
        let (name, line) = match &words[..] {
            [] => continue,
            [who, said @ ..] if !said.is_empty() && person(&n.app, &label) => (who.clone(), said.join("\n")),
            all => (label.clone(), all.iter().filter(|w| **w != label).cloned().collect::<Vec<_>>().join("\n")),
        };
        if line.is_empty() {
            continue;
        }
        let key = if name == label { n.app.clone() } else { format!("{}|{name}", n.app) };
        match out.iter_mut().find(|m| m.key == key) {
            Some(m) => {
                m.ids.push(n.id);
                m.time = n.time;
                if !m.lines.contains(&line) {
                    m.lines.push(line);
                }
                if m.lines.len() > 8 {
                    m.lines.remove(0);
                }
            }
            None => out.push(Mail { key, name, lines: vec![line], ids: vec![n.id], time: n.time }),
        }
    }
    out.sort_by_key(|m| m.time);
    out
}

/// Something readable from an app that hasn't said what it's called.
fn short(app: &str) -> String {
    let end = app.rsplit(['\\', '/', '!', '.']).find(|p| !p.is_empty() && !p.eq_ignore_ascii_case("exe") && !p.eq_ignore_ascii_case("app"));
    end.unwrap_or("Windows").split('_').next().unwrap_or("Windows").to_string()
}

pub fn samples() -> Vec<Mail> {
    let one = |n: u32, name: &str, lines: &[&str]| Mail {
        key: format!("sample:{n}"),
        name: name.into(),
        lines: lines.iter().map(|l| l.to_string()).collect(),
        ids: vec![],
        time: 0,
    };
    vec![
        one(0, "Alex", &["Are you still up for Thursday?"]),
        one(1, "Family group", &["Mum: Who has the big casserole dish?", "Sam: Asking for a friend who may have broken theirs."]),
        one(2, "Calendar", &["Dentist\nTomorrow at 10:15"]),
        one(3, "Parcels", &["Your parcel is out for delivery and should arrive before noon."]),
        one(4, "Sam", &["Found your charger, it was in my coat the whole time"]),
        one(5, "Library", &["Two of your books are due back on Friday."]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    fn note(id: u32, app: &str, label: &str, words: &[&str]) -> Note {
        Note { id, app: app.into(), label: label.into(), words: words.iter().map(|w| w.to_string()).collect(), time: id as i64 }
    }

    #[test]
    fn people_are_told_apart_and_apps_are_not() {
        let m = sort(vec![
            note(1, "5319275A.WhatsAppDesktop_cv1g1gvanyjgm!App", "WhatsApp", &["Alex", "Hello"]),
            note(2, "5319275A.WhatsAppDesktop_cv1g1gvanyjgm!App", "WhatsApp", &["Sam", "Hi"]),
            note(3, "5319275A.WhatsAppDesktop_cv1g1gvanyjgm!App", "WhatsApp", &["Alex", "Still there?"]),
            note(4, "Backup", "Backup", &["Finished", "All 20 files"]),
            note(5, "Backup", "Backup", &["Started", "20 files"]),
        ]);
        let names: Vec<_> = m.iter().map(|m| (m.name.as_str(), m.lines.len(), m.ids.clone())).collect();
        assert_eq!(vec![("Sam", 1, vec![2]), ("Alex", 2, vec![1, 3]), ("Backup", 2, vec![4, 5])], names);
        assert_eq!("Finished\nAll 20 files", m[2].lines[0]);
    }

    #[test]
    fn odd_ones_are_still_readable() {
        let m = sort(vec![
            note(1, "C:\\Tools\\Thing.exe", "", &["Done", ""]),
            note(2, "Contoso.Notes_8wekyb3d8bbwe!App", " ", &["Saved"]),
            note(3, "x", "x", &[]),
            note(4, "x", "x", &["x"]),
            note(5, "a", "WhatsApp", &["Only a title"]),
        ]);
        assert_eq!(vec!["Thing", "Notes", "WhatsApp"], m.iter().map(|m| m.name.as_str()).collect::<Vec<_>>());
    }

    #[test]
    fn a_chatty_app_doesnt_grow_for_ever() {
        let m = sort((0..100).map(|i| note(i, "Chat", "Chat", &[&format!("Line {i}")])).collect());
        assert_eq!((1, 8, 100), (m.len(), m[0].lines.len(), m[0].ids.len()));
        assert_eq!("Line 99", m[0].lines[7]);
    }
}
