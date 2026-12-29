//! Asks Windows what's waiting. This is Windows' own way for one app to see the others' notifications, which has a switch
//! of its own in its settings. It works for ordinary programs, except that Windows won't tell them when something changes.
//! So this watches for Windows writing in its own notebook, without ever opening it, and then asks properly.

use crate::mail::Note;
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Threading::*;
use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};
use windows::UI::Notifications::Management::{UserNotificationListener, UserNotificationListenerAccessStatus};
use windows::UI::Notifications::{KnownNotificationBindings, NotificationKinds, UserNotification};

enum Say {
    Clear(Vec<u32>),
    /// Whether anybody's looking, and whether to go easy on the battery.
    Look(bool, bool),
    Again,
}

#[derive(Default, Clone)]
pub struct Found {
    pub allowed: bool,
    pub notes: Vec<Note>,
    /// How many times Windows has been asked, for the self-check.
    pub asked: usize,
}

pub struct Inbox {
    say: Sender<Say>,
    bell: Arc<Bell>,
    found: Arc<Mutex<Found>>,
}

/// Wakes the thread up.
struct Bell(HANDLE);
unsafe impl Send for Bell {}
unsafe impl Sync for Bell {}
impl Drop for Bell {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

impl Inbox {
    /// [tell] is called from another thread when something has changed.
    pub fn open(tell: impl Fn() + Send + 'static) -> Result<Inbox> {
        let bell = Arc::new(Bell(unsafe { CreateEventW(None, false, false, None)? }));
        let found = Arc::new(Mutex::new(Found::default()));
        let (say, said) = channel();
        let (b, f) = (bell.clone(), found.clone());
        std::thread::Builder::new()
            .name("notifications".into())
            .spawn(move || unsafe {
                let _ = RoInitialize(RO_INIT_MULTITHREADED);
                let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
                let folder = std::env::var("LOCALAPPDATA").unwrap_or_default() + "\\Microsoft\\Windows\\Notifications";
                let watch = FindFirstChangeNotificationW(&HSTRING::from(folder), false, FILE_NOTIFY_CHANGE_LAST_WRITE | FILE_NOTIFY_CHANGE_SIZE).ok();
                let (mut looking, mut easy) = (true, false);
                let mut first = true;
                loop {
                    while let Ok(s) = said.try_recv() {
                        match s {
                            Say::Clear(ids) => {
                                if let Ok(l) = UserNotificationListener::Current() {
                                    ids.into_iter().for_each(|id| drop(l.RemoveNotification(id)));
                                }
                            }
                            Say::Look(l, e) => (looking, easy) = (l, e),
                            Say::Again => {}
                        }
                    }
                    if looking {
                        let now = read();
                        let mut f = f.lock().unwrap();
                        let (allowed, notes) = now.map_or((false, vec![]), |n| (true, n));
                        let same = f.allowed == allowed && f.notes == notes;
                        *f = Found { allowed, notes, asked: f.asked + 1 };
                        drop(f);
                        if !same || first {
                            first = false;
                            tell();
                        }
                        // However busy Windows is, this never asks more than about once a second.
                        if WaitForSingleObject(b.0, 900) == WAIT_OBJECT_0 {
                            continue;
                        }
                    }
                    let handles = [b.0, watch.unwrap_or_default()];
                    let some = if watch.is_some() && looking { &handles[..] } else { &handles[..1] };
                    // The notebook isn't always written straight away, so it looks now and then as well.
                    let wait = if !looking {
                        INFINITE
                    } else if easy {
                        20_000
                    } else {
                        6_000
                    };
                    let r = WaitForMultipleObjects(some, false, wait);
                    if r.0 == WAIT_OBJECT_0.0 + 1 {
                        let _ = FindNextChangeNotification(handles[1]);
                        if WaitForSingleObject(b.0, 120) == WAIT_OBJECT_0 {
                            let _ = SetEvent(b.0);
                        }
                    } else if r == WAIT_FAILED {
                        std::thread::sleep(std::time::Duration::from_secs(5));
                    }
                    if Arc::strong_count(&b) == 1 {
                        return;
                    }
                }
            })
            .map_err(|_| Error::from(E_OUTOFMEMORY))?;
        Ok(Inbox { say, bell, found })
    }

    fn tell(&self, s: Say) {
        let _ = self.say.send(s);
        unsafe {
            let _ = SetEvent(self.bell.0);
        }
    }
    pub fn found(&self) -> Found {
        self.found.lock().unwrap().clone()
    }
    pub fn clear(&self, ids: Vec<u32>) {
        self.tell(Say::Clear(ids));
    }
    pub fn look(&self, looking: bool, easy: bool) {
        self.tell(Say::Look(looking, easy));
    }
    pub fn again(&self) {
        self.tell(Say::Again);
    }
}

/// Waits for Windows to answer, but not for ever, or one lost question would mean never hearing anything again.
macro_rules! within {
    ($ask:expr, $seconds:expr) => {{
        let asked = $ask;
        let until = std::time::Instant::now() + std::time::Duration::from_secs($seconds);
        while asked.Status()?.0 == 0 {
            if std::time::Instant::now() > until {
                return Err(E_FAIL.into());
            }
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        asked.GetResults()?
    }};
}

/// Everything that's waiting, or an error if Windows won't say.
fn read() -> Result<Vec<Note>> {
    let l = UserNotificationListener::Current()?;
    let mut may = l.GetAccessStatus()?;
    if may == UserNotificationListenerAccessStatus::Unspecified {
        may = within!(l.RequestAccessAsync()?, 60);
    }
    if may != UserNotificationListenerAccessStatus::Allowed {
        return Err(E_ACCESSDENIED.into());
    }
    let all = within!(l.GetNotificationsAsync(NotificationKinds::Toast)?, 15);
    // One bad one doesn't stop the rest.
    Ok(all.into_iter().filter_map(|n| note(&n).ok()).filter(|n| !n.words.is_empty()).collect())
}

fn note(n: &UserNotification) -> Result<Note> {
    let app = n.AppInfo();
    let id = app.as_ref().ok().and_then(|a| a.AppUserModelId().ok()).unwrap_or_default().to_string();
    let label = app.ok().and_then(|a| a.DisplayInfo().ok()).and_then(|d| d.DisplayName().ok()).unwrap_or_default().to_string();
    let visual = n.Notification()?.Visual()?;
    let shown = visual.GetBinding(&KnownNotificationBindings::ToastGeneric()?).or_else(|_| visual.Bindings()?.GetAt(0))?;
    let words = shown.GetTextElements()?.into_iter().filter_map(|t| t.Text().ok()).map(|t| t.to_string()).collect();
    Ok(Note { id: n.Id()?, app: id, label, words, time: n.CreationTime()?.UniversalTime })
}
