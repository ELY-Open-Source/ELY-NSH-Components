//! 2621 WorkflowAnalytics: generated from compose; renders and answers its checks.

use ely_ai::{workflow_analytics};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(workflow_analytics().figures(vec!["1,240".into(), "97%".into(), "4.1 s".into(), "$18".into()]).days(vec!["Mon".into()]).runs(vec![180.0]).nodes(vec!["Fetch".into()]).failures(vec![12.0]))))
}

#[test]
fn workflow_analytics_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:97%").unwrap(), "missing {}; on screen: {:?}", "text:97%", app.screen().texts());
    assert!(app.screen().matches("text:$18").unwrap(), "missing {}; on screen: {:?}", "text:$18", app.screen().texts());
}
