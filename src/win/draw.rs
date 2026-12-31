use super::*;
include!("labels.rs");
const BG: u32 = 0x0b1019;
const CARD: u32 = 0x151f2e;
const MUTED: u32 = 0xa0b2c9;
const INK: u32 = 0xf1f6ff;
const MINT: u32 = 0x4ce6b3;
const BLUE: u32 = 0x64c8ff;
const GOLD: u32 = 0xffbc76;
const LILAC: u32 = 0xc2a1ff;
fn rgb(c: u32) -> u32 {
    c.swap_bytes() >> 8
}
struct Canvas(HDC);
impl Canvas {
    unsafe fn block(&self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        let b = CreateSolidBrush(rgb(color));
        let old = SelectObject(self.0, b);
        let pen = SelectObject(self.0, GetStockObject(NULL_PEN));
        RoundRect(self.0, x, y, x + w, y + h, 16, 16);
        SelectObject(self.0, pen);
        SelectObject(self.0, old);
        DeleteObject(b);
    }
    unsafe fn text(&self, x: i32, y: i32, width: i32, size: i32, color: u32, s: &str) {
        let dc = self.0;
        // Draw shaped Arabic glyphs consistently across Windows font configurations.
        if let Some((w, h, mask)) = glyph(s) {
            let bg = rgb(GetPixel(dc, x + width / 2, y + size / 2));
            let blend = |a: u32, shift: u32| {
                (((color >> shift & 255) * a + (bg >> shift & 255) * (255 - a)) / 255) << shift
            };
            let pixels: Vec<u32> = mask
                .iter()
                .map(|&m| {
                    let a = m as u32;
                    blend(a, 16) | blend(a, 8) | blend(a, 0)
                })
                .collect();
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = w;
            info.bmiHeader.biHeight = -h;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            let left = if y == 535 {
                x + (width - w) / 2 + 5
            } else {
                x + width - w
            };
            StretchDIBits(
                dc,
                left,
                y + (size + 8 - h) / 2,
                w,
                h,
                0,
                0,
                w,
                h,
                pixels.as_ptr().cast(),
                &info,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
            return;
        }
        let font = CreateFontW(
            -size,
            0,
            0,
            0,
            if size >= 20 { 700 } else { 500 },
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            w!("Segoe UI"),
        );
        let old = SelectObject(dc, font);
        SetTextColor(dc, rgb(color));
        let mut r = RECT {
            left: x,
            top: y,
            right: x + width,
            bottom: y + size + 14,
        };
        let arabic = s.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c));
        let data = wide(s);
        DrawTextW(
            dc,
            data.as_ptr(),
            -1,
            &mut r,
            DT_SINGLELINE
                | if y == 535 { DT_CENTER } else { 0 }
                | DT_NOPREFIX
                | DT_END_ELLIPSIS
                | if arabic { DT_RTLREADING | DT_RIGHT } else { 0 },
        );
        SelectObject(dc, old);
        DeleteObject(font);
    }
    unsafe fn line(&self, color: u32, width: i32, points: &[POINT]) {
        let pen = CreatePen(PS_SOLID, width, rgb(color));
        let old = SelectObject(self.0, pen);
        Polyline(self.0, points.as_ptr(), points.len() as i32);
        SelectObject(self.0, old);
        DeleteObject(pen);
    }
    unsafe fn graph(&self, v: &View, key: usize, x: i32, y: i32, w: i32, h: i32, color: u32) {
        let top = v
            .history
            .iter()
            .filter_map(|s| s[key])
            .fold(if key == 12 { 60.0_f64 } else { 100.0_f64 }, f64::max);
        for i in 0..=2 {
            let y = y + h * i / 2;
            self.line(0x26354a, 1, &[POINT { x, y }, POINT { x: x + w, y }]);
        }
        let mut p = Vec::new();
        for (i, s) in v.history.iter().enumerate() {
            if let Some(n) = s[key] {
                p.push(POINT {
                    x: x + w - ((v.history.len() - 1 - i) as i32 * w / 59),
                    y: y + h - (n.max(0.) * h as f64 / top) as i32,
                });
            } else {
                if p.len() > 1 {
                    self.line(color, 2, &p)
                }
                p.clear()
            }
        }
        if p.len() > 1 {
            self.line(color, 2, &p)
        }
        if let Some(end) = p.last() {
            self.block(end.x - 3, end.y - 3, 7, 7, color)
        }
    }
    unsafe fn paint(&self, v: &View, hud: bool, frames_only: bool) {
        let value = |i: usize| match i {
            12 => v.display_ms.map(|ms| 1000. / ms),
            13 => v.display_ms,
            _ => v.values[i],
        };
        let n = |i: usize| {
            value(i).map_or(if i >= 12 { "N/A" } else { "—" }.into(), |z| {
                format!("{z:.0}")
            })
        };
        let d = |i: usize| {
            value(i).map_or(if i >= 12 { "N/A" } else { "—" }.into(), |z| {
                format!("{z:.1}")
            })
        };
        let gpu = format!("{} °C     {} %", n(0), n(1));
        let cpu = format!("{} °C     {} %", n(2), n(3));
        if hud {
            let size = v.style.size as i32;
            let bg = CreateSolidBrush(rgb(v.style.colors[6]));
            let r = RECT {
                top: 0,
                left: 0,
                right: GetSystemMetrics(SM_CXSCREEN),
                bottom: 300,
            };
            FillRect(self.0, &r, bg);
            DeleteObject(bg);
            let mut y = 6;
            let mut x = 0;
            let horizontal = v.style.layout == 2 && !v.style.compact;
            let sum: i32 = (0..6)
                .filter(|&i| v.style.shown(i))
                .map(|i| [12, 10, 11, 11, 10, 10][i] * size)
                .sum();
            let scale = ((GetSystemMetrics(SM_CXSCREEN) - 56) as f64 / sum as f64).min(1.0);
            let gb = |i: usize| v.values[i].map_or("—".into(), |z| format!("{:.1}", z / 1024.));
            for (i, (key, val)) in [
                ("FPS", format!("{}    {} ms", n(12), d(13))),
                ("1% LOW", format!("{} FPS", n(14))),
                ("GPU", gpu),
                ("CPU", cpu),
                ("RAM", format!("{} / {} GB", d(10), d(11))),
                ("VRAM", format!("{} / {} GB", gb(6), gb(7))),
            ]
            .iter()
            .enumerate()
            {
                if !v.style.shown(i) {
                    continue;
                }
                let color = v.style.colors[i];
                if horizontal {
                    let width = ([12, 10, 11, 11, 10, 10][i] as f64 * size as f64 * scale) as i32;
                    let label = match i {
                        0 => format!("{} FPS   {} ms", n(12), d(13)),
                        1 => format!("1%   {}", n(14)),
                        2 | 3 => format!("{}  {}°C  {}%", key, n((i - 2) * 2), n((i - 2) * 2 + 1)),
                        4 => format!("RAM   {} GB", d(10)),
                        _ => format!("VRAM   {} GB", gb(6)),
                    };
                    if x > 0 {
                        self.block(x, 9, 1, size + 4, 0x475467);
                    }
                    self.text(
                        x + 8,
                        y + 2,
                        width - 12,
                        (size as f64 * scale) as i32,
                        color,
                        &label,
                    );
                    x += width;
                    continue;
                }
                self.text(10, y, 5 * size, size, color, key);
                if i == 0 {
                    self.text(10 + 5 * size, y, 4 * size, size, color, &n(12));
                    self.text(
                        10 + 9 * size,
                        y,
                        5 * size,
                        size,
                        color,
                        &format!("{} ms", d(13)),
                    );
                } else {
                    self.text(10 + 5 * size, y, 9 * size, size, color, val);
                }
                y += size + 10;
                if i == 0 && v.style.layout == 3 && !v.style.compact {
                    self.graph(v, 12, 12, y + 3, 14 * size - 6, 25, v.style.colors[0]);
                    y += 36;
                }
            }
            if !horizontal && v.style.layout == 3 && !v.style.compact && !v.style.shown(0) {
                self.graph(v, 12, 12, y + 3, 14 * size - 6, 25, v.style.colors[0]);
            }
            return;
        }
        if !frames_only {
            self.line(
                MINT,
                3,
                &[
                    POINT { x: 25, y: 36 },
                    POINT { x: 36, y: 36 },
                    POINT { x: 42, y: 21 },
                    POINT { x: 51, y: 48 },
                    POINT { x: 58, y: 32 },
                    POINT { x: 71, y: 32 },
                ],
            );
            self.text(84, 15, 125, 27, INK, "PULSE");
            self.block(210, 15, 190, 40, 0x223147);
            self.text(
                230,
                22,
                149,
                17,
                MINT,
                if v.editing {
                    v.tr("لوحة الأداء", "Dashboard")
                } else {
                    v.tr("تخصيص العرض", "Overlay settings")
                },
            );
            self.block(424, 15, 120, 40, 0x223147);
            self.text(450, 22, 71, 17, INK, v.tr("English", "العربية"));
            let status = if v.admin { MINT } else { GOLD };
            self.block(572, 15, 300, 40, if v.admin { 0x123531 } else { 0x30291f });
            self.block(588, 29, 11, 11, status);
            self.text(
                614,
                22,
                236,
                17,
                status,
                if v.admin {
                    v.tr("صلاحيات المسؤول مفعّلة", "Administrator")
                } else {
                    v.tr("تشغيل كمسؤول", "Run as administrator")
                },
            );
            self.line(
                0x26374c,
                1,
                &[POINT { x: 24, y: 65 }, POINT { x: 872, y: 65 }],
            );
            self.block(24, 609, 848, 40, CARD);
            self.text(39, 617, 103, 16, MUTED, &format!("v{}", update::VERSION));
            let (status, button, tint) = match &v.update {
                State::Available(tag) => {
                    self.text(132, 617, 83, 16, MINT, tag);
                    self.block(475, 610, 171, 39, 0x26374c);
                    self.text(494, 617, 130, 16, INK, v.tr("لا، شكرًا", "No thanks"));
                    (
                        v.tr("تحديث جديد متاح", "Update available"),
                        v.tr("تحديث وإعادة تشغيل", "Update and restart"),
                        MINT,
                    )
                }
                State::Downloading => (
                    v.tr("جارٍ التنزيل والتحقق", "Downloading and verifying"),
                    "",
                    BLUE,
                ),
                State::Checking | State::Quiet => {
                    ("GitHub", v.tr("فحص التحديثات", "Check for updates"), BLUE)
                }
                State::Current => (
                    v.tr("لديك آخر إصدار", "Up to date"),
                    v.tr("فحص التحديثات", "Check for updates"),
                    MINT,
                ),
                State::Offline => (
                    v.tr("تعذّر الاتصال", "Check failed"),
                    v.tr("إعادة المحاولة", "Retry"),
                    GOLD,
                ),
                State::Failed => (
                    v.tr("فشل التحديث", "Update failed"),
                    v.tr("إعادة المحاولة", "Retry"),
                    GOLD,
                ),
            };
            self.text(
                if matches!(v.update, State::Available(_)) {
                    220
                } else {
                    147
                },
                617,
                244,
                16,
                tint,
                status,
            );
            if !button.is_empty() {
                self.block(655, 610, 217, 39, tint);
                self.text(676, 617, 171, 16, BG, button);
            }
        }
        if v.editing {
            self.block(24, 75, 428, 398, CARD);
            self.block(468, 75, 404, 398, CARD);
            self.text(49, 87, 181, 17, MUTED, v.tr("القراءات", "Metrics"));
            self.text(289, 87, 133, 17, MUTED, v.tr("اختيار اللون", "Pick color"));
            for (i, key) in [
                "FPS  /  ms",
                "1% LOW",
                "GPU",
                "CPU",
                "RAM",
                "VRAM",
                v.tr("الخلفية", "Background"),
            ]
            .iter()
            .enumerate()
            {
                let y = 122 + 48 * i as i32;
                if i < 6 {
                    let on = v.style.shown(i);
                    self.block(44, y, 224, 41, 0x202d40);
                    self.block(58, y + 12, 16, 16, if on { MINT } else { 0x475467 });
                    self.text(88, y + 8, 157, 17, if on { INK } else { MUTED }, key);
                } else {
                    self.text(58, y + 8, 180, 17, INK, key);
                }
                let color = v.style.colors[i];
                self.block(282, y, 147, 41, 0x26374c);
                self.block(292, y + 7, 34, 27, color);
                self.text(336, y + 9, 92, 15, INK, &format!("#{color:06X}"));
            }
            for (i, (title, value, part)) in [
                (
                    v.tr("عتامة العرض", "Opacity"),
                    format!("{} %", v.style.alpha()),
                    (v.style.alpha() - 5) * 364 / 95,
                ),
                (
                    v.tr("حجم الخط", "Font size"),
                    format!("{} px", v.style.size),
                    (v.style.size - 14) * 364 / 12,
                ),
            ]
            .iter()
            .enumerate()
            {
                let y = 105 + i as i32 * 90;
                self.text(493, y, 92, 20, MINT, value);
                self.text(609, y, 231, 17, INK, title);
                self.block(480, y + 55, 365, 10, 0x374961);
                self.block(480, y + 55, *part as i32 + 2, 10, MINT);
                self.block(470 + *part as i32, y + 50, 21, 21, INK);
            }
            for (i, (y, title)) in [
                (304, v.tr("استعادة الإعدادات", "Restore defaults")),
                (
                    361,
                    if v.style.oled {
                        v.tr("وضع أوليد مفعّل", "OLED mode   ·   On")
                    } else {
                        v.tr("وضع أوليد متوقف", "OLED mode   ·   Off")
                    },
                ),
                (420, v.tr("تم", "Done")),
            ]
            .iter()
            .enumerate()
            {
                self.block(
                    480,
                    *y,
                    365,
                    41,
                    if i == 2 {
                        MINT
                    } else if i == 1 && v.style.oled {
                        0x185044
                    } else {
                        0x26374c
                    },
                );
                self.text(501, *y + 7, 321, 17, if i == 2 { BG } else { INK }, title);
            }
            // Blend a sample over two contrasting scenes even when the HUD is hidden.
            let row = (0..6).find(|i| v.style.shown(*i)).unwrap_or(0);
            let sample = [
                "220 FPS",
                "1%   184",
                "GPU 68°C",
                "CPU 59°C",
                "RAM 12 GB",
                "VRAM 6 GB",
            ][row];
            for (x, scene) in [(24, 0x132538u32), (240, 0xd5e4ecu32)] {
                let alpha = v.style.alpha();
                let blend = |color: u32| {
                    [0, 8, 16].into_iter().fold(0u32, |sum, shift| {
                        let a = (color >> shift) & 255u32;
                        let b = (scene >> shift) & 255u32;
                        sum | (((a * alpha + b * (100 - alpha) + 50) / 100) << shift)
                    })
                };
                self.block(x, 480, 207, 42, scene);
                self.block(x + 10, 483, 187, 36, blend(v.style.colors[6]));
                let size = v.style.size as i32;
                self.text(
                    x + 22,
                    483 + (32 - size) / 2,
                    164,
                    size,
                    blend(v.style.colors[row]),
                    sample,
                );
            }
            self.text(
                475,
                489,
                387,
                16,
                MUTED,
                v.tr(
                    "معاينة العتامة على خلفيتين",
                    "Opacity preview   /   Dark and light scenes",
                ),
            );
        } else {
            self.block(24, 75, 558, 190, CARD);
            self.text(
                44,
                90,
                285,
                16,
                MUTED,
                if v.names[2].is_empty() {
                    v.tr("معدل الإطارات", "FRAME RATE")
                } else {
                    &v.names[2]
                },
            );
            let active = v.values[12].is_some();
            let (label, tint) = if v.pm_missing {
                ("PresentMon.exe ?", GOLD)
            } else if v.denied {
                (v.tr("الصلاحية مطلوبة", "ACCESS DENIED"), GOLD)
            } else if v.failed[0] {
                (v.tr("توقف قياس الإطارات", "CAPTURE STOPPED"), GOLD)
            } else if v.bad_header {
                (v.tr("تنسيق غير مدعوم", "INVALID CSV"), GOLD)
            } else if active {
                (v.tr("قراءة لحظية", "LIVE"), MINT)
            } else {
                (v.tr("بانتظار الإطارات", "WAITING FOR FRAMES"), MUTED)
            };
            self.text(350, 88, 208, 16, tint, label);
            self.text(41, 116, 240, 43, MINT, &format!("{} FPS", n(12)));
            self.text(277, 135, 125, 20, INK, &format!("{} ms", d(13)));
            self.text(404, 138, 152, 16, INK, &format!("1% LOW   {}", n(14)));
            self.graph(v, 12, 45, 174, 512, 20, MINT);
            self.block(40, 204, 523, 47, 0x223147);
            if v.failed[0] || v.denied || v.pm_missing {
                self.text(
                    58,
                    214,
                    486,
                    17,
                    GOLD,
                    if v.pm_missing {
                        v.tr("تحقق من مجلد التشغيل", "Check runtime/PresentMon.exe")
                    } else {
                        if v.admin {
                            v.tr("تحقق من سجل التقاط الإطارات", "Check the frame capture log")
                        } else {
                            v.tr("إعادة التشغيل كمسؤول", "Restart as administrator")
                        }
                    },
                );
            } else {
                self.text(
                    56,
                    215,
                    208,
                    16,
                    BLUE,
                    &format!(
                        "{}   /   PID {}",
                        if v.pinned { "PIN" } else { "AUTO" },
                        v.pid
                    ),
                );
                self.text(
                    277,
                    215,
                    266,
                    16,
                    INK,
                    v.tr("اختيار عملية اللعبة", "Cycle process   Ctrl+Alt+F7"),
                );
            }
            if frames_only {
                return;
            }
            self.block(598, 75, 274, 190, CARD);
            for (i, (label, val, total, col)) in [
                ("RAM", v.values[10], v.values[11], LILAC),
                (
                    "VRAM",
                    v.values[6].map(|x| x / 1024.),
                    v.values[7].map(|x| x / 1024.),
                    BLUE,
                ),
            ]
            .iter()
            .enumerate()
            {
                let y = 95 + i as i32 * 83;
                self.text(618, y, 73, 17, *col, label);
                let fmt = |z: Option<f64>| z.map_or("—".into(), |n| format!("{n:.1}"));
                self.text(
                    693,
                    y,
                    171,
                    17,
                    INK,
                    &format!("{} / {} GB", fmt(*val), fmt(*total)),
                );
                self.block(618, y + 39, 232, 10, 0x2b394d);
                if let (Some(a), Some(b)) = (val, total) {
                    if *b > 0. {
                        self.block(618, y + 39, (232. * (a / b).clamp(0., 1.)) as i32, 10, *col)
                    }
                }
            }
            for (i, (label, col, line)) in
                [("GPU", BLUE, gpu), ("CPU", GOLD, cpu)].iter().enumerate()
            {
                let x = 24 + i as i32 * 432;
                self.block(x, 276, 416, 96, CARD);
                self.text(x + 16, 283, 56, 18, *col, label);
                self.text(x + 74, 284, 318, 16, MUTED, &v.names[i]);
                self.text(x + 15, 308, 226, 24, INK, line);
                self.graph(v, i * 2 + 1, x + 240, 315, 154, 18, *col);
                self.text(
                    x + 16,
                    341,
                    228,
                    15,
                    MUTED,
                    &format!("{} MHz     {} W", n(8 + i), n(4 + i)),
                );
                self.text(
                    x + 235,
                    341,
                    159,
                    15,
                    MUTED,
                    v.tr("نسبة الاستخدام", "Utilization"),
                );
            }
            let session = &v.session;
            let r = session.summary(Instant::now());
            let elapsed = r.duration.as_secs();
            let tint = if session.running() { MINT } else { INK };
            self.block(24, 383, 848, 89, 0x142633);
            self.text(
                38,
                391,
                121,
                16,
                tint,
                if session.running() {
                    v.tr("جلسة جارية", "Measuring")
                } else {
                    v.tr("ملخص الجلسة", "Session")
                },
            );
            self.text(
                38,
                417,
                130,
                22,
                INK,
                &format!(
                    "{:02}:{:02}:{:02}",
                    elapsed / 3600,
                    elapsed / 60 % 60,
                    elapsed % 60
                ),
            );
            let details = match session.pid {
                Some(pid) => format!("PID {pid}   /   {}", r.frames),
                None => String::from("PID N/A"),
            };
            self.text(39, 446, 320, 14, MUTED, &details);
            if session.pid.is_some() {
                self.text(
                    if v.en {
                        44 + details.len() as i32 * 8
                    } else {
                        189
                    },
                    445,
                    55,
                    15,
                    MUTED,
                    v.tr("إطار", "frames"),
                );
            }
            for (x, title, val) in [
                (179, v.tr("متوسط الإطارات", "Avg FPS"), r.fps),
                (325, "1% LOW", r.low),
                (459, v.tr("متوسط زمن الإطار", "Avg frame time"), r.ms),
            ] {
                self.text(x, 391, if x == 179 { 111 } else { 138 }, 16, MUTED, title);
                let text = val.map_or_else(
                    || "N/A".into(),
                    |n| {
                        if x == 459 {
                            format!("{n:.2} ms")
                        } else {
                            format!("{n:.1}")
                        }
                    },
                );
                self.text(
                    x,
                    417,
                    145,
                    22,
                    if val.is_some() { tint } else { MUTED },
                    &text,
                );
            }
            self.block(
                620,
                402,
                142,
                49,
                if session.running() { GOLD } else { MINT },
            );
            self.text(
                636,
                414,
                110,
                17,
                BG,
                if session.running() {
                    v.tr("إنهاء الجلسة", "Stop session")
                } else {
                    v.tr("بدء جلسة", "Start session")
                },
            );
            self.block(772, 402, 88, 49, 0x2c4055);
            self.text(792, 414, 64, 17, INK, "Reset");
            let (s, col) = if !v.error.is_empty() {
                (
                    v.tr(v.error.as_str(), "Could not write the CSV recording"),
                    GOLD,
                )
            } else if v.failed[1] {
                (
                    v.tr(
                        "تعذرت قراءة الحساسات. تحقق من ملفات البرنامج وصلاحيات ويندوز",
                        "Sensors unavailable. Check the runtime folder and Windows permissions.",
                    ),
                    GOLD,
                )
            } else if v.failed[0] {
                (
                    v.tr(
                        "تعذر تشغيل مراقبة الإطارات. جرّب التشغيل كمسؤول",
                        "Capture failed. Check %LOCALAPPDATA%/Pulse-PresentMon.log",
                    ),
                    GOLD,
                )
            } else if v.values[2].is_none() && v.pawn {
                (
                    v.tr(
                        "التعريف مثبت. تحقق من الصلاحيات ودعم المعالج",
                        "PawnIO installed. Check administrator access and CPU support.",
                    ),
                    GOLD,
                )
            } else if v.values[2].is_none() {
                (
                    v.tr(
                        "حرارة المعالج غير متاحة. قد تحتاج إلى تعريف الحساسات",
                        "CPU temperature unavailable. You may need the optional sensor driver.",
                    ),
                    GOLD,
                )
            } else if v.values[12].is_none() {
                (
                v.tr(
                    "انتقل إلى اللعبة لبدء قياس الإطارات",
                    "Switch to your game, or cycle through active processes with Ctrl + Alt + F7.",
                ),
                MUTED,
            )
            } else {
                (v.tr("القراءات الحية تعمل", "Live monitoring active"), MINT)
            };
            self.text(26, 484, 842, 17, col, s);
        }
        for (i, label) in [
            if v.visible {
                v.tr("إخفاء العرض", "Hide overlay")
            } else {
                v.tr("إظهار العرض", "Show overlay")
            },
            v.tr("تغيير الزاوية", "Move overlay"),
            if v.style.compact {
                v.tr("عرض مفصّل", "Full overlay")
            } else {
                v.tr("عرض مختصر", "Compact view")
            },
            if v.record {
                v.tr("إيقاف التسجيل", "Stop recording")
            } else {
                v.tr("تسجيل CSV", "Record CSV")
            },
            if v.values[2].is_some() {
                v.tr("الحساسات جاهزة", "Sensors ready")
            } else {
                v.tr("تعريف الحساسات", "Sensor driver")
            },
        ]
        .iter()
        .enumerate()
        {
            let x = 24 + i as i32 * 171;
            if v.editing && i > 0 {
                let selected = if v.style.compact {
                    i == 1
                } else {
                    i == v.style.layout.max(1) as usize + 1
                };
                let name = [
                    v.tr("مختصر", "Minimal"),
                    v.tr("متوازن", "Compact"),
                    v.tr("أفقي", "Horizontal"),
                    v.tr("متقدم", "Advanced"),
                ][i - 1];
                self.block(x, 528, 163, 42, if selected { 0x185044 } else { 0x223147 });
                self.text(x + 5, 535, 142, 17, if selected { MINT } else { INK }, name);
                continue;
            }
            self.block(
                x,
                528,
                163,
                42,
                if i == 0 {
                    MINT
                } else if i == 3 && v.record {
                    0x813849
                } else {
                    0x223147
                },
            );
            self.text(x + 5, 535, 142, 17, if i == 0 { BG } else { INK }, label);
        }
        if v.editing {
            self.text(
                26,
                578,
                842,
                16,
                MUTED,
                if v.style.oled {
                    v.tr(
                        "عتامة مستقلة وتحريك العرض بكسلين كل دقيقة",
                        "OLED   /   Separate opacity and a two-pixel shift every minute",
                    )
                } else {
                    v.tr(
                        "اضغط على السطر لإظهاره أو إخفائه وعلى اللون لتغييره",
                        "Click a row to show or hide it. Click its swatch to change the color.",
                    )
                },
            );
        } else if v.keys {
            if v.en {
                self.text(26,578,845,14,MUTED,"Ctrl + Alt     /     F7  Process          F8  Corner          F9  Overlay          F10  Exit          F11  Restore");
            } else {
                self.text(25, 578, 98, 14, MUTED, "Ctrl + Alt");
                for (i, (key, title)) in [
                    ("F7", "اختيار العملية"),
                    ("F8", "الزاوية"),
                    ("F9", "العرض"),
                    ("F10", "خروج"),
                    ("F11", "استعادة"),
                ]
                .iter()
                .enumerate()
                {
                    let x = 126 + i as i32 * 150;
                    self.text(x, 578, 40, 14, MUTED, key);
                    self.text(x + 36, 576, 102, 16, MUTED, title);
                }
            }
        } else {
            self.text(
                26,
                578,
                845,
                14,
                GOLD,
                v.tr(
                    "بعض اختصارات لوحة المفاتيح مستخدمة في برنامج آخر",
                    "Some shortcuts are already in use.",
                ),
            )
        }
    }
}
pub unsafe fn render(hwnd: HWND) {
    let mut ps = std::mem::zeroed();
    let dc = BeginPaint(hwnd, &mut ps);
    let mut r: RECT = std::mem::zeroed();
    GetClientRect(hwnd, &mut r);
    let dirty = ps.rcPaint;
    let w = dirty.right - dirty.left;
    let h = dirty.bottom - dirty.top;
    if w <= 0 || h <= 0 {
        EndPaint(hwnd, &ps);
        return;
    }
    let mem = CreateCompatibleDC(dc);
    let bmp = CreateCompatibleBitmap(dc, w, h);
    SetViewportOrgEx(mem, -dirty.left, -dirty.top, null_mut());
    let old = SelectObject(mem, bmp);
    let brush = CreateSolidBrush(rgb(BG));
    FillRect(mem, &r, brush);
    DeleteObject(brush);
    SetBkMode(mem, TRANSPARENT as i32);
    UI.with(|state| {
        if let Ok(v) = state.try_borrow() {
            Canvas(mem).paint(
                &v,
                GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_LAYERED != 0,
                !v.editing
                    && dirty.left >= 24
                    && dirty.right <= 582
                    && dirty.top >= 75
                    && dirty.bottom <= 265,
            )
        }
    });
    BitBlt(
        dc, dirty.left, dirty.top, w, h, mem, dirty.left, dirty.top, SRCCOPY,
    );
    SelectObject(mem, old);
    DeleteObject(bmp);
    DeleteDC(mem);
    EndPaint(hwnd, &ps);
}

pub unsafe fn welcome(hwnd: HWND) {
    let mut ps = std::mem::zeroed();
    let dc = BeginPaint(hwnd, &mut ps);
    let mut r: RECT = std::mem::zeroed();
    GetClientRect(hwnd, &mut r);
    let brush = CreateSolidBrush(rgb(BG));
    FillRect(dc, &r, brush);
    DeleteObject(brush);
    SetBkMode(dc, TRANSPARENT as i32);
    let c = Canvas(dc);
    UI.with_borrow(|v| {
        c.line(
            MINT,
            3,
            &[
                POINT { x: 32, y: 32 },
                POINT { x: 45, y: 32 },
                POINT { x: 52, y: 17 },
                POINT { x: 61, y: 44 },
                POINT { x: 69, y: 29 },
                POINT { x: 81, y: 29 },
            ],
        );
        c.text(96, 14, 180, 26, INK, "Pulse");
        c.block(380, 10, 108, 38, CARD);
        c.text(395, 17, 78, 16, INK, v.tr("English", "العربية"));
        c.text(
            32,
            60,
            456,
            23,
            INK,
            v.tr("صلاحيات المسؤول", "Administrator access"),
        );
        c.text(
            32,
            97,
            456,
            16,
            MUTED,
            v.tr(
                "قد يتطلب قياس الإطارات وبعض الحساسات صلاحيات المسؤول",
                "FPS capture and some sensors may need administrator access.",
            ),
        );
        c.text(
            32,
            120,
            456,
            16,
            MUTED,
            v.tr(
                "يمكنك تفعيلها لاحقًا من داخل البرنامج",
                "You can enable it later from the dashboard.",
            ),
        );
        c.block(32, 158, 456, 45, MINT);
        c.text(
            52,
            168,
            416,
            18,
            BG,
            v.tr("تشغيل كمسؤول", "Run as administrator"),
        );
        c.block(32, 213, 456, 45, CARD);
        c.text(
            52,
            223,
            416,
            18,
            INK,
            v.tr(
                "المتابعة بدون صلاحيات المسؤول",
                "Continue without administrator access",
            ),
        );
        c.block(
            if v.en { 34 } else { 466 },
            278,
            18,
            18,
            if GetWindowLongPtrW(hwnd, GWLP_USERDATA) != 0 {
                MINT
            } else {
                0x455366
            },
        );
        c.text(
            66,
            273,
            386,
            16,
            MUTED,
            v.tr("تذكّر اختياري", "Remember my choice"),
        );
    });
    EndPaint(hwnd, &ps);
}
