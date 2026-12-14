# CI 报告

`python tools/ci.py` 在提交 `79988e31` 上的结果。

| 项 | 内容 | 结果 | 失败数 |
|---|---|---|---|
| 1 | manifest 条目 2640，与清单差集为空 | PASS | 0 |
| 2 | 0361–2640 不直接用非基础组件的底层控件 | PASS | 0 |
| 3 | 结构相似度 > 80% 未合并的组件对为零 | PASS | 0 |
| 4 | 每个组件有 demo、单测与六 target 快照 | PASS | 0 |
| 5 | token 有来源图片，组件代码无硬编码颜色、尺寸、时长 | PASS | 0 |
| 6 | 全部主题快照，对比度失败为零 | PASS | 0 |
| 7 | 交互组件有 role、label、键盘，移动端触控 ≥ 44pt | PASS | 0 |
| 8 | 测试设备上 60FPS，p95 ≤ 8.33ms，p99 ≤ 11ms | FAIL | 2976 |
| 9 | props ≤ 8，无控制外观的布尔参数 | PASS | 0 |
| 10 | Omarchy 切换五套官方主题 ≤ 500ms | FAIL | 7 |
| §9 | lint：布局动画、每帧写 signal、写死帧率 | PASS | 0 |

## 8 测试设备上 60FPS，p95 ≤ 8.33ms，p99 ≤ 11ms

- ios 缺 2596 个组件的帧测，首个 0001 Button
- android 缺 2596 个组件的帧测，首个 0001 Button
- macos 缺 637 个组件的帧测，首个 0003 ToggleButton
- macos 0009 HoldButton hold: ✗ perf/hold_button.test.ts › 0009 HoldButton: holds to the end and lets go early (8.8s)
- macos 0024 InlineEdit edit: 约 211 帧 3 个 120 帧窗口（上界） 超 8.33ms ≤12 帧（容许 10） 超 11ms ≤6 帧（容许 2） 掉帧 ≤0.47% max ≤33.65ms
- macos 0029 Combobox filter and choose: 约 218 帧 4 个 120 帧窗口（上界） 超 8.33ms ≤12 帧（容许 10） 超 11ms ≤6 帧（容许 2） 掉帧 ≤0.00% max ≤12.24ms
- macos 0030 MultiSelect chips: 约 144 帧 3 个 120 帧窗口（上界） 超 8.33ms ≤6 帧（容许 7） 超 11ms ≤6 帧（容许 1） 掉帧 ≤0.00% max ≤14.37ms
- macos 0036 Cascader choose: 约 262 帧 4 个 120 帧窗口（上界） 超 8.33ms ≤18 帧（容许 13） 超 11ms ≤0 帧（容许 2） 掉帧 ≤0.00% max ≤10.88ms
- macos 0064 CodeBlock scan and copy: 约 126 帧 3 个 120 帧窗口（上界） 超 8.33ms ≤12 帧（容许 6） 超 11ms ≤0 帧（容许 1） 掉帧 ≤0.00% max ≤8.68ms
- macos 0123 FieldSet theme: 约 39 帧 2 个 120 帧窗口（上界） 超 8.33ms ≤6 帧（容许 1） 超 11ms ≤6 帧（容许 0） 掉帧 ≤0.00% max ≤15.05ms
- …另 2966 条

## 10 Omarchy 切换五套官方主题 ≤ 500ms

- catppuccin: omarchy switch 1: 约 11 帧 2 个 120 帧窗口（上界） 超 8.33ms ≤11 帧（容许 0） 超 11ms ≤0 帧（容许 0） 掉帧 ≤0.00% max ≤9.80ms
- catppuccin-latte: omarchy switch 2: 约 1 帧 2 个 120 帧窗口（上界） 超 8.33ms ≤1 帧（容许 0） 超 11ms ≤1 帧（容许 0） 掉帧 ≤100.00% max ≤28.95ms
- gruvbox: omarchy switch 3: 约 3 帧 2 个 120 帧窗口（上界） 超 8.33ms ≤3 帧（容许 0） 超 11ms ≤3 帧（容许 0） 掉帧 ≤100.00% max ≤43.70ms
- flexoki-light: omarchy switch 4: 约 1 帧 2 个 120 帧窗口（上界） 超 8.33ms ≤1 帧（容许 0） 超 11ms ≤1 帧（容许 0） 掉帧 ≤100.00% max ≤43.70ms
- nord: omarchy switch 5: 约 1 帧 2 个 120 帧窗口（上界） 超 8.33ms ≤1 帧（容许 0） 超 11ms ≤1 帧（容许 0） 掉帧 ≤100.00% max ≤43.70ms
- rose-pine: omarchy switch 6: 约 1 帧 2 个 120 帧窗口（上界） 超 8.33ms ≤1 帧（容许 0） 超 11ms ≤1 帧（容许 0） 掉帧 ≤100.00% max ≤43.70ms
- ortho: omarchy switch 7: 约 1 帧 2 个 120 帧窗口（上界） 超 8.33ms ≤1 帧（容许 0） 超 11ms ≤1 帧（容许 0） 掉帧 ≤100.00% max ≤43.70ms
