//! 0383 BracketOrderForm: generated from compose; renders and answers its checks.

use ely_finance::{bracket_order_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(bracket_order_form().price(100.0).qty(10.0).on_submit(move |e: &ely_finance::BracketOrderFormEvent| { let ely_finance::BracketOrderFormEvent::Submit(s, _, t) = e; said.set(format!("bracket {s:.0} {t:.0}").into()) })))
}

#[test]
fn bracket_order_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:2.00").unwrap(), "missing {}; on screen: {:?}", "text:2.00", app.screen().texts());
    app.press("text:PLACE BRACKET").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:bracket 97 106").unwrap(), "missing {}; on screen: {:?}", "text:said:bracket 97 106", app.screen().texts());
}
