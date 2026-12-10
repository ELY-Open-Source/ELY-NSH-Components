//! 1531 NightModeToggle: generated from compose; renders and answers its checks.

use ely_home::{night_mode_toggle};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(night_mode_toggle().from("22:30").to("06:30"))))
}

#[test]
fn night_mode_toggle_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Starts at/i").unwrap(), "missing {}; on screen: {:?}", "label:/Starts at/i", app.screen().texts());
}
