//! 0928 HealthTrendsDashboard: generated from compose; renders and answers its checks.

use ely_medical::{health_trends_dashboard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(health_trends_dashboard().metrics(vec!["RESTING HR".into()]).series(vec![vec![60.0, 58.0]]).on_period(move |i: &u32| said.set(format!("period {i}").into()))))
}

#[test]
fn health_trends_dashboard_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MONTH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:period 1").unwrap(), "missing {}; on screen: {:?}", "text:said:period 1", app.screen().texts());
}
