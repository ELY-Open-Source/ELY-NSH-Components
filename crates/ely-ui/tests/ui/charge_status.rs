//! 1691 ChargeStatus: generated from compose; renders and answers its checks.

use ely_car::{charge_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(charge_status().charge(0.54).charging(true).on_stop(move || said.set("stop".into())))))
}

#[test]
fn charge_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:STOP CHARGING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:stop").unwrap(), "missing {}; on screen: {:?}", "text:said:stop", app.screen().texts());
}
