# 结构相似度（A7）

`tools/similarity.py` 计算两个组件渲染树的相似度；`tools/ci.py` 第 3 项与 `tools/gate.py` 用它。

## 渲染树

`tools/scan`（Rust，`syn` 语法树）从组件函数体读出，不运行组件。运行期取不到组件层级：NSH v0.4.0 与 v0.9.0 的组件节点（`ElKind::Component`）均为 `pub(crate)`。

- 节点是构造函数调用：ely-base 组件（记组件名，如 `Button`）、NSH 原语（`view`、`text` 等）、`nsh_base::` 控件；`ely_base::`、`nsh_core::…::` 前缀同样识别。
- 子节点是调用链中方法参数产出的元素（`.child(…)`、`.children(…)` 等）；非构造函数调用（`dynamic`、迭代器 `map`、闭包）把参数里的元素原样传出；`if` / `match` 各分支都计入。
- `canvas` 节点的子节点另含其绘制闭包里每处 `Painter` 绘制调用（`arc`、`stroke`、`fill_svg` 等，不含样式设置），标签 `paint.<方法>`；否则所有纯 canvas 组件都是同一个单节点树，相似度恒为 1（T15 Icon 对 Knob）。
- 颜色 token 调用（`color::input()`、`tokens::color::card`）不是节点：`color::` 下的函数与原语同名也不算构造函数（T16 `color::input` 对 `input`）。
- `let` 绑定按块作用域跟踪，元素挂到绑定被使用的位置。
- 字面量 Variant（`.variant(ButtonVariant::Accent)`）记入标签：`Button[accent]`；来自 props 或数据的 Variant 只记组件名，相似度因此偏高、偏向合并。

读不了的写法报错，`tools/ci.py` 第 3 项与 manifest 生成失败（`docs/conventions.md`「渲染树写法」）：返回元素的辅助函数、宏里的构造函数、`use … as` 重命名构造函数、涉及元素的同名 `let` 遮蔽、建了不用或丢弃的元素、用模式解构绑定元素、扫描器不读的表达式里的元素。

组合组件由生成器从声明式描述产出（A16）；生成的 Rust 同样经 `tools/scan` 读树，描述与生成代码一致由 T44 的生成器检查保证（A19）。

## 度量

- 每个节点取从根到它的路径上最后 1–3 个标签，作为 shingle；整棵树的 shingle 计数成多重集。
- 相似度 = 两个多重集的交 ÷ 并（按计数，加权 Jaccard）。都为空时为 0。
- 大于 0.8 的组件对必须合并（PRD §6），合并后只剩主组件的源码，不再参与比较。

## 校准

样本在 `tools/test_similarity.py` 的 `CALIBRATION`，测试断言下列数值：

| 样本 | 相似度 | 结论 |
|---|---|---|
| 同一结构，文字不同 | 1.00 | 合并 |
| 大卡片（4 行 × 3 叶）少一个叶子 | 0.94 | 合并 |
| 大卡片多一行 | 0.81 | 合并 |
| 两个按钮对三个按钮 | 0.71 | 不合并 |
| 卡片加一个页脚 | 0.64 | 不合并 |
| 加一个图标 | 0.60 | 不合并 |
| 两个按钮对四个按钮 | 0.56 | 不合并 |
| 一个按钮的 Variant 不同 | 0.43 | 不合并 |
| 横排对竖排 | 0.25 | 不合并 |

0.8 只合并结构几乎相同的组件：小树改一处即低于阈值，大树改一处仍高于阈值。

## 合并

被合并的组件成为主组件 Variant 枚举的一个成员，成员文档写 `/// Alias NNNN Name: …`。`tools/manifest.py` 据此在 manifest 记 `aliasOf`（主组件编号、名称、Variant），在 `ely/aliases.tsx` 生成 TSX 别名 `export const Name = (props) => <Main {...props} variant="…" />`（A5），gallery 用主组件的 demo 展示别名。
