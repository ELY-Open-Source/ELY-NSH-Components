//! 1187 DeploymentTimeline: generated from compose; renders and answers its checks.

use ely_devtools::{deployment_timeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(deployment_timeline().environments(vec!["Staging".into(), "Prod".into()]).versions(vec!["v1".into(), "v2".into()]).targets(vec![0, 1]).times(vec!["1d".into(), "2h".into()]).authors(vec!["Ada".into(), "Lin".into()]).minutes(vec![3.0, 4.0]))))
}

#[test]
fn deployment_timeline_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PROD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Lin").unwrap(), "missing {}; on screen: {:?}", "text:Lin", app.screen().texts());
}
