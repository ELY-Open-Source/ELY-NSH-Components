# 组件约定

每个组件遵守以下约定。代码样例见 `crates/ely-base/src/styled/button.rs`（0001 Button）与 `crates/ely-finance/src/trading_hotkey_bar.rs`（0395 TradingHotkeyBar）。

## 分层与导出

| 层 | 位置 | 内容 |
|---|---|---|
| 无样式层 | `nsh_base` 组件；`nsh_base` 没有的行为放 `ely-base/src/behavior/` | 行为、状态、焦点、键盘、无障碍 |
| 样式层 | `ely-base/src/styled/`、`crates/ely-<领域>` | 外观，只读 `tokens.rs` 与主题角色色 |
| 导出 | `crates/ely-ui`、`crates/ely-<领域>` | `ely-ui` 的 `#[native_module("ely/ui")]` 注册基础组件、`Themes` 模块与字体；每个领域 crate 的 `#[native_module("ely/<领域>")]` 注册本领域组件 |

- 0001–0360 在 `ely-base`，组合层在 `ely-<领域>`，只依赖 `ely-base` 与 `nsh-core`（宏与 prelude），不依赖 `nsh-base`，布局用 `ely-base` 的布局原语（A6）。
- 基础组件在 `crates/ely-ui/src/lib.rs` 加一行 `register::<…>()`；领域组件由 `tools/compose.py` 写进该领域 `lib.rs` 的注册块。nsh.json 的 `rust` 列出 `crates/ely-ui` 与全部领域 crate；同一类型被两个集合注册会 panic（`docs/limits.md`）。领域注册放在一个块里：nsh 不拆分该集合，web 上整个领域是一个 gate（nsh 每个 runtime 最多 127 个按需 gate，`MAX_LAZY`）。
- 构造函数名由 `#[component]` 按 snake case 生成：`HStack` → `h_stack()`。
- 组件文件首行 `//! NNNN Name: …`，同文件一个 `#[component] pub fn Name`；`tools/source.py` 据此找组件。
- 合并为 Variant 的组件：主组件 Variant 成员文档写 `/// Alias NNNN Name: …`，别名与 manifest 由 `tools/manifest.py` 生成（`docs/similarity.md`）。

## 渲染树写法

`tools/scan` 读组件的渲染树（`docs/similarity.md`），只认下列写法，其余报错：

- 渲染树写在 `#[component]` 函数体内；不写返回元素的辅助函数。
- 子元素经 `.child(…)` / `.children(…)` 传入；动态列表用 `dynamic(move || … .map(|x| 构造函数()) …)`。
- 构造函数按名调用，不在宏里调用，不用 `use … as` 改名。
- 元素绑定用 `let 名 = …;`，名字不遮蔽，绑定必须被使用；不解构绑定元素。

## Props

- 每个组件不超过 8 个 props。
- 外观只用本组件的 Variant 枚举（`#[derive(PropEnum, Default)]`，`#[default]` 标在零值上，字段加 `#[prop(default)]`）；不加外观布尔字段。布尔 props 只允许行为状态：disabled、checked、selected、open、expanded、pressed、loading、required、read_only、invalid、indeterminate（`tools/ci.py` `STATE_FLAGS`）。
- 尺寸用 `ely_base::Size`：`default`（零值，参考图尺寸）、`small`、`large`。Button 高 40/32/48 pt。
- 可变 props 用 `Prop<T>`，在闭包里读，主题与 props 变化只重算绑定。

## 颜色与主题

- 颜色只经 `tokens::color::<角色>()` 读取，放在闭包里（`.bg(move || color::card())`）才随主题与明暗变化。角色表见 `docs/style-spec.md`「颜色角色」。
- 主题缺角色时 `color::*` panic（`theme lacks color token`），不回退。Rust 根组件用 `Root::tokens(theme::tokens("orthographic")?)` 起步；TSX 应用由 nsh.json `"theme"` 起步。
- 运行时切换：Rust `ely_base::theme::apply(id)`，TSX `Themes.set(id)`（`async fn`，在核心任务中调用 `set_tokens`）。只重绘读取 token 的绑定，不新建、不删除视图（`crates/ely-ui/tests/ui/theme.rs` 断言）。
- 明暗跟随系统：不调用 `setColorScheme`，`Appearance` 默认 `System`。

## 动效

- 时长与曲线只取 `tokens::motion`（R3、R4）。跟手交互（拖动、旋钮、推子）同帧设值，不做缓动。
- 离散状态变化（悬停、按下、焦点）用 `motion::state_transition(el)`：颜色过渡，`FAST` + `OUT`。
- 动画值用 `motion::animate(&value, to, ms, easing)`；减少动态效果开启时直接设值。
- 时长用 `motion::duration(ms)`，减少动态效果开启时为 0。

## 无障碍与键盘

- 按压类组件基于 `nsh_base::button()` 等无样式组件，角色、焦点、禁用状态由其提供；纯图标组件设 `accessibility_label`。
- 焦点态用 `ring` 角色色描边（`.focus(..)`）。
- 快捷键用 `on_key(keystroke, ..)`，随组件 owner 注册与注销；桌面端触发，移动端保留不触发。

## 自适应

- 桌面与触控以 `is_desktop()` 区分。
- 触控目标 ≥ 44 pt：绘制尺寸不变，`hit_slop(move || adaptive::touch_slop(height))` 补足；桌面无 slop。
- 悬停样式只在有指针的平台生效。

## 注释与测试

- 注释与文档注释不超过 1 行。
- 组件行为测试放 `crates/ely-ui/tests/ui/<snake 名>.rs`（一个测试二进制，每个组件一个模块，`main.rs` 的 `start::<Probe>()` 启动），用 `nsh_testing::Headless`。
- demo 放 `gallery/demos/<Name>.tsx`，导出 `Demo`；`gallery/pages.ts`、`manifest.json`、`ely/aliases.tsx` 由 `python tools/manifest.py` 生成，不手改。
- 每批提交前跑 `python tools/gate.py NNNN-NNNN`。
