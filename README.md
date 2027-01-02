<p align="center">
  <img src="docs/media/banner.png" alt="ELY NSH UI" width="100%">
</p>

<p align="center"><b>Orthographic Industrial UI library for NSH v0.12.0.</b></p>

<p align="center">
  <a href="https://elynsh.elydora.com">elynsh.elydora.com</a> ·
  <a href="README.zh-CN.md">中文</a>
</p>

<p align="center">
  <a href="https://github.com/ELY-Open-Source/ELY-NSH-Components/actions/workflows/ci.yml"><img src="https://github.com/ELY-Open-Source/ELY-NSH-Components/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-111111?labelColor=F74200" alt="MIT"></a>
  <a href="https://github.com/ELY-Open-Source/ELY-NSH-Components/releases"><img src="https://img.shields.io/github/v/release/ELY-Open-Source/ELY-NSH-Components?color=111111&labelColor=F74200" alt="Release"></a>
</p>

ELY NSH UI is a Rust component library for longbridge Native Shell (NSH) v0.12.0, shipping 2,640 components = 360 base (including 40 aliases) + 2,280 domain (including 4 aliases). Base components export from `"ely/ui"`, and 20 opt-in domain crates export from `"ely/<domain>"` with runtime per-domain copy overrides (`DomainCopy`), a declarative TOML compose generator, design tokens, 10 light/dark themes, and live Omarchy Linux theme following across six targets.

<p align="center">
  <a href="https://github.com/ELY-Open-Source/ELY-NSH-Components/releases/download/v0.1.0/ely-nsh-ui.mp4"><img src="docs/media/film-preview.gif" alt="ELY NSH UI film" width="100%"></a>
</p>

<p align="center">
  <a href="https://github.com/ELY-Open-Source/ELY-NSH-Components/releases/download/v0.1.0/ely-nsh-ui.mp4"><b>Watch the 5-minute launch film</b></a><br>
  One vermilion dot springs into controls, 2,640 tiles, and the brand in one continuous shot.
</p>

<img src="docs/media/storyboard.png" alt="" width="100%">

## Features

- Orthographic Industrial style: flat 2D vector, no perspective or shadows, tokens cite source images.
- 2,640 components = 360 base (320 Rust components from `"ely/ui"` + 40 TSX aliases) + 2,280 domain (2,276 Rust components across 20 opt-in `"ely/<domain>"` crates + 4 TSX aliases); ≤ 8 props, Variant enum.
- Runtime per-domain copy overrides (`DomainCopy`) across all 20 domains, with default English fallback and placeholder preservation.
- Declarative TOML compose generator (`tools/compose.py`) builds composite components strictly from base components.
- Standalone `ely-nsh-base` Rust crate on crates.io with optional `qr`, `barcode`, and `highlight` features (enabled by default; opt out with `default-features = false`; disabling `highlight` turns off syntax highlighting in `RichTextEditor` code blocks, `MarkdownEditor` and `CodeEditor`).
- 10 themes with light and dark modes in NSH cssVars format, switchable at runtime.
- Theme 11 follows Omarchy Linux desktop themes live via inotify without restart or state loss.
- Six targets: iOS, Android, macOS, Windows, Linux, and WebAssembly, adapting between desktop and phone.
- Accessible roles, labels, keyboard control, ≥ 44 pt touch targets, contrast floors, and reduce-motion.

## Install

1. Install the NSH CLI v0.12.0 from nsh.dev.
2. Add this repository to your app as a submodule at `vendor/ely`.
3. In `nsh.json`, include `vendor/ely/crates/ely-ui` (required), add any needed domain crates (`vendor/ely/crates/ely-<domain>`), and set `theme` to `vendor/ely/themes/orthographic.json`.
4. Import base components from `"ely/ui"` and domain components from `"ely/<domain>"` in your TSX files.
5. Run with `nsh run` or test with `nsh test`.

```sh
git submodule add https://github.com/ELY-Open-Source/ELY-NSH-Components vendor/ely
```

```json
{
  "rust": [
    "vendor/ely/crates/ely-ui",
    "vendor/ely/crates/ely-finance"
  ],
  "theme": "vendor/ely/themes/orthographic.json"
}
```

Available domain crates (`vendor/ely/crates/ely-<domain>` → `"ely/<domain>"`):

`ely-finance`, `ely-banking`, `ely-commerce`, `ely-logistics`, `ely-medical`, `ely-education`, `ely-saas`, `ely-devtools`, `ely-audio`, `ely-video`, `ely-home`, `ely-car`, `ely-travel`, `ely-social`, `ely-media`, `ely-game`, `ely-industry`, `ely-energy`, `ely-gov`, `ely-ai`.

Import the 44 TSX aliases by path from the repository: `ely/aliases.tsx` (40 base aliases), `ely/aliases-finance.tsx` (2 finance aliases), and `ely/aliases-game.tsx` (2 game aliases).

All 22 crates are published on crates.io as `ely-nsh-base`, `ely-nsh-ui`, and `ely-nsh-<domain>`. When consuming `ely-nsh-base` directly in `Cargo.toml`, `qr`, `barcode`, and `highlight` features are enabled by default; opt out with `default-features = false` (disabling `highlight` turns off syntax highlighting in `RichTextEditor` code blocks, `MarkdownEditor` and `CodeEditor`). `ely-nsh-shadcn` is a separate, standalone library and is not part of these 22 crates.

To make every component larger together, set `ELY_SCALE` when building (1 to 3, 1 when unset; for example `ELY_SCALE=1.75 nsh package --target web`, or `$env:ELY_SCALE = "1.75"` first in PowerShell): font sizes, line heights, spacing, control sizes, radii and strokes all scale by that factor, with no change to component code. The factor is fixed at build time; the `radius` in the theme JSON, the entrance offsets of Toast and Tooltip, and your app's own TSX layout do not scale. NSH 0.11 does not count `ELY_SCALE` when it decides whether to rebuild, so after changing the factor delete the `.built` folders in your app's `.nsh/rust` and `.nsh/rust-describe` before building again.

The quick-start below builds a knob and a button that switches themes.

```tsx
import { mount, signal, View } from "nsh";
import { Button, Knob, Themes } from "ely/ui";

function App() {
  const level = signal(0.5);
  return (
    <View class="flex-1 items-center justify-center gap-6 bg-background">
      <Knob label="GAIN" value={level()} onChange={({ value }) => level.set(value)} />
      <Button label="THEME" variant="accent" onPress={() => Themes.set("phosphor")} />
    </View>
  );
}

mount(App);
```

## Themes

Switch themes at runtime with Themes.set("&lt;id&gt;") or follow Omarchy with Themes.follow(true) without rebuilding the tree.

<img src="docs/media/themes.svg" alt="ORTHOGRAPHIC AMBER VOLT PHOSPHOR VERDIGRIS CYANOTYPE COBALT ULTRAVIOLET MAGENTA CARMINE" width="100%">

## Domain Copy & Localization

All 20 domain crates support runtime copy overrides via `DomainCopy`, imported from `"ely/ui"`:

- `DomainCopy.set(domain, overrides)` — replaces the runtime override table for `domain`. Load the domain crate first and call within an active NSH surface; unspecified keys fall back to default English, and unknown or unloaded domains, unknown keys, missing `{name}` placeholders, mismatched `" | "` list segment counts, or calls without an active runtime are rejected.
- `DomainCopy.reset(domain?)` — clears overrides for one domain, or for all domains when omitted.
- `DomainCopy.get(domain)` — returns the complete active copy table for `domain` (English defaults with overrides applied).
- `DomainCopy.domains()` — returns the list of registered domain names.

Known boundaries:

- Built-in labels on base components (`0001`–`0360`) are outside `DomainCopy` and are configured through component props.
- Calling `DomainCopy.set` rebuilds mounted subtrees in that domain (external props are kept; local transient state resets). `Themes.set` never rebuilds the tree.

```tsx
import { mount, View } from "nsh";
import { Button, DomainCopy } from "ely/ui";
import { AlgoOrderPanel } from "ely/finance";

function App() {
  return (
    <View class="flex-1 gap-4 bg-background p-4">
      <Button
        label="ZH"
        onPress={() =>
          DomainCopy.set("finance", {
            AO_TITLE: "算法委托",
            AO_QTY: "共 {qty} 股",
          })
        }
      />
      <AlgoOrderPanel qty={500} />
    </View>
  );
}

mount(App);
```

## Documentation

| | |
|---|---|
| [style-spec.md](docs/style-spec.md) | Visual rules, tokens, and source-image citations. |
| [themes.md](docs/themes.md) | Ten light/dark themes and cssVars generation. |
| [omarchy.md](docs/omarchy.md) | Live Omarchy Linux theme following and contrast correction. |
| [compose.md](docs/compose.md) | Declarative TOML compose generator specification. |
| [conventions.md](docs/conventions.md) | Component API, prop, variant, and sizing rules. |
| [perf.md](docs/perf.md) | Frame-time benchmark harness and scenario format. |
| [perf-report.md](docs/perf-report.md) | Measured frame-time results across test devices. |
| [limits.md](docs/limits.md) | Known platform limitations and open gaps. |
| [snapshots.md](docs/snapshots.md) | Cross-platform visual snapshot capture and storage. |
| [site.md](docs/site.md) | Landing page and WebAssembly gallery build contract. |
| [environment.md](docs/environment.md) | Build toolchains and test machine setup. |
| [similarity.md](docs/similarity.md) | Structural render-tree scan and similarity metrics. |

## Acceptance Status

Current CI status across the ten acceptance checks (8 of 10 passing).

Items 8 and 10 are unmet: Android and iOS lack frame measurements, macOS is partial, and Omarchy runs under VM software rendering (theme follow itself updates in 21–53 ms). Item 8 frame measurements also predate the v0.2.0 domain copy override rewrite.

[docs/ci-report.md](docs/ci-report.md)

## Releases

Releases follow semantic versioning with vX.Y.Z tags. GitHub Releases carry release notes and the launch film; CHANGELOG.md records changes for each version.

[CHANGELOG.md](CHANGELOG.md)

## License

Licensed under the MIT License.

Launch film music credit:

```
"Riptide" Kevin MacLeod (incompetech.com)
Licensed under Creative Commons: By Attribution 4.0 License
http://creativecommons.org/licenses/by/4.0/
Edited: shortened and mastered.
```
