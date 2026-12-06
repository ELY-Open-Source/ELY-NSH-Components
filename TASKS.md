# TASKS

PRD：`PRD.md`（同目录）。续跑以本文件为准。只有 lead 改本文件。
状态：`[ ]` 待做 · `[>]` 进行中 · `[x]` 完成 · `[!]` 未过（条目下写明问题）· `[~]` 因依赖未过而跳过。
流程（2026-12-06 起，lead 模式）：writer 出文案 → dev 在自己的 worktree 实现，verify 通过后 commit → reviewer 按 REVIEW.md 审（≤ 3 轮）→ lead 合入 main，跑 verify，标 `[x]`，push。完成的唯一证据是 verify 通过。

## 度量：基线与目标（验收十项）

| # | 项 | 基线（2026-12-06，main `2bafabd`） | 目标 |
| --- | --- | --- | --- |
| 1 | manifest 条目；名称差集 | 233；差 2407 | 2640；0 |
| 2 | 0361–2640 依赖非基础底层控件数 | 0（组合组件 0 个） | 0 |
| 3 | 相似度 > 80% 未合并的组件对 | 0（233 个内） | 0 |
| 4 | 有 demo、单测、六 target 快照的组件 | demo+单测 233；快照 0 | 2640 |
| 5 | 全主题快照；对比度失败数 | 未跑 | 2640 × 全主题；0 |
| 6 | 交互组件 role、label、键盘、触控 ≥ 44pt | 未跑整体检查 | 失败 0 |
| 7 | 帧时间（A24、A31：60Hz 设备按 8.33ms 预算） | 闸门五组件：windows、macos、ios 模拟器、android、web 已测；linux、omarchy 未测 | 全部 target 通过 |
| 8 | 十万行 DataTable、VirtualList 快速滚动 | DataTable 已测（web 除外，A34） | 满足 #7 |
| 9 | props > 8 的组件数；外观布尔数 | 0；0（233 个内） | 0；0 |
| 10 | Omarchy 切 ≥ 5 套官方主题，≤ 500ms，p95 ≤ 8.33ms | 未测 | 全部通过 |

verify：未建（V0.1）。

## 决定（lead 取推荐选项，2026-12-06）

- D1 接手时工作区有未提交的 T5.20–T5.24 半成品（A70–A73 记到第 3 轮，T5.24 无记录）。已原样存为分支 `wip/T5.20-T5.24`（`372bd96`），main 不含。T5.20–T5.24 由同一个 dev 从该分支按条取用，逐条过审。
- D2 旧流程留下的 `[!]`（T1.7、T2.7、T2.10、T4.3、T5.02–T5.19 中 15 条）代码已在 main。每条配一条修复任务 R*：修完条目下的未解决项，复审“终审后已修、未复审”的改动。R* 过审合并后，原条目改 `[x]`。R* 未过：原条目与 R* 都保持 `[!]`。
- D3 T6 依赖全部 T5.20–T5.32、V0.2、R2；不依赖 R5.*（R5.* 修内部行为，不改组件名）。R5.* 改了公开 props 时，lead 在合并后通知在途的 T6 dev。
- D4 闸门：windows、macos、ios 模拟器、android、web 已按 A31 测过；A32、A34 按用户决定 A35 绕过。linux、omarchy 未测，现在补测（G1），不阻塞其余条目。G1 发现 NSH 在自绘、动画、手势上的缺口或达不到预算时，停下报告。
- D5 并行：现在每个组件任务都改 `lib.rs`、`copy.rs`、`style/mod.rs`、`manifest.json`、`catalog.ts`，五个 dev 并行必然冲突。V0.2 先把注册、文案、manifest、catalog 改成按任务分片或生成，之后每条任务只改自己的文件。
- D6 A35 仍有效：开发期 verify 只含编译、lint、单元测试、headless 运行与机械规则；设备测量、截图、基准在 §8。
- D7 手机测试：Android 用本机模拟器，iOS 用 Mac 上的模拟器；真机不测（用户 2026-12-06）。
- D8 远程主机凭据只随任务说明发给需要的 dev，不入库、不写日志。
- D9 T9.2 官网与 T9.3 部署提前到 V0.2 之后并行做（文件互不相交），T9.4 在组件全部完成后刷新内容并重新部署。

需要用户提供：无（GitHub、wrangler 已登录，SSH 凭据已给）。

## 假设与事实（查不到的取 recommended option）

- A1 NSH 0.4.x = v0.4.0（GitHub release 2026-11-04，0.4 系列唯一版本）。文档：`https://nsh.dev/versions/v0.4.0/docs`。源码：`longbridge/nsh` tag `v0.4.0`。
- A2 `PRD 同目录` = 仓库根目录；`PRD.md` 为用户目标原文。
- A3 iOS、macOS 在远程 Mac mini 的仓库克隆中构建；linux 在远程 Omarchy 主机的仓库克隆中构建。主机地址与凭据不入库，本地 SSH 配置在 `.tools/ssh/`（已忽略）。
- A4 测试设备（2026-12-05 实测）：
  - iPhone 17 Pro Max（ProMotion 120Hz）：经 Mac mini 配对可用。
  - Pixel 8 Pro（120Hz LTPO，旗舰机）：adb 已授权。其余 9 台 Android 设备未授权或处于 recovery。无 120Hz 中端 Android 机。
  - Windows 本机：显示器最高 60Hz（5120×2160@60，EnumDisplaySettings 实测）。
  - Mac mini（Apple M4，macOS 27.2.1）：DELL U4021QW，60Hz。
  - Omarchy 主机：QEMU 虚拟机（Virtio GPU），虚拟显示 1280×800@75Hz，可选模式最高 75Hz；Omarchy 内核 7.2.15，Hyprland，GTK 4.24.1，glibc 2.44，当前主题 Tokyo Night。
- A5 manifest 的“领域”取清单中的领域名（如 `金融交易`）。
- A6 “结构相似度”的定义与检查工具在 T2.7 落地（§5 之前）；§5、§6 每条按其结果合并 Variant。
- A7 WSL（本机）：Ubuntu 26.04.1，glibc 2.43，sudo 需要密码，未装 GTK4 开发包。
- A8 运行时换主题：`nsh_core::element::set_tokens(theme.into())`（源码 `crates/nsh-core/src/element/ambient.rs:341`），主题由 `nsh_base::Theme::from_json` 解析 cssVars；读取 token 的绑定原生更新，不重建组件树。
- A9 UI 线程拖拽：`.pan_values(x, y)`（源码 `crates/nsh-core/src/element/builder.rs:1591`）+ `interpolate`（默认 clamp）/ `diff_clamp`；松手用 `on_pan_end` 的速度起 spring 到档位。
- A10 iOS 真机：Mac mini 有 Apple Development 证书与包含该 iPhone 的通配开发描述文件；用 `nsh package --target ios --sign --profile` 安装。`nsh test --target ios` 只跑模拟器（60Hz）。
- A11 工具安装：PRD 允许安装所需工具。nsh CLI 装到各主机仓库的 `.tools/nsh`（`NSH_VERSION=v0.4.0`）。系统级依赖视为工具链。
- A12 测量：NSH `--fps` 只支持 linux/macos/windows/ios，每秒一行 mean/p50/p95/max，无 p99。p99 与掉帧率取平台工具的逐帧数据：Android `dumpsys gfxinfo framestats`，web Chrome trace（CDP），Windows PresentMon，iOS `xctrace`。
- A13 Omarchy（主机源码 `/usr/share/omarchy/bin/` 实测）：当前主题目录 `~/.local/state/omarchy/current/theme`（含 `colors.toml`），名称 `~/.local/state/omarchy/current/theme.name`（`omarchy-theme-current` 读取），代际 `~/.local/state/omarchy/current/theme.generation`；`omarchy-theme-color --all` 输出解析后的 `key<TAB>value`；模式优先级：`mode` 键 → `theme_type` → `light.mode` 文件 → 背景亮度 → dark；官方主题在 `$OMARCHY_PATH/themes`（24 套，含 light：catppuccin-latte、flexoki-light、white）；hooks 目录含 `theme-set.d/`。切换顺序（`omarchy-theme-set` 第 495–506 行）：`mv next-theme current/theme`，再写 `theme.generation`，最后写 `theme.name`；监听 `current/` 目录上 `theme.name` 的写入完成即为切换完成信号。
- A14 Rust：nsh-core 0.4.0 需要比 1.95 新的 Rust（`isolate_lowest_one`）；项目固定 1.99.0（实测通过）。
- A15 已验证管线（probe 应用，2026-12-05）：windows（Win32 窗口测试通过）、web（wasm 10.0 MB / brotli 2.5 MB）、android（APK 含 arm64-v8a、armeabi-v7a）、macos（Mac mini 上 AppKit 窗口测试通过）、linux（Omarchy 主机 Hyprland 上 GTK 窗口测试通过，需 webkitgtk-6.0；Mesa 报告 `failed to create dri2 screen`）。
- A16 远程主机经网关只接受密码认证，公钥被拒；凭据只在会话进程内存中使用，不落盘、不入库。
- A17 advisor：(a) 审查请求在 worker 卡住后重发，已回复，判断见 A27。
- A18 尺寸是独立的 `size` 属性（共享 `Size` 枚举：Default、Small、Large）；除尺寸外的外观只由组件自身的 Variant 枚举控制。
- A19 档位吸附：数值类控件 `step` 默认 1（值单位），拖拽时磁性档位、松手吸附到最近档位；`step = 0` 为连续。
- A20 键盘焦点：NSH v0.4.0 的 Tab 与 `focus()` 只在 macOS 与 web 把焦点交给 `focusable` 视图；Windows 上 Tab 只在文本框之间移动（文档 L3704、L20934）。键盘测试放在 `describe("keyboard")`，在 headless、macos、web 运行；windows、linux、ios、android 运行 `--filter pointer`。 验收 #6 的“键盘操作”按 NSH v0.4.0 给视图键盘焦点的平台判定（macOS、web；Windows 上 `Command::Focus` 只给文本框，非输入组件不能 Tab 到达，NSH 文档 docs/dev/windows.md 列为未实现）；不在本库绕过（不把非输入组件伪装为文本框、不在应用级键表抢方向键），作为 NSH 缺口在验收表中单列并向上游报告。reviewer 以本条为常设范围，不因 Windows 非输入组件无 Tab 焦点逐条打回。 三套 Tab 停靠规则（T5.10 第 2 轮，advisor (b)）：macOS 要求 `focus_stop`、`can_target`（读视图自身的 `pointer_events`）且无隐藏祖先（`nsh-platform-macos/src/input.rs:802–814`、`view.rs:1516–1524`）；web 只看 `focus_stop`；headless 驱动看 `focus_stop` 与可见，不看 pointer events（`nsh-testing/src/screen.rs:1804–1824`），所以 headless 测试证明不了 macOS 的停靠，由 §8 的 macOS 键盘运行证明。按意图隐藏的控件因此把透明和 `PointerEvents::None` 放在包裹视图上，控件自身保持 Auto（`headless::intent::concealed`）。
- A21 Windows 目标的 `app.screenshot()` 不含对话框层；对话框的真实渲染在 web 目标（headless Chrome）检查。本机是用户的工作机：不做系统截屏；会抢前台的 Windows 窗口测试只在本机 20 分钟以上无输入时跑。
- A22 props 计数口径：`#[derive(Props)]` 结构体的字段数（含 `children`），事件不计（NSH 把 Props 与 Event 分开派生）。#9 检查器按此实现。
- A23 文案范围：demo、gallery 的标签与无障碍 label 是用户可见文案，走 writer；生成的演示数据（数字、代号）不是文案；规范文档的说明性段落由 writer 写，数值表格与代码由主 agent 写。
- A24 帧率口径（advisor (b) 判断后重写）：帧时间 = 每帧主线程（UI 线程）耗时。判定量只有一个：超过 8.33ms 的帧占比 < 1%；它成立，则 p95 ≤ 8.33ms、超 11ms 的帧 ≤ 1%、60Hz 下超一个刷新周期的帧 < 1% 都成立。p95、p99、掉帧率只作描述。`--fps` 源（macOS、Linux、Windows、iOS）：每行的 frame、gap 来自最近 120 个有变化的帧的滑动窗口（nsh-engine perf.rs `CAPACITY`，分位数按 `Stat::of` 的 nearest-rank）；fps 是最近 1 秒的帧数减一除以“这一秒第一帧到此刻”的时长，是速率不是帧数。Windows、Linux、iOS 在帧回调里每满 1 秒记一行，macOS 由 500ms 定时器每两次记一行：两行相隔不少于 1 秒，其间刷新不超过刷新率 + 3 次。测量范围 = start 后第一行的前 1 秒到 end 后第一行，含预滚最后不到 1 秒的帧。帧数下界：更早已有帧时窗口里有这一秒之前的帧，这一秒的第一帧最晚在窗口最长间隔处，每行帧数 ≥ 1 + (fps − 0.5) × (1 − 窗口最长间隔)，封顶 120；各行的秒互不重叠，求和。帧数上界：第一行 fps + 1.5，其后每行刷新率 + 3。超限：打印到 0.01ms，≤ 8.32 未超，8.33 可能超，≥ 8.34 确定超。每行窗口超限帧数上界：max 未超 0，p95 未超 6，p50 未超 60，否则 120，各行求和（窗口重叠只会重复计）。下界只取 120 帧全在测量范围内的窗口（范围内累计帧数下界 ≥ 120 之后的行）：p50 确定超 61，p95 确定超 7，只有 max 确定超 1，取最大。覆盖（收到 end 后第一行，且刷新率 + 3 ≤ 120）且上界 ÷ 帧数下界 < 1% 判通过；下界 ÷ 帧数上界 ≥ 1% 判不通过；其余判“无法判定”，不记通过。120Hz 下覆盖不成立。fps 高于刷新率 + 1 说明刷新率读错，报错，用 `--hz` 给出。冷启动帧不计：start 标记前先把同样的步骤跑一遍（预滚），让窗口只含场景帧。分辨率：60Hz 连续出帧时一个尖峰进两行，按 12 帧计，空闲多时进更多行；场景要超过 1200 帧才能在一个尖峰下判过；尖峰反复出现时判“无法判定”，只有这种格子才上逐帧源。表头：帧数列是下界–上界，p95 列是滑动窗口里最差的 p95，p99 列是“≤ max”。Android：HWUI framestats 逐帧，主线程 = SyncQueued − HandleInputStart，超 8.33ms 占比为精确值；另以 gfxinfo 的 Janky frames（系统按截止时间判的掉帧）< 1% 为必要条件，它能看到帧开始前的主线程阻塞。web：Chrome trace（benchmark、cc）的 PipelineReporter，同一 frame_sequence 的报告合为一帧；STATE_NO_UPDATE_DESIRED 不计（静止页面对照：2 秒只有 2 条，都是这一状态）。掉帧：带 affects_smoothness 的 STATE_DROPPED 或 STATE_PRESENTED_PARTIAL，或主线程有动画或输入（has_main_animation、has_smooth_input_main）却没有 STATE_PRESENTED_ALL；最后一个带 STATE_PRESENTED_ALL 的序号之后的帧仍在途中，不计。掉帧占比 < 1% 判通过，不报帧时间分位数。web 站点是整个 gate 应用，示波器一直在动，每次刷新都有主线程更新（120Hz 无输入 2 秒：241 帧，零掉帧），读数含示波器的负载。`label:` 选择器取带 role 的元素：控件与其标题文字共用同一个 label。每个动作前后读一次可观察状态（数值、可见行、对话框是否在），没变就报错。
- A25 验收 #7、#8、#10 需要实体设备，托管 CI 不能跑；由自托管 runner 触发（Mac mini + iPhone、本机 + Android、Omarchy 主机），见 T8.11。
- A26 无 120Hz 中端 Android 机（只有旗舰 Pixel 8 Pro），随闸门报告上报。
- A27 advisor (a) 判断（已采纳）：闸门做完 T1.5–T1.7，在所有可用设备上测完后在 T1.8 停下报告；未在 120Hz 上实测的 target 记“未验证”，不记“通过”；60Hz 上的主线程帧耗时只作余量证据。Omarchy 可用 Hyprland 120Hz headless 输出测量（NSH 上游先例），报告带渲染器名称。iOS 用 `nsh package` 真机 release 包测。拆分调整：验收设施前移到 §5 之前；§2 每条有产物；四个重子类拆分；props 计数口径见 A22。
- A28 NSH 依赖来源：crates.io 上的 `nsh-platform-ios` 0.4.0 在 lib.rs 用 `#[path]` 引用包外的 `nsh-platform-macos/src/speech.rs`，发布包里没有这个文件，带 Rust crate 的 iOS 真机构建失败。改从 Git tag `v0.4.0` 取 NSH 全部 crate（`nsh` CLI 支持 Git 依赖）。nsh-core、nsh-base、nsh-engine、nsh-platform-windows 的源码与 crates.io 版逐字一致。随闸门报告上报。
- A29 iOS 部署目标：`nsh package --target ios` 给 app 写 `MinimumOSVersion` 15.0，但不把部署目标传给 Cargo；NSH 自己的仓库靠 `.cargo/config.toml` 的 `IPHONEOS_DEPLOYMENT_TARGET = 15.0` 提供，app 的构建继承不到。缺它时 QuickJS 的 C 代码按 iOS 27.2 编译、按 10.0 链接，`___chkstk_darwin` 未定义。本仓库根目录 `.cargo/config.toml` 按 NSH 的写法设 15.0。随闸门报告上报。
- A30 基准条件（`tools/bench`）：开发宿主以 Cargo profile 环境变量按 opt-level 3 构建（`nsh test` 的宿主默认不优化 app 与 NSH 的 crate）；Pixel 的 `animator_duration_scale` 为 0 时 NSH 报告 reduce-motion，组件按规范不做动效，运行期间设为 1，结束还原；Chrome 首次运行页挡住页面，运行期间设为 debug app 读 flags 文件跳过，结束清除；Hyprland 把测试窗口平铺到角落，画布移出可视区后 NSH 停绘，示波器场景用居中 fixture；Omarchy 在自身显示器上测（A31）：120Hz headless 输出下 `--fps` 的窗口不覆盖（A24），只能判“无法判定”，第二次建 headless 输出时 Hyprland 卡死（XWayland 套接字写满），不再使用；NSH 读错刷新率时用 `--hz` 给出实际值，原值存为 `reported_hz`；iPhone 走 XCUITest（`tools/bench/ios`）驱动 release 包，需要解锁；NSH 的 Windows 宿主会抢前台，Windows 测量按 A21 只在本机空闲时跑。
- A31 用户决定（2026-12-05）：手上没有 120Hz 设备，闸门用 60Hz 测试，代码层面保证 120Hz 无问题即可，即按 120Hz 的 8.33ms 预算判定主线程帧时间（A24）。已有的 120Hz 实测（Pixel、Pixel 上的 Chrome、Omarchy 120Hz headless 输出）照同一标准判定。iOS 用模拟器测（60Hz）；iPhone 解锁后补真机。
- A32 Dialog 在 Android 上的开合掉帧（NSH 限制，随闸门报告上报）：`nsh_base` 的 `dialog()` 在 Android 上每次开合都新建 `android.app.Dialog` 窗口（`ModalHost.java`），主线程在帧开始前卡约 14ms；后台有动画时 120Hz 与 60Hz 下 Janky 分别为 1.64%、1.62%，纯文字对话框同样，与内容无关。试过的 Overlay 方案（NSH 的 Sheet 用法）同条件 0.61%，但 NSH 没有焦点域和读屏模态 API，会丢掉 T1.5 的焦点陷阱与读屏模态。绕过方式见 A35。
- A33 Worker 模型（2026-12-05）：reviewer 与 writer 原定 Antigravity（agy-cli）上的 Gemini 4 Carbon、Gemini 4 Neon；该账号因违反服务条款被停用，两次审查只回了停用提示。改走 Cindy AI 通道的 Gemini 4 Hydrogen 时额度用尽（429）。现改用 Magpie 通道：reviewer 为 GPT-6.2-Sol（与主 agent、advisor 的 Claude 不同家），writer 为 Claude Sonnet 5.5；均为 pi、effort high，worker、label 与线程不变。2026-12-05 续跑：新会话无 active team，Magpie 通道不可用，重建三者：advisor 为 claude-code 上的 Claude Fable 5.2（high，fast 关），reviewer 为 pi 上的 GPT-6.2-Sol（OpenAI，high），writer 为 claude-code 上的 Claude Sonnet 5.5（high）。
- A34 NSH web 的嵌套滚动缺口（手势，随闸门报告上报，不绕过）：nsh-platform-web 的 `nsh.js` 给所有滚动视图设 `.nsh-scroll { overscroll-behavior: contain }`。DataTable 的行在横向滚动视图（`overflow-y: hidden`）里，外面才是纵向滚动视图；表体比框宽时（手机宽度），从行上开始的纵向滑动不会传给纵向滚动视图，表格不动。Pixel 8 Pro 上的 Chrome 实测：CDP 合成触摸手势、CDP 原始触摸事件、滚轮手势、`adb shell input swipe` 都不动（scrollTop 0，首行 S000）；只在页面里把内层的 `overscroll-behavior-y` 改成 `auto`，同一手势滚到 S00G。448 与 560 CSS 像素宽都复现。NSH 文档写嵌套滚动视图“各自接管自己方向的拖动”（L13246），web 上不成立。web 的 DataTable 场景因此无法测量，web 读数只含其余四个场景。绕过方式见 A35。

- A35 用户决定（2026-12-05）：A32、A34 先跳过，用 NSH 现有能力绕过；先全部做完，最后统一测试。A32：Android 上 Dialog 改用 `overlay()` 呈现（`nsh_core::element::os()`），其余平台仍用原生模态，保留焦点陷阱与读屏模态；Android 上读屏可到达背景，焦点不受限（Android 的 Tab 本就不移动焦点，A20）。A34：nsh.json `web.host` 模块在页面加一张样式表，`.nsh-scroll.nsh-ox { overscroll-behavior-y: auto }`、`.nsh-scroll.nsh-oy { overscroll-behavior-x: auto }`：单轴滚动视图把另一轴的滑动交给父级，与原生一致；页面外层 `.nsh-page { overscroll-behavior: none }` 不变，滑动不会传到浏览器；headless 运行没有页面，模块跳过。每个打包到 web 的应用都带这个模块。开发期间只跑编译、clippy、单元测试；设备测量、截图、基准、`nsh test` 界面测试并入 §8 统一测试。
- A36 字体与文档语言：Geist 与 Geist Mono（SIL OFL 1.1，`crates/ely-nsh/assets/fonts`，许可证随字体发布）以 WOFF2 入库，四个字重 Light/Regular/Medium/Bold 与 Mono Regular/Medium；`style::typography` 的 label、title、body、value 四个文字角色统一字体、字号、字重与明度。Tailwind 类 `font-sans`、`font-mono` 取主题的字体 token，T3 的主题设为 Geist、Geist Mono。`docs/` 下的规范用英文；README 中英双语（T9.1）。
- A37 多级菜单（T2.4）：nsh-base 的 `Submenu` 在指针进入时立即开、`MenuItem` 进入时立即关，没有延时与安全三角区的接口（`MenuContext` 不公开），所以本库的菜单在 T5 用 NSH 的 `overlay()` 与锚点自建，状态由 `headless::menu::MenuAim` 驱动。开启延时 150ms，关闭延时 300ms（PRD 未给数值，取常见值）。安全三角区以上一次指针位置为顶点、子菜单朝向父菜单一侧的上下角为底；指针落在三角形内时，保持子菜单 B 打开，途经的菜单项等指针停下 300ms 后才接管。键盘：上下移动并循环，Home/End，右开左关，Enter/Space 选择，Escape 关闭。
- A38 manifest（T2.6）：`tools/manifest/manifest.py build` 从清单与 crate 源码生成根目录 `manifest.json`，只收已实现（有 `#[component] pub fn`）的组件；字段 id、name、domain（A5）、deps、source、demo（`apps/gallery/demos/<Name>.tsx`）、test（`apps/gallery/tests/<Name>.test.tsx`），文件不存在记 null。deps = 组件函数体里经 `base::` 调用的基础组件构造函数（NSH 由 `#[component] fn X` 生成蛇形构造函数 `x()`）；组合组件只经 `crate::base` 模块调用基础组件，`base::` 后不是基础组件即报错。`check` 判定 #1：条目 = 2640、名称差集为空、无重复、编号与清单一致。
- A39 静态检查（T2.7，advisor (b) 判断后重写）与 A6 的定义：源码由 `tools/checks`（`ely-checks`，syn 解析）从 `lib.rs` 沿 `mod` 项（含 `#[path]`）走编译进来的模块树，任何层级的 `#[cfg(test)]` 项不扫描；`scan` 给 manifest 提供组件（`#[component]` 函数、`alias!`）、所在文件与文件里的 `base::` 名字。一个文件只放一个非别名组件。#2（`ely-checks check`）按名字定义、封闭白名单、认不出即失败：编号 > 360 的组件文件里，`use` 只能引入 `crate::base` 下的名字或白名单里的 NSH 名字（component、Props、Event、PropEnum、Prop、Scope、IntoElement、signal、memo、effect、untracked、batch、Signal、Memo、px、Points），不许 glob、`as` 改名；多段路径（表达式、类型、`<T as Trait>::f` 的两半）的首段只能是 `crate::base`、引入的名字、本文件的项、`self::本文件的项`、`Self` 与 std 根（std、core、Option、Result、Vec、String、Box、Default），开头 `::`、`super` 失败；单段名字只能指向引入、本文件或 prelude（编译器保证）；属性只许 component、derive（Debug、Clone、Copy、Default、PartialEq、Eq、Hash、PartialOrd、Ord、Props、Event、PropEnum）、doc、prop、default、args、allow、must_use、inline；宏只许 format、vec、assert 系、panic、unreachable、log 四级，参数按表达式解析后同样检查；项只许 use、fn、struct、enum、const、type、impl 与 `alias!`，`mod`、`macro_rules!`、`include!`、`extern crate`、static、trait 都失败。组合组件不直接用 `headless::`、`style::`，只经基础组件。#3：渲染代码 = 组件函数体，再按首次使用顺序接上本文件被它（递归）调用的顶层函数体；声明不计；模式绑定的局部名归一为 `$`，数字、字符串字面量归一，外部名字（`base::x`、方法名）保留；相似度 = 2·LCS ÷ 两序列长度和（Myers），先用长度与多重集两个上界筛掉；> 0.8 的非别名组件对必须合并：保留一个组件，其余名称用 `alias!(Target, TargetVariant::X, Name)` 导出（`src/alias.rs`）。#9：crate 测试 `acceptance_9_props_and_appearance_booleans` 读 NSH 注册表的 `ComponentSpec`（`#[derive(Props)]` 在编译器解析完类型与别名后生成），props 数 = 全部 PropSpec（含 children，事件不计），TypeScript 类型含 `boolean` 的 prop 只许状态名（open、checked、disabled、selected、expanded、pressed、required、readOnly、multiple、playing、muted、active、invalid、busy、current（所在页，ARIA aria-current，T5.10 起）；这是命名约定，不是检测器）；测试依赖开 nsh-core 的 `declarations`，Value prop 类型为空即失败。
- A40 触控目标（T2.5 复审后）：NSH v0.4.0 的 `hit_slop` 在 web 渲染器里不生效（`nsh.js` 从 DOM 事件目标开始命中，不读 `hitSlop`），所以不用 hit slop：`style::adapt::touch_target` 在非桌面（NSH `is_desktop()` 为假：手机、平板、手机宽度的浏览器）把控件的可按盒子设为至少 44pt、绘制居中，桌面保持绘制尺寸。每个可交互组件的可按盒子都经过它。
- A41 gallery（T2.8）：`apps/gallery`，目录 `catalog.ts` 由 `manifest.py build` 从 manifest 生成，每个组件的 demo 是 `apps/gallery/demos/<Name>.tsx` 的默认导出，首次显示时动态 import，加载失败记日志并显示错误。桌面（NSH 的 `platform.desktop` 宽度规则）左侧按领域分组的虚拟化索引（吸顶领域标题）+ 右侧舞台；手机为 NSH `NavStack`。外观切换 system/light/dark 走 NSH `setColorScheme`；十套主题的选择在 T3.2 主题切换 API 落地后接入。gate 应用改为引用 gallery 的 demo，web host 模块放在各应用目录（`apps/gallery/host.js`、`apps/gate/host.js`）：NSH v0.4.0 打包时要求 host 在应用目录内（`nsh-cli/src/package.rs` 204–219）；基准生成的 demo 应用复制 gallery 的。
- A42 顺序调整：T2.9（快照与对比度）的全主题快照要用 T3.2 的运行时主题切换，T2.9 移到 T3.2 之后执行；T2.10 不受影响，照常在 T2.8 之后。
- A43 基准设施（T2.10，补 T1.7 第 3 轮遗留）：场景用 `demo`（gallery 的 demo，单独挂载；web 上单独打包成 `.nsh/bench/web/<slug>` 应用，复制 gallery 的 `host.js`，NSH 要求 host 在应用目录内）或 `entry`（套件应用里的文件）二选一，所有 target 在测量前统一校验。FPS 列 = 出帧期间相邻帧间隔中位数换算的速率：原生取各行 gap p50，Android 取 framestats 的 IntendedVsync 间隔，web 取 PipelineReporter 已呈现帧的时间戳间隔；旧记录无此字段，显示“—”。原生来源（`--fps`）只给出画出的帧的耗时，看不到显示器的刷新，掉帧列写“not observed”，判定仍按 A24 的超 8.33ms 占比。Android 的 Janky 占比用 gfxinfo 原始计数计算；轮询线程出错在 end 标记时抛到主线程；dumpsys 输出没有 framestats 块即报错；end 标记时的最后一次 framestats 快照同时给出行与汇总，两者数同一批帧。判定（advisor (b)，`tools/bench/verdict.py` 的 `judge`，三种来源共用）：每个坏帧占比是区间 [下界, 上界]，未观测到的帧只抬高上界；通过 = 所有上界 < 1% 且所有必需事实都观测到，失败 = 有下界 ≥ 1%，其余为 undecided，缺的事实列在 `facts_missing`。Android：没有计时的渲染帧（带 Flags、未采到）记为 `unobserved`，必需事实为 framestats 行数不超过渲染总数、至少 60 帧、fixture 报告未开减弱动态效果；web：状态不在 Chrome 文档列出的范围内的帧、最后一帧呈现之后仍在途的帧记为 `unobserved`，必需事实为至少 60 帧、页面 `prefers-reduced-motion` 读回为否；原生：必需事实为 perf 窗口覆盖一秒、fixture 报告未开减弱动态效果。减弱动态效果由每个 fixture 打印 `@@bench motion full|reduced`（NSH `reduceMotion()`）读回；Android 改 `animator_duration_scale` 后再读回确认。原生步骤每个动作都用 `moved` 检查屏上文字变化。`tools/bench/fixtures/oscilloscope-android-60hz.json` 是 60Hz 实测记录的回放夹具（537 帧中 7 帧无行），按新规则判为 undecided。`docs/perf` 里已有的读数是旧规则下的判定，T8.7 重测时按新规则重判。web：swipe 先滚入视野再读前值，状态 = 元素的 aria 值与状态、文字、它和其内部滚动视图的滚动偏移；tap 给 `expect` 时要求该元素点前不在、点后 2 秒内出现，否则要求被点元素自身状态变化，2 秒内不变即报错。
- A44 主题（T3.1）：十套 graphite、paper、slate、moss、ochre、rust、iris、signal、carbon、rose，graphite 为默认；`tools/themes/themes.py` 按同一模板生成 `crates/ely-nsh/themes/<id>.json`（shadcn `cssVars`，OKLCH）。底色是中性单色（底、muted、边线、文字的色度 ≤ 0.008，只带色相），强调色一个（primary、ring、chart-1、sidebar-primary，light L 0.53、dark L 0.76，色度 ≤ 0.14，不做高饱和），card、popover、sidebar 与底同色（不套框），destructive 也取强调色（只有一个强调色，错误与破坏性操作同样用它标记）；组件的线条一律用不透明 token（不加透明度，DataTable 行线改为 `border-border`），所以 token 对比度即实画对比度；chart-2–5 为同色相的灰阶。radius 4px，字体 Geist、Geist Mono。对比度由 `style::themes` 用 NSH 自己的解析（`Theme::from_json`）与 `Hsla::contrast_ratio` 检查：文字对 4.5:1（含 muted-foreground 在底与 muted 上、primary 当文字、destructive 当文字），图形对 3:1（border、input、ring、chart-1–5、sidebar-border、sidebar-ring；border 在 muted 上）。gallery、gate 与基准 demo 应用的 `nsh.json` `theme` 指向 graphite。（用户 2026-12-05 要求 dark 不用纯黑）dark 底 L 0.25、muted L 0.30（深灰，carbon 为 #222222 与 #2e2e2e；只针对十套内置主题，omarchy 保留宿主底色，见 A49），muted-foreground L 0.75、border L 0.60；十套 light/dark 对比度检查全部通过。
- A45 无窗口的 `nsh test`（不带 `--target`）算单元测试：NSH 的 headless 运行用真实引擎（同一响应式图、渲染器、布局与列表虚拟化，QuickJS），无窗口、无设备、不抢前台，A35 的理由（设备缺陷 A32/A34、抢前台的窗口）不适用；带 `--target` 的运行仍等 §8。advisor (b) 建议向用户确认；按规则不提问，取此解释继续（2026-12-05）。各应用的 `App.test.tsx` 在开发期每条提交前跑。
- A46 运行时换主题（T3.2）：NSH v0.4.0 的 `set_tokens` 要在组件的响应式运行时里调用，`ModuleCx` 没有对应方法，模块的同步函数在 TSX 调用里运行时没有该运行时（headless 实测 panic `no reactive runtime`）。`Themes.set` 因此是 `async` 模块函数：NSH 把它作为任务在运行时里跑，TSX 得到 Promise，未知 id 拒绝。非 Omarchy 环境跟随系统 light/dark：NSH 的外观默认 `System`，主题每个 token 都有 light/dark 两值，gallery 的外观默认 system。
- A47 快照与对比度（T2.9，`tools/snapshots/snap.py`）：每个 target 一次运行，manifest 里每个组件一个测试，单独挂载其 gallery demo（`apps/gallery/.nsh/snap/<Name>.tsx`），用 NSH `host.on` 收到测试的 `app.host.send("theme", id)` 后调 `Themes.set`，每个主题 × light/dark 截一张图；所以每个 target 的截图同时覆盖验收 #4（六个 target）与 #5（全部主题）。Omarchy 动态主题在 T4 加入。截图是产物，存 `.nsh/snapshots/<target>/<Name>/<theme>-<scheme>.png`（已忽略：2640 × 20 张/target 不入 git，CI 上传为 artifact，见 T8.4）；仓库保存 `docs/snapshots/<target>.json`：每张图的 sha256 与对比度结果。对比度按真实像素判定：fixture 在每次 token 变化时打印 NSH 解析后的调色板（`token()`），以及 `Themes.floors()`（`themes.rs` 的 TEXT 4.5 与 GRAPHICS 3 对，唯一来源）；像素与某 token 的不透明颜色每通道相差 ≤ 3 即归为该 token，抗锯齿像素不计；floors 里列在前的是前景、列在后的是底；前景像素中距某底色 ≤ 2px 的至少 4 个即算“画在该底上”，比值低于该前景的最高 floor 即失败——没列出的前景/底组合也按前景的 floor 判。图里找不到 background 或任何前景色（色彩管理改了颜色、调色板不对）即失败，不静默通过。比值按 WCAG 相对亮度计算（与 NSH `Hsla::contrast_ratio` 同式）。截图要真实 target（headless 不绘制），按 A35 在 §8 运行；headless 已验证到截图前的全部链路（floors、主题 id、每个主题的调色板、`host.send` 换主题）。（T2.9 复审后）每张截图要绑定在它之前最后记录的调色板上，且该调色板的 theme 与 scheme 必须等于截图的 theme 与 scheme（夹具在 `Themes.set` 成功后才更新当前主题），换主题失败记 `@@snap failed` 并让整次运行报错；运行前为每个组件建好截图目录（NSH 只写入已有目录）；每个组件 × 每套主题 × light/dark 必须恰好各一张且文件存在，否则报错；`--only` 的结果写到 `apps/gallery/.nsh/snap/snap-<target>-only.json`，不覆盖 `docs/snapshots/<target>.json`；对比度按截图里这些像素的实际颜色计算（与 token 颜色相差不超过 3 级的像素才归类，取各覆盖至少 4 像素的实际颜色中最差的一对）。（第 2 轮复审后）`--only` 的截图写到 `apps/gallery/.nsh/snap/only/<target>/`，不覆盖完整运行的图；前景与其背景 token 同色时像素无法区分，该对直接按 1:1 判失败；接触像素里没有一种颜色覆盖到 4 像素时，全部实际颜色都参与计算，不当作通过。
- A48 Omarchy 读取（T4.1，`crates/ely-nsh/src/omarchy.rs`）：识别 = Linux 且 PATH 上有 `omarchy`（主机上 `/usr/share/omarchy/bin`）。主题名用 `omarchy theme current`（读 `theme.name` 并转成显示名，如 Tokyo Night），配色用 `omarchy-theme-color --all`（`key<TAB>value`，已按 Omarchy 自己的别名与回退规则解析，含 `mode`）；取 7 个键：background、foreground、accent、muted、selection、lighter_background、dark_foreground，都要是 `#rrggbb`，缺键、非十六进制、`mode` 不是 light/dark、名称为空或 Unknown 都报错（回退在 T4.2 决定）。切换完成信号文件取自已安装的 `omarchy-theme-current` 源码里的 `THEME_NAME_PATH`（展开 `$HOME`），不写死路径。读取成功记日志 `ely-nsh: omarchy theme <name> (<mode>)`。命令是同步进程调用：启动时调用；T4.3 的切换处理放到后台，不进动画路径。主机实测：`cargo test -p ely-nsh omarchy` 4/4，含真实会话读取 Tokyo Night。
- A49 Omarchy 映射（T4.2，`crates/ely-nsh/src/style/omarchy.rs`，`style/themes.rs`）：第 11 号主题 id `omarchy`，只在 Omarchy 会话里出现并排第一。角色与内置主题相同（`tools/themes/themes.py`）：background→底（background/card/popover/sidebar），foreground→正文，lighter_background→muted/secondary，selection→accent（悬停），dark_foreground→muted-foreground，muted→border/input，accent→primary/ring/chart-1/destructive（一个强调色），primary-foreground 取底色，chart-2..5 在正文与底之间按 15/30/45/60% 取明度。达标：每对不达标的前景改为保持色相与彩度、离原明度最近的达标明度（0..1，步长 0.005，可越过背景一侧），多轮直到全部成立，8 轮不收敛或无达标明度即报错；最后用 NSH 解析后的主题再跑同一套对比度检查。light/dark 取 `mode`。读取或映射失败：记 error 日志，回退到同模式下强调色色相最近的内置主题（`omarchy::hint` 读到的 accent 与 mode；读不到则 graphite）。读取在 NSH `blocking` 线程上，不在引擎线程。主机实测：`cargo test -p ely-nsh` 73/73，23 套官方主题里 22 套有配色并全部达标，osaka-jade 只有壁纸没有 colors.toml，读取报错并走回退。（复审后）达标搜索的每个候选明度先在 sRGB 色域内降彩度（色相不变），避免 NSH 裁剪色域时改变色相；`Themes.accents` 改为 async，首次读取 Omarchy 在 `blocking` 线程；gallery 当前主题的色块直接绑定 `primary` token，跟随切换原地变色。（第 2 轮复审后）`omarchy` 是当前主题时 light/dark 由 Omarchy 的 `mode` 决定：gallery 的外观选项置灰（`disabled`）且不调 `setColorScheme`；离开 `omarchy` 时库把外观交还系统（`Appearance::System`），gallery 在 `Themes.set` 完成后再应用自己的外观选择。规则（advisor (b)）：库是外观的唯一决定方——进入 `omarchy` 时设为 Omarchy 的 mode，读取失败且回退得不到 mode 时设为 System；`omarchy` 是当前主题期间由 Omarchy 决定 light/dark，应用不调 `setColorScheme`（`Themes.set` 的文档写明，TSX 可见）；离开时设回 System，应用此前的外观选择要由应用自己重设（gallery 在 `Themes.set` 完成且当时主题仍是该 id 时重设）；外观选项在 `omarchy` 期间不报告 checked。
- A50 Omarchy 实时跟随（T4.3）：`omarchy-theme-set` 先换掉 `~/.local/state/omarchy/current/theme`，最后用 `echo >` 写 `theme.name`（路径取自已安装脚本的 `THEME_NAME_PATH`，A48），所以用 inotify（`inotify` 0.11，与 NSH 自身工作区同一版本，仅 Linux）监听该文件所在目录的 CLOSE_WRITE 与 MOVED_TO，事件名等于该文件名才算一次切换完成；目录本身不随切换替换。库在 `#[native_module]` 里用 NSH `Registry::setup`（每个引擎启动时、在其响应式运行时里运行一次）在 Omarchy 会话中把当前主题设为 `omarchy`，并 `spawn` 一个任务（A46：在 NSH 运行时里，才能 `set_tokens`）先绘制 Omarchy 主题再跟随，所以每个用了 ely-nsh 的应用都跟随，不需要应用调用；等待放在 NSH `blocking` 线程，每次切换完成后若当前主题是 `omarchy` 就重读并重绘（`set_tokens` 与 `set_color_scheme`，绑定原地变色，不重建组件树），日志 `ely-nsh: omarchy switch drawn in <n> ms`；跟随停止只在出错时，记 error 日志。每次 `Themes.set` 递增代数，Omarchy 读取开始时记下代数，读完代数已变（期间选了别的主题）就不绘制，记日志；未知 id 先报错，不改当前主题。关闭跟随 = 选一套内置主题（`Themes.set` 记下当前主题，不是 `omarchy` 时切换只记日志不重绘），再选 `omarchy` 即恢复；gallery 把所选主题存在 NSH `Storage` 的 `theme` 键，下次启动沿用（存的主题已不存在时记 error 并用第一套）。`~/.config/omarchy/hooks/theme-set` 不接入：inotify 已覆盖切换，PRD 只允许用户开启后追加接入，不接入即满足“不覆盖原内容”。500 ms 与切换期间帧时间在 §8 用 `omarchy theme set` 实测（验收 #10）。（第 2 轮复审后，advisor (b)）生命周期以引擎为单位：当前主题与代数放在 NSH `global`（每个引擎一份），一个引擎选内置主题不影响另一个；Omarchy 会话与读到的 Omarchy 主题仍是进程级 static（一个进程只有一个 Omarchy 会话）。监听在第一次读取之前建立（`Watch::new` 读脚本源码，放在 `blocking` 线程），读取期间发生的切换由内核排队，第一次等待立即返回并重读。等待有界：`Watch::wait_for(250 ms)` 用 `poll(2)`，引擎结束、任务被丢弃后，阻塞线程最多 250 ms 内返回并关闭 inotify 实例，不会随引擎数累积到 `max_user_instances`。所选主题由库存在 NSH `Storage` 的 `ely-nsh.theme` 键（`Themes.set` 成功后写入），每个应用启动时恢复：已存内置主题的应用不再先闪一下 Omarchy 配色，没有存或存的是 `omarchy` 才跟随；NSH 在安装应用存储之前运行 setup，所以恢复放在 setup 派生的任务里（引擎运行后执行）。`Themes.current()` 给 TSX 读当前主题；gallery 不再自己存主题。
- A51 组件 demo 与单测（T5 起）：demo 在 `apps/gallery/demos/<Name>.tsx`（默认导出，文案取自 writer 原样写入）；单测在 `apps/gallery/tests/<Name>.test.tsx`（manifest 的 test 路径），每个两条：`./stage.tsx` 按 storage `demo` 挂载该 demo（与 gallery 舞台同一加载），以及探针夹具（如 `tests/buttons.tsx`，测试专用，控件把结果写成 `<name>=<value>` 文本）上的 role、label、键盘与行为；`nsh/test` 没有读无障碍状态的接口，状态经探针文本读出。别名也各有 demo 与单测。NSH v0.4.0 对键盘 Enter/Space 也发 `PressDown`（`on_press_down` 文档写的是手指），`PressEvent` 不带来源：HoldButton 因此把按住的键与按住的指针同样处理（按满 800 ms 才确认），只有前面没有 press-down 的按下（读屏的激活）跑完整个填充；`nsh/test` 的 `Keyboard.down` 只能按住修饰键，按住 Enter 无法 headless 模拟，指针按住用 `dragAndHold` 测。长按（headless 500 ms）不发 `on_press`，指针标记在 release 后的任务里清掉，不会吞掉下一次读屏激活。（T5.01 复审后）探针夹具读 storage `only` 只挂载被测组件，Tab 第一下就落在它上面，每个组件的单测都有键盘路径（Enter/Space，ButtonGroup 用方向键）；headless 下打开的菜单项是 Tab 停靠点，箭头键不移动。减少动态效果时 HoldButton 的填充一次落定，确认改由 `set_timeout(800 ms)` 计时（每次开始与提前松开递增轮次，过期计时不确认）。键盘焦点统一用 `tokens::focus_ring`：环色 1pt 外框、外移 2pt，所以主色底的按钮也看得到焦点。只有图形的 IconButton 没给 label 时读屏名取图形的动作（writer 的 `a11y.glyph.*`）。（第 2 轮复审后，advisor (b)）有界的交互在开始时定一次时钟：HoldModel 开始时记下 `timed`（当时是否减少动态效果），松开只看它并总是递增轮次；无界的动效跟随开关：忙碌脉冲用 `effect` 随 reduce-motion 变化停在第一格或恢复循环。按住的键重复发 press-down 时不再开始第二次。外环的约定：`focus_ring` 需要面外 3pt 不被裁切；自己裁切或紧贴另一面的面（HoldButton、SplitButton 两半）用 `focus_inset`，环在边内 3pt，SplitButton 用该半的文字色（对其底色 ≥4.5:1）。
- A52 选择类（T5.03）：NSH v0.4.0 的 Listbox 只在 Select/Combobox 内部，不导出，也没有 listbox/option 的公开容器；常驻的 ListBox、RadioGroup/RadioCard、ColorSwatchPicker/IconPicker 用 NSH `radio_group` 加 `radio`（一个 Tab 停靠点，方向键移动并选中），读屏听到 radiogroup/radio。NSH 的 `RadioGroup` 与组件元素不带 `label`/`accessibility_label`，组名放在外层 `view` 的 `role(Group)` 与 `label`。SegmentedControl、ChipSelect、TransferList 的两列用 NSH `toggle_group` 加 `toggle`（方向键移动，Space/Return 按下）。TreeSelect 与 Cascader 取 NSH `TreeItem` 作为数据；TreeSelect 的树放在 NSH `popover` 里，打开后第一次布局时用树的 ref `focus()` 取得焦点（`Open` 事件时 ref 尚无 API）；方向键只移动高亮（打开时为当前值，无值时为第一项），Return（树的 `Action`）或指针按叶子行才选定并关闭，文件夹行保持 NSH 的展开行为。Cascader 桌面并排显示各级列，手机只显示最深一列并在上方给 Back。ColorSwatchPicker 第一格是 None（清空），颜色值为 `#rrggbb`，解析失败记 error 日志；IconPicker 的选项是 `Glyph` 枚举名。
- A53 输入类（T5.02 复审后）：非桌面下所有输入框、选择器触发器与 OTP 小号格高度至少 44pt（`adapt::touch_height`，桌面保持绘制高度）。掩码只把落在 `#` 位上的数字当输入：与该位置字面字符相同的字符（如 `+1 ###` 的 `1`）是字面，不计入（`mask::slot_digits`）。NSH v0.4.0 的 `OtpInput` 总是向平台请求 `AutoFill::OneTimeCode`（Web 为 `autocomplete=one-time-code`），没有关闭的 prop，PinInput 因此也会请求一次性验证码自动填充；不另写输入控件绕开（规则：用 NSH 原语）。InlineEdit 编辑中被禁用时丢弃草稿并收起，输入框随之只读、禁用。manifest 的依赖除 `base::` 名外，还计入从该组件自己模块导入的基础组件（`super::icon_button::icon_button`），`typography::label` 之类辅助函数不计。（第 2 轮复审后，advisor (b)）掩码编辑以格式化后的旧值为基准做差分（`mask::edit`）：删掉的字符若在 `#` 位上就去掉对应数字，删掉的是字面就去掉它之前的那个数字；插入的字符里每个数字都是输入（与字面相同也算），所以 `##1#` 粘贴 `121` 得 `1211`；`mask::digits_of` 把外部传入的值还原成数字，值与格式不符时报错并记日志，不改值；单测穷举每个位置的插入与删除。44pt 指可编辑元素自身：输入框放在带 1pt 边框的外框里时（TextField、TextArea），外框高度用 `adapt::field_height`（目标加两条边线）；边框画在可编辑或可按元素自身上的（MaskedInput、InlineEdit、TagInput 的输入、Combobox、Select 触发器、OTP 格）用 `touch_height`，命中框按边框外沿算；AutoGrowInput 加 `min_h`。`nsh/test` v0.4.0 没有读布局尺寸的接口，高度只能由 `adapt` 的单测与 §8 截图验证。
- A54 数值类（T5.05）：NumberField 用 NSH `number_input`（打字、上下键与 PageUp/PageDown、读屏增减、离开时夹到 min/max）；NSH 的步进按钮内容只能由 JS 的 slot 填，Rust 造不出 `Slot`，所以用 `hidden` 类藏起它们，Stepper 的 −/+ 用 IconButton（有读屏名、是 Tab 停靠点），按下按 `headless::number::step` 算出新值并经 `onChange` 交给应用（受控）。CurrencyInput/PercentInput/UnitInput/Stepper 是 NumberField 的 Variant；`%` 是符号不是文案。Slider 用 NSH `slider`（按压、拖动、键盘、吸附、读屏值都由 NSH 处理），VerticalSlider 与 RangeSlider 是其 Variant，值类型用 NSH 的 `SliderValue`（`number | [number, number]`）；非桌面时轨道 44pt。Rating 用 NSH `radio_group` 加 `radio`（一个 Tab 停靠点，方向键移动并选中），格子是 LED 方块或条段，不画星形（不新增图形）。ScrubbableNumber 用共享的 `DragModel`，它增加了轴：水平拖动绑定 `pan_values(x)`，偏移向右为正，吸附曲线镜像；Knob、Fader 仍是竖直。只用主题保证的颜色对（`style::themes` 的 TEXT 与 GRAPHICS）。（第 1 轮复审后）Stepper 的 −/+ 与 NSH 的上下键同一算法（`headless::number::step`，对照 `nsh-base/src/numeric.rs` 的 `step_text`）：空值按 0 起算再加减一步并夹到 min/max，不动值时返回 None，按钮随之置灰。Slider 不再用 NSH `slider`（其拖动每过一档更新响应式值并用布局 inset 移动拇指，违反“指针驱动的动效期间不重排”）：改用共享 `DragModel`，每个拇指是自己的拖动目标，位置由 `bind_translate_x/y` 绑定到 UI 线程上的拖动值（夹在行程内），轨道、强调段与拇指画在 canvas 里，读数为段码（拖动中实时）；行程固定 200pt，尺寸只改拇指与读数；拖动结束或按键才发 `Change`（不再有逐档 Change 与 Commit）。RangeSlider 两个拇指各一个 `DragModel`，值为数字时表示整个范围 `[min, max]`，传入的 `[a, b]` 先吸附、夹住再排序，发出的总是排好序的对。（第 2 轮复审后，按 advisor 根因“在 NSH 旁边另写一套”修）Stepper 改用 NSH `number_input` 自己的步进按钮：按钮与上下键走同一段代码（`Ctl::nudge`），删去 `headless::number::step` 和 IconButton；按钮宽 40pt，非桌面 44pt；Rust 造不出 `Slot`，所以 −/+ 字形画在按钮上方、不接指针、对读屏隐藏，只用 `headless::number::can_step`（逐行对照 NSH `Ctl::can_step` 与 `numeric::can_step_text`，按应用值算）决定字形是否变暗；NSH 让按钮不进 Tab、对读屏隐藏，读屏经输入框本身（spinbutton）的增减操作步进，因此第 1 轮的“按钮是 Tab 停靠点并有读屏名”取消，`number.increase/decrease` 文案删除。`DragModel::bind`（Knob、Fader、Slider、ScrubbableNumber 共用）改为：显示应用的值，拖动期间显示自己的值，松手发 `Change` 后经 NSH `after_answer` 回到应用答复的值（应用拒绝时弹回）；拖动进行中到达的应用值等拖动结束再跟；按键与读屏增减从应用的值算下一步并只发请求，不先改本地值；`disabled` 在 `bind` 内统一处理：不可聚焦、不接指针、不响应按键与增减、读屏状态为 disabled、进行中的拖动松手时弹回且不发事件（NSH 的 `accessibility_actions` 不是响应式，增减操作仍注册，由 disabled 守卫拦下）。Knob、Fader 无 `disabled` 属性，只在应用拒绝时行为改变；gate 13 项无头测试复跑通过。RangeSlider 两拇指不交叉：Start 不超过 End、End 不低于 Start，另一拇指的值取自属性而非本地；两个 44pt 目标在拇指中心相接（Start 的目标在其拇指左侧、End 的在右侧），面板两端各加半个目标宽，二者永不重叠。
- A55 颜色对（T5.03 第 2 轮复审后，advisor (b)）：组件只用 `style::themes` 的 TEXT（4.5:1）与 GRAPHICS（3:1）里列出的“墨色在底色上”的组合；主题测试与 Omarchy 映射读同一张表，所以列入即保证。新增文字对：foreground 在 muted、accent、secondary、popover 上，muted-foreground 在 popover 上；图形对：primary、ring 在 muted 上，primary 在 accent、popover 上，border 在 popover 上。primary 文字在 muted 上不列入：选中项的文字用 foreground，强调色只作标记（ListBox 左侧 2pt 线、Rocker 的 ON 旁 4pt LED、TreeSelect 当前值的 4pt 点）。DataTable 的半透明底（`bg-primary/12`、`/8`）表达不了颜色对，改为不透明的 accent（选中行）与 secondary（选中列）。advisor 建议的按底色取墨色的 helper 未加：表只有一张，站点直接用表里的对，避免新抽象层。TreeSelect 按设备分：桌面方向键移动高亮，Return 或指针按行选定，行填满整个条目；触屏不保留选中，NSH 每次按下都报 `selected_change`，叶子即选定（当前值也能再选），当前值由行末的点标出；平板外接键盘时方向键会直接选定。 不透明度下的墨色是另一种颜色，不在表内：动画只在“全显/全隐”两态之间切换不透明度（阶梯缓动），且任一时刻都有一个表内颜色对画出的标记可见；进度轨道、单元格与环的底是背景色加 1pt `border` 细线，填充是 `primary` 在 `background` 上（均在表内）。 状态样式也受此表约束：面的透明度只用于禁用；悬停与按下用描边或边线换色（Button Link 悬停加下划线，IconButton Floating 悬停边线取前景色，SplitButton 悬停为内描边，CardGrid 按下为前景色描边）。
- A56 显示与排版（T5.06）：合并为 Variant：Heading、Label、Caption、Truncate、Blockquote 是 Text 的别名（类型角色；Heading 对读屏为 header，Label 大写，Truncate 一行省略号，Blockquote 左侧 1pt 前景色线），Kbd 是 Code 的别名（按 ` + ` 拆成键帽，读屏读整串），MonoReadout 是 NumberDisplay 的别名（整数位用前导零补到 `digits`，补位零用正文色 muted-foreground 以保持文字对比度，点亮位用 foreground）。组件内部调用 NSH 的 `text()` 写全路径，因为 `#[component] Text` 生成同名的 snake_case 构建函数。CodeBlock 不上色：NSH 的代码高亮（`syntax.rs`，TextView 的代码块）用多色相调色板，违反“单色底加一个强调色”；代码等宽单色、不换行、横向滚动，行号槽为 muted-foreground；复制用 CopyButton（读屏名 writer 的 `code.copy`），桌面按意图显示（`intent::secondary`），触屏常显：NSH v0.4.0 的 `on_layout` 只给相对父元素的框，库组件拿不到视口位置，“滚动靠近”无法在组件内判断，触屏没有悬停，所以常显。Highlight 按字符不分大小写匹配（`char::to_lowercase`），匹配段 primary 色、medium 字重，读屏读整段（`label`），`nsh/test` 只看得到合并后的一段文字，切分由 Rust 单测验证。NumberDisplay 千位用逗号，不按地区（NSH 无地区数字格式 API）；非有限值显示为横线。RelativeTime 用 NSH `time::unix_ms`（wasm 可用）与 `set_interval(1 s)`（随组件所有者结束），10 秒内为 `Now`，其余取最大整单位向下取整，文案无复数形式（writer）。Link 用 NSH `link`，`Open` 事件载荷字段 `href`。 第 1 轮修复：Text 的 `variant` 变化时重建该文字节点（读屏角色、字重、大小写、截断、引用线随之变化）；Link 在非桌面取 44pt 触控目标（`touch_target`）；RelativeTime 收到非有限时间时不显示，并以 `ely_nsh::relative_time` 记 error 日志。
- A57 反馈与状态（T5.07）：合并为 Variant：LedIndicator 是 StatusDot 的别名（矩形 LED 在大写名称上方）。Tag 是 TagInput 原有的标签片，TagInput 改为组合 Tag，不再自带一份。Spinner、Skeleton、按钮忙碌脉冲共用 `press::cycle`（阶梯循环，随 reduce-motion 实时停在第一格）；Skeleton 各条依次点亮，读屏为 busy 的 progressbar，名称默认 writer 的 `feedback.loading`。ProgressBar 的填充为满宽视图，用 `ScaleX`（左原点）绑定动画值，在 UI 线程上缩放，不改布局；ProgressRing 用 canvas 圆弧，弧端点取动画节点。Counter 用段码数字，新值在 200ms 内滚到位（`ENTER_MS`），读屏读“名称, 数值”。Indicator 是 IconButton 加角标：数字片或圆点，计数并入按钮读屏名（writer 的 `indicator.count`），超过 `max` 显示 `max+`。Tooltip 用 NSH `tooltip`（hint 覆盖层，500ms 延时，前景色底、背景色字，即前景/背景对调，对比度同正文），淡入淡出 120ms；它包住一个子控件，键盘由子控件自己负责。Alert 为一行：LED、粗体标题、浅色正文，读屏角色 alert 并在挂载时播报；关闭按钮按意图显示（`intent::secondary`）。Toast 用 NSH `toast_stack`、`toast` 与 `ToastManager`：NSH 默认的 Sonner 动效 400ms 超出 80–240ms，改为 200ms 进入、160ms 退出；一个 Toast 组件对应一条受控提示（`open` 每次变为 true 显示一次，时间到、关闭按钮或 Escape 都发 `Close`），桌面在右下、手机在底部通栏；生命周期计时只在有提示挂载时运行（50ms 一次）。Toast 不带动作按钮（每个组件只做一件事，writer 给的 `demo.toast.action` 不用）；停留时间下限 1000ms。EmptyState 只有标题和一个动作，不放说明文字（PRD 禁止解释性文字），无插画。 第 1 轮修复：Toast 的放置层按 NSH 示例只占底边（`left/right/bottom`、安全区内），`PointerEvents::BoxNone`（层本身不接触摸，子元素接），不再用全屏 `None` 祖先挡住 Windows/iOS 命中；栈传入同一 `motion()`（弹簧响应 200ms，不再用默认 400ms）；卡片淡出在 `Ending` 状态用 160ms；关掉 NSH 的滑动关闭（`swipe_direction(None)`：其拖动在引擎线程的 responder 回调里逐帧设平移，违反指针驱动动效在 UI 线程），触屏上关闭按钮常显。Tooltip 受控：指针停留（NSH `OpenChange`）或键盘焦点进入其子控件（`ElementRef::on_focus_in/out`）都显示。分段 ProgressBar 的格子底色与点亮层用响应式 `theme()` 着色，动画只驱动点亮层的不透明度，换主题不重建。进度值非有限数按未知处理（不显示百分比、无读屏值），并以 `ely_nsh::progress` 记 error。Indicator 无 label 时读屏名取图形名（与 IconButton 相同）再并入计数。StatusDot 的名称用大写小标签（`typography::label`）。 第 2 轮修复（advisor (b)：三个独立缺陷）：Toast 的 50ms 计时器在组件的所有者下创建（`Owner::current()` 取自组件体），不再随 `open` 的 effect 重跑被取消，关闭后条目按经过时间移除、节点离开树，第二次打开同样会关闭；当前提示的文字随 `message` 实时变化（停留时间在显示时确定）。Tooltip 只有一个 `open` 的来源：组件自己的状态机——桌面上指针停留 500ms（`on_mouse_enter/leave` 与组件所有者下的 `set_timeout`）或键盘焦点进入子控件时显示，按下（`on_touch` 的 Start，桌面鼠标按下也报告）后隐藏直到指针离开，焦点离开时清除按下标记；NSH tooltip 设 `delay: Infinity` 只负责呈现；触屏不显示（与 NSH 相同）。进度轨道高 4/8/12pt，背景色加 1pt 细线，填充 primary；分段格同样；环为 1pt 细线轨道上的 2/3/4pt primary 弧；未知长度的脉冲与 Skeleton 条在全显/全隐间阶梯切换（Skeleton 条为背景色加细线，点亮层为 `border` 色）；StatusDot 出错时为描边空心灯，填充层以 480ms 周期开关（每秒约 2 次，低于 3 次），reduce-motion 时常亮并加外圈。
- A58 媒体与图像（T5.08）：合并为 Variant：QrCode 是 Barcode 的 Matrix 外观（Code 128 set B 条码与 QR 矩阵都由 `headless::codes` 编码成模块行，canvas 在绘制闭包里用 `style::resolve` 取前景色画成实心块，无图片输出）；Thumbnail 是 Image 的方形缩略外观。编码用 crates.io 的 `qrcode` 0.15 与 `barcoders` 2（纯 Rust，关掉默认特性）；无法编码的值记 `ely_nsh::codes` error 并不画。Image 用 NSH `image`，加载完成淡入 160ms，失败记 `ely_nsh::image` error 并在 muted 底上显示 alt 文字（缩略图不显示文字）；比例非正或非有限按 1:1。Avatar、AvatarGroup 用 NSH `avatar` 与 `avatar_group`（读屏角色、加载与首字母由 NSH 处理），首字母等宽，超过 `limit` 的人数显示为 `+N`。Icon 有名字时是读屏图像，无名字时对读屏隐藏。Logo 有图片用图片，没有则把名字排成粗体大写字标。VideoFrame 用 NSH `video`：NSH v0.4.0 只把图片与字体作为可 import 的资源，`Video` 的 `src` 只能是 URL，所以 demo 的示波器片段（ffmpeg 生成的单色 mp4，`apps/gallery/assets/trace.mp4`）经本仓库的 raw GitHub URL 加载；进度事件 250ms 一次，细线在 UI 线程缓动；播放/暂停用 IconButton（读屏名取图形名 Play/Pause），失败记 `ely_nsh::video` error 并显示名称。demo 图片 `knob.png` 为 Pillow 生成的单色网点旋钮俯视图（非装饰插画，作为图像组件的被展示内容）。 第 1 轮修复：Barcode 宽度随容器（`on_layout` 取可用宽，模块尺寸取尺寸档与“可用宽/模块数”中较小者），手机 320pt 列内实测 320×60；深浅两种外观都画“深模块、浅静区”（取前景与背景中较暗者为模块色），条码读取器按标准极性读取。AvatarGroup 的读屏名为“标签: 全部姓名”，折叠进 `+N` 的人也被读出。VideoFrame 换片时总时长清零；播放结束时时间置为总时长、进度填满；进度轨道按 A55 为背景色加细线、primary 填充。 第 2 轮修复（advisor (b)：各自把三态压成了一个输入）：Barcode 的测量框宽度取自内容——自然宽（模块数 × 尺寸档模块，含静区），`max_w(100%)` 受容器限制，没有确定宽度时就是自然宽（不再塌成 0）；模块取不超过尺寸档、能放下的最大整点数（不再出现小数模块）；连 1pt 也放不下即不可用，与无法编码同一失败路径：记 `ely_nsh::barcode` error（所需模块与可用宽度），并以等宽字显示值本身（无新文案），QrCode 同一规则。NSH v0.4.0 的布局（Taffy）对定宽叶子没有可压缩的最小内容宽度，只有文字按可用宽度测量；canvas 与 SVG 都不能声明“自然宽、可被可用宽压缩”，所以在没有宽度的包裹里（如 `alignSelf:flex-start`）条码按自然宽排版，可超出窄屏；放在有确定宽度的列里（默认 stretch）才收缩。VideoFrame 增加独立的 ended 状态：播放结束时显示 Play，按下时 `ElementRef::seek(0)`（六个后端都处理），时间与细线立即归零后播放；换片也清除 ended。重放在真机上的先后（seek 命令与 `paused` 属性分开传递）留待 §8 验证。
- A59 布局原语（T5.09）：合并为 Variant：VStack、HStack、Center、Box 是 Stack 的别名（列、行且交叉居中、两向居中并填满、四周按间距内边距）；Divider 是 Spacer 的 Line 外观（1pt 横线、上下各一个间距，另有 Vertical 竖线外观），Spacer 默认是至少一个间距、可伸展的空位，二者对读屏隐藏（NSH v0.4.0 无 separator 角色）；Panel、Frame 是 Card 的别名（Card：1pt 边线、8pt 圆角、大写标签在内容上方；Panel：无边线；Frame：标签嵌入上边线，标签底为背景色）。Card 系以标签作读屏名并带 group 角色（iOS 上具名的普通视图会合成一个元素，group 角色保留其内部元素的遍历）。间距档位即库的 12/24/36pt（`stack::space`，常规页面的 1.5 倍）。Grid 用 NSH 的 CSS grid（`grid_cols`），列数 1–12，非桌面最多 2 列。Container 最大宽 640/960/1280pt，居中，两侧 24pt。ScrollArea 用 NSH 原生 `scroll`（平台在 UI 线程滚动，自带惯性与滚动条），方向在构建时固定；它是 region 地标，名称来自 `label` prop，有名称且内容超出视口至少 1pt 时才是 Tab 停靠点（`focusable` 随视口与内容的 `on_layout` 尺寸变化，内嵌焦点环）；停靠点只在 NSH 给视图键盘焦点的平台成立（macOS、web，见 A20）；Windows 上方向键与翻页键滚动指针下（指针在窗口外时为窗口中心下）的滚动视图，文本框有焦点时不滚动。内容包在一层 view 里以量其尺寸，横向时该层为行。Container 用左右 auto 外边距居中，行、列父容器里都居中。SafeArea 的内边距跟随 `safe_area()` 实时变化（旋转、窗口）；屏幕键盘不在安全区内，SafeArea 不避让键盘。组件名 `Box` 遮蔽 Rust 的 `std::boxed::Box`：库内不 glob 导入 `crate::*`，不受影响。
- A60 导航原子（T5.10）：合并为 Variant：BackButton 是 Button 的 Back 外观（无框、左 chevron，标签为空时用 writer 的 `nav.back`）；Anchor、SkipLink 是 Link 的外观（Anchor：大写小标签、无下划线，`#` 链接只上报不打开；SkipLink：绝对定位在左上、平时透明，键盘焦点到达时显示为背景色加 1pt 前景线框）；PageDots 是 StepIndicator 的 Dots 外观。Breadcrumb 用 NSH `link`（`open_with: App`、href 为 `#序号`），最后一项是当前页（aria-current=page），按下不上报；分隔符 `/` 等宽、对读屏隐藏；外层为 navigation 地标，名称为 writer 的 `nav.breadcrumb`。Pagination 用 NSH `pagination`（键盘、焦点跟随、当前页状态都由 NSH 负责），`renderItem` 画项：上一页/下一页为 chevron 图形（读屏名为 writer 的 `nav.previous_page`、`nav.next_page`），页码等宽；项为 32/40/48pt 方块，非桌面至少 44pt；非桌面用 NSH 的 compact，中间以 writer 的 `nav.page`（`Page {n}`）显示当前页。Tab 用 NSH `tab`：大写小标签，选中时前景色并在底边显示 1pt primary 细线（120ms 淡入淡出）；方向键在 NSH `Tabs` 列表里移动（应用把 Tab 放进 `Tabs`），不用 NSH `Tabs` 的指示条，因其弹簧 362ms 超出 80–240ms。NavItem 用 NSH `link`（`open_with: App`、`current`）：当前页点亮 6pt primary LED、文字转前景色；`current` 是状态（ARIA aria-current），加入 #9 的状态名单（A39）。MenuItem 用 NSH `menu_item`（menuitem / menuitemcheckbox 角色、选中后关闭所在菜单）：可勾选时左侧 check 图形，快捷键等宽浅色靠右。StepIndicator 每步是一个按钮，读屏名为 writer 的 `nav.step` / `nav.page_dot`（`{n}`、`{count}`），当前步报告 aria-current=step（Dots 为 page）；默认外观为等宽数字方格、已完成填前景色、当前填 primary，相邻步之间 1pt 连线；Dots 为小方点、当前加宽为 primary。新增 ChevronLeft、ChevronRight 图形，读屏名为 writer 的 `a11y.glyph.chevron_left` / `chevron_right`。 第 1 轮后：Tab 在非桌面至少 44×44pt（加最小宽度）；SkipLink 隐藏时 `pointer_events: none`、键盘焦点到达时恢复（NSH Windows 的点选跳过 pointer-none 视图；headless 的 `press` 直接投递给选中的视图，测不到这一点）；SkipLink、Anchor 的 demo 在 `onOpen` 里把焦点交给目标（Anchor 先用 `measure` 与 `scrollTo` 滚到目标）；手机分页读数用 NSH 实际持有的页（`page` 夹在 `1..=max(total,1)`）；StepIndicator 的 `count` 为 0 时不画步；MenuItem 的 `shortcut` 只显示应用为同一动作绑定的键（NSH `menu_item` 无快捷键绑定，库不代绑）。 第 2 轮：SkipLink 由 `concealed()` 包裹，包裹视图透明且不接触摸，`focus_within` 时显示；链接自身保持可指向，仍是 macOS 的 Tab 停靠点。Alert、Toast 的 Dismiss 等 `secondary` 调用同用此包裹。MenuItem 演示用 `keymap.bind("mod+d"/"mod+r")` 绑定所示快捷键，显示文字取 `keymap.label`。
- A61 表单（T5.11）：合并为 Variant：AddressForm、LoginForm、SignupForm、PaymentCardForm 是 Form 的预设字段外观（字段与校验在 headless `form`：必填、e-mail、两次密码一致、卡号 12–19 位 Luhn、有效期 MM/YY 月份 01–12、CVC 纯数字；有效期不与当前日期比较），提交按钮标签为空时取预设的 writer 文案（`login.submit`、`signup.submit`、`card.submit`，Default 与 Address 取 `form.submit`、`address.submit`）；字段在可容纳时两列换行排列，字段内回车即提交；全部通过才上报 Submit（各字段值按序），未通过时在字段下显示错误行（accent LED + 前景色正文，alert 角色）。FormSection 是 FieldSet 的 Section 外观（图例为粗体标题、header 角色、上方加一档间距）；KeyValueEditor 是 DynamicFieldList 的 Pairs 外观（每行 key、value 两格，值为扁平列表）。NSH v0.4.0 没有 form 角色，Form、FormField、FieldSet 用 group 角色加名称。FormField 的必填标记是 accent LED（不加文字标签），读屏名追加 writer 的 `form.required`。FormWizard 用 StepIndicator，只允许跳回已完成的步；Back 用 writer 的 `nav.back`。ValidationSummary 为 alert，标题为 `form.summary`（`{n}`），每条错误是按钮，按下上报其序号供应用移焦点；错误按序号作 key，重复文字不冲突。SearchBar 空查询不上报。FilterBar 的 Clear 在有选中项时按意图显示。FilterPanel 编辑草稿，Apply 上报，Reset 只清草稿；分组由 `sizes` 依次切分 `options`。SortMenu 用 NSH `menu` 与 MenuItem（勾选当前项），触发器复用 Select 的触发器。QueryBuilder 每行为字段 Select、运算符 Select（键 `equals`、`not_equals`、`contains`、`greater`、`less`，显示 writer 文案）、值 TextField，值为每行三格的扁平列表；All/Any 用 SegmentedControl，自第二行起显示；`mode` 是枚举行为属性，不是外观。行的移除按钮按意图显示。SignaturePad 用 NSH 触摸响应者（claim_touches、grant/move/release，按 grant 位置加手势位移取点），每笔预留 256 点容量以免绘制中分配；读屏角色为 image；键盘焦点在其上时 Backspace/Delete 清除（不能用键盘签名，签名本身是指针操作）；Clear 按意图显示；Change 上报每笔的扁平 x、y 坐标。SurveyQuestion 的 Default/Multiple/Scale 分别组合 RadioGroup、CheckboxGroup、SegmentedControl，问题为 header。ConsentForm 的 Accept 在勾选前禁用。 第 1 轮：确认密码按原值比较（不去空格）；有效期两位数字月与年；安全码 3–4 位数字，错误用 writer 的 `card.invalid_cvc`。卡号、有效期、安全码改用 MaskedInput（数字键盘，分隔符自动插入）。Return 提交只属于预设字段；Default 表单装的是应用自己的字段，由各字段的 `onSubmit` 提交。预设字段按实测宽度排成一列或两列（每格至少 240pt）。ValidationSummary 的计数标题是 Alert，外层不再命名（iOS 上命名的包裹视图会成为单个元素，`nsh-platform-ios/src/native_view.rs:228–236`）；悬停改为 muted 底而非整体半透明。SearchBar 外层不命名，搜索角色在输入框本身。FormField 以 NSH context 提供标签，无自身标签的 TextField 以此为读屏名称。SignaturePad：已完成笔画只在一笔结束时重录，移动时只重录当前一笔并复用其 256 点容量；NSH v0.4.0 的 canvas 录制在引擎线程且每次分配，自由墨迹没有 UI 线程路径，此为 NSH 缺口，帧时间由 §8 基准测量。 第 2 轮（advisor (b)：三处是“契约在一处声明、在另一处实现，且无测试相连”）：数字字段的掩码与其校验同在 headless `form::pattern`，卡号为 19 格 `#### #### #### #### ###`（`mask::format` 只在后面有数字时写分隔符，16 位卡号显示不变），单元测试让校验接受的每种长度都经掩码保留全部数字并通过校验；MaskedInput 的“已填满”边框是全部格填满，16 位卡号不显示它。掩码字段的值是显示文本（卡号带空格、有效期带 `/`），Submit 按显示文本上报；粘贴超过格数的部分被截去（键入到末格同理）。凡有 `label` 的表单控件都经 `form_field::named` 取名：自身标签为空时用外层 FormField 的标签；FieldNames 测试逐一检查 24 个表单控件。NSH v0.4.0 没有 search 地标：`Role::Search` 是搜索输入框（Web `searchbox`、macOS 搜索字段子角色、iOS 搜索字段特性、Windows/Linux `SearchBox`），地标只有 Region 与 Navigation，故 SearchBar 不提供地标。NSH 没有 required、invalid 无障碍状态，“必填”只在 FormField 组名中。
- A62 数据展示 1/3（T5.12）：合并为 Variant：VirtualTable 是 DataTable 的别名（NSH 表格本就虚拟化）；EditableTable 是 DataTable 的 Editable 外观（`render_cell` 中每格一个输入，Return 或失焦且值改变时发 `CellChange(row, key, value)`，读屏名称为 writer 的 `table.edit_cell`）；VirtualList 是 List 的别名。DataTable 转发 NSH 的 `SelectionChange`（方向键移动选区即键盘操作），选中行改为 primary 底与 primary-foreground 字，和悬停的 muted 区分。TreeTable 在 NSH 表格上用 `render_cell` 画首列（缩进 16pt/级、chevron 按钮 80–240ms 旋转、叶子留同宽空位），行按阅读顺序给出 depth，打开状态在组件内，`Toggle(key, open)` 通知应用；chevron 是 Tab 停靠点。PivotTable 按记录首次出现顺序汇总行列并加 writer 的 `table.total` 行与列。List 用 NSH `virtual_list`（自有视口、只建可见行、行可复用），按页由应用提供并以 `VisibleRowsChange` 请求；headless 中 4000pt 的滚动在原生列表上耗时约 6s（与分页无关，为驱动的模拟甩动），帧时间由 §8 测量。DescriptionList 无分隔线，桌面上术语列 160pt 与值同行，手机上术语在值上方；Columns 外观在桌面每行两项。 第 1 轮：NSH v0.4.0 的数据表主体是 `PointerEvents::None`，命中由表自身的行层处理（`nsh-base/src/data_table/view.rs`），单元格内的按钮与输入框原生指针够不到。TreeTable 的父行由表的行按下展开/收起，表内有焦点时（ElementRef `on_focus_in/out`）Right/Left 展开/收起选中行；V 形只作图形（12pt，叶子留同宽，同层标签对齐）。EditableTable 由表选中单元格（cell 选择，方向键移动），在表下方的 TextField（名称 `table.edit_cell`）编辑，Return 上报一次（与上次上报值相同则不报）；NSH 的行数据无公开读取接口，单元格文字取自本组件绘制的单元格，只保留视野内行。选中行底为 primary，自绘单元格文字随之用 primary-foreground。List 中应用尚未提供的行无角色、不可聚焦、按下不上报。iOS 只把 Group/Region/Navigation/Tree/Toolbar 当容器（`nsh-platform-ios/src/native_view.rs:459–468`），命名的 List 包裹会成为单个元素，故 List、DescriptionList（及 T5.13 的列表）外层用 Group。 第 2 轮：EditableTable 不再自绘单元格，也不缓存文字：选中格的文字用 NSH 的 `DataTableApi::dump` 读取（随 `data`、`dataStart`、`columns` 与选区重算），可编辑时列不可移动，故 `dump` 的列序即选区列号；选中格的墨色由 NSH 的 `row_selected` / `cell_selected` 类给出。编辑框的生命周期：脏 = 草稿不同于格内文字（派生，不存“已提交”）；应用改动正在编辑的格时草稿跟随该格；离开即提交，包括 Return、失焦、选区移动和排序变更；Escape 先恢复草稿，所以 Windows 随后的失焦不提交；应用拒绝的改动在下一次 Return 再报告；选中格所在行未送达时编辑框禁用。表格获焦时 Return 的行为属于 NSH；键盘进入编辑框靠 Tab。List 未送达的行是另一个元素：无监听、无角色、对读屏隐藏（NSH 的 web 与 iOS 会把带按压监听的元素当按钮）。TreeTable 每行都保留 12 pt 的折叠符号槽，叶子留空，同深度的标签对齐。TreeTable 每次展开或折叠重建行数据，十万节点下的主线程耗时留待 §8 测量。 第 3 轮后：选区列号按 NSH 规则（fixed 列在前、保持相对顺序）换成 `dump` 的显示列号；草稿随选区重置；提交记下（格, 文字）去重，Return 清除该记录以便重试；Escape 只在编辑框内有焦点时绑定。
- A63 数据展示 2/3（T5.13）：合并为 Variant：Masonry 是 CardGrid 的外观（每张卡放到当前最矮的列，卡高取实测，未测前按文字长度估算；列数同 Grid，手机至多两列）。PropertyGrid 每行一个属性，种类 text/number/toggle/choice 分别组合 TextField、NumberField、Switch、Select，值一律以文本上报（数字十进制，开关 `true`/`false`）；术语只显示一次，编辑控件经 FormField 的命名 context 以术语为读屏名；NumberField 已有 8 个 props、没有 disabled，PropertyGrid 不提供 disabled。Tree 是 NSH `tree` 加本库的行（与 TreeSelect 共用），Mono 外观用等宽字；选中受控，Return/双击上报 Action。Timeline 只读，每个事件一颗 LED，最新一颗以 accent 点亮，1px 轨道；Horizontal 只在桌面横排。Feed 用 NSH `virtual_list`，接近末尾（`on_load_more`）或按 Load more 上报 LoadMore，`busy` 时末尾为 Spinner，`total` 为 0 表示总数未知。Kanban：桌面拖动卡片在 UI 线程跟随（`pan_values` + translate），松手按列宽与卡高的实测间距取落点，回弹 160ms；mod+方向键在列间/列内移动；读屏动作 Move left/Move right；手机列竖排，卡片的左右箭头按意图显示；移动后播报 `kanban.moved`。 第 1 轮修正：卡片所在列与序号在按键、拖动、读屏动作发生时读取（不在构建时固定）；松手落点按每张卡以 id 记录的实测纵向位置计算；键盘或读屏移动后，卡片在新列出现时取回键盘与读屏焦点。CardGrid 项增加 `value`（等宽数值，空则不显示）；卡片读屏名为标题、数值与正文；Masonry 计算列高时计入卡间距。 第 2 轮（advisor (b)：四项各自独立，共同点是只测了构造、没测结果）：Kanban 卡片位置在各自卡片栈内，落点比较前加上栈在列中的顶（栈自己的 `on_layout`）与列在看板中的顶；列标题 `flex_1 min_w_0` 可在列宽内换行（原先溢出列外）；headless 用两列标题高度不同的看板验证落点。触屏：`secondary()` 在非桌面（无悬停、按压抬起即结束）总是显示，规则只在 `headless/intent.rs` 一处决定，Alert、Toast、DynamicFieldList、FilterBar、QueryBuilder、SignaturePad、Kanban 的次要操作在手机上常显；CodeBlock 不再自己传 `!is_desktop()`。CardGrid/Masonry 按下不再整体变淡，改为 1px 前景色描边（不改底色，见 A55）。Masonry 改为一个按阅读顺序的扁平列表，每张卡按测得高度放进最短列并绝对定位（列宽 = (容器宽 − 间距) / 列数，容器高 = 最高列），换列不重建元素、不丢焦点，Tab 与读屏顺序为卡片顺序；原嵌套 `each` 重排时 NSH 报 `a kept row is gone`，扁平后 375pt iOS 配置挂载无此日志。
- A64 导航（T5.15）：合并为 Variant：DropdownMenu、ContextMenu、HamburgerMenu 是 Menu 的外观（按钮带 chevron、副键点击/长按区域、三线按钮），MenuBar 的菜单用 Menu 的 Bar 外观；MegaMenu 是 MenuBar 的外观（顶层一项打开一块宽面板：二级为列标题、三级为条目，手机上列竖排）；Spotlight 是 CommandPalette 的外观（查询大字号）；SegmentedNav 是 Tabs 的外观（等宽分段、一个 1px 框）；NavigationRail、TabBar 是 SideBar 的外观，用 NavItem 新增的 Stacked 外观（LED 在大写小标签上方）；Toolbar 是 ButtonGroup 的外观（全宽条、1px 底线，NSH toolbar 的方向键漫游）。NSH v0.4.0 的 Submenu 在指针进入时立即打开、经过兄弟项立即关闭，没有开启/关闭延时和安全三角，其开合状态在私有 context 里不能受控；所以桌面子菜单由本库自己画：每一级是 NSH overlay（`anchor_beside`），开合由 T2.4 的 MenuAim 决定（停留 150ms 打开、离开 300ms 关闭、指针在当前坐标与子菜单近边上下端点构成的三角形内时暂缓切换），指针坐标取 `page_position`，子菜单边界取其 `on_layout`；键盘：菜单打开时焦点落在第一行，上下/Home/End 移动，Right 打开子菜单并聚焦其第一行，Left 关闭并把焦点还给父行，Return/Space 由行本身按下，Escape 由弹层处理。触屏仍用 NSH 的 sheet 与 Submenu（无悬停，返回行用 `nav.back`）。条目用扁平列表（`parent` 指向父项 id）。CommandPalette 组合本库 Dialog 与 NSH Command（搜索、过滤、上下高亮、Return 选择、空查询 Escape 关闭）；行高 44pt。StepsNav：已完成步骤可按下返回，当前与未来步骤不可按；桌面横排、相邻步骤间 1px 连线，手机竖排无连线。TableOfContents 组合 NavItem，层级每级缩进 12pt。AppSwitcher 是 NSH toolbar 里的方形磁贴（名称前两个字母等宽大写），方向键漫游、Return 选择。 ContextMenu：NSH v0.4.0 的 ContextMenu 只由副键点击与长按打开，没有键盘路径；本库把区域做成带名称（`label`）的 Group 焦点停靠点（桌面），获焦时 Shift+F10 或读屏动作 `show_menu`（writer 的 `nav.menu`）打开同一组条目，用受控的 NSH Menu 挂在区域下方（指针路径仍是 NSH ContextMenu，在指针处打开）。 第 1 轮审查后：安全三角区用 `measure()` 取子菜单的 page 坐标（与指针 `page_position` 同一坐标系；`on_layout` 只给父内坐标）；方向键、Home/End 与打开时的首个焦点跳过 disabled 行；子菜单按 parent ID 逐轮闭包收集，与条目顺序无关；MenuBar/MegaMenu 顶层 disabled 不打开；CommandPalette 输入框触控高度至少 44pt；NavBar 在手机上标题独占一行（返回与操作在上一行），桌面不变；Tab 文字截断、分段最小宽 0，窄屏不溢出到相邻分段；ContextMenu 演示区域名改为与输入方式无关的“Channel 3”。 第 2 轮修复（advisor：跨层事实没有归属）：每级的 aim 与唯一计时器（`Aim`，到期时间存信号，每次移动只在更早的截止时间才另设计时器）放进 `Levels.chain`；子菜单边界取 overlay 的 `on_position`（核心每次重新放置都报其在根视图中的框，锚点移动后三角区随之更新），按打开的行记录，换行即作废；进入任一子菜单取消所有上级的关闭，离开时所有上级开始 300 ms 关闭（三级菜单停在第三级时上级不关）；普通行与 disabled 行不参与 aim（停在普通行上按 300 ms 关闭延时关掉子菜单，disabled 子菜单行不打开）；“聚焦首行”是子级观察的信号，已由悬停打开的子菜单按 Right 也把焦点移入；时间取引擎的单调时钟 `nsh_core::time::now`，不用墙钟；删去未接线的 `MenuFocus`、`MenuOutcome` 与角色常量。NSH v0.4.0 的普通 Menu 没有 `disabled`（`nsh-base/src/menu.rs` 的 disabled 属于 ContextMenu），toolbar 悬停切换不看触发器：MenuBar/MegaMenu 的 disabled 顶层改为不包菜单的 disabled 按钮。手机上 NavBar 多于一个操作时收进一个菜单（`nav_bar.more`），返回与单个操作标签可截断（Button 的标签在受挤压时截断）；Tabs、SegmentedNav、MenuBar 在非桌面放进横向 ScrollArea，分段最小 44pt，超出时横划，平台在焦点移动时把聚焦的标签滚入视野。
- A65 数据展示 3/3（T5.14）：StatCard 无框，Default 外观名称在上、数字居中、变化在下，Inline 外观名称在行首、数字与变化在行尾；KpiStrip 组合 StatCard（Default），桌面横排、手机每行两个，之间只用间距；变化以减号开头为下降（writer 的 `stat.down`），上升用强调色；读屏一句读完名称、数字与变化。Comparison 只用间距成格，列名下一条 1px 线，含/不含用勾与短横（读屏为 writer 的 `compare.yes/no`），Recommend 外观把末列标为强调；比可用宽度宽时横向滚动。DiffViewer 包装 NSH 的 DiffView（Unified/Split 两种外观，绿红部件改为主题：新增行 muted 底与强调色 `+`，删除行降为 muted-foreground）；NSH 的 DiffView 不暴露读屏内容，所以本组件用与 NSH 相同的 imara-diff 直方图算法与 git 行启发式算出改动行，读屏逐句读出（`diff.added/removed`）。JsonViewer 用 serde_json 解析到本库自己的 `Json`（自写 serde visitor，对象键按原文顺序），组合本库 Tree 的等宽外观，首层展开，标量按 JSON 原文、容器显示个数（`json.items/keys`），选中发 JSON Pointer；解析失败显示 writer 的 `json.invalid` 与出错位置并记 error 日志。LogViewer 用 NSH `virtual_list`（十万行只建可见行，`follow_end` 在末尾附近时跟随新行，初始滚到最后一行），时间、级别（三字母等宽码 `log.*`）、消息三列等宽，debug 行文字降为 muted-foreground；最后一行不在视野内时右下角出现「跳到最新」按钮（`log.latest`，滚动遵守 reduce-motion）。GanttChart 名称列固定，日期横向滚动，任务条 1px 框，`today`（从 1 起，0 不标）一条 1px 强调色竖线；结束早于开始按一天画；读屏读出任务名与起止日（`gantt.bar`）。新依赖：imara-diff 0.2、serde、serde_json（与 NSH 自身所用相同）。 第 1 轮：Comparison 的勾/横在绘制闭包内读 `included`，同一格包含状态变化即重画。JsonViewer 用 serde_json 的 `RawValue` 逐层取原文，标量显示源文本（`1.2300`、大整数、`A`、`1e3` 不变），只有对象的键解码。DiffViewer 设 NSH `expand_all`，不出现折叠分隔行，被读屏隐藏的子树里没有可操作项。Comparison 与 GanttChart 的横向滚动用基础组件 ScrollArea（Horizontal，名称即组件标签），在 macOS 与 web 上溢出时是 Tab 停靠点。GanttChart 的日序号用等宽 `value`；朗读的起止日与画出的条一致（起始日至少 1）；今日竖线从日序号行下方开始。NSH 的动画滚动固定 300 ms（`nsh-core/src/scroll.rs`），无时长参数，超出 80–240 ms，LogViewer 的“跳到最新”改为立即跳转。manifest 的依赖加上同文件内组件体直接调用的其他组件构造器（`ely-checks scan` 的 `calls`，别名除外），KpiStrip 依赖 StatCard。 第 2 轮审查后（顾问根因：每个缺陷都依赖一条未被测试打破的不变量）：DiffViewer 不再包 NSH DiffView（其行号栏在桌面与触屏都绑定按压选行，且无只读模式），改用库自己的 `headless::diff::rows`（含未改行与双侧行号）和 `split` 在命名 ScrollArea 中逐行绘制：每行一个读屏条目（Added/Removed 前缀），无任何按压；新增行用 muted 底 + 1pt 强调色竖线，文字与符号用 foreground，删除行用 muted-foreground，均为已检查的配对；去掉 `language`（不再高亮）。JsonViewer：去掉 `expect`，二次解析失败、同一对象内重复键、超过 128 层嵌套都作为错误报告，位置换算到整个文档；新 source 视为新文档（展开与选中重置），标量文档初始不选中。LogViewer：列表是命名 region，有行时是 Tab 停靠点；“Jump to latest”只在有行且最后可见行之后还有行时显示；空日志首次填入时跳到最新行。GanttChart：起始日为 0、结束早于开始、超出跨度、today 超出跨度或超过 1000 天都显示错误文案并记日志，不再静默修正。Comparison：某行值数与列数不符时显示错误文案；行、列、KpiStrip、Gantt 任务按位置而非名字作 key，同名项保留为两项；功能名与列名单行截断。StatCard：变化全为 0 时用 muted-foreground，读作“无变化”。
- A66 浮层与对话（T5.16）：合并为 Variant：AlertDialog、FullscreenModal、Drawer、Sheet、Overlay 是 Dialog 的外观（AlertDialog 只由取消、确认、Escape 或返回键作答，背板不关闭；FullscreenModal、Drawer、Sheet 带关闭按钮；Drawer 桌面从右侧、手机全屏；Overlay 无面板，由应用关闭）；HoverCard、Callout、Coachmark 是 Popover 的外观（HoverCard 悬停或键盘焦点打开，触屏按压切换；Callout、Coachmark 用强调色描边；Coachmark 初始打开，由 Done、Escape 或返回键关闭）；Banner、Notification 是 Alert 的外观；Snackbar 是 Toast 的外观（桌面底部居中）。ActionSheet 组合 Sheet，每个动作一行 48pt（Large 按钮）；Lightbox 组合全窗 Dialog，箭头在首尾停住，Left/Right 切换；NotificationCenter 列出 Notification，空时显示空状态；InlineConfirm 原位确认。Tour 每步一个 NSH popover，只由 Skip、Done 或 Escape 结束：NSH 把刚打开的下一步 popover 收到的同一次按压记为 press outside，若按 press outside 结束，Back 会关掉整个导览。弹出层动效：进入 200 ms，退出 160 ms，opacity 过渡。Lightbox 演示图为项目自制单色半调印刷图（`apps/gallery/assets/{knob,fader,pads}.png`）。第 1 轮修复：手机上 AlertDialog 不响应下拉关闭；Dialog、Alert（含 Banner）的命名面板用 Group 角色，iOS 才把其中的按钮作为独立元素（NSH iOS 把命名的非容器视为单个元素），挂载时用 `announce_for_accessibility` 通报；Toast 不给 NSH toast 根（Alert 角色）命名，消息出现时通报，Undo 在退场中不再触发；Lightbox 只在打开时响应 Left/Right，空列表不显示计数并记错误日志；HoverCard 的指针与键盘焦点各自保持打开，触屏宽至少 44pt；底部面板最高 90% 窗口，ActionSheet 的动作在 ScrollArea 中滚动；Popover 系列与 Tour 进入 200 ms、退出 160 ms。 第 2 轮（顾问根因：浮层各行为挂在顺手的边界上）：打开期间的行为都挂在 `open` 上——Lightbox 的 Left/Right 经 `bind_while(open)` 只在打开时绑定；Dialog 在 `open` 上升沿通报标题（关闭退场中重开也通报），标题为空记错误日志。HoverCard 的休止计时器在触发时按“指针在触发器或卡片上、焦点在触发器或卡片内”决定开合，键盘从触发器 Tab 进卡片不再关闭；触屏按压切换。Coachmark 与 Tour 共用 `guided_closes`：只接受 Escape/返回键，不接受误触外部、触发器或背板（表驱动测试）。Popover 触发器与 Tour 步按钮非桌面最小宽 44pt。
- A67 日期时间（T5.17）：合并为 Variant：DateRangePicker、DateTimePicker 是 DatePicker 的外观（区间桌面并排两个月，第二次选择关闭；日期时间在日历下加时间字段，弹层保持打开）；YearPicker 是 MonthPicker 的外观（12 年一页，箭头翻页）；DayView 是 WeekView 的外观（一天）。Calendar 用 NSH `calendar`，由库的 `renderItem` 画月名、星期（writer 文案）和等宽数字，触屏日格 44pt，读屏名为 NSH 日格按钮的 ISO 日期（NSH v0.4.0 在 `calendar.rs` 固定，无属性可改，库不再加读不到的子节点名）。DatePicker 不用 NSH `DatePicker`：其触屏 sheet 入场固定 280 ms（`nsh-base/src/popup.rs` `SHEET_IN_MS`，不可配置），超出 240 ms；改为库的 trigger + NSH `popover`（进出 160 ms opacity）+ Calendar，桌面与手机同为弹层。同一 sheet 也在触屏上承载 NSH 的 Select、Combobox、Listbox 与 Menu（T5.03 Select/Combobox、T5.15 Menu 用到），这是已提交项的未决问题，记于此处。NSH v0.4.0 的 Calendar 不公开聚焦日格的方法（`focus_days` 为 crate 内），弹层打开时焦点留在 trigger，Tab 依次经过上月、月份、年份、下月到日格（两个月时为上月、下月）。TimePicker 用 NSH `time_field`，分段等宽，键盘焦点段用强调色。MonthPicker 用 NSH `radio_group`（一个 Tab 停靠点，方向键一维移动并选中，按 WAI-ARIA 单选组），三列四行。本地时间与 NSH 日历一致：原生用 chrono `Local`，web 用 NSH 宿主的 `localOffset`（`headless/clock.rs`）。WeekView 每小时 48pt，刻度 `firstHour`–`lastHour`（默认 8–20），重叠事件分道并排；事件是按时间排序的 Tab 停靠点；时间无效（结束不晚于开始、跨天、无法解析）的事件不画，日志报错并在上方显示 `schedule.invalid`；完全在刻度外的事件不画，记 info 日志；当前时间为强调色 1pt 线，每 60 s 更新。手机上周视图每天至少 96pt 宽，横向滚动。AgendaView 按日分组，今天的标题为 `agenda.today`，空时显示 `agenda.empty`，行在触屏 44pt。TimezonePicker 组合 Select（长列表带搜索），数据为 chrono-tz 的 IANA 库中九个区域目录下的名称与 `UTC`（含 backward 链接名，如 Europe/Kiev，均为有效 IANA 名），按当前偏移再按名称排序。Countdown 组合四个 Counter（天位数随值，时分秒两位），每秒更新，读屏读组标签（`countdown.left` / `countdown.done`），到点对同一 `until` 只报一次 `onEnd`。 第 1 轮修复：触屏日格之间无间距、面板内边距 4pt，七格 308pt，320pt 手机放得下；DatePicker 系列的 trigger 读作“字段名, 当前值”（NSH 按钮无 value 槽，与 InlineEdit 一致）；TimePicker 触屏每段 44×44pt；WeekView 手机上外层纵向、内层横向 ScrollArea，触屏事件至少 44pt 高，时间精确到秒（不足一分钟的同日区间也画）；TimezonePicker 改为库的 trigger + 160 ms popover + NSH Command（顶部搜索，Return 选，Escape 关），不再经过 280 ms sheet；MonthPicker 选中格悬停改为内侧前景色 1pt 线（A55 已核对的对）；AgendaView 改用 `virtual_list`，10 万条只挂可见行；Countdown 对每个 `until` 各报一次（A→B→A 共两次）。 第 2 轮修复（advisor：按画出的框而不是时间分道）：横向 ScrollArea 从保持自然尺寸的内层量高度（原先量到被拉伸到 0 的外层，320pt 手机日程不可见；Comparison、GanttChart 同受益）；事件框先按刻度和最小高度（触屏 46pt 含 2pt 间距，桌面半小时）算出，再按框是否重叠分道，日宽按当天最多道数 × 道宽（触屏 46pt、桌面 32pt）；时间带秒时显示和读屏都到秒；起始日期或刻度无效时显示 writer 错误文案，不再静默替换；DateTimePicker 先设时间再选日期时，时间并入所选日期。
- A68 图表（T5.18）：全部建在 NSH `plot` 上（Rust 侧 `Rows::from_columns`、`TickFormat::from_fn`、`RowText::from_fn`）。合并为 Variant：AreaChart 是 LineChart 的外观（线下 muted 面积到 0）；StackedBarChart 是 BarChart 的外观（同一 `stack`）；DonutChart 是 PieChart 的外观（内半径 44%，中间等宽总数）；BubbleChart 是 ScatterChart 的外观（1pt 强调色圆环，半径 4–20pt 按 `size`）。Heatmap、RadarChart 独立。系列墨色依次为强调色、前景、muted 前景，循环；饼图末片若与首片同为强调色则改用前景，相邻片不同色，片间 0.02 rad 间隙，片名在边外。Heatmap 不用连续色阶（插值色不在主题调色板内，快照对比度检查按调色板判定），值域四等分为 muted、muted 前景、前景、强调色四档（`OrdinalScale`，颜色在闭包内 `resolve`）。轴文字为小号等宽 muted 前景，网格 1pt border。键盘与指针由 NSH plot 逐行/逐点/逐格移动，读屏与右上角读数给出该行（`chart.row`/`pie.slice`/`scatter.point`/`bubble.point`/`heatmap.cell`）；读数通过响应式 `accessibility_value` 传入，不触发图表重建。数据不合法（系列长度不符、非有限数、饼图负值、热力图格数不符）时不画图，日志报错并显示原因文案；全空显示 `chart.empty`。NSH plot 无虚线描边，系列靠墨色与线宽（雷达首系列 2pt，其余 1pt）区分。动效 `plot_motion`：出现 200 ms、更新 160 ms、悬停 120 ms，减少动态时 NSH 立即落位。RadarChart 的方形绘图区左右各留 40pt、上下各留 16pt 放轴名（单元测试确认 Small 尺寸下轴名不越界）；非桌面上 Large 按 Default 绘制（240pt + 80pt = 320pt），在 320pt 宽手机上不越界（单元测试）。 第 1 轮修复：BarChart、StackedBarChart 合并为 LineChart 的外观（Bars、Stacked），共用同一绘制代码后 #3 量得 81.2%，按规则合并；六种图只在结构（错误、空、序列数、尺寸）变化时重建 plot，数值、类目、刻度随 NSH plot 的 `data`、scale、axis `format` 原地更新（160 ms update），键盘位置保留；触屏上图由 NSH 响应者系统接住手指（`claim_touches` on start，仅非桌面），按下时测量自身页面位置，按 plot 的布局（点、带、网格、扇区、辐条、散点域）取手指下的行，读数在抬手后保留（plot 自身的空 hover 在触屏上不清读数）；NSH plot 的悬停标记只跟指针和键盘，触屏只更新读数行；左侧按最宽刻度留出 y 标签空间（10pt 等宽每字 6pt 加 8pt），下方留 20pt；散点两轴域为数据范围，触屏与绘制同域；Heatmap 行列按位置作 band 键，同名行列各自成格，轴用名称；格子四档为 border、muted-foreground、foreground、primary（对背景均有已核对的 3:1），悬停为 2pt 内侧背景色环；面积图先画全部面积再画线；饼图零值不占配色序，可见相邻片不同色；数字格式按字符串分组，任意大小精确；Web 上焦点或手指在图中时用 `announce_for_accessibility` 播报读数（NSH Web 把读数放在 role=img 的 aria-valuetext，不播报）。 第 2 轮后：NSH v0.4.0 的 plot 悬停只认鼠标（`on_mouse_move`），无触摸悬停、受控悬停或命中测试 API，触屏选取是绕开这一缺口的库内几何（`Picker`）；库自己给出纵轴的 nice 域与刻度（`tick_values`），左侧留白按实际刻度文字算，名称截到 16 字（宽字符记双宽），不再依 NSH 默认；`Picker` 只在行或尺寸变化时布局一次，手指移动只查表、不分配；饼与环的选取按画出的内外半径，洞与圈外不选；柱与堆叠柱的纵域含 0 与最高堆；手指只在横向移动 10pt 后认领，纵向留给外层滚动，轻点另走 press；行数缩到当前行之外时放下并报 `Hover(None)`；抬手或中止时停止 Web 播报；饼片名随数据原地更新。 第 3 轮后：堆叠柱按符号分两个 NSH stack；空图与零值片清读数；轻点只播报一次；饼图总量先按最大值缩放再求和，有限大值不溢出。
- A69 图表 2（T5.19）：Sparkline、Treemap、SankeyChart、FunnelChart、GaugeChart、ChartLegend、ChartTooltip 各自独立；Histogram 与 CandlestickChart 是 BoxPlot 的外观（#3 量得三者区间绘制重合 82.8%，按规则合并，原名以别名导出）。全部建在 NSH `plot` 的 rule、bar、dot、treemap、sankey 标记与库自身 ProgressRing/ProgressBar 的 UI 线程缩放上。Sparkline 2pt 线，末值点强调色，读屏为 `sparkline.summary`。Treemap 用 NSH 的 squarify 布局，触屏取格移植同一算法（NSH 不公开格子位置），格子墨色按 PieChart 规则相邻不同。SankeyChart 的节点位置 NSH 不公开，且 NSH plot 键盘沿 x 轴移动而 sankey 无 x 轴：焦点在图内时 Left/Right 逐节点移动，触屏单击到下一节点；有环时显示 `sankey.cycle` 不画图。GaugeChart 为 270° 弧，值超出 min–max 时显示 `gauge.out_of_range` 不画。FunnelChart 每级为全宽条按比例 ScaleX（左原点，UI 线程），读屏 `funnel.step`。CandlestickChart 的高低值不包含开收时显示 `candle.invalid`。ChartLegend 每系列一个切换按钮（`legend.show`/`legend.hide`，触屏 44pt）。ChartTooltip：NSH v0.4.0 无 live region 设置，读数每次变化用 `announce_for_accessibility` 播报。 第 1 轮修复：Candlestick 涨跌实体放进同一 NSH stack，与影线共用 band 的唯一槽位；BoxPlot/Histogram 的统计先按最大绝对值缩放，有限大值不溢出；Treemap 墨色按排序后的相邻关系分配，名称随数据原地更新；Sparkline 读屏摘要取首末与极值，末值点强调色；Funnel 条左对齐、不超过轨道，首级为 0 时显示 `funnel.first_zero` 不画。 第 2 轮（顾问根因：逐个表达式补溢出治标不治本）：所有图表的数值检查走 `headless::chart::invalid` 一条规则——非有限数报 `chart.not_number`，有限但绝对值超过 `MAGNITUDE`=1e150 报 `chart.out_of_range`，因此任何和、差、份额、NSH 的 `hi - lo` 都保持有限；两端在 f64 中分不开（`meet`，相对差 ≤1e-9）时按 `reach`（1 或值的百万分之一）向两侧展开，近 1e150 的相等或差一个 ulp 的值也得到有限且分开的域，直方图分箱同用此域。Treemap 不再声称邻块异色（三种墨水在五邻环上不可能保证），改为所有块用强调色、2pt 底色缝隙分隔，块名用 `primary-foreground`（已测对）；块名通过 NSH treemap 的响应式 `label` 更新，改名不重建。BoxPlot 每组最多画 8 个离群点时取离中位数最远的 8 个并记日志，读数仍列出全部离群点。 第 2 轮补充：Treemap 每项读数在数据变化时算一次，手指移动只取共享字符串。
- A70 媒体播放与编辑（T5.20）：合并为 Variant：VideoPlayer、MiniPlayer 是 AudioPlayer 的外观（同一 NSH `video` 元素，音频只出声；视频 16:9 画面在上；Mini 为一行：播放、标题、时间、下一首），Playlist 是 List 的外观（新增 `current` prop，当前曲目强调色并在读屏名后加 `playlist.playing`）。播放器的进度条不用 NSH `slider`（它每次取值都用布局移动滑块，播放时违反动画期间不重排），改用库的拖动模型：滑块和填充在 UI 线程按测得的轨道宽度移动，播放进度事件之间按 QUICK 缓动；文件未载入或失败时进度条禁用、不是 Tab 停靠点，失败显示 `player.error`。四个新字形（上一首、下一首、扬声器、静音），读屏名取 `player.*`。Carousel 用库的平移（UI 线程跟手，过宽度 20% 翻页，ENTER 回弹），受控 `index`，聚焦时左右键翻页，两侧箭头和圆点。ImageGallery 用 Grid 缩略图（每个读作 `gallery.open`），按下在 Lightbox 打开，关闭由平台把焦点还给最后的焦点。ImageCropper 的裁剪框四边由平移手势经 `interpolate` 在 UI 线程跟随，结束时才落定并报 `CropBox`（0–1 的比例）；方向键移动 1%，Shift+方向键改大小；比例选择 Free、1:1、4:3、16:9，Reset 复原。NSH v0.4.0 的 `video` 的 `src` 只能是 URL（只有图片和字体可作为资源导入，A58），播放器演示从公开仓库取 `apps/gallery/assets/drive.m4a`（ffmpeg 生成的 20 s 双正弦音）与 `trace.mp4`；ImageGallery 的六张图为同风格的网点印刷（新增 cables、desk、monitor）。headless 不播放媒体，播放顺序和真实拖动留到 §8。 第 2 轮：虚拟列表（List 各外观及其别名）是一个 Tab 停点，上下键、PageUp/PageDown、Home/End 移动当前行并滚入视图，Return/Space 按下它（`style/roving.rs`），当前行在列表持焦点时显示焦点环；裁剪框的最小边不超过画面，锁比例时 Shift+上下键沿比例改大小，挂载与布局变化不发 Change；Carousel 页点放不下时换行；ImageGallery 的图按格宽等比缩放。 第 3 轮：列表取得焦点或滚动使当前行离开视图时，当前行移到视图内第一个已送达的行；Return/Space 只按已送达的行；行本身显式不作停点（web 上可按的视图默认是停点）。锁比例取格内能放下的最大该比例框，布局变化后重新套用比例。缩放把手的触区不超过裁剪框的外半边，角标画在裁剪框的画布里，移动时随框走。Carousel 按手势本身的位移（PanEvent.translation）判断翻页，取消的手势回到原位。播放进度帽在拖动中也限制在轨道内。
- A71 媒体播放与编辑 2/2（T5.21）：Scrubber 是独立的进度条（库的拖动模型，UI 线程跟手，落定才报 `Change`，读屏值为 `player.time`），VolumeControl 是它的外观（前加静音键，静音记住上次音量再按恢复，读数为百分比，新键无需文案）。PlaybackSpeed 组合 SegmentedControl，每档读作 `speed.option`；SubtitleTrack 组合 RadioGroup，第一项为 `subtitle.off`，值为空表示关闭，与 Off 同名的轨记日志并略去。MediaControls 组合 IconButton、Scrubber 与 VolumeControl，所有状态由应用持有（`playing`、`expanded` 为状态布尔，A22），手机不显示音量（交给硬件键）；三个新字形：全屏、退出全屏、切换摄像头，读屏名取 `controls.*`、`camera.switch`。ImageCompare 的分隔线由拖动模型在 UI 线程移动，after 一侧用外层与内层两个反向平移裁出，不改布局；宽度变化时重建这两层。NSH v0.4.0 没有摄像头取景 API，只有系统图片选择器（`Picker.pickImages`，iOS 为 PHPicker 照片库），Rust 也不能从字节构造 `ImageSrc`：CameraCapture 的取景框显示应用给的 `photo`（演示经选择器取图并用 `blob:` URL 显示），没有照片时显示 `camera.unavailable`；实时取景是 NSH 缺口，列入最终报告。演示新增两张同风格网点印刷（wave-original、wave-edited）。 第 1 轮修复：SegmentedControl 在非桌面时每段水平内边距 4pt、文字单行截断，五档速率在 320pt 行内不裁切；Scrubber 的轨道不再带边框（Small 的 2pt 填充可见），读数按当前最大值的最宽文字定宽（读数变长不再挤窄轨道），滑块跟随已夹紧的比例（拖过两端停在端点）；VolumeControl 读数与读屏值为“70%”，取消静音按当前最大值夹紧，最大值非有限或不大于 0 时控件禁用；进度读数显示夹紧后的值；ImageCompare 两侧标签各限半宽、截断，某侧被完全遮住时其标签淡出，未给名称时用 writer 的 `compare.before`/`compare.after`，触屏高度至少 44pt；SubtitleTrack 跳过名为 Off 或空白的轨道并记错误日志；CameraCapture 在 NSH 报图片加载失败时回到“无画面”状态、读屏名带该状态（headless NSH 不解码图片，加载失败路径在 §8 目标上验证）；演示的切换镜头按钮接上处理；测试补键盘（PlaybackSpeed 方向键与空格、MediaControls 音量）与指针（ImageCompare 拖动）路径。 第 3 轮：ImageCompare 的角标未给名字时画写手的 After/Before；分隔线与把手在拖过边缘时也限制在框内。Scrubber 的读数与读屏按规整后的范围（无效最大值读作 Loading）。SegmentedControl 一行放不下时换行，PlaybackSpeed 的多档速率都可触达。CameraCapture 的照片载入成功前 Use 不可用，载入失败仍显示 Retake；demo 在替换照片与卸载时释放 object URL。
- A72 文件与上传（T5.22）：10 个名字由 5 个组件承担。FileUpload 走 NSH 的系统打开对话框并收拖放文件（`on_file_drop`），Dropzone、ImageUploader 是它的外观；只收 `accept` 允许的类型，被拒的个数报 `file.rejected`。NSH 0.4.0 在 iOS、Android、Web 上没有通用打开对话框（只有图片选择），这三处按下 Choose 显示 `file.pick_failed` 错误，不伪装成功；NSH 的图片选择（`pick_images`）只给字节不给路径，与本组件报路径的 `Pick` 事件不符，故 ImageUploader 在这三处同样报错，手机上只收拖放（iPad）或不可用。FileList 是虚拟化的 FileCard 列，UploadProgress（顶部合计 `upload.total` 与 ProgressBar）和 AttachmentBar（横向 ScrollArea 里的 Compact 卡片）是它的外观；AttachmentBar 溢出时其具名滚动区按 A20 是 macOS/Web 的一个 Tab 停点。FileCard 的 Retry/Remove 按意图显示（A55、触屏常显）。FileBrowser 是 Breadcrumb 加虚拟化列，文件夹打开、文件选中。FilePreview 按文件名判类型显示图片、视频、音频、文本或在平台 web view 里显示 PDF，PdfViewer 是其 PDF 外观；Android 的 web view 不渲染 PDF，那里显示文件名和 Open（交给系统应用）。 第 2 轮：FileList 各外观与 FileBrowser 是一个 Tab 停点（`style/roving.rs`，同 A70），上下键（AttachmentBar 为左右键）、PageUp/PageDown、Home/End 移动当前行，Return/Space 按下，Delete/Backspace 移除当前文件，r 重试失败的文件；AttachmentBar 改为横向虚拟列表。FileCard 是按钮角色，`disabled` 时不可聚焦也不可按，列表里由列表持键（`active`），其次要操作在悬停、焦点、按下、当前行或滚到列表中段（`near`）时显示，Compact 的 Remove 同样按意图显示；失败说明用 foreground。FileBrowser 选中行报 `selected`，以左侧 2px 强调色竖条区分（悬停只换底色）。UploadProgress 的合计随文件变化，总进度按全部文件平均（未开始的算 0）。原生路径不做 `%XX` 解码，只解码 `file:` URL；单文件控件多出的文件报 `file.extra`，与类型被拒分开。NSH Web 不接系统文件拖放，Web 上 Dropzone 显示 Choose files 而不是 Drop files。NSH 的 `open_url` 拒绝 `file:`、`asset:`、`blob:`、`data:`：无预览的本地文件在桌面上用 `reveal_path` 显示 `file.reveal`（在文件管理器中选中），手机上不给按钮；只有其他应用能开的 URL 显示 Open。图片与网页载入失败时显示 `file.preview_failed`。
- A73 编辑器 1/2（T5.23）：MarkdownEditor 是 CodeEditor 的 Markdown 外观（源码在左、预览在右，手机上预览在下；预览用 NSH `text_view`，代码块用本库 CodeBlock）；其余 6 个各自独立。CodeEditor 用 NSH `editor`（键盘为 NSH 键表：方向、Home/End、Page、Tab 缩进；行号与语法高亮为 NSH 自带）。RichTextEditor 用 NSH `rich_editor`（starter + history + markdown 插件），文本两向都是 Markdown，工具栏为大写格式切换（Bold、Italic、Heading、Bullet list、Numbered list），NSH starter 键位 Mod-B/Mod-I/Mod-Shift-7/8 同样可用；无法解析的 Markdown 显示 `rich.invalid`。MentionInput 是文本框加建议列表：输入 `@` 后按前缀过滤 options，上下与 Return 选，Escape 关，选中后插入 `@名字 ` 并报 Mention；不用 NSH rich_editor 的 suggestion 插件（其弹层由应用自建，且 MentionInput 的值是纯文本）。EmojiPicker：NSH v0.4.0 无表情选择器，数据用 `emojis` crate（Unicode CLDR 名称与分组），分组为 NSH toolbar 中的 9 个标签，网格是 NSH radio_group（一个 Tab 停靠点，方向键移动），读屏名为 CLDR 英文名。ColorPicker 组合 NSH color_area（明度与彩度）、color_slider（色相）与 color_field（十六进制），值为不透明 `#rrggbb`。CurveEditor：NSH 无曲线编辑器，用 canvas 画折线，断点拖动用绑定的 pan 值在 UI 线程平移、松手才重录折线；键盘 PageUp/PageDown 选点，方向键移 0.01、Shift 加方向键移 0.1；点须 x 递增、首末点 x 为 0 与 1、y 在 0–1，否则显示 `curve.invalid`。
## 当前计划：前置（lead 模式）

每条格式：编号 条目 ｜ 完成标准 ｜ 依赖 ｜ 文件。verify = `cargo verify`（V0.1 建）。

- [ ] V0.1 verify：一条跨平台命令 `cargo verify`（Rust xtask，无 shell 脚本），依次跑格式与 lint（`cargo fmt --check`、clippy `-D warnings`）、构建、测试（`cargo test`、`tools/*` 的 unittest）、一次真实运行（gallery 的 headless `nsh test`）、机械规则（手写源码单文件 ≤ 1000 行；注释 ≤ 1 行，文档注释除外；无未使用代码）、manifest 与源码一致、`ely-checks check`。可在多个 worktree 同时跑，不扫 `.cindy-worktrees/`。CI 在 windows、macos、linux 各跑一遍。把命令写进 AGENTS.md「门禁」。｜ 标准：main 上 `cargo verify` 退出码 0；xtask 自测证明 1001 行文件、2 行注释各使其非 0（`cargo test -p xtask`）；`.github/workflows/verify.yml` 三个系统各调用 `cargo verify`。｜ 依赖：无 ｜ 文件：`xtask/**`、`Cargo.toml`、`Cargo.lock`、`.cargo/config.toml`、`.github/workflows/verify.yml`、`AGENTS.md`（只改门禁命令一行与 Commands）。
- [ ] V0.2 并行脚手架（D5）：新增一个组件或一组组件不再改任何既有共享文件。模块声明、`#[native_module]` 注册、别名、文案按任务分片（每条任务一个目录或文件，汇总处由构建生成或一次性预置 T5.20–T5.32、T6.001–T6.120 的全部入口）；`manifest.json`、`apps/gallery/catalog.ts` 改为 verify 时生成并校验，不入库（T7.1 再入库）；`manifest.py coverage <from> <to>` 检查编号段内每个名称都在 manifest 且 demo、test 存在。行为不变。｜ 标准：`cargo verify` 退出码 0；`git ls-files manifest.json apps/gallery/catalog.ts` 输出为空；xtask 自测：在某分片目录加一个 stub 组件文件后 `git status --short` 只列新增文件，且 `cargo verify` 仍通过。｜ 依赖：V0.1 ｜ 文件：`crates/ely-nsh/src/lib.rs`、`copy.rs`、`alias.rs`、`style/mod.rs`、`headless/mod.rs`、`crates/ely-nsh/build.rs`、`tools/manifest/**`、`tools/checks/**`、`apps/gallery/catalog.ts`、`apps/gallery/copy.ts`、`manifest.json`、`.gitignore`、`xtask/**`、`AGENTS.md`（Commands）。
- [ ] E1 环境复核：Mac 与 Omarchy 主机的克隆同步到 main，工具链（Rust 1.99.0、nsh v0.4.0、平台依赖）齐全；本机建好并启动一台 Android 模拟器（AVD，arm64 或 x86_64 镜像，gallery APK 能装能启）；Mac 上有可用的 iPhone 模拟器。｜ 标准：`python tools/env/check.py` 在本机退出码 0，逐项打印 windows、android 模拟器、mac、ios 模拟器、omarchy 的检查结果（凭据由环境变量给，缺则该项报错）。｜ 依赖：V0.1 ｜ 文件：`tools/env/**`、`AGENTS.md`（Hosts）。
- [ ] R1 基准设施修复（T2.10 条目下 5 项）。｜ 标准：每项一个先失败后通过的测试，`python -m unittest discover -s tools/bench` 与 `cargo verify` 通过。｜ 依赖：V0.1 ｜ 文件：`tools/bench/**`。
- [ ] R2 静态检查器修复（T2.7 条目下 5 项）。｜ 标准：每项一个先失败后通过的测试，`cargo test -p ely-checks`、`python -m unittest discover -s tools/manifest`、`cargo verify` 通过。｜ 依赖：V0.2 ｜ 文件：`tools/checks/**`、`tools/manifest/**`、`crates/ely-nsh/src/acceptance.rs`。
- [ ] R3 Omarchy 跟随（T4.3 条目下 2 项，已修未复审）。｜ 标准：两项各有会失败的测试，`cargo verify` 通过。｜ 依赖：V0.1 ｜ 文件：`crates/ely-nsh/src/omarchy.rs`、`crates/ely-nsh/src/style/omarchy.rs`、`crates/ely-nsh/src/style/themes.rs`、`apps/gallery/App.tsx`、`apps/gallery/App.test.tsx`。
- [ ] G1 闸门补测（D4）：Knob、Fader、Oscilloscope、Dialog、DataTable 在 linux/omarchy 主机上测量，结果并入 `docs/perf/gate.md`。｜ 标准：`python tools/bench/bench.py report gate` 的 linux、omarchy 行五个场景判定为 pass；任何 fail 或 undecided 写明根因（本库或 NSH）并回报。｜ 依赖：R1、E1 ｜ 文件：`docs/perf/**`、`tools/bench/gate.json`。

R5.*：修原条目下列出的未解决项，并让“已修、未复审”的改动过审。共同标准：每个未解决项有一个先失败后通过的测试，`cargo verify` 通过；确属 NSH v0.4.0 缺口而无法修的项，回报源码依据，由 lead 记入「提案」。共同依赖：V0.2。文件：该条目组件自己的 `headless/*.rs`、`style/*.rs`、demo 与测试（派发时列出），互不相交的可并行。

- [ ] R5.02 文本输入（MaskedInput 选区）
- [ ] R5.03 选择类（TreeSelect 平板键盘与读屏激活、Cascader 颜色对）
- [ ] R5.05 数值输入（RangeSlider 拖动夹紧、Stepper 受控与字形）
- [ ] R5.07 反馈与状态（Toast、Tooltip、ProgressBar 三项复审）
- [ ] R5.08 媒体与图像（Barcode 两项复审；自然宽项按 NSH 缺口处理）
- [ ] R5.09 布局原语（ScrollArea 溢出判断；按 NSH 缺口处理或修）
- [ ] R5.10 导航原子（MenuItem、StepIndicator、concealed 说明复审）
- [ ] R5.12 数据展示 1/3（EditableTable 四项复审；DataTable 选中行标记）
- [ ] R5.13 数据展示 2/3（Kanban、Floating IconButton 两项复审）
- [ ] R5.14 数据展示 3/3（DiffViewer、JsonViewer、GanttChart 五项复审）
- [ ] R5.15 导航（安全三角、祖先链、NavBar、TabBar、StepsNav）
- [ ] R5.16 浮层与对话（Tour、HoverCard、Overlay、InlineConfirm）
- [ ] R5.17 日期时间（WeekView 窄泳道、AgendaView 键盘）
- [ ] R5.18 图表 1/2（四项复审）
- [ ] R5.19 图表 2/2（Sankey、Gauge、Funnel、Candlestick、ChartTooltip、Treemap、Histogram 的数值边界）

## 0 启动（旧流程，已完成）

- [x] T0.1 创建 public 仓库 `ELY-Open-Source/ELY-NSH-Components`；`git init`；`.gitignore`。
- [x] T0.2 `PRD.md`、`AGENTS.md`、`TASKS.md`、组件清单入库；首个 commit + push。
- [x] T0.3 工具链：Rust 1.99.0；nsh CLI v0.4.0 装到本机、Mac mini 克隆、Omarchy 主机克隆的 `.tools/nsh`；各主机依赖检查与安装；target 构建主机与命令写入 `AGENTS.md`。

## 1 120FPS 闸门（PRD：正式开发前）

- [x] T1.1 工作区骨架：Cargo workspace；`crates/ely-nsh`（`#[native_module("ely-nsh")]`）；`style::tokens`（4px 网格、1px 线、圆角 ≤ 8px、1.5 倍留白、字号与行高阶梯、`Size` 三档）；闸门应用 `apps/gate`（TSX 入口，`rust` 指向 `crates/ely-nsh`）headless 与 windows 窗口测试通过。`headless/` 层随 T1.2 首个组件建立；TSX import 自 T1.2 起验证。
- [x] T1.2 Knob（0301）：headless（值、范围、档位、键盘、role/label）+ style（Canvas，动画值驱动旋转）；拖拽在 UI 线程；档位吸附。
- [x] T1.3 Fader（0305）：同 T1.2，线性行程。
- [x] T1.4 Oscilloscope（0344）：自绘波形，原生逐帧动画。
- [x] T1.5 Dialog（0181）：开合动画、焦点陷阱、桌面/手机适配。
- [x] T1.6 DataTable（0141）：虚拟化，10 万行，表头吸顶。
- [!] T1.7 帧率基准脚本：对任意组件 demo 驱动拖拽、滚动、动画；按 A24 汇总 FPS、帧时间 p95/p99、掉帧率；结果写入 `docs/perf/gate.md`。
  - 第 3 轮 reviewer 仍打回，未解决：(1) `gate.md` 没有 FPS 列，原生 JSON 的 `moving_fps` 未读，Android、web 不给 FPS；原生来源的掉帧列固定为“—”。(2) Android 轮询线程里 adb 或解析出错只结束线程，主线程不知道，可拿不全的逐帧样本判通过。(3) Android 用 gfxinfo 取整后的百分比判 < 1%，没用原始计数，0.995% 会判不通过。(4) web 的 tap 不检查状态变化；swipe 的前值在 `scrollIntoView` 之前读取。
  - 对 T1.8 读数无影响：各次运行日志没有线程异常；Android janky 占比离 1% 最近的是 0.73% 与 1.63%，取整不改判定；web 的 tap 后面紧跟等对话框出现的 dismiss，旋钮、推子的值不随滚动改变。四点留到 T2.10（基准设施）修。
- [!] T1.8 闸门测量：windows、web、android、ios、macos、linux、omarchy 全部实测，按 A31 判定，结果写入 `docs/perf/gate.md`。达不到的先查根因：在本库组件里就修；在 NSH 的自绘、动画、手势里就停止并报告，不绕过。
  - 已测（2026-12-05）：windows、macos、ios 模拟器（60Hz），android 与 web（Pixel 8 Pro 及其 Chrome，120Hz 与强制 60Hz）；读数在 `docs/perf/`，汇总在 `docs/perf/gate.md`。不通过：Android Dialog janky 1.64%（120Hz）、1.63%（60Hz）（A32）；web DataTable 无法触摸滚动（A34）；其余场景全部通过。按用户决定 A35 绕过两处缺口；未测项并入 T8.7：linux、omarchy、iPhone 真机，以及绕过后的 Android Dialog 与 web DataTable 复测。

## 2 规范基础与验收设施（PRD：前端界面设计规范、风格、帧率、动效、props 规则；验收设施前移到组件之前）

- [x] T2.1 风格 token 与设计规范：`style/tokens.rs` 补全（4px 网格、1px 细线、内外边距 1.5 倍、字号/字重/明度阶梯、圆角 ≤ 8px、单色底 + 一个强调色）；开源 grotesk + mono 字体入库；`docs/design-spec.md`：布局与信息（禁大框套小框、嵌套卡片、多余分割线、标语、副标题、次级标签、解释性文字；层级靠对齐与间距）、物理控件隐喻、风格禁令（渐变、高饱和、霓虹、重阴影与复杂阴影卡片、装饰插画、TE 商标/产品名/专有字体/界面复刻）、真实渲染验收流程。
- [x] T2.2 动效与帧率：`headless/motion.rs` 收拢时长（80–240ms）、缓动、档位吸附、reduce-motion；`docs/motion-and-performance.md` 首版（120Hz 下 120FPS、60Hz 锁 60FPS、跟随实际刷新率含 ProMotion 与 Android 可变刷新率、输入响应在合成层或渲染线程、动画期间无重排/无主线程分配/无同步 IO、长列表虚拟化）。
- [x] T2.3 按意图显示控件：`headless/intent.rs`（平时隐藏次要操作；悬停、聚焦、滚动靠近、开始操作时显示）+ 测试。
- [x] T2.4 桌面多级菜单：`headless/menu.rs`（开启延时、关闭延时、安全三角区、role、键盘、焦点）+ 测试。
- [x] T2.5 桌面/手机自动适配：尺寸与触控目标度量（移动端 ≥ 44pt）+ 测试。
- [x] T2.6 manifest 生成器（编号、名称、领域、依赖的基础组件、demo 路径、测试路径）与 #1 检查（条目 = 2640，名称差集为空）。
- [!] T2.7 静态检查器：#2（0361–2640 只依赖基础组件）、#9（props ≤ 8，口径 A22；无外观布尔参数）、#3 结构相似度（定义写入 A6）。
  - 第 3 轮 reviewer 仍打回，未解决：(1) #2 只检查属性名，`#[prop(default = { nsh_core::prelude::view(); 0.0 })]` 这类属性里的表达式不检查；独立文件里的组合别名不进 #2。(2) `components()` 收录单独带 `#[cfg(test)]` 的 `#[component]` 函数；`cfg(any(test, unix))` 被当成仅测试。(3) #3 把与顶层函数同名的任何标识符（如方法名 `label`）当成调用并接上该函数；与局部绑定同名的外部方法名（`.size(size)`）被归一为 `$`。(4) `acceptance_9` 断言恰好 5 个组件，`test_manifest.py` 断言 5 个固定名字，新增组件会让检查失败。(5) 别名在另一个文件时，manifest 的 deps 只取别名文件里的 `base::` 名字，丢了目标组件的依赖。
  - 影响：当前没有组合组件（0 个），#2、#3 对现有 5 个组件的结论不受影响；(4) 在 T5 加第 6 个组件时必须先修，(1)–(3)、(5) 在 T6 第一个组合组件之前修。
- [x] T2.8 gallery 应用骨架：按 manifest 加载每个组件的 demo，切换主题与 light/dark。
- [!] T2.10 基准设施：T1.7 脚本覆盖任意组件 demo 的动画、滚动、拖拽，按 A24 汇总。
  - 第 3 轮 reviewer 仍打回，未解决：(1) Android 汇总 0 帧、web trace 为空时 `share` 给出 100%，判 fail，应为 undecided（缺 60 帧事实，没有观测到坏帧）；(2) web 最后一帧呈现之后的序列一律记为 unknown，连明确的 `STATE_DROPPED`（affects_smoothness）也不计入下界；(3) 原生 end 标记后没有 perf 行时直接抛错，没有记为覆盖不足的 undecided；(4) Android `animator_duration_scale` 读回失败的抛错发生在 `try/finally` 之前，原值不会恢复；(5) `test_bench.py` 假定 `.tmp/` 存在，缺目录时一项测试报 `FileNotFoundError`。
  - 影响：`docs/perf` 现有读数不受影响（旧规则下的记录）；(1)–(5) 在 §8 的 T8.7 重测之前修。

## 3 主题（PRD：主题）

- [x] T3.1 十套主题 × light/dark，NSH cssVars 格式；对比度检查（正文 ≥ 4.5:1，图形 ≥ 3:1）。
- [x] T3.2 运行时切换主题不重建组件树；非 Omarchy 环境跟随系统 light/dark。
- [x] T2.9 （A42：在 T3.2 之后）快照与对比度设施：每个组件六个 target 截图快照、全部主题快照、对比度检查（正文 ≥ 4.5:1，图形 ≥ 3:1）。

## 4 Omarchy（PRD：Omarchy）

- [x] T4.1 Linux 上识别 Omarchy；启动时 `omarchy theme current` 读取主题与配色；路径与格式以主机 `omarchy-theme-set`、`omarchy-theme-color` 源码为准，不硬编码。
- [x] T4.2 映射为第 11 号动态主题 `omarchy`，light/dark 跟随；对比度不达标时保持色相调明度；读取失败回退最近的内置主题。
- [!] T4.3 inotify 监听，500ms 内所有运行中应用更新，不重启、不丢状态、不掉帧；`~/.config/omarchy/hooks/theme-set` 仅在用户开启后追加接入，不覆盖原内容；关闭跟随的设置项。
  - 未解决（第 3 轮复审）：(1) 被后来的选择取代的 Omarchy 读取，`Themes.set` 仍把 `omarchy` 存进 `ely-nsh.theme`，重启后又开始跟随；(2) gallery 启动时用读到的 id 再调 `Themes.set("omarchy")`，这次读取可能早于监听建立，其间完成的切换没有事件，gallery 停在旧主题直到下一次切换。第 3 轮后已修：`apply` 返回是否绘制，被取代时不保存；gallery 启动只显示库恢复的主题，不再调用 `Themes.set`，只有用户选择才调用。修复后 Windows 与 Omarchy 主机上 gallery headless 7/7、Rust 测试通过，但未经复审。

## 5 基础组件 0001–0360

每条完成定义：headless（状态、行为、role/label/键盘）+ style（token、Variant 零值默认、尺寸三档、props ≤ 8、无布尔外观）；按 T2.7 合并 Variant，原名以别名导出；状态过渡动效；桌面/手机适配；demo + 单测；manifest 条目；T2.9 快照（六 target、全主题、对比度）与 T2.10 基准通过；真实渲染检查。

- [x] T5.01 0001–0012 通用 · 按钮类（12）
- [!] T5.02 0013–0026 通用 · 文本输入（14）
  - 未解决（第 3 轮复审）：MaskedInput 只从改前、改后两段文字推断编辑范围；显示 `1211`（`##1#`）时，全选后输入原始 `121` 与删除最后一位得到同一对文字，按删除处理成 `12`。NSH v0.4.0 输入框的 `on_change` 只给文字，选区要另从 `on_selection_change` 记下改前的选区才能区分；未做。
  - 第 3 轮后修复、未复审：整框粘贴恰好填满掩码的已格式化值（`##1#` 粘贴 `1213`）按位置读取，往返不变；headless 测试覆盖。
- [!] T5.03 0027–0040 通用 · 选择类（14）
  - 未解决（第 3 轮复审）：(1) TreeSelect 非桌面强制 `Controlled(None)`，平板外接键盘时 NSH 的 Right/Left/Return 需要非空 `current`，方向键展开与 Return 选定都无效（A55 的说法不成立）。(2) 桌面上 TreeItem 自身的 Press（macOS AXPress 走这条路）只高亮不选定，读屏激活叶子不提交。(3) A55 颜色对漏了 Cascader 的 `ring` 在 `popover` 上；DataTable 选中行 `bg-accent` 与悬停/活动行的 `bg-muted` 在全部 20 个外观里取值相同，选中行没有其他标记，悬停他行看起来像第二个选中。(3) 的 DataTable 部分在 T5.12 前修。
- [x] T5.04 0041–0048 通用 · 开关与勾选（8）
- [!] T5.05 0049–0058 通用 · 数值输入（10）
  - 未解决（第 3 轮复审）：(1) RangeSlider 拖动中只夹住发出的值对，本地 `model.drag`（拇指画布、读数、命中区平移）不夹，拖过另一拇指时画面交叉、触控目标重叠；`DragModel` 在 Slider 约束前比较原始提议值，固定 `[20,20]` 时 End 键与向右拖都会发出未变的值对。(2) 初始 `value=null` 的 Stepper 传 `None` 给 NSH，NSH 进入非受控模式，应用拒绝后仍步进到 1、2。(3) Stepper 字形明暗用原始步长判断，NSH `Ctl::can_step` 先经 `numeric::steps` 取整有效步长，`step=1e-10` 时字形显示可增而原生控件已禁用。
- [x] T5.06 0059–0072 通用 · 显示与排版（14）
- [!] T5.07 0073–0086 通用 · 反馈与状态（14）
  - 第 3 轮（终审）未过的三项，已在终审后修复、未经复审：Toast 的读屏 alert 名称随当前 `message` 更新（此前停在打开时的文字）；Tooltip 按下隐藏后，焦点离开而指针仍在控件上时保持隐藏，直到指针离开（新增 `inside` 状态，焦点离开只在指针不在时清除按下标记）；分段 ProgressBar 的格子不透明度改为按值全亮或全灭（120ms 过渡），不再在 `[at-0.001, at]` 间线性混合出停留的半透明。对应无头测试已加：`Toast` 5/5、`Tooltip` 7/7。
- [!] T5.08 0087–0096 通用 · 媒体与图像（10）
  - 第 3 轮（终审）未过的三项：(1) 条码放不下时显示的值对读屏不可达（整体是 Image 角色）——终审后已修：失败时角色改为 group，值作为文字可被遍历，无头测试已加，未经复审；(2) 深浅极性按 HSL 明度判断，可能把高对比的一对颜色反过来——终审后已修：按 WCAG 相对亮度判断，单元测试加入黄/蓝一例，未经复审；(3) 在没有确定宽度的包裹里（如 iOS 375pt 上的 `alignSelf:flex-start`），条码按 528pt 自然宽排版、超出屏幕：NSH v0.4.0 布局对定宽叶子没有可压缩的最小内容宽度（A58），未解决，是 PRD“桌面与手机自动适配”的例外。
- [!] T5.09 0097–0110 通用 · 布局原语（14）
  - 未解决（第 3 轮复审）：ScrollArea 以包裹内容的视图边框盒判断是否溢出，绝对定位等越出该盒的内容不计入，实际可滚动时仍不是 Tab 停靠点。NSH v0.4.0 的滚动视图在滚动前不报告内容尺寸（`ScrollEvent` 仅滚动时发出，`on_content_size_change` 只属于文本输入），无法在不滚动时取得 `scrollable_overflow_rect`。
- [!] T5.10 0111–0120 通用 · 导航原子（10）
  - 未解决（第 3 轮复审）：(1) 手机上短 MenuItem 只有 44pt 高、宽 36pt；(2) 5 步的 StepIndicator 在 320pt 列中宽 380pt，第 5 个触控目标越界；(3) `concealed` 的说明称所有平台都是键盘停靠点，与 A20 不符。终审后已修：MenuItem 最小宽 44pt，StepIndicator 的连线可收缩到 4pt、触控目标不收缩，说明改为“NSH 给视图焦点的平台（A20）”，并加了对应 headless 测试；这些修复未经复审。
- [x] T5.11 0121–0140 通用 · 表单（20）
- [!] T5.12 0141–0148 通用 · 数据展示（1/3）（8）：DataTable（0141）、VirtualList（0147）虚拟化，10 万行快速滚动 120FPS。
  - 未解决（第 3 轮复审未过，以下四项在第 3 轮后修复并有 headless 测试，未经复审）：(1) 有 fixed 列时 `dump` 按显示序（fixed 列在前）而选区报定义序，编辑框读了别的列；改为按 NSH 的排序规则把定义序换成显示序。(2) 两格文字相同时切换选区不重置草稿；重置改为随选区本身。(3) 应用拒绝时一次 Return 因 NSH 的 BlurAndSubmit 报告两次；任一提交记下（格, 文字），同格同文字在草稿改动或下一次 Return 之前不再报告。(4) Escape 绑定 `When::Always` 在编辑框挂载期间一直生效，抢走应用的 Escape；改为只在编辑框内有焦点时绑定。
- [!] T5.13 0149–0155 通用 · 数据展示（2/3）（7）
  - 未解决（第 3 轮复审未过，以下两项在第 3 轮后修复，未经复审）：(1) Kanban 的泳道与卡片栈顶部按列序号存，`each` 按标题保留泳道，应用调换泳道顺序后旧顶部仍对应旧序号，落点按错的标题高度计算；改为按泳道标题存，headless 测试覆盖调换后向左拖放。(2) A55 的状态扫除让 Floating IconButton 悬停时把 primary 边框换成 foreground，对比表外的 foreground/primary 在暗色外观只有 1.77–1.96:1；悬停改为面内 3pt 的 primary-foreground 细线（primary-foreground/primary 在表内）。
- [!] T5.14 0156–0162 通用 · 数据展示（3/3）（7）
  - 未解决（第 3 轮复审未过，以下五项在第 3 轮后修复，未经复审）：(1) Split DiffViewer 左栏用了新文本的行号；改为左栏取旧行号、右栏取新行号，headless 覆盖 `abc/def` 前插一行。(2) 重写后的 DiffViewer 一次挂载全部行；改为 NSH `virtual_list`（命名 region，有行时是 Tab 停靠点），1000 行 headless 只挂载视野内的行。(3) JSON 出错位置：serde_json 的列按字节计；外层与嵌套都先按字节定位再换算为字符列，`{"名": }` 报第 7 列。(4) 标量根的空 JSON Pointer 与 Tree 的“未选中”冲突；根行内部 id 为 `$`，上报时仍为空指针，读屏选中状态随之更新。(5) Small 的 1000 天甘特图日序号溢出日期行；日序号只在每 k 天标一次，k 按最宽标签（Geist Mono 字宽 0.6 em）与日宽算出，单行不换行。
- [!] T5.15 0163–0180 通用 · 导航（18）
  - 未解决（第 3 轮复审未过）：(1) 指针在安全三角内落到普通行或 disabled 行时，子菜单不按 300 ms 关闭（三角命中清掉关闭期限，只对有子菜单的行安排接管）。(2) 键盘不保持祖先链：Right 进入第三级后指针离开，上级计时器到期仍关掉该级；只含 disabled 子项的分支按 Right 打开后 Left 关不掉。(3) 320pt 手机 NavBar：返回与“更多”按钮的标签仍越出按钮框、两者重叠；长返回加一个长操作时操作按钮只剩 32pt 宽。(4) TabBar 在 320pt 上 8 个短目的地时外框按比例收缩，44pt 链接相邻重叠 10pt，最后一个越出条。(5) StepsNav 不可用步骤读作可用按钮：第 3 轮后改用 NSH `disabled`（同时设交互与读屏状态），headless 证实 harness 拒绝按下未来步骤；此项修复未经复审。
- [!] T5.16 0181–0198 通用 · 浮层与对话（18）
  - 第 3 轮（终审）未过，未修：Tour 返回后立即按 Escape，正在淡出的上一步 popover 吞掉 Escape，不报 Close；桌面 HoverCard 由键盘焦点保持打开时，在触发器上按 Return 仍经 NSH TriggerPress 关闭；Overlay 外观仍响应 Escape 关闭（应只由应用关闭）；InlineConfirm 进入询问后焦点未移入问题（触发器被卸载），且询问期间的 Escape 绑定是全局的，焦点在外时也被它消费。
- [!] T5.17 0199–0210 通用 · 日期时间（12）
  - 未解决（第 3 轮复审未过）：(1) 手机窄泳道里 WeekView/DayView 事件的时间文字放不下时被截断，没有改为只读名称；(2) AgendaView 是 `virtual_list`，键盘只能在已挂载的行间移动，越过视野的行须先滚动才可达。第 3 轮后已修、未经复审：事件 Tab 顺序按开始时间而非泳道；横向区域铺满视野；Calendar 测试不依赖当前月份。
- [!] T5.18 0211–0220 通用 · 图表基元（1/2）（10）
  - 第 3 轮（终审）未过：堆叠柱正负值进同一 stack，负值画在正值上；数据清空或零值扇区消失后旧读数残留；Web 单击开启的播报不随抬手关闭；两片 1e308 的饼/环总量溢出成 inf 不画。终审后已修（未复审）：正负值分两个 stack 各从 0 堆叠；行或可见片消失时清读数并报 Hover(None)；轻点只播报一次、不开启持续播报；饼图按最大值缩放后求和。
- [!] T5.19 0221–0230 通用 · 图表基元（2/2）（10）
  - 第 3 轮（终审）未过，未修：±1e150 内的合法值在 NSH Sankey 布局（窄化为 f32）中成 inf/NaN，Gauge 的无障碍 min/now/max 窄化为 ±inf；Funnel 比值 1e150/1e-250 读作 inf%；四价均为 1e151 的蜡烛报“高低须包含开收”而非范围错误；ChartTooltip 不做数值校验（NaN 原样显示与播报）；Treemap 的拾取用未加 2pt 间隔、未吸附的格，NSH 丢掉的 <1pt 格仍保留读数，间隔里也能命中；Histogram 对 [0, 5e-324] 两箱宽度舍入为 0，最小值落入 [0,0)。
T5.20–T5.32 共同标准：`cargo verify` 通过；`python tools/manifest/manifest.py coverage <from> <to>` 通过（该编号段每个名称都有组件或别名、demo、单测）；每个组件 props ≤ 8、外观只由 Variant 控制（verify 内的 #9）；相似度 > 80% 的合并为 Variant、原名别名导出（verify 内的 #3）。共同依赖：V0.2。文件：该条目在 V0.2 分片里的目录、`apps/gallery/demos/<Name>.tsx`、`apps/gallery/tests/<Name>.test.tsx`、该条目的文案分片；要改既有基础组件文件时在回报里列出。文案由 writer 先按 key 写好。T5.20–T5.24 另依赖前一条（同取自 `wip/T5.20-T5.24`，同一个 dev 顺序做）。

- [ ] T5.20 0231–0237 通用 · 媒体播放与编辑（1/2）（7）
- [ ] T5.21 0238–0244 通用 · 媒体播放与编辑（2/2）（7）
- [ ] T5.22 0245–0254 通用 · 文件与上传（10）
- [ ] T5.23 0255–0261 通用 · 编辑器（1/2）（7）
- [ ] T5.24 0262–0268 通用 · 编辑器（2/2）（7）
- [ ] T5.25 0269–0282 通用 · 通信与协作（14）
- [ ] T5.26 0283–0292 通用 · 桌面系统与窗口（10）
- [ ] T5.27 0293–0300 通用 · 移动端专属（8）
- [ ] T5.28 0301–0316 硬件控件 · 物理控件（16）
- [ ] T5.29 0317–0330 硬件控件 · 显示器与仪表（14）
- [ ] T5.30 0331–0342 硬件控件 · 音序与节奏（12）
- [ ] T5.31 0343–0352 硬件控件 · 波形与信号（10）
- [ ] T5.32 0353–0360 硬件控件 · 硬件面板结构（8）

## 6 组合组件 0361–2640

每条完成定义：只用基础组件组合，不新写底层控件；交互部分有 role、label、键盘操作与状态过渡动效；按 T2.7 合并 Variant，原名以别名导出；props ≤ 8、Variant 零值默认、尺寸三档、无布尔外观；桌面/手机适配；demo + 单测；manifest 条目；T2.9 快照与 T2.10 基准通过；真实渲染检查。

T6 共同标准：`cargo verify` 通过（含 #2：只经 `crate::base` 组合基础组件；#3；#9）；`python tools/manifest/manifest.py coverage <from> <to>` 通过。共同依赖：V0.2、R2、T5.20–T5.32 全部 `[x]`。文件：该条目在 V0.2 分片里的目录、该 19 个名称的 demo 与单测、该条目的文案分片；不改基础组件，缺基础能力就回报 BLOCKED。T6 各条文件互不相交，可并行。文案由 writer 先按 key 写好。

- [ ] T6.001 0361–0379 金融交易 · 行情（19）
- [ ] T6.002 0380–0398 金融交易 · 交易下单（19）
- [ ] T6.003 0399–0417 金融交易 · 持仓与资产（19）
- [ ] T6.004 0418–0436 金融交易 · 研究分析（19）
- [ ] T6.005 0437–0455 金融交易 · 风控合规（19）
- [ ] T6.006 0456–0474 金融交易 · 账户与通知（19）
- [ ] T6.007 0475–0493 银行支付 · 账户总览（19）
- [ ] T6.008 0494–0512 银行支付 · 转账收款（19）
- [ ] T6.009 0513–0531 银行支付 · 银行卡（19）
- [ ] T6.010 0532–0550 银行支付 · 支付结算（19）
- [ ] T6.011 0551–0569 银行支付 · 贷款信贷（19）
- [ ] T6.012 0570–0588 银行支付 · 安全与开户（19）
- [ ] T6.013 0589–0607 电商零售 · 商品展示（19）
- [ ] T6.014 0608–0626 电商零售 · 搜索与发现（19）
- [ ] T6.015 0627–0645 电商零售 · 购物车结算（19）
- [ ] T6.016 0646–0664 电商零售 · 订单售后（19）
- [ ] T6.017 0665–0683 电商零售 · 营销促销（19）
- [ ] T6.018 0684–0702 电商零售 · 商家后台（19）
- [ ] T6.019 0703–0721 物流仓储 · 运单与追踪（19）
- [ ] T6.020 0722–0740 物流仓储 · 仓储作业（19）
- [ ] T6.021 0741–0759 物流仓储 · 库存管理（19）
- [ ] T6.022 0760–0778 物流仓储 · 运输调度（19）
- [ ] T6.023 0779–0797 物流仓储 · 配送末端（19）
- [ ] T6.024 0798–0816 物流仓储 · 报表与结算（19）
- [ ] T6.025 0817–0835 医疗健康 · 患者端（19）
- [ ] T6.026 0836–0854 医疗健康 · 问诊预约（19）
- [ ] T6.027 0855–0873 医疗健康 · 临床工作站（19）
- [ ] T6.028 0874–0892 医疗健康 · 检验影像（19）
- [ ] T6.029 0893–0911 医疗健康 · 用药药房（19）
- [ ] T6.030 0912–0930 医疗健康 · 健康监测（19）
- [ ] T6.031 0931–0949 教育 · 课程学习（19）
- [ ] T6.032 0950–0968 教育 · 课堂互动（19）
- [ ] T6.033 0969–0987 教育 · 作业考试（19）
- [ ] T6.034 0988–1006 教育 · 教师工具（19）
- [ ] T6.035 1007–1025 教育 · 校务管理（19）
- [ ] T6.036 1026–1044 教育 · 学习数据（19）
- [ ] T6.037 1045–1063 SaaS 后台 · 认证与入驻（19）
- [ ] T6.038 1064–1082 SaaS 后台 · 仪表盘（19）
- [ ] T6.039 1083–1101 SaaS 后台 · 用户与权限（19）
- [ ] T6.040 1102–1120 SaaS 后台 · 计费订阅（19）
- [ ] T6.041 1121–1139 SaaS 后台 · 设置与集成（19）
- [ ] T6.042 1140–1158 SaaS 后台 · 支持与运营（19）
- [ ] T6.043 1159–1177 开发者工具 · 代码与仓库（19）
- [ ] T6.044 1178–1196 开发者工具 · CI/CD（19）
- [ ] T6.045 1197–1215 开发者工具 · 可观测性（19）
- [ ] T6.046 1216–1234 开发者工具 · API 与数据库（19）
- [ ] T6.047 1235–1253 开发者工具 · 云资源（19）
- [ ] T6.048 1254–1272 开发者工具 · IDE 与终端（19）
- [ ] T6.049 1273–1291 音频/音乐制作 · 编曲与轨道（19）
- [ ] T6.050 1292–1310 音频/音乐制作 · 混音台（19）
- [ ] T6.051 1311–1329 音频/音乐制作 · 乐器与合成（19）
- [ ] T6.052 1330–1348 音频/音乐制作 · 采样与录音（19）
- [ ] T6.053 1349–1367 音频/音乐制作 · 效果器（19）
- [ ] T6.054 1368–1386 音频/音乐制作 · 播放与发布（19）
- [ ] T6.055 1387–1405 视频/影像 · 剪辑时间线（19）
- [ ] T6.056 1406–1424 视频/影像 · 调色与特效（19）
- [ ] T6.057 1425–1443 视频/影像 · 素材管理（19）
- [ ] T6.058 1444–1462 视频/影像 · 拍摄与相机（19）
- [ ] T6.059 1463–1481 视频/影像 · 审片协作（19）
- [ ] T6.060 1482–1500 视频/影像 · 直播与推流（19）
- [ ] T6.061 1501–1519 智能家居 · 设备控制（19）
- [ ] T6.062 1520–1538 智能家居 · 房间与场景（19）
- [ ] T6.063 1539–1557 智能家居 · 安防监控（19）
- [ ] T6.064 1558–1576 智能家居 · 能耗环境（19）
- [ ] T6.065 1577–1595 智能家居 · 自动化（19）
- [ ] T6.066 1596–1614 智能家居 · 设备管理（19）
- [ ] T6.067 1615–1633 汽车/车机 · 仪表盘（19）
- [ ] T6.068 1634–1652 汽车/车机 · 导航（19）
- [ ] T6.069 1653–1671 汽车/车机 · 媒体娱乐（19）
- [ ] T6.070 1672–1690 汽车/车机 · 车辆控制（19）
- [ ] T6.071 1691–1709 汽车/车机 · 充电能源（19）
- [ ] T6.072 1710–1728 汽车/车机 · 车主服务（19）
- [ ] T6.073 1729–1747 出行/地图 · 打车网约车（19）
- [ ] T6.074 1748–1766 出行/地图 · 公共交通（19）
- [ ] T6.075 1767–1785 出行/地图 · 共享出行（19）
- [ ] T6.076 1786–1804 出行/地图 · 旅行预订（19）
- [ ] T6.077 1805–1823 出行/地图 · 地图与地点（19）
- [ ] T6.078 1824–1842 出行/地图 · 行程管理（19）
- [ ] T6.079 1843–1861 社交/IM · 消息会话（19）
- [ ] T6.080 1862–1880 社交/IM · 动态内容流（19）
- [ ] T6.081 1881–1899 社交/IM · 个人资料（19）
- [ ] T6.082 1900–1918 社交/IM · 群组社区（19）
- [ ] T6.083 1919–1937 社交/IM · 通话语音（19）
- [ ] T6.084 1938–1956 社交/IM · 隐私与安全（19）
- [ ] T6.085 1957–1975 内容/媒体 · 新闻阅读（19）
- [ ] T6.086 1976–1994 内容/媒体 · 视频平台（19）
- [ ] T6.087 1995–2013 内容/媒体 · 播客音频（19）
- [ ] T6.088 2014–2032 内容/媒体 · 创作者工具（19）
- [ ] T6.089 2033–2051 内容/媒体 · 订阅变现（19）
- [ ] T6.090 2052–2070 内容/媒体 · 内容运营（19）
- [ ] T6.091 2071–2089 游戏 · HUD 战斗界面（19）
- [ ] T6.092 2090–2108 游戏 · 菜单与设置（19）
- [ ] T6.093 2109–2127 游戏 · 背包与角色（19）
- [ ] T6.094 2128–2146 游戏 · 社交与匹配（19）
- [ ] T6.095 2147–2165 游戏 · 商城与经济（19）
- [ ] T6.096 2166–2184 游戏 · 编辑器与工具（19）
- [ ] T6.097 2185–2203 工业控制 · HMI 监控画面（19）
- [ ] T6.098 2204–2222 工业控制 · 设备运维（19）
- [ ] T6.099 2223–2241 工业控制 · 生产执行（19）
- [ ] T6.100 2242–2260 工业控制 · 质量管理（19）
- [ ] T6.101 2261–2279 工业控制 · 安全与报警（19）
- [ ] T6.102 2280–2298 工业控制 · 能源与工艺（19）
- [ ] T6.103 2299–2317 能源 · 电网调度（19）
- [ ] T6.104 2318–2336 能源 · 新能源场站（19）
- [ ] T6.105 2337–2355 能源 · 储能管理（19）
- [ ] T6.106 2356–2374 能源 · 交易与市场（19）
- [ ] T6.107 2375–2393 能源 · 用户侧能源（19）
- [ ] T6.108 2394–2412 能源 · 油气与管网（19）
- [ ] T6.109 2413–2431 政务/城市 · 政务服务（19）
- [ ] T6.110 2432–2450 政务/城市 · 城市运行（19）
- [ ] T6.111 2451–2469 政务/城市 · 应急管理（19）
- [ ] T6.112 2470–2488 政务/城市 · 交通管理（19）
- [ ] T6.113 2489–2507 政务/城市 · 公共安全（19）
- [ ] T6.114 2508–2526 政务/城市 · 公共事业与民生（19）
- [ ] T6.115 2527–2545 AI/Agent 工作台 · 对话界面（19）
- [ ] T6.116 2546–2564 AI/Agent 工作台 · Agent 执行（19）
- [ ] T6.117 2565–2583 AI/Agent 工作台 · 工具与知识（19）
- [ ] T6.118 2584–2602 AI/Agent 工作台 · 模型与评测（19）
- [ ] T6.119 2603–2621 AI/Agent 工作台 · 工作流编排（19）
- [ ] T6.120 2622–2640 AI/Agent 工作台 · 治理与成本（19）

## 7 交付物（PRD：交付物）

- [ ] T7.1 `manifest.json` 全量入库。｜ 标准：`python tools/manifest/manifest.py check` 退出码 0（2640 条，差集为空），`git ls-files manifest.json` 非空。｜ 依赖：T6.001–T6.120 ｜ 文件：`manifest.json`、`apps/gallery/catalog.ts`、`.gitignore`。
- [ ] T7.2 gallery 完整：全部组件 × 全部主题可达。｜ 标准：`cargo verify` 通过；gallery headless 测试逐个挂载 2640 个 demo 无错误日志。｜ 依赖：T7.1 ｜ 文件：`apps/gallery/App.tsx`、`apps/gallery/App.test.tsx`。
- [ ] T7.3 主题 token 文件与 `docs/omarchy-mapping.md`。｜ 标准：`python tools/themes/themes.py` 重新生成后 `git diff --exit-code crates/ely-nsh/themes` 为 0；文档存在并由 verify 的链接检查通过。｜ 依赖：R3 ｜ 文件：`docs/omarchy-mapping.md`、`crates/ely-nsh/themes/**`。
- [ ] T7.4 `docs/motion-and-performance.md` 终版，补实测数据。｜ 标准：文档里的每个读数能在 `docs/perf/*.json` 找到（`python tools/bench/bench.py report --check-doc`）。｜ 依赖：T8.7、T8.8、T8.10 ｜ 文件：`docs/motion-and-performance.md`、`tools/bench/**`。
- [ ] T7.5 TSX 直接 import 全部 2640 个名称，六个 target 构建通过。｜ 标准：`cargo acceptance build-all` 退出码 0（六个 target 的 `nsh package`/构建日志入 `docs/acceptance/`）。｜ 依赖：T7.1、T8.0 ｜ 文件：`apps/gallery/**`、`docs/acceptance/**`。

## 8 CI 验收（PRD：验收十项）

- [ ] T8.0 验收运行器：`cargo acceptance <n>` 跑第 n 项并写 `docs/acceptance/<n>.json`；`.github/workflows/acceptance.yml` 调用它；#7、#8、#10 与截图走自托管 runner（本机 + Android 模拟器、Mac + iOS 模拟器、Omarchy 主机，原 T8.11）。｜ 标准：`cargo acceptance 1`、`2`、`3`、`9` 在当前 main 上给出与手工命令相同的结果；`cargo test -p xtask` 通过。｜ 依赖：V0.2、E1 ｜ 文件：`xtask/**`、`.github/workflows/acceptance.yml`、`docs/acceptance/**`、`AGENTS.md`（Commands）。
- [ ] T8.1 #1 ｜ 标准：`cargo acceptance 1` 退出码 0。｜ 依赖：T7.1、T8.0
- [ ] T8.2 #2 ｜ 标准：`cargo acceptance 2` 退出码 0。｜ 依赖：T7.1、T8.0
- [ ] T8.3 #3 ｜ 标准：`cargo acceptance 3` 退出码 0。｜ 依赖：T7.1、T8.0
- [ ] T8.4 #4 每个组件有 demo、单测、六个 target 截图快照。｜ 标准：`cargo acceptance 4` 退出码 0（`docs/snapshots/<target>.json` 六份各 2640 个组件）。｜ 依赖：T7.2、T8.0
- [ ] T8.5 #5 全主题快照，对比度失败 0。｜ 标准：`cargo acceptance 5` 退出码 0。｜ 依赖：T8.4
- [ ] T8.6 #6 role、label、键盘、触控 ≥ 44pt。｜ 标准：`cargo acceptance 6` 退出码 0（范围见 A20）。｜ 依赖：T7.2、T8.0
- [ ] T8.7 #7 帧时间（A24、A31、D7）。含闸门遗留：绕过后的 Android Dialog 与 web DataTable 复测。｜ 标准：`cargo acceptance 7` 退出码 0。｜ 依赖：T7.2、T8.0、R1、G1
- [ ] T8.8 #8 十万行 DataTable、VirtualList。｜ 标准：`cargo acceptance 8` 退出码 0。｜ 依赖：T8.7
- [ ] T8.9 #9 ｜ 标准：`cargo acceptance 9` 退出码 0。｜ 依赖：T7.1、T8.0
- [ ] T8.10 #10 Omarchy 切 ≥ 5 套官方主题（含 light 与 dark）。｜ 标准：`cargo acceptance 10` 退出码 0。｜ 依赖：T7.2、T8.0、R3

T8.1–T8.10 的文件：`docs/acceptance/**`、`docs/snapshots/**`、`docs/perf/**`，以及为通过该项所需的修复（回报里列出）。

## 9 README 与官网（PRD：开头段落）

- [ ] T9.1 README（en + zh-CN），对齐 ELY Office：light/dark hero、徽章、导航、表格；文案由 writer 写。｜ 标准：`cargo verify` 通过（含 README 链接与图片路径检查）；Cindy 浏览器截图 GitHub 页面 light、dark 各一张入 `docs/acceptance/readme/`。｜ 依赖：T7.2 ｜ 文件：`README.md`、`README.zh-CN.md`、`docs/readme/**`。
- [ ] T9.2 官网：`site/`，vite + pnpm，嵌入 gallery 的 NSH web（wasm）构建，smooth scrolling，同风格，遵守 PRD 前端界面设计规范；文案由 writer 写。｜ 标准：`pnpm -C site build` 退出码 0；`pnpm -C site test`（Playwright：桌面与 390px 两个视口无横向溢出、无元素重叠、wasm 组件挂载）通过；Cindy 浏览器截图入 `docs/acceptance/site/`。｜ 依赖：V0.2 ｜ 文件：`site/**`、`.github/workflows/site.yml`。
- [ ] T9.3 Cloudflare 部署（wrangler，Pages 项目 `ely-nsh-components`）。｜ 标准：`pnpm -C site run deploy` 退出码 0；`curl -sI <部署 URL>` 返回 200，URL 写入 README 与本文件。｜ 依赖：T9.2 ｜ 文件：`site/wrangler.toml`、`site/package.json`。
- [ ] T9.4 官网刷新：组件全部完成后重建并重新部署。｜ 标准：同 T9.2、T9.3，站内组件数显示 2640。｜ 依赖：T7.2、T9.3 ｜ 文件：`site/**`。

## 10 收尾

- [ ] T10.1 整体审查：reviewer 审 `2bafabd..HEAD`，问题各追加一条任务，只追加一轮。｜ 依赖：其余全部
- [ ] T10.2 复盘：被打回两次及以上的同类问题各追加一条任务，按 AGENTS.md「自进化」处理。｜ 依赖：T10.1
- [ ] T10.3 交付：main 上 `cargo verify` 与 `cargo acceptance all`，对照验收十项输出核对表，每项附证据，单列 `[!]`、`[~]` 与提案。｜ 依赖：T10.2

## 提案（由人决定）

（空）
