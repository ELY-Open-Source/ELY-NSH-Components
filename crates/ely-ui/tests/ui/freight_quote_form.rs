//! 0715 FreightQuoteForm: generated from compose; renders and answers its checks.

use ely_logistics::{freight_quote_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(freight_quote_form().quote(812.4).currency("EUR").on_request(move |v: &Vec<String>| said.set(format!("request {}", v[3]).into()))))
}

#[test]
fn freight_quote_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Estimated freight 812.40 EUR").unwrap(), "missing {}; on screen: {:?}", "label:Estimated freight 812.40 EUR", app.screen().texts());
    app.press("text:CALCULATE QUOTE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:request 100.0").unwrap(), "missing {}; on screen: {:?}", "text:said:request 100.0", app.screen().texts());
}
