//! The window, and everything about being a good guest on somebody's laptop: when to draw, when to stop, when to keep the
//! screen on, and when to open or close by itself.

use crate::backups::{self, Copy};
use crate::dates::Today;
use crate::edit::Edit;
use crate::face::Charge;
use crate::gpu::Gpu;
use crate::inbox::{Found, Inbox};
use crate::kit::{self, Pack};
use crate::look::Look;
use crate::mail;
use crate::page::{Asked, Do, Facts};
use crate::panel::Panel;
use crate::room::{self, Power, Room};
use crate::view::{Ask, Now, Pace, View};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Instant;
use windows::core::*;
use windows::Devices::Sensors::{LightSensor, LightSensorReadingChangedEventArgs};
use windows::Foundation::TypedEventHandler;
use windows::Win32::Foundation::*;
use windows::Win32::Globalization::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::*;
use windows::Win32::System::Registry::*;
use windows::Win32::System::RemoteDesktop::*;
use windows::Win32::System::SystemInformation::*;
use windows::Win32::System::SystemServices::*;
use windows::Win32::System::Threading::*;
use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToFileTime, SystemTimeToTzSpecificLocalTime};
use windows::Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK};
use windows::Win32::UI::Controls::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Input::Pointer::*;
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const NAME: PCWSTR = w!("StoicStrides.Vigil");
/// Where Windows keeps the list of what starts along with it.
const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const OPEN: u32 = WM_APP + 1;
const MAIL: u32 = WM_APP + 2;
const PICTURE: u32 = WM_APP + 3;
const LUX: u32 = WM_APP + 4;
const TRAY: u32 = WM_APP + 5;
const LEAVE: u32 = WM_APP + 6;
const ANSWER: u32 = WM_APP + 7;
/// How this program tells the one that's already running which file was opened.
const FILE: usize = 0x5649_474C;
/// How long the pages for changing things stay open if nobody touches them, so that they never wear the screen.
const PANEL: f64 = 180.;

#[derive(Debug, Clone)]
enum Event {
    Press(f32, f32),
    Move(f32, f32),
    Lift(f32, f32),
    /// Two fingers, this far apart.
    Pinch(f32),
    Forget,
    /// The mouse moved with nothing pressed.
    Hover(f32, f32),
    Wheel(f32, f32, f32),
    Key(u16, bool),
    Size(u32, u32),
    Fit,
    Front,
    Display(bool),
    Locked(bool),
    Power,
    Time,
    Lux(f32),
    Mail,
    Picture,
    Open,
    Close,
    Tray,
    Idle,
    /// A set-up has been opened, by double-clicking it.
    Offer(PathBuf),
    /// Something that was being waited for has happened.
    Answer,
    Quit,
}

/// Whatever could keep somebody waiting is done to one side, so that the clock never stops for it: a slow disk, a folder
/// that's on another computer, or one of Windows' own windows that's been left open. This is what comes back.
enum Answer {
    /// A file or a folder has been chosen, or neither.
    File(Option<PathBuf>),
    Folder(Option<PathBuf>),
    Read(std::result::Result<Pack, String>),
    /// The folder has its copy, or couldn't take it.
    Saved(bool),
}

#[derive(Default)]
struct Post {
    /// With when each happened, by Windows' own clock.
    events: VecDeque<(Event, u32)>,
    /// The one finger, pen or mouse button that's being followed.
    finger: Option<u32>,
    at: (f32, f32),
    /// A second finger, for changing how big the time is.
    other: Option<(u32, (f32, f32))>,
    hidden: bool,
}
thread_local! {
    // What Windows says is only written down here, and dealt with once it has finished saying it.
    static POST: RefCell<Post> = RefCell::default();
}
fn push(e: Event) {
    // Only what fingers do is ever waiting for long enough to matter, and that always comes in a message.
    let when = if matches!(e, Event::Press(..) | Event::Move(..) | Event::Lift(..) | Event::Pinch(_)) { unsafe { GetMessageTime() as u32 } } else { unsafe { GetTickCount() } };
    POST.with_borrow_mut(|p| p.events.push_back((e, when)));
}
/// How long ago that was, in seconds. If this has been busy, a touch may have waited a while to be dealt with, and it still
/// matters how long a finger was really down.
fn ago(when: u32) -> f64 {
    let ms = unsafe { GetTickCount() }.wrapping_sub(when);
    if ms < 5000 {
        ms as f64 / 1000.
    } else {
        0.
    }
}

/// What it was asked to do when it was started.
#[derive(Default, Clone, Debug)]
pub struct Orders {
    /// Starts by the clock at the bottom of the screen, and doesn't open yet.
    pub wait: bool,
    /// Runs for this many seconds, then writes down how it went and stops.
    pub check: Option<(PathBuf, f64)>,
    pub demo: bool,
    /// Stays in front of everything, for trying it on a computer that has something else in the way.
    pub top: bool,
    /// A set-up to ask about.
    pub file: Option<PathBuf>,
}

#[derive(Clone, Copy, PartialEq)]
enum On {
    Clock,
    Panel,
    Edit,
}

struct Shell {
    window: HWND,
    view: View,
    panel: Panel,
    edit: Edit,
    /// Nobody was waiting, so there are examples to look at while it's being changed.
    lent: bool,
    /// When the latest notification that's been seen was sent.
    newest: Option<i64>,
    top: bool,
    /// Vigil's own backups, and what the pages say about them.
    kept: Vec<Copy>,
    said: Vec<(String, String)>,
    /// Whoever's writing to the folder, which can be somewhere slow.
    writer: Option<std::thread::JoinHandle<()>>,
    answers: (Sender<Answer>, Receiver<Answer>),
    /// One of Windows' own windows is open, for choosing something.
    choosing: bool,
    looked: f64,
    gpu: Option<Gpu>,
    inbox: Option<Inbox>,
    found: Found,
    start: Instant,
    file: PathBuf,
    saved: String,
    save_at: Option<f64>,

    size: (u32, u32),
    dots: f32,
    hertz: f32,
    /// Where the controls had slid to and when, the look that the picture kept behind them was drawn from, and how many
    /// pictures that's been in how long.
    slid: (f32, f64),
    still: Option<Rc<Look>>,
    slides: (u32, f64),
    smooth: i32,
    /// Whether it's allowed the processor's full speed, because somebody's changing something.
    brisk: bool,
    /// Whether Windows took notice when it was asked for the screen's full speed.
    boosted: bool,
    /// The most that the screen says it can do.
    most: f32,
    shown: bool,
    /// Whether it's the app being used on its screen, rather than behind another one.
    front: bool,
    display: bool,
    locked: bool,
    power: Power,
    awake: bool,
    room: Room,
    light: Option<(LightSensor, i64)>,
    pace: i32,
    /// When it next needs drawing if nothing else happens.
    due: f64,
    stale: bool,
    last: f64,
    /// Opened by itself, so the keyboard or the mouse puts it away again.
    alone: bool,
    mouse: Option<(f32, f32)>,
    moved: f64,
    /// Which of the things on the screen a finger went down on.
    on: On,
    clock24: bool,
    trayed: bool,
    began: Option<(f64, Option<u8>, bool)>,
    pub drawn: usize,
    /// When it first heard of a notification, for the self-check.
    heard: Option<f64>,
    quit: bool,
}

/// Whether the clock here goes up to 24.
fn day() -> bool {
    let mut b = [0u16; 80];
    let n = unsafe { GetLocaleInfoEx(PCWSTR::null(), LOCALE_SSHORTTIME, Some(&mut b)) };
    n <= 0 || String::from_utf16_lossy(&b[..n as usize - 1]).contains('H')
}

pub fn clock(day: bool) -> Now {
    let (st, ft) = unsafe { (GetLocalTime(), GetSystemTimeAsFileTime()) };
    let ticks = (ft.dwHighDateTime as u64) << 32 | ft.dwLowDateTime as u64;
    let minute = (ticks as f64 / 1e7 - 11_644_473_600.) / 60.;
    thread_local!(static LAST: std::cell::RefCell<Option<((u16, u16, u16), std::rc::Rc<Today>)>> = const { std::cell::RefCell::new(None) });
    let key = (st.wYear, st.wMonth, st.wDay);
    let date = LAST.with_borrow_mut(|l| match l {
        Some((k, t)) if *k == key => t.clone(),
        _ => l.insert((key, today(&st).into())).1.clone(),
    });
    Now { minute, hour: st.wHour as i32, past: st.wMinute as i32, day, date }
}

/// Today, in the words that this computer uses.
fn today(st: &SYSTEMTIME) -> Today {
    let say = |p: PCWSTR| {
        let mut b = [0u16; 120];
        let n = unsafe { GetDateFormatEx(PCWSTR::null(), ENUM_DATE_FORMATS_FLAGS(0), Some(st), p, Some(&mut b), PCWSTR::null()) };
        String::from_utf16_lossy(&b[..(n as usize).saturating_sub(1)])
    };
    let ask = |what: u32| {
        let mut b = [0u16; 80];
        let n = unsafe { GetLocaleInfoEx(PCWSTR::null(), what, Some(&mut b)) };
        String::from_utf16_lossy(&b[..(n as usize).saturating_sub(1)])
    };
    let (y, m, d) = (st.wYear as i32, st.wMonth as i32, st.wDay as i32);
    // Windows counts from Monday here, and from Sunday in the date itself.
    let first = ask(LOCALE_IFIRSTDAYOFWEEK).parse::<usize>().unwrap_or(0) % 7;
    let monday = (st.wDayOfWeek as usize + 6) % 7;
    let letters = (0..7).map(|i| ask(LOCALE_SDAYNAME1 + ((first + i) % 7) as u32).chars().next().map_or(String::new(), |c| c.to_uppercase().to_string()));
    let day_first = !ask(LOCALE_SSHORTDATE).trim_start_matches(['y', '/', '-', '.', ' ']).starts_with('M');
    Today {
        day: d,
        month: m,
        of_year: crate::dates::before(y)[(m - 1).clamp(0, 11) as usize] + d,
        year_days: 365 + crate::dates::leap(y) as i32,
        of_week: (monday + 7 - first) % 7,
        letters: letters.collect(),
        full: say(w!("dddd d MMMM")),
        short: say(w!("ddd d MMM")),
        weekday: say(w!("dddd")),
        month_name: say(w!("MMMM")),
        weekday_short: say(w!("ddd")).to_uppercase(),
        month_short: say(w!("MMM")).to_uppercase(),
        numbers: if day_first { format!("{d:02} · {m:02}") } else { format!("{m:02} · {d:02}") },
        little: say(w!("d MMM")),
        english: ask(LOCALE_SISO639LANGNAME).starts_with("en"),
    }
}

/// An arrow that can't be seen.
fn nothing() -> Option<HCURSOR> {
    thread_local!(static EMPTY: Option<HCURSOR> = unsafe {
        let (w, h) = (GetSystemMetrics(SM_CXCURSOR).max(32), GetSystemMetrics(SM_CYCURSOR).max(32));
        let n = (w as usize).div_ceil(16) * 2 * h as usize;
        let (keep, change) = (vec![0xFFu8; n], vec![0u8; n]);
        CreateCursor(None, 0, 0, w, h, keep.as_ptr() as _, change.as_ptr() as _).ok()
    });
    EMPTY.with(|e| *e)
}

fn power() -> Power {
    let mut s = SYSTEM_POWER_STATUS::default();
    if unsafe { GetSystemPowerStatus(&mut s) }.is_err() {
        return Power::default();
    }
    Power { battery: s.ACLineStatus == 0, saving: s.SystemStatusFlag == 1, percent: (s.BatteryLifePercent <= 100).then_some(s.BatteryLifePercent) }
}

/// How full the battery is, for the clock to show. None if there isn't one.
fn charge() -> Option<Charge> {
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut s) }.ok()?;
    if s.BatteryLifePercent > 100 || s.BatteryFlag & 128 != 0 && s.BatteryFlag != 255 {
        return None;
    }
    let charging = s.ACLineStatus == 1;
    let mut b = SYSTEM_BATTERY_STATE::default();
    let r = unsafe { CallNtPowerInformation(SystemBatteryState, None, 0, Some(&mut b as *mut _ as _), size_of::<SYSTEM_BATTERY_STATE>() as u32) };
    let rate = b.Rate as i32;
    let known = r.is_ok() && b.BatteryPresent;
    let filling = charging && known && b.Charging && rate > 0 && rate < 1_000_000 && b.MaxCapacity > b.RemainingCapacity;
    let minutes = filling.then(|| ((b.MaxCapacity - b.RemainingCapacity) as i64 * 60 / rate as i64) as i32).filter(|m| *m <= 24 * 60);
    Some(Charge { level: s.BatteryLifePercent as f32 / 100., charging, minutes, held: charging && known && !b.Charging })
}

/// Where the settings are kept. It's outside the folder that the program's in, so a new version finds them again.
fn file() -> PathBuf {
    let home = std::env::var_os("VIGIL_HOME").or_else(|| std::env::var_os("LOCALAPPDATA")).unwrap_or_default();
    PathBuf::from(home).join("Vigil").join("settings.txt")
}

fn now_ms() -> i64 {
    let t = unsafe { GetSystemTimeAsFileTime() };
    (((t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64) / 10_000) as i64 - 11_644_473_600_000
}
/// What that moment is by the clock on the wall, and which day it's on.
fn wall(ms: i64) -> Option<(SYSTEMTIME, i64)> {
    // As far as Windows' own dates go.
    let ms = Some(ms).filter(|m| (1..253_402_300_799_000).contains(m))?;
    let t = (ms + 11_644_473_600_000) as u64 * 10_000;
    let (mut there, mut here, mut back) = Default::default();
    unsafe {
        FileTimeToSystemTime(&FILETIME { dwLowDateTime: t as u32, dwHighDateTime: (t >> 32) as u32 }, &mut there).ok()?;
        SystemTimeToTzSpecificLocalTime(None, &there, &mut here).ok()?;
        SystemTimeToFileTime(&here, &mut back).ok()?;
    }
    Some((here, (((back.dwHighDateTime as u64) << 32 | back.dwLowDateTime as u64) / 864_000_000_000) as i64))
}
/// "today at 23:40", or the date.
fn day_of(ms: i64) -> String {
    let (Some((t, day)), Some((_, today))) = (wall(ms), wall(now_ms())) else { return "a while ago".into() };
    let time = format!("{:02}:{:02}", t.wHour, t.wMinute);
    match today - day {
        0 => format!("today at {time}"),
        1 => format!("yesterday at {time}"),
        _ => {
            let mut b = [0u16; 120];
            let n = unsafe { GetDateFormatEx(PCWSTR::null(), ENUM_DATE_FORMATS_FLAGS(0), Some(&t), w!("d MMMM yyyy"), Some(&mut b), PCWSTR::null()) };
            format!("{} at {time}", String::from_utf16_lossy(&b[..(n as usize).saturating_sub(1)]))
        }
    }
}

/// Lets somebody choose a set-up, or a folder. None if they'd rather not.
fn choose(window: HWND, folder: bool) -> Option<PathBuf> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
        let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let how = d.GetOptions().ok()?;
        d.SetOptions(how | FOS_FORCEFILESYSTEM | FOS_NOCHANGEDIR | if folder { FOS_PICKFOLDERS } else { FOS_FILEMUSTEXIST }).ok()?;
        if folder {
            d.SetTitle(w!("Where should backups go as well?")).ok()?;
        } else {
            let kinds = [COMDLG_FILTERSPEC { pszName: w!("Vigil set-ups"), pszSpec: w!("*.vigil") }, COMDLG_FILTERSPEC { pszName: w!("All files"), pszSpec: w!("*.*") }];
            d.SetFileTypes(&kinds).ok()?;
            d.SetTitle(w!("Open a set-up")).ok()?;
        }
        d.Show(Some(window)).ok()?;
        let name = d.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let path = name.to_string().ok().map(PathBuf::from);
        CoTaskMemFree(Some(name.0 as _));
        path
    }
}
fn downloads() -> Option<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(&FOLDERID_Downloads, KF_FLAG_DEFAULT, None).ok()?;
        let path = p.to_string().ok().map(PathBuf::from);
        CoTaskMemFree(Some(p.0 as _));
        path
    }
}
/// Shows one file in its folder, ready to be dragged somewhere. Windows waits for its own file manager to answer, so the
/// clock doesn't.
fn show(file: PathBuf) {
    std::thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
        let _ = AllowSetForegroundWindow(u32::MAX);
        let mut at = std::ptr::null_mut();
        if SHParseDisplayName(&HSTRING::from(file.as_os_str()), None, &mut at, 0, None).is_ok() {
            let _ = SHOpenFolderAndSelectItems(at, None, 0);
            CoTaskMemFree(Some(at as _));
        }
        CoUninitialize();
    });
}

pub fn run(orders: Orders) -> Result<()> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
        // Only one at a time. A second one just brings the first to the front.
        let _one = CreateMutexW(None, true, w!("StoicStrides.Vigil.One"))?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if let Ok(w) = FindWindowW(NAME, None) {
                let mut id = 0;
                GetWindowThreadProcessId(w, Some(&mut id));
                let _ = AllowSetForegroundWindow(id);
                if let Some(f) = &orders.file {
                    let name: Vec<u16> = f.to_string_lossy().encode_utf16().collect();
                    let data = COPYDATASTRUCT { dwData: FILE, cbData: name.len() as u32 * 2, lpData: name.as_ptr() as _ };
                    let _ = SendMessageTimeoutW(w, WM_COPYDATA, WPARAM(0), LPARAM(&data as *const _ as isize), SMTO_ABORTIFHUNG, 5000, None);
                } else if !orders.wait {
                    let _ = PostMessageW(Some(w), OPEN, WPARAM(0), LPARAM(0));
                }
            }
            return Ok(());
        }
        let _ = EnableMouseInPointer(true);
        let module = GetModuleHandleW(None)?;
        let icon = LoadIconW(Some(module.into()), PCWSTR(1 as _)).unwrap_or_default();
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(hear),
            hInstance: module.into(),
            hIcon: icon,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
            lpszClassName: NAME,
            ..Default::default()
        };
        RegisterClassExW(&class);
        let window = CreateWindowExW(WS_EX_APPWINDOW, NAME, w!("Vigil"), WS_POPUP, 0, 0, 800, 500, None, None, Some(module.into()), None)?;
        for f in [
            FEEDBACK_TOUCH_CONTACTVISUALIZATION,
            FEEDBACK_PEN_BARRELVISUALIZATION,
            FEEDBACK_PEN_TAP,
            FEEDBACK_PEN_DOUBLETAP,
            FEEDBACK_PEN_PRESSANDHOLD,
            FEEDBACK_PEN_RIGHTTAP,
            FEEDBACK_TOUCH_TAP,
            FEEDBACK_TOUCH_DOUBLETAP,
            FEEDBACK_TOUCH_PRESSANDHOLD,
            FEEDBACK_TOUCH_RIGHTTAP,
            FEEDBACK_GESTURE_PRESSANDTAP,
        ] {
            // Windows' own ripples and squares would be the brightest things on the screen.
            let _ = SetWindowFeedbackSetting(window, f, 0, 4, Some(&0i32 as *const _ as _));
        }
        for about in [GUID_CONSOLE_DISPLAY_STATE, GUID_ACDC_POWER_SOURCE, GUID_POWER_SAVING_STATUS, GUID_BATTERY_PERCENTAGE_REMAINING] {
            let _ = RegisterPowerSettingNotification(HANDLE(window.0), &about, DEVICE_NOTIFY_WINDOW_HANDLE);
        }
        let _ = WTSRegisterSessionNotification(window, NOTIFY_FOR_THIS_SESSION);
        let _ = SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, None, Some(front), 0, 0, WINEVENT_OUTOFCONTEXT);

        let file = file();
        let saved = std::fs::read_to_string(&file).unwrap_or_default();
        let mut s = Shell {
            window,
            view: View::new(Look::load(&saved)),
            panel: Panel::default(),
            edit: Edit::default(),
            lent: false,
            newest: None,
            top: orders.top,
            kept: vec![],
            said: vec![],
            writer: None,
            answers: channel(),
            choosing: false,
            looked: 0.,
            gpu: None,
            inbox: None,
            found: Found { allowed: true, ..Found::default() },
            start: Instant::now(),
            file,
            saved,
            save_at: None,
            size: (0, 0),
            dots: 1.,
            hertz: 60.,
            slid: (0., 0.),
            still: None,
            slides: (0, 0.),
            smooth: 0,
            brisk: false,
            boosted: false,
            most: 60.,
            shown: false,
            front: true,
            display: true,
            locked: false,
            power: power(),
            awake: false,
            room: Room::default(),
            light: None,
            pace: 0,
            due: 0.,
            stale: false,
            last: 0.,
            alone: false,
            mouse: None,
            moved: 0.,
            on: On::Clock,
            clock24: day(),
            trayed: false,
            began: None,
            drawn: 0,
            heard: None,
            quit: false,
        };
        let ft = GetSystemTimeAsFileTime();
        s.view.seed = (ft.dwHighDateTime as u64) << 32 | ft.dwLowDateTime as u64;
        s.view.demo = orders.demo;
        if s.view.demo {
            s.view.set_mail(mail::samples());
        }
        s.waiting();
        if orders.wait {
            if s.view.look.idle == 0 {
                return Ok(());
            }
        } else {
            s.open(false)?;
            if let Some(f) = &orders.file {
                s.offer(f.clone());
            }
        }
        s.live(orders)
    }
}

unsafe extern "system" fn front(_: HWINEVENTHOOK, _: u32, _: HWND, _: i32, _: i32, _: u32, _: u32) {
    push(Event::Front);
}

/// Writes down whatever Windows says.
unsafe extern "system" fn hear(w: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    let low = |v: isize| (v & 0xFFFF) as i16 as i32;
    let high = |v: isize| (v >> 16 & 0xFFFF) as i16 as i32;
    let spot = || {
        let mut p = POINT { x: low(b.0), y: high(b.0) };
        let _ = ScreenToClient(w, &mut p);
        (p.x as f32, p.y as f32)
    };
    let id = (a.0 & 0xFFFF) as u32;
    let following = POST.with_borrow(|p| p.finger == Some(id));
    match m {
        WM_POINTERDOWN => {
            let at = spot();
            let first = POST.with_borrow_mut(|p| {
                if p.finger.is_none() {
                    (p.finger, p.at, p.other) = (Some(id), at, None);
                    true
                } else {
                    p.other.get_or_insert((id, at));
                    false
                }
            });
            if first {
                let _ = SetForegroundWindow(w);
                push(Event::Press(at.0, at.1));
            }
        }
        WM_POINTERUPDATE => {
            let at = spot();
            let apart = POST.with_borrow_mut(|p| {
                if following {
                    p.at = at;
                }
                let o = p.other.as_mut()?;
                if o.0 == id {
                    o.1 = at;
                }
                Some((p.at.0 - o.1 .0).hypot(p.at.1 - o.1 .1))
            });
            if let Some(d) = apart {
                push(Event::Pinch(d));
            } else if following {
                push(Event::Move(at.0, at.1));
            } else {
                let mut kind = POINTER_INPUT_TYPE::default();
                if GetPointerType(id, &mut kind).is_ok() && kind == PT_MOUSE {
                    push(Event::Hover(at.0, at.1));
                }
            }
        }
        WM_POINTERUP if following => {
            POST.with_borrow_mut(|p| (p.finger, p.other) = (None, None));
            let (x, y) = spot();
            push(Event::Lift(x, y));
        }
        WM_POINTERCAPTURECHANGED if following => {
            POST.with_borrow_mut(|p| (p.finger, p.other) = (None, None));
            push(Event::Forget);
        }
        WM_POINTERUP | WM_POINTERCAPTURECHANGED => POST.with_borrow_mut(|p| p.other = p.other.filter(|o| o.0 != id)),
        WM_POINTERWHEEL | WM_MOUSEWHEEL => {
            let (x, y) = spot();
            push(Event::Wheel(high(a.0 as isize) as f32 / WHEEL_DELTA as f32, x, y));
        }
        WM_KEYDOWN => push(Event::Key(a.0 as u16, GetKeyState(VK_SHIFT.0 as i32) < 0)),
        WM_SIZE => push(Event::Size(low(b.0) as u32, high(b.0) as u32)),
        WM_DPICHANGED | WM_DISPLAYCHANGE => push(Event::Fit),
        WM_SETCURSOR => {
            if POST.with_borrow(|p| p.hidden) {
                SetCursor(nothing());
                return LRESULT(1);
            }
            return DefWindowProcW(w, m, a, b);
        }
        WM_ACTIVATE => push(Event::Front),
        WM_POWERBROADCAST => {
            if a.0 as u32 == PBT_POWERSETTINGCHANGE && b.0 != 0 {
                let s = &*(b.0 as *const POWERBROADCAST_SETTING);
                if s.PowerSetting == GUID_CONSOLE_DISPLAY_STATE {
                    push(Event::Display(s.Data[0] != 0));
                } else {
                    push(Event::Power);
                }
            } else {
                push(Event::Time);
            }
            return LRESULT(1);
        }
        WM_WTSSESSION_CHANGE => match a.0 as u32 {
            WTS_SESSION_LOCK => push(Event::Locked(true)),
            WTS_SESSION_UNLOCK => push(Event::Locked(false)),
            _ => {}
        },
        WM_TIMECHANGE | WM_SETTINGCHANGE => push(Event::Time),
        WM_PAINT => {
            let _ = ValidateRect(Some(w), None);
            push(Event::Picture);
        }
        WM_ERASEBKGND => return LRESULT(1),
        // Alt and a key shouldn't make a sound, or open a menu that isn't there.
        WM_SYSCOMMAND if a.0 as u32 & 0xFFF0 == SC_KEYMENU => {}
        WM_TIMER => push(Event::Idle),
        // Another program can send anything, so this is only ever the name of a file to ask about.
        WM_COPYDATA if b.0 != 0 => {
            let d = &*(b.0 as *const COPYDATASTRUCT);
            if d.dwData != FILE || d.cbData > 65_534 || d.lpData.is_null() {
                return LRESULT(0);
            }
            let name: Vec<u16> = std::slice::from_raw_parts(d.lpData as *const u8, d.cbData as usize).chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
            push(Event::Offer(String::from_utf16_lossy(&name).into()));
            return LRESULT(1);
        }
        ANSWER => push(Event::Answer),
        WM_CLOSE => push(Event::Close),
        WM_ENDSESSION if a.0 != 0 => push(Event::Quit),
        OPEN => push(Event::Open),
        LEAVE => push(Event::Quit),
        MAIL => push(Event::Mail),
        PICTURE => push(Event::Picture),
        LUX => push(Event::Lux(f32::from_bits(a.0 as u32))),
        TRAY => match b.0 as u32 {
            WM_LBUTTONUP => push(Event::Open),
            WM_RBUTTONUP => push(Event::Tray),
            _ => {}
        },
        _ => return DefWindowProcW(w, m, a, b),
    }
    LRESULT(0)
}

/// For telling the window something from another thread.
#[derive(Clone, Copy)]
struct To(HWND);
unsafe impl Send for To {}
unsafe impl Sync for To {}
impl To {
    fn say(self, m: u32, a: usize) {
        unsafe {
            let _ = PostMessageW(Some(self.0), m, WPARAM(a), LPARAM(0));
        }
    }
}

/// The laptop's own screen if it's on, or else whichever one the mouse is on.
fn screen() -> HMONITOR {
    unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut RECT, all: LPARAM) -> BOOL {
        (*(all.0 as *mut Vec<HMONITOR>)).push(m);
        true.into()
    }
    let mut all: Vec<HMONITOR> = vec![];
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(each), LPARAM(&mut all as *mut _ as isize));
        if let Some(m) = all.into_iter().find(|m| built_in(*m).unwrap_or(false)) {
            return m;
        }
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        MonitorFromPoint(p, MONITOR_DEFAULTTOPRIMARY)
    }
}
fn built_in(m: HMONITOR) -> Option<bool> {
    use windows::Win32::Devices::Display::*;
    unsafe {
        let mut i = MONITORINFOEXW::default();
        i.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        GetMonitorInfoW(m, &mut i.monitorInfo).ok().ok()?;
        let (mut n, mut k) = (0, 0);
        GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut n, &mut k).ok().ok()?;
        let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); n as usize];
        let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); k as usize];
        QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS, &mut n, paths.as_mut_ptr(), &mut k, modes.as_mut_ptr(), None).ok().ok()?;
        for p in &paths[..n as usize] {
            let mut s = DISPLAYCONFIG_SOURCE_DEVICE_NAME::default();
            s.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME;
            s.header.size = size_of::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>() as u32;
            s.header.adapterId = p.sourceInfo.adapterId;
            s.header.id = p.sourceInfo.id;
            if DisplayConfigGetDeviceInfo(&mut s.header) == 0 && s.viewGdiDeviceName == i.szDevice {
                let t = p.targetInfo.outputTechnology;
                return Some([DISPLAYCONFIG_OUTPUT_TECHNOLOGY_INTERNAL, DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EMBEDDED, DISPLAYCONFIG_OUTPUT_TECHNOLOGY_LVDS].contains(&t));
            }
        }
        None
    }
}

/// Whether one window is in front of another. Windows doesn't always let an app that opens by itself be the one in use, so
/// whichever app was being used before could still be, somewhere behind the clock.
fn over(front: HWND, clock: HWND) -> bool {
    let mut w = unsafe { GetWindow(clock, GW_HWNDPREV) };
    while let Ok(above) = w {
        if above == front {
            return true;
        }
        w = unsafe { GetWindow(above, GW_HWNDPREV) };
    }
    false
}

/// For when it's being uninstalled: closes it, and takes away everything that it ever wrote down.
pub fn goodbye() {
    unsafe {
        if let Ok(w) = FindWindowW(NAME, None) {
            let _ = PostMessageW(Some(w), LEAVE, WPARAM(0), LPARAM(0));
            for _ in 0..30 {
                if !IsWindow(Some(w)).as_bool() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        }
        let mut k = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, RUN, None, KEY_SET_VALUE, &mut k).is_ok() {
            let _ = RegDeleteValueW(k, w!("Vigil"));
            let _ = RegCloseKey(k);
        }
    }
    let f = file();
    backups::clear(&f.with_file_name("backups"));
    let _ = std::fs::remove_file(f.with_extension("new"));
    let _ = std::fs::remove_file(&f);
    // This only works if there's nothing else in there.
    let _ = f.parent().map(std::fs::remove_dir);
}

impl Shell {
    fn now(&self) -> f64 {
        self.start.elapsed().as_secs_f64()
    }
    fn hour(&self) -> i32 {
        unsafe { GetLocalTime() }.wHour as i32
    }

    // Opening and closing

    fn open(&mut self, alone: bool) -> Result<()> {
        if self.shown {
            unsafe {
                let _ = SetForegroundWindow(self.window);
            }
            return Ok(());
        }
        let to = To(self.window);
        if self.gpu.is_none() {
            self.gpu = Some(Gpu::new(move || to.say(PICTURE, 0))?);
        }
        self.shown = true;
        self.alone = alone;
        self.mouse = None;
        self.moved = self.now();
        self.view.wake();
        self.view.open();
        self.fit();
        unsafe {
            let _ = ShowWindow(self.window, SW_SHOW);
            // Up to the very top for a moment, and then an ordinary window again, so other apps can still go in front of it.
            for top in [HWND_TOPMOST, HWND_NOTOPMOST].into_iter().take(if self.top { 1 } else { 2 }) {
                let _ = SetWindowPos(self.window, Some(top), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
            let _ = SetForegroundWindow(self.window);
        }
        self.listen();
        if self.inbox.is_none() {
            self.inbox = Inbox::open(move || to.say(MAIL, 0)).ok();
        }
        self.power = power();
        self.began = Some((self.now(), self.power.percent, self.power.battery));
        self.look_round();
        self.stale = true;
        Ok(())
    }

    /// Fills whichever screen it's meant to be on.
    fn fit(&mut self) {
        unsafe {
            let m = if self.size == (0, 0) { screen() } else { MonitorFromWindow(self.window, MONITOR_DEFAULTTOPRIMARY) };
            let mut i = MONITORINFOEXW::default();
            i.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
            let _ = GetMonitorInfoW(m, &mut i.monitorInfo);
            let r = i.monitorInfo.rcMonitor;
            let _ = SetWindowPos(self.window, Some(HWND_TOP), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOACTIVATE | SWP_FRAMECHANGED);
            let (mut x, mut y) = (96, 96);
            let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y);
            self.dots = x as f32 / 96.;
            let mut mode = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
            if EnumDisplaySettingsW(PCWSTR(i.szDevice.as_ptr()), ENUM_CURRENT_SETTINGS, &mut mode).as_bool() && mode.dmDisplayFrequency > 1 {
                self.hertz = mode.dmDisplayFrequency as f32;
                self.most = self.hertz;
                let (w, h) = (mode.dmPelsWidth, mode.dmPelsHeight);
                for n in 0..2000 {
                    let mut other = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
                    if !EnumDisplaySettingsW(PCWSTR(i.szDevice.as_ptr()), ENUM_DISPLAY_SETTINGS_MODE(n), &mut other).as_bool() {
                        break;
                    }
                    if (other.dmPelsWidth, other.dmPelsHeight) == (w, h) {
                        self.most = self.most.max(other.dmDisplayFrequency as f32);
                    }
                }
            }
            self.sized((r.right - r.left) as u32, (r.bottom - r.top) as u32);
        }
    }
    fn sized(&mut self, w: u32, h: u32) {
        if w == 0 || h == 0 || !self.shown {
            return;
        }
        if let Some(g) = &mut self.gpu {
            let r = if self.size == (0, 0) { g.attach(self.window, w, h) } else { g.resize(w, h) };
            if r.is_err() {
                self.lost();
                return;
            }
        }
        self.size = (w, h);
        self.arrange();
    }
    /// Shares the screen between the clock and the settings.
    fn arrange(&mut self) {
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        self.view.resize(self.panel.room(w, self.dots), h);
        self.stale = true;
    }

    /// The graphics card has gone away, as happens when its driver's updated.
    fn lost(&mut self) {
        self.gpu = None;
        self.size = (0, 0);
        let to = To(self.window);
        if let Ok(g) = Gpu::new(move || to.say(PICTURE, 0)) {
            self.gpu = Some(g);
            let mut r = RECT::default();
            unsafe {
                let _ = GetClientRect(self.window, &mut r);
            }
            if let Some(g) = &mut self.gpu {
                if g.attach(self.window, r.right as u32, r.bottom as u32).is_ok() {
                    self.size = (r.right as u32, r.bottom as u32);
                }
            }
            let look = (*self.view.look).clone();
            self.view.set_look(look, self.now());
        }
    }

    fn close(&mut self) {
        if let Some((from, was, battery)) = self.began.take() {
            let m = (self.now() - from) as i64 / 60;
            let now = power();
            if let (Some(a), Some(b), true) = (was, now.percent, m >= 5) {
                let long = if m >= 60 { format!("{} h {} min", m / 60, m % 60) } else { format!("{m} min") };
                let how = if battery && now.battery { "on battery" } else { "plugged in, at least for some of it" };
                let mut l = (*self.view.look).clone();
                l.session = format!("{long} {how}. The battery went from {a}% to {b}%.");
                self.change(l);
            }
        }
        self.daily();
        self.save();
        self.shown = false;
        self.view.demo = false;
        self.view.refused = false;
        self.panel = Panel::default();
        self.editing(false);
        self.edit = Edit::default();
        self.pace = 0;
        self.brisk(false);
        self.keep_awake();
        if self.view.look.idle == 0 {
            self.quit = true;
            return;
        }
        unsafe {
            let _ = ShowWindow(self.window, SW_HIDE);
        }
        // While it waits it holds on to as little as it can.
        self.listen();
        self.gpu = None;
        self.size = (0, 0);
        unsafe {
            let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
        }
    }

    /// Whether there's any point in drawing.
    fn seen(&self) -> bool {
        self.shown && self.display && !self.locked && self.gpu.is_some() && self.size != (0, 0) && !unsafe { IsIconic(self.window) }.as_bool()
    }

    /// Starts or stops listening to the light and to other apps' notifications.
    fn listen(&mut self) {
        let on = self.shown && self.display && !self.locked;
        if let Some(i) = &self.inbox {
            i.look(on && (self.front || !self.power.battery), self.power.battery);
        }
        let want = on && self.view.look.dim == crate::look::Dim::Sensor;
        if want && self.light.is_none() {
            let to = To(self.window);
            self.light = LightSensor::GetDefault().ok().and_then(|s| {
                let _ = s.SetReportInterval(s.MinimumReportInterval().unwrap_or(0).max(1000));
                if let Ok(r) = s.GetCurrentReading().and_then(|r| r.IlluminanceInLux()) {
                    to.say(LUX, r.to_bits() as usize);
                }
                let heard = s.ReadingChanged(&TypedEventHandler::new(move |_, a: Ref<LightSensorReadingChangedEventArgs>| {
                    if let Some(a) = a.as_ref() {
                        to.say(LUX, a.Reading()?.IlluminanceInLux()?.to_bits() as usize);
                    }
                    Ok(())
                }));
                heard.ok().map(|t| (s, t))
            });
        } else if !want {
            if let Some((s, t)) = self.light.take() {
                let _ = s.RemoveReadingChanged(t);
                let _ = s.SetReportInterval(0);
            }
        }
    }

    /// Finds out which app is being used. When it isn't this one, and it's on the same screen, everything here holds still
    /// and the screen may go off as usual. An app on another screen makes no difference.
    fn look_round(&mut self) {
        let was = self.front;
        unsafe {
            let f = GetForegroundWindow();
            let here = MonitorFromWindow(self.window, MONITOR_DEFAULTTONEAREST);
            self.front = f.is_invalid() || f == self.window || MonitorFromWindow(f, MONITOR_DEFAULTTONEAREST) != here || !over(f, self.window);
        }
        if was != self.front {
            self.view.wake();
            self.stale = true;
            self.listen();
        }
        self.keep_awake();
    }

    fn keep_awake(&mut self) {
        let want = self.seen() && self.front && room::awake(&self.view.look, self.power);
        if want != self.awake {
            self.awake = want;
            unsafe { SetThreadExecutionState(if want { ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED } else { ES_CONTINUOUS }) };
        }
    }

    fn powered(&mut self) {
        self.power = power();
        self.view.power(charge());
        self.stale |= self.view.look.own().battery != crate::face::Battery::Off;
        self.view.most_frames = room::frames(&Look { frames: 120, ..(*self.view.look).clone() }, self.power);
        self.hurry();
        self.keep_awake();
        self.listen();
    }
    /// Full speed, for the processor and for the screen, or back to saving power.
    fn brisk(&mut self, on: bool) {
        if on != std::mem::replace(&mut self.brisk, on) {
            self.boosted = crate::quick::boost(on) && on;
            self.hurry();
        }
    }
    fn hurry(&self) {
        // On battery, Windows may run this as slowly as it likes, but not while somebody's changing something.
        let slow = if self.power.battery && self.view.look.ease && !self.brisk { PROCESS_POWER_THROTTLING_EXECUTION_SPEED } else { 0 };
        let how = PROCESS_POWER_THROTTLING_STATE { Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION, ControlMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED, StateMask: slow };
        unsafe {
            let _ = SetProcessInformation(GetCurrentProcess(), ProcessPowerThrottling, &how as *const _ as _, size_of_val(&how) as u32);
        }
    }

    // Settings

    fn change(&mut self, mut l: Look) {
        let was = self.view.look.clone();
        if !l.same(&was) {
            l.changed = now_ms();
        }
        let idle = l.idle != was.idle;
        let power = (l.ease, l.awake, l.dim) != (was.ease, was.awake, was.dim);
        let now = self.now();
        self.view.set_look(l, now);
        self.save_at = Some(now + 1.);
        self.stale = true;
        if idle {
            self.waiting();
        }
        if power {
            self.powered();
        }
        self.judge(None);
    }
    fn save(&mut self) {
        self.save_at = None;
        self.view.learned = false;
        let text = self.view.look.save();
        if text == self.saved {
            return;
        }
        // Written beside the old one first, so that there's always a whole one.
        let new = self.file.with_extension("new");
        let folder = self.file.parent().map(std::fs::create_dir_all);
        if folder.is_some_and(|r| r.is_ok()) && std::fs::write(&new, &text).is_ok() && std::fs::rename(&new, &self.file).is_ok() {
            self.saved = text;
        }
    }

    // The whole set-up: to and from other devices, and backups

    fn home(&self) -> PathBuf {
        self.file.with_file_name("backups")
    }
    fn text(&self, people: bool) -> String {
        kit::write(&self.view.look.kit(), "laptop", now_ms(), people)
    }
    fn keep(&mut self, why: &str) -> bool {
        let ok = backups::keep(&self.home(), &self.text(true), why, now_ms());
        self.count();
        ok
    }
    /// Finds out which backups there are.
    fn count(&mut self) {
        self.kept = backups::all(&self.home());
        self.said = self.kept.iter().map(|c| (day_of(c.time), c.why.clone())).collect();
    }
    /// Does something that may take a while, and hears about it later.
    fn aside(&self, f: impl FnOnce() -> Answer + Send + 'static) -> std::thread::JoinHandle<()> {
        let (tell, to) = (self.answers.0.clone(), To(self.window));
        std::thread::spawn(move || {
            let _ = tell.send(f());
            to.say(ANSWER, 0);
        })
    }
    fn choose(&mut self, folder: bool) {
        if !std::mem::replace(&mut self.choosing, true) {
            let to = To(self.window);
            self.aside(move || {
                // All of it goes to the other thread, rather than only the part that's used.
                let to = to;
                let f = choose(to.0, folder);
                if folder {
                    Answer::Folder(f)
                } else {
                    Answer::File(f)
                }
            });
        }
    }
    fn answered(&mut self, a: Answer) {
        self.stale = true;
        match a {
            Answer::File(f) => {
                self.choosing = false;
                if let Some(f) = f {
                    self.offer(f);
                }
            }
            Answer::Folder(f) => {
                self.choosing = false;
                if let Some(f) = f {
                    let mut l = (*self.view.look).clone();
                    l.use_folder(&f);
                    self.change(l);
                    self.save();
                    self.back_up();
                }
            }
            Answer::Read(r) => self.ask(r),
            Answer::Saved(ok) => self.panel.say(if ok { "Saved." } else { "Saved in Vigil, but not in your folder. Choose the folder again." }),
        }
    }

    /// Puts today's copy in the folder that was chosen. It says how that went if [tell].
    fn outside(&mut self, tell: bool) {
        let folder = PathBuf::from(&self.view.look.folder);
        let (text, tell) = (self.text(true), tell.then(|| (self.answers.0.clone(), To(self.window))));
        let day = wall(now_ms()).map(|(t, _)| format!("{:04}-{:02}-{:02}", t.wYear, t.wMonth, t.wDay)).unwrap_or_default();
        self.writer = Some(std::thread::spawn(move || {
            let ok = backups::outside(&folder, &text, &day);
            if let Some((tell, to)) = tell {
                let _ = tell.send(Answer::Saved(ok));
                to.say(ANSWER, 0);
            }
        }));
    }
    /// A copy if it's been a day and something's changed since.
    fn daily(&mut self) {
        if backups::due(&self.home(), self.view.look.changed, now_ms()) && self.keep("Every day") && !self.view.look.folder.is_empty() {
            self.outside(false);
        }
    }
    fn back_up(&mut self) {
        if !self.keep("Saved by you") {
            self.panel.say("It couldn't be saved. The laptop may be full.");
        } else if self.view.look.folder.is_empty() {
            self.panel.say("Saved.");
        } else {
            self.outside(true);
        }
    }
    /// Reads a set-up that's been opened, whether or not the clock was, and then asks about it.
    fn offer(&mut self, file: PathBuf) {
        self.aside(move || Answer::Read(backups::read(&file)));
    }
    fn ask(&mut self, r: std::result::Result<Pack, String>) {
        if self.open(false).is_err() {
            return;
        }
        self.alone = false;
        self.settings(true);
        match r {
            Ok(pack) => {
                let older = self.view.look.changed > pack.saved && pack.saved > 0;
                self.panel.ask(Asked { when: day_of(pack.saved), older, pack });
            }
            Err(e) => self.panel.say(&e),
        }
        self.stale = true;
    }
    /// Nothing's replaced until there's a copy of what was here.
    fn take(&mut self, p: &Pack, whole: bool) {
        if !self.keep(if whole { "Before putting one back" } else { "Before a new set-up" }) {
            self.panel.say("Vigil couldn't keep a copy of what's here now, so it hasn't changed anything. The laptop may be full.");
            return;
        }
        let l = self.view.look.with(p, whole);
        self.change(l);
        self.save();
        self.settings(false);
    }

    /// Gets ready to open by itself, or stops being ready.
    fn waiting(&mut self) {
        let on = self.view.look.idle > 0;
        unsafe {
            let mut k = HKEY::default();
            if RegCreateKeyW(HKEY_CURRENT_USER, RUN, &mut k).is_ok() {
                if let (true, Ok(exe)) = (on, std::env::current_exe()) {
                    let line: Vec<u8> = format!("\"{}\" --wait\0", exe.display()).encode_utf16().flat_map(|c| c.to_le_bytes()).collect();
                    let _ = RegSetValueExW(k, w!("Vigil"), None, REG_SZ, Some(&line));
                } else {
                    let _ = RegDeleteValueW(k, w!("Vigil"));
                }
                let _ = RegCloseKey(k);
            }
            if on {
                SetCoalescableTimer(Some(self.window), 1, 30_000, None, 10_000);
            } else {
                let _ = KillTimer(Some(self.window), 1);
            }
        }
        self.tray(on);
    }
    fn tray(&mut self, on: bool) {
        if on == self.trayed {
            return;
        }
        self.trayed = on;
        unsafe {
            let mut n = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: self.window,
                uID: 1,
                uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
                uCallbackMessage: TRAY,
                hIcon: GetModuleHandleW(None).ok().and_then(|m| LoadIconW(Some(m.into()), PCWSTR(1 as _)).ok()).unwrap_or_default(),
                ..Default::default()
            };
            "Vigil".encode_utf16().enumerate().for_each(|(i, c)| n.szTip[i] = c);
            let _ = Shell_NotifyIconW(if on { NIM_ADD } else { NIM_DELETE }, &n);
        }
    }
    fn menu(&mut self) {
        unsafe {
            let Ok(m) = CreatePopupMenu() else { return };
            let _ = AppendMenuW(m, MF_STRING, 1, w!("Open the clock"));
            let _ = AppendMenuW(m, MF_STRING, 2, w!("Stop waiting and quit"));
            let mut p = POINT::default();
            let _ = GetCursorPos(&mut p);
            let _ = SetForegroundWindow(self.window);
            let r = TrackPopupMenu(m, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON, p.x, p.y, None, self.window, None);
            let _ = DestroyMenu(m);
            match r.0 {
                1 => push(Event::Open),
                2 => push(Event::Quit),
                _ => {}
            }
        }
    }

    /// Whether nobody's been here for long enough, and nothing's going on that shouldn't be interrupted.
    fn idle(&mut self) {
        let after = self.view.look.idle;
        if after == 0 || self.shown || self.locked || !self.display || power().battery {
            return;
        }
        unsafe {
            let mut l = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
            let _ = GetLastInputInfo(&mut l);
            if GetTickCount().wrapping_sub(l.dwTime) < after as u32 * 60_000 {
                return;
            }
            // A video or a call keeps the screen on, and that's how to tell.
            let mut held = 0u32;
            let r = CallNtPowerInformation(SystemExecutionState, None, 0, Some(&mut held as *mut _ as _), 4);
            let busy = r.is_ok() && held & ES_DISPLAY_REQUIRED.0 != 0;
            let quiet = SHQueryUserNotificationState().is_ok_and(|s| s == QUNS_ACCEPTS_NOTIFICATIONS || s == QUNS_QUIET_TIME);
            if !busy && quiet {
                let _ = self.open(true);
            }
        }
    }

    // What happens

    fn judge(&mut self, lux: Option<f32>) {
        if lux.is_some() || self.room.lux().is_some() {
            self.room.judge(self.now(), lux, self.view.look.night_lux as f32);
        }
        let dark = room::dim(&self.view.look, &self.room, self.hour());
        self.stale |= dark != self.view.dark;
        self.view.dark = dark;
    }

    fn act(&mut self, d: Do) {
        let now = self.now();
        match d {
            Do::Look(l) => self.change(*l),
            Do::Close if self.edit.open => self.editing(false),
            Do::Close => self.settings(false),
            Do::Edit => self.editing(true),
            Do::Setup => self.settings(true),
            Do::Send(people) => {
                let made = downloads().and_then(|d| backups::send(&d, &self.text(people)));
                if let Some(f) = made {
                    let name = f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    self.panel.say(&format!("It's in your Downloads as \u{201c}{name}\u{201d}. Drag it into Filex, then open it on the other device."));
                    show(f);
                } else {
                    self.panel.say("It couldn't be saved in your Downloads. The laptop may be full.");
                }
            }
            Do::Open => self.choose(false),
            Do::BackUp => self.back_up(),
            Do::Folder => self.choose(true),
            Do::Use(p, whole) => self.take(&p, whole),
            Do::PutBack(i) => match self.kept.get(i).map(|c| backups::read(&c.file)) {
                Some(Ok(p)) => self.take(&p, true),
                Some(Err(e)) => self.panel.say(&e),
                None => {}
            },
            Do::Demo(on) => {
                self.view.demo = on;
                self.view.set_mail(if on { mail::samples() } else { vec![] });
                self.post();
            }
            Do::Allow => unsafe {
                ShellExecuteW(None, w!("open"), w!("ms-settings:privacy-notifications"), None, None, SW_SHOWNORMAL);
            },
        }
        self.panel.hands.touched = now;
        self.stale = true;
    }
    fn settings(&mut self, open: bool) {
        if open {
            self.editing(false);
            self.count();
            self.panel.show(self.now());
        } else {
            self.panel.open = false;
        }
        self.arrange();
    }
    /// Starts or stops changing how it looks, over the clock itself.
    fn editing(&mut self, on: bool) {
        if on == self.edit.open {
            return;
        }
        let now = self.now();
        if on {
            self.settings(false);
            self.edit.show(now);
            if self.view.mail().is_empty() && !self.view.demo {
                self.lent = true;
                self.view.set_mail(mail::samples().into_iter().take(4).collect());
            }
        } else {
            self.edit.open = false;
            if std::mem::take(&mut self.lent) {
                self.view.set_mail(vec![]);
                self.post();
            }
        }
        self.view.edit(on, now);
        self.stale = true;
    }
    /// Shows what's really waiting, or the examples.
    fn post(&mut self) {
        if self.view.demo || self.lent {
            return;
        }
        let all = mail::sort(self.found.notes.clone());
        if all != self.view.mail() {
            self.view.set_mail(all);
            self.stale = true;
        }
    }

    /// How far a finger can stray without meaning to, in dots.
    fn slop(&self) -> f32 {
        8. * self.dots
    }

    /// A finger has got to here.
    fn moved_to(&mut self, x: f32, y: f32, now: f64) {
        let (slop, look) = (self.slop(), self.view.look.clone());
        let d = match self.on {
            On::Panel => {
                let t = self.panel.hands.drag(x, y, slop, &look, now);
                self.panel.then(t)
            }
            On::Edit => {
                let t = self.edit.hands.drag(x, y, slop, &look, now);
                self.edit.then(t, &look)
            }
            On::Clock => self.view.drag(x, y, slop, now).map(|l| Do::Look(Box::new(l))),
        };
        self.edit.hands.touched = now;
        if let Some(d) = d {
            self.act(d);
        }
    }

    fn event(&mut self, e: Event, ago: f64) {
        let now = self.now() - ago;
        let busy = matches!(e, Event::Press(..) | Event::Move(..) | Event::Lift(..) | Event::Pinch(_) | Event::Wheel(..) | Event::Key(..));
        self.stale |= busy;
        match e {
            Event::Press(x, y) => {
                self.on = if self.panel.covers(x) {
                    On::Panel
                } else if self.edit.covers(x, y) {
                    On::Edit
                } else {
                    On::Clock
                };
                match self.on {
                    On::Panel => self.panel.hands.press(x, y, now),
                    On::Edit => self.edit.hands.press(x, y, now),
                    On::Clock => self.view.press(x, y, now),
                }
                self.edit.hands.touched = now;
            }
            Event::Move(x, y) => self.moved_to(x, y, now),
            Event::Pinch(apart) => {
                if self.on == On::Clock {
                    if let Some(l) = self.view.pinched(apart, now) {
                        self.change(l);
                    }
                }
            }
            Event::Lift(x, y) => {
                // Something quick can be over before there's been any word of it moving.
                self.moved_to(x, y, now);
                let look = self.view.look.clone();
                let d = match self.on {
                    On::Panel => {
                        let t = self.panel.hands.lift(&look, now);
                        self.panel.then(t)
                    }
                    On::Edit => {
                        let t = self.edit.hands.lift(&look, now);
                        self.edit.then(t, &look)
                    }
                    // Anywhere but on the page puts it away.
                    On::Clock if self.panel.open => {
                        if self.view.tapped(x, y, self.slop()) {
                            self.settings(false);
                        }
                        self.view.forget();
                        None
                    }
                    On::Clock => {
                        self.view.lift(x, y, self.slop(), now);
                        None
                    }
                };
                if let Some(d) = d {
                    self.act(d);
                }
            }
            Event::Forget => self.view.forget(),
            Event::Hover(x, y) => {
                let (ox, oy) = *self.mouse.get_or_insert((x, y));
                let far = (x - ox).hypot(y - oy);
                if self.alone && far > 24. * self.dots {
                    self.close();
                } else if far > 2. {
                    if !self.alone {
                        self.mouse = Some((x, y));
                    }
                    self.moved = now;
                    self.cursor(true);
                }
            }
            Event::Wheel(by, x, y) => {
                if self.panel.open {
                    self.panel.hands.wheel(-by * 90., now);
                } else if self.edit.covers(x, y) {
                    self.edit.hands.wheel(-by * 60., now);
                } else if self.edit.open {
                    self.edit.hands.touched = now;
                    if let Some(l) = self.view.wheel(by, now) {
                        self.change(l);
                    }
                } else {
                    self.view.scroll_by(-by * 40., now);
                }
            }
            Event::Key(k, shift) => self.key(VIRTUAL_KEY(k), shift),
            Event::Size(w, h) => self.sized(w, h),
            Event::Fit => {
                if self.shown {
                    self.fit();
                }
            }
            Event::Front => {
                if self.shown {
                    self.look_round();
                }
            }
            Event::Display(on) => {
                self.display = on;
                self.again();
            }
            Event::Locked(on) => {
                self.locked = on;
                self.again();
            }
            Event::Power => self.powered(),
            Event::Time => {
                self.clock24 = day();
                self.judge(None);
                self.stale = true;
            }
            Event::Lux(l) => self.judge(Some(l)),
            Event::Mail => {
                if let Some(i) = &self.inbox {
                    let was = self.found.allowed;
                    self.found = i.found();
                    if !self.found.notes.is_empty() {
                        self.heard = self.heard.or(Some(now));
                    }
                    self.stale |= was != self.found.allowed;
                    // Rather than looking as though nobody had written.
                    if !self.found.allowed && !self.view.refused {
                        self.view.tell_off(now);
                    }
                    self.view.refused = !self.found.allowed;
                    // The first real one puts a stop to the examples.
                    let newest = self.found.notes.iter().map(|n| n.time).max().unwrap_or(0);
                    if self.view.demo && self.newest.is_some_and(|w| newest > w) {
                        self.view.demo = false;
                    }
                    if self.lent && !self.found.notes.is_empty() {
                        self.lent = false;
                    }
                    self.newest = Some(newest);
                }
                self.post();
            }
            Event::Picture => self.stale = true,
            Event::Open => {
                let _ = self.open(false);
            }
            // Whatever's being chosen comes first, as with any other window.
            Event::Close if self.choosing => {}
            Event::Close => self.close(),
            Event::Tray => self.menu(),
            Event::Idle => self.idle(),
            Event::Offer(f) => self.offer(f),
            Event::Answer => {
                while let Ok(a) = self.answers.1.try_recv() {
                    self.answered(a);
                }
            }
            Event::Quit => {
                self.daily();
                self.save();
                self.quit = true;
            }
        }
        self.asked();
    }
    /// Does whatever the clock can't do by itself. It can ask while it's being drawn, too, as when it has been held.
    fn asked(&mut self) {
        for ask in std::mem::take(&mut self.view.asks) {
            match ask {
                Ask::Clear(m) => {
                    self.found.notes.retain(|n| !m.ids.contains(&n.id));
                    if let Some(i) = self.inbox.as_ref().filter(|_| !m.ids.is_empty()) {
                        i.clear(m.ids);
                    }
                }
                Ask::NamesOnly => {
                    let mut l = (*self.view.look).clone();
                    l.names_only = !l.names_only;
                    self.change(l);
                }
                Ask::Edit => self.editing(true),
                Ask::Done => self.editing(false),
                Ask::Allow => self.act(Do::Allow),
                Ask::Settings => self.settings(true),
                Ask::Swipe(way) => {
                    let mut l = (*self.view.look).clone();
                    l.swipe(way);
                    self.change(l);
                }
                Ask::Wear(name) => {
                    let mut l = (*self.view.look).clone();
                    l.wear(&name);
                    self.change(l);
                }
                Ask::Close => self.close(),
            }
        }
    }

    /// The screen has gone off or come back on, or the laptop has been locked or unlocked.
    fn again(&mut self) {
        self.view.wake();
        self.stale = true;
        self.listen();
        self.keep_awake();
        self.judge(None);
    }

    fn key(&mut self, k: VIRTUAL_KEY, shift: bool) {
        if self.choosing {
            return;
        }
        let now = self.now();
        if self.alone {
            self.close();
            return;
        }
        let look = self.view.look.clone();
        if self.panel.open || self.edit.open {
            let edit = self.edit.open;
            let h = if edit { &mut self.edit.hands } else { &mut self.panel.hands };
            let way = match k {
                VK_LEFT | VK_UP => -1,
                _ => 1,
            };
            let t = match k {
                VK_ESCAPE => {
                    if edit {
                        self.editing(false);
                    } else if !self.panel.back() {
                        self.settings(false);
                    }
                    return;
                }
                VK_TAB => {
                    h.next(if shift { -1 } else { 1 }, now);
                    None
                }
                VK_RETURN | VK_SPACE => h.enter(&look, now),
                // With nothing chosen, the arrows move the time itself.
                VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN if edit && h.focus.is_none() => {
                    h.touched = now;
                    let (x, y) = if matches!(k, VK_LEFT | VK_RIGHT) { (way * 4, 0) } else { (0, way * 4) };
                    if let Some(l) = self.view.nudge(x, y, now) {
                        self.change(l);
                    }
                    return;
                }
                VK_OEM_PLUS | VK_ADD | VK_OEM_MINUS | VK_SUBTRACT if edit => {
                    h.touched = now;
                    let by = if matches!(k, VK_OEM_PLUS | VK_ADD) { 1. } else { -1. };
                    if let Some(l) = self.view.wheel(by, now) {
                        self.change(l);
                    }
                    return;
                }
                VK_UP | VK_DOWN => {
                    h.next(way, now);
                    None
                }
                VK_LEFT | VK_RIGHT => {
                    let t = h.nudge(way, &look, now);
                    if t.is_none() {
                        h.next(way, now);
                    }
                    t
                }
                _ => None,
            };
            let d = if edit { self.edit.then(t, &look) } else { self.panel.then(t) };
            if let Some(d) = d {
                self.act(d);
            }
            return;
        }
        match k {
            VK_ESCAPE => {
                if !self.view.back(now) {
                    self.close();
                }
            }
            VK_RIGHT | VK_TAB => self.view.turn_page(1, now),
            VK_LEFT => self.view.turn_page(-1, now),
            VK_DOWN => self.view.scroll_by(40., now),
            VK_UP => self.view.scroll_by(-40., now),
            VK_DELETE => self.view.clear(now),
            VK_S => self.settings(true),
            VK_E => self.editing(true),
            VK_N => self.view.asks.push(Ask::NamesOnly),
            VIRTUAL_KEY(c @ 0x30..=0x39) => {
                let mut l = (*look).clone();
                l.world = crate::swim::World::ALL[(c as usize + 9 - 0x30) % 10];
                self.change(l);
            }
            _ => {}
        }
    }

    /// The arrow goes away when it isn't being used.
    fn cursor(&mut self, on: bool) {
        let was = POST.with_borrow_mut(|p| std::mem::replace(&mut p.hidden, !on));
        if was == on {
            unsafe {
                // Taking the arrow away altogether leaves a few stray dots behind on some screens, so it's swapped for one with nothing in it.
                SetCursor(if on { LoadCursorW(None, IDC_ARROW).ok() } else { nothing() });
            }
        }
    }

    /// Whatever goes by the time, rather than by something happening. Gives back when to look again.
    fn tick(&mut self) -> f64 {
        let now = self.now();
        let mut next = f64::MAX;
        if let Some(t) = self.save_at {
            if t <= now {
                self.save();
            } else {
                next = next.min(t);
            }
        }
        if !self.shown {
            return next;
        }
        // It may be open for days. This never wakes anything up, and only looks when it's awake anyway.
        if now > self.looked {
            self.looked = now + 3600.;
            self.daily();
        }
        if self.view.learned {
            self.save_at = self.save_at.or(Some(now + 2.));
            next = next.min(now + 2.);
        }
        if self.room.unsure() && self.seen() {
            self.judge(None);
            next = next.min(now + 0.6);
        }
        if self.panel.open {
            if now - self.panel.hands.touched > PANEL {
                self.settings(false);
            } else {
                next = next.min(self.panel.hands.touched + PANEL + 0.1);
            }
        }
        if self.edit.open {
            if now - self.edit.hands.touched > PANEL {
                self.editing(false);
            } else {
                next = next.min(self.edit.hands.touched + PANEL + 0.1);
            }
        }
        if !POST.with_borrow(|p| p.hidden) {
            if now - self.moved > 3. {
                self.cursor(false);
            } else {
                next = next.min(self.moved + 3.05);
            }
        }
        next
    }

    fn draw(&mut self) {
        let now = self.now();
        let clock = clock(self.clock24);
        let facts = Facts {
            lux: self.room.lux().filter(|_| self.light.is_some()),
            refused: !self.found.allowed,
            demo: self.view.demo,
            version: env!("VIGIL_VERSION").into(),
            hertz: self.hertz as i32,
            most: self.most as i32,
            boosted: self.boosted,
            smooth: self.smooth,
            kept: vec![],
            folder: String::new(),
        };
        let facts = if self.panel.open {
            let folder = Path::new(&self.view.look.folder);
            let folder = folder.file_name().map_or(self.view.look.folder.clone(), |n| n.to_string_lossy().into_owned());
            Facts { kept: self.said.clone(), folder, ..facts }
        } else {
            facts
        };
        let dt = (now - self.last).clamp(0., 0.1) as f32;
        // The first picture after a rest is a small step like any other, so that nothing starts with a lurch.
        let dt = if self.pace == 0 { dt.min(1. / 60.) } else { dt };
        self.last = now;
        self.stale = false;
        // Fewer pictures than the screen can show, if that's what's wanted. Anything touched gets them all.
        let hold = if self.pace >= 120 { 1 } else { room::hold(self.hertz, self.pace) };
        let size = (self.size.0 as f32, self.size.1 as f32);
        let Some(g) = &mut self.gpu else { return };
        g.wait();
        g.gain = self.view.look.screen as f32 / 100. * if self.view.dark { 0.55 + 0.45 * self.view.look.night_level as f32 / 100. } else { 1. };
        if g.begin(self.view.k).is_err() {
            self.lost();
            return;
        }
        // While the controls slide, the scene behind them holds still as a finished picture, which leaves nearly all of
        // every frame to them. Anything that changes the scene still draws it afresh.
        let (open, scroll) = if self.panel.open { (true, self.panel.hands.scroll) } else { (self.edit.open, self.edit.hands.scroll) };
        if scroll != self.slid.0 {
            self.slid = (scroll, now);
        }
        let slides = open && self.slid.1 > 0. && now - self.slid.1 < 0.16;
        let same = self.still.as_ref().is_some_and(|l| Rc::ptr_eq(l, &self.view.look));
        let pace = if slides && same && g.recall() {
            Pace { fps: 120, wait: 1. }
        } else {
            let pace = self.view.draw(g, now, &clock);
            self.still = (slides && g.keep().is_ok()).then(|| self.view.look.clone());
            pace
        };
        if !open {
            g.forget();
        }
        if slides {
            if self.slides.0 == 0 {
                self.slides.1 = now;
            }
            self.slides.0 += 1;
        } else if self.slides.0 > 0 {
            // This picture's the one after the last of them, so there are as many gaps as there were pictures.
            if self.slides.0 > 20 {
                self.smooth = (self.slides.0 as f64 / (now - self.slides.1).max(0.01)).round() as i32;
            }
            self.slides = (0, 0.);
        }
        let night = self.view.dark as i32 as f32 * 0.9;
        self.edit.hush = self.view.moving();
        let sliding = self.edit.draw(g, size, self.dots, self.view.k, &self.view.look, &facts, night, dt);
        let sliding = self.panel.draw(g, size, self.dots, self.view.k, &self.view.look, &facts, night, dt) || sliding;
        if let Some(y) = self.edit.above() {
            self.view.above(y);
        }
        self.drawn += 1;
        if g.show(hold).is_err() {
            self.lost();
            return;
        }
        let was = self.pace;
        // Everything the screen has for as long as anything's being changed, whatever the scene behind is doing.
        let busy = self.edit.open && now - self.edit.hands.touched < 2.5 || self.panel.open && now - self.panel.hands.touched < 2.5;
        self.pace = if sliding || busy { 120 } else { pace.fps };
        self.due = now + pace.wait;
        // Nothing moves while another app's in use. The time still changes, but that's all.
        if !self.front && !self.panel.open {
            self.pace = 0;
            self.due = now + 60. - clock.minute.fract() * 60. + 0.015;
        }
        self.brisk(self.pace >= 120);
        if was > 0 && self.pace == 0 {
            if let Some(g) = &self.gpu {
                g.rest();
            }
        }
    }

    fn live(mut self, orders: Orders) -> Result<()> {
        self.powered();
        self.judge(None);
        let mut ended = false;
        while !self.quit {
            unsafe {
                let mut m = MSG::default();
                while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                    if m.message == WM_QUIT {
                        self.quit = true;
                    }
                    let _ = TranslateMessage(&m);
                    DispatchMessageW(&m);
                }
            }
            while let Some((e, when)) = POST.with_borrow_mut(|p| p.events.pop_front()) {
                self.event(e, ago(when));
            }
            if self.quit {
                break;
            }
            let mut next = self.tick();
            if let Some((file, seconds)) = &orders.check {
                if self.now() >= *seconds && !ended {
                    ended = true;
                    self.report(file);
                    self.quit = true;
                    continue;
                }
                next = next.min(*seconds);
            }
            if !self.seen() {
                self.brisk(false);
            }
            if self.seen() && (self.pace > 0 || self.stale) {
                self.draw();
                self.asked();
                continue;
            }
            // Nothing to do, so the laptop's left alone until something happens, or it's a new minute.
            if self.seen() {
                next = next.min(self.due);
            }
            let wait = if next == f64::MAX { INFINITE } else { ((next - self.now()).max(0.) * 1000.).ceil().min(3.6e6) as u32 };
            let r = unsafe { MsgWaitForMultipleObjectsEx(None, wait, QS_ALLINPUT, MWMO_INPUTAVAILABLE) };
            if r == WAIT_TIMEOUT && self.seen() {
                self.stale = true;
                self.judge(None);
            }
        }
        self.tray(false);
        // A slow folder gets a moment to finish, but not for ever.
        for _ in 0..30 {
            if self.writer.as_ref().is_none_or(|w| w.is_finished()) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        if let Some((s, t)) = self.light.take() {
            let _ = s.RemoveReadingChanged(t);
        }
        unsafe {
            if self.choosing {
                // The window for choosing belongs to another thread, which could keep this one waiting. Everything's saved.
                let _ = TerminateProcess(GetCurrentProcess(), 0);
            }
            let _ = DestroyWindow(self.window);
        }
        Ok(())
    }

    /// Writes down how it went. No message is ever part of this, only how many there were.
    fn report(&self, file: &PathBuf) {
        let mut used = (FILETIME::default(), FILETIME::default(), FILETIME::default(), FILETIME::default());
        unsafe {
            let _ = GetProcessTimes(GetCurrentProcess(), &mut used.0, &mut used.1, &mut used.2, &mut used.3);
        }
        let s = |f: FILETIME| ((f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64) as f64 / 1e7;
        let g = self.gpu.as_ref();
        let lines = [
            format!("version {}", env!("VIGIL_VERSION")),
            format!("graphics {}", g.map_or("none", |g| &g.name)),
            format!("pictures {:.0} MB", g.map_or(0., Gpu::weight)),
            format!("size {} x {}, {} dots to a unit, {} Hz", self.size.0, self.size.1, self.dots, self.hertz),
            format!("scene {}, moved {:?}, size {}, being changed {}", self.view.look.world.scene().id, (self.view.look.own().x, self.view.look.own().y), self.view.look.own().size, self.edit.open),
            format!("drawn {} in {:.1} s, and now {} times a second", self.drawn, self.now(), self.pace),
            format!("processor {:.2} s", s(used.2) + s(used.3)),
            format!("notifications allowed {}, waiting {}, asked {} times, first heard of one after {:.1} s", self.found.allowed, self.found.notes.len(), self.inbox.as_ref().map_or(0, |i| i.found().asked), self.heard.unwrap_or(-1.)),
            format!("full speed heard {}, asked for now {}, most {} Hz", crate::quick::honest(), self.boosted, self.most),
            format!("controls last slid at {} pictures a second", self.smooth),
            format!("light sensor {}", self.light.is_some()),
            format!("battery {}, saving {}, percent {:?}, shown as {:?}", self.power.battery, self.power.saving, self.power.percent, charge()),
            format!("set-up page {}, {} backups, night at {}", if self.panel.open { format!("{:?}", self.panel.sheet()) } else { "closed".into() }, backups::all(&self.home()).len(), self.view.look.night_level),
            format!("in front {}, keeping the screen on {}", self.front, self.awake),
        ];
        let _ = std::fs::write(file, lines.join("\r\n") + "\r\n");
    }
}

/// Says that something went wrong, in the one place that somebody who opened it would see.
pub fn sorry(e: &Error) {
    let text = HSTRING::from(format!("Vigil couldn't start.\n\n{}", e.message()));
    unsafe { MessageBoxW(None, &text, w!("Vigil"), MB_ICONWARNING) };
}
