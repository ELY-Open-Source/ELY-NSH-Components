//! 2355 BalancingStatus: generated from compose; renders and answers its checks.

use ely_energy::{balancing_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(balancing_status().spread("38").running(true).checked(true).on_auto(move |b: &bool| said.set(format!("auto {b}").into())))))
}

#[test]
fn balancing_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Balancing active Balancing/i").unwrap(), "missing {}; on screen: {:?}", "label:/Balancing active Balancing/i", app.screen().texts());
    app.press("label:Auto balancing").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:auto false").unwrap(), "missing {}; on screen: {:?}", "text:said:auto false", app.screen().texts());
}
