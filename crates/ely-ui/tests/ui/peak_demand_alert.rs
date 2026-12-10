//! 1575 PeakDemandAlert: generated from compose; renders and answers its checks.

use ely_home::{peak_demand_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(peak_demand_alert().draw("9.4 of 10 kW").share(0.94).on_shed(move || said.set("shed".into())))))
}

#[test]
fn peak_demand_alert_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:REDUCE LOAD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:shed").unwrap(), "missing {}; on screen: {:?}", "text:said:shed", app.screen().texts());
}
