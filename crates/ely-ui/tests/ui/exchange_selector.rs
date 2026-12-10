//! 0653 ExchangeSelector: generated from compose; renders and answers its checks.

use ely_commerce::{ExchangeSelectorEvent, exchange_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exchange_selector().product("SHIRT").colors(vec!["SAND".into()]).sizes(vec!["M".into(), "L".into()]).differences(vec![0.0, 4.0]).currency("USD").on_confirm(move |e: &ExchangeSelectorEvent| { let ExchangeSelectorEvent::Confirm(c, s) = e; said.set(format!("swap {c} {s}").into()) })))
}

#[test]
fn exchange_selector_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:L").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:CONFIRM EXCHANGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:swap 0 1").unwrap(), "missing {}; on screen: {:?}", "text:said:swap 0 1", app.screen().texts());
}
