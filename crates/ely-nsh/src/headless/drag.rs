//! A value dragged along one axis on the UI thread, with magnetic detents, keys and accessibility.

use std::rc::Rc;

use nsh_core::{AccessibilityActionDef, AccessibilityValue, geometry::Axis, prelude::*};

use super::{
    keys::bind_while,
    motion::{QUICK_MS, SETTLE_MS, animate, ease_out},
    range::ValueRange,
};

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

/// The drag offset in points, 0 at `min`: `-travel` at `max` dragged up, `travel` dragged right.
#[derive(Clone, Copy)]
pub struct DragModel {
    pub drag: AnimatedValue,
    pub held: AnimatedValue,
    pub current: Signal<f64>,
    pub focused: Signal<bool>,
    dragging: Signal<bool>,
    axis: Axis,
    ease_ms: f32,
}

fn sign(axis: Axis) -> f32 {
    match axis {
        Axis::Vertical => -1.0,
        Axis::Horizontal => 1.0,
    }
}

fn offset(axis: Axis, range: ValueRange, travel: f32, value: f64) -> f32 {
    sign(axis) * range.fraction(value) * travel
}

impl DragModel {
    pub fn new(axis: Axis, range: ValueRange, travel: f32, value: f64) -> Self {
        let value = range.snap(value);
        Self {
            drag: animated_value(offset(axis, range, travel, value)),
            held: animated_value(0.0),
            current: signal(value),
            focused: signal(false),
            dragging: signal(false),
            axis,
            ease_ms: SETTLE_MS,
        }
    }

    /// The model easing to each new value over `ms` instead of the settle time.
    pub fn eased_over(self, ms: f32) -> Self {
        Self {
            ease_ms: ms,
            ..self
        }
    }

    /// The fraction of the range, held flat at each detent, evaluated on the UI thread.
    pub fn fraction(&self, range: ValueRange, travel: f32) -> AnimatedNode {
        let (mut xs, mut ys) = range.curve(travel);
        if self.axis == Axis::Horizontal {
            xs = xs.iter().rev().map(|x| -x).collect();
            ys.reverse();
        }
        self.drag.interpolate(&xs, &ys)
    }

    pub fn go(&self, range: ValueRange, travel: f32, value: f64, eased: bool) {
        let value = range.snap(value);
        let to = offset(self.axis, range, travel, value);
        if eased {
            animate(self.drag, to, self.ease_ms, ease_out());
        } else {
            self.drag.set(to);
        }
        self.current.set(value);
    }

    fn hold(&self, on: bool) {
        let to = if on { 1.0 } else { 0.0 };
        animate(self.held, to, QUICK_MS, ease_out());
    }

    fn release(&self, range: ValueRange, travel: f32, e: &PanEvent) -> Option<f64> {
        let bound = match self.axis {
            Axis::Vertical => e.value_y,
            Axis::Horizontal => e.value_x,
        };
        let Some(raw) = bound else {
            log::error!(target: "ely_nsh::drag", "a pan ended without its bound value; the control stays at {}", self.current.get_untracked());
            return None;
        };
        let along = (sign(self.axis) * raw).clamp(0.0, travel);
        self.drag.set(sign(self.axis) * along);
        (!e.cancelled).then(|| range.value_at(along / travel))
    }

    /// Attaches drags, keys and accessibility to `view`. It shows the app's `value`, except a drag shows its own until the app answers its change; keys and accessibility steps ask from the app's value; `disabled` stops all of them.
    #[allow(clippy::too_many_arguments)]
    pub fn bind(
        self,
        view: View,
        range: impl Fn() -> ValueRange + Copy + 'static,
        travel: impl Fn() -> f32 + Copy + 'static,
        label: impl IntoReactive<SharedString>,
        value: impl Fn() -> f64 + Copy + 'static,
        disabled: impl Fn() -> bool + Copy + 'static,
        change: impl Fn(f64) + 'static,
    ) -> View {
        let follow = move |eased: bool| {
            let (range, travel) = (range(), travel());
            let to = range.snap(value());
            self.go(
                range,
                travel,
                to,
                eased && to != self.current.get_untracked(),
            );
        };
        effect(move || {
            let (range, travel) = (range(), travel());
            let to = range.snap(value());
            if !self.dragging.get_untracked() {
                untracked(|| self.go(range, travel, to, to != self.current.get_untracked()));
            }
        });
        let change = Rc::new(change);
        let ask = {
            let change = change.clone();
            move |to: f64| {
                let range = range();
                let to = range.snap(to);
                if to != range.snap(value()) {
                    change(to);
                }
            }
        };
        let step = Rc::new(move |key: Key| {
            if disabled() {
                return;
            }
            let range = range();
            let now = range.snap(value());
            ask(match key {
                Key::Up => now + range.key_step(),
                Key::Down => now - range.key_step(),
                Key::PageUp => now + range.page_step(),
                Key::PageDown => now - range.page_step(),
                Key::Home => range.min(),
                Key::End => range.max(),
            });
        });
        bind_while(move || self.focused.get() && !disabled(), KEYS, {
            let step = step.clone();
            move |key| step(key)
        });
        let (x, y) = match self.axis {
            Axis::Vertical => (None, Some(&self.drag)),
            Axis::Horizontal => (Some(&self.drag), None),
        };
        view.pan_values(x, y)
            .on_pan_start(move |_: &PanEvent| {
                self.dragging.set(true);
                self.hold(true);
            })
            .on_pan_end(move |e: &PanEvent| {
                self.hold(false);
                self.dragging.set(false);
                let (range, travel) = (range(), travel());
                let released = self.release(range, travel, e);
                match released.filter(|_| !disabled()) {
                    Some(to) => {
                        self.go(range, travel, to, true);
                        let to = range.snap(to);
                        if to != range.snap(value()) {
                            change(to);
                            after_answer(move || {
                                if !self.dragging.get_untracked() {
                                    follow(true);
                                }
                            });
                        }
                    }
                    None => follow(true),
                }
            })
            .focusable(move || !disabled())
            .on_focus(move || self.focused.set(true))
            .on_blur(move || self.focused.set(false))
            .style_when(disabled, |s| s.pointer_events(PointerEvents::None))
            .role(AccessibilityRole::Adjustable)
            .label(label)
            .accessibility_state(move || AccessibilityState {
                disabled: disabled(),
                ..Default::default()
            })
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
