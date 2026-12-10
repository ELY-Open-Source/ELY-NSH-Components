//! 0391 ConditionalOrderForm: generated from compose; renders and answers its checks.

use ely_finance::{conditional_order_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(conditional_order_form().symbol("AAPL").price(100.0).on_submit(move |e: &ely_finance::ConditionalOrderFormEvent| { let ely_finance::ConditionalOrderFormEvent::Submit(t, c, h, s, q) = e; said.set(format!("arm {t} {c} {h} {s} {q}").into()) })))
}

#[test]
fn conditional_order_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ARM ORDER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:arm 0 0 100 0 1").unwrap(), "missing {}; on screen: {:?}", "text:said:arm 0 0 100 0 1", app.screen().texts());
}
