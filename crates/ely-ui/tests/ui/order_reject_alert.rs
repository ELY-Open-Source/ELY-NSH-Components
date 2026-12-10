//! 0397 OrderRejectAlert: generated from compose; renders and answers its checks.

use ely_finance::{order_reject_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_reject_alert().reason("Insufficient buying power.").code("R-201").on_edit(move || said.set("edit".into()))))
}

#[test]
fn order_reject_alert_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:R-201").unwrap(), "missing {}; on screen: {:?}", "text:R-201", app.screen().texts());
    app.press("text:EDIT ORDER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:edit").unwrap(), "missing {}; on screen: {:?}", "text:said:edit", app.screen().texts());
}
