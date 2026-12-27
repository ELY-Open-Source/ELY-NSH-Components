# 环境

核对日期 2026-12-08；2026-12-09 三台机器升级到 NSH v0.9.0 (24aaed6)（Windows `install.ps1`，Mac `install.sh`，Omarchy 无 GitHub，在本机下载 `nsh-linux-x86_64.tar.gz` 校验 SHA-256 后经 `remote.py put` 按 `install.sh` 的方式装到 `~/.nsh`）。原为 NSH v0.4.0 (e626a8d)、rustc 1.100.1（项目 `rust-toolchain.toml` 取 stable）、huacnlee cargo 0.103.0-2（`cargo --version` 显示 `huacnlee/cargo`）。

2026-12-16：三台机器升级到 NSH v0.10.0 (138a434)（Windows `install.ps1`、Mac `install.sh`，均设 `NSH_VERSION=v0.10.0`；Omarchy 同上法在本机下载并校验 `nsh-linux-x86_64.tar.gz` 后经 `remote.py put` 安装）。六 target 打包均通过：windows、web、android（本机），macos、ios-simulator（Mac），linux（Omarchy）。远端长任务须脱离会话运行（Mac 用 `tmux new-session -d`，Omarchy 用 `systemd-run --user`），`nohup … &` 会在 `remote.py exec` 断开时被结束。

2026-12-18：三台机器升级到 NSH v0.10.1 (b799cb0)（方法同 v0.10.0；Omarchy 的 `nsh-linux-x86_64.tar.gz` SHA-256 `2db39dbf…a18ed6` 与发布页一致）。六 target 打包均通过：windows、web、android（本机），macos、ios-simulator（Mac），linux（Omarchy）（A92）。

2026-12-23：NSH v0.11.0 (02c8f4f)。Mac（`install.sh`）、Omarchy（本机下载并校验 SHA-256 后安装）的 CLI 当日升级；Windows 发布时用解压到 `.nsh/cli-0.11` 的 v0.11.0，全局 CLI 随后也换为 v0.11.0。六 target 打包均通过（A94）。

2026-12-10：Windows 的 `~/.cargo/bin/cargo.exe` 在 2026-12-09 21:58 被换回 rustup 代理（stock cargo 1.100.1），构建落回项目 `target/`，涨到 262 GB。重跑 `install.ps1` 恢复 huacnlee cargo 0.103.0-2，删除 `target/`；`install.ps1` 同时关闭 rustup 自更新。`tools/gate.py` 开头校验 `cargo -V` 含 `huacnlee/cargo`，不符即失败。Mac、Omarchy 未受影响。

## 机器

| 机器 | 系统 | 显示 | 负责 target | 仓库位置 |
|---|---|---|---|---|
| Windows（本机） | Windows 11，RTX 4090 | 5120×2160 @ 59Hz | windows、web、android 打包 | 本机工作目录 |
| Mac | macOS 27.2.1，Apple M4，Xcode 27.2 | 3008×1269 @ 60Hz | macos、ios（模拟器） | `~/Documents/Github/ELY-NSH-Components`（`gh repo clone`） |
| WSL（本机） | Ubuntu 26.04.1，WSL2（kernel 6.18.58.1），glibc 2.43，GTK 4.22.4，WebKitGTK 2.52.6 | WSLg | linux、android（模拟器） | `~/Github/ELY-NSH-Components`（`git clone`，与 GitHub 同步） |
| Omarchy（2026-12-24 停用，A95） | Omarchy（Arch），glibc 2.44，GTK 4.24.1，QEMU 虚机 | Virtual-1，测试时 1920×1080 @ 60Hz | linux | `~/Github/ELY-NSH-Components`（无 gh 登录，用 `git bundle` 经 `scripts/remote.py put` 同步） |

WSL：`wsl.exe -d Ubuntu-26.04 -- bash -lc '...'`（Git Bash 里先设 `MSYS_NO_PATHCONV=1`）。cargo 为 huacnlee/cargo 0.103.0-5，跑之前用 `cargo --version` 核对；NSH CLI v0.11.0 由校验过 SHA-256 的 `install.sh` 装在 `~/.nsh`。系统包：`clang llvm libclang-dev libgtk-4-dev libwebkitgtk-6.0-dev xvfb xauth at-spi2-core gstreamer1.0-plugins-base gstreamer1.0-plugins-good gstreamer1.0-libav gvfs gvfs-backends fonts-noto-color-emoji`（`nsh test` 的开发宿主以 `http://` 提供素材，GTK 读它要 gvfs，缺则视频黑屏并报 `Failed to pause`），sudo 需密码，用 `wsl.exe -u root` 安装。与 Windows 共用 CPU，构建限 `CARGO_BUILD_JOBS=12`、测试限 12 线程。

Mac、Omarchy 经密码网关访问：`python scripts/remote.py <mac|omarchy> exec|put|get`，网关主机、用户、端口与密码取自环境变量 `ELY_REMOTE_HOST`、`ELY_REMOTE_USER`、`ELY_REMOTE_PORT_MAC`、`ELY_REMOTE_PORT_OMARCHY`、`ELY_REMOTE_PASS`。网站部署在自定义域名 https://elynsh.elydora.com（`wrangler.jsonc`），部署构建时 `ELY_SITE_ORIGIN` 取该地址（`docs/site.md`）。`put`/`get` 的远端路径写相对 home 的路径（Git Bash 会改写以 `/` 开头的参数）。

## NSH 依赖来源

v0.4.0 时 crates.io 上的 `nsh-platform-ios 0.4.0` 引用包外文件 `../../nsh-platform-macos/src/speech.rs`，导致 iOS 构建失败，故早期改用 git 依赖。2026-12-14 响应 Issue #1，对 crates.io `0.9.0` 在六个 target（windows、web、android、macos、ios-simulator、linux）完成打包验证，全部通过；项目全部 nsh crate 切回 crates.io `"0.9.0"`：

2026-12-16 按用户要求升级到 `"0.10.0"`（A89），2026-12-18 升级到 `"0.10.1"`（A92），2026-12-23 升级到 `"0.11.0"`（A94），2026-12-27 升级到 `"0.11.1"`（T75）：

```toml
nsh-core = "0.11.1"
nsh-base = { version = "0.11.1", default-features = false }
nsh-engine = "0.11.1"
nsh-testing = "0.11.1"
```

`nsh` 按应用 crate 的依赖来源构建全部 nsh crate（`rust_app.rs` `Nsh::of`）。不能混用 crates.io 与 git。

## 各 target 前置

| target | 前置 | 状态 |
|---|---|---|
| windows | MSVC Build Tools、Windows SDK；LLVM `C:\Program Files\LLVM\bin`（clang、llvm-ar） | LLVM 已加入用户 PATH |
| web | rust `wasm32-unknown-unknown`；clang（`zstd-sys` 编 wasm 用）；`wasm-bindgen`、`wasm-opt` | 已装 |
| android | Android SDK `%LOCALAPPDATA%\Android\Sdk`、platform `android-36`（NSH 0.11 默认 targetSdk 36）、NDK 28.1.13356709、JDK 17；rust `aarch64-linux-android`、`armv7-linux-androideabi`、`x86_64-linux-android`；AVD `ely_api35_x86_64`（Android 15，60Hz） | 已装；Windows 只打包，AVD 与测试在 WSL，见下 |
| ios | Xcode 27.2；rust `aarch64-apple-ios-sim`、`aarch64-apple-ios`（stable 工具链）；模拟器 iPhone 18 Pro Max | 已装 |
| macos | Xcode 命令行工具 | 已装 |
| linux | GTK ≥ 4.14、clang | 已装 |

## Android 设备选择

**Windows 上不得再起第二个 adb server（2026-12-25）。** adb 37.0.1 的 `--one-device none-usb` 已不起作用，5039 端口的独立 server 会接上空闲的 USB 真机，而真机由其他项目经默认 server 使用。WSL 是镜像网络，其中的 `localhost:5037` 就是 Windows 的 adb server，**在 WSL 里也不得直接运行 `adb` 或 `nsh … --target android`**。

Android 测试与快照在 WSL 里经 `scripts/android_wsl.sh` 运行：它在独立的网络与进程命名空间里启动 adb（5039）与模拟器（`ely_api35_x86_64`，Pixel 8 Pro，1344×2992，无窗口，软件渲染；每次新建、用完删除，沿用被强杀的设备会卡在锁上或带着没写完的应用），再执行给它的命令，结束时一并清掉；不是由它自己建立的命名空间就拒绝运行。

```sh
wsl.exe -d Ubuntu-26.04 -u root -- bash /home/raidenmei/Github/ELY-NSH-Components/scripts/android_wsl.sh python3 tools/snapshots.py shoot --target android --pages 0001
```

其中没有外网：换 NSH 版本或依赖后，先在外面运行 `nsh component add android` 与 `cargo fetch --manifest-path .nsh/rust/Cargo.toml`。SDK 在 WSL 的 `~/Android/Sdk`（platform-tools、emulator、`platforms;android-36`、`build-tools;35.0.1`、NDK 28.1.13356709、`system-images;android-35;google_apis;x86_64`），JDK 17 取 apt 的 `openjdk-17-jdk-headless`。

此前（NSH 0.9.0–0.10.1，adb 旧版）的做法：`emulator -avd ely_api35_x86_64 -no-snapshot-save -gpu host`，`ANDROID_ADB_SERVER_PORT=5039`，`adb --one-device none-usb start-server`，`nsh test --device emulator-5554`。

## Omarchy 显示

默认 1280×800 @ 74.99Hz。测试前设 60Hz（运行时设置，不改配置文件；Hyprland 新解析器不接受 `keyword`）：

```sh
export HYPRLAND_INSTANCE_SIGNATURE=$(ls /run/user/$(id -u)/hypr | head -1)
hyprctl eval 'hl.monitor({output="Virtual-1", mode="1920x1080@60", position="0x0", scale=1})'
```

GPU 为 virtio（无 3D 加速），EGL 渲染器 `llvmpipe (LLVM 23.1.3)`，即软件渲染。帧预算结论按此记入 `docs/limits.md`。远程执行 GUI 命令需设 `HYPRLAND_INSTANCE_SIGNATURE`、`WAYLAND_DISPLAY=wayland-1`、`XDG_RUNTIME_DIR=/run/user/$(id -u)`。

## 冒烟验证

`nsh init probe --template mixed` 的样例（项目内 `tmp/`，用完删除），git 依赖：

| target | 命令 | 结果 |
|---|---|---|
| windows | `nsh test --target windows`、`nsh package --target windows` | 1/1 通过，打包成功 |
| web | `nsh test --target web`、`nsh package --target web` | 1/1 通过，打包成功 |
| android | `nsh test --target android`（emulator-5554）、`nsh package --target android` | 1/1 通过，打包成功 |
| ios | `nsh test --target ios`、`nsh package --target ios-simulator` | 1/1 通过，打包成功 |
| macos | `nsh test --target macos`、`nsh package --target macos` | 1/1 通过，打包成功 |
| linux | `nsh test --target linux`（Omarchy 实机 Wayland）、`nsh package --target linux` | 1/1 通过，打包成功 |

## NSH 0.9.0 冒烟验证（2026-12-09）

`nsh test App.test.tsx --target <t>`（gallery 四个用例），提交 c435559c：

| target | 机器 | 结果 |
|---|---|---|
| windows | 本机 | 4/4 通过 |
| web | 本机 | 4/4 通过 |
| linux | Omarchy 实机 Wayland | 4/4 通过 |
| macos | Mac | 4/4 通过 |
| ios | Mac iOS 模拟器 | 4/4 通过 |
| android | 本机模拟器 emulator-5554 | 4/4 通过 |
