//! Whether NSH's number input can step its value, as its own step buttons decide; it only dims the glyph laid over each button.

/// NSH's `can_step` over the app's value: an empty field always steps; bounds that are not finite are none, a `max` below `min` is `min`; a step that is not positive is 1.
pub fn can_step(
    value: Option<f64>,
    step: f64,
    min: Option<f64>,
    max: Option<f64>,
    up: bool,
) -> bool {
    let Some(current) = value.filter(|v| v.is_finite()) else {
        return true;
    };
    let step = if step.is_finite() && step > 0.0 {
        step
    } else {
        1.0
    };
    let min = min.filter(|v| v.is_finite());
    let max = max.filter(|v| v.is_finite());
    let max = match (min, max) {
        (Some(min), Some(max)) if max < min => Some(min),
        _ => max,
    };
    let next = if up { current + step } else { current - step };
    let next = min.map_or(next, |min| next.max(min));
    let next = max.map_or(next, |max| next.min(max));
    if up { next > current } else { next < current }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_field_always_steps() {
        assert!(can_step(None, 1.0, Some(0.0), Some(0.0), true));
        assert!(can_step(None, 1.0, Some(0.0), Some(0.0), false));
    }

    #[test]
    fn a_step_that_would_not_move_the_value_cannot_run() {
        assert!(!can_step(Some(10.0), 1.0, Some(0.0), Some(10.0), true));
        assert!(!can_step(Some(0.0), 1.0, Some(0.0), None, false));
        assert!(!can_step(Some(12.0), 1.0, None, Some(10.0), true));
        assert!(can_step(Some(12.0), 1.0, None, Some(10.0), false));
        assert!(!can_step(Some(-3.0), 1.0, Some(0.0), None, false));
    }

    #[test]
    fn tiny_steps_and_odd_bounds_follow_nsh() {
        assert!(can_step(Some(0.0), 0.000_000_1, Some(0.0), Some(1.0), true));
        assert!(can_step(Some(2.0), -1.0, None, None, true));
        assert!(!can_step(Some(5.0), 1.0, Some(5.0), Some(3.0), true));
        assert!(can_step(Some(1.0), 1.0, Some(f64::NAN), None, false));
    }
}
