# Motion and performance

This document sets the frame budget, the animation rules and the way both are measured. Every interactive component follows it.

## Frame budget

A 120 Hz display or faster gets 120 FPS. A frame takes 8.33 ms at most. A 60 Hz display gets a locked 60 FPS. Frame pacing follows the real refresh rate of the display, including ProMotion and Android variable refresh. Components never assume a fixed rate.

| Display | Frame rate | Frame budget |
| --- | --- | --- |
| 120 Hz and above | 120 FPS | 8.33 ms |
| 60 Hz | 60 FPS, locked | 16.67 ms (judged at 8.33 ms, TASKS.md A31) |

## Threads

Animation, scrolling, dragging, and knob and fader input resolve on the compositor or render thread. During animation there is no layout reflow, no main-thread allocation and no synchronous IO. Work that needs any of these finishes before the animation starts.

| Input | Mechanism | Source |
| --- | --- | --- |
| Knob and fader drags | `pan_values` + `interpolate` / `diff_clamp` on the UI thread | `headless/drag.rs`, TASKS.md A9 |
| State changes | `AnimatedValue::timing` | `headless/motion.rs` `animate` |
| Canvas colors | resolved inside the drawing closure | `style/mod.rs` `resolve` |

## Long lists

Long lists are virtualized. DataTable and VirtualList draw only visible rows. A list of 100,000 rows meets the same frame budget as a list of ten.

## Durations

Every state change animates on NSH animation primitives, 80 to 240 ms. Quick is 120 ms: press, hover, focus. Settle is 160 ms: detent snaps and exits. Enter is 200 ms: panels and overlays. Arrivals ease out. Departures ease in.

| Token | Value | Use |
| --- | --- | --- |
| `RANGE_MS` | 80–240 ms | every duration |
| `QUICK_MS` | 120 ms | press, hover, focus, held controls |
| `SETTLE_MS` | 160 ms | detent snaps, settling sheets, exits |
| `ENTER_MS` | 200 ms | panels and overlays coming in |
| `ease_out()` | cubic, out | arriving, settling |
| `ease_in()` | cubic, in | leaving |

## Detents

Knobs and faders snap to detents. The snap settles in 160 ms. Dragging follows the pointer on the UI thread. The value reads in monospace and lands on the detent.

## Reduced motion

With reduce-motion on, values land at once. No duration runs. State still changes.

## Measurement

The metric is the share of frames over 8.33 ms. It stays below 1%. That implies p95 at 8.33 ms or less and p99 at 11 ms or less. The tool tools/bench measures on each target and writes results to docs/perf. A run over the limit fails.

| Target | Per-frame source | Reference |
| --- | --- | --- |
| macOS, Linux, Windows, iOS | NSH `--fps` sliding window | TASKS.md A24 |
| Android | HWUI `gfxinfo framestats` | TASKS.md A24 |
| Web | Chrome trace `PipelineReporter` | TASKS.md A24 |

Readings: `docs/perf/`.
