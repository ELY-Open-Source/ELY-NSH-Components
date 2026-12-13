# 主题 token

交付第 5 项：主题 token 与 Omarchy 映射。十套内置主题由 `docs/style-spec.md` 的规则 R17 从基础主题外推；角色含义与来源图片见其「颜色角色」与「主题」两节。第 11 号主题 `omarchy` 的摘要见本文末节，路径、配色格式、实时更新与实机结果见 `docs/omarchy.md`。

来源：`style/tokens.json` 经 `python tools/tokens.py` 生成 `themes/*.json`、`crates/ely-base/src/tokens.rs` 与 `themes.rs`；`python tools/tokens.py --check` 校验生成物未过期。本文两张表与 `themes/*.json` 逐值一致（10 套 × 31 个 token × 浅/深，2026-12-12 核对）；不一致时以 json 为准。

## 格式

- 每套主题一个文件 `themes/<id>.json`，NSH `cssVars` 格式：`theme`、`light`、`dark` 三组。`theme` 十套相同：`radius` 12px，`font-sans` Inter，`font-mono` ELY Mono，`font-dot` Doto；字体只列随包字体，中文由系统级联回退（R13，A84，4831f4e5）。
- `themes/index.json` 列出 id、名称、中文名与色相，顺序即主题栏顺序；第一套 `orthographic` 为默认主题。
- 组件只按角色取色（`ely-base` 的 `color::` 函数），切换主题时 NSH `set_tokens` 改写变量，不重建组件树（A82，UI 测试每次切主题后断言无视图创建或删除）。
- 明暗跟随系统（`colorScheme()`）；Omarchy 上选 OMARCHY 时跟随 `omarchy-theme-color mode`。换主题（`Themes.set`）不改明暗：应用用 `setColorScheme` 指定的明暗保留，只有跟随 Omarchy 设定的明暗在换回内置主题时恢复跟随系统（`crates/ely-ui/tests/ui/theme.rs`）。

## 浅色（`light`）

| token | `orthographic` | `amber` | `volt` | `phosphor` | `verdigris` | `cyanotype` | `cobalt` | `ultraviolet` | `magenta` | `carmine` |
|---|---|---|---|---|---|---|---|---|---|---|
| `background` | #EAE9E4 | #E7EAE4 | #E4EAE4 | #E4EAE8 | #E4E9EA | #E4E5EA | #E7E4EA | #EAE4EA | #EAE4E6 | #EAE5E4 |
| `foreground` | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 |
| `card` | #F7F6F2 | #F5F7F2 | #F2F7F2 | #F2F7F5 | #F2F6F7 | #F2F3F7 | #F4F2F7 | #F7F2F7 | #F7F2F4 | #F7F3F2 |
| `card-foreground` | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 |
| `popover` | #F7F6F2 | #F5F7F2 | #F2F7F2 | #F2F7F5 | #F2F6F7 | #F2F3F7 | #F4F2F7 | #F7F2F7 | #F7F2F4 | #F7F3F2 |
| `popover-foreground` | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 |
| `primary` | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 |
| `primary-foreground` | #F7F6F2 | #F5F7F2 | #F2F7F2 | #F2F7F5 | #F2F6F7 | #F2F3F7 | #F4F2F7 | #F7F2F7 | #F7F2F4 | #F7F3F2 |
| `secondary` | #F7F6F2 | #F5F7F2 | #F2F7F2 | #F2F7F5 | #F2F6F7 | #F2F3F7 | #F4F2F7 | #F7F2F7 | #F7F2F4 | #F7F3F2 |
| `secondary-foreground` | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 |
| `muted` | #D2D1CC | #CFD2CC | #CCD2CC | #CCD2D0 | #CCD1D2 | #CCCDD2 | #CFCCD2 | #D2CCD2 | #D2CCCE | #D2CDCC |
| `muted-foreground` | #5C5A54 | #585B53 | #535C53 | #535C58 | #545A5C | #56575E | #5A565F | #5E555E | #5E5559 | #5D5755 |
| `accent` | #F74200 | #9A8500 | #509600 | #009B0A | #009866 | #008CBF | #0022FF | #7700FF | #EB00DB | #FF0055 |
| `accent-foreground` | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #F4F2F7 | #F7F2F7 | #111111 | #111111 |
| `destructive` | #C43400 | #C43400 | #C33400 | #C33400 | #C23400 | #BF3300 | #BF3300 | #C03300 | #C03300 | #C03300 |
| `border` | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 |
| `input` | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 |
| `ring` | #F74200 | #9A8500 | #509600 | #009B0A | #009866 | #008CBF | #0022FF | #7700FF | #EB00DB | #FF0055 |
| `chart-1` | #F74200 | #9A8500 | #509600 | #009B0A | #009866 | #008CBF | #0022FF | #7700FF | #EB00DB | #FF0055 |
| `chart-2` | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 |
| `chart-3` | #5C5A54 | #585B53 | #535C53 | #535C58 | #545A5C | #56575E | #5A565F | #5E555E | #5E5559 | #5D5755 |
| `chart-4` | #88867D | #83877B | #7D887D | #7D8884 | #7E8789 | #81838C | #86818D | #8C808C | #8C8085 | #8B8280 |
| `chart-5` | #38754B | #38754B | #38754B | #38754B | #37754B | #36724A | #36724A | #37734A | #37734A | #37734A |
| `ely-led-off` | #D2D1CC | #CFD2CC | #CCD2CC | #CCD2D0 | #CCD1D2 | #CCCDD2 | #CFCCD2 | #D2CCD2 | #D2CCCE | #D2CDCC |
| `ely-inverse` | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 |
| `ely-inverse-foreground` | #F7F6F2 | #F5F7F2 | #F2F7F2 | #F2F7F5 | #F2F6F7 | #F2F3F7 | #F4F2F7 | #F7F2F7 | #F7F2F4 | #F7F3F2 |
| `ely-inverse-accent` | #FF4400 | #FFDD00 | #88FF00 | #00FF11 | #00FFAA | #00BBFF | #4861FF | #983DFF | #FF00EE | #FF0055 |
| `ely-inverse-line` | #2D2C2A | #2C2D2A | #2A2D2A | #2A2D2B | #2A2D2D | #2A2B2D | #2B2A2D | #2D2A2D | #2D2A2C | #2D2A2A |
| `ely-signal` | #38754B | #38754B | #38754B | #38754B | #37754B | #36724A | #36724A | #37734A | #37734A | #37734A |
| `ely-disabled` | #9A9890 | #969A90 | #909A90 | #909A96 | #90989A | #90929A | #94909A | #9A909A | #9A9094 | #9A9290 |
| `ely-hatch` | #88867D | #83877B | #7D887D | #7D8884 | #7E8789 | #81838C | #86818D | #8C808C | #8C8085 | #8B8280 |

## 深色（`dark`）

| token | `orthographic` | `amber` | `volt` | `phosphor` | `verdigris` | `cyanotype` | `cobalt` | `ultraviolet` | `magenta` | `carmine` |
|---|---|---|---|---|---|---|---|---|---|---|
| `background` | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 |
| `foreground` | #F7F6F2 | #F5F7F2 | #F2F7F2 | #F2F7F5 | #F2F6F7 | #F2F3F7 | #F4F2F7 | #F7F2F7 | #F7F2F4 | #F7F3F2 |
| `card` | #2D2C2A | #2C2D2A | #2A2D2A | #2A2D2B | #2A2D2D | #2A2B2D | #2B2A2D | #2D2A2D | #2D2A2C | #2D2A2A |
| `card-foreground` | #F7F6F2 | #F5F7F2 | #F2F7F2 | #F2F7F5 | #F2F6F7 | #F2F3F7 | #F4F2F7 | #F7F2F7 | #F7F2F4 | #F7F3F2 |
| `popover` | #2D2C2A | #2C2D2A | #2A2D2A | #2A2D2B | #2A2D2D | #2A2B2D | #2B2A2D | #2D2A2D | #2D2A2C | #2D2A2A |
| `popover-foreground` | #F7F6F2 | #F5F7F2 | #F2F7F2 | #F2F7F5 | #F2F6F7 | #F2F3F7 | #F4F2F7 | #F7F2F7 | #F7F2F4 | #F7F3F2 |
| `primary` | #F7F6F2 | #F5F7F2 | #F2F7F2 | #F2F7F5 | #F2F6F7 | #F2F3F7 | #F4F2F7 | #F7F2F7 | #F7F2F4 | #F7F3F2 |
| `primary-foreground` | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 |
| `secondary` | #2D2C2A | #2C2D2A | #2A2D2A | #2A2D2B | #2A2D2D | #2A2B2D | #2B2A2D | #2D2A2D | #2D2A2C | #2D2A2A |
| `secondary-foreground` | #F7F6F2 | #F5F7F2 | #F2F7F2 | #F2F7F5 | #F2F6F7 | #F2F3F7 | #F4F2F7 | #F7F2F7 | #F7F2F4 | #F7F3F2 |
| `muted` | #2D2C2A | #2C2D2A | #2A2D2A | #2A2D2B | #2A2D2D | #2A2B2D | #2B2A2D | #2D2A2D | #2D2A2C | #2D2A2A |
| `muted-foreground` | #B6B5B0 | #B3B6B0 | #B0B6B0 | #B0B6B4 | #B0B5B6 | #B0B1B6 | #B3B0B6 | #B6B0B6 | #B6B0B2 | #B6B1B0 |
| `accent` | #FF4400 | #FFDD00 | #88FF00 | #00FF11 | #00FFAA | #00BBFF | #566DFF | #A14DFF | #FF00EE | #FF0055 |
| `accent-foreground` | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 |
| `destructive` | #FF5C20 | #FF5D22 | #FF5C20 | #FF5C20 | #FF5C20 | #FF591C | #FF571A | #FF581B | #FF581B | #FF581B |
| `border` | #9A9890 | #969A90 | #909A90 | #909A96 | #90989A | #90929A | #94909A | #9A909A | #9A9094 | #9A9290 |
| `input` | #9A9890 | #969A90 | #909A90 | #909A96 | #90989A | #90929A | #94909A | #9A909A | #9A9094 | #9A9290 |
| `ring` | #FF4400 | #FFDD00 | #88FF00 | #00FF11 | #00FFAA | #00BBFF | #4861FF | #983DFF | #FF00EE | #FF0055 |
| `chart-1` | #FF4400 | #FFDD00 | #88FF00 | #00FF11 | #00FFAA | #00BBFF | #4861FF | #983DFF | #FF00EE | #FF0055 |
| `chart-2` | #F7F6F2 | #F5F7F2 | #F2F7F2 | #F2F7F5 | #F2F6F7 | #F2F3F7 | #F4F2F7 | #F7F2F7 | #F7F2F4 | #F7F3F2 |
| `chart-3` | #B6B5B0 | #B3B6B0 | #B0B6B0 | #B0B6B4 | #B0B5B6 | #B0B1B6 | #B3B0B6 | #B6B0B6 | #B6B0B2 | #B6B1B0 |
| `chart-4` | #9A9890 | #969A90 | #909A90 | #909A96 | #90989A | #90929A | #94909A | #9A909A | #9A9094 | #9A9290 |
| `chart-5` | #50A86C | #50A86C | #50A86C | #50A86C | #50A86C | #50A86C | #50A86C | #50A86C | #50A86C | #50A86C |
| `ely-led-off` | #2D2C2A | #2C2D2A | #2A2D2A | #2A2D2B | #2A2D2D | #2A2B2D | #2B2A2D | #2D2A2D | #2D2A2C | #2D2A2A |
| `ely-inverse` | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 | #111111 |
| `ely-inverse-foreground` | #F7F6F2 | #F5F7F2 | #F2F7F2 | #F2F7F5 | #F2F6F7 | #F2F3F7 | #F4F2F7 | #F7F2F7 | #F7F2F4 | #F7F3F2 |
| `ely-inverse-accent` | #FF4400 | #FFDD00 | #88FF00 | #00FF11 | #00FFAA | #00BBFF | #4861FF | #983DFF | #FF00EE | #FF0055 |
| `ely-inverse-line` | #2D2C2A | #2C2D2A | #2A2D2A | #2A2D2B | #2A2D2D | #2A2B2D | #2B2A2D | #2D2A2D | #2D2A2C | #2D2A2A |
| `ely-signal` | #50A86C | #50A86C | #50A86C | #50A86C | #50A86C | #50A86C | #50A86C | #50A86C | #50A86C | #50A86C |
| `ely-disabled` | #9A9890 | #969A90 | #909A90 | #909A96 | #90989A | #90929A | #94909A | #9A909A | #9A9094 | #9A9290 |
| `ely-hatch` | #9A9890 | #969A90 | #909A90 | #909A96 | #90989A | #90929A | #94909A | #9A909A | #9A9094 | #9A9290 |

## 对比度

`python tools/contrast.py` 按 `style/tokens.json` 的 `contrast` 表检查：正文 15 对（≥ 4.5），图形 15 对（≥ 3）；当前输出 10 套主题均为 0 failures。下表为各主题最低值（四舍五入两位，与该脚本同一算法核对，2026-12-12）；同色 token 并列最低时只列一对（如 `ring` 与 `accent`、`chart-1` 同值）。

| 主题 | 浅色正文 | 浅色图形 | 深色正文 | 深色图形 |
|---|---|---|---|---|
| `orthographic` | 4.50（`destructive` / `background`） | 3.01（`ring` / `background`） | 4.52（`destructive` / `card`） | 4.04（`ring` / `card`） |
| `amber` | 4.50（`destructive` / `background`） | 3.02（`ring` / `background`） | 4.51（`destructive` / `card`） | 4.72（`chart-5` / `card`） |
| `volt` | 4.51（`ely-signal` / `background`） | 3.01（`ring` / `background`） | 4.51（`destructive` / `card`） | 4.75（`chart-5` / `card`） |
| `phosphor` | 4.51（`muted-foreground` / `muted`） | 3.03（`ring` / `background`） | 4.51（`destructive` / `card`） | 4.74（`chart-5` / `card`） |
| `verdigris` | 4.50（`ely-signal` / `background`） | 3.02（`ring` / `background`） | 4.50（`destructive` / `card`） | 4.73（`border` / `card`） |
| `cyanotype` | 4.53（`destructive` / `background`） | 3.03（`ring` / `background`） | 4.52（`destructive` / `card`） | 4.56（`border` / `card`） |
| `cobalt` | 4.51（`muted-foreground` / `muted`） | 3.29（`ely-signal` / `ely-inverse`） | 4.50（`destructive` / `card`） | 3.01（`ring` / `card`） |
| `ultraviolet` | 4.52（`destructive` / `background`） | 3.34（`ely-signal` / `ely-inverse`） | 4.50（`destructive` / `card`） | 3.00（`ring` / `card`） |
| `magenta` | 4.51（`destructive` / `background`） | 3.01（`ring` / `background`） | 4.51（`destructive` / `card`） | 4.39（`ring` / `card`） |
| `carmine` | 4.51（`muted-foreground` / `muted`） | 3.13（`ring` / `background`） | 4.51（`destructive` / `card`） | 3.65（`ring` / `card`） |

## Omarchy 映射摘要（第 11 号主题 `omarchy`）

代码：`crates/ely-base/src/omarchy.rs`（解析、映射、对比度修正）、`crates/ely-base/src/follow.rs`（Linux 监听与回退）。细节与依据见 `docs/omarchy.md`。

- 读取：`~/.local/state/omarchy/current/theme/colors.toml`，键名与缺省链按本机 `omarchy-theme-color` 源码（旧短名、ANSI 名、`dark_background`/`darker_background` 由 `background` 混黑 25%/50%）。明暗：`mode` → `theme_type` → `light.mode` → 背景三通道和 > 382 为浅色。
- 角色取色（Omarchy 键名）：

| 角色 | 浅色主题 | 深色主题 |
|---|---|---|
| `background` | background | background |
| `foreground`、`card-foreground`、`popover-foreground`、`secondary-foreground`、`primary`、`chart-2` | foreground | foreground |
| `card`、`popover`、`secondary`、`ely-led-off` | dark_background | lighter_background |
| `primary-foreground`、`accent-foreground` | background | background |
| `muted` | selection | selection |
| `muted-foreground`、`chart-3` | dark_foreground | dark_foreground |
| `accent`、`ring`、`chart-1`、`ely-inverse-accent` | accent | accent |
| `destructive` | red | red |
| `border`、`input` | foreground | muted |
| `chart-4`、`ely-disabled`、`ely-hatch` | muted | muted |
| `chart-5`、`ely-signal` | green | green |
| `ely-inverse` | foreground | darker_background |
| `ely-inverse-foreground` | background | foreground |
| `ely-inverse-line` | muted | lighter_background |

- `theme` 组（圆角、字体）沿用 `orthographic`。
- 对比度修正：对比度对与阈值同内置主题（`style/tokens.json`，正文 4.5、图形 3）。不达标时保持色相与饱和度、只调 HSL 明度：先把前景背离背景；若这样会破坏前景已满足的另一对、且背景不是表面色（background、card、popover、secondary、muted），改为加深或提亮背景。64 步内仍不达标即视为映射失败。本机 23 套有配色的官方主题全部映射通过（`cargo test -p ely-base --test omarchy`）。
- 回退：读取或映射失败时记 `ely::theme` error 日志，应用色相最接近 Omarchy `accent` 的内置主题（按 `themes/index.json` 的 `hue`）；缺其他必需色时也按 `accent` 取色相（`omarchy::accent`）。无 `colors.toml`、无 `accent` 或其值不是 #rrggbb 时用 `orthographic`。osaka-jade 无配色，走此路径。
- 实时更新：inotify 监听 `current/` 的 `theme.name`，重读后 `set_tokens`，不重建组件树；hook 仅在用户开启后以 `theme-set.d/90-ely-nsh-ui` 追加接入。关闭跟随：主题栏选任一内置主题（A24）。
- 实机：T65 七次交替切换 21–53 ms、明暗一致、对比度 6.66–18.62、状态保持；帧耗时未通过（L6、L23、L24），见 `docs/omarchy.md` 与 `docs/perf-report.md`。
