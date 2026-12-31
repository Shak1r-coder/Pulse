# Pulse 0.3
[Download Pulse for Windows x64](https://github.com/Shak1r-coder/Pulse/releases/latest)
[دليل التشغيل بالعربية](README.ar.md)

A read-only Rust monitor for Windows 10/11 x64. Includes English and Arabic, a click-through overlay, live frame intervals, CPU and GPU sensors, RAM and VRAM, and optional CSV recording. No overclocking, game injection or fan controls.

![Overlay settings](docs/settings-en.png)

## Run

Extract the **Windows release** and keep the entire runtime folder beside pulse.exe. Run pulse.exe once, switch to English at the top and focus a game in windowed or borderless mode. Exclusive fullscreen may hide the overlay. This unsigned build uses Windows PowerShell 5.1 and .NET Framework 4.7.2 or newer. The optional PawnIO driver requires explicit approval and may be needed for CPU temperature. Restart Pulse after installation.

| Ctrl + Alt + | Action |
|---|---|
| F7 | Cycle active presenting processes, then return to AUTO |
| F8 | Move between corners of the primary display |
| F9 | Show or hide the overlay |
| F10 | Exit |

Click **Overlay settings** to select rows, colors and background. Click either bar for opacity (15–100%, including text) or font size (14–26 px). At least one row stays enabled. Compact mode shows only FPS and frame time. Preferences are stored in `%LOCALAPPDATA%\PulseMonitor`. CSV recordings go to `%USERPROFILE%\Pulse-*.csv` once per second. Empty fields indicate missing readings.

## Frame capture

Pulse follows the foreground PID. Returning directly to Pulse keeps the previous target. The first valid interval can be displayed immediately. Every ~100 ms the display samples the newest interval in milliseconds, reporting 1000 divided by that interval. A single frame can fluctuate substantially. PresentMon and Windows ETW introduce additional latency. No 60-second FPS average is used. Stale streams expire after 1.5 seconds. The busiest recent swap chain is preferred. The 1% low uses the mean of the slowest 1% of up to 3000 intervals after 100 samples. Presented frames can differ from displayed frames, particularly with frame generation. GPU selection follows reported utilization and may differ from the GPU rendering the game.

If FPS is blank, check the process name and use F7 with the modifiers above to pin the renderer. On ETW access errors use the restart button only after verifying the package. Restart stops recording. Inspect `%LOCALAPPDATA%\Pulse-PresentMon.log` for errors. Review diagnostics for private data before sharing. Sensor support varies by device.

## Build and contribute

Install stable Rust x64 MSVC and Visual Studio C++ Build Tools on Windows. From PowerShell run `./build.ps1`. This runs tests, builds the EXE, downloads pinned upstream files with SHA-256 verification and produces `dist/Pulse-Win64.zip`. It does not install drivers. For the logic tests alone run `cargo test --locked`. The Windows workflow builds an artifact on push and pull requests.

Run `cargo fmt` before submitting changes. Arabic labels are pre-rendered. On Linux with Noto Sans Arabic, Pillow and libraqm run `python3 labels.py` after changing those strings. Include both generated label files. Report the Windows version, game, graphics API, overlay mode and relevant errors with bug reports.

## License

Pulse code is MIT licensed. Third-party components retain their respective licenses. See runtime for notices, PawnIO 2.2.0 source and its PawnPP submodule archive. Extract the latter under PawnPP in the driver tree. Upstream sources include [PresentMon](https://github.com/GameTechDev/PresentMon/tree/v2.6.1), [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor/tree/v0.9.6) (unmodified MPL 2.0 library and dependencies) and [PawnIO](https://github.com/namazso/PawnIO/tree/2.2.0).
