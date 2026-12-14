# Changelog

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
