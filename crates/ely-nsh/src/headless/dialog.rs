//! Dialog behavior: staying mounted through the exit animation, and when a dragged sheet closes.

use nsh_core::prelude::*;

pub const ENTER_MS: f32 = 200.0;
pub const EXIT_MS: f32 = 160.0;
pub const SETTLE_MS: f32 = 160.0;
const DISMISS_PT: f32 = 96.0;
const DISMISS_SPEED: f32 = 800.0;

fn ease(out: bool) -> Easing {
    Easing::Curve(Curve::Cubic, if out { EaseMode::Out } else { EaseMode::In })
}

/// `shown` keeps the modal mounted until `presence` has gone back to 0; `pull` is a sheet's drag.
#[derive(Clone, Copy)]
pub struct DialogModel {
    pub shown: Signal<bool>,
    pub presence: AnimatedValue,
    pub pull: AnimatedValue,
}

/// Whether a sheet let go after `down` points at `speed` points per second closes.
pub fn dismisses(down: f32, speed: f32) -> bool {
    down > DISMISS_PT || speed > DISMISS_SPEED
}

impl DialogModel {
    pub fn new(open: impl Fn() -> bool + 'static) -> Self {
        let model = Self {
            shown: signal(untracked(&open)),
            presence: animated_value(0.0),
            pull: animated_value(0.0),
        };
        effect(move || {
            let (open, still) = (open(), reduce_motion());
            if open {
                model.shown.set(true);
                model.pull.set(0.0);
                if still {
                    model.presence.set(1.0);
                } else {
                    model.presence.timing(1.0, ENTER_MS, ease(true));
                }
            } else if model.shown.get_untracked() {
                if still {
                    model.presence.set(0.0);
                    model.shown.set(false);
                    return;
                }
                let end = model.presence.timing(0.0, EXIT_MS, ease(false));
                spawn(async move {
                    if end.await {
                        model.shown.set(false);
                    }
                });
            }
        });
        model
    }

    /// A sheet was let go: `close` runs when the drag says so, else the sheet settles back.
    pub fn release(&self, e: &PanEvent, close: impl Fn()) {
        let Some(down) = e.value_y else {
            log::error!(target: "ely_nsh::dialog", "a sheet pan ended without its bound value; the sheet stays open");
            self.settle();
            return;
        };
        self.pull.set(down.max(0.0));
        if !e.cancelled && dismisses(down, e.velocity_y) {
            close();
        } else {
            self.settle();
        }
    }

    fn settle(&self) {
        if reduce_motion() {
            self.pull.set(0.0);
        } else {
            self.pull.timing(0.0, SETTLE_MS, ease(true));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_far_or_fast_drag_closes_the_sheet() {
        assert!(dismisses(120.0, 0.0));
        assert!(dismisses(10.0, 1200.0));
        assert!(!dismisses(40.0, 300.0));
    }

    #[test]
    fn motion_stays_in_range() {
        for ms in [ENTER_MS, EXIT_MS, SETTLE_MS] {
            assert!((80.0..=240.0).contains(&ms));
        }
    }
}
