<p align="center">
  <img src="docs/media/banner.png" alt="ELY NSH UI" width="100%">
</p>

<p align="center"><b>NSH v0.12.0 正交工业组件库。</b></p>

<p align="center">
  <a href="https://elynsh.elydora.com">elynsh.elydora.com</a> ·
  <a href="README.md">English</a>
</p>

<p align="center">
  <a href="https://github.com/ELY-Open-Source/ELY-NSH-Components/actions/workflows/ci.yml"><img src="https://github.com/ELY-Open-Source/ELY-NSH-Components/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-111111?labelColor=F74200" alt="MIT"></a>
  <a href="https://github.com/ELY-Open-Source/ELY-NSH-Components/releases"><img src="https://img.shields.io/github/v/release/ELY-Open-Source/ELY-NSH-Components?color=111111&labelColor=F74200" alt="Release"></a>
</p>

ELY NSH UI 是面向 longbridge Native Shell (NSH) v0.12.0 的 Rust 组件库，共 2640 组件 = 360 基础（含 40 别名）+ 2280 领域（含 4 别名）。基础组件由 `"ely/ui"` 导出，20 个领域 crate 由 `"ely/<domain>"` 按需导出；配套运行时领域文案覆盖（`DomainCopy`）、声明式 TOML 组合生成器、设计 token、10 套明暗主题与 Omarchy Linux 实时跟随，适配六大平台。

<p align="center">
  <a href="https://github.com/ELY-Open-Source/ELY-NSH-Components/releases/download/v0.1.0/ely-nsh-ui.mp4"><img src="docs/media/film-preview.gif" alt="ELY NSH UI film" width="100%"></a>
</p>

<p align="center">
  <a href="https://github.com/ELY-Open-Source/ELY-NSH-Components/releases/download/v0.1.0/ely-nsh-ui.mp4"><b>观看 5 分钟发布影片</b></a><br>
  一粒朱红圆点展开为控件、2640 块图格与标识，纯几何一镜到底。
</p>

<img src="docs/media/storyboard.png" alt="" width="100%">

## 特性

- 正交工业风格：扁平二维矢量，无透视阴影，token 注明来源图。
- 2640 组件 = 360 基础（320 个 Rust 基础组件由 `"ely/ui"` 导出 + 40 个 TSX 别名）+ 2280 领域（2276 个 Rust 领域组件分布于 20 个按需选装的 `"ely/<domain>"` crate + 4 个 TSX 别名）；props ≤ 8，Variant 控外观。
- 全部 20 个领域支持运行时文案覆盖（`DomainCopy`），缺省回退默认英文并保留占位符。
- 声明式 TOML 组合生成器（`tools/compose.py`），仅组合基础组件。
- 独立消费 crates.io 上的 `ely-nsh-base` 时默认开启 `qr`、`barcode` 与 `highlight` feature，可设 `default-features = false` 按需裁剪（关闭 `highlight` 后 `RichTextEditor` 代码块、`MarkdownEditor` 与 `CodeEditor` 不做语法高亮）。
- 10 套 NSH cssVars 明暗主题，支持运行时切换。
- 第 11 套主题经 inotify 实时跟随 Omarchy，免重启保状态。
- 覆盖六平台（含 WebAssembly），所有组件自适应桌面与手机。
- 含角色、标签与键盘操作，触控 ≥ 44 pt，达标对比度并支持减动效。

## 安装

1. 从 nsh.dev 安装 NSH CLI v0.12.0。
2. 将本仓库以子模块引入 `vendor/ely`。
3. 在 `nsh.json` 中配置必装的 `vendor/ely/crates/ely-ui`、按需选装的领域 crate（`vendor/ely/crates/ely-<domain>`），并将 `theme` 指向 `vendor/ely/themes/orthographic.json`。
4. 在 TSX 中从 `"ely/ui"` 导入基础组件，从 `"ely/<domain>"` 导入领域组件。
5. 执行 `nsh run` 运行，`nsh test` 测试。

```sh
git submodule add https://github.com/ELY-Open-Source/ELY-NSH-Components vendor/ely
```

```json
{
  "rust": [
    "vendor/ely/crates/ely-ui",
    "vendor/ely/crates/ely-finance"
  ],
  "theme": "vendor/ely/themes/orthographic.json"
}
```

可选领域 crate（`vendor/ely/crates/ely-<domain>` → `"ely/<domain>"`）：

`ely-finance`, `ely-banking`, `ely-commerce`, `ely-logistics`, `ely-medical`, `ely-education`, `ely-saas`, `ely-devtools`, `ely-audio`, `ely-video`, `ely-home`, `ely-car`, `ely-travel`, `ely-social`, `ely-media`, `ely-game`, `ely-industry`, `ely-energy`, `ely-gov`, `ely-ai`。

44 个 TSX 别名按路径从仓库导入：`ely/aliases.tsx`（40 个基础别名）、`ely/aliases-finance.tsx`（2 个金融别名）、`ely/aliases-game.tsx`（2 个游戏别名）。

全部 22 个 Rust crate 在 crates.io 上按 `ely-nsh-base`、`ely-nsh-ui`、`ely-nsh-<domain>` 命名发布。独立在 `Cargo.toml` 中消费 `ely-nsh-base` 时，默认开启 `qr`、`barcode` 与 `highlight` feature；如不需要可配置 `default-features = false`（关闭 `highlight` 后 `RichTextEditor` 代码块、`MarkdownEditor` 与 `CodeEditor` 不做语法高亮）。`ely-nsh-shadcn` 是另一个独立的库，不在这 22 个 crate 之内。

需要把组件整体放大时，构建时设环境变量 `ELY_SCALE`（1 到 3，不设为 1；例如 `ELY_SCALE=1.75 nsh package --target web`，PowerShell 里先执行 `$env:ELY_SCALE = "1.75"`）：字号、行高、间距、控件尺寸、圆角与描边按同一倍数放大，组件代码不用改。倍数在构建时确定；主题 JSON 里的 `radius`、Toast 与 Tooltip 的入场位移，以及应用自己的 TSX 布局不随倍数变化。NSH 0.11 判断是否需要重新构建时不看 `ELY_SCALE`，改倍数后请先删掉应用 `.nsh/rust` 与 `.nsh/rust-describe` 里的 `.built` 文件夹再构建。

下方快速示例构建一个旋钮与一个主题切换按钮。

```tsx
import { mount, signal, View } from "nsh";
import { Button, Knob, Themes } from "ely/ui";

function App() {
  const level = signal(0.5);
  return (
    <View class="flex-1 items-center justify-center gap-6 bg-background">
      <Knob label="增益" value={level()} onChange={({ value }) => level.set(value)} />
      <Button label="主题" variant="accent" onPress={() => Themes.set("phosphor")} />
    </View>
  );
}

mount(App);
```

## 主题

运行时以 Themes.set 切换主题或 follow 跟随 Omarchy，免重建树。

<img src="docs/media/themes.svg" alt="ORTHOGRAPHIC AMBER VOLT PHOSPHOR VERDIGRIS CYANOTYPE COBALT ULTRAVIOLET MAGENTA CARMINE" width="100%">

## 领域文案覆盖与本地化

全部 20 个领域 crate 均支持通过 `DomainCopy`（从 `"ely/ui"` 导入）在运行时覆盖文案：

- `DomainCopy.set(domain, overrides)` — 整体替换指定领域的运行时覆盖表。须先加载对应领域 crate 并在活动 NSH surface 内调用；未列键回退默认英文，未知或未加载领域、未知键、缺失 `{name}` 占位符、`" | "` 列表段数不符以及无活动运行时均会被拒绝。
- `DomainCopy.reset(domain?)` — 重置指定领域覆盖表；省略参数时重置全部领域。
- `DomainCopy.get(domain)` — 返回指定领域当前生效的完整文案表（默认英文叠加已覆盖键）。
- `DomainCopy.domains()` — 返回全部已注册领域名。

已知边界：

- 基础组件（`0001`–`0360`）的内置标签不在领域文案覆盖范围内，直接通过组件 props 传入。
- 调用 `DomainCopy.set` 会重建该领域已挂载组件的子树（外部 props 保持，局部瞬时状态重置）；`Themes.set` 始终免重建。

```tsx
import { mount, View } from "nsh";
import { Button, DomainCopy } from "ely/ui";
import { AlgoOrderPanel } from "ely/finance";

function App() {
  return (
    <View class="flex-1 gap-4 bg-background p-4">
      <Button
        label="中文"
        onPress={() =>
          DomainCopy.set("finance", {
            AO_TITLE: "算法委托",
            AO_QTY: "共 {qty} 股",
          })
        }
      />
      <AlgoOrderPanel qty={500} />
    </View>
  );
}

mount(App);
```

## 文档

| | |
|---|---|
| [style-spec.md](docs/style-spec.md) | 视觉规范、token 与来源图索引。 |
| [themes.md](docs/themes.md) | 十套明暗主题与 cssVars 生成说明。 |
| [omarchy.md](docs/omarchy.md) | Omarchy 实时跟随与对比度校正。 |
| [compose.md](docs/compose.md) | 声明式 TOML 组合生成器规范。 |
| [conventions.md](docs/conventions.md) | 组件 props、变体与尺寸约定。 |
| [perf.md](docs/perf.md) | 帧耗时基准测试框架与场景说明。 |
| [perf-report.md](docs/perf-report.md) | 各测试设备的帧耗时实测报告。 |
| [limits.md](docs/limits.md) | 已知平台限制与未覆盖项。 |
| [snapshots.md](docs/snapshots.md) | 跨平台视觉快照采集与存储。 |
| [site.md](docs/site.md) | 落地页与 WebAssembly 展厅构建契约。 |
| [environment.md](docs/environment.md) | 构建工具链与各测试机环境说明。 |
| [similarity.md](docs/similarity.md) | 渲染树结构扫描与相似度指标。 |

## 验收状态

十项 CI 验收检查的当前状态（已通过 8 项）。

第 8、10 项未达标：双移动端缺帧测，macOS 未全测，Omarchy 为虚拟机软渲染（跟随本身 21–53 ms）。此外，第 8 项帧测数据早于 v0.2.0 的领域文案覆盖改写。

[docs/ci-report.md](docs/ci-report.md)

## 发布

采用语义化版本与 vX.Y.Z 标签；GitHub Releases 附发布说明与影片，CHANGELOG.md 记录变更。

[CHANGELOG.md](CHANGELOG.md)

## 许可

本项目采用 MIT 许可。

发布影片配乐署名：

```
"Riptide" Kevin MacLeod (incompetech.com)
Licensed under Creative Commons: By Attribution 4.0 License
http://creativecommons.org/licenses/by/4.0/
Edited: shortened and mastered.
```
