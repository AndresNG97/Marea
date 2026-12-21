//! Monitors, the layer behind the desktop icons and the windows that cover it.

use std::{cell::Cell, sync::Once};

use anyhow::{Context, Result};
use marea_core::{geometry::Rect, pause::MonitorArea};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        System::LibraryLoader::GetModuleHandleW,
        UI::{HiDpi::*, WindowsAndMessaging::*},
    },
    core::{BOOL, PCWSTR, w},
};

/// Windows keeps drawing windows that are out of sight as long as they are not minimised.
const BACKSTAGE: i32 = -20_000;
const SURFACE_CLASS: PCWSTR = w!("MareaSurface");
/// Undocumented message that makes the shell create the layer behind the icons.
const SPAWN_WALLPAPER_LAYER: u32 = 0x052C;

#[derive(Clone, Debug)]
pub struct Monitor {
    /// Survives reboots and cable order, unlike `\\.\DISPLAY1`.
    pub key: String,
    pub area: MonitorArea,
    pub primary: bool,
}

pub fn use_real_pixels() {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

pub fn monitors() -> Vec<Monitor> {
    unsafe extern "system" fn collect(handle: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> BOOL {
        let list = unsafe { &mut *(list.0 as *mut Vec<Monitor>) };
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        unsafe {
            if GetMonitorInfoW(handle, &mut info as *mut _ as *mut MONITORINFO).as_bool() {
                list.push(Monitor {
                    key: monitor_key(&info.szDevice),
                    area: MonitorArea { full: rect(info.monitorInfo.rcMonitor), work: rect(info.monitorInfo.rcWork) },
                    primary: info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0,
                });
            }
        }
        true.into()
    }
    let mut list: Vec<Monitor> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(collect), LPARAM(&mut list as *mut _ as isize));
    }
    list.sort_by_key(|m| (!m.primary, m.area.full.left, m.area.full.top));
    list
}

fn monitor_key(device: &[u16]) -> String {
    let mut display = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
    let found = unsafe { EnumDisplayDevicesW(PCWSTR(device.as_ptr()), 0, &mut display, EDD_GET_DEVICE_INTERFACE_NAME) };
    if found.as_bool() && display.DeviceID[0] != 0 { text(&display.DeviceID) } else { text(device) }
}

/// The window that draws the desktop background, and the screen position of its origin.
fn wallpaper_layer() -> Result<HWND> {
    unsafe extern "system" fn after_icons(window: HWND, found: LPARAM) -> BOOL {
        unsafe {
            if FindWindowExW(Some(window), None, w!("SHELLDLL_DefView"), None).is_ok()
                && let Ok(layer) = FindWindowExW(None, Some(window), w!("WorkerW"), None)
            {
                *(found.0 as *mut HWND) = layer;
                return false.into();
            }
        }
        true.into()
    }
    unsafe {
        let shell = FindWindowW(w!("Progman"), None).context("El escritorio de Windows no está listo")?;
        SendMessageTimeoutW(shell, SPAWN_WALLPAPER_LAYER, WPARAM(0xD), LPARAM(1), SMTO_NORMAL, 1000, None);
        // Windows 11 24H2 and later keep the layer inside the shell window.
        if let Ok(layer) = FindWindowExW(Some(shell), None, w!("WorkerW"), None) {
            return Ok(layer);
        }
        let mut layer = HWND::default();
        let _ = EnumWindows(Some(after_icons), LPARAM(&mut layer as *mut _ as isize));
        Ok(if layer.is_invalid() { shell } else { layer })
    }
}

/// A hidden window ready to be drawn on, placed behind the icons. `area` is in screen coordinates.
pub fn create_wallpaper_window(area: &Rect) -> Result<HWND> {
    unsafe extern "system" fn procedure(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        match message {
            WM_ERASEBKGND => LRESULT(1),
            WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
            _ => unsafe { DefWindowProcW(window, message, w, l) },
        }
    }
    static REGISTER: Once = Once::new();
    unsafe {
        let instance = GetModuleHandleW(None)?.into();
        REGISTER.call_once(|| {
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(procedure),
                hInstance: instance,
                lpszClassName: SURFACE_CLASS,
                ..Default::default()
            });
        });
        let parent = wallpaper_layer()?;
        let mut origin = [POINT { x: area.left, y: area.top }];
        MapWindowPoints(None, Some(parent), &mut origin);
        CreateWindowExW(
            WS_EX_NOACTIVATE | WS_EX_TRANSPARENT,
            SURFACE_CLASS,
            w!("Marea surface"),
            WS_CHILD | WS_CLIPSIBLINGS,
            origin[0].x,
            origin[0].y,
            area.width(),
            area.height(),
            Some(parent),
            None,
            Some(instance),
            None,
        )
        .context("No se pudo crear la ventana del fondo")
    }
}

pub fn show_window(window: HWND) {
    unsafe {
        let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
    }
}

pub fn destroy_window(window: HWND) {
    unsafe {
        let _ = DestroyWindow(window);
    }
}

pub fn window_exists(window: HWND) -> bool {
    unsafe { IsWindow(Some(window)).as_bool() }
}

pub fn find_window(class: &str, title: &str) -> Option<HWND> {
    let (class, title) = (crate::wide(class), crate::wide(title));
    unsafe { FindWindowW(PCWSTR(class.as_ptr()), PCWSTR(title.as_ptr())).ok() }
}

/// For a program that is opened twice: shows the window that is already there.
pub fn bring_to_front(title: &str) {
    let title = crate::wide(title);
    unsafe {
        if let Ok(window) = FindWindowW(None, PCWSTR(title.as_ptr())) {
            if IsIconic(window).as_bool() {
                let _ = ShowWindow(window, SW_RESTORE);
            }
            let _ = SetForegroundWindow(window);
        }
    }
}

/// Resizes a window and takes it beyond every monitor, where neither the user nor the mouse reach it.
pub fn send_backstage(window: HWND, width: u32, height: u32) {
    unsafe {
        let _ = SetWindowPos(window, Some(HWND_BOTTOM), BACKSTAGE, BACKSTAGE, width as i32, height as i32, SWP_NOACTIVATE);
    }
}

/// Makes Windows paint its own background again once ours is gone.
pub fn repaint_desktop() {
    unsafe {
        let _ = SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, None, SPIF_UPDATEINIFILE);
    }
}

/// Opaque windows the user can see, which therefore hide what is behind them.
pub fn covering_windows() -> Vec<Rect> {
    unsafe extern "system" fn collect(window: HWND, list: LPARAM) -> BOOL {
        if let Some(rect) = covering_rect(window) {
            unsafe { (*(list.0 as *mut Vec<Rect>)).push(rect) };
        }
        true.into()
    }
    let mut list: Vec<Rect> = Vec::with_capacity(16);
    unsafe {
        let _ = EnumWindows(Some(collect), LPARAM(&mut list as *mut _ as isize));
    }
    list
}

fn covering_rect(window: HWND) -> Option<Rect> {
    unsafe {
        if !IsWindowVisible(window).as_bool() || IsIconic(window).as_bool() {
            return None;
        }
        // Overlays (FPS counters, crosshairs, capture tools) are see-through.
        let style = WINDOW_EX_STYLE(GetWindowLongPtrW(window, GWL_EXSTYLE) as u32);
        if style.contains(WS_EX_TRANSPARENT) || style.contains(WS_EX_NOACTIVATE) || is_see_through(window, style) {
            return None;
        }
        // Windows on other virtual desktops and suspended apps are "cloaked".
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(window, DWMWA_CLOAKED, &mut cloaked as *mut _ as *mut _, 4);
        if cloaked != 0 || is_shell(window) {
            return None;
        }
        // Unlike GetWindowRect, this leaves out the invisible resize borders.
        let mut bounds = RECT::default();
        DwmGetWindowAttribute(window, DWMWA_EXTENDED_FRAME_BOUNDS, &mut bounds as *mut _ as *mut _, size_of::<RECT>() as u32)
            .ok()?;
        Some(rect(bounds)).filter(|r| r.area() > 0)
    }
}

fn is_see_through(window: HWND, style: WINDOW_EX_STYLE) -> bool {
    if !style.contains(WS_EX_LAYERED) {
        return false;
    }
    let (mut alpha, mut flags) = (255u8, LAYERED_WINDOW_ATTRIBUTES_FLAGS(0));
    // Fails for windows drawn with per-pixel alpha, which is what overlays do.
    match unsafe { GetLayeredWindowAttributes(window, None, Some(&mut alpha), Some(&mut flags)) } {
        Ok(()) => flags.contains(LWA_COLORKEY) || (flags.contains(LWA_ALPHA) && alpha < 250),
        Err(_) => true,
    }
}

fn is_shell(window: HWND) -> bool {
    thread_local!(static SHELL: Cell<isize> = const { Cell::new(0) });
    let shell = SHELL.with(|cached| {
        if cached.get() == 0 || !window_exists(HWND(cached.get() as *mut _)) {
            cached.set(unsafe { GetShellWindow() }.0 as isize);
        }
        cached.get()
    });
    if window.0 as isize == shell {
        return true;
    }
    let mut class = [0u16; 16];
    let length = unsafe { GetClassNameW(window, &mut class) } as usize;
    String::from_utf16_lossy(&class[..length]) == "WorkerW"
}

fn rect(r: RECT) -> Rect {
    Rect::new(r.left, r.top, r.right, r.bottom)
}

pub(crate) fn text(buffer: &[u16]) -> String {
    let end = buffer.iter().position(|c| *c == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..end])
}
