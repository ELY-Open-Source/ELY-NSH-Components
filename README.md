<p align="center">
  <img src="docs/media/banner.png" alt="ELY NSH UI" width="100%">
</p>

<p align="center"><b>Orthographic Industrial UI library for NSH v0.9.0.</b></p>

<p align="center">
  <a href="https://elynsh.elydora.com">elynsh.elydora.com</a> ·
  <a href="README.zh-CN.md">中文</a>
</p>

<p align="center">
  <a href="https://github.com/ELY-Open-Source/ELY-NSH-Components/actions/workflows/ci.yml"><img src="https://github.com/ELY-Open-Source/ELY-NSH-Components/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-111111?labelColor=F74200" alt="MIT"></a>
  <a href="https://github.com/ELY-Open-Source/ELY-NSH-Components/releases"><img src="https://img.shields.io/github/v/release/ELY-Open-Source/ELY-NSH-Components?color=111111&labelColor=F74200" alt="Release"></a>
</p>

ELY NSH UI is a Rust component library for longbridge Native Shell (NSH) v0.9.0, imported in TSX from "ely/ui". It ships 320 base components, a declarative TOML compose generator, design tokens, 10 light/dark themes, and live Omarchy Linux theme following across six targets.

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
- 320 Rust base components from "ely/ui" plus 40 TSX aliases in ely/aliases.tsx; ≤ 8 props, Variant enum.
- Declarative TOML compose generator (tools/compose.py) builds composite components strictly from base components.
- 10 themes with light and dark modes in NSH cssVars format, switchable at runtime.
- Theme 11 follows Omarchy Linux desktop themes live via inotify without restart or state loss.
- Six targets: iOS, Android, macOS, Windows, Linux, and WebAssembly, adapting between desktop and phone.
- Accessible roles, labels, keyboard control, ≥ 44 pt touch targets, contrast floors, and reduce-motion.

## Install

1. Install the NSH CLI v0.9.0 from nsh.dev.
2. Add this repository to your app as a submodule at vendor/ely.
3. Set rust to vendor/ely/crates/ely-ui and theme to vendor/ely/themes/orthographic.json in nsh.json.
4. Import components from "ely/ui" in your TSX files.
5. Run with nsh run or test with nsh test.

Import the 40 TSX aliases by path from the repository's ely/aliases.tsx file.

```sh
git submodule add https://github.com/ELY-Open-Source/ELY-NSH-Components vendor/ely
```

```json
{
  "rust": ["vendor/ely/crates/ely-ui"],
  "theme": "vendor/ely/themes/orthographic.json"
}
```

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

## Examples

Components 0361–2640 provide 2,280 domain examples across 20 domains built with the compose generator. They embed English demo copy and ship only with the gallery, not with the library install.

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

Items 8 and 10 are unmet: Android and iOS lack frame measurements, macOS is partial, and Omarchy runs under VM software rendering (theme follow itself updates in 21–53 ms).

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
