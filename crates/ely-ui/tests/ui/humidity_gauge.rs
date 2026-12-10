//! 1567 HumidityGauge: generated from compose; renders and answers its checks.

use ely_home::{humidity_gauge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(humidity_gauge().room("Bathroom").value(72.0))))
}

#[test]
fn humidity_gauge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Too damp").unwrap(), "missing {}; on screen: {:?}", "text:Too damp", app.screen().texts());
}
