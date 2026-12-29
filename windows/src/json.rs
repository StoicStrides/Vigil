//! Just enough JSON for a set-up file. It's strict about what it reads and gives up on anything too deep, because a file can
//! come from anywhere.

use std::collections::BTreeMap;
use std::fmt::Write;

pub type Map = BTreeMap<String, Json>;

#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Flag(bool),
    Num(f64),
    Text(String),
    List(Vec<Json>),
    Map(Map),
}

/// Nothing that Vigil writes is anywhere near this deep.
const DEEP: usize = 32;

impl Json {
    pub fn read(text: &str) -> Option<Json> {
        let mut r = Reader { b: text.strip_prefix('\u{feff}').unwrap_or(text).as_bytes(), at: 0 };
        let v = r.value(0)?;
        r.gap();
        (r.at == r.b.len()).then_some(v)
    }
    pub fn map(&self) -> Option<&Map> {
        if let Json::Map(m) = self {
            Some(m)
        } else {
            None
        }
    }
    pub fn list(&self) -> &[Json] {
        if let Json::List(l) = self {
            l
        } else {
            &[]
        }
    }
    pub fn put(&self, out: &mut String, deep: usize) {
        let gap = |out: &mut String, n: usize| {
            out.push('\n');
            (0..n).for_each(|_| out.push(' '));
        };
        match self {
            Json::Null => out.push_str("null"),
            Json::Flag(b) => out.push_str(if *b { "true" } else { "false" }),
            Json::Num(n) if n.fract() == 0. && n.abs() < 9e15 => write!(out, "{}", *n as i64).unwrap(),
            Json::Num(n) if n.is_finite() => write!(out, "{n}").unwrap(),
            Json::Num(_) => out.push_str("null"),
            Json::Text(t) => quote(out, t),
            Json::List(l) if l.is_empty() => out.push_str("[]"),
            Json::List(l) => {
                out.push('[');
                for (i, v) in l.iter().enumerate() {
                    out.push_str(if i > 0 { "," } else { "" });
                    gap(out, deep + 1);
                    v.put(out, deep + 1);
                }
                gap(out, deep);
                out.push(']');
            }
            Json::Map(m) if m.is_empty() => out.push_str("{}"),
            Json::Map(m) => {
                out.push('{');
                for (i, (k, v)) in m.iter().enumerate() {
                    out.push_str(if i > 0 { "," } else { "" });
                    gap(out, deep + 1);
                    quote(out, k);
                    out.push_str(": ");
                    v.put(out, deep + 1);
                }
                gap(out, deep);
                out.push('}');
            }
        }
    }
}

fn quote(out: &mut String, t: &str) {
    out.push('"');
    for c in t.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            // The last two would end a line for some readers.
            c if c < ' ' || c == '\u{2028}' || c == '\u{2029}' => write!(out, "\\u{:04x}", c as u32).unwrap(),
            c => out.push(c),
        }
    }
    out.push('"');
}

struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}
impl Reader<'_> {
    fn gap(&mut self) {
        while self.b.get(self.at).is_some_and(|c| matches!(c, b' ' | b'\n' | b'\r' | b'\t')) {
            self.at += 1;
        }
    }
    fn next(&mut self) -> Option<u8> {
        self.gap();
        self.b.get(self.at).copied()
    }
    fn eat(&mut self, c: u8) -> bool {
        let there = self.next() == Some(c);
        self.at += there as usize;
        there
    }
    fn word(&mut self, w: &str, v: Json) -> Option<Json> {
        self.b[self.at..].starts_with(w.as_bytes()).then(|| {
            self.at += w.len();
            v
        })
    }
    fn value(&mut self, deep: usize) -> Option<Json> {
        if deep > DEEP {
            return None;
        }
        match self.next()? {
            b'{' => {
                self.at += 1;
                let mut m = Map::new();
                if self.eat(b'}') {
                    return Some(Json::Map(m));
                }
                loop {
                    self.next()?;
                    let k = self.text()?;
                    if !self.eat(b':') {
                        return None;
                    }
                    m.insert(k, self.value(deep + 1)?);
                    if self.eat(b'}') {
                        return Some(Json::Map(m));
                    }
                    if !self.eat(b',') {
                        return None;
                    }
                }
            }
            b'[' => {
                self.at += 1;
                let mut l = vec![];
                if self.eat(b']') {
                    return Some(Json::List(l));
                }
                loop {
                    l.push(self.value(deep + 1)?);
                    if self.eat(b']') {
                        return Some(Json::List(l));
                    }
                    if !self.eat(b',') {
                        return None;
                    }
                }
            }
            b'"' => self.text().map(Json::Text),
            b't' => self.word("true", Json::Flag(true)),
            b'f' => self.word("false", Json::Flag(false)),
            b'n' => self.word("null", Json::Null),
            _ => {
                let from = self.at;
                while self.b.get(self.at).is_some_and(|c| matches!(c, b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')) {
                    self.at += 1;
                }
                let t = std::str::from_utf8(&self.b[from..self.at]).ok()?;
                t.starts_with(|c: char| c == '-' || c.is_ascii_digit()).then_some(())?;
                t.parse().ok().map(Json::Num)
            }
        }
    }
    fn four(&mut self) -> Option<u32> {
        let t = std::str::from_utf8(self.b.get(self.at..self.at + 4)?).ok()?;
        self.at += 4;
        t.bytes().all(|c| c.is_ascii_hexdigit()).then(|| u32::from_str_radix(t, 16).ok())?
    }
    fn text(&mut self) -> Option<String> {
        if self.b.get(self.at) != Some(&b'"') {
            return None;
        }
        self.at += 1;
        let mut out = vec![];
        loop {
            let c = *self.b.get(self.at)?;
            self.at += 1;
            match c {
                b'"' => return String::from_utf8(out).ok(),
                b'\\' => {
                    let e = *self.b.get(self.at)?;
                    self.at += 1;
                    let c = match e {
                        b'"' | b'\\' | b'/' => e as char,
                        b'n' => '\n',
                        b't' => '\t',
                        b'r' => '\r',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'u' => {
                            let a = self.four()?;
                            let whole = if (0xD800..0xDC00).contains(&a) && self.b[self.at..].starts_with(b"\\u") {
                                self.at += 2;
                                let b = self.four()?;
                                if (0xDC00..0xE000).contains(&b) {
                                    0x10000 + ((a - 0xD800) << 10) + (b - 0xDC00)
                                } else {
                                    0xFFFD
                                }
                            } else {
                                a
                            };
                            char::from_u32(whole).unwrap_or('\u{fffd}')
                        }
                        _ => return None,
                    };
                    out.extend(c.encode_utf8(&mut [0; 4]).as_bytes());
                }
                c if c < b' ' => return None,
                c => out.push(c),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_goes_out_comes_back() {
        let t = r#"{"a":[1,-2.5,true,null,"x \"y\" \\ \n é 🐋"],"b":{},"c":[],"d":1798504709948}"#;
        let v = Json::read(t).unwrap();
        let mut out = String::new();
        v.put(&mut out, 0);
        assert_eq!(Some(v), Json::read(&out));
        assert!(out.contains("1798504709948") && out.contains("-2.5"));
        assert_eq!(Some(Json::Text("🐋/é\u{fffd}".into())), Json::read(r#""\ud83d\udc0b\/\u00e9\ud800""#));
    }

    #[test]
    fn anything_else_is_turned_away() {
        for t in [
            "",
            " ",
            "{",
            "[1,]",
            "{\"a\"}",
            "{\"a\":1,}",
            "{a:1}",
            "tru",
            "1 2",
            "\"a",
            "\"\\x\"",
            "\"\n\"",
            "--1",
            "+1",
            "1e",
            "[1]]",
            "\"\\u12\"",
            "\"\\u+123\"",
            "NaN",
            "'a'",
        ] {
            assert_eq!(None, Json::read(t), "{t}");
        }
        assert_eq!(None, Json::read(&"[".repeat(100_000)), "too deep, but it doesn't fall over");
        assert!(Json::read(&format!("{}{}", "[".repeat(30), "]".repeat(30))).is_some());
    }

    #[test]
    fn nonsense_never_makes_it_fall_over() {
        let t = r#"{"vigil":1,"settings":{"scene":"koi","x":[1,2,{"y":"\u00e9"}]},"n":-1.5e3}"#.as_bytes();
        let mut l = crate::geom::Luck::new(4);
        for _ in 0..20_000 {
            let mut b = t.to_vec();
            for _ in 0..1 + (l.next() * 4.) as usize {
                let i = (l.next() * b.len() as f32) as usize;
                b[i] = (l.next() * 255.) as u8;
            }
            b.truncate((l.next() * 1.4 * b.len() as f32) as usize);
            let _ = Json::read(&String::from_utf8_lossy(&b));
        }
    }
}
