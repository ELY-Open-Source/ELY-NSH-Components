# 风格规范：Orthographic Industrial

本规范定义 Orthographic Industrial（正交工业）风格，供组件开发与设计对照使用。取值以 ReferencePic 10 张图为唯一依据，每条 token 注明来源图；未覆盖情形按 17 条外推规则推出。token 源文件为 style/tokens.json，代码与主题由它生成。

单位 pt。本文件由 `tools/tokens.py` 从 `style/tokens.json` 与 `style/spec-copy.json` 生成；改 token 只改 `style/tokens.json`。

## 颜色

色板含 5 个基色：ink #111111、concrete #EAE9E4（画布）、bone #F7F6F2（组件填充）、gray #9A9890（弱边框/禁用）、vermilion #FF4400（唯一强调色）。另有 mist、steel、graphite、signal 4 个图中实测辅助色。强调色克制使用，只标示状态与当前项。

| token | 值 | 来源 |
|---|---|---|
| `color.ink` | #111111 | 图1 SYS_INK_01 // CORE DARK；图4 深色面板实测 #141414；图7 KLINEPANEL 底 |
| `color.concrete` | #EAE9E4 | 图1 SYS_CONC_02 // BASE CANVAS，画布实测 #EAE9E4 |
| `color.bone` | #F7F6F2 | 图1 SYS_BONE_03 // COMPONENT FILL；图3 输入框填充实测 #F4F4EF |
| `color.gray` | #9A9890 | 图1 SYS_GRAY_04 // MUTED BORDER；图2 禁用文字与虚线 |
| `color.vermilion` | #FF4400 | 图1 SYS_VERM_05 // ACCENT INDICATOR，实测 #FD4403 |
| `color.mist` | #D2D1CC | 图4 PADGRID 空闲键实测 #D0D0CC，VUMETER 未亮段 #D4D1CA；图10 OEEGAUGE 轨道 #D0D0CC |
| `color.steel` | #B6B5B0 | 图7 SECTORHEATMAP FIN 格实测 #B6B5B0 |
| `color.graphite` | #2D2C2A | 图6 THINKINGINDICATOR 未亮点实测 #2D2C2A；图4 SEGMENTDISPLAY 未亮段 |
| `color.signal` | #50A86C | 图7 ORDERBOOK 中间价 ▲ +2.14% 实测 #50A86C |
| `color.vermilion-text` | #C43400 | 图1 SYS_VERM_05；图2 vermilion 文字（R14）；底色 concrete；深底（ink）上 vermilion 原色为 5.47，无需调整 |
| `color.signal-text` | #38754B | 图7 +2.14% 绿色文字（R14）；底色 concrete；深底（ink）上 signal 原色为 6.44，无需调整 |
| `color.vermilion-graphic` | #F74200 | 图1 SYS_VERM_05 // ACCENT INDICATOR，实测 #FD4403（R15）；底色 concrete；concrete 上 3.01；ink 文字其上 5.16（R16） |
| `color.vermilion-text-dark` | #FF5C20 | 图1 SYS_VERM_05 // ACCENT INDICATOR，实测 #FD4403（R14）；底色 graphite；graphite 上 4.52；vermilion 原色在 graphite 上 4.04 |
| `color.gray-text` | #5C5A54 | 图1 SYS_GRAY_04 // MUTED BORDER；图2 禁用文字与虚线（R14）；底色 mist；mist 上 4.51、concrete 上 5.67、bone 上 6.38 |
| `color.gray-graphic` | #88867D | 图1 SYS_GRAY_04 // MUTED BORDER；图2 禁用文字与虚线；图7 SECTORHEATMAP FIN 格实测 #B6B5B0（R15）；底色 concrete；concrete 上 3.00；steel 按 R15 调后同值 |
| `color.vermilion-graphic-dark` | #FF4400 | 图1 SYS_VERM_05 // ACCENT INDICATOR，实测 #FD4403（R15）；底色 graphite；graphite 上 4.04，基础主题无需调整 |

### 颜色角色

组件只按角色取色，不直接引用基色。各主题文件 themes/*.json 为角色赋值，切换主题无需修改组件代码。

| 角色 | 浅色 | 深色 | 用途 | 来源 |
|---|---|---|---|---|
| `background` | concrete | ink | 画布 | 图1 BASE CANVAS |
| `foreground` | ink | bone | 画布上的文字 | 图1 CORE DARK |
| `card` | bone | graphite | 组件填充：面板、卡片、输入框 | 图1 COMPONENT FILL；图3 输入框填充 |
| `card-foreground` | ink | bone | 组件填充上的文字 | 图3 输入文字 |
| `popover` | bone | graphite | 浮层填充 | 图3 COMMANDPALETTE 填充 |
| `popover-foreground` | ink | bone | 浮层文字 | 图3 COMMANDPALETTE 文字 |
| `primary` | ink | bone | 主操作填充 | 图2 CONFIRM ACTION |
| `primary-foreground` | bone | ink | 主操作文字 | 图2 CONFIRM ACTION 文字 |
| `secondary` | bone | graphite | 次操作填充（描边按钮） | 图2 LEARN MORE |
| `secondary-foreground` | ink | bone | 次操作文字 | 图2 LEARN MORE 文字 |
| `muted` | mist | graphite | 弱化填充：空闲键、未亮段、轨道 | 图4 PADGRID 空闲键；图10 OEE 轨道 |
| `muted-foreground` | gray-text | steel | 次要文字：提示、单位、刻度 | 图3 Password must contain… 提示（R14） |
| `accent` | vermilion-graphic | vermilion-graphic-dark | 强调填充：当前项、激活态、主创建操作 | 图2 CREATE NEW / MONTH 选中段（R15） |
| `accent-foreground` | ink | ink | 强调填充上的文字 | 图2 CREATE NEW 文字（R16） |
| `destructive` | vermilion-text | vermilion-text-dark | 删除、告警、错误 | 图2 DELETE RECORD；图3 PASSWORD [ERROR]（R14） |
| `border` | ink | gray | 面板与组件边框（2pt） | 图1 面板边框 |
| `input` | ink | gray | 输入框边框 | 图3 TEXTFIELD 边框 |
| `ring` | vermilion-graphic | vermilion-graphic-dark | 焦点边框 | 图3 [FOCUS / ACTIVE] 边框（R15） |
| `chart-1` | vermilion-graphic | vermilion-graphic-dark | 图表系列 1 | 图7 KLINE 阴线、ORDERBOOK 卖盘（R12） |
| `chart-2` | ink | bone | 图表系列 2 | 图9 FLAMEGRAPH 黑条（R12） |
| `chart-3` | gray-text | steel | 图表系列 3 | 图9 FLAMEGRAPH 灰条（R12） |
| `chart-4` | gray-graphic | gray | 图表系列 4 | 图7 ORDERBOOK 买盘灰条（R12） |
| `chart-5` | signal-text | signal | 图表系列 5 | 图7 +2.14% ▲ 绿色（R12） |
| `ely-led-off` | mist | graphite | LED/点阵未亮态 | 图4 VUMETER 未亮段 |
| `ely-inverse` | ink | ink | 反色面板底色 | 图4 XYPAD；图5 OSCILLOSCOPE；图8 SPEEDOMETER |
| `ely-inverse-foreground` | bone | bone | 反色面板文字 | 图5 OSCILLOSCOPE 读数 |
| `ely-inverse-accent` | vermilion-graphic-dark | vermilion-graphic-dark | 反色面板强调色：波形、光标、指针 | 图5 OSCILLOSCOPE 波形；图4 XYPAD 光标（R15） |
| `ely-inverse-line` | graphite | graphite | 反色面板网格线与未亮点 | 图6 THINKINGINDICATOR 未亮点 |
| `ely-signal` | signal-text | signal | 正向、买入、上涨 | 图7 +2.14% ▲（R14） |
| `ely-disabled` | gray | gray | 禁用文字与虚线 | 图2 UNAVAILABLE（R7） |
| `ely-hatch` | gray-graphic | gray | 斜线填充 | 图10 TANKLEVEL 斜线（R15） |

### 主题

组件库提供 10 套主题，各含浅色与深色，按规则 R17 从基础主题外推。强调色相按 16° + 36°×k 分布，中性色随之偏色；ink、危险色与涨跌绿保持原色相，并按对比度规则调整明度。

| id | 名称 | 中文名 | 色相 | 画布 浅/深 | 强调 浅/深 | 弱文字 浅/深 | 文件 |
|---|---|---|---|---|---|---|---|
| `orthographic` | ORTHOGRAPHIC | 正交工业 | 16° | #EAE9E4 / #111111 | #F74200 / #FF4400 | #5C5A54 / #B6B5B0 | `themes/orthographic.json` |
| `amber` | AMBER | 琥珀 | 52° | #E7EAE4 / #111111 | #9A8500 / #FFDD00 | #585B53 / #B3B6B0 | `themes/amber.json` |
| `volt` | VOLT | 伏特绿 | 88° | #E4EAE4 / #111111 | #509600 / #88FF00 | #535C53 / #B0B6B0 | `themes/volt.json` |
| `phosphor` | PHOSPHOR | 荧光绿 | 124° | #E4EAE8 / #111111 | #009B0A / #00FF11 | #535C58 / #B0B6B4 | `themes/phosphor.json` |
| `verdigris` | VERDIGRIS | 铜绿 | 160° | #E4E9EA / #111111 | #009866 / #00FFAA | #545A5C / #B0B5B6 | `themes/verdigris.json` |
| `cyanotype` | CYANOTYPE | 蓝晒 | 196° | #E4E5EA / #111111 | #008CBF / #00BBFF | #56575E / #B0B1B6 | `themes/cyanotype.json` |
| `cobalt` | COBALT | 钴蓝 | 232° | #E7E4EA / #111111 | #0022FF / #566DFF | #5A565F / #B3B0B6 | `themes/cobalt.json` |
| `ultraviolet` | ULTRAVIOLET | 紫外 | 268° | #EAE4EA / #111111 | #7700FF / #A14DFF | #5E555E / #B6B0B6 | `themes/ultraviolet.json` |
| `magenta` | MAGENTA | 品红 | 304° | #EAE4E6 / #111111 | #EB00DB / #FF00EE | #5E5559 / #B6B0B2 | `themes/magenta.json` |
| `carmine` | CARMINE | 胭脂红 | 340° | #EAE5E4 / #111111 | #FF0055 / #FF0055 | #5D5755 / #B6B1B0 | `themes/carmine.json` |

## 字体与排版

字体分三种：点阵 Doto 用于大标题与数码显示；无衬线 Inter 用于 H1/H2 与大数值；等宽 ELY Mono 基于 JetBrains Mono，斜线 0，用于正文、标签与面板标题。正文 12/16，标签与面板标题全大写。

| token | 值 | 来源 |
|---|---|---|
| `font.dot` | family Doto，axes {"ROND": 100, "wght": 900}，license OFL-1.1，file Doto[ROND,wght].ttf | 图1 DISPLAY 64px DOT-MATRIX；标题圆点；图4 SEGMENTDISPLAY/LEDRING |
| `font.grotesk` | family Inter，weights [500, 600, 700]，axes {"opsz": 32}，license OFL-1.1，file Inter[opsz,wght].ttf | 图1 H1 SWISS GROTESQUE / H2 INDUSTRIAL MEDIUM |
| `font.mono` | family ELY Mono，base JetBrains Mono，weights [400, 500, 700]，zero slashed（cmap 0 → zero.zero），license OFL-1.1，file JetBrainsMono[wght].ttf | 图1 BODY MONOSPACE；面板标题 0039 的斜线 0；图3 OTP 与数值输入 |
| `font.cjk` | family PingFang SC, Microsoft YaHei, Noto Sans CJK SC, sans-serif，shipped False | 图1 参考图无中文；按 grotesk 的无衬线规则用系统字体回退（R13） |

| token | 值 | 来源 |
|---|---|---|
| `type.display` | font dot，size 64，lineHeight 80，tracking 0.02，case upper | 图1 DISPLAY · 64px · DOT-MATRIX · TRACKING +0.02；标题字高实测 45.6 |
| `type.readout-xl` | font grotesk，weight 700，size 40，lineHeight 52 | 图8 CLIMATECONTROL 21.5° 字高实测 30.2 |
| `type.h1` | font grotesk，weight 700，size 32，lineHeight 40 | 图1 H1 · SWISS GROTESQUE · 32px · BOLD |
| `type.readout` | font mono，weight 500，size 28，lineHeight 36 | 图3 SCRUBBABLENUMBER 142.8 kHz 字高实测 20.1；图4 KNOB +6dB 字高实测 19.5 |
| `type.h2` | font grotesk，weight 600，size 20，lineHeight 28 | 图1 H2 · INDUSTRIAL MEDIUM · 20px · SEMIBOLD |
| `type.lead` | font mono，weight 500，size 20，lineHeight 28，case upper | 图1 副标题 2640 COMPONENTS 字高实测 15.4 |
| `type.title` | font mono，weight 500，size 18，lineHeight 24，case upper | 图1 面板标题 0039 COLOR TOKENS 字高实测 13.4；图2 面板标题；图9 面板标题 |
| `type.input` | font mono，weight 400，size 14，lineHeight 20 | 图3 TEXTFIELD 输入文字字高实测 10.7 |
| `type.body` | font mono，weight 400，size 12，lineHeight 16 | 图1 BODY · MONOSPACE · 12px / 16px · REGULAR |
| `type.label` | font mono，weight 500，size 12，lineHeight 16，case upper | 图3 FREQUENCY BAND / EMAIL ADDRESS 字段标签 |
| `type.micro` | font dot，size 8，lineHeight 12 | 图1 CAPTION · 8px · DOT-MATRIX（R9） |

## 间距与尺寸

间距采用 8pt 基础网格、24pt 模块，次级取 4 的倍数。间距最小 4pt，小于 4 的值（1、1.5、2）只用于描边与键帽圆角。

| token | 值 | 来源 |
|---|---|---|
| `space.0` | 0 | 图1 GRID 8px |
| `space.1` | 4 | 图1 4px MICRO（R1） |
| `space.2` | 8 | 图1 GRID: 8px |
| `space.3` | 12 | 图1 R=12 STANDARD（R1） |
| `space.4` | 16 | 图1 BODY 行高 16（R1） |
| `space.5` | 24 | 图1 24px MODULES；面板内边距实测 22、面板间距实测 26 |
| `space.6` | 32 | 图2 KEYCAP 32px（R1） |
| `space.7` | 40 | 图1 面板标题栏高实测 37（R1） |
| `space.8` | 48 | 图1 24px MODULES × 2（R1） |
| `space.9` | 64 | 图1 DISPLAY 64px（R1） |

| token | 值 | 来源 |
|---|---|---|
| `size.control-small` | 24 | 图1 24px MODULES（R1） |
| `size.control` | 32 | 图3 TEXTFIELD 高实测 32；图2 KEYCAP W/H 32px |
| `size.control-large` | 40 | 图2 BUTTON 高实测 38 |
| `size.icon-small` | 16 | 图1 24×24 GRID（R1） |
| `size.icon` | 24 | 图1 BESPOKE ICONOGRAPHY (24X24 GRID) |
| `size.panel-header` | 40 | 图1 面板标题栏高实测 37（R1） |
| `size.touch-min` | 44 | 图2 KEYCAP 32px（R10） |

## 圆角与描边

圆角取 0、2、4、12pt 与全圆；描边分 1pt 细线与 2pt 边框。界面扁平，无阴影、无渐变，层级由描边与反色深色面板建立。

| token | 值 | 来源 |
|---|---|---|
| `radius.none` | 0 | 图1 R=0 0px (SHARP)；图2 0px SHARP CORNERS 复选框 |
| `radius.key` | 2 | 图2 KEYCAP R=2px |
| `radius.micro` | 4 | 图1 R=4 4px (MICRO) |
| `radius.standard` | 12 | 图1 R=12 12px (STANDARD)；面板圆角 |
| `radius.pill` | 9999 | 图1 R=PILL (FULL)；STATUS PILLS；图2 PILL TOGGLE SWITCHES |

| token | 值 | 来源 |
|---|---|---|
| `stroke.hairline` | 1 | 图2 1px HAIRLINE；1px STROKE 复选框；图2 HAIRLINE DIVIDERS: 1px |
| `stroke.border` | 2 | 图1 面板边框与标题分隔线实测 2.0 |
| `stroke.focus` | 2 | 图3 PHONE NUMBER [FOCUS / ACTIVE] vermilion 边框 |
| `stroke.icon` | 1.5 | 图1 图标描边实测 4.4px，放大约 3.1 倍 |

## 图标、点阵与斜线

图标基于 24×24 网格绘制，1.5pt 描边，圆端点；右下角可带 4pt vermilion 指示点。

| token | 值 | 来源 |
|---|---|---|
| `icon.grid` | 24 | 图1 24X24 GRID |
| `icon.live` | 20 | 图1 图标外留 2px 网格边（R1） |
| `icon.cap` | round | 图1 01 SYNTH / 11 PULSE 端点 |
| `icon.indicator` | size 4，color vermilion，position bottom-right | 图1 每个图标右下角 vermilion 点 |

| token | 值 | 来源 |
|---|---|---|
| `dot.pitch` | 8 | 图1 右上角 vermilion 点阵间距实测 8.4 |
| `dot.diameter` | 4 | 图1 标题点阵点径/间距实测 6/12.7（R1） |
| `dot.on` | vermilion | 图4 LEDRING / VUMETER 亮段 |
| `dot.off-light` | mist | 图4 VUMETER 未亮段 |
| `dot.off-dark` | graphite | 图6 THINKINGINDICATOR 未亮点 |

| token | 值 | 来源 |
|---|---|---|
| `hatch.angle` | 45 | 图10 TANKLEVEL 斜线填充；图9 db.query 斜线 |
| `hatch.pitch` | 8 | 图10 TANKLEVEL 斜线水平间距实测 7.4（R1） |
| `hatch.stroke` | 1 | 图10 TANKLEVEL 斜线；图2 1px HAIRLINE |

| token | 值 | 来源 |
|---|---|---|
| `dial.sweep` | 270 | 图4 0301 KNOB ANGLE: 270°；图4 0303 STEPPEDKNOB ANGLE: 270° |
| `dial.tick` | 10 | 图4 0301 KNOB 01 / GAIN 刻度环间距实测约 10°，长短刻度相间 |
| `dial.travel` | 192 | 图4 GRID: 8px / 24px MODULES（R1） |

| token | 值 | 来源 |
|---|---|---|
| `scope.columns` | 10 | 图5 0344 OSCILLOSCOPE 格线 10 列，中轴每格 5 个小刻度 |
| `scope.rows` | 8 | 图5 0344 OSCILLOSCOPE 格线 8 行 |

## 动效

拖动、旋钮与推子等跟手交互采用线性、同帧跟随；分段指示采用阶跃。状态切换时长为 80、160、240、480ms，均为 80ms 的整数倍，长按 1200ms 为其 15 倍。系统开启减少动态效果时，只保留必要的进度反馈。

| token | 值 | 来源 |
|---|---|---|
| `motion.duration.instant` | 0 | 图3 SCRUB 跟手；图4 推子跟手（R4） |
| `motion.duration.fast` | 80 | 图2 HOLD TIMEOUT 1200ms（R3） |
| `motion.duration.base` | 160 | 图2 HOLD TIMEOUT 1200ms（R3） |
| `motion.duration.slow` | 240 | 图2 HOLD TIMEOUT 1200ms（R3） |
| `motion.duration.emphasis` | 480 | 图2 HOLD TIMEOUT 1200ms（R3） |
| `motion.duration.hold` | 1200 | 图2 HOLD TIMEOUT: 1200ms |
| `motion.duration.pulse` | 1200 | 图6 CODER_AGENT 同心脉冲、VOICEMODEORB；图2 HOLD TIMEOUT 1200ms（R3） |
| `motion.duration.tick` | 1000 | 图7 0369 KLINEPANEL 十字线时间 14:32:00，时:分:秒，秒为最小刻度 |

| token | 值 | 来源 |
|---|---|---|
| `motion.easing.linear` | linear | 图4 CROSSFADER CURVE: LINEAR |
| `motion.easing.steps` | steps | 图2 HOLDBUTTON PROGRESSIVE SEGMENTS；图6 CONTEXTWINDOWMETER 分段 |
| `motion.easing.out` | cubic-bezier(0.2, 0, 0, 1) | 图2 离散状态切换（R4） |
| `motion.easing.in` | cubic-bezier(0.4, 0, 1, 1) | 图2 离散状态切换（R4） |

## 外推规则

参考图未画出的情形（悬停、深色主题、多套主题、中文、对比度不足）按规则 R1–R17 推出。每条规则注明来源图。

| 规则 | 内容 | 来源 |
|---|---|---|
| R1 | 布局间距与尺寸取 8 的倍数，次级取 4 的倍数（4、12、20、行高）；小于 4 的只用于描边 1、1.5、2 与键帽圆角 2，不用于间距。 | 图1 GRID: 8px / 24px MODULES；图2 同上；图10 同上 |
| R2 | 行高 = ceil(字号 × 1.25 / 4) × 4。 | 图1 BODY 12px / 16px |
| R3 | 动效时长取 80ms 的整数倍：80（×1）、160（×2）、240（×3）、480（×6）；长按 1200 = 80 × 15。 | 图2 HOLD TIMEOUT: 1200ms |
| R4 | 跟手的数值（拖动、滚动、旋钮、推子）用线性，与指针同帧；分段指示用 steps；离散状态切换用 out 曲线进入、in 曲线退出。 | 图4 CROSSFADER CURVE: LINEAR；图2 PROGRESSIVE SEGMENTS；图3 BIDIRECTIONAL SCRUB NUMBERS // CLICK + DRAG |
| R5 | 无阴影、无渐变、无模糊；层级靠 2px 描边与反色面板（ink 底）区分。 | 图1 STRICTLY FLAT 2D VECTOR；图4 深色 XYPAD / SEGMENTDISPLAY；图7 深色 KLINEPANEL |
| R6 | 未出现的悬停态：填充由 bone 变 mist；按下态：填充 ink、文字 bone；本身为 ink 填充者按下改为 accent 填充、accent-foreground 文字。 | 图4 PADGRID 空闲键 mist 填充；图2 CONFIRM ACTION ink 填充 |
| R7 | 禁用态不降透明度：文字 gray，1px 虚线边框。 | 图2 UNAVAILABLE / OPTION D (DISABLED) / DISABLED 开关 |
| R8 | 状态前缀用方括号字形：[•] 运行、[!] 告警、[✓] 完成、[ ] 空闲。 | 图1 [•] ACTIVE / [!] ALERT；图6 [•] RUNNING / [✓] COMPLETE / [ ] IDLE；图9 [✓] BUILD / [!] CANARY |
| R9 | micro（8px 点阵）只用于装饰性编号与刻度，正文与可读标签最小 12px。 | 图1 CAPTION · 8px · DOT-MATRIX // MICRO_SPEC |
| R10 | 触控目标最小 44pt：视觉尺寸不足时扩大命中区，不改视觉尺寸。 | 图2 KEYCAP W: 32px / H: 32px |
| R11 | 深色主题：背景 ink，组件填充 graphite，文字 bone，强调仍为 vermilion；即参考图深色面板的配色。graphite 只作填充与装饰网格线；组件边框取 gray（graphite 对 ink 1.35，不足 R15 的 3）。 | 图4 XYPAD / SEGMENTDISPLAY；图5 OSCILLOSCOPE；图8 SPEEDOMETER；图9 TERMINALVIEW |
| R12 | 图表系列色顺序：vermilion、ink、gray 深级、gray 浅级、signal；steel、gray、mist 按 R15 调到 ≥ 3 后明度重合，合并为 gray 深浅两级。正负涨跌用 vermilion（负/卖）与 signal（正/买）。 | 图7 KLINEPANEL 红空心/实心 K 线、ORDERBOOK 红卖灰买、+2.14% 绿；图9 FLAMEGRAPH 红/黑/灰 |
| R13 | 参考图无中文：中文用系统无衬线字体回退，不随包分发。 | 图1 TYPE: GROTESQUE + DOT-MATRIX |
| R14 | 彩色用作正文且与底色对比度 < 4.5 时，保色相，向远离底色亮度的方向调 HSL 明度（浅底降、深底升）到 ≥ 4.5，得到 *-text 色。 | 图2 DELETE RECORD / OPTION A (ACTIVE) vermilion 文字；图7 +2.14% 绿色文字 |
| R15 | 彩色用作图形（指示点、填充条、描边）且与所在底色对比度 < 3 时，按 R14 的方向调 HSL 明度到 ≥ 3。参考图 vermilion 在 concrete 上为 2.84，各主题由 tools/contrast.py 计算。 | 图1 ACCENT INDICATOR 点；图4 VUMETER/PADGRID vermilion 填充 |
| R16 | 彩色填充上的文字取 ink 与 bone 中对比度 ≥ 4.5 的一个；都不满足时按 R14 调填充明度。参考图 bone 字在 vermilion 上为 3.19，默认主题改用 ink 字或调暗填充。 | 图2 CREATE NEW / RUN NOW vermilion 按钮；图1 ACTIVE / ALERT 状态胶囊 |
| R17 | 主题外推：强调色相 = 16° + 36°×k（k = 0…9）；vermilion 与中性色（concrete、bone、gray、mist、steel、graphite）的 HSL 色相同转 36°×k，饱和度、明度不变；ink、signal 与危险色（vermilion-text、vermilion-text-dark）保持原色相；派生色按 R14/R15 对主题内底色重算明度。 | 图1 SYS_VERM_05 色相 16°；中性色板；图2 DELETE RECORD 危险色；图7 +2.14% 涨跌绿 |

## 字体授权与打包

三种字体采用 SIL OFL 1.1 协议，无保留字体名，可随应用分发。ELY Mono 派生自 JetBrains Mono，修改默认 0 字形。中文字体不打包，回退至系统字体。

| 字体 | 来源文件 | 授权 | 处理 |
|---|---|---|---|
| Doto | google/fonts `ofl/doto/Doto[ROND,wght].ttf` | OFL-1.1 | 实例化 ROND 100、wght 900，子集化，转 woff2 |
| Inter | google/fonts `ofl/inter/Inter[opsz,wght].ttf` | OFL-1.1 | 实例化 opsz 32、wght 500/600/700，子集化，各转 woff2 |
| ELY Mono | google/fonts `ofl/jetbrainsmono/JetBrainsMono[wght].ttf` | OFL-1.1 | 实例化 wght 400/500/700；cmap `0` 指向 `zero.zero`；改名 ELY Mono；子集化，各转 woff2 |

来源固定在 google/fonts 提交 `1179807583d55291a13604e30b6affd988d08bb4`，下载后校验 sha256。产物放 `crates/ely-base/assets/fonts/`，`#[native_module]` 中 `registry.assets(assets!())` 随包分发，六个 target 同一方式（NSH `website/docs/fonts.md` "Shipping a font"，woff2 各平台可读）。同族多字重各一个文件，按字重选面。OFL 全文随字体分发。
