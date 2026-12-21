//! How the window talks to the engine: plain window messages, nothing listening on the network.

use std::path::Path;

use anyhow::{Context, Result};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, WPARAM},
        UI::WindowsAndMessaging::*,
    },
    core::{PCWSTR, w},
};

use crate::process::quiet_command;

pub const HOST_CLASS: PCWSTR = w!("MareaEngineHost");
pub const COMMAND_MESSAGE: u32 = WM_APP + 1;
pub const ENGINE_EXE: &str = "marea-engine.exe";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Command {
    /// Read the settings again.
    Reload = 1,
    Quit = 2,
    Status = 3,
}

impl Command {
    pub fn from_code(code: usize) -> Option<Self> {
        [Self::Reload, Self::Quit, Self::Status].into_iter().find(|c| *c as usize == code)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(isize)]
pub enum Status {
    Playing = 1,
    PausedByUser = 2,
    /// Nobody can see the desktop, or a rule asks for rest.
    Resting = 3,
    Idle = 4,
    Failed = 5,
}

impl Status {
    fn from_code(code: isize) -> Option<Self> {
        [Self::Playing, Self::PausedByUser, Self::Resting, Self::Idle, Self::Failed].into_iter().find(|s| *s as isize == code)
    }
}

fn host() -> Option<HWND> {
    unsafe { FindWindowW(HOST_CLASS, None).ok() }
}

pub fn process_id() -> Option<u32> {
    let mut id = 0;
    unsafe { GetWindowThreadProcessId(host()?, Some(&mut id)) };
    (id != 0).then_some(id)
}

pub fn status() -> Option<Status> {
    let mut answer = 0usize;
    unsafe {
        SendMessageTimeoutW(host()?, COMMAND_MESSAGE, WPARAM(Command::Status as usize), LPARAM(0), SMTO_ABORTIFHUNG, 200, Some(&mut answer));
    }
    Status::from_code(answer as isize)
}

pub fn send(command: Command) -> bool {
    host().is_some_and(|h| unsafe { PostMessageW(Some(h), COMMAND_MESSAGE, WPARAM(command as usize), LPARAM(0)).is_ok() })
}

/// Applies the saved settings, starting the engine if it is not there.
pub fn apply(engine: &Path) -> Result<()> {
    if !send(Command::Reload) {
        quiet_command(engine).spawn().with_context(|| format!("No se pudo abrir {}", engine.display()))?;
    }
    Ok(())
}
