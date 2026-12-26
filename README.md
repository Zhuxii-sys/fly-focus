# 🍅 Rust 番茄钟 · Fly Focus

[![License: MITNC-1.1](https://img.shields.io/badge/License-MITNC--1.1-red.svg)](LICENSE)
[![Release](https://img.shields.io/github/v/release/Zhuxii-sys/fly-focus)](https://github.com/Zhuxii-sys/fly-focus/releases/latest)
![Windows x64](https://img.shields.io/badge/Windows-x64-0078D4)

把[网页番茄钟 Pro 网页版](https://github.com/Zhuxii-sys/pomodoro_timer)的专注节奏带到 Windows 桌面。一个 150 KiB 的原生小程序，双击打开，按空格开始第一个 25 分钟。

**[下载 Windows x64 版](https://github.com/Zhuxii-sys/fly-focus/releases/latest/download/FlyFocus.exe)** · [网页版](https://zhuxii-sys.github.io/pomodoro_timer/) · [English](#english) · [中文](#中文)

## 中文

### ✨ 特性

- **三种模式**：专注 25 分钟、短休息 5 分钟、长休息 15 分钟。暂停或未开始时，点击 `−` / `+` 将当前模式设为 1–99 分钟。
- **专注节奏**：计时结束时发出系统提示音并闪动窗口。每完成 4 次专注，主按钮会建议长休息；由你决定何时开始。
- **本次统计**：侧栏显示轮次，下方显示完整专注次数、累计专注分钟数和距离长休息的次数。退出后统计和时长设置清零或恢复默认。
- **原生界面**：Rust、Win32、Direct2D 与 DirectWrite，无需浏览器、账号或网络连接。

### 🚀 快速开始

1. 在 [Releases](https://github.com/Zhuxii-sys/fly-focus/releases/latest) 下载 `FlyFocus.exe`，双击运行，无需安装。
2. 选择模式，按 `Space` 开始、暂停或继续。按 `R` 重置当前倒计时。
3. 到点后点击主按钮，或按 `Space` 开始建议的下一段。切换模式或调整时长会重置当前倒计时，未完成的专注不计入统计。

## English

Fly Focus is a portable Windows x64 Pomodoro timer inspired by my [original web app](https://github.com/Zhuxii-sys/pomodoro_timer). [Download the executable](https://github.com/Zhuxii-sys/fly-focus/releases/latest/download/FlyFocus.exe) and run it offline. No installer or browser required.

- Focus for 25 minutes, take a 5-minute break, or take a 15-minute long break. Adjust each mode from 1 to 99 minutes while stopped or paused.
- Press `Space` to start, pause or resume. Press `R` to reset. Switching modes or adjusting the duration resets the countdown.
- A system sound and window flash signal completion. Press `Space` to start the suggested next interval. Every fourth completed focus session earns a long break.
- Only completed focus sessions count. Statistics and custom durations last until you exit.

### 🛠️ 从源码构建 / Build from source

Windows x64 · Rust stable (MSVC) · Visual Studio C++ Build Tools + Windows SDK

```powershell
git clone https://github.com/Zhuxii-sys/fly-focus.git
cd fly-focus
cargo test --release --locked
cargo build --release --locked
.\target\release\fly-focus.exe
```

### 📄 许可 / License

本桌面版使用 [MIT + No Capture 1.1](LICENSE)。NC 指 No Capture，并非禁止商业使用。使用和分发须遵守许可证中的排除条款及其他条件。网页版协议不变。

This desktop edition is source-available under [MITNC-1.1](https://github.com/the-shop/mitnc/tree/v1.1), not standard MIT or an OSI-approved open source license. See [LICENSE](LICENSE) for the full terms.
