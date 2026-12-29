//! Vigil for Windows.
//!
//!     Vigil.exe                        opens the clock
//!     Vigil.exe FILE.vigil             asks whether to use a set-up from another device
//!     Vigil.exe --wait                 waits to be needed, if that's switched on in its settings
//!     Vigil.exe --demo                 opens it with examples
//!     Vigil.exe --check FILE SECONDS   runs for a while, then writes down how it went
//!     Vigil.exe --top                  stays in front of everything, for tests
//!     Vigil.exe --goodbye              takes away its settings, for the uninstaller
//!     Vigil.exe --shots FOLDER [WIDE HIGH] [--only NAME]  saves a picture of every screen, or of some
//!     Vigil.exe --wear FOLDER          works out how evenly a month of the clock wears the screen
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
fn main() {
    use vigil::{shell, shots};
    let args: Vec<String> = std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()).collect();
    let after = |name: &str, n: usize| args.iter().position(|a| a == name).and_then(|i| args.get(i + n)).cloned();
    let has = |name: &str| args.iter().any(|a| a == name);
    if let Some(folder) = after("--shots", 1) {
        let size = |n, or| after("--shots", n).and_then(|v| v.parse().ok()).unwrap_or(or);
        let folder = std::path::PathBuf::from(folder);
        if let Err(e) = shots::take(&folder, size(2, 2880), size(3, 1800), after("--only", 1).as_deref()) {
            let _ = std::fs::write(folder.join("failed.txt"), format!("{e:?}"));
            std::process::exit(1);
        }
        return;
    }
    if let Some(folder) = after("--wear", 1) {
        if shots::wear(std::path::Path::new(&folder)).is_err() {
            std::process::exit(1);
        }
        return;
    }
    if has("--goodbye") {
        shell::goodbye();
        return;
    }
    let check = after("--check", 1).map(|f| (f.into(), after("--check", 2).and_then(|s| s.parse().ok()).unwrap_or(10.)));
    // Only the last can be a file, which is how Windows opens one.
    let file = args.last().filter(|a| !a.starts_with("--") && a.to_lowercase().ends_with(vigil::kit::END)).and_then(|a| std::path::absolute(a).ok());
    let quiet = check.is_some() || has("--wait");
    if let Err(e) = shell::run(shell::Orders { wait: has("--wait"), check, demo: has("--demo"), top: has("--top"), file }) {
        if !quiet {
            shell::sorry(&e);
        }
        std::process::exit(1);
    }
}

#[cfg(not(windows))]
fn main() {
    println!("This only runs on Windows. Everything that isn't about Windows can be tested here with cargo test.");
}
