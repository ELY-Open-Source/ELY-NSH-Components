//! 1196 DeployFrequencyChart: generated from compose; renders and answers its checks.

use ely_devtools::{deploy_frequency_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(deploy_frequency_chart().weeks(vec!["W1".into()]).environments(vec!["Prod".into()]).counts(vec![vec![14.0]]).previous(1.0)))
}

#[test]
fn deploy_frequency_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:2.0/day").unwrap(), "missing {}; on screen: {:?}", "text:2.0/day", app.screen().texts());
}
