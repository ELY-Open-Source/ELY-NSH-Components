//! 0564 OverdueNotice: generated from compose; renders and answers its checks.

use ely_banking::{overdue_notice};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(overdue_notice().days(12).amount(240.0).fee("$25").currency("USD").on_pay(move || said.set("pay".into())))))
}

#[test]
fn overdue_notice_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Past due amount 240.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Past due amount 240.00 USD", app.screen().texts());
    app.press("text:PAY OVERDUE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pay").unwrap(), "missing {}; on screen: {:?}", "text:said:pay", app.screen().texts());
}
