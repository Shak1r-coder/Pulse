<p align="center">
  <img src="assets/pulse.svg" width="84" alt="Pulse"/>
</p>
<h1 align="center">Pulse</h1>
<p align="center">
  Watch FPS, frame time and hardware temperatures while you play.<br/>
  راقب الفريمات وزمن الإطار وحرارة المعالج وكرت الشاشة أثناء اللعب.
</p>
<p align="center">
  <a href="https://github.com/Shak1r-coder/Pulse/releases/latest/download/Pulse-Win64.zip"><img src="docs/download.svg" width="360" alt="Download Pulse for Windows x64 • تحميل آخر إصدار لويندوز"/></a>
</p>
<p align="center">
  <a href="README.ar.md">الدليل العربي</a> &nbsp; · &nbsp;
  <a href="README.md#quick-start">English guide</a> &nbsp; · &nbsp;
  <a href="https://github.com/Shak1r-coder/Pulse/releases/latest">Releases</a> &nbsp; · &nbsp;
  <a href="LICENSE">MIT</a>
</p>

## OLED mode · وضع شاشات OLED

Open **Overlay settings → OLED mode**. Start at **50% opacity** and compare the light and dark previews. Lower values make both text and background more transparent. Pulse saves a separate opacity setting for OLED mode, adjustable from **5% to 100%**.

The overlay shifts **two pixels every minute**, staying within eight pixels of its anchor on each axis. This helps reduce the time bright details stay on the same pixels during long sessions. **It cannot guarantee protection against burn-in.** Press `Ctrl + Alt + F9` to hide the overlay during breaks.

من **تخصيص العرض** فعّل **وضع أوليد**، ثم اضبط العتامة وأنت تقارن معاينتي الخلفية الفاتحة والداكنة. ابدأ عند **50٪** وخفّض النسبة لزيادة شفافية النص والخلفية معًا. يمكنك ضبطها بين **5٪ و100٪**، ويحفظ Pulse إعداد الوضع العادي بشكل مستقل.

يتحرك الأوفرلاي تلقائيًا **بمقدار بكسلين كل دقيقة** ضمن 8 بكسلات من موضعه الأصلي على كل محور. الهدف تقليل مدة بقاء التفاصيل الساطعة على البكسلات نفسها خلال جلسات اللعب الطويلة. **لا يضمن هذا الوضع منع احتراق الشاشة**. لإخفاء الأوفرلاي أثناء الاستراحة اضغط `Ctrl + Alt + F9`.

<p align="center">
  <img src="docs/settings-en.png" width="720" alt="OLED mode and opacity preview · معاينة عتامة الأوفرلاي"/>
</p>

## Features · المميزات

| Feature | What you can do | الميزة |
| --- | --- | --- |
| Live FPS | Track smoothed FPS, frame time and rolling 1% Low. | تابع الفريمات وزمن الإطار وأداء أبطأ 1٪ من الإطارات. |
| Sessions | Start, stop or reset a run. Compare duration, average FPS, 1% Low and average frame time. | قِس أداء كل جلسة بشكل مستقل واحتفظ بالملخص بعد الإيقاف. |
| Overlay | Choose four layouts, metrics, colors, corner, font size and opacity. | اختر من أربعة تصاميم وخصّص القراءات والألوان والزاوية والحجم والعتامة. |
| Hardware | Check CPU and GPU load, temperatures, power and clocks where supported, plus RAM and VRAM. | راقب استهلاك المعالج والكرت وحرارتهما وطاقة التشغيل والتردد حسب الدعم، مع الذاكرة وذاكرة الكرت. |
| CSV | Save samples and session results locally. | صدّر القراءات ونتائج الجلسات إلى ملف محلي. |
| Background | Hide the dashboard with X and keep the overlay running. | أخفِ الواجهة واستعدها من أيقونة الساعة أو باختصار لوحة المفاتيح. |
| Access & updates | Choose administrator access at launch or later. Approve updates inside Pulse. | اختر صلاحيات المسؤول عند التشغيل أو لاحقًا وحدّث البرنامج من داخله. |

**Read-only monitoring.** Pulse never tunes clocks, voltages or fan speeds.

**للمراقبة فقط.** لا يغيّر Pulse الترددات أو الجهد أو سرعة المراوح.

<p align="center">
  <img src="docs/dashboard-en.png" width="780" alt="Pulse dashboard with frame time, CPU and GPU graphs and memory use"/>
  <br/><sub>Preview with sample data · الأرقام في صور المعاينة تجريبية</sub>
</p>

## Quick start

1. **Download and extract** the ZIP on Windows 10 or 11 x64. Keep the `runtime` folder next to `pulse.exe`.
2. **Open Pulse** and select **English** at the top. Start your game in **Borderless** or **Windowed** mode. Exclusive fullscreen can hide the overlay.
3. **Check the game name** on the dashboard. If Pulse follows the wrong process, press **Ctrl + Alt + F7** until you see the game executable.
4. **Close with X** to keep monitoring, the overlay and active recording running in the background. Click the Pulse tray icon or launch the same version again to restore the dashboard. Right-click the icon and choose **Exit Pulse** or press **Ctrl + Alt + F10** to quit.

## التشغيل السريع

1. **حمّل الملف وفكّ الضغط** على ويندوز 10 أو 11 بنظام 64 بت. اترك مجلد `runtime` بجانب `pulse.exe`.
2. **شغّل البرنامج** واختر «العربية» إذا كانت الواجهة بالإنجليزية. شغّل اللعبة في وضع النافذة أو النافذة بلا حدود.
3. **تأكد من اسم اللعبة** في لوحة الأداء. إذا ظهر تطبيق آخر، اضغط `Ctrl + Alt + F7` حتى يظهر اسم اللعبة.
4. اضغط **X** لإخفاء الواجهة مع استمرار المراقبة والعرض والتسجيل النشط. اضغط أيقونة Pulse بجانب الساعة أو استخدم **Ctrl + Alt + F11** أو شغّل نفس النسخة مجددًا لاستعادة الواجهة. للخروج الكامل اضغط بزر الفأرة الأيمن على الأيقونة واختر **خروج من Pulse** أو استخدم **Ctrl + Alt + F10**.

[صور الواجهة العربية وإعدادات الحساسات وحل المشكلات](README.ar.md)

## In-game overlay · العرض أثناء اللعب

<table>
<tr><th>Minimal · مختصر</th><th>Compact · متوازن</th></tr>
<tr><td align="center"><img src="docs/compact.png" width="270" alt="FPS and frame time"/></td><td align="center"><img src="docs/balanced.png" width="270" alt="FPS, GPU, CPU and RAM"/></td></tr>
<tr><th colspan="2">Horizontal · أفقي</th></tr>
<tr><td colspan="2"><img src="docs/horizontal.png" width="792" alt="One-line overlay"/></td></tr>
<tr><th colspan="2">Advanced · متقدم</th></tr>
<tr><td colspan="2" align="center"><img src="docs/overlay.png" width="270" alt="Frame graph, 1% Low, GPU, CPU, RAM and VRAM"/></td></tr>
</table>

Choose **Minimal** in **Overlay settings** for FPS and frame time alone. In **Overlay settings**, click a metric to toggle it or its color swatch to change its color. Adjust opacity and font size with the two bars. Clicks pass through the overlay to the game.

اختر **مختصر** من **تخصيص العرض** لرؤية الفريمات وزمن الإطار فقط. من **تخصيص العرض** اضغط على اسم القراءة لإظهارها أو إخفائها، أو على مربع اللون لتغييره. استخدم الشريطين لضبط العتامة وحجم الخط. تمرّ نقرات الماوس عبر الأوفرلاي إلى اللعبة.

| Shortcut | Action | الوظيفة |
| --- | --- | --- |
| `Ctrl + Alt + F7` | Cycle processes, then return to automatic selection | اختيار عملية اللعبة ثم العودة للوضع التلقائي |
| `Ctrl + Alt + F8` | Move to the next corner | تغيير زاوية العرض |
| `Ctrl + Alt + F9` | Show or hide the overlay | إظهار العرض أو إخفاؤه |
| `Ctrl + Alt + F10` | Exit Pulse | إغلاق البرنامج |
| `Ctrl + Alt + F11` | Restore the dashboard | استعادة الواجهة |

## Measuring a session · جلسات القياس

Choose the game with `Ctrl + Alt + F7`, then press **Start session**. **Stop session** freezes the summary. **Reset** immediately starts a fresh measurement while running or clears a stopped summary. The session follows the first selected PID with valid frames. The live overlay keeps updating independently.

اختر اللعبة ثم اضغط **بدء جلسة**. يثبّت **إنهاء الجلسة** النتائج. يبدأ **Reset** قياسًا جديدًا فورًا أثناء اللعب، ويمسح الملخص بعد الإيقاف. تبقى القراءات اللحظية مستقلة. [طريقة الحساب وتصدير النتائج بالعربي والإنجليزي](docs/sessions.md)

## Updating Pulse

**Version 0.3.0 needs one manual download.** Starting with 0.4.0, Pulse checks the public GitHub Releases API at launch and every 30 minutes while running. The background check is silent and sends no sensor data. Only newer stable releases prompt you. Choose **Update and restart** to stop recording and install, or **No thanks** to skip that version. Use **Check for updates** to reconsider.

Keep the filename `pulse.exe` and use a writable local installation folder. Pulse checks the ZIP against the SHA-256 digest in the GitHub release metadata. This relies on GitHub and the repository account, not a separate publisher signature. Pulse replaces the executable and runtime only. It saves both old components in a sibling `Pulse-backup-*` folder and attempts rollback if the swap or launch fails. If necessary, exit Pulse completely and run the previous executable from that folder. The updater does not install or upgrade drivers.

## Recording and sensors

**Record CSV** saves one sample per second to `%USERPROFILE%\Pulse-*.csv`. Event rows mark session boundaries. Filter by `session_id` and use `stop` or `before_reset` for final results. Missing readings appear as `N/A`. Pulse saves your display preferences in `%LOCALAPPDATA%\PulseMonitor`.

Pulse monitors hardware without changing clocks, voltages or fan speeds. The unsigned Windows build uses Windows PowerShell 5.1 and .NET Framework 4.7.2 or newer. If CPU temperature is missing, the optional **PawnIO** driver may help. Installing it requires administrator approval. Restart Pulse afterward. Sensor support varies by device.

<details>
<summary><b>How FPS works and what to do if it stays blank</b></summary>

Pulse follows the foreground PID. Returning directly to Pulse keeps the previous target. The first valid interval can be displayed immediately. Pulse smooths frame intervals with a short exponential filter (110 ms time constant). The HUD and dashboard check for changes about every 32 ms and ease transitions between batches over a 75 ms time constant. CSV uses the filtered interval without the extra display transition. The 1% low calculation uses unfiltered intervals. Smoothing affects the counter only. PresentMon and Windows ETW introduce additional latency. No 60-second FPS average is used. Stale streams expire after 1.5 seconds. The busiest recent swap chain is preferred. The live 1% low uses the mean of the slowest 1% of up to 3000 intervals after 100 samples. Presented frames can differ from displayed frames, particularly with frame generation. GPU selection follows reported utilization and may differ from the GPU rendering the game.

If FPS is blank, check the process name and use F7 with the modifiers above to pin the renderer. On ETW access errors use the restart button only after verifying the package. Restart stops recording. Inspect `%LOCALAPPDATA%\Pulse-PresentMon.log` for errors. Review diagnostics for private data before sharing. Sensor support varies by device.

</details>

## Build and contribute

Install stable Rust x64 MSVC and Visual Studio C++ Build Tools on Windows. From PowerShell run `./build.ps1`. This runs tests, builds the EXE, downloads pinned upstream files with SHA-256 verification and produces `dist/Pulse-Win64.zip`. It does not install drivers. For the logic tests alone run `cargo test --locked`. The Windows workflow builds an artifact on push and pull requests.

Run `cargo fmt` before submitting changes. Arabic labels are pre-rendered. On Linux with Noto Sans Arabic, Pillow and libraqm run `python3 labels.py` after changing those strings. Include both generated label files. Report the Windows version, game, graphics API, overlay mode and relevant errors with bug reports.

## License

Pulse code is MIT licensed. Third-party components retain their respective licenses. See runtime for notices, PawnIO 2.2.0 source and its PawnPP submodule archive. Extract the latter under PawnPP in the driver tree. Upstream sources include [PresentMon](https://github.com/GameTechDev/PresentMon/tree/v2.6.1), [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor/tree/v0.9.6) (unmodified MPL 2.0 library and dependencies) and [PawnIO](https://github.com/namazso/PawnIO/tree/2.2.0).
