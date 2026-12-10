//! 1602 SignalStrength: generated from compose; renders and answers its checks.

use ely_home::{signal_strength};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(signal_strength().bars(1).dbm("-88"))))
}

#[test]
fn signal_strength_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:WEAK").unwrap(), "missing {}; on screen: {:?}", "text:WEAK", app.screen().texts());
}
