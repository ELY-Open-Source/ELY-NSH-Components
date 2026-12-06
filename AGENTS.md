# AGENTS

Single source of truth for stack, rules and commands. Update it when the stack or product direction changes.

## Stack

- NSH (Native Shell, Longbridge) v0.4.0. Docs: https://nsh.dev/versions/v0.4.0/docs. Source: `longbridge/nsh` tag `v0.4.0`.
- NSH crates come from that tag through Git (`Cargo.toml`): the crates.io `nsh-platform-ios` 0.4.0 lacks `nsh-platform-macos/src/speech.rs` and cannot build for iOS devices.
- `.cargo/config.toml` sets `IPHONEOS_DEPLOYMENT_TARGET = 15.0` for Rust and C, as NSH's own workspace does; `nsh package --target ios` does not pass it.
- Rust core. Components register through `#[native_module("ely-nsh")]`; TSX imports them from `ely-nsh`.
- Two layers per component: `headless` (state, behavior, accessibility) and `style` (appearance, tokens, Variant).
- Themes: NSH `cssVars` format (shadcn), ten themes, light and dark each, plus the dynamic `omarchy` theme on Linux.
- Targets: ios, android, macos, windows, linux, web.
- Website: Vite + pnpm, the NSH web build (WebAssembly), Cloudflare via wrangler.

## Hosts

| Target | Host |
| --- | --- |
| windows, android, web | this Windows PC |
| ios, macos | remote Mac mini (Apple M4, Xcode 27.2), clone of this repo |
| linux | remote Omarchy host (GTK 4.24, glibc 2.44), clone of this repo |

Host addresses and credentials never enter the repository. The local SSH setup lives in `.tools/ssh/` (ignored).

## Commands

Toolchain: Rust pinned by `rust-toolchain.toml`; nsh v0.4.0 in `.tools/nsh` (checksum-verified release archive).

Rust checks before each commit: `cargo fmt --all --check`, `cargo clippy -p ely-nsh -p ely-checks --all-targets -- -D warnings`, `cargo test -p ely-nsh -p ely-checks`.

```powershell
$nsh = ".tools\nsh\bin\nsh.exe"
& $nsh test App.test.tsx                                     # in apps/<app>: headless, before each commit (A45)
& $nsh test <app> --target windows --fps -v                 # tests in a Win32 window, frame readings once a second
$env:Path = "C:\Program Files\LLVM\bin;$env:Path"            # clang and llvm-ar for wasm32
& $nsh package <app> --target web                            # static site in .nsh\out\<name> under the current directory
$env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk"
$env:ANDROID_NDK_HOME = "$env:ANDROID_HOME\ndk\28.1.13356709"
& $nsh package <app> --target android                        # .nsh\out\<name>.apk (arm64-v8a, armeabi-v7a)
adb -s <serial> install -r <apk>
```

Remote hosts: clones at `~/Documents/Github/ELY-NSH-Components`, same `.tools/nsh` layout. SSH sessions end their child processes, so a long build keeps its session open until it ends.

```sh
.tools/nsh/bin/nsh test <app> --target macos --fps -v                                   # Mac: AppKit window
.tools/nsh/bin/nsh package <app> --target ios --sign "<identity>" --profile <profile>   # Mac: .nsh/out/<name>.ipa
xcrun devicectl device install app --device <udid> <ipa>                               # Mac: iPhone 17 Pro Max
WAYLAND_DISPLAY=wayland-1 XDG_RUNTIME_DIR=/run/user/1000 \
  .tools/nsh/bin/nsh test <app> --target linux --fps -v                                 # Omarchy: GTK window on Hyprland
```

Frame-time benchmark (`tools/bench`, TASKS.md A24 and A30): `measure` writes `docs/perf/<suite>-<target>.json`, `report` renders `docs/perf/<suite>.md`.

```sh
python tools/bench/bench.py measure tools/bench/gate.json --target android --device "Pixel 8 Pro"        # adb on PATH, ANDROID_SERIAL
python tools/bench/bench.py measure tools/bench/gate.json --target web --device "Pixel 8 Pro, Chrome"    # packages the suite's app (LLVM on PATH)
python3 tools/bench/bench.py measure tools/bench/gate.json --target macos --device "<Mac>"               # Mac
adb shell settings put system peak_refresh_rate 60.0   # a 120 Hz phone at 60 Hz: measure with --tag 60hz, then settings delete system peak_refresh_rate
python3 tools/bench/bench.py measure tools/bench/gate.json --target linux --device "<host>"             # Omarchy, on its own display; --hz <rate> where NSH reads another rate
.tools/xcodegen/bin/xcodegen generate --spec tools/bench/ios/project.yml --project target/bench/ios      # Mac: the iPhone's XCUITest runner
xcodebuild build-for-testing -allowProvisioningUpdates -project target/bench/ios/GateBench.xcodeproj -scheme GateBench \
  -destination "id=<udid>" -derivedDataPath target/bench/ios/dd DEVELOPMENT_TEAM=<team>
python tools/bench/bench.py report gate
python -m unittest discover -s tools/bench
```

A suite scenario names `demo` (a gallery demo, `apps/gallery/demos/<Name>.tsx`, mounted alone; on the web packaged alone) or `entry` (a file of the suite's app; on the web the whole app), plus `steps` (nsh/test code) and `web` (CDP actions; a `tap` names what it opens with `expect`).

Manifest (`tools/manifest`) and checks (`tools/checks`, syn): `build` writes `manifest.json` from the list and `ely-checks scan`; `check` runs acceptance #1; `ely-checks check` runs #2 and #3; `cargo test -p ely-nsh` runs #9 (`acceptance_9_props_and_appearance_booleans`).

```sh
python tools/manifest/manifest.py build && python tools/manifest/manifest.py check
cargo run -q -p ely-checks -- check                               # acceptance #2, #3
python -m unittest discover -s tools/manifest
cargo test -p ely-checks
```
Snapshots (`tools/snapshots`, A47): every gallery demo, every theme, light and dark, on one target; pixels checked against the logged palette and floors.

```sh
python tools/snapshots/snap.py run --target windows --device "<device>"     # .nsh/snapshots/windows, docs/snapshots/windows.json (§8)
python -m unittest discover -s tools/snapshots
```
## Rules

- PRD.md is the requirement. TASKS.md is the ordered plan; execute top to bottom, no skipping.
- Facts come from the NSH v0.4.0 docs and source. Unknown facts go to TASKS.md assumptions.
- Work only inside the project directory. Temporary files live in `.tmp/` and are deleted after use.
- Errors surface. No fallback that hides an error. Fix root causes. Key paths log.
- Files stay under 1000 lines. No dead code. No v1/v2 interfaces. Comments: one line at most, only when needed.
- Public props per component: 8 at most. Appearance only through the component's own `Variant` enum; the zero value is the default look. No boolean appearance props. Sizes: `Default`, `Small`, `Large`.
- Components whose render code overlaps more than 80% merge into one component's Variants; the other names export as aliases.
- Components 0361–2640 compose base components 0001–0360 only.
- Layout: no box inside a box, no nested cards, no extra dividers. No slogans, subtitles, secondary labels or explanatory text. Hierarchy comes from alignment and spacing.
- Look: 4px grid, 1px lines, padding and margins 1.5× a regular page, one monochrome ground and one accent. Built-in dark grounds are deep gray (OKLCH L 0.25), never black; the omarchy theme keeps its host ground. Headings bold and dark, body light and lighter. Labels uppercase and small. Numbers in monospace or segment digits. Radius 8px at most. No gradients, high saturation, neon, heavy shadows, shadowed cards or decorative illustration.
- Fonts: open-source grotesk and mono only.
- No Teenage Engineering trademarks, product names or proprietary fonts. No copy of any Teenage Engineering product interface.
- Motion: NSH animation primitives, 80–240 ms, detents on knobs and faders, reduce-motion honored. Pointer-driven motion runs on the UI thread; no layout, main-thread allocation or synchronous IO during animation.
- Acceptance of visuals is the real rendering (browser and target screenshots), not computed values.
- Canvas drawings resolve theme colors with `style::resolve` inside the drawing closure, so each light/dark or theme change records the drawing once with the right colors; animated color nodes inside take resolved colors only.
- User-visible copy comes from the writer worker, written verbatim.
- Apps packaged for the web set `nsh.json` `web.host` to a `host.js` that adds the nested-scroll stylesheet (TASKS.md A35).
- During development only builds, clippy and unit tests run; device runs, screenshots, benchmarks and `nsh test --target` runs wait for the unified test pass in §8 (A35); headless `nsh test` (no `--target`) is a unit test and runs before each commit (A45).
- One task item per commit on `main`; push after each item.
