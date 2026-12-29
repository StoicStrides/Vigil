//! Puts the pictures and the typeface inside the program, so that it's one file with nothing to lose. The creatures, the
//! scenes and the numbers are the phone's own. Only the trees are different, because this screen is taller.

use std::{env, fs, io::Write, path::Path};

fn main() {
    let here = env::var("CARGO_MANIFEST_DIR").unwrap();
    let here = Path::new(&here);
    let phone = here.join("../app/src/main");
    // Name, where it is, and whether it's one of ours.
    let mut all: Vec<(String, String, bool)> = vec![];
    let mut add = |dir: std::path::PathBuf, name: &str, ours: bool| {
        println!("cargo:rerun-if-changed={}", dir.display());
        for f in fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
            let path = f.unwrap().path();
            let file = path.file_name().unwrap().to_str().unwrap().to_string();
            // Everything's a picture but one, which says where each point of the black hole's picture sees its disc.
            let Some(stem) = file.strip_suffix(".webp").or(file.strip_suffix(".bin")) else { continue };
            let name = format!("{name}/{stem}");
            if !all.iter().any(|a| a.0 == name) {
                all.push((name, path.canonicalize().unwrap().to_str().unwrap().to_string(), ours));
            }
        }
    };
    println!("cargo:rerun-if-changed={}", here.join("assets").display());
    // Whatever has been painted again for this screen comes first, and the phone's fill in the rest.
    for name in ["art", "clock", "forest", "moth", "pond", "scene", "storm"] {
        for (dir, ours) in [(here.join("assets").join(name), true), (phone.join("assets").join(name), false)] {
            if dir.exists() {
                add(dir, name, ours);
            }
        }
    }
    all.sort();
    let mut out = fs::File::create(Path::new(&env::var("OUT_DIR").unwrap()).join("files.rs")).unwrap();
    writeln!(out, "pub static FILES: [(&str, &[u8], bool); {}] = [", all.len()).unwrap();
    for (name, path, ours) in &all {
        writeln!(out, "    ({name:?}, include_bytes!({path:?}), {ours}),").unwrap();
    }
    writeln!(out, "];").unwrap();
    // Where each part goes, which is a little different for those that were painted again.
    for (name, path, words) in
        [("PARTS", "assets/art/parts.txt", 1), ("DIGITS", "assets/clock/digits.txt", 2), ("FACES", "assets/forest/faces.txt", 1)]
    {
        let read = |p: std::path::PathBuf| {
            println!("cargo:rerun-if-changed={}", p.display());
            fs::read_to_string(p).unwrap_or_default().lines().filter(|l| !l.trim().is_empty()).map(String::from).collect::<Vec<_>>()
        };
        let key = |l: &String| l.split_whitespace().take(words).map(String::from).collect::<Vec<_>>();
        let mut lines = read(here.join(path));
        let ours: Vec<_> = lines.iter().map(key).collect();
        lines.extend(read(phone.join(path)).into_iter().filter(|l| !ours.contains(&key(l))));
        writeln!(out, "pub static {name}: &str = {:?};", lines.join("\n")).unwrap();
    }
    let path = phone.join("res/font/cormorant_300.ttf").canonicalize().unwrap();
    writeln!(out, "pub static CORMORANT: &[u8] = include_bytes!({path:?});").unwrap();
    for w in [200, 300, 400, 500] {
        let path = phone.join(format!("res/font/saira_{w}.ttf")).canonicalize().unwrap();
        writeln!(out, "pub static SAIRA_{w}: &[u8] = include_bytes!({path:?});").unwrap();
    }
    resources(here);
}

/// Gives the program its icon, its name and its manifest. This is the same as what Windows' own resource compiler writes,
/// so that nothing extra is needed to build it.
fn resources(here: &Path) {
    println!("cargo:rerun-if-changed=vigil.ico");
    println!("cargo:rerun-if-changed=vigil.manifest");
    println!("cargo:rerun-if-env-changed=VIGIL_BUILD");
    let build: u16 = env::var("VIGIL_BUILD").ok().and_then(|b| b.parse().ok()).unwrap_or(0);
    println!("cargo:rustc-env=VIGIL_VERSION=0.1.{build}");
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return;
    }
    let mut out: Vec<u8> = vec![];
    let mut add = |kind: u16, id: u16, data: &[u8]| {
        out.extend((data.len() as u32).to_le_bytes());
        out.extend(32u32.to_le_bytes());
        for v in [0xFFFF, kind, 0xFFFF, id] {
            out.extend(v.to_le_bytes());
        }
        out.extend(0u32.to_le_bytes());
        out.extend(0x1030u16.to_le_bytes());
        out.extend(0x0809u16.to_le_bytes());
        out.extend([0; 8]);
        out.extend(data);
        out.resize(out.len().next_multiple_of(4), 0);
    };
    add(0, 0, &[]);
    let ico = fs::read(here.join("vigil.ico")).unwrap();
    let n = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    let mut group = ico[..6].to_vec();
    for i in 0..n {
        let e = &ico[6 + i * 16..22 + i * 16];
        let long = |a: usize| u32::from_le_bytes(e[a..a + 4].try_into().unwrap()) as usize;
        add(3, i as u16 + 1, &ico[long(12)..long(12) + long(8)]);
        group.extend(&e[..12]);
        group.extend((i as u16 + 1).to_le_bytes());
    }
    add(14, 1, &group);
    add(24, 1, &fs::read(here.join("vigil.manifest")).unwrap());
    add(16, 1, &version(build));
    let path = Path::new(&env::var("OUT_DIR").unwrap()).join("vigil.res");
    fs::write(&path, out).unwrap();
    println!("cargo:rustc-link-arg-bins={}", path.display());
    println!("cargo:rustc-link-arg-bins=/MANIFEST:NO");
}

/// What Windows shows when it's asked what this is.
fn version(build: u16) -> Vec<u8> {
    fn block(key: &str, text: bool, value: &[u8], count: usize, inside: &[Vec<u8>]) -> Vec<u8> {
        let mut b = vec![0, 0];
        b.extend((count as u16).to_le_bytes());
        b.extend((text as u16).to_le_bytes());
        key.encode_utf16().chain([0]).for_each(|c| b.extend(c.to_le_bytes()));
        b.resize(b.len().next_multiple_of(4), 0);
        b.extend(value);
        for i in inside {
            b.resize(b.len().next_multiple_of(4), 0);
            b.extend(i);
        }
        let n = (b.len() as u16).to_le_bytes();
        b[..2].copy_from_slice(&n);
        b
    }
    let text = |k: &str, v: &str| {
        let v: Vec<u16> = v.encode_utf16().chain([0]).collect();
        block(k, true, &v.iter().flat_map(|c| c.to_le_bytes()).collect::<Vec<_>>(), v.len(), &[])
    };
    let number = [1u32, (build as u32) << 16];
    let mut fixed: Vec<u8> = vec![];
    for v in [0xFEEF04BDu32, 0x10000, number[0], number[1], number[0], number[1], 0x3F, 0, 0x40004, 1, 0, 0, 0] {
        fixed.extend(v.to_le_bytes());
    }
    let says = format!("0.1.{build}");
    let strings = [
        text("CompanyName", "StoicStrides"),
        text("FileDescription", "Vigil"),
        text("FileVersion", &says),
        text("InternalName", "Vigil"),
        text("OriginalFilename", "Vigil.exe"),
        text("ProductName", "Vigil"),
        text("ProductVersion", &says),
    ];
    let table = block("StringFileInfo", true, &[], 0, &[block("080904B0", true, &[], 0, &strings)]);
    let language = [0x0809u16, 0x04B0].iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>();
    let known = block("VarFileInfo", true, &[], 0, &[block("Translation", false, &language, 4, &[])]);
    block("VS_VERSION_INFO", false, &fixed, fixed.len(), &[table, known])
}
