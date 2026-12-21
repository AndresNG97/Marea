use std::path::Path;

use anyhow::{Result, ensure};
use windows::{
    Win32::{Foundation::ERROR_SUCCESS, System::Registry::*},
    core::{PCWSTR, w},
};

use crate::wide;

const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const NAME: PCWSTR = w!("Marea");

pub fn is_enabled() -> bool {
    unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN, NAME, RRF_RT_REG_SZ, None, None, None) == ERROR_SUCCESS }
}

/// Registers the engine only: the window with the library never opens on its own.
pub fn set(engine: Option<&Path>) -> Result<()> {
    let result = unsafe {
        match engine {
            Some(path) => {
                let command = wide(format!("\"{}\"", path.display()));
                RegSetKeyValueW(HKEY_CURRENT_USER, RUN, NAME, REG_SZ.0, Some(command.as_ptr().cast()), (command.len() * 2) as u32)
            }
            None if !is_enabled() => ERROR_SUCCESS,
            None => RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME),
        }
    };
    ensure!(result == ERROR_SUCCESS, "Windows no dejó cambiar el inicio automático");
    Ok(())
}
