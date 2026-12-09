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
