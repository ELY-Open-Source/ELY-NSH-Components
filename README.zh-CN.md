<p align="center">
  <img src="docs/media/banner.png" alt="ELY NSH UI" width="100%">
</p>

<p align="center"><b>NSH v0.9.0 正交工业组件库。</b></p>

<p align="center">
  <a href="https://elynsh.elydora.com">elynsh.elydora.com</a> ·
  <a href="README.md">English</a>
</p>

<p align="center">
  <a href="https://github.com/ELY-Open-Source/ELY-NSH-Components/actions/workflows/ci.yml"><img src="https://github.com/ELY-Open-Source/ELY-NSH-Components/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-111111?labelColor=F74200" alt="MIT"></a>
  <a href="https://github.com/ELY-Open-Source/ELY-NSH-Components/releases"><img src="https://img.shields.io/github/v/release/ELY-Open-Source/ELY-NSH-Components?color=111111&labelColor=F74200" alt="Release"></a>
</p>

ELY NSH UI 是面向 NSH v0.9.0 的 Rust 组件库，在 TSX 中从 "ely/ui" 导入。库含 320 个基础组件、TOML 组合生成器、设计 token、10 套明暗主题与 Omarchy 实时跟随，适配六大平台。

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
- 320 基础组件由 ely/ui 导出，40 别名在 ely/aliases.tsx，props ≤ 8。
- TOML 组合生成器（tools/compose.py），仅组合基础组件。
- 10 套 NSH cssVars 明暗主题，支持运行时切换。
- 第 11 套主题经 inotify 实时跟随 Omarchy，免重启保状态。
- 覆盖六平台（含 WebAssembly），所有组件自适应桌面与手机。
- 含角色、标签与键盘操作，触控 ≥ 44 pt，达标对比度并支持减动效。

## 安装

1. 从 nsh.dev 安装 NSH v0.9.0。
2. 将本仓库以子模块引入 vendor/ely。
3. 在 nsh.json 配 rust 与主题路径。
4. 在 TSX 中从 "ely/ui" 导入组件。
5. 执行 nsh run 运行，nsh test 测试。

40 个 TSX 别名按路径从仓库的 ely/aliases.tsx 导入。

```sh
git submodule add https://github.com/ELY-Open-Source/ELY-NSH-Components vendor/ely
```

```json
{
  "rust": ["vendor/ely/crates/ely-ui"],
  "theme": "vendor/ely/themes/orthographic.json"
}
```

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

## 示例

0361–2640 共 2280 个跨 20 领域示例，由组合生成器构建，内置英文文案，仅随 gallery 发布，不包含在组件库安装中。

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

第 8、10 项未达标：双移动端缺帧测，macOS 未全测，Omarchy 为虚拟机软渲染（跟随本身 21–53 ms）。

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
