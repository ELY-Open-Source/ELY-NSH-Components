//! Keys a control binds only while it has the keyboard focus.

use std::rc::Rc;

use nsh_core::{keymap::When, prelude::*};

pub(crate) fn bind_while<A: Copy + 'static>(
    active: impl Fn() -> bool + 'static,
    keys: &'static [(&'static str, A)],
    run: impl Fn(A) + 'static,
) {
    let run = Rc::new(run);
    effect(move || {
        if !active() {
            return;
        }
        for &(keystroke, action) in keys {
            let run = run.clone();
            on_key_with(
                keystroke,
                KeyOptions {
                    when: When::NotEditing,
                    repeat: true,
                },
                move |_| run(action),
            );
        }
    });
}
