# agents.md

定位（2026-12-14，A88，作废 A86）：库 = 2640 组件 = 360 基础（含 40 别名，主件由 `ely/ui` 导出）+ 2280 领域（含 4 别名，分布于 20 个按需选装的 `ely/<domain>` crate，支持运行时 `DomainCopy` 文案覆盖）+ compose 生成器 + 主题与 Omarchy 跟随。2640 个组件同一门禁标准。MIT 许可。

## 技术栈

- NSH v0.12.0（钉死；2026-12-31 按每日扫描由 v0.11.1 升级，T76；v0.11.1 于 2026-12-27 按每日扫描由 v0.11.0 升级，T75；v0.11.0 于 2026-12-23 由 v0.10.1 升级，A94；v0.10.1 于 2026-12-18 由 v0.10.0 升级，A92；v0.10.0 于 2026-12-16 由 v0.9.0 升级，A89；v0.9.0 于 2026-12-09 由 v0.4.0 升级，A25），文档与源码以 tag v0.12.0 为准（`.ref/nsh`，不入库）。nsh crate 使用 crates.io `"0.12.0"`（2026-12-14 响应 Issue #1 在 v0.9.0 上经六 target 实测打包后切到 crates.io；v0.4.0 时的 `nsh-platform-ios` 缺文件问题已在 v0.9.0 修复，见 `docs/environment.md`、`docs/limits.md` L1）。
- `ely-nsh-base`（`crates/ely-base`）支持独立消费：`qr`、`barcode`、`highlight` 为默认开启的可选 feature，可按 `--no-default-features` 关闭（`ely-nsh-ui` 与用到它们的领域 crate 显式开启 `qr`/`barcode`；`highlight` 转发 `nsh-base/highlight`，为 0255/0256/0257 三个编辑器提供语法高亮，关闭后依赖树不含 `syntect`/`bincode`/`onig`，由 CI 校验）。尺寸 token 按构建时环境变量 `ELY_SCALE`（1–3，默认 1，`crates/ely-base/build.rs` 校验）整体放大，`tools/tokens.py` 生成 `px(v * SCALE)`，图标路径用不随倍数变的 `icon::PATH_GRID`。全部 22 个 crate 在 crates.io 统一以 `ely-nsh-*` 命名发布（避免与 `Ely-GPUI-Components` 重名），TSX 模块名 `"ely/ui"` 与 `"ely/<domain>"` 及目录名 `crates/ely-*` 不变。
- Rust stable ≥ 1.100（`rust-toolchain.toml`），cargo 用 https://huacnlee.github.io/cargo/。
- Cargo workspace：`crates/ely-base`（包名 `ely-nsh-base`，0001–0360；`behavior/` 无样式层，基于 `nsh_base`；`styled/` 样式层，只读 `tokens.rs`）；`crates/ely-<domain>`（包名 `ely-nsh-<domain>`，0361–2640，只依赖 `ely-nsh-base`）；`crates/ely-ui`（包名 `ely-nsh-ui`）注册基础组件、`Themes`、`DomainCopy` 与字体，导出 `ely/ui`；每个领域 crate 自带 `#[native_module("ely/<domain>")]`，导出 `ely/<domain>`（nsh.json `rust` 列出全部 crate）。web 上每个领域集合是一个按需加载的 side module（A62）。
- ely-base 第三方依赖：`qrcode`（0094 QrCode 编码，关默认特性）、`barcoders`（0095 Barcode 的 Code 128 编码，仅 `std`）、`serde_json`（0160 JsonViewer，`preserve_order`）、`chrono`（0199–0210 日期时间，与 nsh-base 同版本；非 wasm 开 `clock` 取本地时区，web 经 nsh.js `local_offset`）；均为纯 Rust，六 target 可编译。
- 环境与各机操作见 `docs/environment.md`；Android 测试只在 Mac 上经 `scripts/mac_ui.sh` 跑；WSL 里的 `scripts/android_wsl.sh` 只用来重拍 Android 快照；除这两个脚本外不得起 adb（会碰到其他项目的 USB 真机）。
- 根目录是 NSH mixed app（gallery，`App.tsx`）。网站 = `site/` 手写落地页（HTML、CSS、原生 ES 模块）+ `/gallery/` 下的 WASM gallery：`nsh package --target web -o .nsh/site`，再 `python tools/website.py build` 汇总到 `.nsh/www`，`npx wrangler deploy`（Workers 静态资源，`/snap/<sha>.png` 由 `site/worker.js` 读 R2；站点 https://elynsh.elydora.com 为 `wrangler.jsonc` 自定义域名，构建时 `ELY_SITE_ORIGIN` 取该地址）。设计契约见 `docs/site.md`，快照见 `docs/snapshots.md`。
- CI：`tools/ci.py` 跑 PRD §14 十项与 §9 lint，`scripts/gate.sh` 是全量门禁（工具测试、token/组合件/对比度校验、`cargo build` 与 `cargo test --workspace`、`tools/ci.py`）。GitHub Actions 的每个任务都调用它，两个托管任务再跑设备验收 `tools/ci.py --device`：`ci.yml` 管 main 的推送，在 Windows、Linux x86_64（另跑 7 个窗口用例）、Mac 的自有运行器与托管 arm64 上跑；`checks.yml` 管 PR、其他分支与 tag，只在托管 ubuntu 上跑。
- 生成物：`tools/manifest.py` 由组件源码生成 `manifest.json`、`gallery/pages.ts`（每页 `import()` 自己的 demo）、`ely/aliases*.tsx`（按主组件所在集合分文件）；`tools/scan`（Rust/syn）读组件渲染树，`tools/similarity.py` 算结构相似度；`tools/gate.py NNNN-NNNN` 为每批门禁。
- 组合组件：0361–2640 写成 `compose/<领域>/*.toml`，`tools/compose.py` 生成 `crates/ely-<领域>`、测试、demo、帧测与注册（`docs/compose.md`）；`--check` 比对生成物，入门禁。
- 帧测：`tools/perf.py` 跑 `perf/<snake>.test.ts` 场景，结果合入 `perf/results/<device>.json`（docs/perf.md）。全部组件完成后统一帧测与 review（用户 2026-12-09 指示），每批只实现、过门禁、提交。
- 风格源：`style/tokens.json`（每条带来源图片）→ `tools/tokens` 生成 `tokens.rs` 与 `themes/*.json`（cssVars）。

## 规则

- 组件 props ≤ 8；外观只由自身 `Variant` 枚举控制，零值默认；尺寸 default/small/large。
- 0361–2640 只组合 ely-base 的构造函数，布局也用基础布局原语。
- 组件代码不写颜色、尺寸、时长字面量，一律取 token。
- 动画用 NSH animated value / transition，时长曲线取 token，处理 `reduce_motion()`。
- 用户可见文案由 writer 提供，原样写入。
- 单文件 ≤ 1000 行；注释 ≤ 1 行；无 dead code。

## 机器

- main 推送的全量门禁：`ely-windows`（Windows 11 x64）、`ely-linux`（Debian 12 x86_64，在 Debian 13 容器里跑，含 linux 窗口用例）、Mac，都是组织的自有运行器，与 ElyOffice、Ely-GPUI-Components 共用；Linux arm64 在 GitHub 托管机上，未迁到自有机器。分工、恢复与重建见 `docs/environment.md`。
- 本机 Windows：windows、web、Android 打包。
- Mac（`python scripts/remote.py mac exec ...`）：macos、ios、android 的窗口测试（`scripts/mac_ui.sh`），macos、ios 打包。
- 雷电芽衣（Lody 云机器，Linux arm64，闲置时休眠）：手动派活的门禁。
- 本机 WSL Ubuntu-26.04（`wsl.exe -d Ubuntu-26.04 -- bash -lc '...'`，仓库 `~/Github/ELY-NSH-Components`，huacnlee cargo）：linux 打包，Linux、Android 快照重拍。Omarchy 自 2026-12-24 停用（A95）。
- 网关主机、用户、端口与密码取自环境变量 `ELY_REMOTE_HOST`、`ELY_REMOTE_USER`、`ELY_REMOTE_PORT_MAC`、`ELY_REMOTE_PORT_OMARCHY`、`ELY_REMOTE_PASS`，不入库。
