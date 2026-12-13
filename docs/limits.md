# NSH 备忘与限制

项目现用 NSH v0.9.0（A25）。L1–L18 与 API 表的源码行号写于 v0.4.0 checkout，升级后未逐行重核；新条目以 v0.9.0 checkout（本地 `.ref/nsh`）为准。v0.9.0 的改名：`virtual_list` → `list`，`KeyOptions` 增字段（用 `..KeyOptions::default()`），测试 `Headless::drag` 增 `DragOptions` 参数，帧率日志 target `nsh::perf` → `nsh::fps`。文档页指 `website/docs/*.md`、`docs/dev/*.md`。

## 本项目用到的 API

### 组件与导出

| API | 用途 | 位置 |
|---|---|---|
| `#[native_module("spec")]` | crate 的 UI 集合，TSX 用 `import … from "spec"` | `crates/nsh-macros/src/lib.rs:1659`；`website/docs/rust.md` |
| `#[component]` | Rust 组件 | `crates/nsh-macros/src/lib.rs:1462`；`docs/dev/components.md` |
| `#[derive(Props)]` / `Prop<T>` | 组件 props，TS 声明自动生成 | `crates/nsh-macros/src/lib.rs:406` |
| `#[derive(PropEnum)]` | Variant / Size 枚举 | `crates/nsh-macros/src/lib.rs:928` |
| `#[derive(Event)]` | 组件事件，载荷为单个对象 | `crates/nsh-macros/src/lib.rs:1053` |
| `Registry::register::<C>()` | 按类型名导出组件，无别名参数 | `crates/nsh-core/src/element/component.rs:745` |
| `Registry::merged(&[Registry])` | 宿主眼中各 UI set 组件的合集，不是独立模块；不同 set 可共用导出名（从不同 specifier 导入），两个 set 注册同一组件或同名类型时 panic | `crates/nsh-core/src/element/component.rs:909-930` |
| nsh.json `"rust": [..]` | 多 crate，每个 crate 一个 specifier；crate 间用 Cargo path 依赖共享代码，只有列出的 crate 导出到 TSX | `website/docs/rust.md` "Several crates" |
| `registry.assets(assets!())`、`asset!("fonts/x.ttf")` | 随 crate 打包字体等资源 | `website/docs/fonts.md` "Shipping a font" |

### 主题与外观

| API | 用途 | 位置 |
|---|---|---|
| nsh.json `"theme"` | shadcn `cssVars` 文件（`theme`/`light`/`dark`），覆盖默认 `neutral`；自定义名即 app token | `website/docs/rust.md` "Theme" |
| `nsh_base::theme()` | Rust 读主题，`theme().color("x")`、`theme().number("x")` | `crates/nsh-base/src/theme.rs:64` |
| `token("x")` | TSX 读 token | `website/docs/tailwind.md` "Theme tokens" |
| `set_tokens(tokens)` | 运行时换整套 token，读过 token 的绑定原生更新；TSX 读到新 token（`crates/nsh-js/src/env.rs:133`） | `crates/nsh-core/src/element/ambient.rs:341` |
| TSX 换主题 | v0.4.0 无 TSX 通用 `setTheme`/`setTokens`（`setTheme` 只有 `Scrollbar.setTheme`，嵌入宿主有 `setThemeOverrides`）；换主题走 Rust `set_tokens`，由本项目 crate 的 `#[module]` 函数暴露给 TSX | 源码搜索 `setTheme` |
| TSX `setColorScheme("light"\|"dark"\|"system")` | 只换明暗，不换 token | `crates/nsh-js/src/env.rs:287` |
| `tokens()` | 当前 token，读即订阅 | `crates/nsh-core/src/element/ambient.rs:329` |
| `dark()` / TSX `colorScheme()` | 当前明暗，跟随系统或 app 设定 | `crates/nsh-core/src/element/ambient.rs:216` |
| `set_color_scheme(Appearance)` | app 指定明暗 | `crates/nsh-core/src/element/ambient.rs:791` |
| `AdaptiveColor` | 一明一暗两值，原生跟随 | `crates/nsh-core/src/element/style.rs:70` |

### 动画

| API | 用途 | 位置 |
|---|---|---|
| `animated_value(v)` | 原生动画值，`.timing` / `.spring` / `.decay` | `crates/nsh-core/src/element/ambient.rs:1031`；`crates/nsh-core/src/element/animated.rs:828` |
| `motion()` | keyframes / motion | `crates/nsh-core/src/element/ambient.rs:1038` |
| `animate_layout` | 布局动画（本项目禁用于动画期间） | `crates/nsh-core/src/element/ambient.rs:431` |
| `reduce_motion()` | 系统减少动态效果 | `crates/nsh-core/src/element/ambient.rs:233` |
| 可绑定属性 | opacity、backgroundColor、borderColor、文本 color、translate/rotate/scale、transform 步、sticky 偏移、原生组件自有 prop | `docs/dev/animation.md:35` |
| `request_animation_frame`、`next_frame` | 帧回调（逐帧写 signal 属本项目禁用项） | `crates/nsh-core/src/element/ambient.rs:892`、`:969` |

### 环境与自适应

| API | 用途 | 位置 |
|---|---|---|
| `is_desktop()` | NSH 唯一的桌面定义（桌面 OS 或桌面 idiom 的 web） | `crates/nsh-core/src/element/ambient.rs:321` |
| `idiom()` | 设备类别 | `crates/nsh-core/src/element/ambient.rs:305` |
| `window()`、`safe_area()`、`pixel_ratio()`、`font_scale()`、`screen_reader()`、`os()` | 尺寸、安全区、像素比、字号、读屏、系统 | `crates/nsh-core/src/element/ambient.rs:194-297` |
| `announce_for_accessibility` | 读屏播报 | `crates/nsh-core/src/element/ambient.rs:440` |
| `Accessible::label` / `role` / 状态 | 读屏名称、角色（`AccessibilityRole`）、状态 | `crates/nsh-core/src/element/builder.rs:1212-1245` |
| `focusable(bool)` | 焦点停靠 | `crates/nsh-core/src/element/builder.rs:1761` |
| `on_key(..)` / `on_key_with(..)` | owner 存活期间的快捷键（TS `keymap.bind`），只在桌面触发；不限于聚焦，需聚焦才处理时由组件按 `on_focus`/`on_blur` 自行判定 | `crates/nsh-core/src/element/ambient.rs:1086-1107` |
| `on_focus` / `on_blur` | 焦点进出 | `crates/nsh-core/src/element/builder.rs:1430`、`:1438` |
| `on_key_press` | 文本输入的按键 | `crates/nsh-core/src/element/host.rs:854` |

### 列表与基础组件

| API | 用途 | 位置 |
|---|---|---|
| `list(count, row)`（0.4 为 `virtual_list`） | 虚拟化长列表 | `crates/nsh-core/src/element/virtual_list.rs:242`（v0.9.0）；`docs/dev/scrolling-and-lists.md` |
| `nsh_base` DataTable | 双向虚拟化表格 | `crates/nsh-base/src/lib.rs:432`；`docs/dev/data-table.md` |
| `nsh_base` 其余组件 | Button、Dialog、Slider、Select、Tabs、Tree、Command、Editor 等无样式组件 | `crates/nsh-base/src/`；根 `AGENTS.md` "Layout" |

### 测试与性能

| API | 用途 | 位置 |
|---|---|---|
| `nsh test [--target X]` | headless 或真实平台跑 `*.test.tsx` | `website/docs/cli.md`；`website/docs/testing-and-trace.md` |
| `app.screenshot(path)` | 真实平台窗口截图（headless 不绘制） | `website/docs/testing-and-trace.md` "On a real platform" |
| `nsh_testing::Headless` | Rust 侧 headless 驱动 | `crates/nsh-testing/src/headless/mod.rs:259` |
| `--trace` | 每次 commit 的 mount item 与耗时 | `website/docs/testing-and-trace.md` |
| `--fps` | 每秒一行：帧率、帧各阶段耗时、commit、CPU、内存 | `website/docs/cli.md` `nsh test` 表；`website/docs/performance.md` |
| Omarchy 文件监听 | NSH 无文件监听 API；NSH 工作区依赖 `notify = "8.2"`，本项目同用 | 根 `Cargo.toml:51` |

## 六 target 差异

| 项 | ios | android | macos | windows | linux | web |
|---|---|---|---|---|---|---|
| 视图 | UIKit | Android views | AppKit `NSView` + Core Animation | Win32，Direct2D 绘制单个 swap chain | GTK 4，GSK | DOM |
| 文本排版 | CoreText | StaticLayout | CoreText | DirectWrite | Pango | 浏览器字体度量 |
| 原生动画驱动 | 主线程 `CADisplayLink` | UI 线程 animator | 根视图 display link | `DwmFlush` 节拍线程 | GTK frame clock | `requestAnimationFrame` |
| 引擎（JS + 布局）线程 | 独立引擎线程 | 独立引擎线程 | 独立引擎线程 | 独立引擎线程 | 独立引擎线程 | 页面主线程（`LocalEngine`） |
| `nsh test --target` | 模拟器 | adb 第一台设备 | 窗口 | 窗口 | 窗口（无显示器时 xvfb） | 无头 Chrome/Edge |
| `--fps` 读数 | 有 | 无 | 有（另有屏上监视器） | 有 | 有 | 无 |
| 截图 | `app.screenshot` | `app.screenshot` | `app.screenshot` | `app.screenshot` | `app.screenshot` | `app.screenshot` |
| 平台坑 | `docs/dev/pitfalls.md` "iOS, UIKit and Mac Catalyst" | "Android" | "macOS, AppKit" | "Windows, Win32" | "Linux, GTK" | "Web, browsers" |

位置：`docs/dev/architecture.md`（线程与提交路径）、`docs/dev/animation.md:42`、`docs/dev/linux.md:65`、`docs/dev/windows.md:87`、`docs/dev/web.md`、`website/docs/cli.md:102`、`:146`。

## 限制与 workaround

| # | 限制 | 影响 | workaround | 依据 |
|---|---|---|---|---|
| L1 | crates.io `nsh-platform-ios 0.4.0` 引用包外文件 `../../nsh-platform-macos/src/speech.rs` | iOS 构建失败 | nsh crate 全部用 `git = "https://github.com/longbridge/nsh", tag = "v0.4.0"` | `crates/nsh-platform-ios/src/lib.rs:45`；`docs/environment.md` |
| L2 | `nsh` 取 `adb devices` 第一台，无设备参数 | 本机连 10 台真机时会装到真机 | 独立 adb server：`ANDROID_ADB_SERVER_PORT=5039`、`adb --one-device none-usb start-server` | `crates/nsh-cli/src/android.rs:447` |
| L3 | `--fps` 只给每秒聚合值，无逐帧数据与 p99；android、web 无读数 | CI ⑧ 的 p95/p99/掉帧率不能直接取 | T11 另做逐帧采集（Android `dumpsys gfxinfo framestats`，web CDP Tracing） | `website/docs/cli.md:146` |
| L4 | NSH 无独立合成线程 API；原生动画图在各平台主线程 / UI 线程的帧时钟上求值，与引擎线程（JS、布局）分离；web 二者同在页面主线程 | §9「动画在 compositor/render 线程」按「原生动画图，不经引擎线程」实现 | 动画只绑可绑定属性，不逐帧写 signal | `docs/dev/animation.md:42`；`docs/dev/architecture.md` |
| L5 | 真实平台测试中，平台每显示一帧，app 的手动时钟前进 1/60 s | 测试内时间按 60Hz 推进 | 帧耗时用平台帧时钟实测，不用 app 时钟 | `website/docs/testing-and-trace.md` "On a real platform" |
| L6 | Omarchy 为 QEMU 虚机，virtio GPU 无 3D，EGL 渲染器 llvmpipe（软件渲染），默认 74.99Hz | 帧预算在软件渲染下测 | 测前 `hyprctl eval` 设 60Hz；超预算记入本表，不改架构 | `docs/environment.md` |
| L7 | `Registry::register` 只按类型名导出，无别名 | 合并后原名不能在 Rust 注册表另行导出 | 原名用 TSX 别名导出（TASKS A5） | `crates/nsh-core/src/element/component.rs:745` |
| L8 | TSX 无通用换主题 API | 主题切换器不能只写 TSX | Rust `set_tokens` 经本项目 `#[module]` 暴露 | `crates/nsh-core/src/element/ambient.rs:341` |
| L9 | iOS 测试代理按不到滚出视口的视图（横向列表中靠后的按钮） | 快照按页面按钮切页在 iOS 超时 | gallery 把当前页、主题存入 `nsh/storage`，快照用 `open(..., { storage })` 直接开到该页（`.snapshots/shoot.test.ts`） | 本项目实测，`perf/button.test.ts` 注释 |
| L10 | 同一测试内多次 `open` 的应用持续到测试结束 | Linux 上前一页的模态窗口压在新窗口上，iOS 上新旧宿主冲突，步骤超时 | 每页一个测试 | `nsh/test` `open` 文档；本项目实测 |
| L11 | iOS 开发宿主偶发 30 s 步骤超时（紧接 macOS 宿主运行后出现，单独重跑 12/12 通过） | 快照或帧测单次失败 | 单独重跑；不加自动重试 | 本项目实测 2026-12-09 |
| L12 | wrangler 4.172 `pages project create` 转交 Workers 并失败 | 不能新建 Pages 项目 | 用 Workers 静态资源部署（`wrangler.jsonc` `assets.directory`） | wrangler 输出 |
| L13 | Omarchy 软件渲染下页面首帧可达数秒 | 默认 5 s `waitFor` 不够 | 快照等待首帧 30 s | 本项目实测 |
| L14 | Android `app.screenshot` 只截主窗口，原生模态（Dialog）在独立窗口 | 0181、0392 的 Android 快照不含对话框 | 对话框外观以其余五个 target 快照为准；Android 上由单测核对显示与关闭 | 本项目实测 |
| L15 | Android 模拟器长时间运行后 adb shell 无响应，`nsh test` 超时、`adb install` 失败 | 快照或帧测中断 | 结束 qemu 进程，按 `docs/environment.md` 命令重启模拟器 | 本项目实测 2026-12-09 |
| L16 | 同步 `#[module]` 函数（非 async）里调 `set_tokens`/`set_color_scheme` 会 panic：no reactive runtime | `Themes.follow` 首次应用主题 | 首次应用放进 `CallCx::start` 启动的任务里执行 | `nsh-core` `element/reactive.rs:164`；本项目实测 |
| L17 | 开发宿主日志只输出 `nsh*`、`js` 目标与 warn 以上，组件库 `ely::theme` 的 info 日志在 `nsh test`/`nsh run` 中不显示 | 无法从测试输出读应用内耗时日志 | Omarchy 跟随耗时改为端到端测量：脚本记录 `theme.name` 写入时间，测试记录颜色变化时刻（同机时钟）；应用的 `colorScheme()` 变化时 `App.tsx` 以 `js` 目标输出 `appearance` 与时刻，耗时取标题颜色变化与明暗变化中较晚者；明暗与 `omarchy-theme-color mode` 比对；对比度取标题颜色与页面背景（`tools/omarchy.py`） | `nsh-platform-linux` `dev.rs:39` |
| L18 | `nsh test` 的测试 VM 不能用 `process`（报 "process is available on desktop hosts"） | 测试内无法调用 `omarchy-theme-set` | `tools/omarchy.py` 在 shell 中切换主题，测试只等待并断言 | 本项目实测 |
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
