//! 0750 AbcAnalysisChart: generated from compose; renders and answers its checks.

use ely_logistics::{abc_analysis_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(abc_analysis_chart().value(vec![80.0, 15.0, 5.0]).counts(vec![20.0, 30.0, 50.0]).cuts(vec!["80%".into(), "95%".into(), "100%".into()]).currency("EUR")))
}

#[test]
fn abc_analysis_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:95%").unwrap(), "missing {}; on screen: {:?}", "text:95%", app.screen().texts());
}
