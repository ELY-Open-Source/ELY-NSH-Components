//! 0082 Toast: it shows when opened and reports its close after the fade when dismissed.

use std::time::{Duration, SystemTime};

use ely_base::{toast, tokens::motion};
use nsh_core::{prelude::*, time::Clock};

use crate::start_on;

#[component]
fn Probe() -> impl IntoElement {
    let (open, closed) = (signal(false), signal(0));
    view()
        .child(toast().open(open).title("stored").body("slot 04").dismiss("dismiss").on_close(move || {
            open.set(false);
            closed.update(|n| *n += 1);
        }))
        .child(ely_base::button().label("raise").on_press(move || open.set(true)))
        .child(text(move || format!("closed:{}", closed.get())))
}

#[test]
fn dismiss_closes_after_the_fade() {
    let (mut app, _) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    app.press("RAISE").unwrap();
    app.run_for(Duration::from_millis(motion::FAST as u64 + 20)).unwrap();
    assert!(app.shows("STORED"), "{:?}", app.screen().texts());
    app.press("label:dismiss").unwrap();
    app.run_for(Duration::from_millis(motion::BASE as u64 + 20)).unwrap();
    assert!(app.shows("closed:1"), "{:?}", app.screen().texts());
    assert!(!app.shows("STORED"), "{:?}", app.screen().texts());
}
