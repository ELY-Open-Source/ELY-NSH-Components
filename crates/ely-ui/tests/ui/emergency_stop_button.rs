//! 2200 EmergencyStopButton: generated from compose; renders and answers its checks.

use ely_industry::{emergency_stop_button};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(emergency_stop_button().name("Line 3").halted(true).on_reset(move || said.set("reset".into())))))
}

#[test]
fn emergency_stop_button_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/E-stop Tripped/").unwrap(), "missing {}; on screen: {:?}", "label:/E-stop Tripped/", app.screen().texts());
    app.press("text:RESET E-STOP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:reset").unwrap(), "missing {}; on screen: {:?}", "text:said:reset", app.screen().texts());
}
