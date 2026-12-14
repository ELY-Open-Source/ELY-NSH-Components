# 组合组件描述（A16、A19、A54）

0361–2640 由 `tools/compose.py` 从 `compose/<领域>/*.toml` 生成。领域目录名即 crate 名：`compose/finance/` → `crates/ely-finance`。
生成物不手改；改描述后运行 `python tools/compose.py`，`tools/gate.py` 与 `tools/ci.py` 运行 `--check`，生成物过期即失败。
新领域先手写三处：`crates/ely-<领域>/Cargo.toml`（照抄已有领域）、根 `Cargo.toml` 的 members 与 workspace 依赖、`crates/ely-ui/Cargo.toml` 的 dev-dependencies（UI 测试用），并把 crate 目录加进 `nsh.json` 的 `rust`。

## 生成物

| 文件 | 来源 |
|---|---|
| `crates/ely-<领域>/src/<snake>.rs` | 每个主组件（非别名） |
| `crates/ely-<领域>/src/lib.rs` | `pub mod copy;`、手写模块（`hand`）与生成模块，各模块 `pub` 项再导出；`#[native_module("ely/<领域>")]` 在一个块里先调 `copy::register()` 再注册全部组件 |
| `crates/ely-<领域>/src/copy.rs` | `[copy]`：通过 `ely_base::domain_copy!` 声明的 writer 文案（默认英文，支持运行时经 `ely_base::copy` / `DomainCopy` 按域覆盖） |
| `crates/ely-ui/tests/ui/<snake>.rs`、`main.rs` | `probe` 与 `checks`，以及每个引用文案组件的差分覆盖测试 `<snake>_overrides_copy` |
| `gallery/demos/<Name>.tsx` | `demo`；组件按所在集合从 `ely/ui` 或 `ely/<领域>` 导入 |
| `gallery/samples/<领域>.ts` | `[sample]`：writer 写的示例数据，原样 |
| `perf/<snake>.test.ts` | 挂载与主题切换帧测 |

组件文件首行写描述哈希（`compose xxxxxxxx`），为该领域全部 toml 的 SHA-256 前 8 位。

## 表

- `hand = ["模块名", …]`：手写模块（T08 样例），只登记与再导出，不生成。
- `[copy]`：`KEY = "正文"`。TOML 源码中仍写 `copy::KEY`，生成器改写为运行时读取 `copy::KEY()` 并将组件体包进透明 `dynamic(move || { copy::track(); untracked(|| { ... }) })`（仅在调用 `DomainCopy.set`/`reset` 时重建该领域子树，不影响 `Themes.set` 免重建）；占位 `{name}` 用 `str::replace` 填；未定义的 key 或未分类用法直接报错。`--check` 与 `tools/ci.py` 校验全部 20 个领域不可覆盖文案键数为 0。
- `[sample]`：`key = "正文"` 或数组。demo 里写 `sample.key`。
- `[[component]]`：一个组件。

## 组件字段

| 字段 | 必填 | 含义 |
|---|---|---|
| `number`、`name` | 是 | 须与 `catalog/catalog.json` 一致 |
| `doc` | 是 | 一句话，写入文件首行与组件文档 |
| `alias_of`、`variant` | 别名必填 | 合并到主组件 `alias_of` 的 Variant 成员 `variant`（PRD §6，A5） |
| `items` | 否 | 原样 Rust 项（数据结构、常量），`pub` 项再导出 |
| `props` | 否 | `"名: 类型 # 文档"`，每条生成 `#[prop(default)] pub 名: Prop<类型>`，不超过 8 条 |
| `variants` | 否 | `"成员 # 文档"`，首个为零值；类型名 `<Name>Variant` |
| `events` | 否 | `"成员(类型) 参数名 # 文档"`；类型名 `<Name>Event` |
| `body` | 否 | 树之前的原样 Rust 语句（signal、闭包、`let` 元素） |
| `tree` | 主组件必填 | 缩进树，见下 |
| `probe` | 主组件必填 | 测试里挂载组件的 Rust 表达式，挂在滚动视图里、`said:` 行之下；事件处理写 `said.set(…)` |
| `checks` | 主组件必填 | `press <选择器>`、`key <键>`、`shows <选择器>`、`hides <选择器>`、`wait <毫秒>`；`@KEY` 换成文案，`@KEY#N` 换成 ` \| ` 分隔的第 N 段（从 0 起）；`@^KEY` 取大写（基础组件大写显示的文字）；有 `key` 步时测试在 macOS 环境下跑（桌面键盘焦点）；有 `wait` 步时用手动时钟，`press`/`key` 后不等静止，由 `wait` 推进时间 |
| `demo` | 主组件必填 | 以 `<` 开头为 JSX 片段（包进 `<View class="gap-6">`），否则为函数体 |

## 缩进树

每行是一个元素的 Rust 构造表达式；下一级缩进（2 空格）的行是它的 `.child(…)`；以 `.` 开头的行、括号未闭合时的后续行，接在上一行的调用链后。
生成代码符合 `docs/conventions.md`「渲染树写法」，由 `tools/scan` 读树。

```toml
tree = '''
panel().title(copy::QH_TITLE).variant(PanelVariant::Ruled)
  stack().variant(StackVariant::Row)
    number_display().label(copy::QH_LAST)
      .value(Prop::bind(move || props.last.get()))
    sparkline().label(copy::QH_TREND).values(props.trend)
'''
```

`ely_nsh_base` 的导入由生成器按代码里出现的导出名推出；其余路径写全（`ely_nsh_base::motion::animate`）。
