use super::*;
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFYICONDATAW,
};

pub const CALLBACK: u32 = WM_APP + 2;
pub const HIDE: u32 = WM_APP + 3;
pub const RECREATE: u32 = WM_APP + 4;
pub const OPEN: u32 = WM_APP + 5;

pub fn taskbar_created() -> u32 {
    static MESSAGE: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *MESSAGE.get_or_init(|| unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) })
}

pub struct Tray(NOTIFYICONDATAW);
impl Tray {
    pub unsafe fn new(hwnd: HWND, icon: HICON) -> Self {
        let mut data: NOTIFYICONDATAW = std::mem::zeroed();
        data.cbSize = std::mem::size_of_val(&data) as u32;
        data.hWnd = hwnd;
        data.uID = 1;
        data.hIcon = icon;
        data.uCallbackMessage = CALLBACK;
        data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        let tip = wide("Pulse");
        data.szTip[..tip.len()].copy_from_slice(&tip);
        Shell_NotifyIconW(NIM_ADD, &data);
        Self(data)
    }

    // Never leave the dashboard inaccessible if Explorer is unavailable.
    pub unsafe fn ensure(&self) -> bool {
        Shell_NotifyIconW(NIM_MODIFY, &self.0) != 0 || Shell_NotifyIconW(NIM_ADD, &self.0) != 0
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &self.0);
        }
    }
}

pub unsafe fn open(hwnd: HWND) {
    ShowWindow(hwnd, SW_RESTORE);
    SetForegroundWindow(hwnd);
    InvalidateRect(hwnd, null_mut(), 0);
}

pub unsafe fn menu(hwnd: HWND) {
    let menu = CreatePopupMenu();
    if menu.is_null() {
        open(hwnd);
        return;
    }
    let (show, exit) = UI.with_borrow(|v| {
        (
            wide(v.tr("فتح Pulse", "Open Pulse")),
            wide(v.tr("خروج من Pulse", "Exit Pulse")),
        )
    });
    AppendMenuW(menu, MF_STRING, 1, show.as_ptr());
    AppendMenuW(menu, MF_STRING, 2, exit.as_ptr());
    let mut pt = POINT { x: 0, y: 0 };
    GetCursorPos(&mut pt);
    SetForegroundWindow(hwnd);
    let choice = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY,
        pt.x,
        pt.y,
        0,
        hwnd,
        null_mut(),
    );
    DestroyMenu(menu);
    PostMessageW(hwnd, WM_NULL, 0, 0);
    match choice {
        1 => open(hwnd),
        2 => PostQuitMessage(0),
        _ => (),
    }
}
