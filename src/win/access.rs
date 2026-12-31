use super::*;
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;

pub unsafe fn frame(hwnd: HWND) {
    // Older Windows versions safely ignore unsupported attributes.
    for (attr, value) in [
        (20, 1u32),
        (33, 2),
        (34, 0x443122),
        (35, 0x19100b),
        (36, 0xfff6f1),
    ] {
        DwmSetWindowAttribute(hwnd, attr, (&value as *const u32).cast(), 4);
    }
}

unsafe extern "system" fn prompt(hwnd: HWND, msg: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            draw::welcome(hwnd);
            0
        }
        WM_ERASEBKGND => 1,
        WM_KEYDOWN if a == VK_ESCAPE as usize || a == VK_RETURN as usize => {
            PostMessageW(hwnd, WM_APP, 2, 0);
            0
        }
        WM_LBUTTONUP => {
            let (x, y) = (b & 65535, (b >> 16) & 65535);
            let choice = match (x, y) {
                (32..=487, 158..=202) => 1,
                (32..=487, 213..=257) => 2,
                (32..=487, 264..=308) => 3,
                (380..=504, 8..=52) => 4,
                _ => 0,
            };
            PostMessageW(hwnd, WM_APP, choice, 0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, a, b),
    }
}

// True means the current process must exit before starting collectors.
pub unsafe fn before_start(admin: bool) -> bool {
    if admin || std::env::args_os().any(|x| x == "--standard") {
        return false;
    }
    let pref = preference().with_file_name("access.txt");
    let saved = std::fs::read_to_string(&pref).unwrap_or_default();
    if saved == "standard" {
        return false;
    }
    if saved != "admin" {
        let instance = GetModuleHandleW(null_mut());
        let class = w!("PulseAccess");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(prompt),
            hInstance: instance,
            hIcon: LoadIconW(instance, 101usize as *const u16),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            lpszClassName: class,
            ..std::mem::zeroed()
        };
        RegisterClassW(&wc);
        let style = WS_CAPTION | WS_SYSMENU;
        let mut r = RECT {
            left: 0,
            top: 0,
            right: 520,
            bottom: 318,
        };
        AdjustWindowRect(&mut r, style, 0);
        let hwnd = CreateWindowExW(
            0,
            class,
            w!("Pulse"),
            style,
            (GetSystemMetrics(SM_CXSCREEN) - 520) / 2,
            (GetSystemMetrics(SM_CYSCREEN) - 350) / 2,
            r.right - r.left,
            r.bottom - r.top,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        );
        if hwnd.is_null() {
            return false;
        }
        frame(hwnd);
        ShowWindow(hwnd, SW_SHOW);
        let mut msg: MSG = std::mem::zeroed();
        let mut remember = false;
        loop {
            if GetMessageW(&mut msg, null_mut(), 0, 0) <= 0 {
                return true;
            }
            if msg.message == WM_APP && msg.hwnd == hwnd {
                match msg.wParam {
                    1 | 2 => {
                        DestroyWindow(hwnd);
                        if remember {
                            let _ = std::fs::create_dir_all(pref.parent().unwrap());
                            let _ = std::fs::write(
                                &pref,
                                if msg.wParam == 1 { "admin" } else { "standard" },
                            );
                        }
                        if msg.wParam == 2 {
                            return false;
                        }
                        break;
                    }
                    3 => {
                        remember = !remember;
                        SetWindowLongPtrW(hwnd, GWLP_USERDATA, remember as isize);
                    }
                    4 => {
                        let en = UI.with_borrow_mut(|v| {
                            v.en = !v.en;
                            v.en
                        });
                        let _ = std::fs::create_dir_all(pref.parent().unwrap());
                        let _ = std::fs::write(preference(), if en { "en" } else { "ar" });
                    }
                    _ => (),
                }
                InvalidateRect(hwnd, null_mut(), 0);
            } else {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
                if IsWindow(hwnd) == 0 {
                    return true;
                }
            }
        }
    }
    let Ok(path) = std::env::current_exe() else {
        return false;
    };
    let exe = wide(&path.to_string_lossy());
    let ok = ShellExecuteW(
        null_mut(),
        w!("runas"),
        exe.as_ptr(),
        w!("--standard"),
        null_mut(),
        SW_SHOW,
    ) as usize
        > 32;
    if !ok {
        let _ = std::fs::remove_file(pref);
    }
    ok
}
