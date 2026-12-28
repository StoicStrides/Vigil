//! Puts the pictures and the typeface inside the program, so that it's one file with nothing to lose. The creatures, the
//! scenes and the numbers are the phone's own. Only the trees are different, because this screen is taller.

use std::{env, fs, io::Write, path::Path};

fn main() {
    let here = env::var("CARGO_MANIFEST_DIR").unwrap();
    let here = Path::new(&here);
    let phone = here.join("../app/src/main");
    let mut all: Vec<(String, String)> = vec![];
    let mut add = |dir: std::path::PathBuf, name: &str, keep: &dyn Fn(&str) -> bool| {
        println!("cargo:rerun-if-changed={}", dir.display());
        for f in fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
            let path = f.unwrap().path();
            let file = path.file_name().unwrap().to_str().unwrap().to_string();
            if let Some(stem) = file.strip_suffix(".webp").filter(|s| keep(s)) {
                all.push((format!("{name}/{stem}"), path.canonicalize().unwrap().to_str().unwrap().to_string()));
            }
        }
    };
    let trees = |s: &str| ["back_", "mid_", "front_"].iter().any(|r| s.starts_with(r));
    add(phone.join("assets/art"), "art", &|_| true);
    add(phone.join("assets/clock"), "clock", &|_| true);
    add(phone.join("assets/scene"), "scene", &|s| !s.starts_with("card_"));
    add(phone.join("assets/forest"), "forest", &|s| !trees(s));
    add(here.join("assets/forest"), "forest", &trees);
    all.sort();
    let mut out = fs::File::create(Path::new(&env::var("OUT_DIR").unwrap()).join("files.rs")).unwrap();
    writeln!(out, "pub static FILES: [(&str, &[u8]); {}] = [", all.len()).unwrap();
    for (name, path) in &all {
        writeln!(out, "    ({name:?}, include_bytes!({path:?})),").unwrap();
    }
    writeln!(out, "];").unwrap();
    for (name, path) in [("PARTS", "assets/art/parts.txt"), ("DIGITS", "assets/clock/digits.txt"), ("FACES", "assets/forest/faces.txt")] {
        writeln!(out, "pub static {name}: &str = include_str!({:?});", phone.join(path).canonicalize().unwrap()).unwrap();
        println!("cargo:rerun-if-changed={}", phone.join(path).display());
    }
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
