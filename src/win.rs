use super::*;
use std::{cell::RefCell, io::Write, os::windows::process::CommandExt, path::PathBuf};
use std::{
    io::{BufRead, BufReader},
    process::{Command, Stdio},
    ptr::null_mut,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    System::{LibraryLoader::GetModuleHandleW, SystemInformation::*},
    UI::Shell::ShellExecuteW,
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};
mod draw;
mod tray;
mod updater;
use crate::update::State;
const WIDTH: i32 = 896;
const HEIGHT: i32 = 658;
#[derive(Default)]
struct View {
    update: State,
    display_ms: Option<f64>,
    en: bool,
    pinned: bool,
    pid: u32,
    denied: bool,
    bad_header: bool,
    pm_missing: bool,
    values: [Option<f64>; 15],
    names: [String; 3],
    history: VecDeque<[Option<f64>; 15]>,
    visible: bool,
    style: style::Style,
    editing: bool,
    record: bool,
    failed: [bool; 2],
    error: String,
    keys: bool,
}
impl View {
    fn tr<'a>(&self, ar: &'a str, en: &'a str) -> &'a str {
        if self.en {
            en
        } else {
            ar
        }
    }
}
fn preference() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default())
        .join("PulseMonitor")
        .join("language.txt")
}
thread_local! {static UI:RefCell<View>=RefCell::new(View::default());}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
unsafe extern "system" fn proc(hwnd: HWND, msg: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    match msg {
        // Explorer may send the callback directly, bypassing PeekMessage.
        // Defer UI work so the shell can return before a popup opens.
        tray::CALLBACK => {
            if let Some(action) = tray::action(a, b) {
                PostMessageW(hwnd, action, 0, 0);
            }
            0
        }
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            draw::render(hwnd);
            0
        }
        WM_CLOSE => {
            PostMessageW(hwnd, tray::HIDE, 0, 0);
            0
        }
        id if id != 0 && id == tray::taskbar_created() => {
            PostMessageW(hwnd, tray::RECREATE, 0, 0);
            0
        }
        WM_LBUTTONUP => {
            let x = b as i32 & 65535;
            let y = (b as i32 >> 16) & 65535;
            if (607..650).contains(&y) && (475..872).contains(&x) {
                PostMessageW(hwnd, WM_APP + 1, if x < 655 { 40 } else { 41 }, 0);
            }
            if (424..544).contains(&x) && (15..56).contains(&y) {
                PostMessageW(hwnd, WM_APP + 1, 6, 0);
            }
            if (210..400).contains(&x) && (15..56).contains(&y) {
                PostMessageW(hwnd, WM_APP + 1, 8, 0);
            }
            if UI.with_borrow(|v| v.editing) {
                if (122..458).contains(&y) && (44..430).contains(&x) {
                    let i = ((y - 122) / 48) as usize;
                    if x >= 282 {
                        PostMessageW(hwnd, WM_APP + 1, 20 + i, 0);
                    } else if i < 6 {
                        PostMessageW(hwnd, WM_APP + 1, 10 + i, 0);
                    }
                }
                if (480..845).contains(&x) {
                    if (146..188).contains(&y) {
                        PostMessageW(hwnd, WM_APP + 1, 30, (x - 480) as isize);
                    }
                    if (236..278).contains(&y) {
                        PostMessageW(hwnd, WM_APP + 1, 31, (x - 480) as isize);
                    }
                    if (304..346).contains(&y) {
                        PostMessageW(hwnd, WM_APP + 1, 32, 0);
                    }
                    if (361..402).contains(&y) {
                        PostMessageW(hwnd, WM_APP + 1, 2, 0);
                    }
                    if (420..464).contains(&y) {
                        PostMessageW(hwnd, WM_APP + 1, 8, 0);
                    }
                }
            } else if (40..563).contains(&x) && (204..251).contains(&y) {
                PostMessageW(hwnd, WM_APP + 1, 7, 0);
            }
            if (528..570).contains(&y) && (24..872).contains(&x) {
                PostMessageW(hwnd, WM_APP + 1, ((x - 24) / 171 + 1) as usize, 0);
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, a, b),
    }
}
fn launch(
    mut cmd: Command,
    index: usize,
    tx: mpsc::SyncSender<(usize, String)>,
) -> Option<std::process::Child> {
    let Ok(mut child) = cmd
        .creation_flags(0x08000000)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(if index == 0 {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .spawn()
    else {
        let _ = tx.send((index + 2, String::new()));
        return None;
    };
    if let Some(err) = child.stderr.take() {
        let channel = tx.clone();
        thread::spawn(move || {
            let mut file = std::env::var_os("LOCALAPPDATA").and_then(|dir| {
                std::fs::File::create(PathBuf::from(dir).join("Pulse-PresentMon.log")).ok()
            });
            for bytes in BufReader::new(err).split(b'\n').map_while(Result::ok) {
                let text = String::from_utf8_lossy(&bytes).replace('\0', "");
                if let Some(f) = &mut file {
                    let _ = writeln!(f, "{}", text.trim());
                }
                let line = text.to_ascii_lowercase();
                if line.contains("access denied") || line.contains("administrative privileges") {
                    let _ = channel.send((4, String::new()));
                }
            }
        });
    }
    let out = child.stdout.take().unwrap();
    thread::spawn(move || {
        let mut reader = BufReader::new(out);
        let mut bytes = Vec::new();
        while let Ok(1..) = reader.read_until(b'\n', &mut bytes) {
            let line = String::from_utf8_lossy(&bytes).replace('\0', "");
            if tx.send((index, line.trim().to_owned())).is_err() {
                return;
            }
            bytes.clear();
        }
        let _ = tx.send((index + 2, String::new()));
    });
    Some(child)
}
unsafe fn position(h: HWND, v: &View) {
    let size = v.style.size as i32;
    let width = 14 * size + 18;
    let count = (0..6).filter(|i| v.style.shown(*i)).count() as i32;
    let height = (size + 10) * count + 12;
    SetLayeredWindowAttributes(h, 0, ((v.style.opacity * 255 + 50) / 100) as u8, LWA_ALPHA);
    let x = if v.style.corner % 2 == 0 {
        18
    } else {
        GetSystemMetrics(SM_CXSCREEN) - width - 18
    };
    let y = if v.style.corner < 2 {
        18
    } else {
        GetSystemMetrics(SM_CYSCREEN) - height - 48
    };
    SetWindowPos(
        h,
        HWND_TOPMOST,
        x,
        y,
        width,
        height,
        SWP_NOACTIVATE
            | if v.visible {
                SWP_SHOWWINDOW
            } else {
                SWP_HIDEWINDOW
            },
    );
}
pub fn run() {
    unsafe { start() }
}
unsafe fn cpu_ticks() -> Option<(u64, u64)> {
    let mut t: [FILETIME; 3] = std::mem::zeroed();
    let p = t.as_mut_ptr();
    if windows_sys::Win32::System::Threading::GetSystemTimes(p, p.add(1), p.add(2)) == 0 {
        return None;
    }
    let [idle, kernel, user] =
        t.map(|f| ((f.dwHighDateTime as u64) << 32) | f.dwLowDateTime as u64);
    Some((idle, kernel + user))
}
unsafe fn start() {
    let class = w!("PulseMonitorWindow");
    let title = wide(&format!("Pulse  {}", update::VERSION));
    let existing = FindWindowW(class, title.as_ptr());
    if !existing.is_null() {
        ShowWindowAsync(existing, SW_RESTORE);
        SetForegroundWindow(existing);
        PostMessageW(existing, tray::OPEN, 0, 0);
        return;
    }
    let base = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .join("runtime");
    let pm = base.join("PresentMon.exe");
    let mut monitor = Command::new(&pm);
    monitor.args([
        "--output_stdout",
        "--no_console_stats",
        "--v1_metrics",
        "--no_track_gpu",
        "--no_track_display",
        "--session_name",
        "PulseMonitorRust",
        "--stop_existing_session",
    ]);
    let system = PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32");
    let mut sensor = Command::new(system.join(r"WindowsPowerShell\v1.0\powershell.exe"));
    sensor.env("PULSE_LIB", &base).args([
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        include_str!("sensors.ps1"),
    ]);
    let (tx, rx) = mpsc::sync_channel(16384);
    let mut kids = [launch(monitor, 0, tx.clone()), launch(sensor, 1, tx)];
    let instance = GetModuleHandleW(null_mut());
    let wc = WNDCLASSW {
        lpfnWndProc: Some(proc),
        hInstance: instance,
        hIcon: LoadIconW(instance, 101usize as *const u16),
        hCursor: LoadCursorW(null_mut(), IDC_ARROW),
        lpszClassName: class,
        ..std::mem::zeroed()
    };
    RegisterClassW(&wc);
    let style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
    let mut r = RECT {
        left: 0,
        top: 0,
        right: WIDTH,
        bottom: HEIGHT,
    };
    AdjustWindowRect(&mut r, style, 0);
    let main = CreateWindowExW(
        0,
        class,
        title.as_ptr(),
        style,
        ((GetSystemMetrics(SM_CXSCREEN) - WIDTH) / 2).max(0),
        ((GetSystemMetrics(SM_CYSCREEN) - HEIGHT) / 2 - 30).max(0),
        r.right - r.left,
        r.bottom - r.top,
        null_mut(),
        null_mut(),
        instance,
        null_mut(),
    );
    let small_icon = LoadImageW(
        instance,
        101usize as *const u16,
        IMAGE_ICON,
        GetSystemMetrics(SM_CXSMICON),
        GetSystemMetrics(SM_CYSMICON),
        LR_SHARED,
    );
    if !small_icon.is_null() {
        SendMessageW(main, WM_SETICON, ICON_SMALL as usize, small_icon as isize);
    }
    let overlay = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT | WS_EX_TOPMOST,
        class,
        w!("Pulse HUD"),
        WS_POPUP,
        0,
        0,
        257,
        156,
        null_mut(),
        null_mut(),
        instance,
        null_mut(),
    );
    SetLayeredWindowAttributes(overlay, 0, 226, LWA_ALPHA);
    let icon = tray::Tray::new(
        main,
        if small_icon.is_null() {
            wc.hIcon
        } else {
            small_icon
        },
    );
    ShowWindow(main, SW_SHOW);
    UI.with_borrow_mut(|v| {
        v.en = std::fs::read_to_string(preference()).is_ok_and(|s| s == "en");
        v.style = std::fs::read_to_string(preference().with_file_name("overlay.txt"))
            .ok()
            .and_then(|s| style::Style::parse(&s))
            .unwrap_or_default();
        v.pm_missing = !pm.is_file();
        v.keys = true;
        for (i, key) in [VK_F9, VK_F10, VK_F8, VK_F7, VK_F11].iter().enumerate() {
            v.keys &= RegisterHotKey(
                main,
                i as i32 + 1,
                MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
                *key as u32,
            ) != 0;
        }
        v.visible = true;
        position(overlay, v);
    });
    let (updates, events) = mpsc::channel();
    let seen_path = preference().with_file_name("notified.txt");
    let mut seen = std::fs::read_to_string(&seen_path).unwrap_or_default();
    let mut manual = false;
    let mut check_time = Instant::now();
    updater::start(&updates, None, false);
    let mut low_time = Instant::now();
    let mut prev = cpu_ticks();
    let mut pid = 0;
    let mut live = live::Live::default();
    let mut refresh = Instant::now();
    let mut restart = false;
    let begin = Instant::now();
    let (mut sensed, mut tick) = (begin, begin);
    let mut log: Option<std::fs::File> = None;
    let mut msg: MSG = std::mem::zeroed();
    'ui: loop {
        if check_time.elapsed() >= Duration::from_secs(30 * 60)
            && UI
                .with_borrow(|v| matches!(v.update, State::Current | State::Quiet | State::Offline))
        {
            check_time = Instant::now();
            manual = false;
            UI.with_borrow_mut(|v| v.update = State::Checking);
            updater::start(&updates, None, false);
        }
        while let Ok(event) = events.try_recv() {
            let state = match event {
                updater::Event::Ready(signal) => {
                    if std::fs::File::create_new(signal).is_ok() {
                        break 'ui;
                    }
                    State::Failed
                }
                updater::Event::Status(State::Available(tag)) => {
                    if update::notify(&tag, &seen, manual) {
                        if !manual {
                            let flash = FLASHWINFO {
                                cbSize: std::mem::size_of::<FLASHWINFO>() as u32,
                                hwnd: main,
                                dwFlags: FLASHW_TRAY,
                                uCount: 2,
                                dwTimeout: 0,
                            };
                            FlashWindowEx(&flash);
                        }
                        State::Available(tag)
                    } else {
                        State::Quiet
                    }
                }
                updater::Event::Status(State::Current | State::Offline) if !manual => State::Quiet,
                updater::Event::Status(state) => state,
            };
            UI.with_borrow_mut(|v| v.update = state);
            if IsWindowVisible(main) != 0 {
                InvalidateRect(main, null_mut(), 0);
            }
        }
        if GetForegroundWindow() == main {
            UI.with_borrow(|v| {
                if let State::Available(tag) = &v.update {
                    if *tag != seen {
                        seen = tag.clone();
                        let _ = std::fs::create_dir_all(seen_path.parent().unwrap());
                        let _ = std::fs::write(&seen_path, &seen);
                    }
                }
            });
        }

        while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
            if msg.message == WM_QUIT {
                break 'ui;
            }
            if msg.hwnd == main {
                match msg.message {
                    tray::HIDE => {
                        ShowWindow(main, if icon.ensure() { SW_HIDE } else { SW_MINIMIZE });
                        continue;
                    }
                    tray::RECREATE => {
                        if !icon.ensure() && IsWindowVisible(main) == 0 {
                            ShowWindow(main, SW_SHOWMINNOACTIVE);
                        }
                        continue;
                    }
                    tray::OPEN => {
                        tray::open(main);
                        continue;
                    }
                    tray::MENU => {
                        tray::menu(main);
                        continue;
                    }
                    _ => (),
                }
            }
            if msg.message == WM_HOTKEY || msg.message == WM_APP + 1 {
                if msg.message == WM_HOTKEY && msg.wParam == 5 {
                    tray::open(main);
                    continue;
                }
                if msg.message == WM_HOTKEY && msg.wParam == 2 {
                    break 'ui;
                }
                let action = if msg.message == WM_HOTKEY && msg.wParam == 4 {
                    7
                } else if msg.message == WM_HOTKEY && msg.wParam == 3 {
                    2
                } else {
                    msg.wParam
                };
                let en = UI.with_borrow(|v| v.en);
                if action == 40 || action == 41 {
                    let state = UI.with_borrow(|v| v.update.clone());
                    match state {
                        State::Available(tag) => {
                            seen = tag.clone();
                            let _ = std::fs::create_dir_all(seen_path.parent().unwrap());
                            let _ = std::fs::write(&seen_path, &seen);
                            if action == 40 {
                                UI.with_borrow_mut(|v| v.update = State::Quiet);
                            } else {
                                UI.with_borrow_mut(|v| v.update = State::Downloading);
                                updater::start(&updates, Some(tag), en);
                            }
                        }
                        State::Checking | State::Downloading => (),
                        _ if action == 41 => {
                            manual = true;
                            check_time = Instant::now();
                            UI.with_borrow_mut(|v| v.update = State::Checking);
                            updater::start(&updates, None, en);
                        }
                        _ => (),
                    }
                    if IsWindowVisible(main) != 0 {
                        InvalidateRect(main, null_mut(), 0);
                    }
                    continue;
                } else if action >= 8 {
                    let mut chosen = None;
                    if (20..27).contains(&action) {
                        use windows_sys::Win32::UI::Controls::Dialogs::*;
                        let mut custom = [0xffffffu32; 16];
                        let mut dlg: CHOOSECOLORW = std::mem::zeroed();
                        dlg.lStructSize = std::mem::size_of_val(&dlg) as _;
                        dlg.hwndOwner = main;
                        dlg.lpCustColors = custom.as_mut_ptr();
                        dlg.rgbResult =
                            UI.with_borrow(|v| v.style.colors[action - 20].swap_bytes() >> 8);
                        dlg.Flags = CC_FULLOPEN | CC_RGBINIT;
                        if ChooseColorW(&mut dlg) != 0 {
                            chosen = Some(dlg.rgbResult.swap_bytes() >> 8);
                        }
                    }
                    UI.with_borrow_mut(|v| {
                        let px = msg.lParam.clamp(0, 364) as u32;
                        match action {
                            8 => v.editing = !v.editing,
                            10..=15 => v.style.toggle(action - 10),
                            20..=26 => {
                                if let Some(c) = chosen {
                                    v.style.colors[action - 20] = c
                                }
                            }
                            30 => v.style.opacity = 15 + (px * 85 + 182) / 364,
                            31 => v.style.size = 14 + (px * 12 + 182) / 364,
                            32 => v.style = style::Style::default(),
                            _ => (),
                        }
                        position(overlay, v);
                    });
                } else if action == 7 {
                    if UI.with_borrow(|v| v.failed[0] || v.denied) {
                        if !pm.is_file() {
                            MessageBoxW(
                                main,
                                w!("runtime/PresentMon.exe"),
                                w!("Pulse"),
                                MB_OK | MB_ICONERROR,
                            );
                        } else if MessageBoxW(
                            main,
                            if en {
                                w!("Stop recording and restart Pulse as administrator for ETW?")
                            } else {
                                w!("إيقاف التسجيل وإعادة تشغيل البرنامج كمسؤول لقياس الإطارات؟")
                            },
                            w!("Pulse"),
                            MB_YESNO | MB_ICONQUESTION,
                        ) == IDYES
                        {
                            restart = true;
                            break 'ui;
                        }
                    } else {
                        live.cycle();
                    }
                } else if action == 6 {
                    UI.with_borrow_mut(|v| v.en = !v.en);
                    let path = preference();
                    let _ = std::fs::create_dir_all(path.parent().unwrap());
                    let _ = std::fs::write(path, if en { "ar" } else { "en" });
                } else if action == 5 {
                    let path = wide(&base.join("PawnIO_setup.exe").to_string_lossy());
                    if MessageBoxW(
                        main,
                        if en {
                            w!("Install the optional PawnIO sensor driver? Restart Pulse afterwards.")
                        } else {
                            w!("تثبيت تعريف PawnIO لقراءة حساسات المعالج؟ أعد فتح Pulse بعد انتهاء التثبيت.")
                        },
                        w!("PawnIO 2.2.0"),
                        MB_YESNO | MB_ICONQUESTION,
                    ) == IDYES
                    {
                        if ShellExecuteW(
                            main,
                            w!("runas"),
                            path.as_ptr(),
                            null_mut(),
                            null_mut(),
                            SW_SHOW,
                        ) as usize
                            <= 32
                        {
                            MessageBoxW(
                                main,
                                if en {
                                    w!("Installer failed to start")
                                } else {
                                    w!("تعذر بدء المثبت")
                                },
                                w!("Pulse"),
                                MB_OK,
                            );
                        }
                    }
                } else {
                    UI.with_borrow_mut(|v|{
 match action{
 1=>v.visible=!v.visible,
 2=>v.style.corner=(v.style.corner+1)%4,
 3=>v.style.compact=!v.style.compact,
 4=>{
 if log.take().is_none(){
 let name=format!("Pulse-{}.csv",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis());
 let path=PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default()).join(name);
 let header="seconds,pid,gpu_c,gpu_pct,cpu_c,cpu_pct,gpu_w,cpu_w,vram_mb,vram_total_mb,gpu_mhz,cpu_mhz,ram_gb,ram_total_gb,fps,frame_ms,low_1pct";
 match std::fs::File::create(path).and_then(|mut file|{
 writeln!(file,"{header}")?;
 Ok(file)
 }){
 Ok(file)=>{log=Some(file);v.error.clear()},Err(_)=>v.error="تعذر إنشاء ملف التسجيل".into()
 }
 }
 v.record=log.is_some()
 }
 _=>()
 }
 position(overlay,v);
 });
                }
                if action >= 8 || action == 2 || action == 3 {
                    let path = preference().with_file_name("overlay.txt");
                    let _ = std::fs::create_dir_all(path.parent().unwrap());
                    let _ = std::fs::write(path, UI.with_borrow(|v| v.style.encode()));
                }
                if IsWindowVisible(main) != 0 {
                    InvalidateRect(main, null_mut(), 0);
                }
                InvalidateRect(overlay, null_mut(), 0);
            } else {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        let dashboard_visible = IsWindowVisible(main) != 0 && IsIconic(main) == 0;
        let fg = GetForegroundWindow();
        let mut next = 0;
        GetWindowThreadProcessId(fg, &mut next);
        UI.with_borrow_mut(|v| {
            if fg != main && next != 0 && next != std::process::id() {
                pid = next;
            }
            for (source, line) in rx.try_iter().take(12000) {
                match source {
                    0 => live.feed(&line, Instant::now()),
                    4 => v.denied = true,
                    1 => {
                        let parts: Vec<_> = line.split('|').collect();
                        if parts.len() == 13 && parts[0] == "PULSE" {
                            for i in 0..10 {
                                v.values[i] =
                                    parts[i + 1].parse::<f64>().ok().filter(|n| n.is_finite())
                            }
                            v.names[0] = parts[11].into();
                            v.names[1] = parts[12].into();
                            sensed = Instant::now();
                            v.failed[1] = false;
                        }
                    }
                    _ => v.failed[source - 2] = true,
                }
            }
            if sensed.elapsed().as_secs() >= 5 {
                v.values[..3].fill(None);
                v.values[4..10].fill(None);
                v.failed[1] = true
            }
            if refresh.elapsed() >= Duration::from_millis(32)
                || (v.values[12].is_none() && live.reading(pid).is_some())
            {
                let elapsed = refresh.elapsed();
                refresh = Instant::now();
                live.expire(refresh);
                let old_pid = v.pid;
                let old_low = v.values[14];
                v.pinned = live.pinned.is_some();
                v.pid = live.pinned.unwrap_or(pid);
                v.bad_header = live.bad_header;
                let before = v.display_ms;
                if let Some(r) = live.reading(pid) {
                    v.pid = r.pid;
                    if v.names[2] != r.name {
                        v.names[2] = r.name.to_string();
                    }
                    v.values[13] = Some(r.ms);
                    v.values[12] = Some(1000. / r.ms);
                    if old_pid != r.pid
                        || r.times.len() < 100
                        || v.values[14].is_none()
                        || low_time.elapsed() >= Duration::from_millis(500)
                    {
                        v.values[14] = low(r.times);
                        low_time = refresh;
                    }
                } else {
                    v.values[12..].fill(None);
                    v.names[2].clear();
                }
                v.display_ms = live::displayed_interval(
                    if old_pid == v.pid { before } else { None },
                    v.values[13],
                    elapsed,
                );
                let digits = |ms: f64| ((1000.0 / ms).round() as u32, (10.0 * ms).round() as u32);
                if old_pid != v.pid
                    || before.map(digits) != v.display_ms.map(digits)
                    || old_low != v.values[14]
                {
                    let area = RECT {
                        left: 24,
                        right: 582,
                        top: 75,
                        bottom: 265,
                    };
                    if !v.editing && dashboard_visible {
                        InvalidateRect(main, &area, 0);
                    }
                    if v.visible && (v.style.shown(0) || old_low != v.values[14]) {
                        InvalidateRect(overlay, null_mut(), 0);
                    }
                }
            }
            if tick.elapsed() >= Duration::from_secs(1) {
                tick = Instant::now();
                let ticks = cpu_ticks();
                if let (Some((idle, total)), Some((old_idle, old_total))) = (ticks, prev) {
                    if total > old_total && idle >= old_idle {
                        v.values[3] = Some(
                            (100.0 - 100.0 * (idle - old_idle) as f64 / (total - old_total) as f64)
                                .clamp(0., 100.),
                        );
                    }
                }
                prev = ticks;
                let mut ram: MEMORYSTATUSEX = std::mem::zeroed();
                ram.dwLength = std::mem::size_of_val(&ram) as _;
                if GlobalMemoryStatusEx(&mut ram) != 0 {
                    v.values[10] = Some((ram.ullTotalPhys - ram.ullAvailPhys) as f64 / 1073741824.);
                    v.values[11] = Some(ram.ullTotalPhys as f64 / 1073741824.);
                }
                v.history.push_back(v.values);
                if v.history.len() > 60 {
                    v.history.pop_front();
                }
                if let Some(file) = log.as_mut() {
                    let fields = v
                        .values
                        .map(|a| a.map(|n| format!("{n:.2}")).unwrap_or_default())
                        .join(",");
                    let pid = v.pid;
                    if writeln!(file, "{:.2},{pid},{fields}", begin.elapsed().as_secs_f64())
                        .is_err()
                    {
                        v.error = "فشل حفظ التسجيل".into();
                        log = None;
                        v.record = false
                    }
                }
                if dashboard_visible {
                    InvalidateRect(main, null_mut(), 0);
                }
                if v.visible {
                    InvalidateRect(overlay, null_mut(), 0);
                }
            }
        });
        let idle = !dashboard_visible && UI.with_borrow(|v| !v.visible);
        MsgWaitForMultipleObjectsEx(
            0,
            null_mut(),
            if idle { 200 } else { 16 },
            QS_ALLINPUT,
            MWMO_INPUTAVAILABLE,
        );
    }
    drop(icon);
    drop(rx);
    if let Some(sensor) = kids[1].as_mut() {
        let _ = sensor.kill();
        let _ = sensor.wait();
    }
    if let Some(mon) = kids[0].as_mut() {
        let _ = Command::new(pm)
            .creation_flags(0x08000000)
            .args([
                "--session_name",
                "PulseMonitorRust",
                "--terminate_existing_session",
            ])
            .status();
        let _ = mon.kill();
        let _ = mon.wait();
    }

    if restart {
        let exe = wide(&std::env::current_exe().unwrap().to_string_lossy());
        for id in 1..=5 {
            UnregisterHotKey(main, id);
        }
        DestroyWindow(overlay);
        DestroyWindow(main);
        if ShellExecuteW(
            null_mut(),
            w!("runas"),
            exe.as_ptr(),
            null_mut(),
            null_mut(),
            SW_SHOW,
        ) as usize
            <= 32
        {
            ShellExecuteW(
                null_mut(),
                w!("open"),
                exe.as_ptr(),
                null_mut(),
                null_mut(),
                SW_SHOW,
            );
        }
    }
}
