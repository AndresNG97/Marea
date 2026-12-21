//! Windows adapters: everything that touches Win32, Direct3D or Media Foundation.
#![cfg(windows)]

pub mod autostart;
pub mod decoder;
pub mod desktop;
pub mod engine_link;
pub mod ffmpeg;
pub mod gpu;
pub mod inspector;
pub mod paths;
pub mod process;
pub mod recorder;
pub mod renderer;
pub mod system;

/// Null-terminated UTF-16, kept alive by the caller while Windows reads it.
pub fn wide(text: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    text.as_ref().encode_wide().chain([0]).collect()
}
