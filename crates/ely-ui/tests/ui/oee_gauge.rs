//! 2206 OeeGauge: generated from compose; renders and answers its checks.

use ely_industry::{oee_gauge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(oee_gauge().availability(90.0).performance(95.0).quality(99.0).target(85.0))))
}

#[test]
fn oee_gauge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/OEE/").unwrap(), "missing {}; on screen: {:?}", "label:/OEE/", app.screen().texts());
    assert!(app.screen().matches("text:/85/").unwrap(), "missing {}; on screen: {:?}", "text:/85/", app.screen().texts());
}
