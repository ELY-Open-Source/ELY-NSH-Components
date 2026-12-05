# Design spec

This document sets the visual and interaction rules for every component. Each component follows it. Where a component and this document differ, the component changes.

## Layout

Content sits on one ground. No box inside a box. No nested cards. No extra dividers. Hierarchy comes from alignment and spacing. Everything snaps to a 4px grid. Lines are 1px. Padding and margins are 1.5 times a regular page. A screen shows only what the task needs: no slogans, no subtitles, no secondary labels, no explanatory text.

| Token | Value | Source |
| --- | --- | --- |
| `GRID` | 4 pt | `style/tokens.rs` |
| `LINE` | 1 pt | `style/tokens.rs` |
| `SPACE_SMALL` / `SPACE` / `SPACE_LARGE` | 12 / 24 / 36 pt (8 / 16 / 24 × 1.5) | `style/tokens.rs` |
| `RADIUS` / `RADIUS_LARGE` | 2 / 8 pt | `style/tokens.rs` |

## Type

Geist carries all text. Geist Mono carries all numbers. Labels are uppercase and small. Titles are bold and dark. Body text is light and lighter in tone. Values are monospace or segment digits. Each role has one size and one weight per size step: Default, Small, Large.

| Role | Function | Face | Size / leading | Weight | Color |
| --- | --- | --- | --- | --- | --- |
| label | `typography::label` | Geist, uppercase, tracking 0.08 em | 10 / 12 pt | Medium | `muted-foreground` |
| title | `typography::title` | Geist | 16 / 24 pt | Bold | `foreground` |
| body | `typography::body` | Geist | 14 / 20 pt | Light | `muted-foreground` |
| value | `typography::value` | Geist Mono, tabular figures | 14 / 20 pt | Regular | `foreground` |

Scale: 10, 12, 14, 16, 24, 40 pt on leadings 12, 16, 20, 24, 32, 48 pt. Fonts: `crates/ely-nsh/assets/fonts`, SIL OFL 1.1 (`OFL.txt`).

## Color

Each theme has one monochrome ground and one accent. The accent marks state and focus, never decoration. Body text keeps a 4.5:1 contrast ratio against its ground. Graphics and control edges keep 3:1. Light and dark pass the same floors. No gradients.

## Physical controls

Controls are physical. Knobs turn. Faders slide. Toggles flip. LEDs show state. Pads sit on a grid. Each control has a visible travel, a detent where it snaps, and a value in monospace. When a physical control exists for the job, use it before a flat widget.

## Prohibitions

No gradients. No high saturation. No neon. No heavy shadows. No shadowed cards. No decorative illustration. Radius is 8px at most. Fonts are open source only: Geist and Geist Mono, SIL OFL 1.1. No Teenage Engineering trademarks, product names or proprietary fonts. No copy of any Teenage Engineering product interface.

## Controls shown by intent

Secondary actions stay hidden until the user shows intent. Intent is hover, focus inside the region, a press, or a scroll that brings the region near. Hidden actions keep their space, so nothing shifts when they appear. Keyboard focus reveals them like hover does.

| Piece | Value | Source |
| --- | --- | --- |
| Region | NSH style group | `headless/intent.rs` `region` |
| Reveal | hover, focus within, active, `near()` | `headless/intent.rs` `secondary` |
| Near | region crosses the viewport's middle third | `headless/intent.rs` `near` |
| Fade | 120 ms | `headless/motion.rs` `QUICK_MS` |

## Desktop menus

A submenu opens 150 ms after the pointer rests on its parent. It closes 300 ms after the pointer leaves. While the pointer moves toward an open submenu inside the safe triangle, the menu stays open. The triangle runs from the pointer to the submenu's near edge.

| Piece | Value | Source |
| --- | --- | --- |
| Open delay | 150 ms | `headless/menu.rs` |
| Close delay | 300 ms | `headless/menu.rs` |
| Safe triangle | last pointer position, submenu's near top and bottom corners | `headless/menu.rs` |
| Keys | ↑ ↓ wrap, Home, End, → open, ← close, Enter / Space select, Escape close | `headless/menu.rs` |

## Desktop and phone

Desktop uses hover, a precise pointer and small targets. Phone uses touch and has no hover. Off desktop, on phones, tablets and phone-width browsers, the pressable box of every control is at least 44 pt, with the drawing centered in it. Desktop keeps the drawn size. Knobs and faders meet the same floor.

| Piece | Value | Source |
| --- | --- | --- |
| Touch target | 44 pt | `style/adapt.rs` `TOUCH_TARGET` |
| Pressable box | at least 44 pt off desktop, drawing centered; drawn size on desktop | `style/adapt.rs` `touch_target` |
| Sizes | `Default`, `Small`, `Large` | `style/tokens.rs` `Size` |

## Acceptance

A visual passes only on real rendering. Run the component in a browser and on each target, then take screenshots. Check alignment, wrapping, whitespace and overlap by eye, in light and dark. Computed values do not count as proof. A failed screenshot blocks the item.
