//! Oscilloscope behavior: the sweep loop, the signal's sanitizing, and what screen readers hear.

use std::{cell::RefCell, rc::Rc};

use nsh_core::prelude::*;

pub const MAX_SAMPLES: usize = 512;
const FALLBACK_CYCLES: f32 = 1.0;

/// A phase that sweeps 0 → 1 once a period on the UI thread; it rests at 0 with no rate or with reduced motion.
#[derive(Clone, Copy)]
pub struct Sweep {
    pub phase: AnimatedValue,
}

impl Sweep {
    pub fn new(rate: impl Fn() -> f64 + 'static) -> Self {
        let phase = animated_value(0.0);
        let running: Rc<RefCell<Option<Animation>>> = Rc::default();
        effect({
            let running = running.clone();
            move || {
                let (rate, still) = (rate(), reduce_motion());
                if let Some(old) = running.borrow_mut().take() {
                    old.stop();
                }
                phase.set(0.0);
                if still || !rate.is_finite() || rate <= 0.0 {
                    return;
                }
                let sweep = Animation::timing(
                    &phase,
                    1.0,
                    Timing::new((1000.0 / rate) as f32, Easing::Linear),
                )
                .looped(None);
                let _ = sweep.start();
                *running.borrow_mut() = Some(sweep);
            }
        });
        cleanup(move || {
            if let Some(sweep) = running.borrow_mut().take() {
                sweep.stop();
            }
        });
        Self { phase }
    }
}

/// The samples a trace may draw: finite, within -1..=1, at most [`MAX_SAMPLES`].
pub fn samples(raw: &[f64]) -> Vec<f32> {
    if raw.len() > MAX_SAMPLES || raw.iter().any(|s| !s.is_finite()) {
        log::warn!(target: "ely_nsh::oscilloscope", "{} samples given: non-finite ones draw at 0, past {MAX_SAMPLES} are dropped", raw.len());
    }
    raw.iter()
        .take(MAX_SAMPLES)
        .map(|&s| {
            if s.is_finite() {
                s.clamp(-1.0, 1.0) as f32
            } else {
                0.0
            }
        })
        .collect()
}

/// Periods across the screen; one when the app gives none that is finite and positive.
pub fn cycles(raw: f64) -> f32 {
    if raw.is_finite() && raw > 0.0 {
        return raw as f32;
    }
    log::warn!(target: "ely_nsh::oscilloscope", "cycles {raw} is not finite and positive; drawing {FALLBACK_CYCLES}");
    FALLBACK_CYCLES
}

/// A scope is a picture to assistive technologies, named by its label.
pub fn bind(view: View, label: impl IntoReactive<SharedString>) -> View {
    view.role(AccessibilityRole::Image).label(label)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_are_finite_clamped_and_capped() {
        assert_eq!(
            samples(&[0.5, f64::NAN, 3.0, -9.0, f64::INFINITY]),
            vec![0.5, 0.0, 1.0, -1.0, 0.0]
        );
        assert_eq!(samples(&vec![0.1; 900]).len(), MAX_SAMPLES);
    }

    #[test]
    fn cycles_fall_back_when_not_finite_and_positive() {
        assert_eq!(cycles(2.5), 2.5);
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(cycles(bad), FALLBACK_CYCLES);
        }
    }
}
