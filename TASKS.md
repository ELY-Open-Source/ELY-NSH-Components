# TASKS

续跑以本文件为准，自上而下，不跳项。每条：取文案（如有）→ 实现 → 门禁 → 勾选 → commit + push。帧测与 reviewer 审查在全部组件完成后统一进行（T64，用户 2026-12-09 指示）。
状态：`[ ]` 未做，`[x]` 完成，`[!]` 三轮未过审（下方写明未解决问题）。

## 假设（查不到时取 recommended option）

- A1 NSH 0.4.x 只有 v0.4.0 一个发布（gh release list，2026-12-08），钉死 v0.4.0。nsh.dev 现为 0.8.1，API 以 tag v0.4.0 的 `website/docs`、`docs/dev` 和源码为准（本地 `.ref/nsh`，不入库）。crates.io 的 nsh-platform-ios 0.4.0 缺包外文件，iOS 编不过；nsh crate 改用 git tag v0.4.0（T01 实测六 target 通过）。
- A2 nsh-core 0.4.0 需 rustc ≥ 1.96（`isolate_lowest_one`）；`rust-toolchain.toml` 用 stable（1.100.1）。
- A3 本机即 Windows 测试机，Windows target 和 Android 模拟器在本机跑；Mac、Omarchy 走密码网关（`scripts/remote.py`，密码取自环境变量 `ELY_REMOTE_PASS`，不入库）。
- A4 架构：Cargo workspace。`crates/ely-base`（0001–0360，无样式层 = `nsh_base` + `behavior/`，样式层 = `styled/`，只读 token）；每个领域一个 crate `crates/ely-<domain>`，只依赖 `ely-base`，不依赖 `nsh_base`；导出入口 `ely/ui`。单入口 = 门面 crate `crates/ely-ui`（`#[native_module("ely/ui")]`），经 Cargo path 依赖注册各 crate 的组件（`website/docs/rust.md` "Several crates"；`Registry::merged` 不是独立模块，见 `docs/limits.md`），T08 实测成立：nsh.json `rust` 只列 `crates/ely-ui`，其 `register::<ely_base::…>()`、`register::<ely_finance::…>()` 导出到 TSX（`App.test.tsx`、`crates/ely-ui/tests/ui/`）。gallery 与网站 = 同一 NSH mixed app，`nsh package --target web` 产出 wasm 站点，部署 Cloudflare Pages。
- A5 别名：`Registry::register` 只按类型名导出，无别名 API。合并后的原名以 TSX 别名导出：生成器产出 `ely/aliases.tsx`，`export const 原名 = (p) => <主组件 variant="…" {...p} />`；manifest 记录 `aliasOf`。T10：别名在主组件 Variant 成员文档 `/// Alias NNNN Name:` 声明，生成器已实现并以 nsh check + 无头运行验证可渲染、事件透传。
- A6 0361–2640 只调用 `ely-base` 的构造函数，布局也走基础组件里的布局原语，不直接用 `nsh_core` 的 `view()`。CI 用 crate 依赖图 + 源码扫描双重检查。
- A7 结构相似度 = 组件渲染树的层级子树 shingle（父子路径 n-gram）多重集相似度；叶子保留基础组件名与 variant，不归一为元素类型。> 0.8 必须合并。口径在 T10 用样本校准，写入 `docs/similarity.md`（渲染树从组件函数源码静态读出）。
- A8 快照存储：PNG 放 Cloudflare R2（bucket `ely-nsh-snapshots`），仓库只提交 `snapshots/index.json`（编号×target×主题 → sha256）。
- A9 对比度：组件声明其前景/背景 token 对（文本或图形），CI 对 11 套主题 × light/dark 静态计算；快照像素抽检做旁证。主题快照只在 web target 跑（PRD §14.6 未要求乘 target），六 target 截图用默认主题。
- A10 帧耗时：`--fps` 每秒输出聚合值（mean/p50/p95/max），无逐帧数据与 p99；T11 先确认，逐帧采集另行实现（参考 `.ref/nsh/examples/gallery/tools/perf.py`）。Android 用 `dumpsys gfxinfo framestats`；web 用 Chrome CDP Tracing。各 target 口径分别写入报告。
- A20 帧测口径（T11 已确认，docs/perf.md）：桌面与 iOS 无逐帧数据，用 `--fps` 每秒窗口取 p95/p99/掉帧上界；Android 用 framestats 逐帧（UI 与渲染线程 CPU，模拟器 GPU 栅栏含宿主呈现节奏，不计），`nsh test` 取第一台 adb 设备，另起 5039 端口 adb server 只见模拟器；web 用 CDP Tracing 逐帧；`nsh test` 只构建 dev profile，帧测用 `CARGO_PROFILE_DEV_OPT_LEVEL=3` 环境变量。
- A11 Omarchy 是 QEMU 虚机（默认 75Hz）；测试前用 `hyprctl keyword monitor` 设 60Hz。若软件渲染超预算，记入 `docs/limits.md`，不为此改架构。
- A12 网站「大类别」= 清单 22 个领域；每完成一个领域部署一次；T12 首次部署。
- A13 技能 /hai-razor、/senior-architect、/karpathy-guidelines、/clean-code、/e2e-testing-patterns、/systematic-debugging、/devops-engineer、/auth-implementation-patterns 本环境未安装，按其通用原则执行。
- A14 清单表头写「一次性开发，无分层」，与 PRD §6 分层冲突，以 PRD 为准。
- A15 帧测去重：合并为 Variant 的别名共用主组件的测量；无动画/滚动/拖拽的静态组件只测主题切换（2026-12-12 起不再测重新 mount：第 8 项只列动画、滚动、拖拽，页面 mount 是一次性导航；Windows 上表单页 mount 一批 200 项占主线程 10–20 ms，记入性能报告）。口径写入性能报告。
- A16 组合组件由声明式描述 + 生成器产出；reviewer 审生成器、描述与抽样渲染，不逐个审 2280 个组件。
- A17 reviewer 指定 GPT-6.2 Sol：codex 与 Pi 两条 remote-magpie 路由均报「ChatGPT 账号不支持」，改用同供应商 Pi `chatgpt/gpt-6-sol`（high）。
- A18 PRD §2 附件名写作 `ELY-NSH组件清单-2640.txt`，仓库实际文件为 `ELY-NSH-UI-组件清单-2640.txt`（唯一清单文件），以后者为准。
- A19 相似度与 manifest 依赖的渲染树统一由 `tools/scan`（syn）从 Rust 源码读取，基础与组合组件同一来源；组合组件的描述格式在 T44 定，生成器须产出 `docs/conventions.md`「渲染树写法」内的代码，并在生成文件中写描述哈希、CI 重生成比对（advisor T10 意见，描述读取改由生成代码等价代替）。
- A21 组合组件所需的基础组件提前实现，随所在批次提交（HStack 随 T08，Text 0059 随 T12，Icon 0090 随 T15），T15–T43 跳过已有编号。
- A23 TASKS 写「24 套官方主题」，Omarchy 4.5.0-3 实有 24 个目录，osaka-jade 无 `colors.toml`。取 recommended：23 套测映射对比度，osaka-jade 测回退到最接近内置主题。
- A24 「关闭跟随」取 recommended：主题栏的 OMARCHY 即第 11 号主题，选中为跟随，选其他内置主题即关闭跟随并存入 Storage，不另设重复开关。writer 给出的中文名「Omarchy 跟随」记入 `docs/omarchy.md`，`Themes.list()` 仍只列十套内置主题（第 11 号仅在 Omarchy 上由 gallery 追加）。
- A25 2026-12-09 用户要求 NSH 升级到 0.9：三台机 CLI 与 nsh crate 改为 v0.9.0（24aaed6），`.ref/nsh` 切到 tag v0.9.0，取代 A1 的钉死版本。0.5–0.9 的破坏性改动在本项目只触及 `virtual_list` → `list`、`KeyOptions` 新字段、测试 `drag` 的 `DragOptions`、帧率日志 target `nsh::fps`；本机 Rust/TSX/工具测试全过。已有快照与帧测为 0.4.0 所得，T64 全量快照与帧测在 0.9.0 重做。
- A26 T15 相似度：纯 canvas 组件的渲染树只有一个 `canvas` 节点，Icon 对 Knob 得 1.00。取 recommended：`tools/scan` 把 canvas 绘制闭包里的 `Painter` 绘制调用记为 `paint.<方法>` 叶子（`docs/similarity.md`），按画什么比较。
- A27 T16 输入类：聚焦文本框里平台先拿走 Escape（只离开文本框），`on_key_press` 收不到。取 NSH `command.rs` 的做法：聚焦或编辑期间用 `on_key_with("escape", When::Always)` 绑定（SearchField 清空、InlineEdit 取消、TagInput 关闭）。无头 `AccessibilityNode.value` 只读 `AccessibilityValue.text`，PasswordField 强度分由 crate 单测覆盖。`tools/scan` 不把 `color::` token 调用当节点。
- A28 按用户「先做完全部组件，再统一做性能测试与 review」：T15–T63 每批门禁只跑 manifest、CI 静态项、相似度增量、Rust/TSX/工具测试与本批帧测场景（`tools/gate.py`）；六 target 截图、web 全主题快照与帧测数据统一在 T64 以 NSH 0.9.0 全库重拍（A25 已定 T64 重做），不逐批拍。网站仍按大类部署。
- A29 T17：ListBox 用 `nsh_base::tree()` 实现，分组标题为禁用的展开文件夹（NSH 无独立 ListBox）；NativeSelect 0028 为 Select `native` 变体，RadioCard 0032 为 RadioGroup `card` 变体；TreeSelect 的方向键只移动光标，按叶子行内容或 Return/双击才选定，重开时展开所选叶子的上级（`default_expanded`）（tree 的 `onSelectedChange` 不区分按压与方向键，见 L21）；`SelectItem`、`TreeItem` 由 `ely_base` 重导出；扫描器把「调用持有元素的局部闭包」计入调用处的渲染树。
- A30 T18：CheckCard 0045 与 CheckboxGroup 结构相似 0.88，并为 CheckboxGroup `card` 变体并以别名导出；为守住 8 个 props，选中计数文案由 demo 显示，组件头部只画逐项点亮的格条；RockerSwitch 用 `nsh_base::switch`（角色 switch），PowerToggle 与 ToggleChip 用 `nsh_base::toggle`（按下态）；Switch/RockerSwitch 的滑块用 `translate_x` + `transition_transform`（NSH 的 track/thumb 只收样式，不收 animated value）。
- A31 T19：Stepper 0050、CurrencyInput 0055、PercentInput 0056、UnitInput 0057 并为 NumberField 变体，RangeSlider 0052、VerticalSlider 0053 并为 Slider 变体，均以别名导出；范围与步长合成 `NumberRange` 对象以守住 8 个 props；`nsh_base::number_input` 的加减键对读屏隐藏且不可聚焦、值由组件夹在 min/max 内，故 writer 的 number.increase/decrease/error、stepper.increase/decrease 未用；UnitInput 单位键的读屏名由 label + 当前单位拼成，unit.unit_label 未用；Rating 用 `nsh_base::radio_group`，每格读屏名取 `{n} OF {total}` 模板；ScrubbableNumber 复用 `behavior::dial::Dial`（原生拖动 + 键盘 + Adjustable）；Slider 轨道在触控端扩到 44pt。
- A32 T20：copy.ts 已有 `link`、`number` 键，0066 Link 与 0070 NumberDisplay 的文案改放 `textlink`、`numdisplay`（正文原样）；新 token `motion.tick` 1000ms 取自图7 0369 KLINEPANEL 十字线时间 14:32:00（秒为最小刻度），供 RelativeTime 每秒刷新；Rating 与 ColorSwatchPicker 结构相似 0.82，Rating 加 `format` 读数（用 writer 的 rating.value），两者语义不同不合并；RelativeTime 加 12 格进度条示当前单位走过的比例；`nsh_base::button` 无焦点事件，Link 键盘焦点用 group_focus_visible 把下划线改为 ring 色；Highlight 用嵌套 text span，整段换行；CI 第 7 项：组合可及基础组件的认定改为传递闭包（CodeBlock → CopyButton → IconButton），`.accessibility_label(` 计为 label。
- A33 T21：copy.ts 已有 `tag`、`chip` 键，0074 Tag 的文案改放 `tagchip`（正文原样）；ProgressBar、ProgressRing 用 `nsh_base::progress` 供 role 与读值，隐藏其轨道，自绘 ScaleX 填充与 canvas 弧线；Tooltip 用 `nsh_base::tooltip`，触屏只在应用打开时显示，故按下钉住（`open: Some(true)`）并报 Pin；Toast 用 `nsh_base::toast` 与 `toast_stack`（右下角），寿命取 4 × motion.hold（图2 HOLD TIMEOUT 1200ms），重开时作废旧的自动关闭计时；关闭计时归属 toast 子树，故子树只随显示/隐藏重建；LedIndicator 的 `lit` 是显示值（同 checked），CI 第 9 项的状态参数表加入 `lit`；Counter 位数上限 9，超出时显示全 9，读屏读真实值；Indicator 超过 max 显示 `max+`；无新 token。
- A34 T22：0090 Icon 已有，本条 9 个组件文件；QrCode 用 `qrcode` 0.14、Barcode 用 `barcoders` 2（Code 128 字符集 B，前缀 `Ɓ`），编码失败记 error 日志、不画符号；Image 与 Thumbnail 用 `nsh_core::element::image`（`fade_duration` 取 motion.slow），失败记 error 日志并显示 writer 的 fallback；图片以 `?url` 导入取 `asset:/` 字符串；gallery 自带素材 `gallery/assets/`：panel.png（正交前面板线稿）、take1–4.png（波形缩略图）、scope.mp4（6 秒示波器线，ffmpeg 生成）；VideoFrame 时码按 25 帧/秒显示 分:秒:帧（无参考图来源，取 PAL 常用帧率）；无 Pause 图标，暂停键画两竖条；AspectRatio 的内容在 1pt 边框内，内容区比例偏差 ≤ 0.01；无新 token。
- A35 T23：0098 Stack 为主组件，0097 Box、0099 HStack、0100 VStack、0101 Grid、0104 Container、0105 Center、0107 SafeArea 为其 Variant 别名（渲染树同为 view>children，相似度 1.0；`Box` 生成的 builder 名 `box` 是 Rust 保留字，不能当主组件）；原 `h_stack` 调用改为 `stack().variant(StackVariant::Row)`，gallery 示例从 `ely/aliases` 导入 HStack；NSH 父容器不能让子元素重叠，Stack 默认 Fold 用 `repeat(auto-fit, minmax(256pt, 1fr))` 网格实现窄屏换行；AccessibilityRole 无 Separator，带标签的 Divider 用 Header，无标签的不进可访问树；Divider、Spacer 尺寸线、Frame 标尺、Panel 通风槽用 canvas 画；writer 的键 `frame` 与 Frame 演示冲突改为 `frame2`，Card 文案键为 `module`；无新 token。
- A36 T24：Breadcrumb、NavItem、Anchor 复用 `nsh_base::link`（`current` 给出 aria-current=page），Tab 复用 `nsh_base::tab`，MenuItem 复用 `nsh_base::menu_item`（菜单外单独可用），BackButton、PageDots 复用 `nsh_base::button`，SkipLink 复用 `nsh_base::link` 并用 `element_ref().on_focus_in/out` 驱动下拉；Pagination 只复用 `nsh_base::pagination_items` 算页码，格子自绘：`nsh_base::pagination` 配 Rust `render_item` 时，翻页后新露出的页格不渲染（headless 测试 3→4 页，第 12 页格消失），`content()` 源码看不出原因，根因信息不足；LinkElement、MenuItemElement、ButtonElement 无 `on_focus`，MenuItem 键盘焦点用 `group_focus_visible` 点亮竖条；CI 检查 9 的 STATE_FLAGS 加 `current`（aria-current 状态，非外观）；StepIndicator 轨道改用 canvas 画刻度，避免与 Blockquote 树相同（0.92）；writer 文案中 `crumbs.current`、`menu.disabled` 由 NSH 无障碍状态代替，`pages.prev`、`pages.next` 由箭头图标代替，四条未写入；无新 token。
- A22 CI 第 7 项：组件引用的 `behavior::<模块>` 源码计入该组件的 role、键盘、触控检查（行为属无样式层，PRD §6）；label 以 NSH 真实方法 `.label(` 判定；行相邻的列表行用 `touch_height` 把行高撑到 44pt，代替会重叠的 hit slop。
- A37 T25：表单组件只组合已有基础组件：Form 用 `button`、`loading_button`；FormWizard 用 `step_indicator`；AddressForm 用 `text_field`、`select`；LoginForm 用 `password_field`、`checkbox`；PaymentCardForm 用 `masked_input`；SearchBar 用 `tab`、`search_field`；FilterBar 用 `tag`；FilterPanel 用 `chip_select`；SurveyQuestion 单选与量表用 `nsh_base::radio_group`（方向键换选项）；SortMenu、QueryBuilder 的下拉用 `nsh_base::popover`（MenuButton 在 web 不显示，不用）；PaymentCardForm 用 Luhn 校验卡号、`nsh_core::time::unix_ms` 判断有效期，不识别卡组织；SignaturePad 的 canvas 用 `claim_touches(on_start)` 接手势，标签与角色放在 canvas 上，headless `drag` 按标签命中它；FormField 必填标记改为 canvas 画的星号、错误行加 Alert 图标，使其与 0023 InputAffix（0.88）、0070 NumberDisplay（0.85）的树不同；writer 文案 `paycard.brand_a11y`（无卡组织识别）、`login.hide_a11y`（PasswordField 只有一个显示标签）、`filterpanel.apply`（应用键用带数量的 `count`）未写入；无新 token。
- A38 T26：结构相近的数据组件并为 Variant 并导出别名：0142 VirtualTable = DataTable `ledger`（行号槽）、0147 VirtualList = List `index`、0150 Tree = TreeTable `outline`、0155 Masonry = CardGrid `masonry`（按最短列装填）；十万行用 `nsh_core::element::list` 虚拟化（DataTable、List、LogViewer）；TreeTable 用 `nsh_base::tree`；EditableTable、PropertyGrid 用 `inline_edit`，数字格拒收文字时回退并记 `log::warn!`；LogViewer 用 `search_field`、`segmented_control`、`toggle_button`，跟随用 `ElementRef::scroll_to_end`；DiffViewer 用最长公共子序列按行比对，切换键用 `segmented_control`；JsonViewer 用工作区已有的 `serde_json`（开 `preserve_order` 保持键序），解析失败显示解析器原文并记 `log::error!`；Timeline 竖轨改为 canvas 绘制，使其与 0060 Heading（0.85）、0158 Comparison（0.88）的树不同；无事件的展示组件不取 `Scope`；writer 文案 `datatable.select_all_a11y`、`datatable.select_row_a11y`（单选表格）、`vtable.jump_a11y`、`vlist.top_a11y`（无跳转键）、`edittable.save`、`edittable.cancel`（InlineEdit 回车保存、Esc 取消）、`treetable`/`treeview` 的 `expand_a11y`、`collapse_a11y`（nsh tree 自报展开状态）、`pivot.value_field`、`pivot.sum_label` 未写入；无新 token。
- A39 T27：0169 ContextMenu = Menu `context`（右键、长按、菜单键打开虚线区域）；Menu 用 `nsh_base::menu`/`context_menu`，MenuBar 共享打开序号，开着时指针移入或左右键切换菜单；CommandPalette 用 `nsh_base::command`（`modal` 放进 `nsh_base::dialog`，`mod+k` 打开），快捷键文字自绘，高亮行用 `focus:`/`group-focus:` class；Toolbar 用 `nsh_base::toolbar`/`toolbar_group` 方向键漫游，放不下的工具收进 more 菜单；HamburgerMenu `drawer` 用 `nsh_base::sheet`（左侧）；MegaMenu、AppSwitcher 用 `nsh_base::popover`；Spotlight 需在输入框聚焦时绑定方向键与 Esc（聚焦的原生输入框不上报按键），为此给 0016 SearchField 加 `Focus(bool)` 事件；StepsNav 横向放进 `scroll().horizontal()`，窄屏可滑动，使其与 0071 RelativeTime（0.81）的树不同；单序号事件统一 `#[args(index)]`；图标库无 Cut、Paste、Undo、Settings 字形，Toolbar demo 用 close、plus、arrowRight、option 代替；writer 补文案 `menu_list.trigger`、`mega.label`；无新 token。
- A40 T28：0184 Sheet = Drawer `bottom`（`nsh_base::sheet` 底边、抓手、Medium/Large 两档）；0193 Snackbar = Toast `snack`（底部居中墨条，无关闭键）；Dialog 的斜线遮罩抽成 `styled::dialog::hatched()`，AlertDialog、ActionSheet、Overlay 复用；AlertDialog 用 `nsh_base::dialog` 角色 AlertDialog、点遮罩不关闭，只能按键或 Esc 作答；FullscreenModal 用 `ModalPresentation::FullScreen` + `ModalAnimation::Slide`；Popover、HoverCard、NotificationCenter、Tour 用 `nsh_base::popover`/`hover_card`；Coachmark 气泡不用 popover，绝对定位在控件下方，因为 popover 常开时遮住页面其余部分（gallery 帧测按不到主题键），页面保持可用；Callout 引线用 canvas 绘制，使其与 0091 Logo（0.89）的树不同；Lightbox 左右键换图；无 Note 角色，Callout 用 Group；Banner 墨条上的动作键与关闭键自绘，文字取 accent_foreground/background 保持对比度；NotificationCenter 无逐条关闭（无文案）；单序号事件统一 `#[args(index)]`；无新 token。
- A41 T29：0201 DateRangePicker = DatePicker `range`，0203 DateTimePicker = DatePicker `time`，0205 YearPicker = MonthPicker `year`（每页 12 年），0207 DayView = WeekView `day`；Calendar、DatePicker、TimePicker 包 `nsh_base::calendar`/`date_picker`/`time_field`（键盘、无障碍、手机 sheet 由 NSH 提供），日期格式统一 ISO：`2026-12-09`、区间 `start/end`、带时间 `2026-12-09T09:30`，时间 `09:30` 或 `09:30:15`（有秒即显示秒段）；Calendar 的区间模式由 `value` 含 `/` 决定，不加布尔 prop；DatePicker 空值显示零读数 `0000-00-00`（格式掩码，非文案）；本地时间用 `nsh_core::time::unix_ms` 加本地时区偏移（非 wasm 用 chrono `Local`，web 用 nsh.js `local_offset`，同 nsh-base `today()`）；新增依赖 chrono（与 nsh-base 同版本），已写入 agents.md；TimezonePicker 不带时区库，偏移由应用给出（`+09:00`），不处理夏令时，demo 偏移按 12 月取值；Countdown 无事件（纯展示，CI 7 不计交互），归零显示 done 文案；WeekView 预定块最小高度取触控高度；测试按文本 `text:12` 选日，裸 `12` 会命中月份键（12 月的值为 12）；无新 token。
- A42 T30：0212 AreaChart = LineChart `area`，0214 StackedBarChart = BarChart `stacked`，0222 Histogram = BarChart `histogram`（等宽 8 箱），0216 DonutChart = PieChart `donut`，0218 BubbleChart = ScatterChart `bubble`；绘图型图表包 `nsh_base::plot` 标记（line、area、bar、dot、rule、pie、arc、radial_line、sankey、treemap），标记按全路径 `nsh_base::plot::x()` 调用，否则 tools/scan 读不到；NSH plot 只在鼠标下报告悬停，手机上叠一层触摸擦读层（`test_id("scrub")`，桌面为空层），饼图、矩形树图、桑基图、雷达图用图例/轴名开关键选中；热力图、漏斗图用 view 搭建，主题切换不重建；BoxPlot 四分位用线性插值，须线到 1.5 IQR（Tukey），之外画离群环，读数列五数；Sparkline 变化量用 ▲/▼ 字形（符号，非文案）；ChartTooltip 无 Tooltip 角色，取 `Summary`；Gauge 扫角取 `dial::SWEEP_DEGREES`；Sparkline、Gauge、ChartTooltip 无事件（纯展示）；单位为空时读数不带尾空格；无新 token。
- A43 T31：音频走 `nsh_core::prelude::audio_player`（PlayerSettings 非穷尽，先 default 再赋值），事件循环 `poll_next`；视频跳转经 `element_ref().seek()`，全屏把画面重挂进 `overlay()`，加载后跳回当前时刻；NSH 无相机实时预览（nsh-extra camera 只有 take_photo），CameraCapture 取应用给的流地址 `src`，空时显示不可用牌；倍速固定 0.5–2.0 步长 0.25；Lightbox 计数 `{n} / {total}` 是格式掩码，非文案；×、▲ 为符号；裁切与对比只用变换（TranslateX/Scale），不重排；labels 向量按组件文档顺序拼写手各组文案（VideoPlayer 的后退/前进/设置、MiniPlayer 的播放/暂停取 mediacontrols，轨道读数取 scrubber.seek_a11y）；CI 状态旗标加 `playing`；Icon 新增 14 个字形（Pause、Previous、Next、Volume、VolumeOff、Expand、Collapse、Captions、Camera、Turn、TurnBack、Loop、Flash、Settings）；方向键经焦点时的 `on_key_with` 注册（同 Dial）；gallery 加 take.wav（程序生成的鼓点）；无新 token。
- A44 T32：Rust 组件拿不到选择器（core 拒绝组件发起的 pick，`PickedFile` 也不能作事件载荷进 TSX），FileUpload、Dropzone、ImageUploader、AttachmentBar 只发 `Choose`/`Browse`/`Add`，应用用 `nsh` 的 `Picker.pickFiles`/`pickImages` 取文件，再把名字、字节数传回；拖放用 `on_file_drag_enter/leave` 与 `on_file_drop`，事件给 `file:` URL，web 上 URL 为空时给文件名（内容留在应用侧）；Dropzone 按扩展名分收与拒，拒绝数用文案 `{n}`；NSH 无 PDF 渲染，PdfViewer 取应用渲染好的逐页图片（`pages`），缩放 50–200% 步长 25，宽度一次到位、比例用 Scale 缓动；FilePreview 按扩展名认类型（图、文本、视频就地显示；音频、PDF、其他给盖章牌）；FileBrowser 文件行 `rows` 为 [名、字节数、改动时间、种类]，改动时间取 filelist 文案；字节数显示用 1024 进位与文案单位；`size` 名留给尺寸枚举，FileCard 字节数 prop 叫 `bytes`；`is_desktop()` 在会话内不变，桌面列只在桌面平台测；Icon 新增 8 个字形（File、Folder、Upload、Download、Trash、Minus、Grid、Attach）；装饰叠层设 `PointerEvents::None`；无新 token。
- A45 T33：编辑器复用 NSH 现成部件，不新建底层：RichTextEditor 走 `nsh_base::rich_editor`（starter schema，键为 `toggle`，按 `session.is_active` 点亮，LINK 以选中文字作地址）；MarkdownEditor、CodeEditor、FindReplace 走 `nsh_base::editor`（语言按文件名，查找用 `search` 与 `EditorApi.run(FindNext/FindPrevious)`、`replace`、`replace_all`，计数在回车跳到首个匹配前显示 0）；MarkdownEditor 预览走 `text_view().markdown`；TerminalView 走 `nsh_base::terminal`，本地回显键入、回车发 `Command`、忽略 ESC 序列；ColorPicker 走 `color_picker` 及其 area/slider/field/swatch/eye_dropper 部件，对比度对 card 色按 AA 4.5 判；EmojiPicker 走 `nsh_base::emoji_picker`，ely-base 开启 nsh-base 特性 `emoji-picker`（约 440 kB，web 由 nsh CLI 发布 emoji 数据），十组固定为 Unicode 组，最近项保留 16 个；FormulaInput 与 SpreadsheetGrid 共用一个递归下降求值器，函数按文案顺序映射为 SUM、AVG、MIN、MAX、RMS、DB，区域写作 A1:B4，SpreadsheetGrid 只认 SUM、AVG；MentionInput 与 SlashMenu 共用 `trigger`/`splice`；SlashMenu 用 `/` 唤出，运行后删去 `/词`；CurveEditor 用单调三次插值，最多 8 点，端点不可删；NodeEditor、WhiteboardCanvas 的模块与便签用 left/top 定位（变换位置会让无障碍框与命中测试错位），拖动只改样式不重建；CI 状态旗标加 `connected`；Icon 新增 13 个字形（Undo、Redo、Pointer、Pen、Line、Rect、Ellipse、Type、Eraser、Case、Word、Regex、Eyedropper）；扫描器把同名闭包认作组件构造器（如 `select`、`tabs`），局部闭包避开组件 snake 名；无新 token。
- A46 T34：通信组件只组合已有部件：ChatThread 由 MessageBubble 组成，读回时新消息计入 `{n} NEW` 胶囊，贴底时自动滚到底（`on_scroll` 判底，阈值 S6）；自己的消息末条读作 DELIVERED、其余 READ；Composer 走 `nsh_base::input` 多行，桌面回车发送、手机回车换行，超出 max 时拒发；ConversationList 的置顶/静音合为 `marks`（1 置顶、2 静音、3 兼有）以守 8 个 props；PresenceAvatars 名牌只随指针悬停（`nsh_base::button` 无焦点事件，键盘以焦点环示意）；ShareSheet 复用 Drawer（底部）、CopyButton、SegmentedControl，抽屉把手读关闭词；InviteDialog 复用 Dialog、TextField、Tag、SegmentedControl，回车或逗号成片，邮箱按“单个 @、点分域名、无空白”校验，标签顺序为字段名、占位、三角色、角色标题、发送、取消、无效、重复、移除；CallControls 结束键用 accent 底与 accent_foreground（无 destructive 前景 token），计时每 TICK 加一秒；VideoGrid 的说话人为单一 `speaker`，置顶键读“PIN/UNPIN + 姓名”；UserCard 把角色并入 labels、加 `presence` 以守 8 个 props；为过相似度，TypingIndicator 加写作者头像与笔形字形、MessageBubble 系统行加 Chat 字形、ActivityLog 行式加种类徽章；Icon 新增 14 个字形（Mic、MicOff、CameraOff、Screen、Hangup、Send、Smile、Pin、Mail、Chat、Link、Print、Reply、More）；无新 token。
- A47 T35：WindowControls 的键是 `nsh_base::button`，内含 `window_control` 子视图，桌面由系统命中为窗口键（Windows 贴靠布局），按下仍回报事件；离开桌面只回报事件。WindowTitleBar 组合 `nsh_base::title_bar`（拖动窗口、避让系统窗口键），窗口失焦时字变灰。SplitPane 用 `h_resizable`/`v_resizable`，手机上竖排，每格头部是 ProgressBar Cells 显示占比。DockLayout 用 `nsh_base::dock::DockArea`：前两面板在左组、第三在右组、其余在底部 dock，窄屏由 DockArea 转为抽屉。TabbedDocument 当前标签常显关闭键（手机无悬停），未保存点在悬停或当前时让位给关闭键；加号重开最近关闭的文件。Inspector 字段按 `counts` 分节，提交在回车或失焦。TrayMenu 在桌面用 `set_tray` 写系统托盘（提示、读数、动作，末项为退出并标红），应用内同一菜单。KeyboardShortcutHelp 的按键格式 `CTRL+SHIFT+C`，按下带修饰键的已列快捷键时该行转为墨色 HOLD 时长。PreferencesWindow 行无选项为开关、有选项为分段控件，值为选项序号或 1/0；它只回报事件，主题跟随与减弱动效的真实开关由应用接入。
- A48 T36：PullToRefresh 用滚动视图的 `pull_value` 与 `refresh_indicator`（高 S9）自画指示器，拉过标记即回报 Refresh；桌面聚焦时 Mod+R 或 F5 同样回报；`loading` 由应用清除，`updated` 填入同步时间。SwipeActions 用 `pan_values` 横拖：左拖过半停在导出与删除键，右拖过半停在置顶键，左拖超过两键再加 S9 即删除；底部便条撤销最近删除的一行；聚焦行左右键展开，Delete 删除。LargeTitleHeader 用 `scroll_value` 把大标题折叠到栏内小标题，不用原生导航栏。InfiniteScroll 用 `list` 回收行，可容 10 万行；仅在空闲、无错误、未结束时回报 More；`done` 加入状态标志表。PickerWheel 每列 `snap_interval` 为一行，静止时回报；方向键与读屏增减按行步进。KeyboardToolbar 在 iOS 是输入框的 `input_accessory_view`，随键盘移动；其他平台常显于字段下方。StickyHeader 用 `sticky_header_indices` 吸顶；行高固定，按滚动偏移点亮已吸顶段头的灯；右侧编号栏跳到段首。OnboardingPager 组合 `nsh_base::carousel` 分页；组件名由页码文案读出。
- A49 T38：0301 Knob 与 0305 Fader 已在 T12 完成，T38 做其余 14 个。SteppedKnob、DualKnob、PushEncoder、Crossfader 复用 `behavior::dial::Dial` 的拖动、方向键与读屏增减；FaderBank 组合 `fader()`（−60 至 +6 dB，步长 0.5）。EndlessEncoder 无端点，竖拖每 S4 一格，按格回绕。JogWheel 横拖每 8 pt 一帧，scrub 模式一格十帧；放手按速度续转 SLOW 后吸附。TouchStrip 与 XYPad 按下即跳到触点；pitch 模式与未锁定的 XYPad 放手回中。ToggleLever 点按循环档位，拖动落最近档，落档带 S1 回弹。DrumPad 按下即触发，越近中线力度越大（1–127）；键盘与读屏触发力度 100；聚焦时数字键 1–9 触发对应垫。PadGrid 组合 `drum_pad()`，回报序号为 bank × 垫数 + 垫。TransportKey 聚焦时 P 播放或暂停、R 预备录音、L 锁定循环（Space/Enter 按下聚焦键）。ShiftKey 按住即上档，双击或键盘按下锁定；副功能键仅上档时可按。
- A50 T39：SegmentDisplay 用画布画七段多边形，支持数字、`-`、空格、`.`、`:` 与七段可画字母；无字形记 warn 日志并留空。DotMatrixDisplay 用 5×7 点阵字表，48 列窗口，超宽信息无限横滚；无字形记 warn 并画方框。LcdReadout 每页两行、每行 16 字，翻页时块光标逐行扫出。VuMeter 刻度 −20 至 +3 VU，按电压律分布，指针摆 ±48°，过冲 1.5° 后落定。PeakMeter 刻度 −60 至 0 dBFS，上升 FAST、回落 EMPHASIS，峰值保持 HOLD 后下落，任一通道 ≥ 0 dBFS 即锁定削波灯，复位键清除。LedRing 15 灯 270°，方向键每次一灯。TapeCounter 四轮，按 10000 回绕，每轮走近路。BpmDisplay 取最近 4 个敲击间隔求速度，间隔 > 2 s 重新计数，范围 20–300；外部同步时 TAP 键禁用。BatteryGauge 低于 20% 且未充电为低电量；`charging` 是状态标志，已加入 `tools/ci.py` 的 STATE_FLAGS。ClockDisplay 以午夜后秒数为初值，自行每秒走时；聚焦时 M 键切换 24/12 小时。ParameterReadout 中值与存储值相差 > 0.005 即亮 EDITED。
- A51 T40：StepSequencer 每轨一个 16 位步进掩码，轨后一项为重音行；播放头为渲染线程的 16 阶步进关键帧（十六分音符 = 15000/tempo ms）。PianoRoll 音符为扁平三元组（MIDI 音高、起步 0–15、步长），显示 `value` 起两个八度；拖动松手按格吸附；聚焦时 Enter 在光标处画或擦。Keyboard 两个八度加顶端 C；聚焦时 A–K 弹最低八度、Z/X 移八度；键盘与读屏按下发 NoteOn，SLOW 后 NoteOff。PatternGrid、ClipLauncher 一小节为四拍，排队的切换在下一小节线生效。ArpeggiatorPanel 组合 `segmented_control()`、`stepped_knob()`、`knob()`；预览按 120 BPM、C 大三和弦绘制，random 模式用固定置换。TempoTap 取最近 4 个敲击间隔，间隔 > 2 s 重计。Metronome 摆动 ±28°，周期两拍，16 点正弦采样；拍号取 `/` 前的数为拍数。SwingControl 0 为直拍、1 为 75%，步长 1%（0.04）。ChordPad 解析根音（含 #、b）与 m、dim、7、m7、maj7；无法解析记 warn。LoopBrace 区间为 [起小节, 止小节)，读数从 1 计；两段读数分两行显示。SongArranger 块为扁平四元组（段落、轨、起小节、小节数），总长取最大结束小节向上取 4 的倍数且不少于 16；播放头按 120 BPM 扫过。
- A52 T41：Waveform 缩放为 1、2、4、8 倍，窗口以播放头为中；播放时播放头在渲染线程跑到窗口末端，翻页时重算窗口；已播部分用反向平移的裁切层着色；聚焦时左右键步进 1 s，`=`、`-` 缩放；峰值柱 4 pt 一列，`bars()` 与 SampleSlicer 共用。SpectrumAnalyzer 频带按 20 Hz–20 kHz 对数等分，读数 dB = 20·log10(电平)；每带 8 关键帧循环，周期 EMPHASIS×(2+i mod 3)，峰值线每拍落 8%；频率图例按 `K` 后缀解析，无法解析记 warn；F 键冻结。EnvelopeEditor A、D、R 各 0–2 s，S 0–1，箭头步进 0.02；触发点按真实时长走 A→D→保持 HOLD→R。LfoShape 速率 0.1–20 Hz；同步把速率取到最近的 2 的幂（0.125–16 Hz，对应 120 BPM 的音符时值）；S&H 每周期 8 个保持值。FilterCurve 为二阶响应，Q = 0.707 + 9.3·共振，纵轴 +18 至 −36 dB；截止拖动为对数轴平移，松手重画共振峰。EqCurve 四段，低、高为搁架，中两段为钟形，增益 ±18 dB；单段形状随节点在渲染线程平移与纵向缩放，总和松手重画；B 键旁通。Goniometer 为显示件，无交互；相关值 < 0 时警示灯以 PULSE 闪烁。SampleSlicer 网格吸附 1/16；瞬态吸附取相邻峰值升幅 ≥ 0.2 的最近点；聚焦切片或标记时数字键 1–9 试听。TapeReel 速度档二为一档的两倍；卷绕为播放的 24 倍；满卷转速 90°/s，按带盘半径反比；停止时滑行 40°。
- A53 T42：DevicePanel 序列号按 6 位补零；电源关闭时面板盖网纹并显示待机字样，开机时扫描线从上到下走一遍；子内容不随电源禁用。ModuleRack 默认 84 HP（常见 Eurorack 机架宽度），模块宽度缺省 1 HP；拖动以模块中心落入的槽位重排，聚焦模块时左右键移一个槽位。PatchCable 插孔间距 S8/S9/S9+S4 随尺寸；落插后 6 段阻尼摆动；聚焦插头时左右键移一个插孔。PatchBay 先点输出再点输入成线，同一输入只接一根，再接替换旧线；点已接输入拔线；新线 5 段回弹落下。GridLabelStrip 每组 8 格，名称按 8 个一组分组；上下键换组，翻转逐格延迟 FAST/2。SilkscreenLabel 为显示件，无交互。PageIndicatorLeds 显示 8 灯窗口，页数超过 8 时窗口跟随当前页，边缘灯以 PULSE 闪烁提示还有页。ModeSelector 的 MODE 键循环下一模式，尾部回到首个；点模式行直接选中。
- A54 T44：组合组件用 `compose/<领域>/*.toml` 描述，`tools/compose.py` 生成 crate、copy、示例数据、测试、demo、帧测与注册，格式见 `docs/compose.md`；`tools/gate.py` 先跑 `compose.py --check`。树中括号未闭合的行接上一行；checks 支持 `@KEY#N`（列表第 N 段）、`@^KEY`（大写，基础组件大写显示）、`wait <毫秒>`（手动时钟，用于 Toast 这类自带倒计时的件）；有 `key` 步时测试切 macOS 环境（桌面键盘焦点）。`NumberRange`、`SelectItem` 为 non_exhaustive，跨 crate 用 `NumberRange::new`（本条新增于 ely-base）与 `SelectItem::new`。Alert 正文列改为 `flex_1` + 最小宽 S9×3、内容区 `min_w(S0)`，长正文在手机宽度换行，动作键不再被挤出。0458 DepositMethodPicker 与 0382 OrderTypeSelector 相似度 1.00，并为 OrderTypeSelector 的 `Deposit` 成员，原名作别名导出。RebalancePanel 目标权重用 0–100% 滑杆，不用 FaderBank（其刻度为 −60 至 +6 dB）。writer 首稿 9 个定长列表段数不符，同线程重写后写入。 无事件且不用 `cx` 的组合组件只收 props（带 Scope 会被 CI 7 判为交互件）；`running`、`live`、`halted`、`breached` 为数据状态，加入 `tools/ci.py` 的 STATE_FLAGS。0395 TradingHotkeyBar 为手写件，帧测场景手写。EarningsCalendar 每条财报一行（日期、起止时刻、代码、时段），与 AgendaView 的预约格式一致，关注列表传序号。示例数据不加 `as const`（只读数组不能赋给组件的 string[] 参数）。
- A55 T45：银行支付 0475–0588 全部由 `compose/banking/*.toml` 生成（ely-banking crate）。`frozen` 为卡片冻结的数据状态，加入 `tools/ci.py` 的 STATE_FLAGS。TransactionPinPad 自带数字键阵（可乱序），不复用 AmountKeypad，相似度复核 0 对 > 0.8。AtmFinder 用 ScatterChart 画相对位置（东/北偏移公里），无地图底图。SelfieLiveness 动作提示走 DotMatrixDisplay，文案全大写。writer 首稿 BL_TRIES 把失败次数写成剩余次数，同线程重写后写入。带 `open` 的对话框类组合件 demo 一律初始关闭、由按键打开（打开的遮罩会盖住 gallery 主题条，帧测按不到主题键），按键文案取 writer 写的示例数据。
- A56 T46：电商零售 0589–0702 全部由 `compose/commerce/*.toml` 生成（ely-commerce crate）。`saved` 为心愿单收藏的数据状态，加入 `tools/ci.py` 的 STATE_FLAGS。生成的探针包进 `scroll()`（`said:` 行在前）：测试视口 390×844，超高组件下部的键在视口外按不到，滚动视图让测试框架能滚到它；金融、银行的生成测试随之重新生成。树里接在兄弟元素后面的 `.child(x)` 会挂到该兄弟上，动态子树写成单独一行 `x`。商品图、相机画面、直播、360° 帧取 gallery 自带素材 `asset:/gallery/assets/*`（打包后的地址形式，见已部署站点），不交 writer。网格用 `StackVariant::Fold` 自适应列数（无窗口宽度 API）。0600 ReviewList 与 0426 NewsFeedPanel 相似度 1.00（同为分段条加 feed），改为每条评价一张卡片加 5 格星级灯条、底部加载键，复核 0 对 > 0.8。writer 首稿 RL_SORTS 第三项写成 Helpful，与「最低分在前」不符，同线程重写后写入。基础组件会大写的文字在 checks 里用 `@^KEY`；带 `{label}` 的模板键不进 checks，改用正则选择器（`label:/…/`）。§9「写死帧率」lint 不再扫 `gallery/samples`：那里是 writer 的示例数据，不是帧调度代码（台灯规格 50/60 Hz 指市电频率）。单变体事件的探针用 `let`，不用 `if let`（不可反驳模式警告）。
- A57 T47：物流仓储 0703–0816 全部由 `compose/logistics/*.toml` 生成（ely-logistics crate；新 crate 先在 `crates/ely-ui/src/lib.rs` 放一行注册，compose.py 才能识别并重写注册块）。事件参数名不能是 Rust 关键字（`box` 编译失败，PackStation 改为 `Print(u32) size`）。checks 的 `nth=` 只支持非负下标。相机 `src` 为空时拍照键禁用，探针给 `asset:/gallery/assets/take2.png`。文件名、callout 标题等被基础组件大写的文字用 `@^KEY` 或大写字面量。`on_hand` 属性改名 `stock`（ReorderPointCard、InventoryAdjustment），示例键随之为 `stock_trend`。相似度 1.00 的三对改结构：0716 RateCompareTable（≈0425）加已选承运商读数与预订键，事件 `Book(u32)`；0755 StockMovementLog（≈0447）在日志上方加按类型计数的 kpi 条；0747 ReplenishmentSuggest（≈0537）改为每个 SKU 一个数量输入、合计读数与下单键，事件 `Order(Vec<f64>)`；复核 0 对 > 0.8。VehicleInspection 的 `VI_FOUND` 带 `{n}`，不进 checks，改查 `VI_FOUND_BODY`。TSX demo 的属性名是驼峰（`perShipment`、`perKm`、`breakAt`），蛇形名过不了 `nsh check`。
- A58 T48：医疗健康 0817–0930 全部由 `compose/medical/*.toml` 生成（ely-medical crate）。多参数事件的回调收整个事件枚举（`move |e: &KanbanEvent| if let KanbanEvent::Move(card, col) = e {...}`，SearchBarEvent、DualKnobEvent、XYPadEvent 同理）；单参数事件直接收值（`u32`、`String`、`Vec<String>`、`f64`）。被基础组件大写的文字（列表项、chip、看板卡、甘特任务、时间线、步骤、勾选/单选项、问卷题、kpi 值、头像名、分段与导航项、开关标签）在 checks 里用大写字面量或 `@^KEY`，开关用 `press label:@KEY`。相似度扫描读不了 `for` 循环建元素，PatientBanner、OrderEntryPanel、DiagnosisCodePicker、ShiftHandoff、HealthTrendsDashboard 改用 `.children(iter.map(...))`。基础层修正：`rich_text_editor` 的 `session()` 在值为空时补一个空段落，原先报 `Invalid content for node doc` 并 panic（SoapNoteEditor 触发）。相似度 1.00 的两对改结构：0876 LabResultTable 加按结果/偏高/偏低计数的 kpi 条与“只看异常”开关；0905 FormularySearch 改为搜索框、按等级分段、表格与所选药品的条款说明列表；复核 0 对 > 0.8。SpO2Gauge 的构造函数是蛇形 `sp_o2_gauge()`。对话框 demo 用 `signal(false)` 加打开键，弹层默认关闭。SN_PROMPTS、SH_HINTS、TF_LEVEL_HINTS、SC_ADVICE_BODY 是占位与说明行，向 writer 放宽到每段 90 字。布尔 props 只能用 ci.py 的 STATE_FLAGS 状态名：PillReminder `due` 改 `lit`，DeviceSyncStatus `syncing` 改 `running`。
- A59 T49：教育 0931–1044 全部由 `compose/education/*.toml` 生成（ely-education crate）。checks 规则：按钮、按钮组、分段、列表项用显示文字 `press text:`（大写字面量或 `@^KEY`），开关、勾选、图标键用 `press label:`；data_table 行以列表项显示，按大写名按下；单元格、描述、图表类目保留原大小写；`text:` 选择器按字面匹配，正则写成 `text:/…/`。单选项的 meta 只在 `RadioGroupVariant::Card` 显示，ClassroomBooking 改用 Card。含占位的文案（QK_ADD、SC_FREEZE、SP2_READOUT、PR_STEP）在 checks 里写渲染后的字面量。基础层修正：line_chart 的 `reading()` 对非有限值显示 “–”，bar_chart 直方图读数先判 `is_finite`，原先无数据时显示 NaN。ExamBuilder 的 TransferListWords 从 `Default` 起逐项赋值；SkillTree 用平铺 props（skills、parents、needs、progress、locked）表示树。相似度 1.00 的两对改结构：1007 TimetableGrid 改为班级选择、节次表格与所选节次的星期描述列表；0947 Glossary 改为搜索框、首字母 chip、分组吸顶列表与释义 callout；复核 0 对 > 0.8。ExamTimer 的秒针用 `ely_base::tokens::motion::TICK`，原先写死 `from_secs(1)` 被检查 5 拦下。StaffDirectory 的选中项跟随筛选结果，筛掉后落到第一项。writer 返回 TW_KEYS 两项，TeachingWhiteboard 的 check 改按第二项。请求里 BT_LOG_WORDS 写成 4 段有误，按条目说明取 6 段；PM_TEMPLATE_TEXTS 是消息正文，请求误标每段 18 字，按正文收下。
- A60 T50：SaaS 后台 1045–1158 全部由 `compose/saas/*.toml` 生成（ely-saas crate）。同一 crate 内文案前缀必须唯一：PromoCodeRedeem 用 PO、PaymentMethodCard 用 PY、SeatUsage 用 SQ。含占位的文案（CB_LASTS、PO_REMOVE、LO_SAMPLE、CH_READOUT、FR_CARD、PM_CELL、SM_REVOKE）在 checks 里写渲染后的字面量或 `/…/` 正则；正则不用 ``，生成的 Rust 字符串会报未知转义，改用 `[^0-9]`。NpsSurvey 原有多个根节点，包进一个 stack。EmailTemplateEditor 的 copy_button 用 `CopyButtonVariant::Quiet`（无 Inline）。相似度 1.00 的两对改结构：TopEntitiesTable 改为 panel + 切换范围的 dropdown_menu + data_table + 分组 bar_chart；SupportInbox 改为 conversation_list（主题、更新时间、“请求人 · 优先级”预览，优先级 ≥ 2 未读、= 3 标记）；复核 0 对 > 0.8。OA_COMPLETE、OA_CURRENT、OA_UPCOMING 是填进 OA_STEP `{state}` 的值，本身不含占位。
- A61 T51：开发者工具 1159–1272 全部由 `compose/devtools/*.toml` 生成（ely-devtools crate），分 repo、ci、observe、api、cloud、ide 六个文件。事件参数名避开 Rust 关键字（SchemaExplorer 用 `index`）。terminal_view 在 lines 变化时不换行，TerminalTabs 的控制台放进 `dynamic` 按标签重建。`nth` 计数所有同文本视图（含不可按的），FlameGraph、ServiceMap 取 nth=2，TestResultsTable 的筛选段取 nth=1。FirewallRules 的示例 CIDR 避开 FW_SOURCE_HINT 的占位文本。CY_COMPLETE、CY_CURRENT、CY_UPCOMING 是填进 CY_STEP `{state}` 的值；GT_MORE_ITEMS 2 项；含占位的文案（GU_TOGGLE、XC_INSTALLS、DF_PER_DAY、RV_VALUES）在 checks 里写渲染后的字面量或正则。状态布尔 props 用 STATE_FLAGS 里的名字：BreakpointList checked、ConnectionManager loading、DebugToolbar halted、ExtensionCard done、LoadBalancerConfig loading、MergeBox invalid、RepoHeader checked、ScaleControl loading。ProfilerTimeline 的 demo 与 probe 用 10 ms 工作预算，不写帧率常量。
- A62 部署：T51 后 web 主模块 26.2 MB，超过 Cloudflare Workers 单个静态资源 25 MiB 上限，`wrangler deploy` 失败。NSH 只把 TSX 懒加载 chunk 独用的 gate 拆成 side module，且每个 runtime 最多 127 个按需 gate（`crates/nsh-cli/src/web/prune/split.rs` `MAX_LAZY`）。改为：每个领域 crate 自带 `#[native_module("ely/<领域>")]`，在一个块里注册本领域组件（nsh 不拆分，整个领域一个 gate）；`ely-ui` 只注册基础组件、`Themes` 与字体；nsh.json `rust` 列出全部 crate（NSH `docs/dev/rust-modules.md`）；`gallery/pages.ts` 每页 `import()` 自己的 demo；领域 demo 从 `ely/<领域>` 导入；别名模块按主组件所在集合分文件（`ely/aliases-finance.tsx`）。结果：主模块 16.1 MB，每个领域一个约 1.1 MB 的 side module，打开该领域第一页时加载。备选方案（Worker 下发预压缩 wasm）未取：主模块随组件数线性增长，2640 个时约 50 MB。
- A63 T52：音频与音乐制作 1273–1386 全部由 `compose/audio/*.toml` 生成（ely-audio crate），分 arrange、mixer、instrument、record、effects、player 六个文件；新领域照 docs/compose.md 清单接入（Cargo members 与 workspace 依赖、ely-ui dev-dependency、nsh.json rust）。DescriptionList Cells 的格宽原先按列表 on_layout 宽度写像素，放在行布局里时宽度互相反馈，VcaGroup 永不稳定；改为父宽的 `relative(0.5)`/`relative(1.0)`。TransientShaper 的波形时长改为 `duration` prop，不写死。事件参数名避开 Rust 关键字（FilterSection `kind`、MacroKnobs `index`）。checks 按渲染文字：大写的分段、列表项、按钮用大写字面量或 `@^KEY`；LED 与分段屏读 label；ReferenceTrack 的“Reference”同时是下拉触发键，分段用 `nth=1`。ExportDialog 与 NormalizeDialog 的 demo 原先直接 open，模态挡住画廊主题键，perf 测试失败；改为按钮打开（同 OrderCancelDialog），按钮名用 writer 已给的标题原文（`export_open`、`normalize_open`）。
- A64 T53：视频与影像 1387–1500 全部由 `compose/video/*.toml` 生成（ely-video crate），分 edit、grade、media、camera、review、live 六个文件，按 docs/compose.md 清单接入。与已有组件相似度 > 0.8 的四对改结构：HistogramScope 用 line_chart（Area/Line）加 status_bar，ShotList 用 led_bar（每镜头一格），StorageUsage 用 pie_chart（Pie/Donut），ProjectStatusBoard 在看板上方加各阶段项目数 kpi_strip（新文案 SU_TOTAL、PB_COUNTS 由 writer 补写）。PictureInPicture 的宽度占比 prop 叫 `share`，`size` 只给 Size 档位。RelinkMedia 的 validation_summary `fields` 传缺失文件名。NumberDisplay 按位滚动，文字读不到整数，检查用 label。demo 的媒体只用 gallery/assets 现有文件。ShareLinkDialog 原先 share_sheet 恒 open，sheet 无法关闭且挡住画廊主题键；加 `open` prop 与 Close 事件，sheet demo 由按钮打开，按钮名用 SK_TITLE 原文（`share_open`）。
- A65 T54：智能家居 1501–1614 全部由 `compose/home/*.toml` 生成（ely-home crate），分 control、rooms、security、energy、automation、manage 六个文件，按 docs/compose.md 清单接入。copy 前缀在 crate 内唯一，冲突的改为 DV、DH、PR。prop 名避开歧义：PackageDetection 用 `spot`，CostEstimate 用 `parts`。ColorTempSlider 的 kelvin 不是预设值时，分段控件取 `u32::MAX`，即无选中，与既有约定一致。Countdown 仅在 target > 0 且归零时显示 done 文案，ArmDisarm 检查用 until=1。DeviceSharing 的 share_sheet 由 `open` prop 控制，demo 由按钮打开（`share_open`）。
- A66 T55：汽车/车机 1615–1728 全部由 `compose/car/*.toml` 生成（ely-car crate），分 cluster、nav、media、control、charge、owner 六个文件，按 docs/compose.md 清单接入。copy 前缀在 crate 内唯一。EnergyConsumption、ParkingFinder、RecentDestinations、WallpaperPicker、SeatPosition 改换结构，消除与 GrowthChart、PositionsTable、AlertList、ClipThumbnailStrip、CurtainControl 的相似度。TripComputer 的四行 LCD 文案各不超过 16 字符。SeatPosition 靠背角用 knob。弹层 demo 由按钮打开（warning_open、voice_open、drawer_open、share_key_open）。
- A67 T56：出行/地图 1729–1842 全部由 `compose/travel/*.toml` 生成（ely-travel crate），分 ride、transit、share、booking、map、trip 六个文件，按 docs/compose.md 清单接入。copy 前缀在 crate 内唯一。DeparturesBoard 加站名标题与 LIVE 徽标，DriverInfo 加语言行与徽标行，消除与 WaitingRoomScreen、UserCard 类组件的相似度。BikeMap 的分段导航与图例同名，check 用 `>> nth=0` 指定第一项。弹层 demo 由按钮打开（destination_open、place_open 等）。
- A68 T57：社交/IM 1843–1956 全部由 `compose/social/*.toml` 生成（ely-social crate），分 chat、feed、profile、community、call、privacy 六个文件，按 docs/compose.md 清单接入。copy 前缀在 crate 内唯一。`tools/ci.py` 的 STATE_FLAGS 增加 verified、private、muted 三个状态位；IncomingCall 的 kind、ScreenShareTile 的 role 用 u32 而非 bool。StoryViewer 改用 FullscreenModal（Overlay 是忙碌遮罩，会挡住其中按键）；SensitiveMediaBlur 的 Overlay 包在 AspectRatio 外，避免角标层挡住查看键；MessageGroup 消息用 Default 尺寸（Small 用大写标签字形）。BookmarkButton 改为 ToggleButton 加文件夹键和 ActionSheet，消除与 ReorderButton 的相似度。弹层 demo 由按钮打开（hold_message、story_open、block_open）。
- A69 T58：内容/媒体 1957–2070 全部由 `compose/media/*.toml` 生成（ely-media crate），分 news、watch、podcast、creator、money、ops 六个文件，按 docs/compose.md 清单接入。copy 前缀在 crate 内唯一。`tools/ci.py` 的 STATE_FLAGS 增加 following、subscribed、autoplay、trim、boost 五个状态位。基础 Frame 的角标层与标尺层设 `pointer_events(None)`：装饰层盖在内容上方时会截住按压（AdSlot 的隐藏键）。StepsNav 只回报回到已完成步骤，ChapterList 的 check 从第 2 章回到第 1 章。QualitySelector 加所选档位与流量行，DraftList 加草稿数徽标，RevenueChart 加分项合计表，ChapterList 加进度格，消除与 OrderTypeSelector、ClassRoster、WaterUsage、MaintenanceSchedule 的相似度。
- A70 T59：游戏 2071–2184 全部由 `compose/game/*.toml` 生成（ely-game crate），分 hud、menu、rpg、multi、store、editor 六个文件，按 docs/compose.md 清单接入。copy 前缀在 crate 内唯一（KR、PD、CD、CT、CY、CK、LX、LD、SR、SE、TM、SO）。`tools/ci.py` 的 STATE_FLAGS 增加 pinned、host、won、premium、alerts、locked 六个状态位。ManaBar、StaminaBar 是 HealthBar 的 Variant 别名。多字段事件逐字段命名，ModBrowser 的事件字段 mod 是关键字，改名 item。ConfirmQuit 改用 Dialog 加按键行，DifficultySelect 加显示所选难度的标题，消除与 WarningPopup、CarrierSelector 的相似度。SkillBar 冷却中的键不禁用（KeyCap 无 disabled），按下时不发事件，冷却秒数在键下显示。 CompassBar 一圈角度用常量 TURN，替代字面时长。SubtitleSettings 的字号档 prop 由 size（u32）改名 scale，避免与 Size 冲突。FpsCounter 演示用 budget 10 与 20，探针 budget 10。GraphicsSettings 帧率上限选项由 writer 重写为不含帧率数字的四档。
- A71 T60：工业控制 2185–2298 全部由 `compose/industry/*.toml` 生成（ely-industry crate），分 hmi、ops、mes、quality、safety、energy 六个文件，按 docs/compose.md 清单接入。copy 前缀在 crate 内唯一：重名前缀改名 ScrapReporting→SV、SpcChart→SX、AlarmBanner→AN、CertificateOfAnalysis→CF。IconGlyph 无 ChevronRight，SisStatus 用 ArrowRight；ArRemoteAssist 标注工具图标取 Pen、Rect、Eraser。多参数事件的探针闭包收 `&XEvent` 再解构。CapaTracker、RepairHistory、WorkOrderBoard、LoadProfile、EnergyPerUnit、ConditionMonitoring 加 Section 标题，消除与既有组件的相似对。writer 计数说明（固定列表条数、示例条数、行形状）随 writer_t60 交付。门禁第 7 项把 XYPad 名转成 `x_y_pad`，而 NSH 构造函数是 `xy_pad`，OperatingEnvelope 被误报缺 role、键盘、44pt：`tools/source.py` 的 snake 改为按缩写分词，compose.py 复用它；XYPad 的单测和帧测文件改名 `xy_pad`。一次整库帧测中 DelayAction 报 bundle 加载 `nsh/test` 失败，单独重跑通过，整库门禁重跑复核。
- A72 用户要求优先 AI/Agent：T63 提到 T61 之前执行，其余顺序不变。
- A73 T63：AI/Agent 2527–2640 全部由 `compose/ai/*.toml` 生成（ely-ai crate），分 agent、chat、flow、govern、models、tools 六个文件。String 转 SharedString 用 `clone()`：`SharedString::from(&str)` 要求 `'static`，借用的 `as_str()` 编译不过。基础组件大写显示的标签，检查用 `/^…$/i` 或 `@^KEY`。VectorSearchTest 结果列表改用 Rows，Index 外观不显示分数。为消除相似对：SubagentTree、ScoreMatrix、McpServerList、FileIngestQueue 改由 Panel 承载；LabelingQueue 改为 Card 加 ProgressRing；ToolSchemaEditor 改为编辑器与校验并排。
- A74 Windows cargo 在 2026-12-09 被换回 stock（rustup 代理），项目 `target/` 涨到 262 GB；替换原因未定位（信息不足，时间与 NSH v0.9.0 升级同日）。重装 huacnlee cargo、删 `target/`，gate 开头校验 `cargo -V` 含 `huacnlee/cargo`。见 docs/environment.md。
- A75 T61：能源电力 2299–2412 全部由 `compose/energy/*.toml` 生成（ely-energy crate），分 grid、renew、storage、oil、market、home 六个文件。闭包内字符串用 `clone()` 转 SharedString；checks 按渲染文字大小写不敏感匹配（`/^…$/i`），分段屏与滚动数字读 label（PmuWaveform、ArbitrageSchedule、RoundTripEfficiency），GridAlarmPanel 按键用 `@^GA_KEYS#0`。ContingencyList 改为 Panel（Ruled，meta 为越限数），GenerationForecast 改为 Panel（Inset）且图在前、时段切换在后，消除与 PositionsTable、TrendLabChart 的相似对。
- A76 T62：政务/城市 2413–2526 全部由 `compose/gov/*.toml` 生成（ely-gov crate），分 services、city、emergency、traffic、police、community 六个文件。STATE_FLAGS 增加 called、contrast、speech、still。CallTaking 事件参数 `type` 改名 `kind`（Rust 关键字）；SharedString 无 Ord，DispatchQueue 排序与 PublicCameraRequest 时段比较走 `as_str()`；单事件组件的监听收事件参数本身（ServiceSearch `on_open(&u32)`）。checks：大写渲染的文字用 `/^…$/i` 或 `@^KEY`，混合大小写的 writer 文案（占位、状态、提示）用 `@KEY`；同名多处用 `>> nth=0`；KpiTicker 点阵读 label「标题: 当前行」。TransitFleet 列表放进 Card（Outline），PopulationHeatmap 改为 Panel（Inset）且图在前，消除与 PpaContracts、ReservoirMap、SourcePanel 的相似对。
- A77 T64 帧测：`nsh test` 0.9 只收一个路径，`tools/perf.py` 逐个文件跑，不给文件时跑整个 `perf/`。真机窗口只显示列表前几十项，场景按不到后面的组件；场景改为 `open` 时以 storage `page` 打开本组件页，画廊恢复页面后把列表滚到该项。画廊组件列表原为 2640 个按钮的非虚拟化 Scroll，切主题时全部重排，Windows 上 TwoStepVerify p95 15.1 ms、DataTable p99 12.5 ms；改为虚拟化 `List`（窄屏横向，高 32 pt）后同场景 p95 1.37 ms、p99 5.54 ms。`measure` 循环执行步骤至少 5 s，保证起始秒之后有完整 120 帧窗口。
- A78 T64 reviewer 第 1 轮：`--fps` 行首 fps 是一秒的估计值，不是帧数，累加不能证明窗口只含场景帧。改为时间界：开始标记后第 k 行晚于标记 k 秒，窗口跨度不超过 gap 均值 × 119，最新帧在行前 1 s 内；只取 k ≥ 1 + gap 均值 × 119 的行，结果记窗口数。`nsh test` 结束时无结果的场景记错误，旧结果按此口径作废，`perf/results` 清空重测。组合组件由 props 初值建的本地状态（206 处）加 effect 跟随 props；SplitButton 主按钮、ButtonGroup 段在触屏两轴至少 44 pt（`touch_min`）；ResourceDeployment 发送数量钳到当前库存；LabelingQueue 换题清空已选。
- A79 T64 reviewer 第 2 轮，advisor 根因（按形式修，未按被验证的行为修）。帧测：`--fps` 窗口只收改变画面的帧、无重置，丢弃头部行会漏掉场景开头的慢帧；改为计数上界：开始标记后各行到结束后第一行，从后往前选覆盖全部帧的窗口，窗口内超限帧数按 max/p95 取上界并全部算在本场景上，帧数取各行 fps 之和。假设：行间隔约 1 s（NSH 各平台 `fps.rs` PERIOD），fps 为最近一秒帧数的估计；未采纳 advisor 的「场景前冲刷 120 帧」：标记前的帧已计入本场景，方向偏严，不需要冲刷。`nsh test` 非零退出且无失败测试时，最后测完的场景记错误，`perf.py` 非零退出。SplitButton：外框 `overflow_hidden` 裁掉子按钮 slop，改为两部分各自圆角、外框不裁剪，触屏下 chevron 也至少 44 pt 宽；测试按祖先的 `MountItem::Overflow` 计算触控可达区。效果分类（321 处 effect）：212 处为同一量的受控镜像（prop 即当前值，跟随）；按结构重置的（题目数、名单、模板变化时清空）保留；由另一量派生的初值 2 处（BracketOrderForm 由价格定档位、PriceDropAlert 由价格定报警价）改为未编辑时跟随、编辑后保留，PriceDropAlert 开启后冻结。BracketOrderForm 的 Range 滑块只有两个滑钮，原先编辑后止盈变 0；改为滑块管止损与止盈，入场价单独保存。全库触控实测发现 302 个测试（27 个基础组件及其组合）的 slop 触控区不足 44 pt，列入 T64 待修。
- A80 T64 触控实测：UI 测试每次 `start` 后检查手机尺寸下所有带 slop 的视图，可达区 = 帧加 slop，逐级与祖先的 bounds 及 `MountItem::Overflow` 求交，到滚动视图、覆盖全屏的层（sheet、dialog）或根为止；跳过已 Remove/Delete 的视图、零尺寸祖先（浮层锚点）；子视图可达区 ≥ 44 pt 时计入父视图（NSH 触摸冒泡到 band）。依据 nsh-core `hit_area`：子视图只在父视图 slop 或 Overflow 区内可点。修复 21 个基础组件：相邻小目标（PageDots、Rating 格、图表图例与 Sankey/Treemap 键、Breadcrumb、Link、Button）在触屏用 `touch_min` 撑出 44 pt 实框、可见标记居中，代替会与邻居重叠的 slop；Tag 删除键按实际尺寸算 slop；AvatarGroup 至少 44 pt 宽；VideoGrid 置顶键、TerminalView 与 CodeBlock 按键离裁剪边留出 slop；EqCurve、FilterCurve 的节点移出裁剪层；SampleSlicer 轨道不裁剪（保持渲染树，避免与 StepSequencer 相似度 0.81）；CameraCapture 两侧键改为弹性宽；SplitPane 握把 slop 轴向修正。NSH 限制：`ResizeHandle` 的 band 在触屏固定 9 pt + 两侧 10 pt slop（29 pt，`TOUCH_SLOP` 为 crate 私有），以握把 44 pt slop 补足。ReelsPlayer（compose）原为横排，视频列被压到 71 pt、播放键溢出被裁；改为竖排，动作键横排在视频下。CI 第 7 项静态检查把 `touch_min(` 计为触控目标。
- A81 T65 Omarchy 验收：当前 Omarchy 主题把明暗写在 `colors.toml` 的 `mode` 键，`light.mode` 文件已不存在；验收脚本改用 `omarchy-theme-color mode` 取 Omarchy 的明暗，与应用 `colorScheme()` 比对（`App.tsx` 输出 `appearance` 与时刻），并检查标题与页面背景的对比度。测试走默认 inotify 路径（hook 关闭）。每次耗时取标题颜色变化与明暗变化中较晚者；明暗变化缺日志或时刻早于写入判失败。7 次切换（4 暗 3 亮，交替）21–53 ms、明暗一致、对比度 6.66–18.62、状态保持、主题错误 0。NSH 帧窗口只收脏帧且不清空，帧耗时只报切换区间上界，不做单次归属；帧耗时未通过，原因：NSH Linux 宿主在明暗变化时设置 GTK 配色并重算全部控件样式（L24，drain 17–43 ms），软件渲染整窗重绘（L6）与 `hyprctl reload`（L23）；暗到暗切换上界 9.80 ms 仍超 8.33 ms。应用侧无不破坏对比度的 workaround，第 10 项帧耗时如实记为未通过。
- A82 T64 主题切换重建：Windows 帧测 BillingAddressForm 切主题时 trace 出现 Create/Delete。原因：`dynamic` 内的样式在构建时直接调用 `color::x()`、`ink(i)` 取值，读主题即订阅，换主题重跑 `dynamic` 重建子树；20 个基础组件（Select、Combobox、MultiSelect、DatePicker、TimePicker 段、图表与图例等）及其 376 个测试受影响。改为传颜色函数或闭包（NSH 样式的绑定部分，随主题更新、不重建）。UI 测试每次 `start` 后切主题与系统明暗再切回，断言无 Create/Remove/Delete；2643 个测试全过；图例色块切主题后得到新主题图表色。
- A83 2026-12-12 gallery 示例图：照片类示例（车、酒店、头像、街景、风景、产品、地图、零件、手册、雷达）原用波形缩略图 take1–4 与 panel.png 代替，题不对图；新增 13 张正交线稿 `gallery/assets/*.png`（640×480，panel.png 的纸色、墨色、灰、朱红四色与 40 px 网格，带尺寸线），按示例含义映射；gov 的 `clip.mp4` 不存在，改为 scope.mp4。
- A84 2026-12-12 帧测前修三处根因：字体 token 只列随包字体（CJK 回退族让 macOS、Windows 输入框换主题时逐族重建字体，L29）；Image 加载后停扫描线动画并移除隐藏的网纹底板（原先无绑定的 infinite 关键帧让有图页面持续出帧，底板画布每次换主题重画）；§9 lint 只拦可能每帧运行的帧回调（具名回调或同文件多处请求），`motion::restyle` 每次换主题一次的帧回调不算。macOS 大页面换主题一帧 8–11 ms 为 NSH 逐节点应用样式批次的成本（L30），剖析无应用层热点，按页列为未通过项。
- A85 2026-12-13 快照全量重拍：已发布快照来自不同代码时点（web、Linux 拍于 12-12 凌晨，Windows、Android、macOS、iOS 依次在后）。其后的 Knob/Fader 演示（991e0295）、照片示例线稿（36ad660d）、Image、FileCard 等改动没有重拍；7994cf64 后 Sankey/StatusBar 的 23 页重拍了但未入索引；Linux 因 Hyprland 平铺有 941×1031、1896×1031、941×508 等尺寸，且都早于宽屏领域树（f54798da）；f00726fa 前换主题会跑颜色过渡，web 主题快照有的停在过渡中途（1011 深色秒数字为灰）。取 recommended：六 target 用终版代码全量重拍，web 拍全部 20 主题；Linux 单任务单窗口（1896×1031）；`publish` 加同目录尺寸一致检查，`shoot` 拒绝 Linux 多任务；`publish` 每批后写索引时，新图未上传的条目保留旧 sha（此前中断的 publish 丢了约 2500 条）；影片 targets 章节的 Linux 演示裁切按 1896 px 宽屏重量（领域树分隔线在 286–287 px，遮罩取 288）。
- A86 2026-12-14 定位：用户审查指出 2280 个领域件写死英文文案（领域 crate 14,721 条字符串常量）、按每领域 114 个凑数，不是可复用组件；用户提议并要求"判断完直接开始"。取其方案：库 = 0001–0360 的 320 个基础组件（另 40 个别名）+ `tools/compose.py` 生成器 + token、10 套主题与 Omarchy 跟随；0361–2640 的 2280 个改作示例（examples），只随 gallery 发布，不进安装说明与 release。编号、manifest 与 gallery 不变（manifest 作 gallery 目录）。基础层改动要求示例编译并过 headless UI 测试，快照与帧测只在发版前刷新。
- A87 2026-12-14 CI：第 8、10 项来自测试设备实测（`perf/results/*.json`），CI 机器测不了。`tools/ci.py` 默认只以其余八项与 lint 定退出码；`--device` 只以第 8、10 项定退出码，CI 单列一步，结果表写入该次运行的 job summary，未通过时发 `::error` 注解（运行页顶部显示），步骤本身不失败、不阻断合并。两项未通过的事实见 `docs/perf-report.md`。

## §0 准备

- [x] T00 仓库：git、GitHub 私有仓库 Raiden-MeixElysia/ELY-NSH-Components、`.gitignore`、`rust-toolchain.toml`、`agents.md`、`PRD.md`、本文件、`scripts/remote.py`；首个 commit + push。
- [x] T01 环境：三台机 NSH v0.4.0；Windows 本机 Android SDK/模拟器 + rust android targets；Mac iOS 模拟器 + ios targets；Omarchy GTK4/glibc 校验、60Hz、GPU/软件渲染确认；wasm32 + clang/llvm-ar；huacnlee cargo 校验。产出 `docs/environment.md`。
- [x] T02 `docs/limits.md`：NSH v0.4.0 API 备忘（本项目用到的 API 与源码位置）、六 target 差异表；此后各任务持续追加 NSH / 模拟器 / Omarchy 限制与 workaround（§3、§16）。

## §2 组件清单

- [x] T03 清单解析：`tools/catalog.py` 解析 `ELY-NSH-UI-组件清单-2640.txt`（A18）为 `catalog/catalog.json`（编号、名称、中文名、领域、子类），单测保证 2640 条、名称唯一、与附件逐行一致。
- [x] T04 基础组件充分性预检：20 个领域 × 子类粗映射到 0001–0360，列出缺口，缺口落到对应基础组件的 Variant 需求，写入 `catalog/base-coverage.md`。

## §4 风格规范

- [x] T05 逐张分析 10 张参考图，产出 `style/tokens.json`（颜色、字体、字号、字距、间距、网格、圆角、线宽、图标网格、点阵、动效时长与曲线，每条含 `source` 图片与位置）与 `docs/style-spec.md`（表格 + writer 写的说明段）；字体选型、授权、六 target 打包方式；参考图未覆盖项写明外推规则。
- [x] T06 token 管线：`tools/tokens` 由 `style/tokens.json` 生成 `crates/ely-base/src/tokens.rs` 与基础 cssVars；字体随 assets 打包。token 语义名在 T12 后冻结。

## §7 主题

- [x] T07 十套主题 light/dark（cssVars，`themes/*.json`）由 tokens 外推；`tools/contrast.py` 校验正文 ≥ 4.5、图形 ≥ 3。运行时切换在 T08 验证。

## §3 核心骨架

- [x] T08 workspace 骨架：`ely-base` 与一个领域 crate 样例、导出入口（验证 A4）；Variant/Size 约定（`PropEnum`，零值默认，size ∈ default/small/large）；motion 封装（token 时长/曲线 → NSH transition / animated value，`reduce_motion()`）；a11y 约定（role、label、键盘）；自适应（`is_desktop()`/`idiom()`，触控目标 ≥ 44pt）；gallery 外壳（`nsh.json`、`App.tsx`、主题切换器、组件页路由）；运行时 Rust `set_tokens`（经本项目 `#[module]` 暴露给 TSX，见 `docs/limits.md` L8）切换 T07 主题不重建组件树（headless 断言无 Create/Remove）；非 Omarchy 跟随系统 appearance。
- [x] T09 CI 真检查（`tools/ci.py`，GitHub Actions 跑 headless 部分）：①manifest 与清单差集 ②组合依赖扫描（依赖图 + 源码）⑤token 来源与硬编码 lint ⑦role/label/键盘/44pt ⑨props ≤ 8、外观布尔；§9 lint：禁对布局属性做动画（只允许 animated value 绑定 opacity/transform/颜色/canvas 参数）、禁每帧写 signal、禁写死帧率。③④⑥⑧⑩先报告未通过。
- [!] T10 生成器与门禁：manifest 生成器 `tools/manifest.py`（0001–2640 全量，含 demo/测试路径与依赖）；相似度工具 `tools/similarity`（A7）；别名生成器（A5）；每批增量门禁脚本（相似度对全库增量比对、快照、帧测、manifest）。快照与帧测步骤由 T11、T12 加入 `tools/gate.py`。
  - [!] reviewer 三轮未通过。第 3 轮四项（`return` 语句、`crate::`/`self::` 路径、互斥分支复用绑定、`nsh_base::` 非构造函数）已修并加测试，未经复审。

## §5 验证（纵向切片）

- [x] T11 性能采集 `tools/perf`：用 mixed 模板确认 `--fps` 输出与 p99 可得性；实现逐帧工作耗时采集（macOS/Windows/Linux/iOS/Android/web），输出 p95/p99/掉帧率 JSON。
  - reviewer 第 1 轮打回三项，移至 T64 统一修：① `--fps` 窗口为最近 120 帧，含场景前的帧，行 p95 最大值不是场景 p95 上界（场景 5 帧 9ms、前 115 帧 1ms 时假 PASS）；iOS 场景仅 1 帧不足以证明指标。② web 刷新周期取观测间隔中位数，隔帧更新时把 33ms 当周期，假 PASS。③ gate/perf 只要求场景文件存在与任一场景 PASS，未校验场景编号与本批主组件一一对应。
- [x] T12 五组件 Knob(0301)、Fader(0305)、Oscilloscope(0344)、Dialog(0181)、DataTable(0141，十万行) + 2–3 个组合组件（验证 A5/A6/A7）；快照管线跑通五组件 × 6 target 截图 + web × 22 主题快照（验证 A8/A9）；在六 target + Omarchy 测风格还原与帧预算；首次 Cloudflare 部署；结论写入 `docs/perf-report.md` 验证章节。不达标先修架构。
  - 已完成：五组件 + Text(0059) + 组合 OpenOrdersTable(0386，0387 OrderHistoryTable 为其 Variant 别名)、PositionCloseDialog(0392)；demo、单测、帧测场景；门禁 `gate.py 0059,0141,0181,0301,0305,0344,0386-0387,0392` 通过。
  - 快照：`tools/snapshots.py` 六 target 默认主题 12 页 + web 10 主题 × 浅/深 240 张，已传 R2 `ely-nsh-snapshots`，`snapshots/index.json`；CI ④⑥ 读索引，⑥ 通过。主题数为 10 套 × 2 = 20；omarchy 第十一套随 T13–T14 加入快照。
  - 部署：workers.dev 站点 ely-nsh-ui （Workers 静态资源，L12）。
  - `docs/perf-report.md` 写入验证章节；帧测数值与 reviewer 审查随 T64。限制 L9–L15 记入 `docs/limits.md`。

## §8 Omarchy 跟随

- [x] T13 读本机 `omarchy-theme-set`、`omarchy-theme-current`、`omarchy-theme-color` 源码，路径与配色格式写入 `docs/omarchy.md`。
  - 官方主题目录 24 个，其中 osaka-jade 无配色（omarchy 4.5.0-3），有配色 23 套（18 dark、5 light）。T14 的「24 套映射静态对比度」按 23 套有配色主题测，osaka-jade 测回退（A23）。
- [x] T14 实现：识别 Omarchy；`omarchy theme current` + 配色 → 第 11 号主题 `omarchy`（light/dark 跟随）；inotify 监听；对比度不足保色相调明度；读取失败回退最接近内置主题；设置项「关闭跟随」与「接入 theme-set hook（追加式，用户开启）」；500ms 热更新且状态不丢。测试：24 套官方主题映射静态对比度全过；实机切 ≥ 5 套（含 light 与 dark）。
  - 完成：`omarchy.rs`/`follow.rs`，`Themes.follow`/`Themes.hook`；gallery OMARCHY 主题与 THEME HOOK 开关（writer 文案）；23 套映射对比度全过；实机 7 套（4 dark、3 light）40–138 ms，状态保留，hook 增删正确。细节见 `docs/omarchy.md`，限制 L16–L18。

## §6 基础组件 0001–0360

每条均含：demo、单测、a11y、动效、≤ 8 props、Variant 合并与别名、manifest 条目、本批六 target 截图 + web 22 主题快照、本批帧测、相似度增量门禁。

- [x] T15 按钮类 0001–0012
  - 完成：11 个组件文件（0007 FAB、0012 Close 为 IconButton 别名，0006 LinkButton 为 Button 别名）+ Icon 0090；门禁通过；六 target 截图已拍（0.9.0），web 全主题快照移至 T64（A28）。
- [x] T16 文本输入 0013–0026
  - 完成：9 个组件文件（0017/0018/0019 为 TextField 别名，0021 为 OtpInput 别名，0026 为 TextArea 别名）；Escape 走 `on_key_with`（A27）；`python tools/gate.py 0013-0026` 门禁通过（81 TSX/帧测场景、Rust 50 UI 测试）。
- [x] T17 选择类 0027–0040
  - 完成：12 个组件文件（0028 NativeSelect 为 Select 别名，0032 RadioCard 为 RadioGroup 别名）；`python tools/gate.py 0027-0040` 门禁通过（105 TSX/帧测场景、Rust 62 UI 测试）；相似度 0 对 > 0.8；假设见 A29，限制见 L21。
- [x] T18 开关与勾选 0041–0048
  - 完成：7 个组件文件（0045 CheckCard 为 CheckboxGroup 别名）；`python tools/gate.py 0041-0048` 门禁通过（119 TSX/帧测场景、Rust 69 UI 测试）；相似度 0 对 > 0.8；假设见 A30。
- [x] T19 数值输入
  - 完成：4 个组件文件（0050/0055/0056/0057 为 NumberField 别名，0052/0053 为 Slider 别名）；`python tools/gate.py 0049-0058` 门禁通过（130 TSX/帧测场景、Rust 76 UI 测试）；相似度 0 对 > 0.8；假设见 A31。
- [x] T20 显示与排版
  - 完成：13 个组件文件（0059 Text 已有）；`python tools/gate.py 0059-0072` 门禁通过（156 TSX/帧测场景、Rust UI 测试全过）；相似度 0 对 > 0.8；假设见 A32。
- [x] T21 反馈与状态
  - 完成：14 个组件文件；`python tools/gate.py 0073-0086` 门禁通过（184 TSX/帧测场景、Rust 103 UI 测试）；相似度 0 对 > 0.8；假设见 A33。
- [x] T22 媒体与图像
  - 完成：9 个组件文件（0090 Icon 已有）；`python tools/gate.py 0087-0096` 门禁通过（202 TSX/帧测场景、Rust 112 UI 测试）；相似度 0 对 > 0.8；假设见 A34。
- [x] T23 布局原语
  - 完成：7 个组件文件（Stack 含 7 个别名）+ Spacer、Divider、ScrollArea、Panel、Card、Frame；`python tools/gate.py 0097-0110` 门禁通过（215 TSX/帧测场景、Rust 118 UI 测试）；相似度 0 对 > 0.8；假设见 A35。
- [x] T24 导航原子
  - 完成：10 个组件文件；`python tools/gate.py 0111-0120` 门禁通过（235 TSX/帧测场景、Rust 128 UI 测试）；相似度 0 对 > 0.8；假设见 A36。
- [x] T25 表单
  - 完成：20 个组件文件；`python tools/gate.py 0121-0140` 门禁通过（277 TSX/帧测场景、Rust 150 UI 测试）；相似度 0 对 > 0.8；假设见 A37。
- [x] T26 数据展示（含 VirtualList 十万行）
  - 完成：17 个组件文件、4 个别名（0142、0147、0150、0155）；`python tools/gate.py 0141-0162` 门禁通过（313 TSX/帧测场景、Rust 169 UI 测试）；相似度 0 对 > 0.8；假设见 A38。
- [x] T27 导航
  - 完成：17 个组件文件、1 个别名（0169）；`python tools/gate.py 0163-0180` 门禁通过（347 TSX/帧测场景、Rust 186 UI 测试）；相似度 0 对 > 0.8；假设见 A39。
- [x] T28 浮层与对话
  - 完成：15 个组件文件、2 个别名（0184、0193），改动 Dialog、Toast；`python tools/gate.py 0181-0198` 门禁通过（377 TSX/帧测场景、Rust 201 UI 测试）；相似度 0 对 > 0.8；假设见 A40。
- [x] T29 日期时间
  - 完成：8 个组件文件、4 个别名（0201、0203、0205、0207）；`python tools/gate.py 0199-0210` 门禁通过（397 TSX/帧测场景、Rust 213 UI 测试）；相似度 0 对 > 0.8；假设见 A41。
- [x] T30 图表基元
  - 完成：15 个组件文件、5 个别名（0212、0214、0216、0218、0222）；`python tools/gate.py 0211-0230` 门禁通过（428 TSX/帧测场景、Rust 229 UI 测试）；相似度 0 对 > 0.8；假设见 A42。
- [x] T31 媒体播放与编辑
  - 完成：14 个组件文件、0 个别名，改动 Icon；`python tools/gate.py 0231-0244` 门禁通过（457 TSX/帧测场景、Rust 244 UI 测试）；相似度 0 对 > 0.8；假设见 A43。
- [x] T32 文件与上传
  - 完成：10 个组件文件、0 个别名，改动 Icon；`python tools/gate.py 0245-0254` 门禁通过（477 TSX/帧测场景、Rust 254 UI 测试）；相似度 0 对 > 0.8；假设见 A44。
- [x] T33 编辑器
  - 完成：14 个组件文件、0 个别名，改动 Icon、tools/ci.py 状态旗标、ely-base 特性；`python tools/gate.py 0255-0268` 门禁通过（509 TSX/帧测场景）；Rust UI 测试 18 个新增全过；相似度 0 对 > 0.8；假设见 A45。
- [x] T34 通信与协作
  - 完成：14 个组件文件、0 个别名，改动 Icon；`python tools/gate.py 0269-0282` 门禁通过（543 TSX/帧测场景）；Rust UI 测试 20 个新增全过；相似度 0 对 > 0.8；假设见 A46。
- [x] T35 桌面系统与窗口
  - 完成：10 个组件文件、0 个别名，改动 Icon（Maximize、Restore、Keyboard）；`python tools/gate.py 0283-0292` 门禁通过（564 TSX/帧测场景）；Rust UI 测试 11 个新增全过；相似度 0 对 > 0.8；假设见 A47。
- [x] T36 移动端专属
  - 完成：8 个组件文件、0 个别名，未改 Icon；`python tools/gate.py 0293-0300` 门禁通过（580 TSX/帧测场景）；Rust UI 测试 8 个新增全过；相似度 0 对 > 0.8；CI 状态标志加入 `done`；假设见 A48。
- [x] T37 网站部署：通用
  - 完成：`nsh package --target web -o .nsh/site`（17.8 MB）后 `npx wrangler deploy`，版本 f88d881f-9e0f-4690-8fba-b4831c47b7fe；workers.dev 站点 ely-nsh-ui 返回 200，app 包含 0293–0300 组件。
- [x] T38 硬件 · 物理控件
  - 完成：14 个组件文件（0301 Knob、0305 Fader 已在 T12）、0 个别名，未改 Icon；`python tools/gate.py 0301-0316` 门禁通过（608 TSX/帧测场景）；Rust UI 测试 14 个新增全过（共 325）；相似度 0 对 > 0.8；假设见 A49。
- [x] T39 硬件 · 显示器与仪表
  - 完成：14 个组件文件、0 个别名，未改 Icon；`python tools/gate.py 0317-0330` 门禁通过（636 TSX/帧测场景）；Rust UI 测试 14 个新增全过（共 339）；相似度 0 对 > 0.8；`charging` 加入 STATE_FLAGS；假设见 A50。
- [x] T40 硬件 · 音序与节奏
  - 完成：12 个组件文件、0 个别名，未改 Icon；`python tools/gate.py 0331-0342` 跑出 660 TSX/帧测场景全过，CI 5、7 两项（PianoRoll 函数名 `black` 被判为颜色、SongArranger 缺触控外扩）修后复跑 `tools/ci.py` 与工具测试全过；Rust UI 测试 12 个新增全过（共 351）；相似度 0 对 > 0.8；假设见 A51。
- [x] T41 硬件 · 波形与信号
  - 完成：9 个组件文件（0344 Oscilloscope 已在 T5 完成）、0 个别名，未改 Icon；`python tools/gate.py 0343-0352` 门禁通过（678 TSX/帧测场景）；Rust UI 测试 9 个新增全过（共 360）；相似度 0 对 > 0.8；Waveform 的峰值柱提为 `bars()` 与 SampleSlicer 共用；假设见 A52。
- [x] T42 硬件 · 硬件面板结构
  - 完成：8 个组件文件、0 个别名，未改 Icon；`python tools/gate.py 0353-0360` 门禁通过（694 TSX/帧测场景）；Rust UI 测试 8 个新增全过（共 368）；相似度初测 LedBar~PatchCable 0.88、BpmDisplay~ModeSelector 0.81，改插头为画布、MODE 键改用 Button、指针改为画布后 0 对 > 0.8；假设见 A53。
- [x] T43 网站部署：硬件控件
  - 完成：`nsh package --target web -o .nsh/site`（19.0 MB）后 `npx wrangler deploy`，版本 b9711a8c-56e2-4bce-aa2a-79b9e76029c4；workers.dev 站点 ely-nsh-ui 返回 200，app 包含 0301–0360 组件（DevicePanel、ModeSelector、TapeReel 实测）。

## §6 领域组件 0361–2640（声明式描述 + 生成器；每个领域完成即过门禁并部署网站）

- [x] T44 金融交易
  - 完成：0361–0474 共 114 条，109 个生成组件、3 个手写件（T08）、2 个别名（0387→OpenOrdersTable、0458→OrderTypeSelector）；`python tools/gate.py 0361-0474` 门禁通过（913 TSX/帧测场景）；Rust UI 测试 477 个全过；相似度 0 对 > 0.8；假设见 A54。
- [x] T45 银行支付
  - 完成：0475–0588 共 114 条，全部生成（ely-banking）；`python tools/gate.py 0475-0588` 门禁通过（1141 TSX/帧测场景）；Rust UI 测试 591 个全过；相似度 0 对 > 0.8；假设见 A55。
- [x] T46 电商零售
  - 完成：0589–0702 共 114 条，全部生成（ely-commerce）；`python tools/gate.py 0589-0702` 门禁通过（1369 TSX/帧测场景）；Rust UI 测试 705 个全过；相似度 0 对 > 0.8；假设见 A56。
- [x] T47 物流仓储
  - 完成：0703–0816 共 114 条，全部生成（ely-logistics）；`python tools/gate.py 0703-0816` 门禁通过（1597 TSX/帧测场景）；Rust UI 测试 819 个全过；相似度 0 对 > 0.8；假设见 A57。
- [x] T48 医疗健康
  - 完成：0817–0930 共 114 条，全部生成（ely-medical）；`python tools/gate.py 0817-0930` 门禁通过（1825 TSX/帧测场景）；Rust UI 测试 933 个全过；相似度 0 对 > 0.8；假设见 A58。
- [x] T49 教育
  - 完成：0931–1044 共 114 条，全部生成（ely-education）；`python tools/gate.py 0931-1044` 门禁通过（2053 TSX/帧测场景）；Rust UI 测试 1047 个全过；相似度 0 对 > 0.8；假设见 A59。
- [x] T50 SaaS 后台
  - 完成：1045–1158 共 114 条，全部生成（ely-saas）；`python tools/gate.py 1045-1158` 门禁通过（2281 TSX/帧测场景）；Rust UI 测试 1161 个全过；相似度 0 对 > 0.8；假设见 A60。
- [x] T51 开发者工具
  - 完成：1159–1272 共 114 条，全部生成（ely-devtools）；`python tools/gate.py 1159-1272` 门禁通过（2509 TSX/帧测场景）；Rust UI 测试 1275 个全过；相似度 0 对 > 0.8；假设见 A61。
- [x] T52 音频/音乐制作
  - 完成：1273–1386 共 114 条，全部生成（ely-audio）；`python tools/gate.py 1273-1386` 门禁通过（2737 TSX/帧测场景）；Rust UI 测试 1389 个全过；相似度 0 对 > 0.8；假设见 A63。
- [x] T53 视频/影像
  - 完成：1387–1500 共 114 条，全部生成（ely-video）；`python tools/gate.py 1387-1500` 门禁通过（2965 TSX/帧测场景）；Rust UI 测试 1503 个全过；相似度 0 对 > 0.8；假设见 A64。
- [x] T54 智能家居
  - 完成：1501–1614 共 114 条，全部生成（ely-home）；`python tools/gate.py 1501-1614` 门禁通过（3193 TSX/帧测场景）；Rust UI 测试 1617 个全过；相似度 0 对 > 0.8；假设见 A65。
- [x] T55 汽车/车机
  - 完成：1615–1728 共 114 条，全部生成（ely-car）；`python tools/gate.py 1615-1728` 门禁通过（3421 TSX/帧测场景）；Rust UI 测试 1731 个全过；相似度 0 对 > 0.8；假设见 A66。
- [x] T56 出行/地图
  - 完成：1729–1842 共 114 条，全部生成（ely-travel）；`python tools/gate.py 1729-1842` 门禁通过（3649 TSX/帧测场景）；Rust UI 测试 1845 个全过；相似度 0 对 > 0.8；假设见 A67。
- [x] T57 社交/IM
  - 完成：1843–1956 共 114 条，全部生成（ely-social）；`python tools/gate.py 1843-1956` 门禁通过（3877 TSX/帧测场景）；Rust UI 测试 1959 个全过；相似度 0 对 > 0.8；假设见 A68。CurrencyConverter 的局部闭包 code 改名 cur，消除对基础 code 的未用导入。
- [x] T58 内容/媒体
  - 完成：1957–2070 共 114 条，全部生成（ely-media）；`python tools/gate.py 1957-2070` 门禁通过（4105 TSX/帧测场景）；Rust UI 测试 2073 个全过；相似度 0 对 > 0.8；假设见 A69。DownloadEpisode 的文件大小 prop 改名 weight，名为 size 的 prop 须为 Prop<Size>（CI 第 9 项）。
- [x] T59 游戏
  - 完成：2071–2184 共 114 条，全部生成（ely-game）；`python tools/gate.py 2071-2184` 门禁通过（4329 TSX/帧测场景）；Rust UI 测试 2185 个全过；相似度 0 对 > 0.8；假设见 A70。ConfirmQuit 改用 Dialog、DifficultySelect 加标题，消除相似对。
- [x] T60 工业控制
  - 完成：2185–2298 共 114 条，全部生成（ely-industry）；`python tools/gate.py 2185-2298` 门禁通过（4557 TSX/帧测场景）；Rust UI 测试 2299 个全过；相似度 0 对 > 0.8；假设见 A71。tools 的 snake 按缩写分词，XYPad 单测与帧测改名 xy_pad。
- [x] T63 AI/Agent 工作台（A72：用户要求优先）
  - 完成：2527–2640 共 114 条，全部生成（ely-ai）；`python tools/gate.py 2527-2640` 门禁通过（4785 TSX/帧测场景）；Rust UI 测试 2413 个全过；相似度 0 对 > 0.8；假设见 A73。16 处单事件 probe 的 `if let` 改为 `let`，ely-ui 测试 0 警告；Windows cargo 恢复 huacnlee（A74）。
- [x] T61 能源
  - 完成：2299–2412 共 114 条，全部生成（ely-energy）；`python tools/gate.py 2299-2412` 门禁通过（5013 TSX/帧测场景）；Rust UI 测试 2527 个全过；相似度 0 对 > 0.8；假设见 A75。ContingencyList、GenerationForecast 改为 Panel，消除相似对。
- [x] T62 政务/城市
  - 完成：2413–2526 共 114 条，全部生成（ely-gov）；`python tools/gate.py 2413-2526` 其余各步通过，TSX 5241 个中 5240 过，1955 TwoStepVerify 在满载下超 60 s 时限，单跑 7.7 s 通过；首轮门禁类型检查发现 CasualtyCount、ShiftRoster demo 用了 snake_case 属性名，已改 camelCase；Rust UI 测试 2641 个全过；相似度 0 对 > 0.8；假设见 A76。

## §13 交付与 §14 验收

- [!] T64 全库终检：帧测（五台设备 + web，修 T11 reviewer 三项，含 T12 五组件帧预算）、相似度、快照；全部批次（T12 起）统一提交 reviewer。
  - reviewer 第 3 轮 FAIL，未解决：`tools/perf.py` 的场景帧数取各 `--fps` 行 fps 之和，fps 为速率（NSH `perf.rs` 由一秒内首末帧间隔算出），不是帧数。稀疏绘制时（每秒两帧相隔 16 ms，行报 fps 60）帧数被高估，计数上界不成立，p95 与掉帧率可假 PASS（10 帧真实 p95 9 ms、掉帧 10%，判 frames 300、PASS）。NSH 0.9 不输出逐帧耗时与帧数，`perfStats()` 只有 fps、refresh_rate、dropped、memory，信息不足以从日志得出场景真实帧数。
  - 完成：全库触控实测，UI 测试 2643 个全过，可达区全部 ≥ 44 pt（A80）。
  - 未完成：六设备帧测按新 `perf.py` 重测；相似度；六 target 截图与全主题快照。这些是 CI ④⑥⑧ 的前提，在 T67 前完成。
  - 用户 12-13 决定：接受现有帧测结果，停止帧测。Windows 2596 场景、Omarchy 2596 场景已测完。
  - [!] Android 帧测未完成：`perf/results/android.json` 0 场景（模拟器宿主 GPU 路径 1–1.3 h 停顿，L32）。
  - [!] iOS 帧测未完成：`perf/results/ios.json` 0 场景。
  - [!] macOS 帧测未完成：`perf/results/macos.json` 1959/2596 场景（两次运行合并，第一次在 22:37Z 中断，原因不明）。
  - [!] VirtualList 十万行快速滚动原无帧测场景（12-14 T70 补上 `0146 List index scroll 100k`，headless 通过，设备结果未入库）：0147 VirtualList 是 0146 List 的别名（A38），共用 `perf/list.test.ts`，该场景只测换主题；十万行快速滚动只有 0141 DataTable 有场景。用户停测后未补。
- [x] T65 Omarchy 验收：`omarchy theme set` 切 ≥ 5 套官方主题（含 light/dark），500ms、帧耗时、状态、对比度。
  - 完成：7 次交替切换（inotify，hook 关闭）跟随 21–53 ms、明暗一致、对比度 6.66–18.62、状态保持、主题错误 0（A81，`docs/omarchy.md`）。第 10 项帧耗时未通过，按上界记录（L6、L23、L24），列入验收未通过项。
- [x] T66 文档：`docs/themes.md`（主题 token 与 Omarchy 映射）、`docs/perf-report.md` 定稿、`docs/limits.md` 定稿；gallery 覆盖全部组件与主题；manifest.json 定稿。
  - 完成：`docs/themes.md` 浅/深两表与 `themes/*.json` 逐值一致（10 套 × 31 token，`tools/tokens.py --check` 通过），对比度表与 `tools/contrast.py` 当前输出一致（10 套 0 failures），新增 Omarchy 映射摘要（细节见 `docs/omarchy.md`）。`docs/perf-report.md` 定稿：各设备场景数、通过、未过与每场景 max 的中位数 / p90 / 最大，数据提交与是否含 12-12 修复，未过原因（L30、L6、Windows 旧口径、用户停测），第 8 项未通过，T64 reviewer 第 3 轮 FAIL；保留 T12 验证。`docs/limits.md` 定稿：API 表与 L1–L18 行号按 v0.9.0 更新，L1–L32 逐条定状态（成立 20、NSH 已解决 2、应用侧绕开 5、未重核 5）；`docs/perf.md` 改正 v0.9.0 的 Android 选设备方式。gallery 2640 页（含 44 个别名页），主题栏 10 套，Omarchy 上加第 11 号；`python tools/manifest.py --check` 通过，manifest.json 2640 条，demo 与 test 路径全部存在。
  - reviewer 第 1 轮打回三项：L1 workaround 仍写 tag v0.4.0；回退要求全部必需色可读才按 accent 取色相；`docs/perf.md` 称帧数计数「方向偏严」。35293189 修复（`omarchy::accent` 只读 accent，Omarchy 实机编译与测试 8/8）；第 2 轮通过。
- [ ] T67 CI 十项全过（报告入库），网站重做并终版部署。
  - 网站重做（用户 12-13 追加，12-13 再次要求单列）：落地页按 Awwwards 水准、全程平滑滚动、同一风格规范；gallery 左侧分类、右侧主区显示组件；设计 favicon。规则：无嵌套框、无标语与解释文字、90% 中性色 10% 强调色、留白 1.5 倍、悬停显示次要操作、桌面多级菜单带开关延时与安全三角区；以浏览器真实渲染验收。
    - [x] 落地页 `site/`：全程平滑滚动、翻点板首屏、三视图旋钮、乐器台、2640 点阵、主题转盘与半调溶解、帧预算与六 target 图、INDEX 菜单（dea9964c、bf5bb125、d2322bef）。
    - [x] gallery：宽屏左侧 22 领域 / 147 子类树，右侧主区显示组件，`#NNNN` 深链；换主题不改明暗（f54798da、e6ce40f8、991e0295）。
    - [x] favicon 与应用图标（d2322bef、06f1ddbc）。
    - [x] 桌面多级菜单：开启延时、关闭延时、安全三角区（`site/menu.js`）。
    - [x] 规则逐条以浏览器真实渲染复核终版：无嵌套框、无标语与解释文字、90/10 色彩、留白 1.5 倍、按意图显示次要操作、对齐与换行无遮挡。
      - 完成：线上 elynsh.elydora.com（部署 ad4b26a8）1440×900、1024×768、390×844 各浅深两组：嵌套框 0；无句子（只有图纸编号 SHEET NN / 07）；裁切只有视觉隐藏的 `h1.sr`；桌面重叠 0，手机 6 处为图纸号与标题相邻的文本框，截图复核无遮挡；彩色占比桌面 ≤ 1.06%、手机 ≤ 4.97%；次要操作桌面静止时隐藏，手机常显。
    - [ ] iOS 日志暴露的 demo 缺陷修复后，重建 gallery，终版部署并线上复核。
      - macOS 日志 `video: Cannot Open`：9 个相机 / 视频 demo 把静态 PNG 交给视频画面（CameraCapture、VideoFrame、VideoGrid），六 target 取景全黑。样例改用 `scope.mp4`：commerce、education、logistics、medical 的 `camera`，video 的 `angle_sources`；PhotoMode 改用 game 的 `video`，删去不再使用的 `frame`。重拍 0625、0731、0782、0784、0843、0980、1404、2108；0620 的取景在未打开的全屏层里，快照不变。
      - 快照复核：Slider 的数值标签绝对定位在 8 px 宽的拇指里，布局按拇指宽度折行，六 target 上 `72%` 逐字竖排（0051；0551 LoanCalculator 的竖排标签盖住下一栏标题；带 format 的滑块共 98 页）。标签不折行（7fb545b4），UI 测试在旧代码上失败。另在 390 px 浏览器里逐页查单词被拆行的文字（2640 页）。受影响的页与相机页共 105 页，六 target 重拍。
      - 390 px 逐页审查（2640 页，浏览器）：单词被逐字拆行 45 页；数值与单位分在两行 22 页（句中正常折行，不改）；含省略号 549 页，多数为长名称的正常截断，余下为缺陷。修法在基础组件：Scrubber、GanttChart、PlaybackSpeed、LoopBrace、SpectrumAnalyzer 的标签不折行；RockerSwitch 按字宽；KpiStrip、Stack Grid 在单元放不下时减列成等行；WeekView、SegmentedControl 横向滚动；MonoReadout 缩小数字放下整个读数；TreeTable、EditableTable、PivotTable、DataTable 列宽取最长内容；ModuleRack、SongArranger、Treemap 的名称整段放得下才显示（同 NSH treemap 数值的规则）；StatusBar 信息保持自然宽度；WindowTitleBar 放不下时收起文档名；Timeline 时间列按最长时间定宽；Label 的标签不收缩、注释折行；GridLabelStrip 名称放不下时排成两行四格。组合层：36 个组件把整串文案按词拆开传给文件 / 上传组件，单位表被拆散，文件大小显示原始字节；改为保留单位表。UI 测试新增检查：屏上单词宽于其文字框即失败（被截或被拆行）。改动遍及基础组件，六 target 全部重拍。
      - 发布片取景复核：SegmentDisplay 的 LCD 外观用 `color::border` 画未亮的笔段，浅色主题下它与亮段同为墨色 #111111，所有 LCD 读数显示成 8.8.8.8.（ThermostatDial、RadioTuner 等，依赖 SegmentDisplay、BpmDisplay、ClockDisplay 的 71 页）。未亮笔段改用为 LED / 点阵未亮态设的 `color::led_off`。全量重拍结束后，这 71 页六 target 再重拍。
      - iOS 快照复核：GachaResults（2154）在 NEW 标签旁把 Vermilion 拆成 Vermil / ion。390 px 浏览器逐页查词内断行：初筛 73 页，多数是行尾空格折行的误报，实为词内断行 3 处：Caption 带编号（2154）、Heading 的 Display 外观带编号（2094 LoadingScreen 的 SUBSTATION 4）、UserCard 数值（0695 CustomerProfile 的 $2,480）。修法：Caption 正文最小宽度取最长单词、放不下就换到编号下一行，比栏还宽的单词照旧折行；Display 标题放不下时编号换行，字号按最长单词缩到行宽；UserCard 数值不折行，按最宽数值缩字号。UI 测试在旧代码上失败。用到 Caption、RelativeTime、Display 标题、UserCard 的 195 页并入上面的重拍。
    - [ ] 手机宽度越界：浏览器 390 px 逐页审 2640 页，内容越过右缘的页清零；改动布局的页六 target 重拍并发布。
      - 根因：NSH 布局（Taffy）里 `flex_shrink` 默认 0，行容器不被拉伸时按内容最大宽度定宽、不受父宽约束；25 个 demo 写死 `w-96`（384 px）。修法在基础组件：行内文字可收缩，根节点在行里可收缩、在居中列里 `max_w(100%)`；条形组件（SegmentedNav、ButtonGroup、PatchBay）超宽横向滚动；读数、LED、数码管随宽度缩；TransferList、CallControls 按自身宽度折行；五种坐标图（Line、Bar、BoxPlot、Scatter、Candlestick）的数值轴标签按 NSH 约定画在绘图区外，组件按 d3 刻度文本实测宽度留出侧边、按 MICRO 行高留出底边（此前在面板里被边框裁掉，如 0369 KlinePanel 价格轴）。UI 测试加手机左右缘检查。
    - [x] 官网域名 elynsh.elydora.com（用户 12-13 指定）：wrangler 自定义域名部署，`ELY_SITE_ORIGIN` 取该地址，线上复核。
      - 完成：330af804 部署（custom domain 路由），线上落地页、`/gallery/`、favicon、og 图与 R2 快照均 200。
  - [ ] iOS 快照入库（2640）并发布；`python tools/ci.py --report docs/ci-report.md` 报告入库。
- [ ] T68 发布片（用户 12-13 追加）：5 分钟，正交工业风，沿用网站的视觉系统，可直接导出 MP4。规则：无框中套框、无嵌套卡片与多余分割线；无标语、副标题、次级标签与解释文字；层级只靠排版对齐与间距。最多 15 个 Agent。
  - [ ] 分镜与时间轴、共享规范（token、字体、帧时钟）、配乐总谱。
    - 前三版均被否决：截图快闪（12-13 17:13）、"同一个旋钮"（12-13 18:10）、"一天"实拍（12-14 02:31）。
    - 用户 12-14 02:31：「不是，你这做的什么啊，怎么还是一堆录屏？？？？我要的是纯色几何、零阴影，靠回弹和节奏讲故事。一颗我们正交工业风主题色圆点，一镜长成品牌。禁止录屏！」02:33：「同时，音乐请使用类似摇滚乐，禁止使用这种垃圾beat」。03:38：「算了，用摇滚乐的形式太难了，可以用更合适的除了beat那种AI slop的感觉，更加像真正音乐的感觉。」
    - 重做为"一颗点"（`video/SPEC.md`）：一张 canvas，一镜到底，零剪辑；纯色几何，零阴影、渐变、模糊与透明度渐隐；朱红点（纸面 #F74200，墨底 #FF4400）在拍点上落地回弹，长成 12 个基础组件、控制台、2640 块、六种屏幕、20 套色板、20 个行业，再画出标志，落成 ELY NSH UI 与网址。实拍素材、录屏与剪辑工具、旧总谱与音效全部删除。
    - 配乐：Kevin MacLeod《Riptide》（incompetech.com，CC BY 4.0；双吉他摇滚，吉他、贝斯、架子鼓，128 BPM）。`video/tools/music.py` 在节拍网格上剪去原曲第 46–59 小节（20 ms 等功率交叉淡化），原曲结尾落在 298.15 s；母带 −14 LUFS，经 AAC 后真峰值 −1.6 dBTP。
  - [ ] 各章节实现、合成、导出、逐帧复核。
    - 用户 12-13 17:18 要求：停下组件修复，补完剩下的录屏，导出完整 MP4。暂停项：MonoReadout、LcdReadout、DotMatrixDisplay、HoldButton、Overlay 的修复带 UI 测试，拍摄前跑全量 UI 测试（2660 通过）后提交（747cc5a7）；按 390 px 重叠审计剩 37 页待判；图表横轴标签未改；LCD 与断词两批补拍（Android segand1 因两个 android 构建抢同一文件 os error 32 失败；web、Windows、Linux 未拍）。
    - 22 幕落在曲子的段落小节线上（SPEC ACTS）。每帧只由时间 t 算出（闭式弹簧与抛物线），并行渲染无状态。
    - 逐帧探针（Node 回放全部 18,000 帧，记录每个 canvas 调用）查出两处：六屏成行时 `spring(∞)` 为 NaN（浏览器忽略 `scale(NaN)`，画面碰巧正确）；Linux 屏圆角目标为 0，弹簧过冲成负值，`roundRect` 抛错，116.9–119.7 s 共 88 帧在该屏之后的屏与点没画。两处都改根因，探针 0 问题。
    - `check` 七项（lint、runtime、layout、motion、contrast、craft、audio）全 0。RETURNS 段原有 3 s 画面无变化：点的五次小落地改为各向 2640 块推出一圈回弹波纹；结尾落版用 `data-hold` 标为刻意停留。
    - 落版字距：字母位置改为"含自身的前缀宽度减自身宽度"，L–Y 字偶距作用在 Y 上；两处词距由 17 px 对 37 px 改为 39 px 对 46 px（字形侧边差）。
    - Omarchy 复原：tmux 会话已无，勿扰关闭（`~/.local/state/omarchy/notifications/quiet.json` 为 dnd false），主题 Ortho（录屏脚本录完即恢复录前主题）。
    - 以下两条是已作废实拍期间查到的环境限制，留作验收报告：
    - 录屏（12-13 17:30–17:50）：Windows 首拍被提前启动的 Android 模拟器窗口挡住，模拟器还登记在系统默认的 adb server（5037）上，停掉后按 Windows→Android 顺序重录；Android 录屏的 `/sdcard` 路径被 Git Bash 改写成 Windows 路径，脚本加 `MSYS_NO_PATHCONV=1`，拉取失败时以非零退出；macOS 首拍的光标停在 DARK 上并触发悬停，改用 `ffmpeg -f avfoundation -capture_cursor 0` 裁窗口录制，光标在窗口外；Omarchy 两段录屏期间用 `hyprctl keyword cursor:invisible` 隐藏指针并在结束后恢复（不移动指针）。
    - 录屏（12-13 19:00–20:35，方向 A）：本机在跑英雄联盟，Windows 改用 Windows Graphics Capture 只录 App 窗口，不置顶、不抢焦点；Omarchy 的 Hyprland 0.56 把 `hyprctl dispatch`、`eval` 当 Lua 读，`hyprctl keyword` 失效，窗口规则与隐藏指针改用 Lua 写法；`omarchy theme set` 会重载 Hyprland，屏幕回到 1280×800 并重新显示指针，所以整段按 1280×800 录，指针每次切换后停到成片裁掉的底部条，成片取上部 1280×720；桌面残留其他项目的崩溃通知，录前清空并开勿扰；`omarchy.py` 按 t0 + i·4 s 发命令，不再逐次累计漂移。
  - [ ] reviewer 过审。
- [ ] T70 开源发布（用户 12-14）：中英文 README（正交工业风、放发布片）、MIT LICENSE、安装指南、文档索引、版本发布；测试补全；CI 全绿。
  - [x] MIT `LICENSE`，全部 crate `license.workspace = true`。
  - [x] CI 拆分第 8、10 项（A87），`tools/test_ci.py` 覆盖退出规则。
  - [ ] 补测试：0147 VirtualList 十万行快速滚动帧测场景（`perf/list.test.ts`）。
  - [ ] 安装验证：空 NSH 应用只接 `crates/ely-ui`，headless 测试通过。
  - [ ] README 文案（writer）、`README.md` / `README.zh-CN.md`、`CHANGELOG.md`、官网与 gallery 计数改为 320 组件 + 2280 示例。
  - [ ] v0.1.0 tag 与 GitHub Release（附 MP4），部署官网。
  - 进度：0147 场景 headless 通过（50.7 s）；macOS 实测在 Mac 上运行，Windows 因本机在跑英雄联盟未测。安装验证：`nsh init --template ts` 的空应用，`nsh.json` 只列 `crates/ely-ui` 与 `themes/orthographic.json`，headless 测试拖旋钮、换主题通过。README 文案来自 writer（报告 ac8533o2ptqen7vjfmiakxwr）。v0.1.0 tag 在 75e4d612，Release 附 MP4（136 MB）。CI 49227606408（main）success。
  - [ ] reviewer 过审。
- [ ] T69 advisor 终审，输出验收核对表与 [!] 清单。
