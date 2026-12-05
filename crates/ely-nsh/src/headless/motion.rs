//! Motion: state changes run on NSH's animation primitives in 80–240 ms; with reduced motion they land at once.

use std::ops::RangeInclusive;

use nsh_core::{element::AnimationEnd, prelude::*};

/// Every duration stays in this range.
pub const RANGE_MS: RangeInclusive<f32> = 80.0..=240.0;
/// Press feedback, hover, focus rings, held controls.
pub const QUICK_MS: f32 = 120.0;
/// Detent snaps, settling sheets, exits.
pub const SETTLE_MS: f32 = 160.0;
/// Panels and overlays coming in.
pub const ENTER_MS: f32 = 200.0;

/// Decelerating: arriving and settling.
pub fn ease_out() -> Easing {
    Easing::Curve(Curve::Cubic, EaseMode::Out)
}

/// Accelerating: leaving.
pub fn ease_in() -> Easing {
    Easing::Curve(Curve::Cubic, EaseMode::In)
}

/// Moves `value` to `to` on the UI thread, or sets it at once under reduced motion; `None` means it already landed.
pub fn animate(value: AnimatedValue, to: f32, ms: f32, easing: Easing) -> Option<AnimationEnd> {
    debug_assert!(RANGE_MS.contains(&ms), "{ms} ms is outside 80–240 ms");
    if reduce_motion() {
        value.set(to);
        return None;
    }
    Some(value.timing(to, ms, easing))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_stay_in_range() {
        for ms in [QUICK_MS, SETTLE_MS, ENTER_MS] {
            assert!(RANGE_MS.contains(&ms), "{ms} ms");
        }
    }
}
