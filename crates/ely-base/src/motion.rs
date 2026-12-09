//! Motion from the `motion` tokens (R3, R4), off while the system reduces motion.

use nsh_core::prelude::*;

use crate::tokens::motion;

/// A duration that is 0 while the system reduces motion.
pub fn duration(ms: f32) -> impl Fn() -> f32 + 'static {
    move || if reduce_motion() { 0.0 } else { ms }
}

/// Moves `value` to `to` over `ms` along `easing`; sets it at once under reduce motion.
pub fn animate(value: &AnimatedValue, to: f32, ms: f32, easing: Easing) {
    if reduce_motion() {
        value.set(to);
    } else {
        value.timing(to, ms, easing);
    }
}

/// Colors of a discrete state change (hover, press, focus) over `FAST` along `OUT` (R4).
pub fn state_transition<S: Styled>(element: S) -> S {
    let Easing::Bezier(x1, y1, x2, y2) = motion::OUT else {
        unreachable!("motion::OUT is a cubic Bézier")
    };
    element
        .transition_colors()
        .duration(duration(motion::FAST))
        .ease_bezier(x1, y1, x2, y2)
}
