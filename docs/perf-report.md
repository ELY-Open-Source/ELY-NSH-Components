# 性能与验证报告

帧耗时数值在全部组件完成后统一测量（T64，用户 2026-12-09 指示）；口径见 `docs/perf.md`。本文件先记 T12 纵向验证的结构结论与风格还原。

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
- Omarchy 为 llvmpipe 软件渲染（L6），页面首帧可达数秒（L13）；帧预算结论随 T64。
- 测试工具限制与 workaround 见 `docs/limits.md` L9–L13。
