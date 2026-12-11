//! 2342 PcsControl: generated from compose; renders and answers its checks.

use ely_energy::{PcsControlEvent, pcs_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pcs_control().active(-800.0).reactive(120.0).on_apply(move |e: &PcsControlEvent| if let PcsControlEvent::Apply(p, q) = e { said.set(format!("apply {p} {q}").into()) }))))
}

#[test]
fn pcs_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:APPLY SETPOINT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:apply -800 120").unwrap(), "missing {}; on screen: {:?}", "text:said:apply -800 120", app.screen().texts());
}
