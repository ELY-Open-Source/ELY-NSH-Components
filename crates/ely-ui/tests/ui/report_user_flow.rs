//! 1943 ReportUserFlow: generated from compose; renders and answers its checks.

use ely_social::{report_user_flow};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(report_user_flow().name("spammer42").on_submit(move |i: &u32| said.set(format!("report {i}").into())))))
}

#[test]
fn report_user_flow_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:IMPERSONATION").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SUBMIT REPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:report 2").unwrap(), "missing {}; on screen: {:?}", "text:said:report 2", app.screen().texts());
}
