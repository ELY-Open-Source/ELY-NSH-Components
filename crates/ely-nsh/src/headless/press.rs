//! Press behavior beyond a plain press: a busy pulse, hold-to-confirm, and how long a copied mark stays.

use std::time::Duration;

use nsh_core::prelude::*;

use super::motion::{SETTLE_MS, animate, ease_in};

/// How long a hold-to-confirm press lasts before it confirms.
pub const HOLD_MS: f32 = 800.0;
/// One sweep of the busy pulse across its three cells.
pub const BUSY_MS: f32 = 720.0;
/// How long a copied mark stays before the button returns to rest.
pub const COPIED_MS: u64 = 1600;

/// The busy pulse: three cells lit in turn; see [`cycle`].
pub fn busy_phase() -> AnimatedValue {
    cycle(3, BUSY_MS)
}

/// The brightness of cell `i` of the busy pulse.
pub fn busy_cell(phase: &AnimatedValue, i: usize) -> AnimatedNode {
    cycle_cell(phase, i, 3, 0.3)
}

/// A loop that lights `cells` in turn, one sweep per `ms`; it follows reduced motion as it changes, resting on the first cell while it is on.
pub fn cycle(cells: usize, ms: f32) -> AnimatedValue {
    let phase = animated_value(0.0);
    effect(move || {
        if reduce_motion() {
            phase.set(0.0);
        } else {
            phase.keyframes(
                [Keyframe::new(0.0), Keyframe::new(cells as f32)],
                KeyframeTiming::new(ms)
                    .easing(Easing::Steps(cells as u32, StepPosition::JumpEnd))
                    .iterations(None),
            );
        }
    });
    phase
}

/// The brightness of cell `i` of a [`cycle`] over `cells`: 1 while lit, `dim` otherwise.
pub fn cycle_cell(phase: &AnimatedValue, i: usize, cells: usize, dim: f32) -> AnimatedNode {
    let input: Vec<f32> = (0..=cells).map(|c| c as f32).collect();
    let output: Vec<f32> = (0..=cells)
        .map(|c| if c % cells == i { 1.0 } else { dim })
        .collect();
    phase.interpolate(&input, &output)
}

/// Hold-to-confirm: `fill` runs to 1 over [`HOLD_MS`] while held (under reduced motion it lands at once and a timer keeps time); letting go early drains it and nothing happens.
#[derive(Clone, Copy)]
pub struct HoldModel {
    pub fill: AnimatedValue,
    /// A fill is running.
    pub running: Signal<bool>,
    /// A pointer or a held Enter or Space went down (NSH sends both as a press-down), so the press that ends it is not a screen reader's.
    pointer: Signal<bool>,
    /// The running hold is timed by a timer (reduced motion when it started), not by the fill; decided once per hold.
    timed: Signal<bool>,
    /// Bumped by each start and each early release; a reduced-motion timer confirms only if it is still current.
    round: Signal<u64>,
}

impl Default for HoldModel {
    fn default() -> Self {
        Self {
            fill: animated_value(0.0),
            running: signal(false),
            pointer: signal(false),
            timed: signal(false),
            round: signal(0),
        }
    }
}

impl HoldModel {
    /// Starts the fill; `confirm` runs only if it reaches the end.
    fn start(&self, confirm: impl Fn() + 'static) {
        if self.running.get_untracked() {
            return;
        }
        self.running.set(true);
        let round = self.round.get_untracked() + 1;
        self.round.set(round);
        let (fill, running, rounds) = (self.fill, self.running, self.round);
        self.timed.set(reduce_motion());
        if self.timed.get_untracked() {
            // The held state lands at once; a timer, not the fill, keeps the hold's length.
            fill.set(1.0);
            set_timeout(Duration::from_millis(HOLD_MS as u64), move || {
                if rounds.get_untracked() == round && running.get_untracked() {
                    running.set(false);
                    log::info!(target: "ely_nsh::hold", "held to the end; confirmed");
                    confirm();
                    fill.set(0.0);
                }
            });
            return;
        }
        let end = fill.timing(1.0, HOLD_MS, Easing::Linear);
        spawn(async move {
            let held = end.await;
            running.set(false);
            if held {
                log::info!(target: "ely_nsh::hold", "held to the end; confirmed");
                confirm();
                animate(fill, 0.0, SETTLE_MS, ease_in());
            }
        });
    }

    /// A pointer or a key went down: the fill starts.
    pub fn press_down(&self, confirm: impl Fn() + 'static) {
        // A held key may repeat its press-down; one hold confirms once.
        if self.pointer.get_untracked() {
            return;
        }
        self.pointer.set(true);
        self.start(confirm);
    }

    /// Let go, or cancelled: an unfinished fill drains, which stops it from confirming.
    // The pointer mark clears after this event's `on_press`; a long press sends none, which would leave it set.
    pub fn release(&self) {
        if self.running.get_untracked() {
            self.round.update(|r| *r += 1);
            if self.timed.get_untracked() {
                self.running.set(false);
                self.fill.set(0.0);
            } else {
                animate(self.fill, 0.0, SETTLE_MS, ease_in());
            }
        }
        let pointer = self.pointer;
        spawn(async move { pointer.set(false) });
    }

    /// A press ended: one with no press-down before it (a screen reader's) runs the whole fill, a second one cancels it.
    pub fn press(&self, confirm: impl Fn() + 'static) {
        if self.pointer.get_untracked() {
            self.pointer.set(false);
        } else if self.running.get_untracked() {
            self.release();
        } else {
            self.start(confirm);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::headless::motion::{QUICK_MS, RANGE_MS};

    #[test]
    fn feedback_durations_are_motion_durations_and_the_hold_is_longer() {
        assert!(RANGE_MS.contains(&QUICK_MS) && RANGE_MS.contains(&SETTLE_MS));
        assert!(
            HOLD_MS > *RANGE_MS.end(),
            "a hold is a deliberate act, not a transition"
        );
        assert_eq!(BUSY_MS % 3.0, 0.0);
    }
}
