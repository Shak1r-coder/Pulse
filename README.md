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
<tr><th>Full overlay · العرض الكامل</th><th>Compact · العرض المختصر</th></tr>
<tr>
<td align="center"><img src="docs/overlay.png" width="270" alt="FPS, 1% low, GPU, CPU, RAM and VRAM"/></td>
<td align="center"><img src="docs/compact.png" width="270" alt="FPS and frame time"/></td>
</tr>
</table>

Choose **Compact view** for FPS and frame time alone. In **Overlay settings**, click a metric to toggle it or its color swatch to change its color. Adjust opacity and font size with the two bars. Clicks pass through the overlay to the game.

اختر **عرض مختصر** لرؤية الفريمات وزمن الإطار فقط. من **تخصيص العرض** اضغط على اسم القراءة لإظهارها أو إخفائها، أو على مربع اللون لتغييره. استخدم الشريطين لضبط العتامة وحجم الخط. تمرّ نقرات الماوس عبر الأوفرلاي إلى اللعبة.

| Shortcut | Action | الوظيفة |
| --- | --- | --- |
| `Ctrl + Alt + F7` | Cycle processes, then return to automatic selection | اختيار عملية اللعبة ثم العودة للوضع التلقائي |
| `Ctrl + Alt + F8` | Move to the next corner | تغيير زاوية العرض |
| `Ctrl + Alt + F9` | Show or hide the overlay | إظهار العرض أو إخفاؤه |
| `Ctrl + Alt + F10` | Exit Pulse | إغلاق البرنامج |
| `Ctrl + Alt + F11` | Restore the dashboard | استعادة الواجهة |

<details>
<summary><b>Overlay settings · صور إعدادات العرض</b></summary>

![Overlay settings in English](docs/settings-en.png)

![إعدادات العرض بالعربية](docs/settings-ar.png)

</details>

## Updating Pulse

**Version 0.3.0 needs one manual download.** Starting with 0.4.0, Pulse checks the public GitHub Releases API at launch and every 30 minutes while running. The background check is silent and sends no sensor data. Only newer stable releases prompt you. Choose **Update and restart** to stop recording and install, or **No thanks** to skip that version. Use **Check for updates** to reconsider.

Keep the filename `pulse.exe` and use a writable local installation folder. Pulse checks the ZIP against the SHA-256 digest in the GitHub release metadata. This relies on GitHub and the repository account, not a separate publisher signature. Pulse replaces the executable and runtime only. It saves both old components in a sibling `Pulse-backup-*` folder and attempts rollback if the swap or launch fails. If necessary, exit Pulse completely and run the previous executable from that folder. The updater does not install or upgrade drivers.

## Recording and sensors

**Record CSV** saves one sample per second to `%USERPROFILE%\Pulse-*.csv`. Empty fields mean no reading was available. Pulse saves your display preferences in `%LOCALAPPDATA%\PulseMonitor`.

Pulse monitors hardware without changing clocks, voltages or fan speeds. The unsigned Windows build uses Windows PowerShell 5.1 and .NET Framework 4.7.2 or newer. If CPU temperature is missing, the optional **PawnIO** driver may help. Installing it requires administrator approval. Restart Pulse afterward. Sensor support varies by device.

<details>
<summary><b>How FPS works and what to do if it stays blank</b></summary>

Pulse follows the foreground PID. Returning directly to Pulse keeps the previous target. The first valid interval can be displayed immediately. Pulse smooths frame intervals with a short exponential filter (110 ms time constant). The HUD and dashboard check for changes about every 32 ms and ease transitions between batches over a 75 ms time constant. CSV uses the filtered interval without the extra display transition. The 1% low calculation uses unfiltered intervals. Smoothing affects the counter only. PresentMon and Windows ETW introduce additional latency. No 60-second FPS average is used. Stale streams expire after 1.5 seconds. The busiest recent swap chain is preferred. The 1% low uses the mean of the slowest 1% of up to 3000 intervals after 100 samples. Presented frames can differ from displayed frames, particularly with frame generation. GPU selection follows reported utilization and may differ from the GPU rendering the game.

If FPS is blank, check the process name and use F7 with the modifiers above to pin the renderer. On ETW access errors use the restart button only after verifying the package. Restart stops recording. Inspect `%LOCALAPPDATA%\Pulse-PresentMon.log` for errors. Review diagnostics for private data before sharing. Sensor support varies by device.

</details>

## Build and contribute

Install stable Rust x64 MSVC and Visual Studio C++ Build Tools on Windows. From PowerShell run `./build.ps1`. This runs tests, builds the EXE, downloads pinned upstream files with SHA-256 verification and produces `dist/Pulse-Win64.zip`. It does not install drivers. For the logic tests alone run `cargo test --locked`. The Windows workflow builds an artifact on push and pull requests.

Run `cargo fmt` before submitting changes. Arabic labels are pre-rendered. On Linux with Noto Sans Arabic, Pillow and libraqm run `python3 labels.py` after changing those strings. Include both generated label files. Report the Windows version, game, graphics API, overlay mode and relevant errors with bug reports.

## License

Pulse code is MIT licensed. Third-party components retain their respective licenses. See runtime for notices, PawnIO 2.2.0 source and its PawnPP submodule archive. Extract the latter under PawnPP in the driver tree. Upstream sources include [PresentMon](https://github.com/GameTechDev/PresentMon/tree/v2.6.1), [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor/tree/v0.9.6) (unmodified MPL 2.0 library and dependencies) and [PawnIO](https://github.com/namazso/PawnIO/tree/2.2.0).
