//! Hidden window that listens to Windows, the tray icon and the library window.

use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering::Relaxed};

use anyhow::{Context, Result};
use marea_windows::engine_link::{COMMAND_MESSAGE, Command, HOST_CLASS, Status};
use marea_windows::process::quiet_command;
use windows::{
    Win32::{
        Foundation::*,
        System::{
            LibraryLoader::GetModuleHandleW,
            Power::{POWERBROADCAST_SETTING, RegisterPowerSettingNotification},
            RemoteDesktop::{NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification},
            SystemServices::GUID_CONSOLE_DISPLAY_STATE,
        },
        UI::{
            Accessibility::{HWINEVENTHOOK, SetWinEventHook},
            Shell::*,
            WindowsAndMessaging::*,
        },
    },
    core::{PCWSTR, w},
};

const TRAY_MESSAGE: u32 = WM_APP + 2;
const WINDOW_EXE: &str = "marea.exe";
/// Resource number given by build.rs.
const ICON: usize = 1;
const MENU_OPEN: usize = 1;
const MENU_PAUSE: usize = 2;
const MENU_QUIT: usize = 3;

/// Everything that happened since the last look.
#[derive(Default)]
pub struct Events {
    pub quit: bool,
    pub reload: bool,
    pub toggle_pause: bool,
    /// Monitors changed or the shell restarted.
    pub rebuild: bool,
    /// Some window appeared, went away or changed focus.
    pub recheck: bool,
    pub screen_off: Option<bool>,
    pub locked: Option<bool>,
}

impl Events {
    pub fn any(&self) -> bool {
        self.reload || self.toggle_pause || self.rebuild || self.recheck || self.screen_off.is_some() || self.locked.is_some()
    }
}

// The window procedure only leaves notes here; the main loop acts on them.
static QUIT: AtomicBool = AtomicBool::new(false);
static RELOAD: AtomicBool = AtomicBool::new(false);
static TOGGLE_PAUSE: AtomicBool = AtomicBool::new(false);
static REBUILD: AtomicBool = AtomicBool::new(false);
static RECHECK: AtomicBool = AtomicBool::new(false);
/// 0 = no news, 1 = no, 2 = yes.
static SCREEN_OFF: AtomicU32 = AtomicU32::new(0);
static LOCKED: AtomicU32 = AtomicU32::new(0);
static STATUS: AtomicIsize = AtomicIsize::new(Status::Idle as isize);
static PAUSED: AtomicBool = AtomicBool::new(false);
static SHELL_RESTARTED: AtomicU32 = AtomicU32::new(0);

pub struct Host {
    window: HWND,
}

impl Host {
    pub fn new() -> Result<Self> {
        unsafe {
            let instance: HINSTANCE = GetModuleHandleW(None)?.into();
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(procedure),
                hInstance: instance,
                lpszClassName: HOST_CLASS,
                ..Default::default()
            });
            // Not message-only: those never hear about monitors or the shell.
            let window = CreateWindowExW(WS_EX_TOOLWINDOW, HOST_CLASS, w!("Marea engine"), WS_POPUP, 0, 0, 0, 0, None, None, Some(instance), None)
                .context("No se pudo iniciar el motor")?;
            SHELL_RESTARTED.store(RegisterWindowMessageW(w!("TaskbarCreated")), Relaxed);
            let _ = WTSRegisterSessionNotification(window, NOTIFY_FOR_THIS_SESSION);
            let _ = RegisterPowerSettingNotification(HANDLE(window.0), &GUID_CONSOLE_DISPLAY_STATE, DEVICE_NOTIFY_WINDOW_HANDLE);
            for event in [EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND, EVENT_SYSTEM_MOVESIZEEND] {
                SetWinEventHook(event, event, None, Some(window_changed), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS);
            }
            let host = Self { window };
            add_tray_icon(window);
            Ok(host)
        }
    }

    pub fn pump(&self) -> Events {
        let mut message = MSG::default();
        unsafe {
            while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
        let flag = |f: &AtomicBool| f.swap(false, Relaxed);
        let answer = |f: &AtomicU32| match f.swap(0, Relaxed) {
            0 => None,
            value => Some(value == 2),
        };
        Events {
            quit: flag(&QUIT),
            reload: flag(&RELOAD),
            toggle_pause: flag(&TOGGLE_PAUSE),
            rebuild: flag(&REBUILD),
            recheck: flag(&RECHECK),
            screen_off: answer(&SCREEN_OFF),
            locked: answer(&LOCKED),
        }
    }

    pub fn publish(&self, status: Status, paused: bool) {
        STATUS.store(status as isize, Relaxed);
        PAUSED.store(paused, Relaxed);
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        unsafe {
            let _ = Shell_NotifyIconW(NIM_DELETE, &tray_icon(self.window));
        }
    }
}

unsafe extern "system" fn window_changed(_: HWINEVENTHOOK, _: u32, _: HWND, _: i32, _: i32, _: u32, _: u32) {
    RECHECK.store(true, Relaxed);
}

unsafe extern "system" fn procedure(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        COMMAND_MESSAGE => {
            match Command::from_code(w.0) {
                Some(Command::Reload) => RELOAD.store(true, Relaxed),
                Some(Command::Quit) => QUIT.store(true, Relaxed),
                Some(Command::Status) => return LRESULT(STATUS.load(Relaxed)),
                None => {}
            }
            return LRESULT(0);
        }
        TRAY_MESSAGE => {
            match l.0 as u32 & 0xFFFF {
                WM_LBUTTONUP => open_library(),
                WM_RBUTTONUP => show_menu(window),
                _ => {}
            }
            return LRESULT(0);
        }
        WM_DISPLAYCHANGE => REBUILD.store(true, Relaxed),
        WM_WTSSESSION_CHANGE => match w.0 as u32 {
            WTS_SESSION_LOCK => LOCKED.store(2, Relaxed),
            WTS_SESSION_UNLOCK => LOCKED.store(1, Relaxed),
            _ => {}
        },
        WM_POWERBROADCAST if w.0 as u32 == PBT_POWERSETTINGCHANGE => {
            let setting = unsafe { &*(l.0 as *const POWERBROADCAST_SETTING) };
            if setting.PowerSetting == GUID_CONSOLE_DISPLAY_STATE {
                SCREEN_OFF.store(if setting.Data[0] == 0 { 2 } else { 1 }, Relaxed);
            }
            return LRESULT(1);
        }
        WM_CLOSE | WM_ENDSESSION => {
            QUIT.store(true, Relaxed);
            return LRESULT(0);
        }
        _ if message != 0 && message == SHELL_RESTARTED.load(Relaxed) => {
            add_tray_icon(window);
            REBUILD.store(true, Relaxed);
        }
        _ => {}
    }
    unsafe { DefWindowProcW(window, message, w, l) }
}

fn tray_icon(window: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: window, uID: 1, ..Default::default() }
}

fn add_tray_icon(window: HWND) {
    let mut icon = tray_icon(window);
    icon.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    icon.uCallbackMessage = TRAY_MESSAGE;
    for (slot, letter) in icon.szTip.iter_mut().zip("Marea".encode_utf16()) {
        *slot = letter;
    }
    unsafe {
        let (width, height) = (GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON));
        if let Ok(module) = GetModuleHandleW(None)
            && let Ok(image) = LoadImageW(Some(module.into()), PCWSTR(ICON as *const u16), IMAGE_ICON, width, height, LR_SHARED)
        {
            icon.hIcon = HICON(image.0);
        }
        let _ = Shell_NotifyIconW(NIM_ADD, &icon);
    }
}

fn show_menu(window: HWND) {
    unsafe {
        let Ok(menu) = CreatePopupMenu() else { return };
        let pause = if PAUSED.load(Relaxed) { w!("Reanudar") } else { w!("Pausar") };
        let _ = AppendMenuW(menu, MF_STRING, MENU_OPEN, w!("Abrir Marea"));
        let _ = AppendMenuW(menu, MF_STRING, MENU_PAUSE, pause);
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        let _ = AppendMenuW(menu, MF_STRING, MENU_QUIT, w!("Quitar el fondo y salir"));
        let _ = SetMenuDefaultItem(menu, MENU_OPEN as u32, 0);
        let mut cursor = POINT::default();
        let _ = GetCursorPos(&mut cursor);
        // Without the focus the menu would not close when clicking elsewhere.
        let _ = SetForegroundWindow(window);
        let choice = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON, cursor.x, cursor.y, None, window, None);
        let _ = DestroyMenu(menu);
        match choice.0 as usize {
            MENU_OPEN => open_library(),
            MENU_PAUSE => TOGGLE_PAUSE.store(true, Relaxed),
            MENU_QUIT => QUIT.store(true, Relaxed),
            _ => {}
        }
    }
}

fn open_library() {
    if let Ok(engine) = std::env::current_exe() {
        let _ = quiet_command(engine.with_file_name(WINDOW_EXE)).spawn();
    }
}
