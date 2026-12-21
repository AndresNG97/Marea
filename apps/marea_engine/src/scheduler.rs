use std::time::Instant;

use anyhow::{Context, Result};
use windows::Win32::{
    Foundation::{CloseHandle, HANDLE},
    System::Threading::*,
    UI::WindowsAndMessaging::{MWMO_INPUTAVAILABLE, MsgWaitForMultipleObjectsEx, QS_ALLINPUT},
};

/// Sleeps until the next frame without spinning, and wakes at once for window messages.
pub struct Scheduler {
    timer: HANDLE,
}

impl Scheduler {
    pub fn new() -> Result<Self> {
        let timer = unsafe {
            CreateWaitableTimerExW(None, None, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0)
                .context("Windows no ofrece temporizadores precisos")?
        };
        Ok(Self { timer })
    }

    /// `None` waits for a message, however long it takes.
    pub fn sleep_until(&mut self, wake_at: Option<Instant>) {
        unsafe {
            let handles = [self.timer];
            let handles = match wake_at {
                None => None,
                Some(at) => {
                    let ticks = at.saturating_duration_since(Instant::now()).as_nanos() as i64 / 100;
                    if ticks == 0 {
                        return;
                    }
                    let _ = SetWaitableTimer(self.timer, &-ticks, 0, None, None, false);
                    Some(&handles[..])
                }
            };
            MsgWaitForMultipleObjectsEx(handles, INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
        }
    }
}

impl Drop for Scheduler {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.timer);
        }
    }
}
