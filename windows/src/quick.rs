//! Laptops like this one save power by keeping the screen at 60 pictures a second until something asks for all 120. This
//! asks, but only while there's something to be smooth, and then lets go again.
//!
//! Both of these came with Windows 11, so they're looked up instead of being counted on.

use std::sync::OnceLock;
use windows::Win32::Foundation::HMODULE;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::core::{HRESULT, PCSTR, PCWSTR, s, w};

type Boost = unsafe extern "system" fn(i32) -> HRESULT;
type Honest = unsafe extern "system" fn() -> HRESULT;

fn find(file: PCWSTR, name: PCSTR) -> Option<unsafe extern "system" fn() -> isize> {
    unsafe {
        let m: HMODULE = LoadLibraryExW(file, None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        GetProcAddress(m, name)
    }
}

/// Windows tells apps that the screen's still at 60 even when it isn't, unless they say that they can cope. It has to be
/// said before anything's shown. Whether it was heard.
pub fn honest() -> bool {
    static DONE: OnceLock<bool> = OnceLock::new();
    *DONE.get_or_init(|| {
        let Some(f) = find(w!("dxgi.dll"), s!("DXGIDisableVBlankVirtualization")) else { return false };
        let f: Honest = unsafe { std::mem::transmute(f) };
        unsafe { f() }.is_ok()
    })
}

/// Asks for the screen's full speed, or gives it back. Windows counts these, so each has to be undone once. Whether it was
/// heard.
pub fn boost(on: bool) -> bool {
    static FOUND: OnceLock<Option<Boost>> = OnceLock::new();
    let found = FOUND.get_or_init(|| find(w!("dcomp.dll"), s!("DCompositionBoostCompositorClock")).map(|f| unsafe { std::mem::transmute(f) }));
    found.is_some_and(|f| unsafe { f(on as i32) }.is_ok())
}
