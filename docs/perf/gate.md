# gate

- android-60hz: Pixel 8 Pro, forced 60 Hz, 2026-12-05. Android 16; dev host built with opt-level 3; peak_refresh_rate 60
- android: Pixel 8 Pro, 120 Hz, 2026-12-05. Android 16; dev host built with opt-level 3
- ios: iOS Simulator, 60 Hz, 2026-12-05. Xcode 27.2 simulator on Mac mini (M4); dev host built with opt-level 3
- macos: Mac mini (M4), 60 Hz display, 2026-12-05. macOS 27.2.1; DELL U4021QW at 60 Hz; dev host built with opt-level 3
- web-60hz: Pixel 8 Pro, Chrome, forced 60 Hz, 2026-12-05. Android 16; nsh package --target web (release); the whole gate app, scopes animating; DataTable not measurable (A34); peak_refresh_rate 60
- web: Pixel 8 Pro, Chrome, 120 Hz, 2026-12-05. Android 16; nsh package --target web (release); the whole gate app, scopes animating; DataTable not measurable (A34)
- windows: Windows 11 PC (RTX 4090), 60 Hz display, 2026-12-05. 5120x2160 at 60 Hz; Animation effects on; run while the PC was idle; dev host built with opt-level 3

| Target | Scenario | Hz | FPS | Frames | Frame p95 (ms) | Frame p99 (ms) | Over 8.33 ms | Drops | Verdict |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|
| android-60hz | Knob drag | 60 | — | 672 | 3.18 | 4.39 | 0.00% | 0.30% janky | pass |
| android-60hz | Fader drag | 60 | — | 543 | 2.72 | 3.69 | 0.00% | 0.18% janky | pass |
| android-60hz | Oscilloscope sweep | 60 | — | 537 | 4.97 | 5.63 | 0.00% | 0.37% janky | pass |
| android-60hz | Dialog open and close | 60 | — | 1414 | 5.96 | 7.39 | 0.53% | 1.63% janky | fail |
| android-60hz | DataTable scroll, 100,000 rows | 60 | — | 1274 | 2.46 | 2.91 | 0.00% | 0.24% janky | pass |
| android | Knob drag | 120 | — | 1201 | 2.72 | 3.24 | 0.00% | 0.25% janky | pass |
| android | Fader drag | 120 | — | 981 | 2.26 | 2.54 | 0.00% | 0.10% janky | pass |
| android | Oscilloscope sweep | 120 | — | 1100 | 4.68 | 4.97 | 0.00% | 0.73% janky | pass |
| android | Dialog open and close | 120 | — | 2737 | 5.85 | 7.06 | 0.16% | 1.64% janky | fail |
| android | DataTable scroll, 100,000 rows | 120 | — | 2526 | 2.03 | 2.50 | 0.00% | 0.16% janky | pass |
| ios | Knob drag | 60 | 60.0 | 352–1722 | 0.09 (worst window) | ≤ 0.13 | 0.00–0.00% | not observed | pass |
| ios | Fader drag | 60 | 60.0 | 350–1531 | 0.10 (worst window) | ≤ 0.16 | 0.00–0.00% | not observed | pass |
| ios | Oscilloscope sweep | 60 | 60.0 | 594–629 | 0.24 (worst window) | ≤ 0.34 | 0.00–0.00% | not observed | pass |
| ios | Dialog open and close | 60 | 60.0 | 1366–1448 | 0.61 (worst window) | ≤ 3.09 | 0.00–0.00% | not observed | pass |
| ios | DataTable scroll, 100,000 rows | 60 | 60.0 | 508–1151 | 0.39 (worst window) | ≤ 0.54 | 0.00–0.00% | not observed | pass |
| macos | Knob drag | 60 | 60.0 | 454–1669 | 1.33 (worst window) | ≤ 1.58 | 0.00–0.00% | not observed | pass |
| macos | Fader drag | 60 | 60.0 | 357–1460 | 1.32 (worst window) | ≤ 1.50 | 0.00–0.00% | not observed | pass |
| macos | Oscilloscope sweep | 60 | 60.0 | 587–628 | 1.60 (worst window) | ≤ 1.76 | 0.00–0.00% | not observed | pass |
| macos | Dialog open and close | 60 | 60.0 | 1119–1196 | 3.22 (worst window) | ≤ 5.88 | 0.00–0.00% | not observed | pass |
| macos | DataTable scroll, 100,000 rows | 60 | 59.8 | 1408–1511 | 2.22 (worst window) | ≤ 3.12 | 0.00–0.00% | not observed | pass |
| web-60hz | Knob drag | 60 | — | 1461 | — | — | — | 0.00% dropped | pass |
| web-60hz | Fader drag | 60 | — | 1383 | — | — | — | 0.00% dropped | pass |
| web-60hz | Oscilloscope sweep | 60 | — | 499 | — | — | — | 0.00% dropped | pass |
| web-60hz | Dialog open and close | 60 | — | 1242 | — | — | — | 0.08% dropped | pass |
| web | Knob drag | 120 | — | 2723 | — | — | — | 0.07% dropped | pass |
| web | Fader drag | 120 | — | 2606 | — | — | — | 0.04% dropped | pass |
| web | Oscilloscope sweep | 120 | — | 1000 | — | — | — | 0.00% dropped | pass |
| web | Dialog open and close | 120 | — | 2460 | — | — | — | 0.89% dropped | pass |
| windows | Knob drag | 60 | 60.0 | 405–1637 | 0.58 (worst window) | ≤ 1.33 | 0.00–0.00% | not observed | pass |
| windows | Fader drag | 60 | 59.9 | 320–1473 | 0.55 (worst window) | ≤ 0.82 | 0.00–0.00% | not observed | pass |
| windows | Oscilloscope sweep | 60 | 60.0 | 593–629 | 0.51 (worst window) | ≤ 1.40 | 0.00–0.00% | not observed | pass |
| windows | Dialog open and close | 60 | 60.0 | 1164–1258 | 1.42 (worst window) | ≤ 3.63 | 0.00–0.00% | not observed | pass |
| windows | DataTable scroll, 100,000 rows | 60 | 59.9 | 2048–2660 | 1.44 (worst window) | ≤ 4.11 | 0.00–0.00% | not observed | pass |
