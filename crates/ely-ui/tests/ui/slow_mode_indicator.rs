//! 1918 SlowModeIndicator: generated from compose; renders and answers its checks.

use ely_social::{slow_mode_indicator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(slow_mode_indicator().interval(30).remaining(12.0))))
}

#[test]
fn slow_mode_indicator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/30/").unwrap(), "missing {}; on screen: {:?}", "text:/30/", app.screen().texts());
}
