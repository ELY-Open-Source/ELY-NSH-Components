# 性能与验证报告

交付第 6 项。帧测在全部组件完成后统一进行（T64，用户 2026-12-09 指示）；采集与判定口径见 `docs/perf.md`。用户 2026-12-13 决定接受现有帧测结果并停止帧测：Windows、Omarchy 已测完；Android、iOS、macOS 未测完，列为 [!]（TASKS.md T64）。本文数字全部取自 `perf/results/*.json` 的已提交版本、TASKS.md、`docs/` 与 git 记录。

## 结论

- PRD §14 第 8 项未通过。原因：Android、iOS 无数据，macOS 缺 637 个场景（用户停测）；已测设备都有未过场景（Omarchy 软件渲染 L6；macOS 大页面换主题 L30；Windows 数据早于 12-12 修复且未重测）；VirtualList 十万行快速滚动的场景 12-14 才加入，只有 macOS 结果；测量方法有 T64 reviewer 第 3 轮未解决的 FAIL（见下文），桌面设备的通过判定依赖被高估的帧数；此外，本报告第 8 项帧测数据均早于 v0.2.0 的领域文案覆盖改写（T71.2；v0.2.0 Web 实测 20 领域冷/热挂载中位数 63.1→66.5 ms / 31.6→33.7 ms，WASM 体积 36.56→37.67 MB）。
- PRD §14 第 10 项的帧耗时未通过（T65，L6、L23、L24）；跟随时延、明暗、状态、对比度通过。

## 最终结果

判定：每帧工作 p95 ≤ 8.33 ms、p99 ≤ 11 ms、掉帧率 < 1%（`docs/perf.md`）。max 为场景所选各 `--fps` 窗口最大帧耗时中的最大值；中位数、p90、最大按场景计，p90 取最近秩。

| 设备 | 场景 | 通过 | 未过 | 每场景 max 中位数 | p90 | 最大 | max > 8.33 ms 的场景 |
|---|---|---|---|---|---|---|---|
| Windows | 2596 / 2596 | 2516 | 80 | 2.72 ms | 6.47 ms | 45.26 ms（1404 MulticamAngles） | 137 |
| Omarchy | 2596 / 2596 | 152 | 2444 | 16.81 ms | 38.26 ms | 635.90 ms（1404 MulticamAngles） | 2558 |
| macOS | 1959 / 2596 | 1510 | 449（含 1 个错误） | 6.77 ms | 10.85 ms | 49.88 ms（0976 QuestionEssay） | 522 |
| Android | 0 / 2596 | — | — | — | — | — | — |
| iOS | 0 / 2596 | — | — | — | — | — | — |

- 场景总数 2596：每个主组件一个场景文件 `perf/<snake>.test.ts`，44 个别名共用主组件的测量（A15）。
- macOS 的 1 个错误为 0009 HoldButton hold：macOS 测试代理无 `dragAndHold`（L26），HoldButton 按住帧以 Windows、Omarchy 为准。macOS 缺的 637 个场景分散在全编号范围。
- 场景帧数（各 `--fps` 行 fps 之和，偏高，见下文）中位数：Windows 248、Omarchy 254、macOS 51。
- web 不计入第 8 项：`perf/results/web.json` 21 个场景（CDP 逐帧，旧口径 `mount and theme`，d7df3b1c，2026-12-11），2 个通过。

### 数据来源

12-12 的主题切换修复（A84 及其前置提交，均为 2026-12-12）：换主题不跑状态过渡（f00726fa）；静态组件只测换主题、不再测重新 mount（4dbdfcc2）；字体 token 只列随包字体（4831f4e5，L29）；Image 加载后停扫描线（d4d85e0c）并移除隐藏网纹底板（e48303c5）。A82（换主题不重建 20 个基础组件，8e20942a，2026-12-11）早于全部三份数据的入库。

| 设备 | 入库提交（`git log -- perf/results/<设备>.json`） | 场景口径 | 含 12-12 修复 |
|---|---|---|---|
| Windows | 659b858b（2026-12-11，整轮加 85 个出错与 CPU 突发场景重跑）；33a0f29f（2026-12-11，IconPicker 等 3 个重跑） | 静态组件 `mount and theme`（2542 个），交互组件按交互 | 否 |
| Omarchy | b17a23cd（2026-12-12 02:13 -05:00，外部构建期间测的场景在空闲时重跑） | 同上 | 否 |
| macOS | 0581e1b0（2026-12-12 22:38 -05:00，两次运行合并，第一次 22:37Z 中断，原因不明） | 静态组件 `theme`（1921 个），交互组件按交互 | 是（A84：修复先于计时运行） |
| Android | e2e09cce（2026-12-12，恢复为已提交的空结果） | — | — |
| iOS | d7df3b1c（2026-12-11，清空旧口径结果） | — | — |

Windows 与 Omarchy 的 `mount and theme` 场景包含页面 mount：Windows 表单页 mount 一批 200 项占主线程 10–20 ms（A15）。12-12 起第 8 项只列动画、滚动、拖拽，页面 mount 为一次性导航，不再测（A15、4dbdfcc2）；这两台未按新口径重测。

### T12 五组件与长列表

| 场景 | Windows max | Omarchy max | macOS max |
|---|---|---|---|
| 0301 Knob drag | 3.27 ms 通过 | 4.21 ms 通过 | 0.88 ms 通过 |
| 0305 Fader drag | 2.94 ms 通过 | 4.28 ms 通过 | 0.83 ms 通过 |
| 0344 Oscilloscope trace | 1.64 ms 通过 | 5.87 ms 通过 | 7.65 ms 通过 |
| 0181 Dialog open and close | 3.59 ms 通过 | 49.07 ms 未过 | 11.64 ms 未过 |
| 0141 DataTable scroll 100k | 5.08 ms 通过 | 31.79 ms 未过 | 4.26 ms 通过 |

第 8 项点名的 VirtualList 十万行快速滚动：0147 VirtualList 是 0146 List `index` 变体的别名（A38），共用 `perf/list.test.ts`。该文件原只测换主题（Windows 2.84 ms、macOS 6.42 ms 通过，Omarchy 21.5 ms 未过）；2026-12-14 加入 `0146 List index scroll 100k`（十万行来回快速滚动，headless 通过）；macOS 实测通过（约 1242 帧，超 8.33 ms 0 帧，max ≤ 4.26 ms），其余设备无结果。

## 未过原因

| 设备 | 未过 | 原因 | 依据 |
|---|---|---|---|
| macOS | 441 个换主题场景（max ≤ 11 ms 265 个，11–20 ms 154 个，> 20 ms 22 个）、7 个交互场景、1 个错误 | NSH 在主线程逐节点应用样式批次，大页面换主题一帧 7–10 ms，无应用层热点（L30，剖析 1156 AdminConsole 等页）。max > 11 ms 的 176 个场景未逐页剖析，原因未定。错误为 L26 | L30、L26、A84 |
| Omarchy | 2444 个（换主题 2415，交互 29） | QEMU 虚机、llvmpipe 软件渲染（L6）；数据早于 12-12 修复并含 mount | L6、L13 |
| Windows | 80 个（`mount and theme` 76，交互 4：0016 SearchField、0024 InlineEdit、0025 TagInput、0049 NumberField） | 数据早于 12-12 修复并含 mount，未重测。L29 修复后单页实测：0136 KeyValueEditor 8.0 ms（原 30）、0127 AddressForm 6.5 ms、1109 BillingAddressForm 6.2 ms（json 中仍为修复前的 19.88 ms） | A15、L29、010c95b2 |
| Android | 全部未测 | 模拟器 `-gpu host` 运行 1–1.3 小时后宿主 GPU 路径停顿（L32）；用户 12-13 停测 | L32、TASKS T64 |
| iOS | 全部未测 | 用户 12-13 停测 | TASKS T64 |
| macOS | 637 个未测 | 用户 12-13 停测 | TASKS T64 |

## 测量方法的未解决问题（T64 reviewer 第 3 轮 FAIL）

`tools/perf.py` 以场景内各 `--fps` 行的 fps 之和作为帧数。fps 是速率（NSH 由一秒内首末帧间隔算出，`nsh-engine/src/perf.rs`），不是帧数；稀疏绘制时（每秒两帧相隔 16 ms，行报 fps 60）帧数被高估，计数上界不成立，p95 与掉帧率可假 PASS（例：10 帧真实 p95 9 ms、掉帧 10%，判 frames 300、PASS）。NSH 0.9 不输出逐帧耗时与帧数，`perfStats()` 只有 fps、refresh_rate、dropped、memory，无法从日志得出场景真实帧数（L3）。因此桌面三台的「通过」都依赖这一帧数估计；max 不依赖帧数估计（窗口覆盖仍以行间隔约 1 s 为前提，A79）。Android（framestats）与 web（CDP）为逐帧，不受此问题影响。

## Omarchy 主题切换（第 10 项，T65）

`perf/results/omarchy-themes.json`（02a60ae3，2026-12-11）：7 次交替切换（4 暗 3 亮），跟随 21–53 ms，明暗与 `omarchy-theme-color mode` 一致，标题与页面对比度 6.66–18.62，状态保持，主题错误 0。切换区间帧最大上界：暗到暗 9.80 ms，明暗互切 28.95–43.70 ms，未通过（L24 GTK 样式重算、L6 软件渲染、L23 `hyprctl reload`）。详见 `docs/omarchy.md`。

## T12 验证（Knob、Fader、Oscilloscope、Dialog、DataTable）

### 交互路径

| 组件 | 输入 / 动画 | 线程 | 动画期间引擎工作 |
|---|---|---|---|
| 0301 Knob | `pan_values` 驱动 `AnimatedValue`，`interpolate` 映射为指针角度，画布 `rotate(&angle)` 与弧终点绑定该节点 | 平台 UI 线程，每帧原生重绘画布 | 无；拖动结束一次 `on_pan_end` 吸附到 step |
| 0305 Fader | 同上，推子帽 `bind_translate_y` | 平台 UI 线程 | 无；结束时吸附 |
| 0344 Oscilloscope | 相位 `AnimatedValue` `keyframes(...).infinite()`，画布 `translate(&phase)` | 平台 UI 线程 | 无；reduce-motion 时相位置 0 |
| 0181 Dialog | 原生模态层 `ModalAnimation::Fade`，reduce-motion 时 `None` | 平台 | 无 |
| 0141 DataTable | `list`（0.4 为 `virtual_list`），十万行只建视口附近的行 | 平台滚动 | 无布局重排；排序在引擎线程一次完成 |

### 无头测量（`cargo test -p ely-ui`，debug 构建）

- DataTable 十万行首屏创建的 Text 少于 200 个（`data_table::only_rows_near_the_screen_exist`）。
- 十万行按数值列排序：预解析键后一次 `sort_by`，gallery 无头实测点击到重排 156 ms（排序在点击时发生，不在动画帧内）。
- 七列表格在 390 pt 宽度下列宽保持 96 pt，横向滚动（`open_orders_table::seven_columns_on_a_phone_keep_their_minimum_and_scroll_sideways`）。

### 风格还原

`python tools/snapshots.py` 在六个 target 截取默认主题全部页面，web 截取 10 套主题 × 浅/深（`docs/snapshots.md`）。逐张核对：

- Knob：270° 刻度环、长短刻度相间、强调色值弧与指针、反色变体（图 4）。
- Fader：中槽、两侧刻度、推子帽中线，Accent 变体为强调色帽（图 4）。
- Oscilloscope：10 × 8 格线、中轴小刻度、虚线触发线与游标、强调色迹线，反色与描边两变体（图 5）。
- Dialog：45° 斜线遮罩、标题栏分隔线、状态点（Destructive 为破坏色）（图 2、图 10）。
- DataTable：表头 LABEL 字体、首列左对齐其余右对齐、Striped 隔行、选中行主色（图 9）。

### 平台差异

- iOS、Android、web 窄屏为触控习惯：表格行高撑到 44 pt（`touch_height`），旋钮、推子、遮罩按 `touch_slop` 扩展触控区。
- Omarchy 为 llvmpipe 软件渲染（L6），页面首帧可达数秒（L13）；帧预算结果见上文「T12 五组件与长列表」。
- 测试工具限制与 workaround 见 `docs/limits.md` L9–L13。
