# NSH 备忘与限制

项目现用 NSH v0.12.0（T76，2026-12-31 由 v0.11.1 升级；v0.11.1 于 2026-12-27 由 v0.11.0 升级，T75，为修复与性能版本，不改 API；v0.11.0 于 2026-12-23 由 v0.10.1 升级，A94；v0.10.1 于 2026-12-18 由 v0.10.0 升级，A92；0.10.1 为修复与性能版本，不改 API；v0.10.0 于 2026-12-16 由 v0.9.0 升级，A89）；以下 L1–L35 为 v0.9.0 上的核对结果，未在 v0.10.0 逐项复核。v0.10.0 的适配：`AccessibilityValue` 增字段（用 `..Default::default()`），`Event` 的 `#[args]` 不能用 JS 保留字。原记录：L1–L18 与 API 表的源码行号原写于 v0.4.0 checkout；2026-12-12 定稿时对照 v0.9.0 checkout（本地 `.ref/nsh`）逐项核对，能在源码或文档中找到的已改为 v0.9.0 位置，找不到或只能实机复现的在末节「定稿核对」标为未重核。L19 起的条目写于 v0.9.0。v0.9.0 的改名：`virtual_list` → `list`，`KeyOptions` 增字段（用 `..KeyOptions::default()`），测试 `Headless::drag` 增 `DragOptions` 参数，帧率日志 target `nsh::perf` → `nsh::fps`。文档页指 `website/docs/*.md`、`docs/dev/*.md`。

## 本项目用到的 API

### 组件与导出

| API | 用途 | 位置 |
|---|---|---|
| `#[native_module("spec")]` | crate 的 UI 集合，TSX 用 `import … from "spec"` | `crates/nsh-macros/src/lib.rs:1709`；`website/docs/rust.md` |
| `#[component]` | Rust 组件 | `crates/nsh-macros/src/lib.rs:1493`；`docs/dev/components.md` |
| `#[derive(Props)]` / `Prop<T>` | 组件 props，TS 声明自动生成 | `crates/nsh-macros/src/lib.rs:406` |
| `#[derive(PropEnum)]` | Variant / Size 枚举 | `crates/nsh-macros/src/lib.rs:940` |
| `#[derive(Event)]` | 组件事件，载荷为单个对象 | `crates/nsh-macros/src/lib.rs:1069` |
| `Registry::register::<C>()` | 按类型名导出组件，无别名参数 | `crates/nsh-core/src/element/component.rs:1118` |
| `Registry::merged(&[Registry])` | 宿主眼中各 UI set 组件的合集，不是独立模块；不同 set 可共用导出名（从不同 specifier 导入），两个 set 注册同一组件或同名类型时 panic | `crates/nsh-core/src/element/component.rs:1293`（重名 panic 在 `register`，`:1139–1188`） |
| nsh.json `"rust": [..]` | 多 crate，每个 crate 一个 specifier；crate 间用 Cargo path 依赖共享代码，只有列出的 crate 导出到 TSX | `website/docs/rust.md` "Several crates" |
| `registry.assets(assets!())`、`asset!("fonts/x.ttf")` | 随 crate 打包字体等资源 | `website/docs/fonts.md` "Shipping a font" |

### 主题与外观

| API | 用途 | 位置 |
|---|---|---|
| nsh.json `"theme"` | shadcn `cssVars` 文件（`theme`/`light`/`dark`），覆盖默认 `neutral`；自定义名即 app token | `website/docs/rust.md` "Theme" |
| `nsh_base::theme()` | Rust 读主题，`theme().color("x")`、`theme().number("x")` | `crates/nsh-base/src/theme.rs:64` |
| `token("x")` | TSX 读 token | `website/docs/tailwind.md` "Theme tokens" |
| `set_tokens(tokens)` | 运行时换整套 token，读过 token 的绑定原生更新；TSX 读到新 token（`crates/nsh-js/src/env.rs:299`） | `crates/nsh-core/src/element/ambient.rs:623` |
| TSX 换主题 | v0.4.0 无 TSX 通用 `setTheme`/`setTokens`；v0.9.0 有 `setTheme(theme \| null)`（整套 cssVars）。本项目换主题仍走 Rust `set_tokens`，由 `Themes` 的 `#[module]` 函数暴露给 TSX（Omarchy 映射在 Rust 侧） | v0.9.0 `crates/nsh-js/src/env.rs:333` |
| TSX `setColorScheme("light"\|"dark"\|"system")` | 只换明暗，不换 token | `crates/nsh-js/src/env.rs:598` |
| `tokens()` | 当前 token，读即订阅 | `crates/nsh-core/src/element/ambient.rs:611` |
| `dark()` / TSX `colorScheme()` | 当前明暗，跟随系统或 app 设定 | `crates/nsh-core/src/element/ambient.rs:399` |
| `set_color_scheme(Appearance)` | app 指定明暗 | `crates/nsh-core/src/element/ambient.rs:1468` |
| `AdaptiveColor` | 一明一暗两值，原生跟随 | `crates/nsh-core/src/element/style.rs:73` |

### 动画

| API | 用途 | 位置 |
|---|---|---|
| `animated_value(v)` | 原生动画值，`.timing` / `.spring` / `.decay` | `crates/nsh-core/src/element/ambient.rs:1789`；`crates/nsh-core/src/element/animated.rs:992–1002` |
| `motion()` | keyframes / motion | `crates/nsh-core/src/element/ambient.rs:1796` |
| `animate_layout` | 布局动画（本项目禁用于动画期间） | `crates/nsh-core/src/element/ambient.rs:713` |
| `reduce_motion()` | 系统减少动态效果 | `crates/nsh-core/src/element/ambient.rs:416` |
| 可绑定属性 | opacity、backgroundColor、borderColor、文本 color、translate/rotate/scale、transform 步、sticky 偏移、原生组件自有 prop | `docs/dev/animation.md:48` |
| `request_animation_frame`、`next_frame` | 帧回调（逐帧写 signal 属本项目禁用项） | `crates/nsh-core/src/element/ambient.rs:1621`、`:1702` |

### 环境与自适应

| API | 用途 | 位置 |
|---|---|---|
| `is_desktop()` | NSH 唯一的桌面定义（桌面 OS 或桌面 idiom 的 web） | `crates/nsh-core/src/element/ambient.rs:603` |
| `idiom()` | 设备类别 | `crates/nsh-core/src/element/ambient.rs:579` |
| `window()`、`safe_area()`、`pixel_ratio()`、`font_scale()`、`screen_reader()`、`os()` | 尺寸、安全区、像素比、字号、读屏、系统 | `crates/nsh-core/src/element/ambient.rs:355–532` |
| `announce_for_accessibility` | 读屏播报 | `crates/nsh-core/src/element/ambient.rs:722` |
| `Accessible::label` / `role` / 状态 | 读屏名称、角色（`AccessibilityRole`）、状态 | `crates/nsh-core/src/element/builder.rs:1624–1691` |
| `focusable(bool)` | 焦点停靠 | `crates/nsh-core/src/element/builder.rs:2619` |
| `on_key(..)` / `on_key_with(..)` | owner 存活期间的快捷键（TS `keymap.bind`），只在桌面触发；不限于聚焦，需聚焦才处理时由组件按 `on_focus`/`on_blur` 自行判定 | `crates/nsh-core/src/element/ambient.rs:1903–1913` |
| `on_focus` / `on_blur` | 焦点进出 | `crates/nsh-core/src/element/builder.rs:2156`、`:2164` |
| `on_key_press` | 文本输入的按键 | `crates/nsh-core/src/element/host.rs:954` |

### 列表与基础组件

| API | 用途 | 位置 |
|---|---|---|
| `list(count, row)`（0.4 为 `virtual_list`） | 虚拟化长列表 | `crates/nsh-core/src/element/virtual_list.rs:242`（v0.9.0）；`docs/dev/scrolling-and-lists.md` |
| `nsh_base` DataTable | 双向虚拟化表格 | `crates/nsh-base/src/lib.rs:174`；`docs/dev/data-table.md` |
| `nsh_base` 其余组件 | Button、Dialog、Slider、Select、Tabs、Tree、Command、Editor 等无样式组件 | `crates/nsh-base/src/`；根 `AGENTS.md` "Layout" |

### 测试与性能

| API | 用途 | 位置 |
|---|---|---|
| `nsh test [--target X]` | headless 或真实平台跑 `*.test.tsx` | `website/docs/cli.md`；`website/docs/testing-and-trace.md` |
| `app.screenshot(path)` | 真实平台窗口截图（headless 不绘制） | `website/docs/testing-and-trace.md` "On a real platform" |
| `nsh_testing::Headless` | Rust 侧 headless 驱动 | `crates/nsh-testing/src/headless/mod.rs:390` |
| `--trace` | 每次 commit 的 mount item 与耗时 | `website/docs/testing-and-trace.md` |
| `--fps` | 每秒一行：帧率、帧各阶段耗时、commit、CPU、内存 | `website/docs/cli.md:154`（`nsh test` 表）；`website/docs/performance.md` |
| Omarchy 文件监听 | NSH 无文件监听 API；NSH 工作区依赖 `notify = "8.2"`，本项目同用 | 根 `Cargo.toml:76` |

## 六 target 差异

| 项 | ios | android | macos | windows | linux | web |
|---|---|---|---|---|---|---|
| 视图 | UIKit | Android views | AppKit `NSView` + Core Animation | Win32，Direct2D 绘制单个 swap chain | GTK 4，GSK | DOM |
| 文本排版 | CoreText | StaticLayout | CoreText | DirectWrite | Pango | 浏览器字体度量 |
| 原生动画驱动 | 主线程 `CADisplayLink` | UI 线程 animator | 根视图 display link | `DwmFlush` 节拍线程 | GTK frame clock | `requestAnimationFrame` |
| 引擎（JS + 布局）线程 | 独立引擎线程 | 独立引擎线程 | 独立引擎线程 | 独立引擎线程 | 独立引擎线程 | 页面主线程（`LocalEngine`） |
| `nsh test --target` | 模拟器 | `--device`、`ANDROID_SERIAL`，否则 adb 第一台设备（v0.9.0） | 窗口 | 窗口 | 窗口（无显示器时 xvfb） | 无头 Chrome/Edge |
| `--fps` 读数 | 有 | 无 | 有（另有屏上监视器） | 有 | 有 | 无 |
| 截图 | `app.screenshot` | `app.screenshot` | `app.screenshot` | `app.screenshot` | `app.screenshot` | `app.screenshot` |
| 平台坑 | `docs/dev/pitfalls.md` "iOS, UIKit and Mac Catalyst" | "Android" | "macOS, AppKit" | "Windows, Win32" | "Linux, GTK" | "Web, browsers" |

位置：`docs/dev/architecture.md`（线程与提交路径）、`docs/dev/animation.md:229`、`docs/dev/linux.md:65`、`docs/dev/windows.md:87`、`docs/dev/web.md`、`website/docs/cli.md:102`、`:146`。

## 限制与 workaround

| # | 限制 | 影响 | workaround | 依据 |
|---|---|---|---|---|
| L1 | crates.io `nsh-platform-ios 0.4.0` 引用包外文件 `../../nsh-platform-macos/src/speech.rs` | v0.4.0 阶段 iOS 构建失败 | 历史方案（v0.4.0）：nsh crate 曾改用 git 仓库 tag；v0.9.0 已修复，`Cargo.toml:16–19` 改为直接使用 crates.io `"0.9.0"`（六 target 打包通过）；现为 `"0.12.0"`（T76） | `crates/nsh-platform-ios/src/lib.rs`（v0.4.0）；`Cargo.toml:16–19`；`docs/environment.md` |
| L2 | `nsh` 取 `adb devices` 第一台，无设备参数 | 本机连 10 台真机时会装到真机 | 独立 adb server：`ANDROID_ADB_SERVER_PORT=5039`、`adb --one-device none-usb start-server` | v0.4.0 `crates/nsh-cli/src/android.rs:447`；v0.9.0 已有 `--device` 与 `ANDROID_SERIAL`（`crates/nsh-cli/src/android.rs:1654–1658`，`nsh test` 经 `test_android.rs:42`） |
| L3 | `--fps` 只给每秒聚合值，无逐帧数据与 p99；android、web 无读数 | CI ⑧ 的 p95/p99/掉帧率不能直接取 | T11 另做逐帧采集（Android `dumpsys gfxinfo framestats`，web CDP Tracing） | `website/docs/cli.md:154`；`crates/nsh-engine/src/perf.rs:100`（120 帧窗口）、`:480`（fps 由首末帧间隔算出） |
| L4 | NSH 无独立合成线程 API；原生动画图在各平台主线程 / UI 线程的帧时钟上求值，与引擎线程（JS、布局）分离；web 二者同在页面主线程 | §9「动画在 compositor/render 线程」按「原生动画图，不经引擎线程」实现 | 动画只绑可绑定属性，不逐帧写 signal | `docs/dev/animation.md:229`；`docs/dev/architecture.md` |
| L5 | 真实平台测试中，平台每显示一帧，app 的手动时钟前进 1/60 s | 测试内时间按 60Hz 推进 | 帧耗时用平台帧时钟实测，不用 app 时钟 | `website/docs/testing-and-trace.md:704`（"On a real platform"） |
| L6 | Omarchy 为 QEMU 虚机，virtio GPU 无 3D，EGL 渲染器 llvmpipe（软件渲染），默认 74.99Hz | 帧预算在软件渲染下测 | 测前 `hyprctl eval` 设 60Hz；超预算记入本表，不改架构 | `docs/environment.md` |
| L7 | `Registry::register` 只按类型名导出，无别名 | 合并后原名不能在 Rust 注册表另行导出 | 原名用 TSX 别名导出（TASKS A5） | `crates/nsh-core/src/element/component.rs:1118` |
| L8 | TSX 无通用换主题 API | 主题切换器不能只写 TSX | Rust `set_tokens` 经本项目 `#[module]` 暴露 | v0.4.0 `ambient.rs:341`；v0.9.0 TSX 已有 `setTheme`（`crates/nsh-js/src/env.rs:333`） |
| L9 | iOS 测试代理按不到滚出视口的视图（横向列表中靠后的按钮） | 快照按页面按钮切页在 iOS 超时 | gallery 把当前页、主题存入 `nsh/storage`，快照用 `open(..., { storage })` 直接开到该页（`.snapshots/shoot.test.ts`） | 本项目实测，`perf/button.test.ts` 注释；v0.9.0 报错文案在 `crates/nsh-testing/src/agent.rs:2840` |
| L10 | 同一测试内多次 `open` 的应用持续到测试结束 | Linux 上前一页的模态窗口压在新窗口上，iOS 上新旧宿主冲突，步骤超时 | 每页一个测试 | `nsh/test` `open` 文档；本项目实测 |
| L11 | iOS 开发宿主偶发 30 s 步骤超时（紧接 macOS 宿主运行后出现，单独重跑 12/12 通过） | 快照或帧测单次失败 | 单独重跑；不加自动重试 | 本项目实测 2026-12-09 |
| L12 | wrangler 4.172 `pages project create` 转交 Workers 并失败 | 不能新建 Pages 项目 | 用 Workers 静态资源部署（`wrangler.jsonc` `assets.directory`） | wrangler 输出 |
| L13 | Omarchy 软件渲染下页面首帧可达数秒 | 默认 5 s `waitFor` 不够 | 快照等待首帧 30 s | 本项目实测 |
| L14 | Android `app.screenshot` 只截主窗口，原生模态（Dialog）在独立窗口 | 0181、0392 的 Android 快照不含对话框 | 对话框外观以其余五个 target 快照为准；Android 上由单测核对显示与关闭 | 本项目实测 |
| L15 | Android 模拟器长时间运行后 adb shell 无响应，`nsh test` 超时、`adb install` 失败 | 快照或帧测中断 | 结束 qemu 进程，按 `docs/environment.md` 命令重启模拟器 | 本项目实测 2026-12-09；12-12 同类现象见 L27、L32 |
| L16 | 同步 `#[module]` 函数（非 async）里调 `set_tokens`/`set_color_scheme` 会 panic：no reactive runtime | `Themes.follow` 首次应用主题 | 首次应用放进 `CallCx::start` 启动的任务里执行 | `crates/nsh-core/src/element/reactive.rs:170`（v0.9.0）；本项目实测 |
| L17 | 开发宿主日志只输出 `nsh*`、`js` 目标与 warn 以上，组件库 `ely::theme` 的 info 日志在 `nsh test`/`nsh run` 中不显示 | 无法从测试输出读应用内耗时日志 | Omarchy 跟随耗时改为端到端测量：脚本记录 `theme.name` 写入时间，测试记录颜色变化时刻（同机时钟）；应用的 `colorScheme()` 变化时 `App.tsx` 以 `js` 目标输出 `appearance` 与时刻，耗时取标题颜色变化与明暗变化中较晚者；明暗与 `omarchy-theme-color mode` 比对；对比度取标题颜色与页面背景（`tools/omarchy.py`） | `crates/nsh-platform-linux/src/dev.rs:45–47`（v0.9.0） |
| L18 | `nsh test` 的测试 VM 不能用 `process`（报 "process is available on desktop hosts"） | 测试内无法调用 `omarchy-theme-set` | `tools/omarchy.py` 在 shell 中切换主题，测试只等待并断言 | 本项目实测；v0.9.0 报错在 `crates/nsh-core/src/runtime/process.rs:369` |
| L19 | NSH 0.9.0 Rust 无头测试：系统时钟下 `drag_and_hold` 等步骤等应用空闲才返回，会等完正在跑的动画；手动时钟下步骤也会自行跑完原生动画 | 测不出 HoldButton 的「按住不足即松手」 | `start_on(Clock::manual(..))` 后 `pause_clock()`，只用 `run_for` 推进时钟（`crates/ely-ui/tests/ui/hold_button.rs`；`nsh-testing/src/headless/mod.rs` 文件头说明） |
| L20 | NSH 0.9.0 剪贴板写入改为 `set_clipboard_text`，返回 `ClipboardWrite`；iOS、Android、Linux 只报 `Requested`，不报是否写入 | CopyButton 在这三个平台无法确认写入成功 | 只在 `Failed` 时记 `ely::copy` 警告并不显示「已复制」；`Requested` 按已复制处理（`element/task.rs:419`） |
| L21 | NSH 0.9.0 `tree` 的 `onSelectedChange` 对按压与方向键同样上报，祖先视图收不到行内按下事件；`render_item` 内容外有内容宽度的 region 包装，无法撑满整行 | TreeSelect 按叶子行右侧空白处只移动光标，不选定 | 叶子内容自带 `on_press` 选定；Return 或双击（`onAction`）在整行生效 | `nsh-base/src/tree.rs:510`、`nsh-core/src/core/views.rs:1318`；本项目无头测试 |
| L22 | NSH 0.9.0 `nsh test --target web` 只用 `web-dev` profile（`--release` 不改），它继承 dev 的依赖调试信息；本库 web-dev 运行时 1.67 GB，其中调试段 1.5 GB，页面 60 s 内连不上测试宿主 | web 帧测与 web 交互测试无法打开画廊 | 帧测设 `CARGO_PROFILE_WEB_DEV_STRIP=debuginfo`，运行时 136 MB，3.5 s 打开；部署站点用 `web` profile（18 MB），不受影响 | `nsh-cli/src/rust_app.rs:4620`、`test_web.rs:34` |
| L23 | `omarchy-theme-set` 在主题文件就位后并行执行可见命令：`hyprctl reload`、重启终端与 btop、换壁纸与状态栏过渡（`OMARCHY_THEME_HEADLESS=1` 时跳过） | 切换期间画廊有 15–44 ms 的帧；同一测试设 `OMARCHY_THEME_HEADLESS=1` 时最大 7–10.8 ms，只补跑 `omarchy-theme-set-gnome`（gtk-theme、icon-theme）时最大 8.8–12.3 ms（2026-12-11，6 套暗色主题，软件渲染 L6） | 无应用侧 workaround：慢帧来自合成器重载与桌面重绘，不来自主题应用（解析与映射 0.18 ms/次）；第 10 项按默认 `omarchy-theme-set` 记录，超限如实列出 | `omarchy-theme-set` 第 512–620 行；本项目实测 |
| L24 | NSH Linux 宿主在应用明暗变化时设置 GTK 的 `gtk-application-prefer-dark-theme` 与 `gtk-interface-color-scheme`，并切换根视图的 `nsh-dark`/`nsh-light` 类；GTK 随之重算全部视图控件的样式 | Omarchy 明暗互切的那一帧 drain 17–45 ms，切换区间帧最大上界 29–54 ms；暗到暗切换 drain 0.6 ms，上界 9.8–12 ms（2026-12-11，三次 7 次切换，0001 页，软件渲染 L6）；`hyprctl reload` 同时把刷新率恢复为 75 Hz | 无应用侧 workaround：固定明暗可避开重算，但滚动条与宿主 GTK 浮层不再随主题明暗，违反对比度要求；第 10 项帧耗时如实记为未通过 | `nsh-platform-linux` `system.rs:625–663`；`perf/results/omarchy-themes.json` |
| L25 | NSH 0.9.0 受控 `selected_range` 只在同批值过期时丢弃；值与原生上报文本相同的批次不发 `InputValue`，`SetSelection` 照常执行 | 连续快速输入时，引擎回送的旧光标位置落在新按键之后，光标落后一键，字符错位（Windows 实测 `20261209` 显示 `2261-20-90`） | MaskedInput 不设 `selected_range`；六个平台设值时光标在末尾则保持在末尾 | `crates/nsh-core/src/core/mod.rs:8764`；`crates/nsh-platform-windows/src/mount.rs:513`；`crates/nsh-platform-android/java/com/longbridge/nsh/InputBox.java:1061` |
| L26 | NSH 0.9.0 macOS 测试代理未实现 `dragAndHold`、`drop` 与按住键（`nsh-testing/src/agent.rs` 默认实现报错，`nsh-platform-macos` 无覆盖；Linux、Windows、iOS、Android 有实现） | macOS 上 `perf/hold_button.test.ts` 报错，HoldButton 按住动画无帧数据 | 在 Windows、Linux、Android 上测 HoldButton 按住帧；macOS 报告列为未测项 |
| L27 | Android 35 模拟器连续运行约 6.7 小时后，包管理服务的 `PackageManagerInternal` 为空，`adb install` 报 `Broken pipe` 或 `NullPointerException`（`freeStorage`）；`adb reboot` 后模拟器进程退出 | 帧测装不上测试宿主，全部场景无结果 | 关闭模拟器后用原参数重新启动（`-no-snapshot-save -gpu host -no-audio -no-boot-anim`），装机恢复（2026-12-12 实测） |
| L28 | NSH 0.9.0 `max_length` 只收 `u32`、无清除入口（`Prop::MaxLength` 为 crate 私有）；web 把它写进 32 位 `maxlength`（`nsh.js` `fieldLimit`），`u32::MAX` 变成 -1，浏览器抛 `IndexSizeError`，引擎 trap | TextArea 与 AutoGrowInput 在 web 上加载即停止，后续调用报 `the engine trapped` | 无上限时不设 `max_length`：`when(limited)` 分两支建输入框，只在 `max > 0` 的一支设上限（a5a20548） |
| L29 | NSH 0.9.0 原生输入框换主题时整套重配：Windows `text_input::config` 把样式的任何变化当字体变化，丢弃 DirectWrite 文本格式与行高并重建；macOS `text_input::config` 每次新建字体（`make_font`），对字体列表中每个族调 `CTFontCopyVariationAxes`，不走字体缓存 | 字体列表带 PingFang SC 等 CJK 回退族时，含输入框的页面换主题一帧超 8.33 ms：macOS 0127 AddressForm 45 ms、2263 AlarmAcknowledge 15 ms；Windows 0136 KeyValueEditor 30 ms | 字体 token 只列随包字体（Doto、Inter、ELY Mono），中文交给系统级联回退（R13）：macOS 0127 降到 7.8 ms、2263 降到 6.9 ms；Windows 0136 降到 8.0 ms、0127 6.5 ms、1109 BillingAddressForm 6.2 ms | `crates/nsh-platform-windows/src/text_input.rs:2389`；`crates/nsh-platform-macos/src/text_input.rs:3719`；`crates/nsh-platform-apple/src/core_text.rs:110` |
| L30 | NSH 0.9.0 macOS 在主线程逐节点应用样式批次（Surface tick / drain），换主题时每个变色节点一个 mount item | 大页面换主题一帧 7–10 ms：1156 AdminConsole 每次 161 个 item，帧耗时 9.8–9.9 ms，reduce-motion 下 8.5–8.8 ms；全量首批 47 页中 13 页换主题一帧超 8.33 ms | `motion::restyle` 让换主题这一帧不跑状态过渡（17 ms 降到约 10 ms）；余下为 NSH 应用批次的成本，无应用层绕法，报告按页列为 macOS 未通过项 | `crates/nsh-platform-macos/src/surface.rs:1490` |
| L31 | NSH 0.9.0 Android 测试把宿主机由系统分配的端口 P 原样做 `adb reverse tcp:P tcp:P`，不查设备侧占用 | P 在模拟器内已被占用时该测试失败：`adb reverse … cannot bind listener: Address already in use`（2026-12-12 快照 0169，1 次 / 2640 页） | 单独重跑该页；端口随测试重选 | `crates/nsh-cli/src/test_android.rs:136–145` |
| L32 | Android Emulator 37.3.10（API 35，`-gpu host`，NVIDIA OpenGL 驱动 `nvoglv64` 32.0.16.1714）运行中冻结。第二次冻结的线程栈（cdb，相隔 5 s 两次采样相同）：gfxstream `RenderThread` 在 `nvoglv64` 内循环调用 `GetExitCodeThread`，驱动线程阻塞在 `wglDescribePixelFormat` → `NtUserWindowFromDC`，3 个 WHPX vCPU 线程在 MMIO 写入时等同一把锁 | 快照测试从冻结页起每页 120 s 超时，adb `shell` 无响应：19:36Z（0250，qemu CPU 为 0，`crashpad_handler.exe` 崩溃）、20:49Z（0506，qemu 约 5 核空转），均在启动后 1–1.3 小时（2026-12-12）；`-gpu` 在 37.3 只有 `host` 一种硬件模式（`-help-gpu`） | 重启前模拟器以普通窗口启动，连续运行 6.7 小时未冻结；前两次冻结均以最小化窗口启动。改用普通窗口后，22:10Z（启动后 1 小时 12 分）宿主 GPU 路径再停顿 71 s 以上，guest 看门狗杀掉 system_server（`Blocked in monitor ActivityManagerService`，surfaceflinger 无响应），之后 `am start` 报 `Can't find service: activity`，87 页连续失败；窗口状态不是原因。Android 默认快照改用 `-gpu swiftshader`（软件渲染）整套重拍，2640 页。SwiftShader 下渲染 ColorPicker（NSH `color_area` 与色相、透明度滑轨）时 qemu 进程直接退出，无崩溃记录、无事件日志（0260 两次、0698 一次）；用到它的 5 页（0260、0698、1123、1416、1504）改用 `-gpu host` 单拍。抽样比对两种渲染：0087 无差异，0001、1000 差异像素 0.008%、0.06%（抗锯齿），0344 Oscilloscope 1.2%（波形相位）。Android 帧测未完成，按用户 12-13 决定停止，列入 [!] | `cdb -pv` 线程栈；Windows 应用程序日志事件 1000；本项目实测 |
| L33 | NSH 0.9.0 Rust `video().poster(url)` 只发 `Poster(Some(url))`，没有「无海报」，空字符串也作为图像源交给平台 | iOS 上没有海报的 VideoPlayer 每次挂载记一条 `warn video poster failed: unsupported image source`（2026-12-13 iOS 快照日志）；画面与无海报相同 | 清除海报的 `bind_prop` 为 `pub(crate)`，无公开 API；按构建时的值决定是否调用 `poster` 会让该 prop 失去响应，未采用；保留警告 | `crates/nsh-core/src/element/host.rs:1986–1990`、`crates/nsh-platform-ios/src/mount.rs:4082`（v0.9.0）；本项目实测 |
| L34 | Omarchy 的 Hyprland 平铺测试窗口：工作区有两个测试窗口时各宽 941 px，只有一个时 1896×1031 | 并行拍的 Linux 快照尺寸不一，同一页落在窄、宽两种布局（12-13 前已发布的 Linux 快照两种混有） | Linux 快照只跑单任务，工作区不开其他窗口，统一 1896×1031；当时 `shoot --target linux` 拒绝 `--jobs` 大于 1，`publish` 遇同一目录尺寸不一即停（617a64fc） | `docs/snapshots.md`；TASKS A85 |
| L35 | crates.io 上发布的 `nsh-testing 0.9.0` 在 `src/screen.rs:3128` 仍对 `fn chain` 加了 `#[cfg(not(target_arch = "wasm32"))]`，但 `src/screen.rs:2789` 无条件调用 `self.chain(target)`（上游 git `v0.9.0` tag 已移除该 cfg） | 依赖 crates.io `"0.9.0"` 时，`nsh test --target web`（web dev 测试宿主）编译失败 `error[E0599]: &screen::Screen is not an iterator`；`nsh package --target web` 与其余五个 target 的打包/测试不受影响 | Web 截图重拍与懒加载 side module 实测改为直接驱动 `nsh package --target web` 产物（Playwright Chrome，390×844）；同时向 NSH 上游反馈 crates.io `nsh-testing 0.9.0` 打包差异 | `nsh-testing-0.9.0/src/screen.rs:2789,3128`；本项目 2026-12-14 实测 |

## 定稿核对（2026-12-12，NSH v0.9.0）

状态：「成立」= 限制仍在；「已解决」= NSH 或本项目已消除影响；「应用侧绕开」= NSH 限制仍在，本项目已避开；「未重核」= v0.9.0 下未能在源码、文档或实机中复核，沿用原结论。

| # | 状态 | 说明 |
|---|---|---|
| L1 | 已解决（NSH v0.9.0） | 针对 crates.io 0.4.0；2026-12-14 实测 crates.io `0.9.0` 在 windows、web、android、macos、ios-simulator、linux 六个 target 全部打包通过，项目根 `Cargo.toml` 已切回 crates.io `"0.9.0"` |
| L2 | 已解决（NSH v0.9.0） | `nsh test` 支持 `--device` 与 `ANDROID_SERIAL`（`android.rs:1654–1658`）。本项目仍用 5039 端口的独立 adb server；只换端口挡不住 USB 真机，隔离靠 `scripts/android_wsl.sh` 的命名空间、`scripts/mac_ui.sh` 的 `ADB_USB=0`，`perf.py` 与 `mac_ui.sh` 另查设备列表 |
| L3 | 成立 | `nsh-engine/src/perf.rs` 仍为 120 帧窗口、每秒一行、无逐帧数据与 p99；由此产生 T64 reviewer 第 3 轮 FAIL（`docs/perf-report.md`） |
| L4 | 成立 | `docs/dev/animation.md:229`：动画图在 UI 线程运行，不跑应用代码 |
| L5 | 成立 | `testing-and-trace.md:704` |
| L6 | 成立 | Omarchy 帧测（b17a23cd）与 T65（02a60ae3）均在 llvmpipe 下 |
| L7 | 成立 | `component.rs:1118` 仍只有类型参数；别名 44 个经 TSX 导出（`ely/aliases*.tsx`） |
| L8 | 已解决（NSH v0.9.0） | TSX 有 `setTheme`（`nsh-js/src/env.rs:333`）。本项目保留 Rust `set_tokens`（Omarchy 映射与回退在 Rust 侧） |
| L9 | 成立 | v0.9.0 仍报 `did not come into view`（`nsh-testing/src/agent.rs:2840`）；`docs/perf.md`「限制」记 iOS 同样现象，workaround 沿用 |
| L10 | 未重核 | 每页一个测试的做法沿用（快照、帧测） |
| L11 | 未重核 | v0.9.0 下 iOS 帧测未进行（用户 12-13 停测） |
| L12 | 未重核 | 非 NSH 限制；站点仍以 Workers 静态资源部署（`wrangler.jsonc`） |
| L13 | 成立 | 随 L6 |
| L14 | 未重核 | v0.9.0 Android 测试代理截图取 `NshView`（`nsh-platform-android/src/agent.rs:625`），原生模态是否入图未重拍核对 |
| L15 | 成立 | 12-12 Android 模拟器同类故障见 L27、L32 |
| L16 | 成立 | `reactive.rs:170` 仍 panic；workaround 在 `Themes.follow`（c491e213，T14） |
| L17 | 成立 | `nsh-platform-linux/src/dev.rs:45–47`；T65 按端到端测量（`tools/omarchy.py`） |
| L18 | 成立 | `nsh-core/src/runtime/process.rs:369`；T65 沿用 shell 切换 |
| L19 | 成立 | HoldButton 测试用手动时钟（`crates/ely-ui/tests/ui/hold_button.rs`） |
| L20 | 成立 | `set_clipboard_text`（`ambient.rs:858`）、`ClipboardWrite`（`task.rs:419`） |
| L21 | 应用侧绕开；NSH 0.11 已提供 `onItemPress`（#6479），本库尚未改用 | 叶子行自带 `on_press`（3b9d853b）；文件夹行不另设 `on_press`（659b858b） |
| L22 | 应用侧绕开 | `perf.py` 设 `CARGO_PROFILE_WEB_DEV_STRIP=debuginfo`（d548a350）；web 帧测结果仍为 12-11 的 21 个场景 |
| L23 | 成立 | 无应用侧 workaround；第 10 项帧耗时未通过 |
| L24 | 成立 | 同上 |
| L25 | 应用侧绕开 | MaskedInput 不设 `selected_range`（659b858b） |
| L26 | 成立 | v0.9.0 `nsh-testing/src/agent.rs:1651` 默认实现报错，`nsh-platform-macos` 无覆盖；macOS 帧测 0009 HoldButton 记为错误 |
| L27 | 成立 | 重启模拟器恢复，无根因 |
| L28 | 应用侧绕开 | 无上限时不设 `max_length`（a5a20548） |
| L29 | 应用侧绕开 | 字体 token 只列随包字体（4831f4e5；Windows 结果 010c95b2）。Windows 帧测 json 早于此修复，未重测 |
| L30 | 成立 | 无应用层绕法；macOS 换主题场景未过项见 `docs/perf-report.md` |
| L31 | 模拟器上已由 NSH 0.11 解决（#7325，`emulator-*` 走 10.0.2.2，不再 `adb reverse`）；真机仍成立 | `nsh-cli/src/android/dev_route.rs:20,47`（v0.11.0）；单页重跑 |
| L32 | 成立 | Android 快照改用 `-gpu swiftshader`（409a1b7b），ColorPicker 5 页用 `-gpu host`（a244a020）；Android 帧测未完成，列入 [!] |
| L33 | 成立 | 警告保留，画面无影响 |
| L34 | 不再适用（2026-12-25） | Linux 快照改在 WSL 的 Xvfb 上拍，窗口固定 1896×1031，每组一个显示器，可 `--jobs` 并行（T73.4） |
| L35 | 上游已修复（crates.io `0.10.0` 起移除该 cfg）；`nsh test --target web` 未复测，网页截图仍用下述方法 | `nsh package --target web` 正常，仅 `nsh test --target web` 受影响；Web 20 主题重拍与懒加载测试直接跑在打包后的 WASM 产物上 |
