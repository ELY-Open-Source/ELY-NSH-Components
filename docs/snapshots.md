# 快照

CI 第 4、6 项读 `snapshots/index.json`：页面编号 → target → `<主题>-<明暗>` → PNG 的 sha256。PNG 存 Cloudflare R2 桶 `ely-nsh-snapshots`，键为 `<sha256>.png`，仓库不存图片（A8）。

## 采集

`.snapshots/shoot.test.ts` 逐页打开 gallery 并截图。弹出类页面先打开再截（`OPENED` 表）。全主题快照每页只打开一次，在同一应用里按主题栏切换 20 次（切换主题不重建组件树）。`nsh test .` 跳过点目录，门禁的无头测试不跑它。构建用 `perf.OPTIMIZED`（web 的 dev 构建 1.6 GB，页面 60 s 内连不上）。

```sh
python tools/snapshots.py shoot --target windows|macos|linux|ios|android|web   # 默认主题（第一套）浅色
python tools/snapshots.py shoot --target web --themes --jobs 4                 # 全部主题 × 浅/深，按编号前两位分组并行
python tools/snapshots.py publish                                               # 本机：哈希、上传新图、写 index.json
```

- 每台机器跑自己负责的 target（`docs/environment.md`），结果在 `.nsh/snapshots/<target>/`。
- Mac、Omarchy 的结果打包后用 `scripts/remote.py get` 取回本机，解到 `.nsh/snapshots/`，再 `publish`。
- Android 走只连模拟器的 adb server（`perf.adb_for`）。

## 判定

- 第 4 项：每个有 demo 的页面在六个 target 都有默认主题快照。
- 第 6 项：每个页面在 web 上有全部主题 × 浅/深快照；`tools/contrast.py` 对全部主题的对比度失败数为零（A9：对比度静态计算，快照作旁证）。
