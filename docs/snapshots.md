# 快照

CI 第 4、6 项读 `snapshots/index.json`：页面编号 → target → `<主题>-<明暗>` → PNG 的 sha256。PNG 存 Cloudflare R2 桶 `ely-nsh-snapshots`，键为 `<sha256>.png`，仓库不存图片（A8）。

## 采集

原生平台（windows、macos、linux、ios、android）由 `.snapshots/shoot.test.ts` 通过 `nsh test` 逐页打开 gallery 并截图；弹出类页面（统一定义在 `.snapshots/opened.json`）先打开再截。`nsh test .` 跳过点目录，门禁的无头测试不跑它，构建用 `perf.OPTIMIZED`。

Web 平台受 crates.io `nsh-testing 0.9.0` 的 `wasm32` 编译缺陷影响（`docs/limits.md` L35），`tools/snapshots.py shoot --target web` 直接通过 `tools/shoot_web.mjs`（Playwright Chrome，390×844）驱动打包后的 WASM gallery（须先执行 `nsh package --target web -o .nsh/site`）。常规页每页只打开一次，在 `[data-testid="themes"]` 主题栏原地切完 20 套主题并等待主题生效后截图；`.snapshots/opened.json` 中的模态页（`0181`、`0392`）打开弹窗后底层页面为 `inert` 且关闭会改写底层演示状态，在 `--themes` 模式下改为按主题重载后再打开截图，保持 20 套主题底层画面干净一致（切主题免重建由无头 UI 测试保证）。可用 `--pages 0001,1156` 仅重拍并合入指定页面。

```sh
nsh package --target web -o .nsh/site                                          # Web 采集前置：打包生产 WASM gallery
python tools/snapshots.py shoot --target windows|macos|linux|ios|android|web   # 默认主题（第一套）浅色
python tools/snapshots.py shoot --target web --themes --jobs 4                 # Web 全部主题 × 浅/深（经 shoot_web.mjs 并行采集）
python tools/snapshots.py publish                                               # 本机：哈希、上传新图、写 index.json
```

- 每台机器跑自己负责的 target（`docs/environment.md`），结果在 `.nsh/snapshots/<target>/`。
- Mac、Omarchy 的结果打包后用 `scripts/remote.py get` 取回本机，解到 `.nsh/snapshots/`，再 `publish`。
- Android 走只连模拟器的 adb server（`perf.adb_for`）。
- Linux：Hyprland 平铺窗口，两个测试窗口并排时宽 941 px，工作区只有一个窗口时 1896×1031。Linux 只跑单任务、工作区不开其他窗口，快照统一为 1896×1031（宽屏布局，含领域树）；`shoot --target linux` 拒绝 `--jobs` 大于 1。
- `publish` 检查每个 target 每个主题目录的 PNG 尺寸一致，不一致即停。
- `publish` 每批 1000 张（Cloudflare 每 5 分钟 1200 次请求），每批后写索引：新图已上传的条目取新 sha，未上传的保留旧 sha，中断不丢条目。
- 代码改动后：web 截图字节确定（同代码同页同主题 sha256 相同），可按 sha 比对找出变化页；原生 target 截图字节不确定（滚动条淡出、动画时刻），只能重拍。

## 判定

- 第 4 项：每个有 demo 的页面在六个 target 都有默认主题快照。
- 第 6 项：每个页面在 web 上有全部主题 × 浅/深快照；`tools/contrast.py` 对全部主题的对比度失败数为零（A9：对比度静态计算，快照作旁证）。
