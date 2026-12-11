//! 2327 PowerCurve: generated from compose; renders and answers its checks.

use ely_energy::{power_curve};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(power_curve().speeds(vec![4.0, 8.0]).warranted(vec![120.0, 1450.0]).measured(vec![vec![8.1, 1390.0]]).deviation("-3.1%"))))
}

#[test]
fn power_curve_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:-3.1%").unwrap(), "missing {}; on screen: {:?}", "text:-3.1%", app.screen().texts());
}
