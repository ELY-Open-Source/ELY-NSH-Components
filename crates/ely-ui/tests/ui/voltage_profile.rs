//! 2304 VoltageProfile: generated from compose; renders and answers its checks.

use ely_energy::{voltage_profile};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(voltage_profile().buses(vec!["B1".into(), "B2".into()]).values(vec![1.0, 0.93]))))
}

#[test]
fn voltage_profile_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:0.930").unwrap(), "missing {}; on screen: {:?}", "text:0.930", app.screen().texts());
    assert!(app.screen().matches("text:Low").unwrap(), "missing {}; on screen: {:?}", "text:Low", app.screen().texts());
}
