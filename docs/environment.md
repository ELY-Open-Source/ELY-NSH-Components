# 环境

核对日期 2026-12-08；2026-12-09 三台机器升级到 NSH v0.9.0 (24aaed6)（Windows `install.ps1`，Mac `install.sh`，Omarchy 无 GitHub，在本机下载 `nsh-linux-x86_64.tar.gz` 校验 SHA-256 后经 `remote.py put` 按 `install.sh` 的方式装到 `~/.nsh`）。原为 NSH v0.4.0 (e626a8d)、rustc 1.100.1（项目 `rust-toolchain.toml` 取 stable）、huacnlee cargo 0.103.0-2（`cargo --version` 显示 `huacnlee/cargo`）。

2026-12-16：三台机器升级到 NSH v0.10.0 (138a434)（Windows `install.ps1`、Mac `install.sh`，均设 `NSH_VERSION=v0.10.0`；Omarchy 同上法在本机下载并校验 `nsh-linux-x86_64.tar.gz` 后经 `remote.py put` 安装）。六 target 打包均通过：windows、web、android（本机），macos、ios-simulator（Mac），linux（Omarchy）。远端长任务须脱离会话运行（Mac 用 `tmux new-session -d`，Omarchy 用 `systemd-run --user`），`nohup … &` 会在 `remote.py exec` 断开时被结束。

2026-12-18：三台机器升级到 NSH v0.10.1 (b799cb0)（方法同 v0.10.0；Omarchy 的 `nsh-linux-x86_64.tar.gz` SHA-256 `2db39dbf…a18ed6` 与发布页一致）。六 target 打包均通过：windows、web、android（本机），macos、ios-simulator（Mac），linux（Omarchy）（A92）。

2026-12-23：NSH v0.11.0 (02c8f4f)。Mac（`install.sh`）、Omarchy（本机下载并校验 SHA-256 后安装）的 CLI 当日升级；Windows 发布时用解压到 `.nsh/cli-0.11` 的 v0.11.0，全局 CLI 随后也换为 v0.11.0。六 target 打包均通过（A94）。

2026-12-10：Windows 的 `~/.cargo/bin/cargo.exe` 在 2026-12-09 21:58 被换回 rustup 代理（stock cargo 1.100.1），构建落回项目 `target/`，涨到 262 GB。重跑 `install.ps1` 恢复 huacnlee cargo 0.103.0-2，删除 `target/`；`install.ps1` 同时关闭 rustup 自更新。`tools/gate.py` 开头校验 `cargo -V` 含 `huacnlee/cargo`，不符即失败。Mac、Omarchy 未受影响。

## 机器

| 机器 | 系统 | 显示 | 负责 target | 仓库位置 |
|---|---|---|---|---|
| `ely-windows` | Windows 11 Pro x64 虚拟机，8 线程、12 GB | 有桌面，本库不用 | main 推送的门禁 | 运行器的工作目录 |
| `ely-linux` | Debian 12 x86_64 虚拟机，8 线程、12 GB；门禁在 Debian 13 容器里（`scripts/linux.Containerfile`） | 容器内 Xvfb | main 推送的门禁、linux 窗口用例 | 运行器的工作目录 |
| 雷电芽衣 | Debian 12 arm64，Lody 云机器，31 GB | 无 | 手动派活的门禁 | `~/ELY-NSH-Components` |
| GitHub 托管机 | `ubuntu-24.04-arm`、`ubuntu-latest` | 无 | main 推送的 arm64 门禁；PR、其他分支与 tag 的门禁 | 每次新建 |
| Windows（本机） | Windows 11，RTX 4090 | 5120×2160 @ 59Hz | windows、web、android 打包 | 本机工作目录 |
| Mac | macOS 27.2.1，Apple M4，Xcode 27.2 | 3008×1269 @ 60Hz | main 推送的门禁；macos、ios、android 的窗口测试；macos、ios 打包 | `~/Documents/Github/ELY-NSH-Components`（`gh repo clone`）；运行器另有自己的检出 |
| WSL（本机，2027-01-01 停用，用户定；下面是停用前的记录） | Ubuntu 26.04.1，WSL2（kernel 6.18.58.1），glibc 2.43，GTK 4.22.4，WebKitGTK 2.52.6 | WSLg | linux 打包，Linux、Android 快照重拍 | `~/Github/ELY-NSH-Components`（`git clone`，与 GitHub 同步） |
| Omarchy（2026-12-24 停用，A95） | Omarchy（Arch），glibc 2.44，GTK 4.24.1，QEMU 虚机 | Virtual-1，测试时 1920×1080 @ 60Hz | linux | `~/Github/ELY-NSH-Components`（无 gh 登录，用 `git bundle` 经 `scripts/remote.py put` 同步） |

不用 WSL（用户 2027-01-01 定）：linux 的打包、窗口用例与快照改在 `ely-linux`、`ely-arm` 上做；Android 快照没有接替的机器，要重拍时另定。下面凡写 WSL 的都是停用前的做法，留作记录，不再照做。

WSL：`wsl.exe -d Ubuntu-26.04 -- bash -lc '...'`（Git Bash 里先设 `MSYS_NO_PATHCONV=1`）。cargo 为 huacnlee/cargo 0.103.0-6，跑之前用 `cargo --version` 核对；全局 NSH CLI（`~/.nsh`）是 v0.11.0，别的项目在用，本库用克隆里 `.nsh/` 下的 v0.12.0，Mac 同此。系统包：`clang llvm libclang-dev libgtk-4-dev libwebkitgtk-6.0-dev xvfb xauth at-spi2-core gstreamer1.0-plugins-base gstreamer1.0-plugins-good gstreamer1.0-libav gvfs gvfs-backends fonts-noto-color-emoji`（`nsh test` 的开发宿主以 `http://` 提供素材，GTK 读它要 gvfs，缺则视频黑屏并报 `Failed to pause`），sudo 需密码，用 `wsl.exe -u root` 安装。与 Windows 共用 CPU，构建限 `CARGO_BUILD_JOBS=12`、测试限 12 线程。

Mac、Omarchy 经密码网关访问：`python scripts/remote.py <mac|omarchy> exec|put|get`，网关主机、用户、端口与密码取自环境变量 `ELY_REMOTE_HOST`、`ELY_REMOTE_USER`、`ELY_REMOTE_PORT_MAC`、`ELY_REMOTE_PORT_OMARCHY`、`ELY_REMOTE_PASS`。网站部署在自定义域名 https://elynsh.elydora.com（`wrangler.jsonc`），部署构建时 `ELY_SITE_ORIGIN` 取该地址（`docs/site.md`）。`put`/`get` 的远端路径写相对 home 的路径（Git Bash 会改写以 `/` 开头的参数）。

### 自有运行器

`ci.yml`（main 的推送）按标签派到组织的运行器，与 ElyOffice、Ely-GPUI-Components 排队共用；`checks.yml`（PR、其他分支与 tag）只在托管机上跑。任务里固定 `RUSTUP_TOOLCHAIN=1.100.1`、`RUSTUP_AUTO_INSTALL=0`、`CARGO_FORK_AUTO_UPDATE=0`，不改这几台机器的工具链、cargo 与系统设置。两台虚拟机的 cargo 钉 huacnlee/cargo 0.103.0-5（`15a936eac`）。它们没有时限，由 ElyOffice 的会话管理；它跑对负载敏感的任务时会停掉运行器，本库的任务排队等着。

| 运行器 | 标签 | 怎么运行 | 重新启动 | 机器重启后 |
|---|---|---|---|---|
| `ely-linux-x64` | `ely-linux-x64` | 运行器账户的 systemd 用户服务 | 以运行器账户执行 `systemctl --user restart actions-runner.service` | 自动登录桌面后自己上线 |
| `ely-windows-x64` | `ely-windows-x64` | 计划任务 `ely-runner`，运行器账户登录桌面时触发 | 确认该账户已登录桌面，再用管理员 PowerShell 执行 `Stop-ScheduledTask ely-runner; Start-ScheduledTask ely-runner` | 自动登录桌面后自己上线 |
| `mac-mini` | `macos-arm64` | LaunchAgent `com.github.runner.macos`，退出会自动拉起 | `launchctl kickstart -k gui/$(id -u)/com.github.runner.macos` | 登录后启动 |

两台虚拟机的做法出自 ElyOffice 的会话，Mac 的取自它的 LaunchAgent 配置；三条重新启动命令都没有实际跑过。机器坏了找 ELY-Open-Source 组织的所有者。

Linux arm64 的 main 任务没有迁到自有机器，在 GitHub 托管的 `ubuntu-24.04-arm` 上跑：雷电芽衣闲置时休眠，睡着接不了任务，所以不登记运行器（A96、T74.15）。它只手动派活，`RUSTUP_TOOLCHAIN=1.100.1` 与 `CARGO_FORK_AUTO_UPDATE=0` 要写在启动门禁的同一条命令里，否则 rustup 会按 `rust-toolchain.toml` 装新的 stable。

### 重建

先恢复原来的机器；环境确实丢了，才在新的空机器上跑装机脚本。脚本装好工具链后接着跑 `scripts/gate.sh`，退出码 0 只说明这台机器过得了门禁，不等于运行器已就绪，见表下。它判断不了机器上的 Rust 有没有别的项目在用，所以不在共用的机器上跑。

| 系统 | 命令 | 前提 |
|---|---|---|
| Linux x86_64 | `bash scripts/machine-linux.sh` | 普通用户（不能是 root），能建用户命名空间并在其中挂载；Python 3.9 以上、`tar`。不要 Docker。工具链与门禁都在 `.nsh/alma8` 的 AlmaLinux 8 根里，不装到宿主账户 |
| Linux arm64 | `bash scripts/machine-arm.sh` | Debian 或 Ubuntu，免密 sudo。工具链装在 `~/.cargo`、`~/.rustup` |
| Windows x64 | Git Bash 里 `bash scripts/machine-windows.sh` | 管理员权限，已有 Git 与 Python 3.12 以上。工具链装在 `C:\ely` |

重建自有运行器还要补齐 `ci.yml` 用到、脚本不管的部分，由组织的所有者做：

- 两台都要：运行器账户能直接用 rustc 1.100.1 与 huacnlee/cargo 0.103.0-5；用新的登记令牌登记，标签照上表。
- Linux：这两样装在运行器账户的 `~/.cargo`、`~/.rustup`（任务把它们挂进容器），另要无 root 的 Podman。
- Windows：运行器账户的 `PATH`、`CARGO_HOME`、`RUSTUP_HOME` 指向装好的位置，另要 Git Bash、MSVC 与 Windows SDK 26100。
- 登记后重跑一次 main 的 `ci.yml`，对应任务通过才算恢复。

### Mac 窗口测试

`scripts/mac_ui.sh` 依次跑 macos、宽窗口、ios（iPhone 17 模拟器）、android（新建的 arm64 模拟器，端口 5640，用完删除）。它先等负载降到 30 以下，最多等两小时；adb 与 Android 模拟器只在最后的 android 一段存在。

- 结果：`.nsh/ui/`。`commit` 是提交、未提交的改动与工具版本，`steps.tsv` 是每步的起止与退出码，每步的输出在同名 `.log`，`finished` 是整次的退出码。任一步失败，整次就不是 0；没有 `finished` 就是没跑完，按失败算。
- 同一时间只跑一次：锁是 `/tmp/ely-nsh-ui-5039.lock`，本库在这台机器上的各份检出共用。以 75 退出表示另一次还在跑，这时 `.nsh/ui/` 是那一次的，不要读。
- 不碰别人的 adb：server 带 `ADB_USB=0` 启动，不打开 USB（adb 源码 `main.cpp`；本机没接真机，没有实测过接着真机的情形）；5039、5640、5641 任一端口被占就不启动，也不动占用者；adb 列出别的设备就停。别的项目不认这把锁。
- iPhone 17 模拟器是这台机器共用的，脚本不查有没有别人在用。
- 停止：`tmux kill-session -t ely-ui`，脚本会清掉自己的 server 与模拟器。被 `kill -9` 时来不及清，下次会报端口被占：用 `lsof -nP -iTCP:5039 -iTCP:5640 -sTCP:LISTEN` 找到进程号，再用 `lsof -a -p <进程号> -d 1` 看它的输出写到哪里：是本库检出下的 `.nsh/ui/adb.log` 或 `.nsh/ui/emulator.log`（日志已被删掉也仍会列出），且没有另一次运行（`/usr/bin/lockf -k -t 0 /tmp/ely-nsh-ui-5039.lock true` 退出码为 0），才是本脚本留下的，按进程号结束；其余一律不动。

前提：Android SDK 在 `~/Library/Android/sdk`（cmdline-tools、platform-tools、emulator、`platforms;android-36`、NDK 28.1.13356709、android-35 google_apis 的 arm64 系统镜像），JDK 是 Homebrew 的 `openjdk@17`，iPhone 17 模拟器，stable 工具链已装 `aarch64-apple-ios-sim` 与 `aarch64-linux-android`（脚本不会自动装），`PATH` 里有与依赖同版本的 `nsh`；另用系统自带的 `timeout`（macOS 27 起有）、`nc`、`lsof`、`lockf`。脱离会话启动：

```sh
tmux new-session -d -s ely-ui 'PATH=$PWD/.nsh/cli-0.12.0/nsh/bin:$PATH bash scripts/mac_ui.sh > .nsh/mac-ui.log 2>&1'
```

## NSH 依赖来源

v0.4.0 时 crates.io 上的 `nsh-platform-ios 0.4.0` 引用包外文件 `../../nsh-platform-macos/src/speech.rs`，导致 iOS 构建失败，故早期改用 git 依赖。2026-12-14 响应 Issue #1，对 crates.io `0.9.0` 在六个 target（windows、web、android、macos、ios-simulator、linux）完成打包验证，全部通过；项目全部 nsh crate 切回 crates.io `"0.9.0"`：

2026-12-16 按用户要求升级到 `"0.10.0"`（A89），2026-12-18 升级到 `"0.10.1"`（A92），2026-12-23 升级到 `"0.11.0"`（A94），2026-12-27 升级到 `"0.11.1"`（T75），2026-12-31 升级到 `"0.12.0"`（T76）：

```toml
nsh-core = "0.12.0"
nsh-base = { version = "0.12.0", default-features = false }
nsh-engine = "0.12.0"
nsh-testing = "0.12.0"
```

`nsh` 按应用 crate 的依赖来源构建全部 nsh crate（`rust_app.rs` `Nsh::of`）。不能混用 crates.io 与 git。

## 各 target 前置

| target | 前置 | 状态 |
|---|---|---|
| windows | MSVC Build Tools、Windows SDK；LLVM `C:\Program Files\LLVM\bin`（clang、llvm-ar） | LLVM 已加入用户 PATH |
| web | rust `wasm32-unknown-unknown`；clang（`zstd-sys` 编 wasm 用）；`wasm-bindgen`、`wasm-opt` | 已装 |
| android | Android SDK `%LOCALAPPDATA%\Android\Sdk`、platform `android-36`（NSH 0.11 默认 targetSdk 36）、NDK 28.1.13356709、JDK 17；rust `aarch64-linux-android`、`armv7-linux-androideabi`、`x86_64-linux-android`；AVD `ely_api35_x86_64`（Android 15，60Hz） | 已装；Windows 只打包，测试在 Mac；快照原在 WSL，已停用，见上 |
| ios | Xcode 27.2；rust `aarch64-apple-ios-sim`、`aarch64-apple-ios`（stable 工具链）；模拟器 iPhone 17（窗口测试与快照都用它） | 已装 |
| macos | Xcode 命令行工具 | 已装 |
| linux | GTK ≥ 4.14、clang | 已装 |

## Android 设备选择

**Windows 上不得再起第二个 adb server（2026-12-25）。** adb 37.0.1 的 `--one-device none-usb` 已不起作用，5039 端口的独立 server 会接上空闲的 USB 真机，而真机由其他项目经默认 server 使用。WSL 是镜像网络，其中的 `localhost:5037` 就是 Windows 的 adb server，**在 WSL 里也不得直接运行 `adb` 或 `nsh … --target android`**。Mac 上可以另起，是因为 `mac_ui.sh` 的 server 不打开 USB。

Android 测试在 Mac 上跑（见「Mac 窗口测试」）。快照重拍在 WSL 里经 `scripts/android_wsl.sh` 运行：它在独立的网络与进程命名空间里启动 adb（5039）与模拟器（`ely_api35_x86_64`，Pixel 8 Pro，1344×2992，无窗口，软件渲染；每次新建、用完删除，沿用被强杀的设备会卡在锁上或带着没写完的应用），再执行给它的命令，结束时一并清掉；不是由它自己建立的命名空间就拒绝运行。

```sh
wsl.exe -d Ubuntu-26.04 -u root -e bash /home/raidenmei/Github/ELY-NSH-Components/scripts/android_wsl.sh bash -c 'PATH=$PWD/.nsh/cli-0.12.0/nsh/bin:$PATH exec python3 tools/snapshots.py shoot --target android --pages 0001'
```

用 `-e`，免得 WSL 的登录 shell 先展开 `$PWD`；`PATH` 一段选中克隆里的 v0.12.0，不写就是全局的 v0.11.0。Linux 快照同样先设这段 `PATH`。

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
