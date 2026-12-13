# Omarchy 主题：路径与配色格式

来源：Omarchy 机 `/usr/share/omarchy/bin/` 下的 `omarchy-theme-set`、`omarchy-theme-current`、`omarchy-theme-color`、`omarchy-theme-list`、`omarchy-hook`。版本：omarchy 4.5.0-3（`pacman -Qi omarchy`），MIT 许可。读取日期 2026-12-09。

## 识别

- `omarchy` 命令在 `/usr/share/omarchy/bin/omarchy`；`OMARCHY_PATH=/usr/share/omarchy`。
- 当前主题状态目录 `~/.local/state/omarchy/current/` 存在即视为 Omarchy。

## 路径

| 路径 | 内容 | 来源 |
|---|---|---|
| `~/.local/state/omarchy/current/theme/` | 当前主题目录（整目录替换） | `omarchy-theme-set` `CURRENT_THEME_PATH` |
| `~/.local/state/omarchy/current/theme/colors.toml` | 当前配色 | `omarchy-theme-color` `COLORS_FILE` |
| `~/.local/state/omarchy/current/theme/light.mode` | 旧式浅色标记文件 | `omarchy-theme-color` `resolve_theme_mode` |
| `~/.local/state/omarchy/current/theme.name` | 主题 slug，如 `tokyo-night` | `omarchy-theme-set` `CURRENT_THEME_NAME_PATH` |
| `~/.local/state/omarchy/current/theme.generation` | 每次切换的序号 `$$-<时间>` | `omarchy-theme-set` `THEME_GENERATION_PATH` |
| `~/.local/state/omarchy/current/next-theme/` | 切换中的暂存目录 | `omarchy-theme-set` `NEXT_THEME_PATH` |
| `$OMARCHY_PATH/themes/<slug>/` | 官方主题 | `omarchy-theme-list` |
| `~/.config/omarchy/themes/<slug>/` | 用户主题（目录或链接） | `omarchy-theme-list` |
| `~/.config/omarchy/hooks/theme-set` 与 `theme-set.d/*` | 切换后的 hook，参数 `$1` 为 slug；`*.sample` 不执行 | `omarchy-hook` |

## 切换顺序（`omarchy-theme-set`）

1. 在 `next-theme/` 组装新主题；缺 `colors.toml` 时由 `alacritty.toml` 生成。
2. `rm -rf current/theme`，再 `mv next-theme current/theme`。新目录换了 inode，监听须挂在父目录 `current/` 上。
3. 写 `theme.generation`，再写 `theme.name`。
4. 通知桌面 shell，执行各应用重着色。
5. 释放锁后执行 `omarchy-hook theme-set <slug>`。

`theme.name` 写入发生在 `colors.toml` 就位之后，监听 `current/` 下 `theme.name` 的 close-write 即可读到完整的新配色。

## `omarchy theme current`

读 `theme.name`，把 slug 转为标题式：`tokyo-night` → `Tokyo Night`。文件缺失输出 `Unknown`。

## `colors.toml` 格式

每行 `key = "value"`，无表头；`#` 起头为注释。值为 `#rrggbb`。`mode` 为 `"dark"` 或 `"light"`。

本机 23 套官方主题的键（出现次数）：`mode accent selection muted background dark_background darker_background lighter_background foreground dark_foreground light_foreground bright_foreground red yellow green cyan blue magenta bright_red bright_yellow bright_green bright_cyan bright_blue bright_magenta` 各 23；`orange brown` 20；`active_border_color active_tab_background hyprland_active_border` 3；`hyprland_inactive_border` 2。

### 解析与回退（`omarchy-theme-color` `resolve_theme_colors`）

- 旧短名：`bg dark_bg darker_bg lighter_bg fg dark_fg light_fg bright_fg` 补对应全名。
- 只有 ANSI 名的旧主题：`background ← color0`，`foreground ← color7`，`red..cyan ← color1..6`，`bright_* ← color9..14`；`magenta ← purple`。
- `light_foreground ← color7 | foreground`；`bright_foreground ← color15 | foreground`；`lighter_background ← color0 | background`；`dark_foreground ← color8 | foreground`；`muted ← color8 | dark_foreground`；`selection ← selection_background | color8 | color0 | background`；`orange ← yellow`；`brown = mix(orange, #000, 50%)`。
- `dark_background = mix(background, #000, 25%)`，`darker_background = mix(background, #000, 50%)`；`bright_<色> = mix(<色>, #fff, 20%)`。
- `mix` 为逐通道线性插值后四舍五入。
- 明暗：`mode` 键 → `theme_type` 键 → 同目录 `light.mode` → `background` 三通道和 > 382 为 light → dark。

## 官方主题（`/usr/share/omarchy/themes`，24 个目录）

dark（18）：catppuccin、ethereal、everforest、gruvbox、hackerman、jade-horse、kanagawa、last-horizon、lumon、matte-black、miasma、nord、retro-82、ristretto、solitude、starship、tokyo-night、vantablack。

light（5）：catppuccin-latte、flexoki-light、lupine、rose-pine、white。

无配色：osaka-jade 目录只有 `backgrounds/`，无 `colors.toml` 与 `alacritty.toml`。本项目把它作为读取失败、回退内置主题的实例。

## 第 11 号主题 `omarchy` 的实现（T14）

- 代码：`crates/ely-base/src/omarchy.rs`（解析、回退、映射、对比度修正，全平台）；`crates/ely-base/src/follow.rs`（Linux：inotify 与 hook）。
- 识别：`$HOME/.local/state/omarchy/current` 是目录即为 Omarchy。`Themes.follow(on)` 在非 Omarchy 返回 false。
- 解析：按 `omarchy-theme-color` 的行格式与回退链取 `background foreground accent red green lighter_background dark_foreground muted selection dark_background darker_background`；缺 `accent` 等必需色报错。
- 明暗：`mode` → `theme_type` → `light.mode` → 背景三通道和 > 382 为 light。用 `set_color_scheme` 设为该明暗；切回内置主题时恢复跟随系统。

### 角色映射

| 角色 | light 主题取 | dark 主题取 |
|---|---|---|
| background | background | background |
| foreground、card-foreground、popover-foreground、secondary-foreground、primary、chart-2 | foreground | foreground |
| card、popover、secondary、ely-led-off | dark_background | lighter_background |
| primary-foreground、accent-foreground | background | background |
| muted | selection | selection |
| muted-foreground、chart-3 | dark_foreground | dark_foreground |
| accent、ring、chart-1、ely-inverse-accent | accent | accent |
| destructive | red | red |
| border、input | foreground | muted |
| chart-4、ely-disabled、ely-hatch | muted | muted |
| chart-5、ely-signal | green | green |
| ely-inverse | foreground | darker_background |
| ely-inverse-foreground | background | foreground |
| ely-inverse-line | muted | lighter_background |

字体与圆角沿用第 1 号主题 orthographic。

### 对比度修正

对比度对与阈值取自 `style/tokens.json`（由 `tools/tokens.py` 生成到 `themes.rs`）：正文 4.5、图形 3。逐对检查，不达标时保持色相与饱和度，只调 HSL 明度：

1. 默认移动前景色，背离背景（与 `tools/contrast.py` `adjust` 同算法）。
2. 若移动前景会破坏它已满足的另一对，且背景不是表面色（background、card、popover、secondary、muted），改为把背景向自身一侧加深或提亮（如浅色主题里的 ely-inverse 面板变得更暗）。
3. 64 步内仍有不达标对即报错，回退到内置主题。

23 套有配色的官方主题全部映射通过（`cargo test -p ely-base --test omarchy`）。

### 回退

读取或映射失败时记 `ely::theme` error 日志，应用色相最接近 `accent` 的内置主题；缺其他必需色时也按 `accent` 取色相。无 `colors.toml`、无 `accent` 或其值不是 #rrggbb 时用 orthographic。osaka-jade 无配色，走此路径。

### 实时更新

- inotify 监听 `current/` 目录的 CLOSE_WRITE 与 MOVED_TO，事件名为 `theme.name` 时重新读取并 `set_tokens`，不重建组件树。
- hook（用户开启）：在 `~/.config/omarchy/hooks/theme-set.d/` 新增 `90-ely-nsh-ui`，不改用户已有 hook；它把 slug 写到 `$XDG_RUNTIME_DIR/ely-nsh-ui/theme-set`，同一监听收到后重新应用。关闭时只删除该文件。
- gallery：主题栏在 Omarchy 上多出 OMARCHY（第 11 号，中文名「Omarchy 跟随」），选它即跟随，选其他主题即关闭跟随；下方 THEME HOOK 开关。两项存入 Storage。

### 实机结果（2026-12-09，Omarchy 4.5.0-3，T14 的切换脚本；T65 起由 `tools/omarchy.py` 切换与记录）

| 切换 | 明暗 | theme.name 写入 → 测试读到新颜色 |
|---|---|---|
| catppuccin | dark | 40 ms |
| catppuccin-latte | light | 63 ms |
| gruvbox | dark | 96 ms |
| flexoki-light | light | 124 ms |
| nord | dark | 90 ms |
| rose-pine | light | 138 ms |
| tokyo-night | dark | 94 ms |

7 次全部 ≤ 500 ms；切换前按下的 `PRESSED: 1` 每次仍在；hook 文件开启后存在、关闭后删除。测量含测试轮询间隔，是上界。帧耗时随 T64/T65。

### T65 验收（2026-12-11，`tools/omarchy.py`，默认 `omarchy-theme-set`，hook 关闭，inotify 跟随）

| 切换 | 切换前 → Omarchy 明暗 | 应用 `colorScheme()` | 写入 → 新标题颜色 | 写入 → `colorScheme()` 变化 | 标题/页面对比度 | 切换区间帧最大（上界） |
|---|---|---|---|---|---|---|
| catppuccin | dark → dark | dark | 21 ms | 不变 | 11.34 | ≤ 9.80 ms |
| catppuccin-latte | dark → light | light | 40 ms | 2 ms | 7.06 | ≤ 28.95 ms |
| gruvbox | light → dark | dark | 38 ms | 2 ms | 8.16 | ≤ 43.70 ms |
| flexoki-light | dark → light | light | 53 ms | 2 ms | 18.62 | ≤ 43.70 ms |
| nord | light → dark | dark | 49 ms | 2 ms | 9.25 | ≤ 43.70 ms |
| rose-pine | dark → light | light | 47 ms | 3 ms | 6.66 | ≤ 43.70 ms |
| ortho | light → dark | dark | 31 ms | 2 ms | 14.05 | ≤ 43.70 ms |

每次切换的耗时取「新标题颜色」与「`colorScheme()` 变化」两者较晚的时刻，7 次 21–53 ms，全部 ≤ 500 ms。明暗变化的切换缺少 `appearance` 日志、或任一时刻早于写入时判失败。`appearance` 日志证明应用的明暗状态已变，不证明明暗像素已上屏；标题颜色取自应用的样式，同样不是屏幕像素。应用明暗与 `omarchy-theme-color mode` 7 次一致；标题与页面对比度 ≥ 4.5，整套映射的对比度由 T14 的静态检查覆盖（23 套全过）；状态以切换前按下的 `PRESSED: 1` 检查，每次仍在；主题错误 0；hook 文件测试前后都不存在。

帧耗时未通过。NSH 的 `--fps` 每秒一行，统计最近 120 个脏帧，窗口不清空，前一次切换的慢帧留到下一次，无法归属到单次切换。脚本只报切换区间各行窗口的上界。暗到暗切换上界 9.80 ms，仍有帧超 8.33 ms；明暗互切 drain 17–43 ms（L24，GTK 样式重算），另有 L6 软件渲染与 L23 合成器重载。测试前设 60 Hz，`hyprctl reload` 在第一次切换后把刷新率恢复为 75 Hz（L24）；判定量是帧内工作耗时，不是刷新率。
