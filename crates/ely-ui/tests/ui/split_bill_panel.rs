//! 0504 SplitBillPanel: generated from compose; renders and answers its checks.

use ely_banking::{split_bill_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(split_bill_panel().total(90.0).names(vec!["ANA".into(), "BO".into(), "CY".into()]).currency("USD").on_request(move |s: &Vec<f64>| said.set(format!("send {}", s.len()).into())))))
}

#[test]
fn split_bill_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:30.00").unwrap(), "missing {}; on screen: {:?}", "text:30.00", app.screen().texts());
    app.press("text:SEND REQUESTS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send 3").unwrap(), "missing {}; on screen: {:?}", "text:said:send 3", app.screen().texts());
}
