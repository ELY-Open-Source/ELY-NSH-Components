> 流程段（执行、Worker、文案、Review、顾问、技能、交付）已由 2026-12-06 的用户指示取代，见 TASKS.md D10。需求段不变。

# PRD

基于 longbridge Native Shell（NSH）0.4.x，一次性开发一套有自己风格的全平台动态 UI 组件库。Industrial Minimalism（工业极简主义），融合了 Teenage Engineering 的工业设计语言、Swiss Style（瑞士国际主义设计）、Functional Minimalism（功能极简主义）。在Github的ELY Open Source的Org下创建ELY-NSH-Components的public仓库，README要好看，好看程度对齐我们的ELY Office。并且需要有一个基于wasm的vite+pnpm的smooth scrolling的同样风格的官网。先放在cloudflare上。已经用npx wrangler给你login好了。

前端界面设计规范：
布局与信息 1、禁止大框套小框，禁止嵌套卡片与多余分割线。 2、禁止标语、副标题、次级标签和解释性描述文字。 3、用排版对齐和间距区分内容层级，不靠文字解释界面。交互与桌面端菜单 1、按意图显示控件：平时隐藏次要操作按钮；当用户鼠标悬停、光标聚焦、滚动靠近或开始操作该区域时再显示。 2、桌面端多级菜单：同时实现开启延时、关闭延时、安全三角区。当鼠标从父菜单 A 移向子菜单 B 时，以当前鼠标坐标和子菜单 B 的上下边缘端点连成三角形区域；鼠标处于该三角形内时，保持子菜单 B 打开，暂缓切换到途经的其他菜单项。禁止渐变色、高饱和色、霓虹色和复杂阴影卡片。 4、字重与明度对比：标题加粗加深，正文变细变浅。放大留白：组件内边距与外边距设为常规页面的 1.5 倍，宁可留空也不塞满。
五、渲染验收 1、以浏览器真实视觉渲染结果为准，不以代码计算属性值为准。写完代码必须检查真实画面中的对齐、换行、留白与遮挡。你可以使用Cindy的浏览器。


组件清单以附件 ELY-NSH组件清单-2640.txt 为准，共 2640 个。这是一份封闭清单，不得增删改名，编号和名称必须与清单一一对应。

开工前通读 nsh.dev/docs，所有 API 以文档和源码为准，不得臆造。组件核心用 Rust 实现，通过 #[native_module] 注册，TSX 可以直接 import。行为、状态和无障碍放在无样式层，外观放在样式层。必须通过 ios、android、macos、windows、linux、web 六个 target。同一组件在桌面和手机上要自动适配。

正式开发前，先用 Knob、Fader、Oscilloscope、Dialog、DataTable 五个组件，在六个 target 和 Omarchy 上验证 120FPS。如果 NSH 在自绘、动画或手势上有缺口，或达不到 120FPS，立即停下报告，不得绕过。

编号 0001 到 0360 是基础组件。编号 0361 到 2640 只能用基础组件组合，不得新写底层控件。渲染代码重合超过 80% 的组件，必须合并为同一组件的不同 Variant，原名称以别名导出。

风格：4px 网格，1px 细线，大量留白，单色底加一个强调色。字体只用开源的 grotesk 和 mono。标签用全大写小字号，数值用等宽或段码显示。多用旋钮、推子、拨动开关、LED、网格打击垫等物理控件隐喻。禁止渐变、重阴影、超过 8px 的圆角和装饰插画。禁止使用 TE 的商标、产品名和专有字体，禁止复刻任何 TE 产品界面。

主题：共十套，每套有 light 和 dark 两个版本，使用 NSH cssVars 格式。正文对比度不低于 4.5:1，图形不低于 3:1。切换主题时不得重建组件树。非 Omarchy 环境下跟随系统的 light/dark 设置。

Omarchy：

在 Linux 上自动识别 Omarchy 环境。
启动时用 omarchy theme current 读取当前主题和配色，映射成动态的第十一号主题 omarchy，light/dark 跟随该主题。
用户切换 Omarchy 主题时，所有运行中的应用要在 500 毫秒内实时更新，不重启，不丢失组件状态，切换过程中不掉帧。
优先用 inotify 监听主题变化。~/.config/omarchy/hooks/theme-set 只能在用户主动开启后以追加方式接入，不得覆盖原有内容。
主题路径和配色格式以本机 omarchy-theme-set 和 omarchy-theme-color 的源码为准，不得硬编码。
映射后的颜色对比度不达标时，保持色相不变，自动调整明度。读取失败时，回退到最接近的内置主题。
提供关闭跟随 Omarchy 的设置项。

帧率：在 120Hz 及以上刷新率的设备上，所有滚动、拖拽、手势和动画都必须保持 120FPS，帧时间不超过 8.33 毫秒。在 60Hz 设备上锁定 60FPS。动画、滚动、拖拽、旋钮和推子的输入响应必须在合成层或渲染线程完成。动画期间不得触发布局重排，不得在主线程分配内存，不得同步执行 IO。DataTable、VirtualList 等长列表必须虚拟化，在十万行数据下保持 120FPS。帧调度要跟随显示器的实际刷新率，包括 ProMotion 和 Android 的可变刷新率。

动效：所有可交互组件都要有状态过渡动画，统一使用 NSH animation 原语，时长 80 到 240 毫秒。旋钮和推子带档位吸附。支持 reduce-motion。

每个组件的公开 props 不超过 8 个。外观只能由该组件自己的 Variant 枚举控制，零值为默认外观，禁止用布尔字段控制外观。尺寸最多三档：default、small、large。

交付物：

组件源码。
manifest.json，每条记录包含编号、名称、领域、依赖的基础组件、demo 路径和测试路径。
覆盖全部组件和全部主题的 gallery 应用。
主题 token 文件和 Omarchy 映射文档。
动效与性能规范。

验收由 CI 自动执行，以下十项全部通过才算完成：

manifest 条目数等于 2640，名称集合与附件清单的差集为空。
编号 0361 到 2640 的组件中，依赖非基础组件底层控件的数量为零。
结构相似度超过 80% 且未合并为 Variant 的组件对数为零。
每个组件都有 demo、单元测试，以及六个 target 上的截图快照。
每个组件在全部主题下都有快照，对比度检查失败数为零。
交互组件都有 role、label 和键盘操作，移动端触控目标不小于 44pt。
在 120Hz 设备上，对每个组件的动画、滚动和拖拽做基准测试：帧时间 p95 不超过 8.33 毫秒，p99 不超过 11 毫秒，掉帧率低于 1%。测试设备包括 iPhone ProMotion 机型、一台 120Hz 中端 Android 机、120Hz 以上显示器的 macOS 和 Windows 机器，以及运行 Omarchy 的 Linux 机器。
十万行 DataTable 和 VirtualList 在快速滚动时满足第 7 项的帧时间指标。
props 超过 8 个的组件数为零，控制外观的布尔参数数为零。
在 Omarchy 上用 omarchy theme set 切换至少五套官方主题，必须同时包含 light 和 dark。每次切换 gallery 都要在 500 毫秒内完成更新，切换期间帧时间 p95 不超过 8.33 毫秒，不重启，状态不丢失，对比度失败数为零。

规则：API、接口、业务需求先查代码和文档，不猜；能复用就不新建。查不到就说不知道，把假设写进 TASKS.md，取 recommended option 继续。全程自动执行，不向我提问，不停下等确认。只做要求的，不加抽象层，不留扩展点，这一条同样约束 advisor 和 reviewer。只在当前项目目录下工作，禁止在项目目录之外创建、修改、删除任何文件或文件夹；临时文件也放在项目内，用完即删，不进 commit；工具链自身的缓存除外。错误必须暴露：不写兜底逻辑吞错，修根因，不打补丁；定位不到就补日志，报告“信息不足”，不谎称修好；关键路径留可追溯日志。单文件不超过 1000 行，无 dead code，无 v1/v2 废弃接口，注释不超过 1 行，非必要不写。改完必测，遵循现有架构和约定。技术栈或产品方向变更时，同步更新 agents.md。回复和写作用短句，用动词和名词，少用副词，只陈述事实。

执行：开工先按 PRD 章节顺序把全部工作拆成有序清单，写入 PRD 同目录的 TASKS.md；续跑以它为准，不跳项。主 agent 从上到下逐条亲自实现，禁止 worktree、新分支。你可以最多使用6个agent同时工作。所有文案类工作不由主 agent 写，交给 writer。每条的顺序是：取文案（如有），实现，reviewer 过审，在 TASKS.md 勾选 [x]，commit 并 push。

Worker（Cindy）：无 active team 先 start_team。先 list_workers，同 label 已存在就复用，否则用 Cindy Orca 的 create_worker 各建一次，工作目录用当前项目目录，不新建 worktree：
advisor：role=advisor, label=advisor, agent=claude, model=remote-magpie/claude/claude-fable-5-2, effort=high, fast=false
reviewer：role=reviewer, label=reviewer, agent=pi, model=remote-magpie/agy-cli/gemini-4-carbon, effort=high
writer：role=writer, label=writer, agent=pi, model=remote-magpie/agy-cli/gemini-4-neon, effort=high
三者只读，不改文件，不算 subagent。线程常驻，追问沿用同一 Worker。send_to_worker 之后等自动回报，不轮询 read_worker。

文案：用户可见的界面文案、提示和报错信息、台词、营销和说明性文字，都由 writer 写。某条任务含文案时，实现前先列出本条需要的全部条目，一次发给 writer：相关 PRD 段落、每个条目的 key、出现场景、语言、字数上限。要求它只返回 key 和正文，不解释，不改文件。主 agent 把返回的正文原样写入，只做转义和变量占位，不改措辞。要改就在同一线程让 writer 重写。代码注释、日志、commit message、TASKS.md、agents.md 不算文案，由主 agent 写。

Review：每完成一条，把任务条目和本条 git diff 范围发给 reviewer。要求它读完整 diff，专找遗漏，不得以“建议增强”打回。文案只查是否符合 PRD、是否超长、变量是否齐全，不评文风。被打回就修复，同线程复审；文案问题退回 writer 重写，不由主 agent 改。每条最多3轮。第3轮仍不过，把该条标为 [!]，在条目下写明未解决问题，commit 并 push，继续下一条。

顾问：只在 4 个时刻咨询 advisor：(a) TASKS.md 拆完、动手前，审拆分和顺序；(b) 某条被 reviewer 第 2 次打回，先问根因再修；(c) systematic-debugging 两轮仍无根因；(d) 全部完成、输出验收表前，做终审。每次发送自包含：目标、相关 PRD 段落、diff 范围或报错、已排除的假设。advisor 只给判断，不写代码、不打回、不扩大范围。不采纳时在 commit message 写一句理由。

技能：拆任务前用 /hai-razor /senior-architect ；实现中用 /karpathy-guidelines /clean-code ；涉及鉴权用 /auth-implementation-patterns ；写测试用 /e2e-testing-patterns ；排错用 /systematic-debugging ；部署用 /devops-engineer 。

交付：对照项目验收文档逐条输出核对表，附 advisor 终审结论，单列所有 [!] 条目。

展示你是一个多么出色的动态/UI/UX/动画设计师，就像这是你简历的展示卷。全力以赴。震撼我——真正展示一些人们甚至没有想到原来能够做到的能力。
记住，最多可以使用6个 Agent，并且可以安装和使用任何需要的工具。
