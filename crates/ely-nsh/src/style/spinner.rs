//! Spinner: eight ticks on a ring, lit in turn while work of unknown length runs.

use std::f32::consts::{FRAC_PI_2, TAU};

use nsh_base::theme;
use nsh_core::{canvas::LineCap, prelude::*};

use super::{resolve, tokens::Size};
use crate::{copy, headless::press::cycle};

/// The props of [`Spinner`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SpinnerProps {
    /// What is in progress, for screen readers; empty says loading.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// Ticks around the ring.
pub const TICKS: usize = 8;
/// One turn: each tick lit for 120 ms.
const TURN_MS: f32 = 960.0;

/// The ring's diameter.
pub fn diameter(size: Size) -> f32 {
    match size {
        Size::Small => 16.0,
        Size::Default => 24.0,
        Size::Large => 32.0,
    }
}

/// The ticks of a ring of diameter `d` at (`x`, `y`) from its top-left, each lit by `phase`: the foreground when lit, the border otherwise.
pub fn ticks(mut p: Painter, phase: &AnimatedValue, x: f32, y: f32, d: f32) -> Painter {
    let t = theme();
    let (lit, dim) = (resolve(t.foreground), resolve(t.border));
    let (cx, cy, r) = (x + d / 2.0, y + d / 2.0, d / 2.0);
    let input: Vec<f32> = (0..=TICKS).map(|c| c as f32).collect();
    p = p.line_cap(LineCap::Butt).line_width(2.0);
    for i in 0..TICKS {
        let colors: Vec<_> = (0..=TICKS)
            .map(|c| if c % TICKS == i { lit } else { dim })
            .collect();
        let a = i as f32 / TICKS as f32 * TAU - FRAC_PI_2;
        let (s, c) = a.sin_cos();
        p = p
            .stroke_style(&phase.interpolate_colors(&input, &colors))
            .begin_path()
            .move_to(cx + c * r * 0.5, cy + s * r * 0.5)
            .line_to(cx + c * r, cy + s * r)
            .stroke();
    }
    p
}

/// The name screen readers hear: the label, or loading.
pub fn spoken(label: SharedString) -> SharedString {
    if label.is_empty() {
        SharedString::from(copy::LOADING)
    } else {
        label
    }
}

/// A progress bar with no value for screen readers; the turn runs on the UI thread and rests under reduced motion.
#[component]
pub fn Spinner(props: SpinnerProps) -> impl IntoElement {
    let phase = cycle(TICKS, TURN_MS);
    let d = move || diameter(props.size.get());
    canvas(move || ticks(Painter::new(), &phase, 0.0, 0.0, d()))
        .w(move || px(d()))
        .h(move || px(d()))
        .role(AccessibilityRole::Progressbar)
        .label(move || spoken(props.label.get()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_tick_is_lit_for_a_quick_step() {
        assert_eq!(TURN_MS / TICKS as f32, 120.0);
        for s in [Size::Small, Size::Default, Size::Large] {
            assert_eq!(diameter(s) % 4.0, 0.0);
        }
    }
}
