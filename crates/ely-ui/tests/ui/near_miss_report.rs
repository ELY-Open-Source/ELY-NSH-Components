//! 2272 NearMissReport: generated from compose; renders and answers its checks.

use ely_industry::{NearMissReportEvent, near_miss_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(near_miss_report().site("North site").on_send(move |e: &NearMissReportEvent| { let NearMissReportEvent::Send(k, _, _) = e; said.set(format!("send {k}").into()) }))))
}

#[test]
fn near_miss_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/North site/i").unwrap(), "missing {}; on screen: {:?}", "text:/North site/i", app.screen().texts());
    app.press("text:CHEMICAL").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SUBMIT REPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send 2").unwrap(), "missing {}; on screen: {:?}", "text:said:send 2", app.screen().texts());
}
