# 网站：设计契约

落地页与 gallery 共用一个站点：`/` 是手写的落地页（HTML、CSS、原生 ES 模块，无框架），`/gallery/` 是 NSH 打包的 WASM gallery。源码在 `site/`，`python tools/website.py build` 汇总到 `.nsh/www`，`npx wrangler deploy` 发布到 Cloudflare。

## 版面

页面是一套 7 张的正投影工程图纸，滚动一屏读一张：

| 图纸 | id | 内容 |
|---|---|---|
| 01 | `top` | 翻片点阵屏：ELY NSH UI，随滚动依次翻成 2640 COMPONENTS、22 DOMAINS、6 TARGETS、10 THEMES；OPEN GALLERY |
| 02 | `projection` | 旋钮的第三角三视图（FRONT / TOP / SIDE），拖动正视图转动，俯视与侧视按投影实时联动 |
| 03 | `instruments` | 反色仪器面板：16 步音序器（KICK SNARE HAT SYNTH）、RUN/HOLD、BPM、GAIN/CUTOFF/RESO 旋钮、SINE/SQUARE/SAW、L/R 电平表、示波器，WebAudio 真出声 |
| 04 | `domains` | 2640 个组件一点一个的点阵内存图，22 个领域成带；悬停读出编号与名称，点击打开 gallery |
| 05 | `themes` | 色相拨盘，10 个档位（16° + 36°×k）；转到哪套主题整页就换成哪套，半调点阵逐级展开；LIGHT / DARK |
| 06 | `budget` | 帧预算：每个场景的最差帧耗时排序点图，8.33 MS 与 11 MS 预算线，SCENARIOS / PASS / MAX FRAME 读数，WINDOWS / MACOS / LINUX |
| 07 | `targets` | 同一个组件在 IOS ANDROID MACOS WINDOWS LINUX WEB 六个平台的真实截图，拨号滚过 0001–2640；末尾 OPEN GALLERY |

固定图框：四周不透明边带加一圈 1px 图框线，内容在框内滚动。顶带左边是品牌，右边依次是 LIGHT/DARK（次要操作，按意图出现，隐藏时不占右侧位置）、INDEX、THEMES、GALLERY；底带放 `SHEET 0n / 07` 与当前图纸名；右带是滚动标尺，标记按刻度步进。指针在框内时，上框线与左框线各有一个信号色探针随指针按 8px 步进。

INDEX 是三级菜单：领域 → 子类 → 组件，桌面端带开启延时、关闭延时与安全三角区，键盘可操作；窄屏是整屏抽屉，带 BACK / CLOSE。

## 规则

正交工业风：界面是一张精密仪器的正投影工程图。拒绝透视、拟物、渐变、投影与模糊；旋钮、推子、仪表一律画成 2D 平面矢量。秩序靠数学网格、1px 细线、刻度标尺与留白对齐。

1. 不许框中套框、嵌套卡片和多余分割线。层级靠排版对齐与间距。
2. 不许标语、副标题、次级标签和解释性文字。界面上的字只有名称、读数和操作。
3. 九成面积是黑、白、灰中性色，一成是唯一的信号色（`--accent`），只给激活态、核心读数和告警。
4. 标题加粗加深，正文变细变浅。留白按常规页面的 1.5 倍。
5. 反馈像硬件档位：区块反色、红点点亮、刻度步进。动效用离散步进、点阵刷新、卡点落位，不用软缓动和回弹。
6. 次要操作平时隐藏，指针靠近、焦点进入、滚动靠近或开始操作时才出现。
7. 验收以浏览器真实画面为准：对齐、换行、留白、遮挡都要在截图里看过。

## Token

- 颜色只用主题角色：`--background --foreground --card --muted --muted-foreground --accent --accent-foreground --destructive --border --ring --chart-1..5 --ely-led-off --ely-inverse --ely-inverse-foreground --ely-inverse-accent --ely-inverse-line --ely-signal --ely-disabled --ely-hatch`。CSS 与 JS 里不写颜色字面量。`.inverse` 图纸里这些角色已指向反色面板，模块不另写颜色。canvas 用 `role(el, "--accent")` 取色，`theme.on()` 时重绘。
- 间距 8pt：4 8 12 16 24 32 48 64 96 128 192。控件行高 32，按钮高 48。页边 `--edge`，栏距 `--gutter`，12 栏网格 `.grid`。
- 字体：`--sans` Inter 500/600/700 用于标题；`--mono` ELY Mono 400/500/700 用于读数与标签；`--dot` Doto 900 只用于数字，其中小数点取 ELY Mono（`Doto Point`，Doto 的「.」是五点菱形，读起来像「+」）。现成类：`.label .readout .numeral .dim .btn .btn.primary .lamp`。
- 线宽 1px，图标线 1.5px。圆角 0（圆点除外）。
- 时长 80 160 240 480 1200 ms（CSS `--t1..--t5`，JS `T1..T5`）。过渡用 `steps()`；跟手用线性或直接跟随；`prefers-reduced-motion` 下直接到终态。

## core.js

| 导出 | 用途 |
|---|---|
| `copy(key, vars)` | writer 文案，`{name}` 由 `vars` 填；缺 key 直接报错 |
| `data(name)` | `data/<name>.json`，只取一次 |
| `galleryUrl(n)` | `gallery/#NNNN` |
| `tick(job)` | 统一的 rAF；`job(time, dt)` 返回 false 退出 |
| `scroll` `onScroll(fn)` `track(el, fn)` `scrollTo(y 或元素)` `lockScroll(on)` | 平滑滚动；`track` 给出 `{y, height, view, sticky, through}` |
| `visible(el, enter, leave, margin, once)` | IntersectionObserver |
| `intent(el, near)` | 意图区：内部的 `[data-secondary]` 只在需要时出现 |
| `decode(el, text, steps)` `stepper(steps, ms, fn)` `reveal(root)` `quantize(p, n)` | 步进动效；`[data-reveal="wipe" / "drop" / "plot" / "decode"]` |
| `theme` `themes` `role(el, name)` | `theme.set(id, scheme)` 换主题并写入 gallery 共用的存储键；`theme.on(fn)` |
| `reduced` `fine` | 媒体查询：减少动效、精确指针 |

平滑滚动只接管精确指针的滚轮与键盘，触屏和减少动效时用原生滚动。自己会滚的区域加 `data-scroll-self`，用方向键的控件写对 role（slider、menu、listbox 等）或加 `data-keys`，滚动就不会抢键。

## 模块

- 每张图纸一个模块 `site/js/<id>.js`，导出 `mount(section)`，只往 `section.querySelector(".mount")` 里画；样式写在 `site/css/<id>.css`，选择器以 `#<id>` 开头。INDEX 菜单是 `site/js/menu.js` 的 `mount(button, panel)`，返回 `{ open(), close() }`。
- 页面加载时 `main.js` 一次挂载全部图纸（不再等滚近）：`mount` 时图纸可能还在屏外，动画、画布循环、音频和 decode 只经 `visible(...)` 启动。
- 图纸高度在 `mount` 返回时就要定型，不能等 `data(...)` 回来再长高，否则下方内容位移、`#锚点` 落错位置；真依赖数据的尺寸就让 `mount` 返回 Promise，`main.js` 等全部 Promise 后再按 `location.hash` 重新定位。验收：`node tools/site-qa/heights.mjs <url>` 150 ms 与 2500 ms 的高度一致。
- 模块画完后调用 `reveal(root)`，`data-reveal` 的入场才会生效。领域分组（`domains-data`）在构建时写进页面，`domains.js` 同步排版，名字随后从 `data/catalog.json` 补上。
- canvas 只在可见时 `tick()`，离开就停；动画帧里不读布局、不分配大对象；按 `devicePixelRatio` 画。
- 图纸带 `tabindex="-1"`：站内链接跳到图纸后焦点落在图纸上。`scrollTo(元素)` 在滚动途中页面变高时重新瞄准，停下后再核一次，保证图纸顶贴顶带。
- 04 的点距取「填满所在栏」与「读数加整张点阵在一屏内」两者较小者，上限 16；窄屏领域名排在点阵下方两栏，行高 44。
- 文案只用 `copy(key)`，新文案找 Lead 向 writer 要，不得自拟。编号、数值、组件名、主题名是数据，不算文案。
- 每个可操作控件都能用键盘操作，有正确的 role 与可读名称；焦点环用 `--ring`。

## 数据

| 文件 | 内容 |
|---|---|
| `data/catalog.json` | `{domains: [{key, first, count, groups: [[first, count], ...]}], names: [...]}`；名称下标 = 编号 − 1；领域名 `copy("domain." + key)`，子类名 `copy("group." + key + "." + n)`（n 从 1 起） |
| `data/perf.json` | `{names: [...], targets: {windows, macos, linux: {scenarios, pass, median, points: [[max ms, pass 0/1, name index], ...]}}}`，points 按 max 升序；预算线 8.33 MS（p95）与 11 MS（p99） |
| `data/snap/NN.json` | NN = (编号 − 1) // 100：`{"0001": {ios, android, macos, windows, linux, web: sha256}}`，默认主题浅色；图片地址 `/snap/<sha>.png` |
| `index.html` 内联 | `window.ELY.themes`：10 套主题的浅色与深色角色 |

## 构建与验收

```
python tools/website.py build                                  # 部署用：.nsh/www，含 gallery；ELY_SITE_ORIGIN 给出站点地址时 og:image 为绝对地址
python tools/website.py serve --port 8791 --out .nsh/www-name  # 预览：gallery 与截图直接读本地；site/ 改动后自动重建
node tools/site-qa/sheets.mjs http://localhost:8791/ .tmp/shots 1440x900 dark [--reduced] [--ids top,budget]
node tools/site-qa/heights.mjs http://localhost:8791/ 390x844   # 图纸高度在加载后是否还在变
node tools/site-qa/jump.mjs http://localhost:8791/ "#themes" 390x844
node tools/site-qa/og.mjs http://localhost:8791/ site/og.png   # 社交卡片，构建时复制到站点根
npx wrangler deploy                                         # 发布 .nsh/www 与 site/worker.js（/snap/ 读 R2）
```

`tools/site-qa/` 用本机 Chrome（Playwright 取 `PLAYWRIGHT`、本地安装或 npx 缓存）。每次改完都在 1440×900、1024×768、390×844 的浅色与深色下看截图：对齐、换行、留白、遮挡、反色区、信号色面积，并确认没有控制台错误。
