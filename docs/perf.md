# 帧测

PRD §9、§14 第 8 项。`tools/perf.py` 采集每帧工作耗时，输出 p95、p99、掉帧率。

## 场景

- 每个主组件一个场景文件 `perf/<snake>.test.ts`；别名共用主组件的测量（A15）。
- 场景用 `perf/measure.ts` 的 `measure(app, "NNNN Name …", steps)` 打标记；名称以四位编号开头。开始标记前来回拖动主题行 3 秒：`--fps` 的 120 帧窗口按帧数而非时间计，帧少的场景窗口会回溯到启动帧（macOS 实测 37 ms），这些低成本帧把启动帧移出窗口；它们仍算在窗口内，计数仍是上界。
- 一次 `open()` 只测一个场景：`--fps` 窗口不跨应用实例。
- 场景文件也是 `nsh test .` 的测试，headless 下照常运行。

## 运行

```
python tools/perf.py --target windows|macos|linux|ios|android|web [--device D] [--serial S] [perf/x.test.ts ...]
```

- 不给文件时从项目根一次跑完全部场景（`nsh test` 的目录须含 App.tsx；`--filter ": "` 只选用例名为 `NNNN 名称: …` 的场景），每完成一个场景写一次结果；失败的测试记为该组件的错误。
- 结果按场景名合入 `perf/results/<device>.json`；`--device` 默认取 target，Omarchy 上用 `--target linux --device omarchy`。
- 第 8 项检查 ios、android、macos、windows、omarchy 五台测试设备；web 结果写入 `web.json`，不计入。
- 判定：p95 ≤ 8.33ms，p99 ≤ 11ms，掉帧率 < 1%（帧工作超过一个刷新周期即计为掉帧）。
- `nsh test` 只构建 dev profile。`perf.py` 设 `CARGO_PROFILE_DEV_OPT_LEVEL=3`，关闭 debug assertions 与 overflow checks，按 release 优化等级测量。web 用 NSH 生成的 `web-dev` profile；全库的 web-dev 运行时含 1.5 GB 调试段，页面超过 60 s 连接时限，`perf.py` 另设 `CARGO_PROFILE_WEB_DEV_STRIP=debuginfo`（剩 136 MB，代码不变）。
- 帧测在全部组件完成后统一执行（T64）；`tools/gate.py` 只检查本批场景文件存在。

## 各 target 口径

| target | 来源 | 每帧工作 | 精度 |
|---|---|---|---|
| windows、macos、linux、ios | `nsh test --fps` 每秒一行 `nsh::fps`（0.4 为 `nsh::perf`） | 主线程处理该帧的时间（NSH `PerfMonitor`：批次应用、动画、输入、绘制；不含等待垂直同步） | 上界 |
| android | `dumpsys gfxinfo <包名> framestats`，每秒轮询，按 `IntendedVsync` 去重 | UI 线程（`HandleInputStart → SyncQueued`）加渲染线程（`SyncStart → SwapBuffers`），减去等待缓冲（`DequeueBufferDuration`） | 逐帧 |
| web | CDP `Tracing`，连接 `nsh test` 启动的浏览器 | 页面主线程 `AnimationFrame` 区间内任务时长之和 | 逐帧 |

- 上界：NSH 0.4.0 至 0.9.0 的 `--fps` 只给每秒一行的 mean/p50/p95/max 和 over%，统计窗口为最近 120 帧，无逐帧数据、无帧数、无 p99。
- 窗口只收改变了画面的帧（NSH `PerfMonitor::vsync`），没有重置；静止的帧不推动窗口。行由各平台 `fps.rs` 每秒写一行，fps 是 NSH 对最近一秒帧数的估计。
- 取行：开始标记后各行，到结束标记后第一行。从最后一行往前，每次选仍被已选窗口覆盖的最早一行；相邻两行之间的帧数按后一行的 fps 估计。选中的窗口覆盖场景的每一帧。某行 fps 不少于 120 时窗口装不下这一秒，记为错误。
- 计数上界：每个选中窗口中超过限值的帧数，max 不超过限值为 0，p95 不超过限值为至多 6，否则为 120；掉帧数为 (over + 0.5)% × 120 向下取整。各窗口相加，标记前的帧也算在本场景上。超限帧数是上界；帧数（下一条）是估计，整体判定不保证偏严。
- 场景帧数取第一行之后各行 fps 之和。fps 是速率，不是帧数：稀疏绘制时（每秒两帧相隔 16 ms，行报 fps 60）帧数被高估，p95 与掉帧率可假 PASS；max 不依赖帧数（`docs/perf-report.md`「测量方法的未解决问题」，TASKS.md T64 [!]）。判定：超 8.33ms 的帧数不超过帧数 − ⌈0.95 × 帧数⌉，超 11ms 的帧数不超过帧数 − ⌈0.99 × 帧数⌉，掉帧数 / 帧数 < 1%。所有窗口 max 不超过 8.33ms 时直接通过。
- 超限帧数上界的代价：单个慢帧在 p95 内也按 6 帧计；300 帧的场景容许 3 帧超 11ms，一个超 11ms 的慢帧即可判为不通过。报告写明上界与容许值。
- 前提：行间隔约 1 s。行迟到超过 1 s、且这段时间的帧数超过窗口余量时，有帧不在任何窗口内；该前提记在 TASKS.md A79。
- `nsh test` 非零退出而没有失败的测试时，最后测完的场景也记为错误（进程可能在它收尾时崩溃）；`perf.py` 以非零码退出。
- `nsh test` 结束时没有结果的场景（测试失败、文件加载失败、进程异常退出）记为错误，不保留旧结果。
- android 刷新周期取 `FrameDeadline − IntendedVsync`。framestats 表头中 `FrameInterval` 与 `FrameStartTime` 的顺序与数据不符，不使用这两列。场景结束时仍未完成的帧报错。
- web 刷新周期取相邻 `AnimationFrame` 起点间隔的中位数。
- `nsh test --target android` 用 `--device` 或 `ANDROID_SERIAL` 选设备（NSH v0.9.0，L2）。`perf.py` 不启动 adb server，要求 5039 端口上已有一个（`docs/environment.md`），没有就报错；独立端口挡不住 USB 真机，所以它还要求该 server 的列表里只有 `--serial`（默认 `emulator-5554`）一台且状态为 `device`，多出任何一行（含 `offline`、`unauthorized`）都报错；环境里有 `ADB_SERVER_SOCKET` 或 `ANDROID_ADB_SERVER_ADDRESS` 也报错，它们会把 adb 带到别的 server。android 帧测在 WSL 里作为 `scripts/android_wsl.sh` 的命令跑，server 由它启动；`scripts/mac_ui.sh` 只跑窗口测试。

## 限制

- 桌面与 iOS 的帧工作只计主线程；GPU 执行时间不在 `PerfMonitor` 中。iOS 的过渡由 Core Animation 在渲染服务中执行，不产生主线程帧。
- web 只计页面主线程；合成线程与 GPU 进程不计。
- iOS 模拟器上 `nsh test` 的测试代理不能把横向 `Scroll` 中屏外的项滚入视野（`did not come into view`）；显式 `app.scroll` 可以。场景只按屏内可见项。
- Android 模拟器的 EGL 为 `emulation`（宿主 GPU 转发）：`GpuCompleted` 是宿主栅栏，含宿主呈现节奏（实测中位数约 14ms），不反映 GPU 工作，不计入。
