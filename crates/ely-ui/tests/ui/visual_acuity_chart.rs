//! 0889 VisualAcuityChart: generated from compose; renders and answers its checks.

use ely_medical::{VisualAcuityChartEvent, visual_acuity_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(visual_acuity_chart().lines(vec!["E".into(), "F P".into(), "T O Z".into()]).scores(vec!["20/200".into(), "20/100".into(), "20/70".into()]).on_result(move |e: &VisualAcuityChartEvent| { let VisualAcuityChartEvent::Result(_, s) = e; said.set(format!("acuity {s}").into()) })))
}

#[test]
fn visual_acuity_chart_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:READ").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:READ").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:acuity 20/100").unwrap(), "missing {}; on screen: {:?}", "text:said:acuity 20/100", app.screen().texts());
}
