//! 2387 OutageReport: generated from compose; renders and answers its checks.

use ely_energy::{OutageReportEvent, outage_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(outage_report().address("12 Elm St").on_report(move |e: &OutageReportEvent| { let OutageReportEvent::Report(p, a, _, _) = e; said.set(format!("report {p} {a}").into()) }))))
}

#[test]
fn outage_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Partial power").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SUBMIT REPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:report 1 12 Elm St").unwrap(), "missing {}; on screen: {:?}", "text:said:report 1 12 Elm St", app.screen().texts());
}
