# Changelog

## [0.4.1](https://github.com/ELY-Open-Source/ELY-NSH-Components/releases/tag/v0.4.1)

- Upgraded NSH dependencies (`nsh-core`, `nsh-base`, `nsh-engine`, `nsh-testing`) from `0.11.0` to `0.11.1`. NSH `0.11.1` is a bug-fix and performance release for `0.11` with no API additions or removals (see the [NSH v0.11.1 release notes](https://github.com/longbridge/nsh/releases/tag/v0.11.1)). Because NSH crates pin exact versions of each other, consumers must upgrade all `nsh-*` dependencies and the NSH CLI to `0.11.1` together.
- Component props, events, and component source code are unchanged; comparing the first rendered frame between both versions in the library's UI tests showed no visible layout changes.
- Updated NSH version references to `v0.11.1` across `README.md`, `README.zh-CN.md`, and developer documentation.
- Published all 22 `ely-nsh-*` crates (`0.4.1`) to crates.io.

### 0.4.1

- 将 NSH 依赖（`nsh-core`、`nsh-base`、`nsh-engine`、`nsh-testing`）由 `0.11.0` 升级至 `0.11.1`。NSH `0.11.1` 为 `0.11` 的修复与性能版本，上游不新增也不移除 API（见 [NSH v0.11.1 发布说明](https://github.com/longbridge/nsh/releases/tag/v0.11.1)）。因各 NSH crate 互相精确钉版本，使用方须将全部 `nsh-*` 依赖与 NSH CLI 一并升至 `0.11.1`。
- 本库组件的 props 与事件不变，组件代码未作改动；经本库 UI 测试比对两版的首个画面，布局无可见变化。
- 将 `README.md`、`README.zh-CN.md` 及开发者文档中的 NSH 版本更新为 `v0.11.1`。
- 全部 22 个 `ely-nsh-*` crate（`0.4.1`）发布至 crates.io。

## [0.4.0](https://github.com/ELY-Open-Source/ELY-NSH-Components/releases/tag/v0.4.0)

- **Breaking:** Upgraded NSH dependencies (`nsh-core`, `nsh-base`, `nsh-engine`, `nsh-testing`) from `0.10.1` to `0.11.0`. Starting with `0.11`, NSH crates pin exact versions of each other, so consumers must upgrade all of their `nsh-*` dependencies and the NSH CLI to `0.11.0` together. See the [NSH v0.11.0 release notes](https://github.com/longbridge/nsh/releases/tag/v0.11.0) for NSH `0.11`'s own breaking changes.
- Android build requirement (from NSH `0.11`): the default `targetSdk` changed from `35` to `36`, so default builds require an Android API 36 platform installed in the Android SDK (such as `platforms;android-36`, or a `36.x` minor platform) or packaging will fail; to keep the previous level, set `android.targetSdk` in `nsh.json`.
- Component props and events are unchanged.
- Fixed `MultiSelect` on touchscreens where tapping the clear-all button could trigger the adjacent expand button and open the list. Both buttons now have separate, non-overlapping 44 pt touch targets, which widens the gap between them on touchscreens; desktop appearance is unchanged.
- Behavior change (from NSH `0.11`): on desktop, popup lists in `Select`, `Combobox`, `MultiSelect`, and `TimezonePicker` now widen to fit the widest option where possible; width is still bounded by available screen space, so very long options may still be truncated.
- Behavior change (from NSH `0.11`): `Pagination` now shows the same number of page numbers near the first and last pages as on middle pages (previously fewer); with many pages, the first and last pages may now wrap onto two lines at phone width, as middle pages already did.
- Behavior change (from NSH `0.11`): in `CameraCapture` on a 390 pt-wide phone screen, the extra whitespace below the viewfinder is reduced (previously 66 pt extra); the viewfinder size itself is unchanged.
- Updated NSH version references to `v0.11.0` across `README.md`, `README.zh-CN.md`, and developer documentation.
- Published all 22 `ely-nsh-*` crates (`0.4.0`) to crates.io.

### 0.4.0

- **破坏性变更**：将 NSH 依赖（`nsh-core`、`nsh-base`、`nsh-engine`、`nsh-testing`）由 `0.10.1` 升级至 `0.11.0`。自 `0.11` 起各 NSH crate 互相精确钉版本，使用方须将全部 `nsh-*` 依赖与 NSH CLI 一并升至 `0.11.0`。NSH `0.11` 自身的破坏性变更见其[发布说明](https://github.com/longbridge/nsh/releases/tag/v0.11.0)。
- Android 构建要求（来自 NSH `0.11`）：Android 默认 `targetSdk` 由 `35` 升至 `36`，默认构建须在 Android SDK 中安装 API 36 平台（例如 `platforms;android-36` 或 `36.x` 次版本平台），否则打包失败；如需保留原有级别，可在 `nsh.json` 中设置 `android.targetSdk`。
- 本库组件的 props 与事件不变。
- 修复 `MultiSelect`：在触屏上点按“清除全部”键会误触旁边的展开键并打开列表；现在两键各有独立的 44 pt 触控区且互不重叠，触屏上两键间距因此变宽，桌面外观不变。
- 行为变化（来自 NSH `0.11`）：桌面端 `Select`、`Combobox`、`MultiSelect`、`TimezonePicker` 的弹出列表现在会加宽，尽量容纳最宽的选项；宽度仍受屏幕可用空间限制，超长选项仍可能被截断。
- 行为变化（来自 NSH `0.11`）：`Pagination` 在首页、末页附近现在显示与中间页同样多的页码（此前更少）；页数较多时，在手机宽度下首尾页可能因此折成两行，中间页原本就会。
- 行为变化（来自 NSH `0.11`）：在宽 390 pt 的手机屏上，`CameraCapture` 取景画面下方多余的空白减少（原来多出 66 pt）；取景画面本身的大小不变。
- 将 `README.md`、`README.zh-CN.md` 及开发者文档中的 NSH 版本更新为 `v0.11.0`。
- 全部 22 个 `ely-nsh-*` crate（`0.4.0`）发布至 crates.io。

## [0.3.4](https://github.com/ELY-Open-Source/ELY-NSH-Components/releases/tag/v0.3.4)

- Removed the backdrops of `ActionSheet` and `CommandPalette`, and click-blocking panels in `ActionSheet`, `AlertDialog`, `Dialog`, `CommandPalette`, and `Overlay`, from the Tab order and screen-reader tree; buttons and inputs inside remain tabbable and readable.
- Removed `VideoPlayer`'s video surface and `NodeEditor`'s canvas from the Tab order and screen-reader tree; controls inside remain reachable.
- Updated `VideoPlayer` to show playback controls on keyboard focus or any key press, and to keep them visible without fading out while a screen reader is active.
- Updated `NodeEditor` to deselect the selected node or connection when Escape is pressed.
- Component APIs and visual appearance are unchanged.
- Published all 22 `ely-nsh-*` crates (`0.3.4`) to crates.io.

### 0.3.4

- `ActionSheet` 与 `CommandPalette` 的背景，以及 `ActionSheet`、`AlertDialog`、`Dialog`、`CommandPalette`、`Overlay` 中拦截点按的面板不再是 Tab 停点，也不再作为读屏元素；面板内按钮与输入框照常可 Tab、可读。
- `VideoPlayer` 的画面与 `NodeEditor` 的画板不再是 Tab 停点，也不再作为读屏元素；其中的控件照常可达。
- `VideoPlayer` 在键盘聚焦或按任意键时显示播放控件；读屏运行时控件保持显示，不再淡出。
- `NodeEditor` 选中模块或连线时，按 Escape 放开。
- 组件 API 不变；外观不变。
- 全部 22 个 `ely-nsh-*` crate（`0.3.4`）发布至 crates.io。
## [0.3.3](https://github.com/ELY-Open-Source/ELY-NSH-Components/releases/tag/v0.3.3)

- Upgraded NSH dependencies (`nsh-core`, `nsh-base`, `nsh-engine`, `nsh-testing`) from `0.10.0` to `0.10.1`. NSH `0.10.1` is a bug-fix and performance release for `0.10` with no API additions or changes; component APIs are unchanged.
- Updated NSH version references to `v0.10.1` across `README.md`, `README.zh-CN.md`, and developer documentation.
- Published all 22 `ely-nsh-*` crates (`0.3.3`) to crates.io.

### 0.3.3

- 将 NSH 依赖（`nsh-core`、`nsh-base`、`nsh-engine`、`nsh-testing`）由 `0.10.0` 升级至 `0.10.1`。NSH `0.10.1` 为 `0.10` 的修复与性能版本，不新增也不改动 API；组件 API 不变。
- 将 `README.md`、`README.zh-CN.md` 及开发者文档中的 NSH 版本更新为 `v0.10.1`。
- 全部 22 个 `ely-nsh-*` crate（`0.3.3`）发布至 crates.io。

## [0.3.2](https://github.com/ELY-Open-Source/ELY-NSH-Components/releases/tag/v0.3.2)

- Added build-time global size scaling via `ELY_SCALE` (Issue #4, thanks @sxy-trans-n): read when building `ely-nsh-base`, accepting values from `1` to `3` (unset or empty defaults to `1`; out-of-range or non-numeric values fail the build). Font sizes, line heights, spacing, control dimensions, radii, and strokes scale uniformly without modifying component code; default `1` keeps all dimensions identical. The scale is fixed at build time, and `radius` in theme JSON files, the entrance offsets of Toast and Tooltip, and the app's own TSX layout do not scale with `ELY_SCALE`. NSH 0.10 does not count `ELY_SCALE` when deciding whether to rebuild; after changing it, delete the `.built` folders in the app's `.nsh/rust` and `.nsh/rust-describe` before building again.
- Updated icon paths to draw on the unscaled 24-unit grid (`icon::PATH_GRID`), derived `0058 ScrubbableNumber` width and drag span from spacing tokens, and based focus borders on `stroke::BORDER` in `0051 Slider`, `0231 AudioPlayer`, `0239 VolumeControl`, and `0242 Scrubber` so they scale with `ELY_SCALE`.
- Added CI checks verifying builds succeed with `ELY_SCALE=1.75` and fail on out-of-range or non-numeric values.
- Documented `ELY_SCALE` usage in `README.md` and `README.zh-CN.md`.
- Published all 22 `ely-nsh-*` crates (`0.3.2`) to crates.io.

### 0.3.2

- 新增构建时整体尺寸倍数 `ELY_SCALE`（Issue #4，感谢 @sxy-trans-n）：在 `ely-nsh-base` 构建时读取，取值 `1` 到 `3`（未设或为空默认 `1`；超出范围或非数字时构建报错）。字号、行高、间距、控件尺寸、圆角与描边按同一倍数放大，组件代码无需改动；默认 `1` 时所有尺寸与之前一致。倍数在构建时确定，主题 JSON 中的 `radius`、Toast 与 Tooltip 的入场位移，以及应用自己的 TSX 布局不随倍数变化。NSH 0.10 判断是否需要重新构建时不看 `ELY_SCALE`，改倍数后请先删掉应用 `.nsh/rust` 与 `.nsh/rust-describe` 里的 `.built` 文件夹再构建。
- 图标路径改按不随倍数变化的 24 格网格（`icon::PATH_GRID`）绘制，`0058 ScrubbableNumber` 的宽度与拖动长度改由间距 token 推导，`0051 Slider`、`0231 AudioPlayer`、`0239 VolumeControl` 与 `0242 Scrubber` 的焦点描边改由 `stroke::BORDER` 决定，均随倍数放大。
- CI 新增检查：验证 `ELY_SCALE=1.75` 构建通过，越界或非数字取值构建报错。
- 在 `README.md` 与 `README.zh-CN.md` 中补充 `ELY_SCALE` 用法说明。
- 全部 22 个 `ely-nsh-*` crate（`0.3.2`）发布至 crates.io。

## [0.3.1](https://github.com/ELY-Open-Source/ELY-NSH-Components/releases/tag/v0.3.1)

- Added an optional `backdrop: Prop<DialogBackdrop>` prop to `0181 Dialog` in `ely-nsh-base` and exported `DialogBackdrop` (PR #3, thanks @realmorrisliu). `DialogBackdrop::Hatch` remains the default opaque hatched backdrop; `DialogBackdrop::Dim` renders a translucent scrim (`color::background` at 0.75 opacity) so underlying content stays visible. Clicking either backdrop emits `Close`.
- `0181 Dialog`'s backdrops (`Hatch` and `Dim`) are no longer keyboard focus stops and are hidden from screen readers; keyboard and assistive-technology users close the dialog with Escape or the panel's actions.
- Published all 22 `ely-nsh-*` crates (`0.3.1`) to crates.io.

### 0.3.1

- 为 `ely-nsh-base` 中的 `0181 Dialog` 新增可选属性 `backdrop: Prop<DialogBackdrop>` 并导出枚举 `DialogBackdrop`（PR #3，感谢 @realmorrisliu）。默认仍为原有的不透明斜线背景 `DialogBackdrop::Hatch`；`DialogBackdrop::Dim` 为半透明遮罩（`color::background`，不透明度 0.75），背后内容保持可见；点按两种背景均会发出 `Close` 关闭对话框。
- `0181 Dialog` 的两种背景（`Hatch` 与 `Dim`）不再是键盘焦点停点，并对读屏隐藏；键盘与辅助技术用户通过 Escape 或面板内的操作关闭对话框。
- 全部 22 个 `ely-nsh-*` crate（`0.3.1`）发布至 crates.io。

## [0.3.0](https://github.com/ELY-Open-Source/ELY-NSH-Components/releases/tag/v0.3.0)

- Upgraded `nsh-core`, `nsh-base`, `nsh-engine`, and `nsh-testing` dependencies from `0.9.0` to `0.10.0` (transitive `quickjs-jit` `0.14.2` → `0.15.0`); updated `README.md` and `README.zh-CN.md` to NSH CLI `v0.10.0`.
- Adapted to `nsh 0.10.0`'s `Event` derive macro disallowing JavaScript reserved words in `#[args]` by renaming event object fields on 11 domain components (with `compose/*.toml` synced): `0518 PinChangeForm` (`new` → `new_pin`), `0872 SurgeryScheduleBoard` (`case` → `case_index`), `1007 TimetableGrid` (`class` → `class_index`), `1035 ClassAverageChart` (`class` → `class_index`), `1132 DataExportPanel` (`export` → `export_index`), `1170 MergeBox` (`delete` → `delete_branch`), `1799 TrainSeatClass` (`class` → `class_index`), `2276 SisStatus` (`function` → `function_index`), `2437 CaseDispatch` (`case` → `case_index`), `2507 PublicCameraRequest` (`case` → `case_number`), and `2579 OntologyBrowser` (`class` → `class_index`). Rust event enum variants and payload types are unchanged.
- Adapted to `nsh-core 0.10.0` adding `text_selection` and `text_selection_rects` to `AccessibilityValue` by adding `..Default::default()` across 17 internal constructors in `ely-nsh-base`; public API and accessibility readings are unchanged.
- Published all 22 `ely-nsh-*` crates (`0.3.0`) to crates.io.

### 0.3.0

- 将 `nsh-core`、`nsh-base`、`nsh-engine` 与 `nsh-testing` 依赖由 `0.9.0` 升至 `0.10.0`（传递依赖 `quickjs-jit` 由 `0.14.2` 升至 `0.15.0`）；同步更新 `README.md` 与 `README.zh-CN.md` 为 NSH CLI `v0.10.0`。
- 适配 `nsh 0.10.0` 的 `Event` 派生宏禁止在 `#[args]` 中使用 JS 保留字，对 11 个领域组件的事件对象字段改名并同步 `compose/*.toml`：`0518 PinChangeForm`（`new` → `new_pin`）、`0872 SurgeryScheduleBoard`（`case` → `case_index`）、`1007 TimetableGrid`（`class` → `class_index`）、`1035 ClassAverageChart`（`class` → `class_index`）、`1132 DataExportPanel`（`export` → `export_index`）、`1170 MergeBox`（`delete` → `delete_branch`）、`1799 TrainSeatClass`（`class` → `class_index`）、`2276 SisStatus`（`function` → `function_index`）、`2437 CaseDispatch`（`case` → `case_index`）、`2507 PublicCameraRequest`（`case` → `case_number`）、`2579 OntologyBrowser`（`class` → `class_index`）。Rust 事件枚举变体与载荷类型不变。
- 适配 `nsh-core 0.10.0` 在 `AccessibilityValue` 新增的 `text_selection`、`text_selection_rects` 字段，在 `ely-nsh-base` 内 17 处构造补齐 `..Default::default()`；属内部改动，公开 API 与无障碍读数不变。
- 全部 22 个 `ely-nsh-*` crate（`0.3.0`）发布至 crates.io。

## [0.2.2](https://github.com/ELY-Open-Source/ELY-NSH-Components/releases/tag/v0.2.2)

- Made `nsh-base/highlight` optional via a new default-on `highlight` Cargo feature on `ely-nsh-base` (`default = ["qr", "barcode", "highlight"]`), removing `syntect`, `bincode`, and `onig_sys` when built with `default-features = false` (PR #2, thanks @realmorrisliu). Disabling `highlight` turns off syntax highlighting in `0255 RichTextEditor` (language-tagged code blocks), `0256 MarkdownEditor` (source pane and fenced code in the preview) and `0257 CodeEditor`, including where domain components embed them.
- Added a CI check verifying that `ely-nsh-base --no-default-features` excludes `syntect` and `bincode` from the dependency tree.
- Published all 22 `ely-nsh-*` crates (`0.2.2`) to crates.io.

### 0.2.2

- `ely-nsh-base` 新增默认开启的可选 feature `highlight`（`default = ["qr", "barcode", "highlight"]`），设 `default-features = false` 时不再引入 `syntect`、`bincode` 与 `onig_sys`（PR #2，感谢 @realmorrisliu）；关闭 `highlight` 后 `0255 RichTextEditor`（带语言的代码块）、`0256 MarkdownEditor`（源码区及预览中的代码块）与 `0257 CodeEditor` 不再做语法高亮，内嵌它们的领域组件同样如此。
- CI 新增校验：`ely-nsh-base --no-default-features` 的依赖树不含 `syntect` 与 `bincode`。
- 全部 22 个 `ely-nsh-*` crate（`0.2.2`）发布至 crates.io。

## [0.2.1](https://github.com/ELY-Open-Source/ELY-NSH-Components/releases/tag/v0.2.1)

- Renamed all 22 Rust crates to `ely-nsh-*` (`ely-nsh-base`, `ely-nsh-ui`, and `ely-nsh-<domain>`) to avoid crates.io name collisions with `Ely-GPUI-Components`; TSX module paths (`"ely/ui"`, `"ely/<domain>"`) and repository directory paths are unchanged.
- Bundled the 10 theme JSON files inside `ely-nsh-base` (`crates/ely-base/themes/`), removing out-of-crate `include_str!` references.
- Published all 22 crates (`0.2.1`) to crates.io.

### 0.2.1

- 为避免与 crates.io 上 `Ely-GPUI-Components` 重名，将全部 22 个 Rust crate 统一更名为 `ely-nsh-*`（`ely-nsh-base`、`ely-nsh-ui`、`ely-nsh-<domain>`）；TSX 模块路径（`"ely/ui"`、`"ely/<domain>"`）与仓库目录路径不变。
- 将 10 套主题 JSON 随 `ely-nsh-base` 打包（`crates/ely-base/themes/`），移除包外 `include_str!` 引用。
- 全部 22 个 crate（`0.2.1`）发布至 crates.io。

## [0.2.0 — 2,640 Full-Library Release & Domain Copy Overrides](https://github.com/ELY-Open-Source/ELY-NSH-Components/releases/tag/v0.2.0)

- Restored all 2,280 domain components (`0361`–`2640`) as first-class opt-in components across 20 `"ely/<domain>"` crates; removed the gallery-only examples positioning (`2,640 components = 360 base (incl. 40 aliases) + 2,280 domain (incl. 4 aliases)`).
- Added runtime per-domain copy overrides (`DomainCopy`) covering all 14,798 copy keys across 20 domains (0 non-overridable), with `{name}` placeholder preservation, default English fallback, validation, and per-component override tests.
- Fixed 390 px narrow-screen mid-word wrapping (including `1156 AdminConsole`, `2154 GachaResults`, and root-cause layout fixes across 8 pages), recaptured 524 affected snapshot pages across 6 targets and 20 web themes, and updated the snapshot index.
- Switched NSH v0.9.0 crate dependencies to crates.io (Issue #1).
- Added optional `qr` and `barcode` Cargo features on `ely-base` (enabled by default) for standalone Rust consumption (Issue #1).
- Removed gate relaxations on domain components; all 2,640 components are enforced under the same quality gates.

### 0.2.0 — 2640 正式组件与领域文案覆盖

- 恢复 `0361`–`2640` 共 2280 个领域件为正式组件，支持按 20 个 `"ely/<domain>"` crate 按需选装，删除仅随展厅发布的「示例」定位（2640 组件 = 360 基础（含 40 别名）+ 2280 领域（含 4 别名））。
- 新增运行时领域文案覆盖（`DomainCopy`），覆盖全部 20 个领域 14,798 条文案（不可覆盖 0 条），保留 `{name}` 占位符、支持缺省回退与格式校验，并补齐逐组件覆盖测试。
- 修复 390 px 窄屏词内断行问题（含 `1156 AdminConsole`、`2154 GachaResults` 及 8 页布局根因修复），跨 6 平台与 web 20 套主题重拍受影响的 524 页快照并更新索引。
- 响应 Issue #1：将 NSH v0.9.0 依赖切换至 crates.io。
- 响应 Issue #1：`ely-base` 新增可选 `qr` 与 `barcode` Cargo feature（默认开启），支持独立消费。
- 取消对领域组件的门禁降级，全部 2640 个组件执行统一质量门禁。

## [0.1.1 — Documentation & CI Fixes](https://github.com/ELY-Open-Source/ELY-NSH-Components/releases/tag/v0.1.1)

- Docs: clarify that the 40 TSX aliases are imported from ely/aliases.tsx, not "ely/ui".
- CI item 8 counts coverage by declared perf scenarios and requires both 100,000-row scrolls; stale results excluded.
- Added a 100,000-row fast-scroll frame scenario for VirtualList.

### 0.1.1 — 文档与 CI 修正

- 文档：更正 40 个 TSX 别名由 ely/aliases.tsx 按路径导入，非 ely/ui。
- CI 第 8 项按声明的帧测场景统计覆盖率，要求含两项 10 万行滚动，旧结果不再计入。
- 新增 VirtualList 10 万行快速滚动帧测场景。

## [0.1.0 — Initial Release](https://github.com/ELY-Open-Source/ELY-NSH-Components/releases/tag/v0.1.0)

- 320 Rust base components exported from "ely/ui" plus 40 TSX aliases in ely/aliases.tsx for NSH v0.9.0.
- Declarative TOML compose generator (tools/compose.py) building composite components from base primitives.
- Orthographic Industrial token system with 10 light/dark themes in NSH cssVars format.
- Live Omarchy Linux theme following (theme #11) via inotify with automatic contrast correction.
- 2,280 gallery examples (0361–2640) across 20 domains shipped with the WebAssembly gallery.
- Six target platforms (iOS, Android, macOS, Windows, Linux, web) with desktop and phone adaptation.
- Accessibility roles, labels, keyboard operation, contrast floors, reduce-motion support, and 5-minute launch film.

### 0.1.0 — 首次发布

- 320 基础组件由 ely/ui 导出，40 别名见 ely/aliases.tsx（NSH v0.9.0）。
- 声明式 TOML 组合生成器（tools/compose.py）。
- 正交工业 token 体系与 10 套 NSH cssVars 明暗主题。
- 第 11 套主题经 inotify 实时跟随 Omarchy 并校对比度。
- 2280 个跨 20 领域示例（0361–2640），随展厅发布。
- 支持六大平台，所有组件自适应桌面与移动端布局。
- 完整无障碍与减动效支持，附 5 分钟发布影片。
