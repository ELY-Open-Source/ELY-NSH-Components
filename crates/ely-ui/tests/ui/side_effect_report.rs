//! 0910 SideEffectReport: generated from compose; renders and answers its checks.

use ely_medical::{SideEffectReportEvent, side_effect_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(side_effect_report().medicines(vec!["Metformin".into()]).effects(vec!["Nausea".into(), "Rash".into()]).on_send(move |e: &SideEffectReportEvent| { let SideEffectReportEvent::Send(_, x, _, _, _, _) = e; said.set(format!("send {}", x.join(",")).into()) })))
}

#[test]
fn side_effect_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SUBMIT REPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Select at least one side effect.").unwrap(), "missing {}; on screen: {:?}", "text:Select at least one side effect.", app.screen().texts());
    app.press("text:RASH").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SUBMIT REPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send Rash").unwrap(), "missing {}; on screen: {:?}", "text:said:send Rash", app.screen().texts());
}
