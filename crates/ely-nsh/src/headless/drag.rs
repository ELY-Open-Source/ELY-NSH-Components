//! A value dragged vertically on the UI thread, with magnetic detents, keys and accessibility.

use std::rc::Rc;

use nsh_core::{AccessibilityActionDef, AccessibilityValue, prelude::*};

use super::{keys::bind_while, range::ValueRange};

pub const SETTLE_MS: f32 = 160.0;
const HOLD_MS: f32 = 120.0;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Key {
    Up,
    Down,
    PageUp,
    PageDown,
    Home,
    End,
}

const KEYS: &[(&str, Key)] = &[
    ("up", Key::Up),
    ("right", Key::Up),
    ("down", Key::Down),
    ("left", Key::Down),
    ("pageup", Key::PageUp),
    ("pagedown", Key::PageDown),
    ("home", Key::Home),
    ("end", Key::End),
];

/// The drag offset in points: `-travel` at `max`, 0 at `min`.
#[derive(Clone, Copy)]
pub struct DragModel {
    pub drag: AnimatedValue,
    pub held: AnimatedValue,
    pub current: Signal<f64>,
    pub focused: Signal<bool>,
}

fn offset(range: ValueRange, travel: f32, value: f64) -> f32 {
    -range.fraction(value) * travel
}

impl DragModel {
    pub fn new(range: ValueRange, travel: f32, value: f64) -> Self {
        let value = range.snap(value);
        Self {
            drag: animated_value(offset(range, travel, value)),
            held: animated_value(0.0),
            current: signal(value),
            focused: signal(false),
        }
    }

    /// The fraction of the range, held flat at each detent, evaluated on the UI thread.
    pub fn fraction(&self, range: ValueRange, travel: f32) -> AnimatedNode {
        let (xs, ys) = range.curve(travel);
        self.drag.interpolate(&xs, &ys)
    }

    pub fn go(&self, range: ValueRange, travel: f32, value: f64, animate: bool) {
        let value = range.snap(value);
        let to = offset(range, travel, value);
        if animate && !reduce_motion() {
            self.drag
                .timing(to, SETTLE_MS, Easing::Curve(Curve::Cubic, EaseMode::Out));
        } else {
            self.drag.set(to);
        }
        self.current.set(value);
    }

    fn hold(&self, on: bool) {
        let to = if on { 1.0 } else { 0.0 };
        if reduce_motion() {
            self.held.set(to);
        } else {
            self.held.timing(to, HOLD_MS, Easing::EaseOut);
        }
    }

    fn release(&self, range: ValueRange, travel: f32, e: &PanEvent) -> Option<f64> {
        let Some(raw) = e.value_y else {
            log::error!(target: "ely_nsh::drag", "a pan ended without its bound value; the control stays at {}", self.current.get_untracked());
            return None;
        };
        self.drag.set(raw.clamp(-travel, 0.0));
        (!e.cancelled).then(|| range.value_at(-raw / travel))
    }

    /// Attaches drags, keys and accessibility to `view`; `change` hears each settled value.
    pub fn bind(
        self,
        view: View,
        range: impl Fn() -> ValueRange + Copy + 'static,
        travel: impl Fn() -> f32 + Copy + 'static,
        label: impl IntoReactive<SharedString>,
        change: impl Fn(f64) + 'static,
    ) -> View {
        let change = Rc::new(change);
        let settle = move |value: f64| {
            let before = self.current.get_untracked();
            self.go(range(), travel(), value, true);
            let after = self.current.get_untracked();
            if after != before {
                change(after);
            }
        };
        let keyed = settle.clone();
        let step = Rc::new(move |key: Key| {
            let range = range();
            let now = self.current.get_untracked();
            keyed(match key {
                Key::Up => now + range.key_step(),
                Key::Down => now - range.key_step(),
                Key::PageUp => now + range.page_step(),
                Key::PageDown => now - range.page_step(),
                Key::Home => range.min(),
                Key::End => range.max(),
            });
        });
        bind_while(move || self.focused.get(), KEYS, {
            let step = step.clone();
            move |key| step(key)
        });
        view.pan_values(None, Some(&self.drag))
            .on_pan_start(move |_: &PanEvent| self.hold(true))
            .on_pan_end(move |e: &PanEvent| {
                self.hold(false);
                let (range, travel) = (range(), travel());
                match self.release(range, travel, e) {
                    Some(value) => settle(value),
                    None => self.go(range, travel, self.current.get_untracked(), true),
                }
            })
            .focusable(true)
            .on_focus(move || self.focused.set(true))
            .on_blur(move || self.focused.set(false))
            .role(AccessibilityRole::Adjustable)
            .label(label)
            .accessibility_value(move || {
                let range = range();
                Some(AccessibilityValue {
                    min: Some(range.min() as f32),
                    max: Some(range.max() as f32),
                    now: Some(self.current.get() as f32),
                    text: None,
                })
            })
            .accessibility_actions(vec![
                AccessibilityActionDef {
                    name: "increment".into(),
                    label: None,
                },
                AccessibilityActionDef {
                    name: "decrement".into(),
                    label: None,
                },
            ])
            .on_accessibility_action(move |name: &str| match name {
                "increment" => step(Key::Up),
                "decrement" => step(Key::Down),
                _ => {}
            })
    }
}
