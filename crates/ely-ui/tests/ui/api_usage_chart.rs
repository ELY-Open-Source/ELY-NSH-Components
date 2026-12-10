//! 1130 ApiUsageChart: generated from compose; renders and answers its checks.

use ely_saas::{api_usage_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(api_usage_chart().ticks(vec!["Mon".into(), "Tue".into()]).ok(vec![90.0, 80.0]).client(vec![5.0, 15.0]).server(vec![5.0, 5.0]).limit(1000.0)))
}

#[test]
fn api_usage_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:200").unwrap(), "missing {}; on screen: {:?}", "text:200", app.screen().texts());
    assert!(app.screen().matches("text:15.0%").unwrap(), "missing {}; on screen: {:?}", "text:15.0%", app.screen().texts());
}
