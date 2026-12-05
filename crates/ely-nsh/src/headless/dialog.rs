//! Dialog behavior: staying mounted through the exit animation, and when a dragged sheet closes.

use nsh_core::prelude::*;

use super::motion::{ENTER_MS, SETTLE_MS, animate, ease_in, ease_out};

const DISMISS_PT: f32 = 96.0;
const DISMISS_SPEED: f32 = 800.0;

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
            if open() {
                model.shown.set(true);
                model.pull.set(0.0);
                animate(model.presence, 1.0, ENTER_MS, ease_out());
            } else if model.shown.get_untracked() {
                match animate(model.presence, 0.0, SETTLE_MS, ease_in()) {
                    None => model.shown.set(false),
                    Some(end) => {
                        spawn(async move {
                            if end.await {
                                model.shown.set(false);
                            }
                        });
                    }
                }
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
        animate(self.pull, 0.0, SETTLE_MS, ease_out());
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
}
