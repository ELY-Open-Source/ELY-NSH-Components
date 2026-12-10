//! 2247 NonconformanceReport: generated from compose; renders and answers its checks.

use ely_industry::{NonconformanceReportEvent, nonconformance_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(nonconformance_report().part("Bracket B-12").number("NCR-310").on_raise(move |e: &NonconformanceReportEvent| { let NonconformanceReportEvent::Raise(_, s, d) = e; said.set(format!("raise {s} {d}").into()) }))))
}

#[test]
fn nonconformance_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/NCR-310/i").unwrap(), "missing {}; on screen: {:?}", "text:/NCR-310/i", app.screen().texts());
    app.press("text:MAJOR").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:USE AS IS").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:RAISE NCR").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:raise 1 2").unwrap(), "missing {}; on screen: {:?}", "text:said:raise 1 2", app.screen().texts());
}
